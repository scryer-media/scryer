//! An Expert profile's ffmpeg argument text: split into arguments and
//! checked.
//!
//! The text is split the way a POSIX shell splits words, and nothing more:
//! no shell ever runs it, and no variable, glob or command is expanded.
//! Whitespace separates arguments; single quotes keep everything inside
//! them; double quotes keep everything but `\"` and `\\`, which stand for
//! the character after the backslash; outside quotes a backslash keeps the
//! next character. The arguments are what ffmpeg is given, in order, after
//! Scryer's own input and before its own output, so the save, the command
//! preview and the job all read the text through [`expert_arguments`].
//!
//! Scryer owns the input, the output file and its container. The text may
//! not name a second input (`-i`), an output (a bare argument where ffmpeg
//! reads an output file), or a container (`-f`); everything else passes
//! through to ffmpeg unchecked.

use super::refusal;

/// The longest argument text, in characters.
pub const ARGUMENTS_MAX_CHARS: usize = 4096;

/// Why an argument text was refused: a reason from [`super::refusal`], and
/// the argument it was refused at, when it is one argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentsRefused {
    pub reason: &'static str,
    pub argument: Option<String>,
}

impl ArgumentsRefused {
    fn new(reason: &'static str) -> Self {
        Self {
            reason,
            argument: None,
        }
    }

    fn at(reason: &'static str, argument: &str) -> Self {
        Self {
            reason,
            argument: Some(argument.to_string()),
        }
    }
}

/// Splits `text` into arguments as described in the module docs, with no
/// check of what the arguments say. Refused with
/// [`refusal::ARGUMENTS_UNCLOSED_QUOTE`] when a quote is not closed or the
/// text ends in a lone backslash, and with
/// [`refusal::ARGUMENTS_INVALID_CHARACTER`] for a control character that is
/// not whitespace.
pub fn split_arguments(text: &str) -> Result<Vec<String>, ArgumentsRefused> {
    #[derive(Clone, Copy, PartialEq)]
    enum Quote {
        None,
        Single,
        Double,
    }
    let mut arguments = Vec::new();
    let mut current = String::new();
    // An argument has started, even an empty quoted one.
    let mut started = false;
    let mut quote = Quote::None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c.is_control() && !c.is_whitespace() {
            return Err(ArgumentsRefused::new(refusal::ARGUMENTS_INVALID_CHARACTER));
        }
        match quote {
            Quote::Single => {
                if c == '\'' {
                    quote = Quote::None;
                } else {
                    current.push(c);
                }
            }
            Quote::Double => match c {
                '"' => quote = Quote::None,
                '\\' => match chars.next() {
                    Some(next @ ('"' | '\\')) => current.push(next),
                    Some(next) => {
                        if next.is_control() && !next.is_whitespace() {
                            return Err(ArgumentsRefused::new(
                                refusal::ARGUMENTS_INVALID_CHARACTER,
                            ));
                        }
                        current.push('\\');
                        current.push(next);
                    }
                    None => {
                        return Err(ArgumentsRefused::new(refusal::ARGUMENTS_UNCLOSED_QUOTE));
                    }
                },
                _ => current.push(c),
            },
            Quote::None => match c {
                '\'' => {
                    quote = Quote::Single;
                    started = true;
                }
                '"' => {
                    quote = Quote::Double;
                    started = true;
                }
                '\\' => match chars.next() {
                    Some(next) if next.is_control() && !next.is_whitespace() => {
                        return Err(ArgumentsRefused::new(refusal::ARGUMENTS_INVALID_CHARACTER));
                    }
                    Some(next) => {
                        current.push(next);
                        started = true;
                    }
                    None => {
                        return Err(ArgumentsRefused::new(refusal::ARGUMENTS_UNCLOSED_QUOTE));
                    }
                },
                c if c.is_whitespace() => {
                    if started {
                        arguments.push(std::mem::take(&mut current));
                        started = false;
                    }
                }
                c => {
                    current.push(c);
                    started = true;
                }
            },
        }
    }
    if quote != Quote::None {
        return Err(ArgumentsRefused::new(refusal::ARGUMENTS_UNCLOSED_QUOTE));
    }
    if started {
        arguments.push(current);
    }
    Ok(arguments)
}

