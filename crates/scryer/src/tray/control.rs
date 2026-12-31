//! The wrapper's end of the channel to the server it started.
//!
//! On Unix one connected pair of local sockets carries both directions, and
//! its other end is the server's standard input. A server that restarts
//! replaces its own process image and keeps standard input, so the channel
//! lasts as long as the process does.
//!
//! On Windows commands go down the pipe that is already the server's standard
//! input, whose end asks the server to shut down. A second pipe brings the
//! replies back, because one pipe handle cannot be read and written at the
//! same time by a plain process.
#![allow(
    dead_code,
    reason = "the Windows and macOS wrappers use this, and neither is compiled on other platforms"
)]

use std::io::{BufReader, Read, Write};
use std::process::{Child, Command};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use crate::tray_control::{
    Framed, LocalWorkerActivity, Received, RestartRefusal, TrayCommand, TrayReply, receive,
};

/// How long opening the menu waits to learn whether there is a worker to
/// restart. The answer comes from the server's memory; a server still starting
/// gives none, and the menu must open regardless.
const ACTIVITY_TIMEOUT: Duration = Duration::from_millis(300);

/// How long a click waits to hear whether the restart was accepted.
const RESTART_TIMEOUT: Duration = Duration::from_secs(5);

/// How long a command may wait for room on the channel.
#[cfg(unix)]
const WRITE_TIMEOUT: Duration = Duration::from_secs(1);

/// How many commands in a row may go unanswered before no more are sent. All
/// of them fit the smallest buffer either platform gives the channel, so a
/// server that stopped reading never makes the wrapper wait on a write.
const MAX_UNANSWERED: u32 = 32;

/// Why the transcode worker was not restarted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkerRestartError {
    /// The server refused.
    Refused(RestartRefusal),
    /// There is no server this wrapper started, or its channel is closed.
    NoServer,
    /// The server did not answer in time.
    NoAnswer,
}

impl WorkerRestartError {
    /// What the user is told.
    pub(crate) fn sentence(self) -> &'static str {
        match self {
            Self::Refused(RestartRefusal::TranscodingDisabled) => {
                "Transcoding is turned off for this server by SCRYER_DISABLE_TRANSCODING, so there is no worker to restart."
            }
            Self::Refused(RestartRefusal::WorkerNotInstalled) => {
                "The transcode worker is not installed. Install it in Scryer's transcoding settings."
            }
            Self::Refused(RestartRefusal::FfmpegNotInstalled) => {
                "The worker's ffmpeg is not installed. Install it in Scryer's transcoding settings."
            }
            Self::Refused(RestartRefusal::NoScratch) => {
                "Scryer has no transcode scratch folder, so its worker cannot run."
            }
            Self::Refused(RestartRefusal::SwitchedOff) => {
                "Transcoding on this computer is switched off, so there is no worker to restart."
            }
            Self::Refused(RestartRefusal::Failed) => {
                "Scryer could not restart the transcode worker. The reason is in the log."
            }
            Self::NoServer => {
                "Scryer is not running, or was not started by this app, so its transcode worker cannot be restarted from here."
            }
            Self::NoAnswer => "Scryer did not answer. The transcode worker may not have restarted.",
        }
    }
}

/// The channel to one running server.
pub(crate) struct ServerControl {
    requests: Requests,
    #[cfg(unix)]
    commands: std::os::unix::net::UnixStream,
}

/// The server's ends, kept open in this process only until it has started.
pub(crate) struct ServerEnds {
    #[cfg(windows)]
    _replies: std::io::PipeWriter,
}

impl ServerControl {
    /// Give `command` its ends of a new channel. The server runs without one
    /// when this fails; it only cannot be sent commands. [`ServerEnds`] must
    /// outlive the start and no more.
    #[cfg(unix)]
    pub(crate) fn attach(command: &mut Command) -> std::io::Result<(Self, ServerEnds)> {
        use std::os::fd::OwnedFd;
        use std::os::unix::net::UnixStream;

        let (ours, server) = UnixStream::pair()?;
        ours.set_write_timeout(Some(WRITE_TIMEOUT))?;
        let requests = Requests::reading(ours.try_clone()?)?;
        command.stdin(OwnedFd::from(server));
        Ok((
            Self {
                requests,
                commands: ours,
            },
            ServerEnds {},
        ))
    }

