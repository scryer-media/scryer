//! What a worker reports about itself when it checks in.
//!
//! The link's wire type (`link::checkin::CheckIn`) is defined beside the
//! worker; this is Scryer's stored projection of it, kept in one place so the
//! conversion from that type is a field-by-field copy. Names, values, codes
//! and bounds follow the link. It is stored as one bounded JSON document on
//! the worker's row. Everything in it is the worker's own claim: text is
//! reduced to a short allowlist of characters, so it cannot carry a path, a
//! host name, an address or markup, and every list and string is cut to the
//! link's bound.

use std::collections::BTreeSet;

use scryer_transcode_command::fields::Field;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ffmpeg::FfmpegRelease;

/// The longest a text fact may be, in bytes (the link's `MAX_TEXT`).
pub const MAX_TEXT_BYTES: usize = 256;
/// The longest an encoder name or a health code may be, in bytes (the link's
/// `MAX_NAME`).
pub const MAX_NAME_BYTES: usize = 64;
/// The most encoders kept (the link's `MAX_ENCODERS`).
pub const MAX_ENCODERS: usize = 128;
/// The most passed hardware encoders kept (the link's `MAX_PROBES`).
pub const MAX_HARDWARE_ENCODERS: usize = 128;
/// The most health problems kept (the link's `MAX_PROBLEMS`).
pub const MAX_PROBLEMS: usize = 32;
/// The largest a stored check-in may be once encoded. Every list and text at
/// its bound encodes to about 21 KiB, so a check-in the link accepts always
/// fits.
pub const MAX_CHECK_IN_JSON_BYTES: usize = 32 * 1024;

/// A health problem a worker reports. The link's own type: its codes pass
/// through unchanged, and one this build does not know is kept as it came. A
/// code the web does not know is shown as the code itself.
pub use scryer_transcode_link::checkin::ProblemCode as WorkerHealth;

/// How the worker runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerRuntime {
    Container,
    Native,
    #[default]
    #[serde(other)]
    Unknown,
}

/// Which of the two worker distributions it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerDistribution {
    /// The container with the worker, ffmpeg and the GPU libraries.
    Container,
    /// The worker binary, with an ffmpeg the operator provides.
    Standalone,
    #[default]
    #[serde(other)]
    Unknown,
}

/// The worker's CPU architecture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerArch {
    #[serde(rename = "x86_64")]
    X86_64,
    Aarch64,
    #[default]
    #[serde(other)]
    Unknown,
}

impl WorkerArch {
    /// The architecture as the link names it, or `None` when unknown.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::X86_64 => Some("x86_64"),
            Self::Aarch64 => Some("aarch64"),
            Self::Unknown => None,
        }
    }
}

/// The result of the worker's real write test on its scratch folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScratchWriteTest {
    Passed,
    Failed,
    #[default]
    #[serde(other)]
    NotRun,
}

/// Where the worker's ffmpeg came from (the link's `FfmpegSource`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FfmpegSource {
    /// Shipped in the container distribution.
    Bundled,
    /// A binary the operator named in the worker's settings.
    Operator,
    /// Found on the worker's search path.
    Path,
    /// Jellyfin's ffmpeg build.
    Jellyfin,
    /// Anything else, including a value this Scryer does not know.
    #[default]
    #[serde(other)]
    Unknown,
}

impl FfmpegSource {
    /// The source as stored.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bundled => "bundled",
            Self::Operator => "operator",
            Self::Path => "path",
            Self::Jellyfin => "jellyfin",
            Self::Unknown => "unknown",
        }
    }

    /// The stored source; anything unrecognised, or nothing, is unknown.
    pub fn from_stored(value: Option<&str>) -> Self {
        match value {
            Some("bundled") => Self::Bundled,
            Some("operator") => Self::Operator,
            Some("path") => Self::Path,
            Some("jellyfin") => Self::Jellyfin,
            _ => Self::Unknown,
        }
    }
}

