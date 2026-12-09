//! Joins a finished run's pieces into one Matroska file with
//! `scryer-matroska-join`.
//!
//! The join reads the pieces and writes the output in Scryer's transcode
//! scratch. It creates only the output the queue named and deletes nothing:
//! when it fails, the queue discards the output by the exact path it
//! recorded before the join started.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::path::PathBuf;

use async_trait::async_trait;
use scryer_application::disk::{Disk, Open};
use scryer_application::transcoding::jobs::{
    AssembledFile, AssemblyFailure, AssemblyRequest, TranscodeAssembler,
};
use scryer_matroska_join::reasons::{
    TRANSCODE_JOIN_INPUT_UNREADABLE, TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
};
use scryer_matroska_join::{
    InputSource, JoinJob, JoinLimits, MetadataInput, SidePiece, TrackContinuation,
    join_without_digests,
};

/// Bytes read or written at a time: by the join from an input, and into the
/// output.
const IO_BUFFER: usize = 128 * 1024;

/// A piece or source the join reads, opened through the disk service.
struct DiskInput(PathBuf);

impl InputSource for DiskInput {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        let file = Disk::process().open_blocking(&self.0, Open::read().sequentially())?;
        Ok(Box::new(BufReader::with_capacity(IO_BUFFER, file)))
    }
}

/// The join this build ships.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatroskaJoinAssembler;

#[async_trait]
impl TranscodeAssembler for MatroskaJoinAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(&self, request: AssemblyRequest) -> Result<AssembledFile, AssemblyFailure> {
        tokio::task::spawn_blocking(move || assemble_blocking(&request))
            .await
            .unwrap_or_else(|error| {
                Err(AssemblyFailure {
                    code: None,
                    detail: format!("the join task ended early: {error}"),
                })
            })
    }
}

fn io_failure(code: &str, what: &str, error: &io::Error) -> AssemblyFailure {
    AssemblyFailure {
        code: Some(code.to_string()),
        detail: format!("{what}: {error}"),
    }
}

fn assemble_blocking(request: &AssemblyRequest) -> Result<AssembledFile, AssemblyFailure> {
    // `create_new`: the output must not exist, so nothing else is replaced.
    // Read back through the same handle for its digest.
    let file = Disk::process()
        .open_blocking(&request.output, Open::create_new().with_read_back())
        .map_err(|error| {
            io_failure(
                TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
                "creating the joined file",
                &error.into(),
            )
        })?;
    let mut sink = BufWriter::with_capacity(IO_BUFFER, file);
    if request.video_segments.is_empty() {
        // The video was copied: the side stream is the whole file.
        let side = request.side.as_ref().ok_or_else(|| AssemblyFailure {
            code: None,
            detail: "the transcode has no pieces to join".to_string(),
        })?;
        let mut input = Disk::process()
            .open_blocking(side, Open::read().sequentially())
            .map_err(|error| {
                io_failure(
                    TRANSCODE_JOIN_INPUT_UNREADABLE,
                    "reading the side stream",
                    &error.into(),
                )
            })?;
        io::copy(&mut input, &mut sink).map_err(|error| {
            io_failure(
                TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
                "copying the side stream",
                &error,
            )
        })?;
    } else {
        let side = request
            .side
            .iter()
            .map(|path| SidePiece {
                source: DiskInput(path.clone()),
                tracks: (1..=u64::from(request.side_tracks))
                    .map(|track| TrackContinuation {
                        track,
                        skip_packets: 0,
                        keep_packets: None,
                        resume_timestamp: None,
                    })
                    .collect(),
            })
            .filter(|piece| !piece.tracks.is_empty())
            .collect();
        let job: JoinJob<DiskInput> = JoinJob {
            segments: request
                .video_segments
                .iter()
                .cloned()
                .map(DiskInput)
                .collect(),
            side,
            metadata: request.metadata.as_ref().map(|m| MetadataInput {
                source: DiskInput(m.source.clone()),
                attachments: m.attachments,
            }),
            limits: JoinLimits::default(),
        };
        join_without_digests(&job, &mut sink).map_err(|error| AssemblyFailure {
            code: Some(error.reason().to_string()),
            detail: error.to_string(),
        })?;
    }
    let mut file = sink.into_inner().map_err(|error| {
        io_failure(
            TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
            "writing the joined file",
            error.error(),
        )
    })?;
    file.flush()
        .and_then(|()| file.sync_all())
        .map_err(|error| {
            io_failure(
                TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
                "writing the joined file",
                &error,
            )
        })?;
    file.rewind().map_err(|error| {
        io_failure(
            TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
            "reading the joined file",
            &error,
        )
    })?;
    digest(file).map_err(|error| {
        io_failure(
            TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
            "reading the joined file",
            &error,
        )
    })
}