    /// Give `command` its reply end of a new channel. Its standard input is
    /// already a pipe. The server runs without one when this fails; it only
    /// cannot be sent commands. [`ServerEnds`] must outlive the start and no
    /// more.
    #[cfg(windows)]
    pub(crate) fn attach(command: &mut Command) -> std::io::Result<(Self, ServerEnds)> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};

        let (ours, server) = std::io::pipe()?;
        let handle = server.as_raw_handle();
        // SAFETY: `server` owns this open handle; only its flag changes. The
        // server clears the flag again before it starts anything.
        if unsafe {
            SetHandleInformation(handle as HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT)
        } == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        let requests = Requests::reading(ours)?;
        // An inherited handle has the same value in the process that inherits
        // it.
        command.env(
            crate::tray_control::REPLY_HANDLE_ENV,
            (handle as usize).to_string(),
        );
        Ok((Self { requests }, ServerEnds { _replies: server }))
    }

    /// Whether Scryer keeps a transcode worker of its own and whether a job
    /// runs on it. Anything but a clear answer counts as no worker.
    pub(crate) fn local_worker_activity(&mut self, server: &mut Child) -> LocalWorkerActivity {
        match self.request(server, TrayCommand::LocalWorkerActivity, ACTIVITY_TIMEOUT) {
            Ok(TrayReply::Activity(activity)) => activity,
            Ok(
                TrayReply::Restarted
                | TrayReply::Refused(_)
                | TrayReply::Listening
                | TrayReply::Closing,
            )
            | Err(_) => LocalWorkerActivity::Absent,
        }
    }

    /// Follows whether this server holds its address.
    pub(crate) fn listening(&self) -> ListeningWatch {
        ListeningWatch(Arc::clone(&self.requests.inbox))
    }

    pub(crate) fn restart_local_worker(
        &mut self,
        server: &mut Child,
    ) -> Result<(), WorkerRestartError> {
        restart_outcome(self.request(server, TrayCommand::RestartLocalWorker, RESTART_TIMEOUT))
    }

    #[cfg(unix)]
    fn request(
        &mut self,
        _server: &mut Child,
        command: TrayCommand,
        timeout: Duration,
    ) -> Result<TrayReply, WorkerRestartError> {
        self.requests.send(&mut self.commands, command, timeout)
    }

    #[cfg(windows)]
    fn request(
        &mut self,
        server: &mut Child,
        command: TrayCommand,
        timeout: Duration,
    ) -> Result<TrayReply, WorkerRestartError> {
        // Taken once the server was asked to shut down.
        let commands = server.stdin.as_mut().ok_or(WorkerRestartError::NoServer)?;
        self.requests.send(commands, command, timeout)
    }
}

#[cfg(unix)]
impl Drop for ServerControl {
    fn drop(&mut self) {
        // The reader holds a copy of this end, and ends with the connection.
        let _ = self.commands.shutdown(std::net::Shutdown::Both);
    }
}

fn restart_outcome(reply: Result<TrayReply, WorkerRestartError>) -> Result<(), WorkerRestartError> {
    match reply? {
        TrayReply::Restarted => Ok(()),
        TrayReply::Refused(refusal) => Err(WorkerRestartError::Refused(refusal)),
        // No answer to this command.
        TrayReply::Activity(_) | TrayReply::Listening | TrayReply::Closing => {
            Err(WorkerRestartError::NoAnswer)
        }
    }
}

/// Whether the server at the other end of one channel holds its address, as
/// that server itself last said. False again once its channel closes.
#[derive(Clone)]
pub(crate) struct ListeningWatch(Arc<Inbox>);

impl ListeningWatch {
    pub(crate) fn is_listening(&self) -> bool {
        self.0.lock().listening
    }

    /// A watch on a server that said `listening`, or that said nothing yet.
    #[cfg(test)]
    pub(crate) fn fixture(listening: bool) -> Self {
        let inbox = Inbox::default();
        inbox.lock().listening = listening;
        Self(Arc::new(inbox))
    }
}

/// Matches replies to the commands they answer.
struct Requests {
    inbox: Arc<Inbox>,
    next_id: u32,
}

#[derive(Default)]
struct Inbox {
    state: Mutex<InboxState>,
    changed: Condvar,
}

#[derive(Default)]
struct InboxState {
    latest: Option<Framed<TrayReply>>,
    /// Commands sent since the last reply of any kind.
    unanswered: u32,
    /// The server said it holds its address, and has not let it go since.
    listening: bool,
    closed: bool,
}

