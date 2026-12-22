//! The commands the desktop wrapper sends the server it started, and the
//! server's replies.
//!
//! They travel over descriptors only those two processes hold: the server's
//! standard input, and a reply end the wrapper hands over when it starts the
//! server. There is no listening surface and no token, because nothing but
//! the process that launched the server can write to it.
//!
//! One message is one line: a request id, a space, and the message's word. A
//! reply carries the id of the command it answers, so an answer that comes
//! after the wrapper stopped waiting is never taken for a later one's.
//!
//! Both `scryer` and `scryer-tray` compile this file, so the two halves of the
//! protocol cannot drift apart.

#![allow(
    dead_code,
    reason = "the wrapper writes commands and reads replies, and the server the reverse; neither binary uses both halves"
)]

use std::io::{BufRead, ErrorKind};

use scryer_application::transcoding::availability;
use scryer_application::transcoding::local_ffmpeg::refusal as local_ffmpeg;
pub(crate) use scryer_application::transcoding::local_worker::LocalWorkerActivity;
use scryer_application::transcoding::local_worker::LocalWorkerRestartRefusal;

/// The variable that names the inherited handle the server writes its replies
/// to, on Windows. The server removes it as it starts, so no process it
/// starts sees it.
pub(crate) const REPLY_HANDLE_ENV: &str = "SCRYER_TRAY_REPLY_HANDLE";

/// The longest line either side reads. Everything the protocol says fits
/// several times over; the rest of a longer line is passed over unread.
const MAX_LINE_BYTES: usize = 256;

/// What the wrapper asks of the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrayCommand {
    /// Whether Scryer keeps a transcode worker of its own, and whether a job
    /// runs on it.
    LocalWorkerActivity,
    /// Stop Scryer's own transcode worker and start it again.
    RestartLocalWorker,
}

impl TrayCommand {
    pub(crate) const ALL: [Self; 2] = [Self::LocalWorkerActivity, Self::RestartLocalWorker];

    const fn word(self) -> &'static str {
        match self {
            Self::LocalWorkerActivity => "local-worker-activity",
            Self::RestartLocalWorker => "restart-local-worker",
        }
    }
}

/// Why the server did not restart its own transcode worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RestartRefusal {
    /// The host turned transcoding off for the whole instance.
    TranscodingDisabled,
    /// No managed worker is installed.
    WorkerNotInstalled,
    /// No managed ffmpeg is installed.
    FfmpegNotInstalled,
    /// Scryer has no transcode scratch folder.
    NoScratch,
    /// Transcoding on this machine is switched off.
    SwitchedOff,
    /// The restart failed for a reason that is in the server's log.
    Failed,
}

impl RestartRefusal {
    pub(crate) const ALL: [Self; 6] = [
        Self::TranscodingDisabled,
        Self::WorkerNotInstalled,
        Self::FfmpegNotInstalled,
        Self::NoScratch,
        Self::SwitchedOff,
        Self::Failed,
    ];

    /// The code the restart action refuses with, which is also the word on
    /// the wire.
    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::TranscodingDisabled => availability::refusal::DISABLED_BY_ENVIRONMENT,
            Self::WorkerNotInstalled => local_ffmpeg::worker::NOT_INSTALLED,
            Self::FfmpegNotInstalled => local_ffmpeg::NOT_INSTALLED,
            Self::NoScratch => LocalWorkerRestartRefusal::NoScratch.code(),
            Self::SwitchedOff => LocalWorkerRestartRefusal::SwitchedOff.code(),
            Self::Failed => "TRANSCODE_LOCAL_WORKER_RESTART_FAILED",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|refusal| refusal.code() == code)
    }
}

/// What the server answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrayReply {
    Activity(LocalWorkerActivity),
    /// The restart was accepted and is being carried out.
    Restarted,
    Refused(RestartRefusal),
}

impl TrayReply {
    pub(crate) const ALL: [Self; 10] = [
        Self::Activity(LocalWorkerActivity::Absent),
        Self::Activity(LocalWorkerActivity::Idle),
        Self::Activity(LocalWorkerActivity::Busy),
        Self::Restarted,
        Self::Refused(RestartRefusal::TranscodingDisabled),
        Self::Refused(RestartRefusal::WorkerNotInstalled),
        Self::Refused(RestartRefusal::FfmpegNotInstalled),
        Self::Refused(RestartRefusal::NoScratch),
        Self::Refused(RestartRefusal::SwitchedOff),
        Self::Refused(RestartRefusal::Failed),
    ];

    const fn word(self) -> &'static str {
        match self {
            Self::Activity(LocalWorkerActivity::Absent) => "absent",
            Self::Activity(LocalWorkerActivity::Idle) => "idle",
            Self::Activity(LocalWorkerActivity::Busy) => "busy",
            Self::Restarted => "restarted",
            Self::Refused(refusal) => refusal.code(),
        }
    }
}

/// A message with one word on the wire.
pub(crate) trait Message: Copy + Sized {
    fn to_word(self) -> &'static str;
    /// `None` for a word this side does not know.
    fn from_word(word: &str) -> Option<Self>;
}

impl Message for TrayCommand {
    fn to_word(self) -> &'static str {
        self.word()
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.word() == word)
    }
}

impl Message for TrayReply {
    fn to_word(self) -> &'static str {
        self.word()
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reply| reply.word() == word)
    }
}

/// A message and the id of the request it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Framed<M> {
    pub(crate) id: u32,
    pub(crate) message: M,
}

impl<M: Message> Framed<M> {
    pub(crate) fn to_line(self) -> String {
        format!("{} {}\n", self.id, self.message.to_word())
    }

