//! A worker's side of the link, made up: what it says of itself, its
//! handshake and its requests, over any stream.

use std::time::Duration;

use scryer_interface_transcode_link::bytes::Bytes;
use scryer_interface_transcode_link::h2;
use scryer_interface_transcode_link::link as scryer_transcode_link;
use scryer_transcode_link::accept::h2_client_builder;
use scryer_transcode_link::api::{REASON_HEADER, Route};
use scryer_transcode_link::body::send_all;
use scryer_transcode_link::checkin::{
    CheckIn, CodecEntry, Ffmpeg, FfmpegBuild, FfmpegCapabilities, FfmpegRelease, FfmpegSource,
    GpuDevice, GpuVendor, Hardware, HwProbe, LibVersion, LibraryVersion, Licence, Listing,
    MediaKind, ProbeFailure, ProbeKind, Problem, Runtime, RuntimeEvidence, RuntimeKind,
    ScratchConfig, ScratchStatus, Status, System, WriteTest,
};
use scryer_transcode_link::handshake::{ClientHello, CorePin, client_handshake};
use scryer_transcode_link::messages::HwFamily;
use scryer_transcode_link::version::{Distribution, HelloFacts, Platform, ProtocolRange, Semver};
use scryer_transcode_link::{ErrorKind, Identity};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::task::JoinHandle;

/// A bound on every wait; a correct run never comes near it.
pub(super) const BOUND: Duration = Duration::from_secs(30);

pub(super) fn facts() -> HelloFacts {
    HelloFacts {
        worker_version: Semver::this_build(),
        platform: Platform::this_build(),
        distribution: Distribution::Standalone,
    }
}

pub(super) fn status(rev: u64, health: Vec<Problem>) -> Status {
    Status {
        checkin_rev: rev,
        seq: Default::default(),
        jobs: Vec::new(),
        uptime_s: 1,
        memory_available_bytes: Some(1 << 32),
        scratch: ScratchStatus {
            total_bytes: Some(1 << 40),
            free_bytes: Some(1 << 39),
            below_floor: false,
            spill_bytes: 0,
            kept_bytes: 0,
            write_test: Some(WriteTest {
                age_s: 1,
                failure: None,
            }),
        },
        probes_age_s: Some(1),
        job: Default::default(),
        health,
        parked_jobs: Vec::new(),
        parked_total: 0,
    }
}

pub(super) fn capabilities() -> FfmpegCapabilities {
    FfmpegCapabilities {
        decoders: vec![CodecEntry {
            name: "hevc".into(),
            kind: MediaKind::Video,
            frame_threads: true,
            codec: Some("hevc".into()),
            description: "HEVC (High Efficiency Video Coding)".into(),
            ..CodecEntry::default()
        }],
        encoders: vec![CodecEntry {
            name: "hevc_vaapi".into(),
            kind: MediaKind::Video,
            hardware: true,
            family: Some(HwFamily::Vaapi),
            ..CodecEntry::default()
        }],
        video_encoders: vec![
            serde_json::from_value(serde_json::json!({
                "name": "libsvtav1",
                "encoder": "svt_av1",
                "pixel_formats": ["yuv420p", "yuv420p10le"],
                "bit_depths": [8, 10],
            }))
            .expect("a video encoder detail"),
        ],
        demuxers: vec!["matroska,webm".into()],
        muxers: vec!["matroska".into()],
        filters: vec!["scale_vaapi".into()],
        bitstream_filters: vec!["hevc_mp4toannexb".into()],
        input_protocols: vec!["file".into()],
        output_protocols: vec!["file".into()],
        build: FfmpegBuild {
            configuration: vec!["--enable-gpl".into(), "--enable-version3".into()],
            libraries: vec![LibraryVersion {
                name: "libavcodec".into(),
                built: Some(LibVersion {
                    major: 62,
                    minor: 28,
                    micro: 101,
                }),
                linked: None,
            }],
            licence: Licence::Gpl3OrLater,
            compiler: Some("gcc 14.2.0".into()),
        },
        unavailable: vec![Listing::EncoderHelp],
    }
}

