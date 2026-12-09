//! The short commands a run sends to an SSH host around its ffmpeg: find an
//! earlier run's ffmpeg and end it, read the scratch folder's free space,
//! prepare the job's run folder, check a mapped source against its proof,
//! read the segment list, bring a finished file back, and remove exactly the
//! files the pass wrote.
//!
//! Every command is an argument vector; a shell script, where one is needed,
//! is passed whole to `sh -c` and every value reaches it as a positional
//! parameter. Every command has a time bound ([`HOST_STEP_TIMEOUT`]) and a
//! bound on what it may print.
//!
//! What is removed on the host is only ever a file this job's pass writes, by
//! its exact name, in the job's own run folder, the marker Scryer wrote when
//! it made that folder, and the run folder itself with `rmdir` (which removes
//! only an empty folder). Nothing is removed by a pattern, and nothing is
//! removed recursively.

use std::time::Duration;

use scryer_transcode_command::segments::segment_index;
use scryer_transcode_command::translate::SEGMENT_LIST;
use scryer_tunnel::RemoteExit;
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::executor::{
    AbortOnDrop, CaptureError, SshFailure, SshFailureKind, SshHostSession, capture,
    classify_tunnel_error,
};
use super::refusal;
use crate::transcoding::storage_mappings::MappedSource;

/// How long one short command on the host may take.
pub const HOST_STEP_TIMEOUT: Duration = Duration::from_secs(120);
/// The most a short command may print.
const MAX_STEP_OUTPUT: usize = 1024 * 1024;
/// The name of the host's pid file, in the scratch folder: the ffmpeg the
/// last run started there, whichever job it was for.
pub const PID_FILE_NAME: &str = ".scryer-ffmpeg.pid";
/// The start of every run folder's name, in the scratch folder.
pub const RUN_DIR_PREFIX: &str = ".scryer-job-";
/// The marker Scryer writes in a run folder when it makes the folder: proof
/// that this Scryer made it for the job its name says.
pub const RUN_MARKER_NAME: &str = ".scryer-run";
/// The marker's first line; its second is the job id.
pub const RUN_MARKER_TAG: &str = "scryer-transcode-run";
/// The most run folders one look at a scratch folder considers.
pub const MAX_RUN_DIRS_LISTED: usize = 4096;
/// The longest job id a run folder is named with.
const MAX_JOB_ID_CHARS: usize = 64;
/// The worker's scratch floor, applied to a host's scratch folder: a host
/// with less free space than this is given no run, and a run is stopped when
/// its scratch falls below it.
pub const HOST_SCRATCH_FLOOR: u64 = 10 << 30;

/// Why a host step did not give an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostStepError {
    /// Talking to the host, or running the command, failed.
    Failed(SshFailure),
    /// The command printed more than a step reads.
    TooLarge,
    /// The command did not finish within [`HOST_STEP_TIMEOUT`].
    TimedOut,
    /// The command ran and its answer could not be read.
    Unreadable,
}

impl HostStepError {
    /// The stable code for this error.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Failed(failure) => failure.reason(),
            Self::TooLarge => refusal::PROBE_OUTPUT_TOO_LARGE,
            Self::TimedOut => refusal::RUN_TIMED_OUT,
            Self::Unreadable => refusal::HOST_ANSWER_UNREADABLE,
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::Failed(failure) => failure.message.clone(),
            Self::TooLarge => "a command on the host printed more than expected".to_string(),
            Self::TimedOut => format!(
                "a command on the host did not finish within {} seconds",
                HOST_STEP_TIMEOUT.as_secs()
            ),
            Self::Unreadable => {
                "a command on the host gave an answer that could not be read".to_string()
            }
        }
    }
}

impl From<CaptureError> for HostStepError {
    fn from(error: CaptureError) -> Self {
        match error {
            CaptureError::TooLarge => Self::TooLarge,
            CaptureError::Failed(failure) => Self::Failed(failure),
        }
    }
}