impl InboxState {
    fn take(&mut self, reply: Framed<TrayReply>) {
        match reply.message {
            TrayReply::Listening => self.listening = true,
            TrayReply::Closing => self.listening = false,
            // Only an answer replaces the last one, so what the server says
            // unasked never hides it from the command waiting for it.
            TrayReply::Activity(_) | TrayReply::Restarted | TrayReply::Refused(_) => {
                self.latest = Some(reply);
                self.unanswered = 0;
            }
        }
    }
}

impl Inbox {
    fn lock(&self) -> MutexGuard<'_, InboxState> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn change(&self, change: impl FnOnce(&mut InboxState)) {
        change(&mut self.lock());
        self.changed.notify_all();
    }
}

impl Requests {
    /// Read replies from `replies` on a thread that ends when the server's end
    /// closes, which its exit does.
    fn reading(replies: impl Read + Send + 'static) -> std::io::Result<Self> {
        let inbox = Arc::new(Inbox::default());
        let received = Arc::clone(&inbox);
        std::thread::Builder::new()
            .name("server-replies".into())
            .spawn(move || {
                let mut replies = BufReader::with_capacity(512, replies);
                loop {
                    match receive(&mut replies) {
                        Ok(Received::Message(reply)) => received.change(|state| state.take(reply)),
                        Ok(Received::Unknown) => {}
                        Ok(Received::Closed) | Err(_) => break,
                    }
                }
                received.change(|state| {
                    state.closed = true;
                    state.listening = false;
                });
            })?;
        Ok(Self { inbox, next_id: 0 })
    }

    /// Send `message` and wait up to `timeout` for its own reply.
    fn send(
        &mut self,
        commands: &mut impl Write,
        message: TrayCommand,
        timeout: Duration,
    ) -> Result<TrayReply, WorkerRestartError> {
        {
            let mut state = self.inbox.lock();
            if state.closed {
                return Err(WorkerRestartError::NoServer);
            }
            if state.unanswered >= MAX_UNANSWERED {
                return Err(WorkerRestartError::NoAnswer);
            }
            state.unanswered += 1;
        }
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        commands
            .write_all(Framed { id, message }.to_line().as_bytes())
            .and_then(|()| commands.flush())
            .map_err(|_| WorkerRestartError::NoServer)?;

        let answers = |state: &InboxState| state.latest.filter(|reply| reply.id == id);
        let (state, _) = self
            .inbox
            .changed
            .wait_timeout_while(self.inbox.lock(), timeout, |state| {
                answers(state).is_none() && !state.closed
            })
            .unwrap_or_else(|p| p.into_inner());
        match answers(&state) {
            Some(reply) => Ok(reply.message),
            None if state.closed => Err(WorkerRestartError::NoServer),
            None => Err(WorkerRestartError::NoAnswer),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::BufRead;

    use super::*;

    /// A failure bound only: a correct run never reaches it.
    const BOUND: Duration = Duration::from_secs(60);

    /// A server that answers each command with the lines `answer` makes of its
    /// id and word.
    fn answered_by(
        answer: impl Fn(&str, &str) -> String + Send + 'static,
    ) -> (Requests, std::io::PipeWriter) {
        let (commands, to_server) = std::io::pipe().unwrap();
        let (replies, mut from_server) = std::io::pipe().unwrap();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(commands).lines() {
                let line = line.unwrap();
                let (id, word) = line.split_once(' ').unwrap();
                if from_server.write_all(answer(id, word).as_bytes()).is_err() {
                    return;
                }
            }
        });
        (Requests::reading(replies).unwrap(), to_server)
    }

    #[test]
    fn a_command_gets_its_own_reply() {
        let (mut requests, mut commands) = answered_by(|id, word| match word {
            "local-worker-activity" => format!("{id} busy\n"),
            _ => format!("{id} restarted\n"),
        });
        for (command, reply) in [
            (
                TrayCommand::LocalWorkerActivity,
                TrayReply::Activity(LocalWorkerActivity::Busy),
            ),
            (TrayCommand::RestartLocalWorker, TrayReply::Restarted),
        ] {
            assert_eq!(requests.send(&mut commands, command, BOUND), Ok(reply));
        }
    }

    #[test]
    fn a_refusal_reaches_the_user_as_its_own_sentence() {
        let mut sentences = std::collections::HashSet::new();
        for refusal in RestartRefusal::ALL {
            let (mut requests, mut commands) =
                answered_by(move |id, _| format!("{id} {}\n", refusal.code()));
            let refused = WorkerRestartError::Refused(refusal);
            assert_eq!(
                restart_outcome(requests.send(
                    &mut commands,
                    TrayCommand::RestartLocalWorker,
                    BOUND
                )),
                Err(refused)
            );
            assert!(sentences.insert(refused.sentence()), "{refusal:?}");
        }
    }

