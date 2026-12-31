//! The server's end of the channel to the desktop wrapper that started it.
//!
//! A server nobody supervises has no such channel: its standard input is a
//! terminal, a null device or closed, and is never read. Being supervised
//! alone is not enough either; the input must also be the kind of descriptor
//! the wrapper hands over.
//!
//! On Windows the end of the input is also the wrapper's request to shut
//! down, since a windowless process cannot be sent a console event. On Unix
//! that request is `SIGTERM`, and the end of the input only ends the commands.

use std::future::Future;
use std::io::{BufReader, Read, Write};
use std::sync::{Arc, Mutex, PoisonError};

use scryer_application::transcoding::local_worker::LocalWorkerActivity;
use scryer_application::{AppUseCase, identity};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::tray_control::{
    Framed, Received, RestartRefusal, TrayCommand, TrayReply, UNASKED_ID, receive,
};

/// How many commands wait for an answer. The wrapper sends one at a time and
/// waits for it, so more than a few means nothing takes them yet.
const MAX_PENDING_COMMANDS: usize = 8;

/// How long a reply may wait for the wrapper to make room for it.
#[cfg(unix)]
const REPLY_WRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

/// What the end of the wrapper's input asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputEnd {
    #[cfg_attr(
        all(unix, not(test)),
        expect(
            dead_code,
            reason = "only a Windows server is stopped by the end of its input"
        )
    )]
    ShutsDown,
    #[cfg_attr(
        windows,
        allow(dead_code, reason = "the wrapper stops a Unix server with a signal")
    )]
    EndsCommands,
}

type Input = Box<dyn Read + Send>;
/// The wrapper's reply end. Answers and what the server says unasked share it,
/// one whole line at a time.
type Replies = Arc<Mutex<Box<dyn Write + Send>>>;

/// How long the server waits for the wrapper to take an unasked line.
const NOTICE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

fn replies_to(writer: impl Write + Send + 'static) -> Replies {
    Arc::new(Mutex::new(Box::new(writer)))
}