async fn step(
    session: &SshHostSession,
    argv: &[String],
) -> Result<super::executor::Captured, HostStepError> {
    tokio::time::timeout(
        HOST_STEP_TIMEOUT,
        capture(session.provider(), argv, MAX_STEP_OUTPUT),
    )
    .await
    .map_err(|_| HostStepError::TimedOut)?
    .map_err(HostStepError::from)
}

fn sh(script: &str, name: &str, args: &[&str]) -> Vec<String> {
    let mut argv = vec![
        "sh".to_string(),
        "-c".to_string(),
        script.to_string(),
        name.to_string(),
    ];
    argv.extend(args.iter().map(|arg| arg.to_string()));
    argv
}

/// The host's pid file.
pub fn pid_file(scratch_dir: &str) -> String {
    format!("{}/{PID_FILE_NAME}", scratch_dir.trim_end_matches('/'))
}

/// Whether `job_id` is one a run folder is named with: plain letters, digits
/// and dashes, and not too long.
pub(crate) fn plain_job_id(job_id: &str) -> bool {
    !job_id.is_empty()
        && job_id.len() <= MAX_JOB_ID_CHARS
        && job_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// The job's run folder, or `None` for a job id that is not plain letters,
/// digits and dashes (it never is: job ids are UUIDs).
pub fn run_dir(scratch_dir: &str, job_id: &str) -> Option<String> {
    plain_job_id(job_id).then(|| {
        format!(
            "{}/{RUN_DIR_PREFIX}{job_id}",
            scratch_dir.trim_end_matches('/')
        )
    })
}

/// What the pid file says about the ffmpeg an earlier run started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorRun {
    /// Nothing recorded is running: no pid file, its process is gone, or
    /// the pid now names another process.
    Clear,
    /// The recorded ffmpeg was still running, was tied to its run, and was
    /// ended.
    Ended,
    /// A process runs under the recorded pid and cannot be tied to the run
    /// for certain, so it was left alone, and no run starts on the host.
    Unverified,
    /// The recorded ffmpeg was still running and did not end, even after
    /// `KILL`.
    Stuck,
}

impl PriorRun {
    /// Whether a new run may start on the host.
    pub fn clear(self) -> bool {
        matches!(self, Self::Clear | Self::Ended)
    }

    /// The stable code for a host a run cannot start on.
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::Clear | Self::Ended => None,
            Self::Unverified => Some(refusal::PRIOR_RUN_UNVERIFIED),
            Self::Stuck => Some(refusal::PRIOR_RUN_STUCK),
        }
    }
}

/// Reads the pid file and ends the process it names, only when that process
/// is still the ffmpeg the supervisor started for that run: the same pid,
/// the same start time as the supervisor recorded, arguments naming the
/// host's ffmpeg as a word, and (where `/proc` shows it) the recorded run
/// folder as its working folder. Prints exactly one word: `clear`, `ended`,
/// `unverified` or `stuck`.
///
/// Arguments: the pid file, the ffmpeg path, the grace in seconds.
pub const PRIOR_RUN_SCRIPT: &str = r#"pidfile=$1 ffmpeg=$2 grace=$3
start_of() {
  if [ -r "/proc/$1/stat" ]; then
    sed 's/.*) //' "/proc/$1/stat" | cut -d' ' -f20
  else
    ps -o lstart= -p "$1" 2>/dev/null
  fi
}
args_of() {
  if [ -r "/proc/$1/cmdline" ]; then
    tr '\000' ' ' < "/proc/$1/cmdline"
  else
    ps -ww -o args= -p "$1" 2>/dev/null
  fi
}
if [ ! -e "$pidfile" ]; then echo clear; exit 0; fi
{ IFS= read -r pid && IFS= read -r token && IFS= read -r dir; } < "$pidfile" 2>/dev/null || { echo unverified; exit 0; }
case $pid in ''|*[!0-9]*) echo unverified; exit 0 ;; esac
if ! kill -0 "$pid" 2>/dev/null; then echo clear; exit 0; fi
now=$(start_of "$pid")
if [ -z "$now" ] || [ "$token" = none ]; then echo unverified; exit 0; fi
if [ "$now" != "$token" ]; then echo clear; exit 0; fi
case " $(args_of "$pid") " in
  *" $ffmpeg "*|*"/$ffmpeg "*) ;;
  *) echo unverified; exit 0 ;;
