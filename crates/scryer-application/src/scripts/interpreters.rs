//! Which script interpreters this host can run.
//!
//! A script's language names a command (`python3`, `pwsh`, `go`, `sh`) or the
//! operator's pinned path. This module answers, before anything is launched,
//! whether that command resolves to a file here, so the settings page and the
//! script editor can say so instead of a run failing later.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use scryer_domain::ScriptLanguage;

use super::runner::InterpreterConfig;
use crate::disk::{Disk, EntryKind};

/// Whether a language's interpreter can be launched on this host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptInterpreterStatus {
    /// The command resolves to a file.
    Available,
    /// The command resolves to nothing: not installed, or not on `PATH`.
    NotFound,
    /// The language cannot run on this operating system at all.
    UnsupportedPlatform,
}

/// One language's interpreter as this host sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptInterpreterAvailability {
    pub language: ScriptLanguage,
    /// What Scryer launches: the pinned path, or the conventional command.
    pub command: String,
    /// Whether `command` is the operator's pin rather than the default.
    pub pinned: bool,
    pub status: ScriptInterpreterStatus,
    /// The file `command` resolved to, when it resolved.
    pub resolved_path: Option<String>,
}

/// Every language's interpreter on this host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptInterpreterReport {
    /// Whether Scryer runs from its container image, which ships no
    /// interpreter but a POSIX shell.
    pub containerized: bool,
    pub interpreters: Vec<ScriptInterpreterAvailability>,
}

/// The host facts detection depends on, so tests can supply their own.
pub(crate) struct HostProbe<'a> {
    pub windows: bool,
    /// `PATH`.
    pub search_path: Option<OsString>,
    /// `PATHEXT`, read on Windows only.
    pub path_extensions: Option<OsString>,
    /// `COMSPEC`, read on Windows only.
    pub comspec: Option<OsString>,
    pub is_file: &'a dyn Fn(&Path) -> bool,
}

/// The command a language launches when the operator pinned nothing.
fn conventional_command(language: ScriptLanguage, host: &HostProbe<'_>) -> OsString {
    match language {
        ScriptLanguage::Shell => OsString::from("sh"),
        ScriptLanguage::Python => OsString::from("python3"),
        ScriptLanguage::PowerShell => OsString::from("pwsh"),
        ScriptLanguage::Batch => host
            .comspec
            .clone()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| OsString::from("cmd.exe")),
        ScriptLanguage::Go => OsString::from("go"),
    }
}

fn pinned_command(language: ScriptLanguage, pins: &InterpreterConfig) -> Option<&PathBuf> {
    match language {
        ScriptLanguage::Shell => None,
        ScriptLanguage::Python => pins.python.as_ref(),
        ScriptLanguage::PowerShell => pins.powershell.as_ref(),
        ScriptLanguage::Batch => pins.batch.as_ref(),
        ScriptLanguage::Go => pins.go.as_ref(),
    }
}

/// The file `command` names: itself when it is a path, else the first match
/// on the search path. On Windows a name without an extension also tries
/// each `PATHEXT` extension, as the system's own lookup does.
fn resolve_command(command: &OsStr, host: &HostProbe<'_>) -> Option<PathBuf> {
    let as_path = Path::new(command);
    let candidates = |base: &Path| -> Vec<PathBuf> {
        let mut names = vec![base.to_path_buf()];
        if host.windows && base.extension().is_none() {
            let extensions = host
                .path_extensions
                .clone()
                .unwrap_or_else(|| OsString::from(".COM;.EXE;.BAT;.CMD"));
            for extension in extensions.to_string_lossy().split(';') {
                let extension = extension.trim();
                if extension.is_empty() {
                    continue;
                }
                let mut name = base.as_os_str().to_owned();
                name.push(extension);
                names.push(PathBuf::from(name));
            }
        }
        names
    };
    let has_separator = as_path.components().count() > 1 || as_path.is_absolute();
    if has_separator {
        return candidates(as_path)
            .into_iter()
            .find(|candidate| (host.is_file)(candidate));
    }
    let search_path = host.search_path.as_ref()?;
    std::env::split_paths(search_path)
        .filter(|directory| directory.is_absolute())
        .flat_map(|directory| candidates(&directory.join(as_path)))
        .find(|candidate| (host.is_file)(candidate))
}