    #[test]
    fn a_reply_to_an_earlier_command_is_not_taken_for_this_one_s() {
        let (mut requests, mut commands) = answered_by(|id, _| {
            let earlier = id.parse::<u32>().unwrap() - 1;
            format!("{earlier} idle\nnot a reply\n{id} busy\n")
        });
        assert_eq!(
            requests.send(&mut commands, TrayCommand::LocalWorkerActivity, BOUND),
            Ok(TrayReply::Activity(LocalWorkerActivity::Busy))
        );
    }

    #[test]
    fn a_server_that_goes_away_ends_the_wait() {
        let (_commands, mut to_server) = std::io::pipe().unwrap();
        let (replies, from_server) = std::io::pipe().unwrap();
        let mut requests = Requests::reading(replies).unwrap();
        drop(from_server);
        assert_eq!(
            requests.send(&mut to_server, TrayCommand::RestartLocalWorker, BOUND),
            Err(WorkerRestartError::NoServer)
        );
    }

    #[test]
    fn a_server_that_never_answers_stops_being_asked() {
        let (_replies_end, replies) = {
            let (replies, end) = std::io::pipe().unwrap();
            (end, replies)
        };
        let mut requests = Requests::reading(replies).unwrap();
        let mut sent = Vec::new();
        for _ in 0..MAX_UNANSWERED + 5 {
            assert_eq!(
                requests.send(&mut sent, TrayCommand::LocalWorkerActivity, Duration::ZERO),
                Err(WorkerRestartError::NoAnswer)
            );
        }
        assert_eq!(sent.lines().count(), MAX_UNANSWERED as usize);
        // Smaller than the smallest buffer of either platform's channel.
        assert!(sent.len() < 4096, "{}", sent.len());
    }

    #[test]
    fn a_server_listens_from_when_it_says_so_until_it_says_otherwise_or_goes_away() {
        let (replies, mut server) = std::io::pipe().unwrap();
        let requests = Requests::reading(replies).unwrap();
        let watch = ListeningWatch(Arc::clone(&requests.inbox));
        let settles = |listening: bool| {
            let (state, _) = requests
                .inbox
                .changed
                .wait_timeout_while(requests.inbox.lock(), BOUND, |state| {
                    state.listening != listening
                })
                .unwrap();
            state.listening == listening
        };
        assert!(!watch.is_listening());
        for (line, listening) in [
            ("0 listening\n", true),
            ("0 closing\n", false),
            // A server that replaces itself says it again on the same channel.
            ("0 listening\n", true),
        ] {
            server.write_all(line.as_bytes()).unwrap();
            assert!(settles(listening), "{line}");
            assert_eq!(watch.is_listening(), listening);
        }
        drop(server);
        assert!(settles(false));
        assert!(!watch.is_listening());
    }

    #[test]
    fn what_a_server_says_unasked_does_not_hide_an_answer() {
        let (mut requests, mut commands) =
            answered_by(|id, _| format!("0 listening\n{id} busy\n0 closing\n"));
        assert_eq!(
            requests.send(&mut commands, TrayCommand::LocalWorkerActivity, BOUND),
            Ok(TrayReply::Activity(LocalWorkerActivity::Busy))
        );
    }

    /// The real thing on Unix: the started process answers over its standard
    /// input, and the channel ends with it.
    #[cfg(unix)]
    #[test]
    fn a_started_server_answers_over_its_standard_input() {
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", "read id word; echo \"$id idle\" >&0; read id word"])
            .stdout(std::process::Stdio::null());
        let (mut control, ends) = ServerControl::attach(&mut command).unwrap();
        let mut server = command.spawn().unwrap();
        drop((command, ends));
        assert_eq!(
            control.requests.send(
                &mut control.commands,
                TrayCommand::LocalWorkerActivity,
                BOUND
            ),
            Ok(TrayReply::Activity(LocalWorkerActivity::Idle))
        );
        // It exits at the next command without a reply.
        assert_eq!(
            control.requests.send(
                &mut control.commands,
                TrayCommand::RestartLocalWorker,
                BOUND
            ),
            Err(WorkerRestartError::NoServer)
        );
        assert!(server.wait().is_ok());
    }
}