    /// `None` for a line that is not a message this side knows.
    fn from_line(line: &[u8]) -> Option<Self> {
        let (id, word) = std::str::from_utf8(line).ok()?.split_once(' ')?;
        Some(Self {
            id: id.parse().ok()?,
            message: M::from_word(word)?,
        })
    }
}

/// What came next on the channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Received<M> {
    Message(Framed<M>),
    /// A line that is no known message, or is too long to be one.
    Unknown,
    /// The other side closed its end.
    Closed,
}

/// Read the next line. Never holds more than [`MAX_LINE_BYTES`] of it, and
/// takes a last line without its line end for no message: its writer went away
/// before finishing it.
pub(crate) fn receive<M: Message>(input: &mut impl BufRead) -> std::io::Result<Received<M>> {
    let mut line = Vec::new();
    let mut overlong = false;
    loop {
        let chunk = match input.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if chunk.is_empty() {
            return Ok(Received::Closed);
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let part = chunk.get(..end.unwrap_or(chunk.len())).unwrap_or(chunk);
        overlong = overlong || line.len().saturating_add(part.len()) > MAX_LINE_BYTES;
        if !overlong {
            line.extend_from_slice(part);
        }
        let read = part.len().saturating_add(usize::from(end.is_some()));
        input.consume(read);
        if end.is_some() {
            let message = (!overlong).then(|| Framed::from_line(&line)).flatten();
            return Ok(message.map_or(Received::Unknown, Received::Message));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor, Read};

    use super::*;

    fn all<M: Message>(input: impl Read) -> Vec<Received<M>> {
        // One byte at a time, so every line is also a split read.
        let mut input = BufReader::with_capacity(1, input);
        let mut received = Vec::new();
        loop {
            let next = receive(&mut input).expect("read");
            let closed = matches!(next, Received::Closed);
            received.push(next);
            if closed {
                return received;
            }
        }
    }

    fn round_trips<M: Message + PartialEq + std::fmt::Debug>(messages: &[M]) {
        let words: std::collections::HashSet<_> = messages.iter().map(|m| m.to_word()).collect();
        assert_eq!(words.len(), messages.len(), "two messages share a word");
        for (id, message) in (u32::MAX - 20..).zip(messages) {
            let sent = Framed {
                id,
                message: *message,
            };
            let line = sent.to_line();
            assert!(line.len() <= MAX_LINE_BYTES, "{line}");
            assert_eq!(
                all(Cursor::new(line)),
                [Received::Message(sent), Received::Closed]
            );
        }
    }

    #[test]
    fn every_message_reads_back_as_itself() {
        round_trips(&TrayCommand::ALL);
        round_trips(&TrayReply::ALL);
    }

    #[test]
    fn every_refusal_is_a_reply_and_reads_back_from_its_code() {
        for refusal in RestartRefusal::ALL {
            assert_eq!(RestartRefusal::from_code(refusal.code()), Some(refusal));
            assert!(TrayReply::ALL.contains(&TrayReply::Refused(refusal)));
        }
        for refusal in LocalWorkerRestartRefusal::ALL {
            assert!(RestartRefusal::from_code(refusal.code()).is_some());
        }
        assert_eq!(RestartRefusal::from_code("SOMETHING_ELSE"), None);
    }

    #[test]
    fn a_line_that_is_no_message_is_passed_over() {
        let known = Framed {
            id: 7,
            message: TrayCommand::RestartLocalWorker,
        };
        let mut input = Vec::new();
        for line in [
            &b"\n"[..],
            b"restart-local-worker\n",
            b"7 restart\n",
            b"7 restart-local-worker now\n",
            b"-1 restart-local-worker\n",
            b"4294967296 restart-local-worker\n",
            b"7 \xff\xfe\n",
        ] {
            input.extend_from_slice(line);
        }
        input.extend_from_slice(known.to_line().as_bytes());
        let mut expected = vec![Received::Unknown; 7];
        expected.extend([Received::Message(known), Received::Closed]);
        assert_eq!(all(Cursor::new(input)), expected);
    }

    #[test]
    fn an_overlong_line_is_passed_over_and_the_next_one_read() {
        let known = Framed {
            id: 1,
            message: TrayCommand::LocalWorkerActivity,
        };
        // It ends in a command, which must not be read as one.
        let overlong = std::io::repeat(b'x').take(1024 * 1024);
        let input = overlong
            .chain(Cursor::new(b"\n".to_vec()))
            .chain(Cursor::new(known.to_line()));
        assert_eq!(
            all(input),
            [
                Received::Unknown,
                Received::Message(known),
                Received::Closed
            ]
        );
    }

    #[test]
    fn a_line_without_its_end_is_not_a_message() {
        assert_eq!(
            all::<TrayCommand>(Cursor::new("1 restart-local-worker")),
            [Received::Closed]
        );
    }

    #[test]
    fn an_interrupted_read_is_tried_again_and_a_failed_one_reported() {
        struct Steps(Vec<std::io::Result<Vec<u8>>>);
        impl Read for Steps {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                let bytes = self.0.remove(0)?;
                buffer[..bytes.len()].copy_from_slice(&bytes);
                Ok(bytes.len())
            }
        }
        let mut input = BufReader::new(Steps(vec![
            Err(ErrorKind::Interrupted.into()),
            Ok(b"3 local-worker-activity\n".to_vec()),
            Err(ErrorKind::BrokenPipe.into()),
        ]));
        assert_eq!(
            receive(&mut input).expect("read"),
            Received::Message(Framed {
                id: 3,
                message: TrayCommand::LocalWorkerActivity
            })
        );
        assert_eq!(
            receive::<TrayCommand>(&mut input).unwrap_err().kind(),
            ErrorKind::BrokenPipe
        );
    }
}