esac
if [ -d "/proc/$pid" ]; then
  here=$(cd "/proc/$pid/cwd" 2>/dev/null && pwd -P) || { echo unverified; exit 0; }
  if [ "$here" != "$dir" ]; then echo unverified; exit 0; fi
fi
kill -TERM "$pid" 2>/dev/null
waited=0
while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt "$grace" ]; do
  sleep 1
  waited=$((waited + 1))
done
if kill -0 "$pid" 2>/dev/null; then
  kill -KILL "$pid" 2>/dev/null
  waited=0
  while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt 5 ]; do
    sleep 1
    waited=$((waited + 1))
  done
  if kill -0 "$pid" 2>/dev/null; then echo stuck; exit 0; fi
fi
echo ended
"#;

/// Find the ffmpeg an earlier run started on the host and end it if it is
/// still running and can be tied to its run. One command.
pub async fn end_prior_run(
    session: &SshHostSession,
    pid_file: &str,
    ffmpeg_path: &str,
    grace: Duration,
) -> Result<PriorRun, HostStepError> {
    let grace = grace.as_secs().max(1).to_string();
    let ran = step(
        session,
        &sh(
            PRIOR_RUN_SCRIPT,
            "scryer-prior-run",
            &[pid_file, ffmpeg_path, &grace],
        ),
    )
    .await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Unreadable);
    }
    match ran.stdout.as_slice() {
        b"clear\n" => Ok(PriorRun::Clear),
        b"ended\n" => Ok(PriorRun::Ended),
        b"unverified\n" => Ok(PriorRun::Unverified),
        b"stuck\n" => Ok(PriorRun::Stuck),
        _ => Err(HostStepError::Unreadable),
    }
}

/// The scratch folder's file system, as `df -Pk` reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostSpace {
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// Read `df -Pk` output strictly: a header line and exactly one line about
/// the file system, whose blocks, used and available counts are the three
/// numbers before its capacity (a number and `%`). The file system's name
/// and its mount point may hold spaces; the counts are found by that shape.
pub fn parse_df(output: &str) -> Option<HostSpace> {
    let mut lines = output.lines().filter(|line| !line.trim().is_empty());
    let header = lines.next()?;
    if !header.starts_with("Filesystem") {
        return None;
    }
    let line = lines.next()?;
    if lines.next().is_some() {
        return None;
    }
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let numeric = |token: &str| !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit());
    let at = (4..tokens.len()).find(|&index| {
        tokens[index]
            .strip_suffix('%')
            .is_some_and(|percent| numeric(percent) || percent == "-")
            && tokens[index - 3..index].iter().all(|token| numeric(token))
    })?;
    let total: u64 = tokens[at - 3].parse().ok()?;
    let free: u64 = tokens[at - 1].parse().ok()?;
    Some(HostSpace {
        total_bytes: total.checked_mul(1024)?,
        free_bytes: free.checked_mul(1024)?,
    })
}

/// The free space of the scratch folder's file system. One command.
pub async fn scratch_space(
    session: &SshHostSession,
    scratch_dir: &str,
) -> Result<HostSpace, HostStepError> {
    let ran = step(
        session,
        &[
            "df".to_string(),
            "-Pk".to_string(),
            "--".to_string(),
            scratch_dir.to_string(),
        ],
    )
    .await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Unreadable);
    }
    parse_df(&String::from_utf8_lossy(&ran.stdout)).ok_or(HostStepError::Unreadable)
}