pub(super) fn check_in() -> CheckIn {
    let facts = facts();
    CheckIn {
        rev: 1,
        worker_name: None,
        worker_version: facts.worker_version,
        protocol: ProtocolRange::OURS,
        distribution: facts.distribution,
        runtime: Runtime {
            kind: RuntimeKind::Native,
            evidence: RuntimeEvidence::None,
        },
        system: System {
            os: facts.platform.os,
            os_name: Some("Synthetic OS".into()),
            os_version: Some("1".into()),
            kernel: None,
            arch: facts.platform.arch,
            cpu_model: Some("Synthetic CPU".into()),
            cpu_threads: 8,
            memory_total_bytes: Some(1 << 34),
            memory_limit_bytes: None,
        },
        ffmpeg: Ffmpeg {
            found: true,
            version: Some("ffmpeg version n8.1".into()),
            release: Some(FfmpegRelease { major: 8, minor: 1 }),
            source: FfmpegSource::Operator,
            encoders: vec!["libsvtav1".into(), "libopus".into()],
            capabilities: capabilities(),
            fork: None,
        },
        hardware: Hardware {
            devices: vec![GpuDevice {
                families: vec![HwFamily::Vaapi],
                vendor: GpuVendor::Intel,
                vendor_id: Some(0x8086),
                device_id: Some(0x56a0),
                driver: Some("i915".into()),
                encoders: vec!["hevc_vaapi".into()],
                decoders: Vec::new(),
                ..GpuDevice::new("gpu0")
            }],
            probes: vec![
                HwProbe {
                    kind: ProbeKind::Encode,
                    name: "hevc_vaapi".into(),
                    family: HwFamily::Vaapi,
                    device: Some("gpu0".into()),
                    failure: None,
                },
                HwProbe {
                    kind: ProbeKind::Encode,
                    name: "av1_nvenc".into(),
                    family: HwFamily::Nvenc,
                    device: None,
                    failure: Some(ProbeFailure::ExitedNonZero),
                },
            ],
            hwaccels: vec!["vaapi".into(), "cuda".into()],
            encoder_depths: Vec::new(),
        },
        hardware_only: false,
        cache_ram_cap_bytes: 1 << 30,
        scratch: ScratchConfig {
            label: None,
            floor_bytes: 1 << 30,
        },
        status: status(1, Vec::new()),
        pass_fields: every_pass_field(),
        trials: false,
        optical: None,
        optical_off: false,
        key_files_held: None,
    }
}

/// Every pass field this build knows, as a current worker names them.
pub(super) fn every_pass_field() -> Vec<String> {
    scryer_interface_transcode_link::command::fields::ALL
        .iter()
        .map(|field| field.to_string())
        .collect()
}

/// One connected worker: its h2 handle and the task driving the connection,
/// which ends when Scryer closes it.
pub(super) struct Connected {
    pub(super) send: h2::client::SendRequest<Bytes>,
    pub(super) driver: JoinHandle<()>,
    pub(super) core_public: Vec<u8>,
}

/// Shake hands over `io` and open the h2 connection on it.
pub(super) async fn connect_over<S>(
    io: S,
    me: &Identity,
    pin: &CorePin,
    token: Option<&str>,
) -> Result<Connected, ErrorKind>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let facts = facts();
    let hello = ClientHello {
        token,
        name: "synthetic-worker",
        facts: &facts,
    };
    let link = client_handshake(io, me, pin, hello, BOUND)
        .await
        .map_err(|error| error.kind())?;
    let (send, connection) = h2_client_builder()
        .handshake::<_, Bytes>(link.stream)
        .await
        .expect("h2 preface");
    let driver = tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(Connected {
        send,
        driver,
        core_public: link.core_public,
    })
}

/// Make one request; the answer's status and reason code.
pub(super) async fn call(
    send: &h2::client::SendRequest<Bytes>,
    route: &Route,
    body: Vec<u8>,
) -> (u16, Option<String>) {
    let request = http::Request::builder()
        .method(route.method())
        .uri(format!("https://core{}", route.path()))
        .body(())
        .expect("request");
    let mut send = send.clone().ready().await.expect("ready");
    let (response, mut stream) = send.send_request(request, body.is_empty()).expect("send");
    if !body.is_empty() {
        send_all(&mut stream, Bytes::from(body), true)
            .await
            .expect("body");
    }
    let response = tokio::time::timeout(BOUND, response)
        .await
        .expect("answered in time")
        .expect("answer");
    let reason = response
        .headers()
        .get(REASON_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    (response.status().as_u16(), reason)
}