/// The worker's ffmpeg.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerFfmpeg {
    pub found: bool,
    /// The version line, for people; never compared.
    pub version: Option<String>,
    /// The release of the ffmpeg the worker chose; `None` when it cannot be
    /// read. Stored in its own columns, not in the check-in JSON.
    #[serde(skip_serializing)]
    pub release: Option<FfmpegRelease>,
    /// Where the ffmpeg came from. Stored in its own column, not in the
    /// check-in JSON.
    #[serde(skip_serializing)]
    pub source: FfmpegSource,
    /// Encoders the worker's ffmpeg offers.
    pub encoders: Vec<String>,
    /// The fix level of Scryer's own ffmpeg build, read from its version
    /// line; `None` for any other build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fork_level: Option<u32>,
}

impl WorkerFfmpeg {
    /// Whether the ffmpeg is Scryer's build at `level` or later.
    pub fn reaches(&self, level: scryer_transcode_command::ForkLevel) -> bool {
        level.reached_by(self.fork_level.map(scryer_transcode_command::ForkLevel))
    }

    /// Whose build it is, and whether it does disc and menu work.
    pub fn build(&self) -> WorkerFfmpegBuild {
        if !self.found {
            WorkerFfmpegBuild::Unknown
        } else if self.reaches(scryer_transcode_command::ForkLevel::DISC_AND_MENU_WORK) {
            WorkerFfmpegBuild::Current
        } else if self.fork_level.is_some() {
            WorkerFfmpegBuild::Outdated
        } else {
            WorkerFfmpegBuild::Outside
        }
    }
}

/// Whose build a worker's ffmpeg is, against what disc and menu work needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerFfmpegBuild {
    /// Scryer's own build, at the level disc and menu work needs.
    Current,
    /// Scryer's own build, below that level.
    Outdated,
    /// A build that is not Scryer's.
    Outside,
    /// The worker reported no ffmpeg.
    Unknown,
}

/// The pass fields a worker reads. A worker names them, and they are stored
/// as those names in the order of [`Field::ALL`]; a name this build does not
/// know is dropped where names become fields ([`Self::named`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PassFields(BTreeSet<Field>);

impl PassFields {
    /// Those of `names` this build knows.
    pub fn named<S: AsRef<str>>(names: &[S]) -> Self {
        names
            .iter()
            .filter_map(|name| Field::named(name.as_ref()))
            .collect()
    }

    /// Whether the worker reads `field`.
    pub fn reads(&self, field: Field) -> bool {
        self.0.contains(&field)
    }

    #[cfg(test)]
    pub(crate) fn remove(&mut self, field: Field) {
        self.0.remove(&field);
    }
}

impl FromIterator<Field> for PassFields {
    fn from_iter<I: IntoIterator<Item = Field>>(fields: I) -> Self {
        Self(fields.into_iter().collect())
    }
}

impl Serialize for PassFields {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(|field| field.name()))
    }
}

impl<'de> Deserialize<'de> for PassFields {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<String>::deserialize(deserializer).map(|names| Self::named(&names))
    }
}

/// A worker's check-in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerCheckIn {
    pub runtime: WorkerRuntime,
    pub distribution: WorkerDistribution,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub arch: WorkerArch,
    pub cpu_model: Option<String>,
    pub cpu_threads: Option<u32>,
    pub memory_total_bytes: Option<u64>,
    pub scratch_total_bytes: Option<u64>,
    pub scratch_free_bytes: Option<u64>,
    pub scratch_write_test: ScratchWriteTest,
    pub scratch_below_floor: bool,
    pub ffmpeg: WorkerFfmpeg,
    /// Hardware encode probes that passed.
    pub hardware_encoders_passed: Vec<String>,
    /// The worker takes only jobs that use a hardware encoder.
    pub hardware_only: bool,
    pub health_problems: Vec<WorkerHealth>,
    /// Jobs the worker parked since its state folder was made. The ones
    /// Scryer holds are kept beside the worker, not here.
    pub parked_total: u64,
    /// The pass fields the worker reads.
    pub pass_fields: PassFields,
    /// The bit depths each hardware encoder wrote in the worker's own
    /// probe, by ffmpeg name; for an encoder probed on several devices,
    /// the depths every device wrote. `None` from a worker that does not
    /// probe them, whose listed depths stand instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proven_depths: Option<std::collections::BTreeMap<String, Vec<u8>>>,
    /// The hardware encoders, by ffmpeg name, whose constant-quality mode
    /// encoded in the worker's own probe; for an encoder probed on several
    /// devices, only one that did so on every device.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub proven_quality: Vec<String>,
}