/// Write one line, off the async runtime: the wrapper may not be reading, and
/// the write then waits.
async fn say(replies: &Replies, line: Framed<TrayReply>) -> std::io::Result<()> {
    let replies = Arc::clone(replies);
    tokio::task::spawn_blocking(move || {
        let mut replies = replies.lock().unwrap_or_else(PoisonError::into_inner);
        replies.write_all(line.to_line().as_bytes())?;
        replies.flush()
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Tells the wrapper whether this server holds its listening address, so the
/// wrapper never takes another program on that address for it.
#[derive(Clone)]
pub(crate) struct ListenerNotice {
    replies: Option<Replies>,
}

impl ListenerNotice {
    /// Call once the address is bound.
    pub(crate) async fn listening(&self) {
        self.tell(TrayReply::Listening).await;
    }

    /// Call before the listener closes.
    pub(crate) async fn closing(&self) {
        self.tell(TrayReply::Closing).await;
    }

    async fn tell(&self, message: TrayReply) {
        let Some(replies) = &self.replies else {
            return;
        };
        let line = Framed {
            id: UNASKED_ID,
            message,
        };
        // Startup and shutdown never wait on a wrapper that stopped reading.
        let told = tokio::time::timeout(NOTICE_TIMEOUT, say(replies, line))
            .await
            .unwrap_or_else(|elapsed| Err(elapsed.into()));
        if let Err(error) = told {
            tracing::warn!(%error, ?message, "could not tell the tray about the listener");
        }
    }
}

/// The channel as this process was started with it.
pub(crate) struct TrayChannel {
    input: Option<(Input, InputEnd)>,
    /// `None` when the input carries no commands, so none is ever acted on.
    replies: Option<Replies>,
}

impl TrayChannel {
    /// Take the channel this process inherited, if a wrapper started it.
    ///
    /// Call once, before any other thread runs: it takes the reply handle's
    /// variable out of the environment.
    pub(crate) fn inherited() -> Self {
        let supervised = std::env::var("SCRYER_TRAY_SUPERVISED").as_deref() == Ok("1");
        platform::inherited(supervised)
    }

    const fn none() -> Self {
        Self {
            input: None,
            replies: None,
        }
    }

    /// What tells the wrapper about this server's listener.
    pub(crate) fn listener_notice(&self) -> ListenerNotice {
        ListenerNotice {
            replies: self.replies.clone(),
        }
    }

    /// The half that reads the input, and the half that carries the commands
    /// out.
    pub(crate) fn split(self) -> (TrayInput, TrayCommandRunner) {
        let (sender, commands) = mpsc::channel(MAX_PENDING_COMMANDS);
        let commands_to = self.replies.is_some().then_some(sender);
        (
            TrayInput {
                input: self.input,
                commands: commands_to,
            },
            TrayCommandRunner {
                commands,
                replies: self.replies,
            },
        )
    }
}

/// Reads what the wrapper sends.
pub(crate) struct TrayInput {
    input: Option<(Input, InputEnd)>,
    commands: Option<mpsc::Sender<Framed<TrayCommand>>>,
}

impl TrayInput {
    /// Listen for the wrapper until it closes its end.
    ///
    /// A read of the input cannot be cancelled, so it has a thread of its own:
    /// it holds no Tokio worker, and a shutdown another signal started does
    /// not wait for it. The thread ends with the input or with the process.
    pub(crate) fn listen(self, shutdown: CancellationToken) {
        let Some((input, end)) = self.input else {
            return;
        };
        let commands = self.commands;
        if let Err(error) = std::thread::Builder::new()
            .name("tray-control".into())
            .spawn(move || match forward_commands(input, commands.as_ref()) {
                Ok(()) => match end {
                    InputEnd::ShutsDown => {
                        tracing::info!("tray closed its control pipe, shutting down");
                        shutdown.cancel();
                    }
                    InputEnd::EndsCommands => {
                        tracing::debug!("tray closed its control channel");
                    }
                },
                Err(error) => tracing::warn!(%error, "tray control pipe failed"),
            })
        {
            tracing::warn!(%error, "could not start the tray control listener");
        }
    }
}

/// Pass on each command until the input ends. Everything else is dropped, and
/// the first line of each kind dropped is logged, never what it held.
fn forward_commands(
    input: impl Read,
    commands: Option<&mpsc::Sender<Framed<TrayCommand>>>,
) -> std::io::Result<()> {
    let mut input = BufReader::with_capacity(512, input);
    let mut unknown_logged = false;
    let mut unhandled_logged = false;
    loop {
        match receive(&mut input)? {
            Received::Closed => return Ok(()),
            Received::Unknown => {
                if !std::mem::replace(&mut unknown_logged, true) {
                    tracing::warn!("ignored an unknown line on the tray control channel");
                }
            }
            Received::Message(command) => {
                // Never waits: the end of the input behind this command must
                // be seen however long the ones before it take.
                let taken = commands.is_some_and(|commands| commands.try_send(command).is_ok());
                if !taken && !std::mem::replace(&mut unhandled_logged, true) {
                    tracing::warn!("ignored a tray command that nothing could take");
                }
            }
        }
    }
}

/// What a command does.
pub(crate) trait TrayActions: Send + Sync {
    fn local_worker_activity(&self) -> impl Future<Output = LocalWorkerActivity> + Send;
    fn restart_local_worker(&self) -> impl Future<Output = Result<(), RestartRefusal>> + Send;
}

/// Scryer's own actions, the same ones its API calls.
///
/// They run as Scryer itself, with no user's permission checked: only the
/// process that launched this one can write to the channel, and it already
/// decides whether this process runs at all.
impl TrayActions for AppUseCase {
    async fn local_worker_activity(&self) -> LocalWorkerActivity {
        match self
            .transcode_local_worker_activity(&identity::scryer_caller())
            .await
        {
            Ok(activity) => activity,
            Err(error) => {
                tracing::warn!(%error, "could not read the local transcode worker for the tray");
                LocalWorkerActivity::Absent
            }
        }
    }

    async fn restart_local_worker(&self) -> Result<(), RestartRefusal> {
        match self
            .restart_transcode_local_worker(&identity::scryer_caller())
            .await
        {
            Ok(_) => Ok(()),
            Err(error) => {
                tracing::warn!(%error, "the tray's restart of the local transcode worker was refused");
                Err(RestartRefusal::of(&error))
            }
        }
    }
}

/// Carries out the wrapper's commands, one at a time and each once.
pub(crate) struct TrayCommandRunner {
    commands: mpsc::Receiver<Framed<TrayCommand>>,
    replies: Option<Replies>,
}

impl TrayCommandRunner {
    /// Run until `stop`, or until the wrapper is gone.
    ///
    /// A stop may drop a command under way. That loses its reply and nothing
    /// else: a restart that was accepted is carried out by a task of its own,
    /// and the shutdown that stops this also stops the worker.
    pub(crate) async fn run(mut self, actions: impl TrayActions, stop: CancellationToken) {
        let Some(replies) = self.replies.take() else {
            return;
        };
        let serve = async {
            while let Some(Framed { id, message }) = self.commands.recv().await {
                let message = match message {
                    TrayCommand::LocalWorkerActivity => {
                        TrayReply::Activity(actions.local_worker_activity().await)
                    }
                    TrayCommand::RestartLocalWorker => match actions.restart_local_worker().await {
                        Ok(()) => TrayReply::Restarted,
                        Err(refusal) => TrayReply::Refused(refusal),
                    },
                };
                if let Err(error) = say(&replies, Framed { id, message }).await {
                    tracing::debug!(%error, "the tray no longer reads replies");
                    return;
                }
            }
        };
        tokio::select! {
            () = stop.cancelled() => {}
            () = serve => {}
        }
    }
}

#[cfg(unix)]
mod platform {
    use std::os::fd::{AsFd, OwnedFd};
    use std::os::unix::net::UnixStream;

    use super::{InputEnd, REPLY_WRITE_TIMEOUT, TrayChannel};

    pub(super) fn inherited(supervised: bool) -> TrayChannel {
        if !supervised {
            return TrayChannel::none();
        }
        // A copy, so standard input itself stays open across a restart, which
        // replaces this process's image and keeps the channel. The copy is
        // closed there, and in every process this one starts.
        let Some(stream) = std::io::stdin()
            .as_fd()
            .try_clone_to_owned()
            .ok()
            .and_then(wrapper_stream)
        else {
            return TrayChannel::none();
        };
        channel(stream).unwrap_or(TrayChannel::none())
    }

    pub(super) fn channel(stream: UnixStream) -> Option<TrayChannel> {
        stream.set_write_timeout(Some(REPLY_WRITE_TIMEOUT)).ok()?;
        let replies = stream.try_clone().ok()?;
        Some(TrayChannel {
            input: Some((Box::new(stream), InputEnd::EndsCommands)),
            replies: Some(super::replies_to(replies)),
        })
    }

    /// The wrapper's end-to-end connection: one of a pair of unnamed local
    /// sockets. A terminal, a pipe, a file, a null device and a network socket
    /// are none.
    pub(super) fn wrapper_stream(input: OwnedFd) -> Option<UnixStream> {
        // Anything but a local socket has no local peer address to give.
        let stream = UnixStream::from(input);
        stream.peer_addr().ok()?.is_unnamed().then_some(stream)
    }
}

#[cfg(windows)]
mod platform {
    use std::fs::File;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};

    use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType};

    use super::{InputEnd, TrayChannel};
    use crate::tray_control::REPLY_HANDLE_ENV;

    pub(super) fn inherited(supervised: bool) -> TrayChannel {
        let handle = std::env::var(REPLY_HANDLE_ENV).ok();
        // SAFETY: `TrayChannel::inherited` runs before any other thread does,
        // so nothing reads the environment meanwhile.
        unsafe { std::env::remove_var(REPLY_HANDLE_ENV) };
        if !supervised {
            return TrayChannel::none();
        }
        let stdin = std::io::stdin();
        let replies = is_pipe(stdin.as_raw_handle())
            .then(|| handle.as_deref().and_then(take_reply_end))
            .flatten();
        TrayChannel {
            // Whatever it is, its end is the request to shut down.
            input: Some((Box::new(stdin), InputEnd::ShutsDown)),
            replies: replies.map(super::replies_to),
        }
    }

    fn is_pipe(handle: RawHandle) -> bool {
        // SAFETY: The call only reads the handle's type, and answers "unknown"
        // for a value that is no open handle.
        unsafe { GetFileType(handle as HANDLE) == FILE_TYPE_PIPE }
    }

    /// Take ownership of the write end the wrapper passed in `value`.
    fn take_reply_end(value: &str) -> Option<File> {
        let handle = value.parse::<usize>().ok()? as RawHandle;
        let standard = [
            std::io::stdin().as_raw_handle(),
            std::io::stdout().as_raw_handle(),
            std::io::stderr().as_raw_handle(),
        ];
        if standard.contains(&handle) || !is_pipe(handle) {
            return None;
        }
        // Processes this one starts must not hold the wrapper's pipe open.
        // SAFETY: The handle was just found open; this changes only its flag.
        if unsafe { SetHandleInformation(handle as HANDLE, HANDLE_FLAG_INHERIT, 0) } == 0 {
            return None;
        }
        // SAFETY: The wrapper that started this process, which the variable
        // and the supervision mark come from, made this handle inheritable for
        // it alone. It is an open pipe, none of the standard handles, and no
        // code has run yet that could have opened or taken it.
        Some(unsafe { File::from_raw_handle(handle) })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;

    /// A failure bound only: a correct run never reaches it.
    const BOUND: Duration = Duration::from_secs(60);

    struct Fake {
        restarts: Arc<AtomicUsize>,
        reads: Arc<AtomicUsize>,
        restart: Result<(), RestartRefusal>,
    }

    impl Fake {
        fn answering(restart: Result<(), RestartRefusal>) -> Self {
            Self {
                restarts: Arc::default(),
                reads: Arc::default(),
                restart,
            }
        }
    }

    impl TrayActions for Fake {
        async fn local_worker_activity(&self) -> LocalWorkerActivity {
            self.reads.fetch_add(1, Ordering::SeqCst);
            LocalWorkerActivity::Busy
        }

        async fn restart_local_worker(&self) -> Result<(), RestartRefusal> {
            self.restarts.fetch_add(1, Ordering::SeqCst);
            self.restart
        }
    }

    #[derive(Clone, Default)]
    struct Written(Arc<Mutex<Vec<u8>>>);

    impl Written {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    impl Write for Written {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Send `input` through a whole channel and return the replies.
    async fn served(input: &str, actions: Fake) -> String {
        let written = Written::default();
        let channel = TrayChannel {
            input: Some((
                Box::new(Cursor::new(input.to_owned())),
                InputEnd::EndsCommands,
            )),
            replies: Some(replies_to(written.clone())),
        };
        let (input, runner) = channel.split();
        input.listen(CancellationToken::new());
        // The input ends, so the runner does.
        tokio::time::timeout(BOUND, runner.run(actions, CancellationToken::new()))
            .await
            .expect("the runner ends with its input");
        written.text()
    }

    #[tokio::test]
    async fn each_command_runs_its_action_once_and_is_answered_by_id() {
        let fake = Fake::answering(Ok(()));
        let (restarts, reads) = (fake.restarts.clone(), fake.reads.clone());
        let replies = served(
            "1 local-worker-activity\nnot a command\n2 restart-local-worker\n",
            fake,
        )
        .await;
        assert_eq!(replies, "1 busy\n2 restarted\n");
        assert_eq!(restarts.load(Ordering::SeqCst), 1);
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn the_wrapper_hears_when_the_server_holds_its_address_and_when_it_lets_go() {
        let written = Written::default();
        let channel = TrayChannel {
            input: None,
            replies: Some(replies_to(written.clone())),
        };
        let notice = channel.listener_notice();
        notice.listening().await;
        assert_eq!(written.text(), "0 listening\n");
        notice.closing().await;
        assert_eq!(written.text(), "0 listening\n0 closing\n");
    }

    #[tokio::test]
    async fn a_refusal_is_relayed_as_its_code() {
        for refusal in RestartRefusal::ALL {
            let replies = served("9 restart-local-worker\n", Fake::answering(Err(refusal))).await;
            assert_eq!(replies, format!("9 {}\n", refusal.code()));
        }
    }

    #[tokio::test]
    async fn a_stop_ends_the_runner_while_the_wrapper_is_still_there() {
        let (sender, commands) = mpsc::channel(1);
        let runner = TrayCommandRunner {
            commands,
            replies: Some(replies_to(Written::default())),
        };
        let stop = CancellationToken::new();
        stop.cancel();
        tokio::time::timeout(BOUND, runner.run(Fake::answering(Ok(())), stop))
            .await
            .expect("stopped");
        assert!(sender.is_closed());
    }

    async fn shut_down_by_end_of_input(end: InputEnd) -> bool {
        let channel = TrayChannel {
            input: Some((Box::new(Cursor::new("ignored input")), end)),
            replies: Some(replies_to(Written::default())),
        };
        let (input, runner) = channel.split();
        let shutdown = CancellationToken::new();
        let commands = input.commands.clone().expect("commands are carried");
        input.listen(shutdown.clone());
        // Both the reader and this test hold a sender, so the runner's end is
        // no signal here; the reader's own is.
        if end == InputEnd::ShutsDown {
            tokio::time::timeout(BOUND, shutdown.cancelled())
                .await
                .expect("the end of the input shuts down");
        } else {
            drop(commands);
            tokio::time::timeout(
                BOUND,
                runner.run(Fake::answering(Ok(())), CancellationToken::new()),
            )
            .await
            .expect("the reader ended");
        }
        shutdown.is_cancelled()
    }

    #[tokio::test]
    async fn the_end_of_the_input_shuts_down_only_where_it_is_the_request() {
        assert!(shut_down_by_end_of_input(InputEnd::ShutsDown).await);
        assert!(!shut_down_by_end_of_input(InputEnd::EndsCommands).await);
    }

    #[test]
    fn commands_nothing_takes_do_not_hold_up_the_end_of_the_input() {
        let many = "1 restart-local-worker\n".repeat(MAX_PENDING_COMMANDS * 4);
        let (sender, mut commands) = mpsc::channel(MAX_PENDING_COMMANDS);
        forward_commands(Cursor::new(many.clone()), Some(&sender)).expect("read to its end");
        drop(sender);
        let mut queued = 0;
        while commands.try_recv().is_ok() {
            queued += 1;
        }
        assert_eq!(queued, MAX_PENDING_COMMANDS);
        // An input that carries no commands is read to its end all the same.
        forward_commands(Cursor::new(many), None).expect("read to its end");
    }

    #[test]
    fn a_failed_read_is_reported_and_is_not_the_end_of_the_input() {
        struct Failed;
        impl Read for Failed {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
        }
        assert_eq!(
            forward_commands(Failed, None).unwrap_err().kind(),
            std::io::ErrorKind::BrokenPipe
        );
    }

    #[cfg(unix)]
    #[test]
    fn only_the_wrapper_s_own_kind_of_input_carries_commands() {
        use std::os::fd::OwnedFd;
        use std::os::unix::net::{UnixListener, UnixStream};

        let null = std::fs::File::open("/dev/null").unwrap();
        assert!(platform::wrapper_stream(null.into()).is_none());
        let file = tempfile::tempfile().unwrap();
        assert!(platform::wrapper_stream(file.into()).is_none());
        let (pipe, _pipe_writer) = std::io::pipe().unwrap();
        assert!(platform::wrapper_stream(pipe.into()).is_none());

        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let network = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        assert!(platform::wrapper_stream(network.into()).is_none());

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("s");
        let _listener = UnixListener::bind(&path).unwrap();
        let named = UnixStream::connect(&path).unwrap();
        assert!(platform::wrapper_stream(OwnedFd::from(named)).is_none());

        let (ours, _theirs) = UnixStream::pair().unwrap();
        assert!(platform::wrapper_stream(ours.into()).is_some());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_command_is_answered_over_the_connection_it_came_by() {
        use std::io::BufRead;

        let (server, mut wrapper) = std::os::unix::net::UnixStream::pair().unwrap();
        wrapper.set_read_timeout(Some(BOUND)).unwrap();
        let (input, runner) = platform::channel(server).expect("a channel").split();
        input.listen(CancellationToken::new());
        let stop = CancellationToken::new();
        let running = tokio::spawn(runner.run(Fake::answering(Ok(())), stop.clone()));
        let reply = tokio::task::spawn_blocking(move || {
            wrapper.write_all(b"5 restart-local-worker\n").unwrap();
            let mut reply = String::new();
            std::io::BufReader::new(&wrapper)
                .read_line(&mut reply)
                .unwrap();
            (reply, wrapper)
        })
        .await
        .unwrap();
        assert_eq!(reply.0, "5 restarted\n");
        stop.cancel();
        tokio::time::timeout(BOUND, running)
            .await
            .expect("stopped")
            .unwrap();
    }

    #[test]
    fn a_server_nobody_supervises_has_no_channel() {
        let channel = platform::inherited(false);
        assert!(channel.input.is_none());
        assert!(channel.replies.is_none());
    }
}