/// ffmpeg's options that take no value, as an output's arguments may give
/// them. Any other option takes the argument after it as its value. A
/// boolean option is also given as `-no<name>`.
const OPTIONS_WITHOUT_VALUE: &[&str] = &[
    "an",
    "vn",
    "sn",
    "dn",
    "y",
    "n",
    "shortest",
    "copyts",
    "start_at_zero",
    "copy_unknown",
    "ignore_unknown",
    "stats",
    "nostats",
    "nostdin",
    "stdin",
    "hide_banner",
    "benchmark",
    "benchmark_all",
    "dump",
    "hex",
    "autorotate",
    "autoscale",
    "fix_sub_duration",
    "accurate_seek",
    "re",
    "debug_ts",
    "qphist",
    "vstats",
    "intra",
];

/// Whether `option` (without its dash and stream specifier) takes no value.
fn takes_no_value(option: &str) -> bool {
    OPTIONS_WITHOUT_VALUE.contains(&option)
        || option
            .strip_prefix("no")
            .is_some_and(|rest| OPTIONS_WITHOUT_VALUE.contains(&rest))
}

/// An option's name: the argument without its leading dash and without a
/// stream specifier (`-c:v` is `c`, `-b:a:0` is `b`). `None` for an
/// argument that is not an option.
fn option_name(argument: &str) -> Option<&str> {
    let name = argument.strip_prefix('-')?;
    // A lone dash is ffmpeg's name for standard output; a negative number
    // is a value.
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    Some(name.split(':').next().unwrap_or(name))
}

/// Checks that `arguments` leave the input, the output and its container
/// to Scryer: no `-i`, no `-f`, and no bare argument ffmpeg would read as
/// an output file.
pub fn check_arguments(arguments: &[String]) -> Result<(), ArgumentsRefused> {
    let mut iter = arguments.iter();
    while let Some(argument) = iter.next() {
        let Some(name) = option_name(argument) else {
            return Err(ArgumentsRefused::at(
                refusal::ARGUMENTS_OUTPUT_PATH,
                argument,
            ));
        };
        match name {
            "i" => {
                return Err(ArgumentsRefused::at(
                    refusal::ARGUMENTS_SECOND_INPUT,
                    argument,
                ));
            }
            "f" => {
                return Err(ArgumentsRefused::at(
                    refusal::ARGUMENTS_CONTAINER_OVERRIDE,
                    argument,
                ));
            }
            name if takes_no_value(name) => {}
            // The value is whatever follows, even one that starts with a
            // dash (`-map -0:s`). An option at the end with no value is
            // left for ffmpeg to refuse.
            _ => {
                iter.next();
            }
        }
    }
    Ok(())
}