/// Whether `name` is one the pass writes in its run folder: the segment
/// list, or a segment.
pub fn is_pass_file(name: &str) -> bool {
    name == SEGMENT_LIST || segment_index(name).is_some()
}

/// Make the run folder if it is missing, with the marker that says this
/// Scryer made it for `job_id`, and list what is in it but the marker. A
/// folder that already exists is used as it is: no marker is added to a
/// folder Scryer did not just make. One command.
pub async fn prepare_run_dir(
    session: &SshHostSession,
    run_dir: &str,
    job_id: &str,
) -> Result<Vec<String>, HostStepError> {
    const SCRIPT: &str = r#"if [ ! -e "$1" ]; then
  mkdir -p -- "$1" && printf '%s\n%s\n' "$3" "$4" > "$1/$2" || exit 1
fi
cd -- "$1" && ls -A"#;
    let ran = step(
        session,
        &sh(
            SCRIPT,
            "scryer-prepare",
            &[run_dir, RUN_MARKER_NAME, RUN_MARKER_TAG, job_id],
        ),
    )
    .await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Failed(SshFailure {
            kind: SshFailureKind::ExitStatus {
                code: match ran.exit {
                    RemoteExit::Status(code) => code,
                    _ => 1,
                },
            },
            message: "the run folder could not be made or listed on the host".to_string(),
        }));
    }
    Ok(String::from_utf8_lossy(&ran.stdout)
        .lines()
        .filter(|name| *name != RUN_MARKER_NAME)
        .map(str::to_string)
        .collect())
}

/// What is in the run folder, one name per line, or `None` when it is gone.
/// Makes nothing. One command.
pub async fn list_run_dir(
    session: &SshHostSession,
    run_dir: &str,
) -> Result<Option<Vec<String>>, HostStepError> {
    const SCRIPT: &str = r#"[ -e "$1" ] || exit 3; cd -- "$1" && ls -A"#;
    let ran = step(session, &sh(SCRIPT, "scryer-list-run", &[run_dir])).await?;
    match ran.exit {
        RemoteExit::Status(0) => Ok(Some(
            String::from_utf8_lossy(&ran.stdout)
                .lines()
                .map(str::to_string)
                .collect(),
        )),
        RemoteExit::Status(3) => Ok(None),
        _ => Err(HostStepError::Unreadable),
    }
}

/// Remove the run folder's marker, by its exact name. One command.
pub async fn remove_run_marker(
    session: &SshHostSession,
    run_dir: &str,
) -> Result<(), HostStepError> {
    const SCRIPT: &str = r#"cd -- "$1" && rm -- "$2""#;
    let ran = step(
        session,
        &sh(SCRIPT, "scryer-unmark", &[run_dir, RUN_MARKER_NAME]),
    )
    .await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Unreadable);
    }
    Ok(())
}

/// A run folder found in a scratch folder, as listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundRunDir {
    /// The job id its name gives.
    pub job_id: String,
    /// The job id its marker names, when it has a marker that reads as one.
    pub marked_for: Option<String>,
    /// Every name in it, the marker included.
    pub names: Vec<String>,
}

impl FoundRunDir {
    /// The pass files to remove before the folder can go, when the folder is
    /// one Scryer made for its job and holds nothing but that job's pass
    /// files and its marker. `None` for any other folder: it is kept.
    pub fn removable(&self) -> Option<Vec<String>> {
        if self.marked_for.as_deref() != Some(self.job_id.as_str()) {
            return None;
        }
        let mut pass_files = Vec::new();
        for name in &self.names {
            if name == RUN_MARKER_NAME {
                continue;
            }
            if !is_pass_file(name) {
                return None;
            }
            pass_files.push(name.clone());
        }
        Some(pass_files)
    }
}