impl WorkerCheckIn {
    /// Whether the worker is linked but still probing its ffmpeg and
    /// hardware: what it can run is not known yet, so its empty lists and
    /// missing ffmpeg say nothing. A check-in with the results follows.
    pub fn is_probing(&self) -> bool {
        self.health_problems.contains(&WorkerHealth::Probing)
    }

    /// Whether the worker is paused on its own machine, or lets its work end
    /// before it stops: it takes no new job and goes on with those it holds.
    pub fn is_paused(&self) -> bool {
        self.health_problems.contains(&WorkerHealth::Paused)
    }

    /// The check-in with every text and list cut to its bounds.
    pub fn bounded(self) -> Self {
        let text = |value: Option<String>| {
            value
                .map(|value| clean_text(&value))
                .filter(|value| !value.is_empty())
        };
        Self {
            os_name: text(self.os_name),
            os_version: text(self.os_version),
            cpu_model: text(self.cpu_model),
            ffmpeg: WorkerFfmpeg {
                version: text(self.ffmpeg.version),
                encoders: clean_list(self.ffmpeg.encoders, MAX_ENCODERS, short_name),
                ..self.ffmpeg
            },
            hardware_encoders_passed: clean_list(
                self.hardware_encoders_passed,
                MAX_HARDWARE_ENCODERS,
                short_name,
            ),
            proven_quality: clean_list(self.proven_quality, MAX_HARDWARE_ENCODERS, short_name),
            health_problems: clean_health(self.health_problems),
            proven_depths: self.proven_depths.map(|proven| {
                proven
                    .into_iter()
                    .filter_map(|(encoder, depths)| {
                        let depths: Vec<u8> = PROVEN_DEPTHS
                            .iter()
                            .copied()
                            .filter(|depth| depths.contains(depth))
                            .collect();
                        Some((short_name(&encoder)?, depths))
                    })
                    .take(MAX_HARDWARE_ENCODERS)
                    .collect()
            }),
            ..self
        }
    }

    /// The check-in as stored, or `None` when even bounded it is too large.
    pub fn to_stored_json(&self) -> Option<String> {
        scryer_codec::json::to_string(self)
            .ok()
            .filter(|json| json.len() <= MAX_CHECK_IN_JSON_BYTES)
    }
}

/// Letters, digits, spaces and `. _ + - ( ) :` only, so a value cannot carry a
/// path, an address, a URL or markup. Runs of spaces collapse; the result is
/// cut to [`MAX_TEXT_BYTES`] at a character boundary.
fn clean_text(value: &str) -> String {
    let kept: String = value
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '.' | '_' | '+' | '-' | '(' | ')' | ':') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let mut out = String::new();
    for word in kept.split_whitespace() {
        for c in (!out.is_empty())
            .then_some(' ')
            .into_iter()
            .chain(word.chars())
        {
            if out.len() + c.len_utf8() > MAX_TEXT_BYTES {
                return out.trim_end().to_string();
            }
            out.push(c);
        }
    }
    out
}

/// A short name as the link accepts one: 1 to [`MAX_NAME_BYTES`] of
/// `[A-Za-z0-9_.-]`. Anything else is left out, not repaired.
/// The bit depths a proven-depth entry may name.
const PROVEN_DEPTHS: [u8; 3] = [8, 10, 12];

fn short_name(value: &str) -> Option<String> {
    (!value.is_empty()
        && value.len() <= MAX_NAME_BYTES
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')))
    .then(|| value.to_string())
}

/// The first [`MAX_PROBLEMS`] distinct health problems whose code is one the
/// link accepts. Anything else is left out.
fn clean_health(values: Vec<WorkerHealth>) -> Vec<WorkerHealth> {
    let mut kept: Vec<WorkerHealth> = Vec::new();
    for value in values {
        if kept.len() == MAX_PROBLEMS {
            break;
        }
        if let Some(value) = WorkerHealth::parse(value.code())
            && !kept.contains(&value)
        {
            kept.push(value);
        }
    }
    kept
}

fn clean_list(values: Vec<String>, max: usize, clean: fn(&str) -> Option<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for value in values {
        if kept.len() == max {
            break;
        }
        if let Some(value) = clean(&value)
            && !kept.contains(&value)
        {
            kept.push(value);
        }
    }
    kept
}