/// The arguments an Expert argument text gives ffmpeg: bounded in length,
/// split as [`split_arguments`] does, and checked by [`check_arguments`].
/// Blank text gives no arguments. The save, the command preview and the
/// job all read the text through this.
pub fn expert_arguments(text: &str) -> Result<Vec<String>, ArgumentsRefused> {
    if text.chars().count() > ARGUMENTS_MAX_CHARS {
        return Err(ArgumentsRefused::new(refusal::ARGUMENTS_TOO_LONG));
    }
    let arguments = split_arguments(text)?;
    check_arguments(&arguments)?;
    Ok(arguments)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(text: &str) -> Vec<String> {
        split_arguments(text).expect("splits")
    }

    fn refused(text: &str) -> (&'static str, Option<String>) {
        let refused = expert_arguments(text).expect_err("refused");
        (refused.reason, refused.argument)
    }

    #[test]
    fn whitespace_separates_arguments() {
        assert_eq!(
            split("  -c:v libsvtav1\t-crf  28\n-preset 4 "),
            ["-c:v", "libsvtav1", "-crf", "28", "-preset", "4"]
        );
        assert!(split("").is_empty());
        assert!(split(" \n\t ").is_empty());
    }

    #[test]
    fn quotes_keep_spaces_and_join_with_neighbours() {
        assert_eq!(
            split(r#"-svtav1-params "tune=0:film-grain=8" -metadata 'title=A b  c'"#),
            [
                "-svtav1-params",
                "tune=0:film-grain=8",
                "-metadata",
                "title=A b  c"
            ]
        );
        assert_eq!(
            split(r#"-vf scale='1920:-2':flags="lanczos""#),
            ["-vf", "scale=1920:-2:flags=lanczos"]
        );
        assert_eq!(
            split(r#"-metadata title="" -x ''"#),
            ["-metadata", "title=", "-x", ""]
        );
    }

    #[test]
    fn backslashes_keep_the_next_character() {
        assert_eq!(split(r"title=A\ b"), ["title=A b"]);
        assert_eq!(split(r#"a\"b"#), [r#"a"b"#]);
        assert_eq!(split(r#""a \"b\" \\ \n""#), [r#"a "b" \ \n"#]);
        assert_eq!(split(r"'a\b'"), [r"a\b"]);
    }

    #[test]
    fn shell_syntax_is_not_interpreted() {
        assert_eq!(
            split("-metadata title=$HOME;rm `x` | *"),
            ["-metadata", "title=$HOME;rm", "`x`", "|", "*"]
        );
    }

    #[test]
    fn an_unclosed_quote_or_a_trailing_backslash_is_refused() {
        for text in [r#"-metadata "title"#, "-metadata 'title", r"-crf 28 \"] {
            assert_eq!(
                split_arguments(text),
                Err(ArgumentsRefused::new(refusal::ARGUMENTS_UNCLOSED_QUOTE)),
                "{text}"
            );
        }
    }

    #[test]
    fn a_control_character_is_refused() {
        for text in ["-crf\u{0}28", "-metadata 'a\u{7}'", "\"a\\\u{1b}\""] {
            assert_eq!(
                split_arguments(text),
                Err(ArgumentsRefused::new(refusal::ARGUMENTS_INVALID_CHARACTER)),
                "{text:?}"
            );
        }
    }

    #[test]
    fn ordinary_encoder_arguments_pass() {
        for text in [
            "-c:v libsvtav1 -crf 28 -preset 4 -svtav1-params tune=0",
            "-c:v hevc_nvenc -cq 22 -b:v 0 -maxrate 20M -bufsize 40M",
            "-c:a libopus -b:a 128k -ac 2",
            "-map 0 -map -0:s -an",
            "-vn -c:a copy",
            "-nostats -c:v libx265 -x265-params \"aq-mode=3:psy-rd=1.0\"",
            "-vf \"scale=-2:1080:flags=lanczos\" -pix_fmt yuv420p10le",
            "-itsoffset -0.5 -g 240",
            "-filter_complex \"[0:v]scale=1280:-2[v]\" -fflags +genpts",
            "",
        ] {
            assert!(expert_arguments(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn a_second_input_is_refused() {
        assert_eq!(
            refused("-c:v libsvtav1 -i other.mkv"),
            (refusal::ARGUMENTS_SECOND_INPUT, Some("-i".to_string()))
        );
        assert_eq!(
            refused("-an -i x"),
            (refusal::ARGUMENTS_SECOND_INPUT, Some("-i".to_string()))
        );
        // As an option's value it is that option's.
        assert!(expert_arguments("-metadata title=-i").is_ok());
        assert!(expert_arguments("-metadata -i").is_ok());
    }

    #[test]
    fn a_container_override_is_refused() {
        assert_eq!(
            refused("-c:v libx265 -f mp4"),
            (
                refusal::ARGUMENTS_CONTAINER_OVERRIDE,
                Some("-f".to_string())
            )
        );
        // Options that only start with f are not it.
        assert!(expert_arguments("-fflags +genpts -filter:v null -fps_mode cfr").is_ok());
    }

    #[test]
    fn an_output_path_is_refused() {
        assert_eq!(
            refused("-c:v libsvtav1 -crf 28 out.mkv"),
            (refusal::ARGUMENTS_OUTPUT_PATH, Some("out.mkv".to_string()))
        );
        assert_eq!(
            refused("-an /tmp/x.mkv"),
            (
                refusal::ARGUMENTS_OUTPUT_PATH,
                Some("/tmp/x.mkv".to_string())
            )
        );
        assert_eq!(
            refused("-y -"),
            (refusal::ARGUMENTS_OUTPUT_PATH, Some("-".to_string()))
        );
        assert_eq!(
            refused("'my file.mkv'"),
            (
                refusal::ARGUMENTS_OUTPUT_PATH,
                Some("my file.mkv".to_string())
            )
        );
        // A value-less option does not swallow the path after it.
        assert_eq!(
            refused("-nostdin out.mkv"),
            (refusal::ARGUMENTS_OUTPUT_PATH, Some("out.mkv".to_string()))
        );
    }

    #[test]
    fn the_text_is_bounded() {
        let at_limit = format!("-metadata {}", "a".repeat(ARGUMENTS_MAX_CHARS - 10));
        assert!(expert_arguments(&at_limit).is_ok());
        let over = format!("{at_limit}a");
        assert_eq!(refused(&over), (refusal::ARGUMENTS_TOO_LONG, None));
    }
}