/// Lists every run folder in the scratch folder: one `dir` line with its
/// name, a `marker` line with its marker's words when it has a plain-file
/// marker, and one `file` line per name in it. Symbolic links are skipped.
/// The pattern only lists; nothing is removed by it.
///
/// Arguments: the scratch folder, the run folder prefix, the marker name.
const LIST_RUN_DIRS_SCRIPT: &str = r#"cd -- "$1" || exit 2
for d in "$2"*; do
  [ -d "$d" ] && [ ! -L "$d" ] || continue
  printf 'dir %s\n' "$d"
  if [ -f "$d/$3" ] && [ ! -L "$d/$3" ]; then
    printf 'marker %s\n' "$(head -c 256 -- "$d/$3" | tr '\n' ' ')"
  fi
  (cd -- "$d" && ls -A) | while IFS= read -r f; do printf 'file %s\n' "$f"; done
done"#;

/// Read [`LIST_RUN_DIRS_SCRIPT`]'s answer strictly: `None` for any line it
/// does not make, so nothing is decided from an answer that was not read in
/// full. A folder whose name is not a run folder's is left out.
pub fn parse_run_dirs(output: &str) -> Option<Vec<FoundRunDir>> {
    let mut found: Vec<FoundRunDir> = Vec::new();
    for line in output.lines() {
        let (kind, rest) = line.split_once(' ')?;
        match kind {
            "dir" => {
                let job_id = rest.strip_prefix(RUN_DIR_PREFIX)?;
                // A folder listed twice means a name in some folder looked
                // like a line of the answer: nothing is decided from it.
                if found.iter().any(|dir| dir.job_id == job_id) {
                    return None;
                }
                found.push(FoundRunDir {
                    job_id: job_id.to_string(),
                    marked_for: None,
                    names: Vec::new(),
                });
            }
            "marker" => {
                let dir = found.last_mut()?;
                let words: Vec<&str> = rest.split_whitespace().collect();
                if let [RUN_MARKER_TAG, job_id] = words.as_slice() {
                    dir.marked_for = Some((*job_id).to_string());
                }
            }
            "file" => found.last_mut()?.names.push(rest.to_string()),
            _ => return None,
        }
        if found.len() > MAX_RUN_DIRS_LISTED {
            return None;
        }
    }
    Some(
        found
            .into_iter()
            .filter(|dir| plain_job_id(&dir.job_id))
            .collect(),
    )
}

/// Every run folder in the scratch folder, with what is in it. One command.
pub async fn list_run_dirs(
    session: &SshHostSession,
    scratch_dir: &str,
) -> Result<Vec<FoundRunDir>, HostStepError> {
    let ran = step(
        session,
        &sh(
            LIST_RUN_DIRS_SCRIPT,
            "scryer-run-dirs",
            &[scratch_dir, RUN_DIR_PREFIX, RUN_MARKER_NAME],
        ),
    )
    .await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Unreadable);
    }
    parse_run_dirs(&String::from_utf8_lossy(&ran.stdout)).ok_or(HostStepError::Unreadable)
}

/// Remove `names` from the run folder: each one exactly, and only names
/// [`is_pass_file`] accepts. One command, none when there is nothing to
/// remove.
pub async fn remove_pass_files(
    session: &SshHostSession,
    run_dir: &str,
    names: &[String],
) -> Result<(), HostStepError> {
    const SCRIPT: &str = r#"cd -- "$1" && shift && rm -- "$@""#;
    let names: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| is_pass_file(name))
        .collect();
    if names.is_empty() {
        return Ok(());
    }
    let mut args = vec![run_dir];
    args.extend(names);
    let ran = step(session, &sh(SCRIPT, "scryer-remove", &args)).await?;
    if ran.exit != RemoteExit::Status(0) {
        return Err(HostStepError::Unreadable);
    }
    Ok(())
}

/// Remove the run folder, which `rmdir` does only when it is empty. One
/// command. A folder something else left a file in stays.
pub async fn remove_run_dir(
    session: &SshHostSession,
    run_dir: &str,
) -> Result<bool, HostStepError> {
    let ran = step(
        session,
        &["rmdir".to_string(), "--".to_string(), run_dir.to_string()],
    )
    .await?;
    Ok(ran.exit == RemoteExit::Status(0))
}