fn digest(file: File) -> io::Result<AssembledFile> {
    let mut reader = BufReader::with_capacity(1 << 20, file);
    let mut hasher = blake3::Hasher::new();
    let mut size = 0u64;
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        size += read as u64;
    }
    Ok(AssembledFile {
        size,
        blake3: hasher.finalize().to_hex().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_matroska_join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("scryer-assemble-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    fn segment(first: i64, count: i64) -> Vec<u8> {
        let file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1)],
            ..Default::default()
        };
        let packets: Vec<SynthPacket> = (first..first + count)
            .map(|k| SynthPacket::simple(1, k * 40, k == first, packet_bytes(1, k as u64, 64)))
            .collect();
        file.to_bytes(&packets)
    }

    #[tokio::test]
    async fn joins_segments_and_the_side_stream_with_its_attachments() {
        let dir = scratch("join");
        let a = dir.join("r1-s0.mkv");
        let b = dir.join("r1-s1.mkv");
        let side = dir.join("r1-side.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        std::fs::write(&b, segment(5, 5)).unwrap();
        let side_file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::opus(1, 0xB1)],
            attachments: vec![(
                "synthetic.ttf".into(),
                "font/ttf".into(),
                packet_bytes(9, 0, 512),
                0xC1,
            )],
            ..Default::default()
        };
        let side_packets: Vec<SynthPacket> = (0..20)
            .map(|k| SynthPacket::simple(1, k * 20, true, packet_bytes(2, k as u64, 32)))
            .collect();
        std::fs::write(&side, side_file.to_bytes(&side_packets)).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let file = MatroskaJoinAssembler
            .assemble(AssemblyRequest {
                job_id: "synthetic-job".into(),
                video_segments: vec![a, b],
                side: Some(side),
                side_tracks: 1,
                output: output.clone(),
                metadata: None,
            })
            .await
            .expect("joined");
        let bytes = std::fs::read(&output).unwrap();
        assert_eq!(file.size, bytes.len() as u64);
        assert_eq!(file.blake3, blake3::hash(&bytes).to_hex().to_string());
        let packets = scryer_matroska_join::synth::read_packets(&bytes).unwrap();
        assert_eq!(packets.iter().filter(|p| p.track == 1).count(), 10);
        assert_eq!(packets.iter().filter(|p| p.track == 2).count(), 20);
        let font = packet_bytes(9, 0, 512);
        assert!(
            bytes
                .windows(font.len())
                .any(|window| window == font.as_slice()),
            "the side piece's attachment is carried"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn with_the_video_copied_the_side_stream_is_the_file() {
        let dir = scratch("copied");
        let side = dir.join("r1-side.mkv");
        let side_bytes: Vec<u8> = (0..IO_BUFFER * 3 + 17).map(|i| (i * 7) as u8).collect();
        std::fs::write(&side, &side_bytes).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let file = MatroskaJoinAssembler
            .assemble(AssemblyRequest {
                job_id: "synthetic-job".into(),
                video_segments: vec![],
                side: Some(side.clone()),
                side_tracks: 1,
                output: output.clone(),
                metadata: None,
            })
            .await
            .expect("copied");
        assert_eq!(std::fs::read(&output).unwrap(), side_bytes);
        assert_eq!(file.size, side_bytes.len() as u64);
        assert_eq!(file.blake3, blake3::hash(&side_bytes).to_hex().to_string());
        assert_eq!(
            std::fs::read(&side).unwrap(),
            side_bytes,
            "the side stream is read, not moved"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn with_no_side_stream_the_sources_attachments_are_carried() {
        let dir = scratch("metadata");
        let a = dir.join("r1-s0.mkv");
        let source = dir.join("synthetic-source.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        let source_file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1)],
            attachments: vec![(
                "synthetic.ttf".into(),
                "font/ttf".into(),
                packet_bytes(9, 1, 512),
                0xC2,
            )],
            ..Default::default()
        };
        std::fs::write(&source, source_file.to_bytes(&[])).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        MatroskaJoinAssembler
            .assemble(AssemblyRequest {
                job_id: "synthetic-job".into(),
                video_segments: vec![a],
                side: None,
                side_tracks: 0,
                output: output.clone(),
                metadata: Some(scryer_application::transcoding::jobs::AssemblyMetadata {
                    source: source.clone(),
                    attachments: true,
                }),
            })
            .await
            .expect("joined");
        let bytes = std::fs::read(&output).unwrap();
        let packets = scryer_matroska_join::synth::read_packets(&bytes).unwrap();
        assert_eq!(packets.len(), 5);
        let font = packet_bytes(9, 1, 512);
        assert!(
            bytes
                .windows(font.len())
                .any(|window| window == font.as_slice()),
            "the source's attachment is carried"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_join_failure_carries_the_joins_code_and_never_replaces_a_file() {
        let dir = scratch("fail");
        let a = dir.join("r1-s0.mkv");
        std::fs::write(&a, b"not matroska").unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let failure = MatroskaJoinAssembler
            .assemble(AssemblyRequest {
                job_id: "synthetic-job".into(),
                video_segments: vec![a.clone()],
                side: None,
                side_tracks: 0,
                output: output.clone(),
                metadata: None,
            })
            .await
            .expect_err("not matroska");
        assert_eq!(
            failure.code.as_deref(),
            Some(scryer_matroska_join::reasons::TRANSCODE_JOIN_NOT_MATROSKA)
        );
        // An output that already exists is never written over.
        let failure = MatroskaJoinAssembler
            .assemble(AssemblyRequest {
                job_id: "synthetic-job".into(),
                video_segments: vec![a],
                side: None,
                side_tracks: 0,
                output: output.clone(),
                metadata: None,
            })
            .await
            .expect_err("exists");
        assert_eq!(
            failure.code.as_deref(),
            Some(TRANSCODE_JOIN_OUTPUT_UNWRITABLE)
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