/// Each language's interpreter, in [`ScriptLanguage::ALL`] order.
pub(crate) fn detect_interpreters(
    pins: &InterpreterConfig,
    host: &HostProbe<'_>,
) -> Vec<ScriptInterpreterAvailability> {
    ScriptLanguage::ALL
        .into_iter()
        .map(|language| {
            let pin = pinned_command(language, pins);
            let command = pin
                .map(|path| path.as_os_str().to_owned())
                .unwrap_or_else(|| conventional_command(language, host));
            let (status, resolved_path) = if language == ScriptLanguage::Batch && !host.windows {
                (ScriptInterpreterStatus::UnsupportedPlatform, None)
            } else {
                match resolve_command(&command, host) {
                    Some(path) => (
                        ScriptInterpreterStatus::Available,
                        Some(path.to_string_lossy().into_owned()),
                    ),
                    None => (ScriptInterpreterStatus::NotFound, None),
                }
            };
            ScriptInterpreterAvailability {
                language,
                command: command.to_string_lossy().into_owned(),
                pinned: pin.is_some(),
                status,
                resolved_path,
            }
        })
        .collect()
}

/// Whether Scryer runs from its container image.
fn running_in_container_image() -> bool {
    std::env::var_os(crate::application_upgrade::SCRYER_PRODUCT.package_env)
        .is_some_and(|package| package == "docker")
}