/// The segment list as it stands, or `None` while ffmpeg has not made it.
/// One command.
pub async fn read_segment_list(
    session: &SshHostSession,
    run_dir: &str,
) -> Result<Option<String>, HostStepError> {
    const SCRIPT: &str = r#"cd -- "$1" || exit 2; [ -e "$2" ] || exit 3; cat -- "$2""#;
    let ran = step(
        session,
        &sh(SCRIPT, "scryer-list", &[run_dir, SEGMENT_LIST]),
    )
    .await?;
    match ran.exit {
        RemoteExit::Status(0) => Ok(Some(String::from_utf8_lossy(&ran.stdout).into_owned())),
        RemoteExit::Status(3) => Ok(None),
        _ => Err(HostStepError::Unreadable),
    }
}

/// What bringing a file back wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pulled {
    pub bytes: u64,
    pub crc64: u64,
}

/// Copy the file `name` in the run folder into `writer`, byte for byte with
/// back-pressure, and give its size and CRC64-NVMe. One command. Standard
/// error is read and dropped on its own task.
pub async fn pull_file(
    session: &SshHostSession,
    run_dir: &str,
    name: &str,
    writer: &mut (dyn AsyncWrite + Send + Unpin),
    idle: Duration,
) -> Result<Pulled, PullError> {
    const SCRIPT: &str = r#"cd -- "$1" && exec cat -- "$2""#;
    let mut command = session
        .provider()
        .exec(&super::executor::niced(&sh(
            SCRIPT,
            "scryer-pull",
            &[run_dir, name],
        )))
        .await
        .map_err(|error| PullError::Host(HostStepError::Failed(classify_tunnel_error(&error))))?;
    drop(command.stdin.take());
    let (Some(mut stdout), Some(mut stderr)) = (command.stdout.take(), command.stderr.take())
    else {
        return Err(PullError::Host(HostStepError::Unreadable));
    };
    let _stderr = AbortOnDrop::spawn(async move {
        let mut sink = vec![0u8; 8 * 1024];
        while matches!(stderr.read(&mut sink).await, Ok(read) if read > 0) {}
    });
    let copy = async {
        let mut crc = crc_turbo::Digest::new(crc_turbo::CrcAlgorithm::Crc64Nvme);
        let mut buffer = vec![0u8; 64 * 1024];
        let mut bytes = 0u64;
        loop {
            // A host that sends nothing for `idle` has stopped answering,
            // however long the file is.
            let read = tokio::time::timeout(idle, stdout.read(&mut buffer))
                .await
                .map_err(|_| PullError::Host(HostStepError::TimedOut))?
                .map_err(|_| PullError::Host(HostStepError::Unreadable))?;
            if read == 0 {
                break;
            }
            writer
                .write_all(&buffer[..read])
                .await
                .map_err(|error| PullError::Write(error.kind()))?;
            crc.update(&buffer[..read]);
            bytes += read as u64;
        }
        writer
            .flush()
            .await
            .map_err(|error| PullError::Write(error.kind()))?;
        let exit = tokio::time::timeout(idle, command.wait())
            .await
            .map_err(|_| PullError::Host(HostStepError::TimedOut))?
            .map_err(|error| {
                PullError::Host(HostStepError::Failed(classify_tunnel_error(&error)))
            })?;
        if exit != RemoteExit::Status(0) {
            return Err(PullError::Host(HostStepError::Unreadable));
        }
        Ok(Pulled {
            bytes,
            crc64: crc.finalize(),
        })
    };
    // A file is brought back at the connection's pace: what ends a pull
    // early is `idle` without a byte, and this bound only caps the whole.
    match tokio::time::timeout(PULL_TIMEOUT, copy).await {
        Ok(result) => result,
        Err(_) => Err(PullError::Host(HostStepError::TimedOut)),
    }
}

/// The bound on bringing one file back.
pub const PULL_TIMEOUT: Duration = Duration::from_secs(6 * 60 * 60);