/// Detect against this process's own environment. Looks files up on local
/// disk, so it runs off the async runtime.
pub(crate) fn detect_on_this_host(pins: &InterpreterConfig) -> ScriptInterpreterReport {
    let disk = Disk::process();
    let is_file = |path: &Path| disk.follow_blocking(path).kind() == Some(EntryKind::File);
    let host = HostProbe {
        windows: cfg!(windows),
        search_path: std::env::var_os("PATH"),
        path_extensions: std::env::var_os("PATHEXT"),
        comspec: std::env::var_os("COMSPEC"),
        is_file: &is_file,
    };
    ScriptInterpreterReport {
        containerized: running_in_container_image(),
        interpreters: detect_interpreters(pins, &host),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn host<'a>(windows: bool, path: &str, is_file: &'a dyn Fn(&Path) -> bool) -> HostProbe<'a> {
        HostProbe {
            windows,
            search_path: Some(OsString::from(path)),
            path_extensions: None,
            comspec: None,
            is_file,
        }
    }

    fn status_of(
        report: &[ScriptInterpreterAvailability],
        language: ScriptLanguage,
    ) -> &ScriptInterpreterAvailability {
        report
            .iter()
            .find(|entry| entry.language == language)
            .expect("every language is reported")
    }

    #[cfg(unix)]
    #[test]
    fn a_shell_only_host_runs_shell_and_nothing_else() {
        let is_file = |path: &Path| path == Path::new("/bin/sh");
        let report = detect_interpreters(
            &InterpreterConfig::default(),
            &host(false, "/usr/bin:/bin", &is_file),
        );
        assert_eq!(report.len(), ScriptLanguage::ALL.len());
        let shell = status_of(&report, ScriptLanguage::Shell);
        assert_eq!(shell.status, ScriptInterpreterStatus::Available);
        assert_eq!(shell.resolved_path.as_deref(), Some("/bin/sh"));
        for language in [
            ScriptLanguage::Python,
            ScriptLanguage::PowerShell,
            ScriptLanguage::Go,
        ] {
            let entry = status_of(&report, language);
            assert_eq!(entry.status, ScriptInterpreterStatus::NotFound);
            assert_eq!(entry.resolved_path, None);
            assert!(!entry.pinned);
        }
        assert_eq!(
            status_of(&report, ScriptLanguage::Python).command,
            "python3"
        );
        assert_eq!(
            status_of(&report, ScriptLanguage::Batch).status,
            ScriptInterpreterStatus::UnsupportedPlatform
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_first_search_path_entry_with_the_command_wins() {
        let is_file = |path: &Path| {
            path == Path::new("/opt/tools/python3") || path == Path::new("/usr/bin/python3")
        };
        let report = detect_interpreters(
            &InterpreterConfig::default(),
            &host(false, "/usr/local/bin:/opt/tools:/usr/bin", &is_file),
        );
        assert_eq!(
            status_of(&report, ScriptLanguage::Python)
                .resolved_path
                .as_deref(),
            Some("/opt/tools/python3")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_pin_is_checked_where_it_points_and_not_on_the_search_path() {
        let is_file = |path: &Path| path == Path::new("/usr/bin/python3");
        let pins = InterpreterConfig {
            python: Some(PathBuf::from("/config/python/bin/python3")),
            go: Some(PathBuf::from("go-1.99")),
            ..InterpreterConfig::default()
        };
        let report = detect_interpreters(&pins, &host(false, "/usr/bin", &is_file));
        let python = status_of(&report, ScriptLanguage::Python);
        assert!(python.pinned);
        assert_eq!(python.command, "/config/python/bin/python3");
        assert_eq!(python.status, ScriptInterpreterStatus::NotFound);
        let go = status_of(&report, ScriptLanguage::Go);
        assert!(go.pinned);
        assert_eq!(go.command, "go-1.99");
        assert_eq!(go.status, ScriptInterpreterStatus::NotFound);

        let is_file = |path: &Path| path == Path::new("/config/python/bin/python3");
        let report = detect_interpreters(&pins, &host(false, "/usr/bin", &is_file));
        assert_eq!(
            status_of(&report, ScriptLanguage::Python).status,
            ScriptInterpreterStatus::Available
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_relative_search_path_entry_is_never_searched() {
        let is_file = |_: &Path| true;
        let report = detect_interpreters(
            &InterpreterConfig::default(),
            &host(false, "bin:.", &is_file),
        );
        assert_eq!(
            status_of(&report, ScriptLanguage::Python).status,
            ScriptInterpreterStatus::NotFound
        );
    }

    #[test]
    fn a_host_without_a_search_path_finds_no_bare_command() {
        let is_file = |_: &Path| true;
        let probe = HostProbe {
            windows: false,
            search_path: None,
            path_extensions: None,
            comspec: None,
            is_file: &is_file,
        };
        let report = detect_interpreters(&InterpreterConfig::default(), &probe);
        assert_eq!(
            status_of(&report, ScriptLanguage::Shell).status,
            ScriptInterpreterStatus::NotFound
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_tries_each_path_extension_and_supports_batch() {
        let is_file = |path: &Path| {
            path == Path::new(r"C:\Tools\pwsh.EXE") || path == Path::new(r"C:\Windows\cmd.exe")
        };
        let probe = HostProbe {
            windows: true,
            search_path: Some(OsString::from(r"C:\Tools;C:\Windows")),
            path_extensions: Some(OsString::from(".COM;.EXE")),
            comspec: None,
            is_file: &is_file,
        };
        let report = detect_interpreters(&InterpreterConfig::default(), &probe);
        assert_eq!(
            status_of(&report, ScriptLanguage::PowerShell)
                .resolved_path
                .as_deref(),
            Some(r"C:\Tools\pwsh.EXE")
        );
        assert_eq!(
            status_of(&report, ScriptLanguage::Batch).status,
            ScriptInterpreterStatus::Available
        );
    }
}