/// Why bringing a file back failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PullError {
    Host(HostStepError),
    /// Writing it on Scryer's side failed.
    Write(std::io::ErrorKind),
}

/// How a mapped source on the host compared with Scryer's proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappedCheck {
    /// The size and the sampled windows match.
    Matches,
    /// The file on the host is not the file Scryer proved.
    Differs,
    /// The file could not be read on the host.
    Unreadable,
}

impl MappedCheck {
    /// The stable code for a mapped source the pass does not use.
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::Matches => None,
            Self::Differs => Some(refusal::MAPPED_SOURCE_DIFFERS),
            Self::Unreadable => Some(refusal::MAPPED_SOURCE_UNREADABLE),
        }
    }
}

/// Compare the mapped source on the host with Scryer's proof: its size
/// (`wc -c`), then its first window (`head -c`) and last window (`tail -c`),
/// each at most [`scryer_disk::CONTENT_SAMPLE_BYTES`], hashed here with
/// BLAKE3 as [`scryer_disk::sample_reader`] hashes them. Three commands; one
/// when the size already differs.
pub async fn check_mapped_source(session: &SshHostSession, source: &MappedSource) -> MappedCheck {
    const SIZE: &str = r#"exec wc -c < "$1""#;
    let window = scryer_disk::CONTENT_SAMPLE_BYTES as u64;
    let Ok(sized) = step(session, &sh(SIZE, "scryer-size", &[&source.host_path])).await else {
        return MappedCheck::Unreadable;
    };
    if sized.exit != RemoteExit::Status(0) {
        return MappedCheck::Unreadable;
    }
    let Some(size) = String::from_utf8_lossy(&sized.stdout)
        .trim()
        .parse::<u64>()
        .ok()
    else {
        return MappedCheck::Unreadable;
    };
    if size != source.size_bytes {
        return MappedCheck::Differs;
    }
    let first_len = size.min(window);
    let last_len = size.saturating_sub(first_len).min(window);
    if first_len + last_len != source.sample_bytes {
        return MappedCheck::Differs;
    }
    let mut sample = Vec::with_capacity((first_len + last_len) as usize);
    for (flag, len) in [("head", first_len), ("tail", last_len)] {
        if len == 0 {
            continue;
        }
        let argv = [
            flag.to_string(),
            "-c".to_string(),
            len.to_string(),
            "--".to_string(),
            source.host_path.clone(),
        ];
        let Ok(read) = step(session, &argv).await else {
            return MappedCheck::Unreadable;
        };
        if read.exit != RemoteExit::Status(0) || read.stdout.len() as u64 != len {
            return MappedCheck::Unreadable;
        }
        sample.extend_from_slice(&read.stdout);
    }
    if *blake3::hash(&sample).as_bytes() == source.sample_blake3 {
        MappedCheck::Matches
    } else {
        MappedCheck::Differs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn df_output_is_read_by_its_shape() {
        let linux = "Filesystem     1024-blocks      Used Available Capacity Mounted on\n\
                     /dev/sda1        41152736  20576368  18463484      53% /srv/scratch\n";
        assert_eq!(
            parse_df(linux),
            Some(HostSpace {
                total_bytes: 41_152_736 * 1024,
                free_bytes: 18_463_484 * 1024,
            })
        );
        // A file system and a mount point with spaces in their names.
        let spaced = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
                      map auto home 10 4 6 40% /Volumes/scratch disk\n";
        assert_eq!(
            parse_df(spaced).map(|space| space.free_bytes),
            Some(6 * 1024)
        );
        // Anything else is not read.
        assert_eq!(parse_df(""), None);
        assert_eq!(parse_df("Filesystem\n"), None);
        assert_eq!(parse_df("garbage\n/dev/sda1 1 1 1 1% /\n"), None);
        assert_eq!(
            parse_df("Filesystem x\n/dev/a 1 1 1 1% /\n/dev/b 1 1 1 1% /b\n"),
            None
        );
        assert_eq!(parse_df("Filesystem x\n/dev/a 1 x 1 1% /\n"), None);
    }

    #[test]
    fn only_the_pass_files_are_removable_names() {
        assert!(is_pass_file("v.csv"));
        assert!(is_pass_file("v0000.mkv"));
        assert!(is_pass_file("v0123.mkv"));
        for name in [
            "v.csv.bak",
            "operator.mkv",
            "v0000.mkv.part",
            ".scryer-ffmpeg.pid",
            "..",
            ".",
            "",
            "*",
        ] {
            assert!(!is_pass_file(name), "{name}");
        }
    }

    #[test]
    fn a_run_folder_is_named_only_for_a_plain_job_id() {
        assert_eq!(
            run_dir("/scratch/", "0b9f-11aa").as_deref(),
            Some("/scratch/.scryer-job-0b9f-11aa")
        );
        for id in ["", "../x", "a/b", "a b", "a\nb", "%d"] {
            assert_eq!(run_dir("/scratch", id), None, "{id:?}");
        }
        assert_eq!(pid_file("/scratch/"), "/scratch/.scryer-ffmpeg.pid");
    }

    fn found(job_id: &str, marked_for: Option<&str>, names: &[&str]) -> FoundRunDir {
        FoundRunDir {
            job_id: job_id.to_string(),
            marked_for: marked_for.map(str::to_string),
            names: names.iter().map(|name| name.to_string()).collect(),
        }
    }

    #[test]
    fn the_run_folder_listing_is_read_strictly() {
        let answer = "dir .scryer-job-job-a\n\
            marker scryer-transcode-run job-a \n\
            file .scryer-run\n\
            file v.csv\n\
            file v0000.mkv\n\
            dir .scryer-job-job-b\n\
            file v0000.mkv\n\
            dir .scryer-job-job-c\n\
            marker something else entirely\n\
            dir .scryer-job-not/plain\n";
        assert_eq!(
            parse_run_dirs(answer),
            Some(vec![
                found(
                    "job-a",
                    Some("job-a"),
                    &[".scryer-run", "v.csv", "v0000.mkv"]
                ),
                found("job-b", None, &["v0000.mkv"]),
                found("job-c", None, &[]),
            ])
        );
        assert_eq!(parse_run_dirs(""), Some(Vec::new()));
        // A line the script does not make, a file before any folder, or a
        // folder listed twice: nothing is decided.
        assert_eq!(parse_run_dirs("dir .scryer-job-a\nstray line\n"), None);
        assert_eq!(parse_run_dirs("file v0000.mkv\n"), None);
        assert_eq!(parse_run_dirs("dir other-folder\n"), None);
        assert_eq!(
            parse_run_dirs("dir .scryer-job-a\ndir .scryer-job-a\n"),
            None
        );
    }

    #[test]
    fn only_a_folder_marked_for_its_own_job_and_holding_only_pass_files_is_removable() {
        assert_eq!(
            found(
                "job-a",
                Some("job-a"),
                &[".scryer-run", "v.csv", "v0001.mkv"]
            )
            .removable(),
            Some(vec!["v.csv".to_string(), "v0001.mkv".to_string()])
        );
        assert_eq!(
            found("job-a", Some("job-a"), &[".scryer-run"]).removable(),
            Some(Vec::new())
        );
        // No marker, a marker for another job, or anything Scryer's pass
        // does not write: kept.
        assert_eq!(found("job-a", None, &["v.csv"]).removable(), None);
        assert_eq!(
            found("job-a", Some("job-b"), &[".scryer-run", "v.csv"]).removable(),
            None
        );
        assert_eq!(
            found("job-a", Some("job-a"), &[".scryer-run", "notes.txt"]).removable(),
            None
        );
        assert_eq!(
            found("job-a", Some("job-a"), &[".scryer-run", "v0000.mkv.part"]).removable(),
            None
        );
    }
}
