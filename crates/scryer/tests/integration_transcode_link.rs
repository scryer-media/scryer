#![recursion_limit = "256"]
//! A worker's side of the link, driven with the link crate's own handshake
//! and h2 client against Scryer's listener: enrolment with the string the
//! register mutation gives, check-in, heartbeat, log, the control stream,
//! reconnecting by key, and revocation ending the connection.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

mod common;

/// A real disc imported through Scryer's own worker; run by hand.
#[cfg(unix)]
#[path = "transcode_link/disc_e2e.rs"]
mod disc_e2e;

/// A whole-disc read that ends early and goes on, over the real link and the
/// real queue.
#[path = "transcode_link/resumed_disc_read.rs"]
mod resumed_disc_read;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{TestContext, wait_until};
use scryer_application::transcode_profiles::{
    TranscodeAudio, TranscodeAudioAction, TranscodeAudioChannels, TranscodeAudioFormat,
    TranscodeAudioLanguages, TranscodeBitDepth, TranscodeEffort, TranscodeHardware, TranscodeHdr,
    TranscodeLevel, TranscodeLosslessAudio, TranscodeProfileDraft, TranscodeProfileKind,
    TranscodeResolution, TranscodeVideo, TranscodeVideoFormat,
};
use scryer_application::transcoding::executors::ExecutorRef;
use scryer_application::transcoding::jobs::{TranscodeJob, TranscodeJobState, TranscodeSourceMode};
#[cfg(unix)]
use scryer_application::transcoding::ssh_workers::refusal as ssh_worker_refusal;
use scryer_application::transcoding::started_workers::{
    StartedKeyPolicy, StartedWorkerSeat, refusal as started_refusal,
};
use scryer_application::transcoding::storage_mappings::StorageMappingInput;
use scryer_application::transcoding::workers::refusal as worker_refusal;
use scryer_application::transcoding::workers::{TranscodeWorkerView, WorkerStatus};
use scryer_application::{
    InsertMediaFileInput, MediaFileAnalysis, MediaFileRepository, TitleRepository,
};
use scryer_domain::{MediaFacet, Title};
use scryer_interface_transcode_link::bytes::Bytes;
use scryer_interface_transcode_link::h2;
use scryer_interface_transcode_link::link as scryer_transcode_link;
use scryer_transcode_link::accept::{ServeLimits, h2_client_builder};
use scryer_transcode_link::api::{
    CRC_HEADER, KEEP_FROM_HEADER, REASON_HEADER, RECEIVED_HEADER, Route, Target, UNIT,
    crc_header_value, parse_crc_header,
};
use scryer_transcode_link::body::send_all;
use scryer_transcode_link::checkin::{
    CheckIn, CodecEntry, Ffmpeg, FfmpegBuild, FfmpegCapabilities, FfmpegRelease, FfmpegSource,
    GpuDevice, GpuVendor, Hardware, Heartbeat, HwProbe, JobState, LibVersion, LibraryVersion,
    Licence, Listing, MediaKind, ProbeFailure, ProbeKind, Problem, ProblemCode, Runtime,
    RuntimeEvidence, RuntimeKind, ScratchConfig, ScratchStatus, Status, System, WriteTest,
};
use scryer_transcode_link::enrol::Enrolment;
use scryer_transcode_link::handshake::{ClientHello, CorePin, client_handshake};
use scryer_transcode_link::log::{Batch, Level, Record, Source};
use scryer_transcode_link::mapped::codes as link_mapped_codes;
use scryer_transcode_link::messages::{
    CacheFacts, HwFamily, PassEnd, PassReport, Push, PushReader, SourceMode, SourceUse,
    UploadFinish,
};
use scryer_transcode_link::version::{Distribution, HelloFacts, Platform, ProtocolRange, Semver};
use scryer_transcode_link::{ErrorKind, Identity, crc64, worker_id};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// A bound on every wait; a correct run never comes near it.
const BOUND: Duration = Duration::from_secs(30);

fn facts() -> HelloFacts {
    HelloFacts {
        worker_version: Semver::this_build(),
        platform: Platform::this_build(),
        distribution: Distribution::Standalone,
    }
}

fn status(rev: u64, health: Vec<Problem>) -> Status {
    Status {
        checkin_rev: rev,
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

fn capabilities() -> FfmpegCapabilities {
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

/// The worker's capabilities through the API, and whether the request
/// failed.
async fn capabilities_through_graphql(
    ctx: &TestContext,
    worker: &str,
) -> (serde_json::Value, bool) {
    let response = ctx
        .graphql_json(
            "{ transcodeWorkers { workers { id capabilities {
                hwaccels
                devices { id families vendor vendorId deviceId driver encoders decoders }
                probes { kind name family device failure }
                ffmpeg {
                    decoders { name kind frameThreads hardware family codec description }
                    encoders { name hardware family }
                    videoEncoders { name encoder hardware pixelFormats bitDepths }
                    demuxers muxers filters bitstreamFilters inputProtocols outputProtocols
                    build { configuration licence compiler
                            libraries { name built { major minor micro } linked { major } } }
                    unavailable
                }
            } } } }",
            serde_json::json!({}),
            None,
        )
        .await;
    let failed = response.get("errors").is_some();
    let found = response["data"]["transcodeWorkers"]["workers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|entry| entry["id"] == worker)
        .map(|entry| entry["capabilities"].clone())
        .unwrap_or(serde_json::Value::Null);
    (found, failed)
}

async fn capabilities_row(ctx: &TestContext) -> Option<(String, String)> {
    sqlx::query_as("SELECT digest, received_at FROM transcode_worker_capabilities")
        .fetch_optional(&ctx.db.pool)
        .await
        .expect("read")
}

fn check_in() -> CheckIn {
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
fn every_pass_field() -> Vec<String> {
    scryer_interface_transcode_link::command::fields::ALL
        .iter()
        .map(|field| field.to_string())
        .collect()
}

/// One connected worker: its h2 handle and the task driving the connection,
/// which ends when Scryer closes it.
struct Connected {
    send: h2::client::SendRequest<Bytes>,
    driver: JoinHandle<()>,
    core_public: Vec<u8>,
}

async fn connect(
    address: SocketAddr,
    me: &Identity,
    pin: &CorePin,
    token: Option<&str>,
) -> Result<Connected, ErrorKind> {
    let tcp = TcpStream::connect(address).await.expect("dial");
    let facts = facts();
    let hello = ClientHello {
        token,
        name: "synthetic-worker",
        facts: &facts,
    };
    let link = client_handshake(tcp, me, pin, hello, BOUND)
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
async fn call(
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

async fn listed(ctx: &TestContext, admin: &scryer_domain::User, id: &str) -> TranscodeWorkerView {
    ctx.app
        .list_transcode_workers(admin)
        .await
        .expect("listed")
        .workers
        .into_iter()
        .find(|view| view.worker.id == id)
        .expect("the worker is listed")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_enrols_reports_reconnects_and_is_cut_off_when_revoked() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    let serving = ctx
        .transcode_link
        .start_on(
            ctx.app.clone(),
            listener,
            address.to_string(),
            ServeLimits::default(),
        )
        .await
        .expect("the link listens");
    tokio::spawn(serving);

    let registered = ctx
        .app
        .register_transcode_worker(&admin, "Synthetic worker", None)
        .await
        .expect("registered");
    let worker = registered.worker.worker.id.clone();
    let enrolment = Enrolment::parse(
        registered
            .enrolment_string
            .as_deref()
            .expect("an enrolment string while the link listens"),
    )
    .expect("the enrolment string parses");
    assert_eq!(enrolment.address, address.to_string());
    assert_eq!(enrolment.token, registered.enrolment_token);
    assert_eq!(
        Some(enrolment.fingerprint.as_str()),
        ctx.transcode_link.fingerprint().as_deref()
    );

    // A token that was never issued is refused for good.
    let me = Identity::generate();
    let pin = CorePin::Fingerprint(enrolment.fingerprint.clone());
    assert_eq!(
        connect(address, &me, &pin, Some("sctw_never_issued"))
            .await
            .err(),
        Some(ErrorKind::TokenUnknown)
    );

    // Enrolment: the worker pins Scryer's key by the fingerprint it was given.
    let first = connect(address, &me, &pin, Some(&enrolment.token))
        .await
        .expect("enrolled");
    let found = ctx
        .app
        .transcode_worker_by_key(&worker_id(me.public()))
        .await
        .expect("looked up")
        .expect("the key is the worker's");
    assert_eq!(found.id, worker);

    // Another key cannot reuse the token.
    let other = Identity::generate();
    assert_eq!(
        connect(address, &other, &pin, Some(&enrolment.token))
            .await
            .err(),
        Some(ErrorKind::TokenUsed)
    );

    assert_eq!(
        call(&first.send, &Route::CheckIn, check_in().encode().unwrap()).await,
        (204, None)
    );
    let view = listed(&ctx, &admin, &worker).await;
    assert_eq!(view.status, WorkerStatus::Seen);
    assert!(view.connected);
    assert_eq!(
        view.worker.worker_version,
        Some(Semver::this_build().to_string())
    );
    let stored = view.worker.check_in.expect("checked in");
    assert_eq!(
        stored.hardware_encoders_passed,
        vec!["hevc_vaapi".to_string()]
    );
    assert!(stored.health_problems.is_empty());

    // What the worker's ffmpeg and hardware can do reads back typed.
    let (caps, failed) = capabilities_through_graphql(&ctx, &worker).await;
    assert!(!failed, "{caps}");
    assert_eq!(caps["hwaccels"], serde_json::json!(["vaapi", "cuda"]));
    assert_eq!(
        caps["devices"][0],
        serde_json::json!({
            "id": "gpu0", "families": ["VAAPI"], "vendor": "INTEL", "vendorId": 0x8086,
            "deviceId": 0x56a0, "driver": "i915", "encoders": ["hevc_vaapi"], "decoders": [],
        })
    );
    assert_eq!(
        caps["probes"][1],
        serde_json::json!({
            "kind": "ENCODE", "name": "av1_nvenc", "family": "NVENC", "device": null,
            "failure": "EXITED_NON_ZERO",
        })
    );
    let ffmpeg = &caps["ffmpeg"];
    assert_eq!(ffmpeg["decoders"][0]["kind"], "VIDEO");
    assert_eq!(ffmpeg["decoders"][0]["family"], serde_json::Value::Null);
    assert_eq!(ffmpeg["encoders"][0]["family"], "VAAPI");
    assert_eq!(
        ffmpeg["videoEncoders"][0],
        serde_json::json!({
            "name": "libsvtav1", "encoder": "SVT_AV1", "hardware": false,
            "pixelFormats": ["yuv420p", "yuv420p10le"], "bitDepths": [8, 10],
        })
    );
    assert_eq!(ffmpeg["demuxers"], serde_json::json!(["matroska,webm"]));
    assert_eq!(ffmpeg["build"]["licence"], "GPL3_OR_LATER");
    assert_eq!(
        ffmpeg["build"]["libraries"][0],
        serde_json::json!({
            "name": "libavcodec", "built": { "major": 62, "minor": 28, "micro": 101 },
            "linked": null,
        })
    );
    assert_eq!(ffmpeg["unavailable"], serde_json::json!(["ENCODER_HELP"]));
    let first_capabilities = capabilities_row(&ctx).await.expect("stored");

    // A heartbeat changes what the list shows without a check-in.
    let heartbeat = Heartbeat {
        seq: 1,
        status: status(1, vec![Problem::new(ProblemCode::ScratchBelowFloor)]),
    };
    let mut changed = ctx.app.subscribe_transcode_workers();
    changed.borrow_and_update();
    assert_eq!(
        call(&first.send, &Route::Heartbeat, heartbeat.encode().unwrap()).await,
        (204, None)
    );
    assert!(
        changed.has_changed().expect("the signal is open"),
        "a new status is signalled"
    );
    changed.borrow_and_update();
    assert_eq!(
        call(&first.send, &Route::Heartbeat, heartbeat.encode().unwrap()).await,
        (204, None)
    );
    assert!(
        !changed.has_changed().expect("the signal is open"),
        "the same status again is not"
    );
    let view = listed(&ctx, &admin, &worker).await;
    assert_eq!(
        view.worker.check_in.expect("checked in").health_problems,
        vec![ProblemCode::ScratchBelowFloor]
    );

    let batch = Batch {
        records: vec![Record {
            time_ms: 1,
            level: Level::Info,
            source: Source::Worker,
            target: "worker::link".into(),
            message: "synthetic record".into(),
            job: None,
            run: None,
            fields: Vec::new(),
        }],
        dropped: 0,
        upto: None,
    };
    assert_eq!(
        call(&first.send, &Route::Log, batch.encode().unwrap()).await,
        (204, None)
    );

    // No job is leased to the worker, so a job route names nothing.
    let read = Route::Read {
        handle: "h-1".into(),
        offset: 0,
        length: 1,
    };
    assert_eq!(
        call(&first.send, &read, Vec::new()).await,
        (404, Some(ErrorKind::LeaseUnknown.code().to_string()))
    );

    // The control stream opens with the jobs to keep: none.
    let request = http::Request::builder()
        .method("POST")
        .uri(format!("https://core{}", Route::Control.path()))
        .body(())
        .unwrap();
    let mut send = first.send.clone().ready().await.unwrap();
    let (response, _notices) = send.send_request(request, false).unwrap();
    let response = tokio::time::timeout(BOUND, response)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(response.status(), 200);
    let mut pushes = response.into_body();
    let mut reader = PushReader::default();
    let first_push = loop {
        if let Some((push, _)) = reader.next_push().unwrap() {
            break push;
        }
        let chunk = tokio::time::timeout(BOUND, pushes.data())
            .await
            .unwrap()
            .expect("a push")
            .unwrap();
        let _ = pushes.flow_control().release_capacity(chunk.len());
        reader.feed(&chunk);
    };
    assert_eq!(first_push, Push::Retain { jobs: Vec::new() });

    // Later connections present the key alone, pinned by Scryer's full key.
    let pinned = CorePin::Key(first.core_public.clone());
    let second = connect(address, &me, &pinned, None)
        .await
        .expect("reconnected by key");
    assert_eq!(
        call(&second.send, &Route::CheckIn, check_in().encode().unwrap()).await,
        (204, None)
    );
    // The same capabilities again write nothing, not even their time.
    assert_eq!(capabilities_row(&ctx).await, Some(first_capabilities));

    // A list that does not ask for capabilities never reads them: with
    // their table gone it still answers, and one that asks fails.
    sqlx::query("DROP TABLE transcode_worker_capabilities")
        .execute(&ctx.db.pool)
        .await
        .expect("dropped");
    let listed_without = ctx
        .graphql_json(
            "{ transcodeWorkers { workers { id name parkedJobCount checkIn { cpuModel } } } }",
            serde_json::json!({}),
            None,
        )
        .await;
    assert!(listed_without.get("errors").is_none(), "{listed_without}");
    assert!(capabilities_through_graphql(&ctx, &worker).await.1);

    // Revoking ends both connections and refuses the key from then on.
    ctx.app
        .revoke_transcode_worker(&admin, &worker)
        .await
        .expect("revoked");
    for connection in [first, second] {
        tokio::time::timeout(BOUND, connection.driver)
            .await
            .expect("the connection was closed")
            .expect("driver");
    }
    assert_eq!(
        connect(address, &me, &pinned, None).await.err(),
        Some(ErrorKind::WorkerRevoked)
    );
    assert!(!listed(&ctx, &admin, &worker).await.connected);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_key_is_refused_and_a_bad_body_carries_its_code() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(
        ctx.transcode_link
            .start_on(
                ctx.app.clone(),
                listener,
                address.to_string(),
                ServeLimits::default(),
            )
            .await
            .expect("the link listens"),
    );
    let fingerprint = ctx
        .transcode_link
        .fingerprint()
        .expect("listening")
        .to_string();
    let pin = CorePin::Fingerprint(fingerprint);

    assert_eq!(
        connect(address, &Identity::generate(), &pin, None)
            .await
            .err(),
        Some(ErrorKind::WorkerUnknown)
    );

    let registered = ctx
        .app
        .register_transcode_worker(&admin, "Synthetic worker", None)
        .await
        .expect("registered");
    let me = Identity::generate();
    let connected = connect(address, &me, &pin, Some(&registered.enrolment_token))
        .await
        .expect("enrolled");
    assert_eq!(
        call(&connected.send, &Route::CheckIn, b"{}".to_vec()).await,
        (400, Some(ErrorKind::CheckinInvalid.code().to_string()))
    );

    // A check-in that repeats the handshake's facts differently.
    let mut mismatched = check_in();
    mismatched.distribution = Distribution::Container;
    assert_eq!(
        call(
            &connected.send,
            &Route::CheckIn,
            mismatched.encode().unwrap()
        )
        .await,
        (400, Some(ErrorKind::CheckinMismatch.code().to_string()))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worker_scryer_starts_is_served_only_on_its_own_stream_and_its_name_is_reserved() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(
        ctx.transcode_link
            .start_on(
                ctx.app.clone(),
                listener,
                address.to_string(),
                ServeLimits::default(),
            )
            .await
            .expect("the link listens"),
    );
    let pin = CorePin::Fingerprint(
        ctx.transcode_link
            .fingerprint()
            .expect("listening")
            .to_string(),
    );

    // A started worker takes its key on the stream Scryer started it on.
    let seat = StartedWorkerSeat::new("ssh:synthetic-host".to_string(), Default::default());
    let started = ctx.app.started_worker_seat(&seat).await.expect("seat");
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let served = {
        let app = ctx.app.clone();
        tokio::spawn(async move {
            app.serve_started_worker(started, "synthetic stream", Box::new(ours))
                .await
        })
    };
    let me = Identity::generate();
    let facts = facts();
    let link = client_handshake(
        theirs,
        &me,
        &pin,
        ClientHello {
            token: Some("offered"),
            name: "synthetic-worker",
            facts: &facts,
        },
        BOUND,
    )
    .await
    .expect("the started worker is served");
    drop(link);
    let _ = served.await;

    // The same key dialled in is not served: the record is a started
    // worker's.
    assert_eq!(
        connect(address, &me, &pin, None).await.err(),
        Some(ErrorKind::WorkerUnknown)
    );
    assert_eq!(
        connect(address, &me, &pin, Some("offered")).await.err(),
        Some(ErrorKind::TokenUnknown)
    );

    // Started again with another key, the strict seat refuses it; the
    // record keeps its first key.
    let other = Identity::generate();
    let (linked, served) = start_with(&ctx, &pin, &seat, &other).await;
    assert_eq!(linked, Err(ErrorKind::WorkerUnknown));
    assert_eq!(
        served.as_deref(),
        Some(started_refusal::StartedWorkerReason::KeyMismatch.code())
    );
    assert_eq!(
        start_with(&ctx, &pin, &seat, &me).await.0,
        Ok(()),
        "the first key still links"
    );

    // A seat that takes the presented key gives the record the new one.
    let local = StartedWorkerSeat::new("ssh:synthetic-host".to_string(), Default::default())
        .with_key_policy(StartedKeyPolicy::PresentedKey);
    assert_eq!(start_with(&ctx, &pin, &local, &other).await.0, Ok(()));
    assert_eq!(
        start_with(&ctx, &pin, &seat, &me).await.0,
        Err(ErrorKind::WorkerUnknown),
        "the old key is no longer the record's"
    );

    // An enrolled worker cannot take a started worker's name.
    for name in ["ssh:synthetic-host", "Local", "box: attic"] {
        let error = ctx
            .app
            .register_transcode_worker(&admin, name, None)
            .await
            .expect_err(name);
        assert_eq!(
            error.validation_reason(),
            Some(worker_refusal::WorkerReason::NameReserved.code()),
            "{name}"
        );
    }
}

/// Start a worker on `seat` presenting `key`, on a stream of its own: how
/// its handshake ended, and the reason code serving it ended with.
async fn start_with(
    ctx: &TestContext,
    pin: &CorePin,
    seat: &StartedWorkerSeat,
    key: &Identity,
) -> (Result<(), ErrorKind>, Option<String>) {
    let started = ctx.app.started_worker_seat(seat).await.expect("seat");
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let served = {
        let app = ctx.app.clone();
        tokio::spawn(async move {
            app.serve_started_worker(started, "synthetic stream", Box::new(ours))
                .await
        })
    };
    let facts = facts();
    let linked = client_handshake(
        theirs,
        key,
        pin,
        ClientHello {
            token: Some("offered"),
            name: "synthetic-worker",
            facts: &facts,
        },
        BOUND,
    )
    .await
    .map(drop)
    .map_err(|error| error.kind());
    let served = served.await.expect("served");
    (
        linked,
        served
            .err()
            .and_then(|error| error.validation_reason().map(str::to_string)),
    )
}

/// A full answer: status, headers and body.
struct Answer {
    status: u16,
    headers: http::HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    fn reason(&self) -> Option<&str> {
        self.header(REASON_HEADER)
    }
}

/// Make one request, with the CRC64-NVMe header when `crc` is given, and
/// read the whole answer.
async fn request(
    send: &h2::client::SendRequest<Bytes>,
    route: &Route,
    crc: Option<u64>,
    body: Vec<u8>,
) -> Answer {
    let mut builder = http::Request::builder()
        .method(route.method())
        .uri(format!("https://core{}", route.path()));
    if let Some(crc) = crc {
        builder = builder.header(CRC_HEADER, crc_header_value(crc));
    }
    let request = builder.body(()).expect("request");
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
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let mut recv = response.into_body();
    let mut body = Vec::new();
    while let Some(chunk) = tokio::time::timeout(BOUND, recv.data())
        .await
        .expect("body in time")
    {
        let chunk = chunk.expect("chunk");
        let _ = recv.flow_control().release_capacity(chunk.len());
        body.extend_from_slice(&chunk);
    }
    Answer {
        status,
        headers,
        body,
    }
}

/// A worker's control stream: the pushes Scryer sends down it.
struct Control {
    pushes: h2::RecvStream,
    reader: PushReader,
    // Held so the worker's side of the stream stays open.
    _notices: h2::SendStream<Bytes>,
}

impl Control {
    async fn open(send: &h2::client::SendRequest<Bytes>) -> Self {
        let request = http::Request::builder()
            .method("POST")
            .uri(format!("https://core{}", Route::Control.path()))
            .body(())
            .expect("request");
        let mut send = send.clone().ready().await.expect("ready");
        let (response, notices) = send.send_request(request, false).expect("send");
        let response = tokio::time::timeout(BOUND, response)
            .await
            .expect("answered in time")
            .expect("answer");
        assert_eq!(response.status(), 200);
        Self {
            pushes: response.into_body(),
            reader: PushReader::default(),
            _notices: notices,
        }
    }

    async fn next(&mut self) -> Push {
        loop {
            if let Some((push, _)) = self.reader.next_push().expect("a well-formed push") {
                return push;
            }
            let chunk = tokio::time::timeout(BOUND, self.pushes.data())
                .await
                .expect("a push in time")
                .expect("a push")
                .expect("chunk");
            let _ = self.pushes.flow_control().release_capacity(chunk.len());
            self.reader.feed(&chunk);
        }
    }
}

async fn beat(send: &h2::client::SendRequest<Bytes>, seq: u64, job: JobState) {
    let mut status = status(1, Vec::new());
    status.job = job;
    let heartbeat = Heartbeat { seq, status };
    assert_eq!(
        call(send, &Route::Heartbeat, heartbeat.encode().unwrap()).await,
        (204, None)
    );
}

/// A synthetic source of `size` bytes.
/// One encoded video segment as a worker writes it: 40 frames.
fn synthetic_video_segment() -> Vec<u8> {
    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};
    let file = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::video(1, 0xA1)],
        ..Default::default()
    };
    let packets: Vec<SynthPacket> = (0..40)
        .map(|k| SynthPacket::simple(1, k * 40, k == 0, packet_bytes(1, k as u64, 96)))
        .collect();
    file.to_bytes(&packets)
}

/// The run's side stream: the one Opus track the plan names.
fn synthetic_side_stream() -> Vec<u8> {
    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};
    let file = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::opus(1, 0xB1)],
        ..Default::default()
    };
    let packets: Vec<SynthPacket> = (0..50)
        .map(|k| SynthPacket::simple(1, k * 20, true, packet_bytes(2, k as u64, 24)))
        .collect();
    file.to_bytes(&packets)
}

fn source_bytes(size: usize, seed: u8) -> Vec<u8> {
    (0..size)
        .map(|index| (index as u64 * 31 + u64::from(seed)) as u8 ^ (index / 251) as u8)
        .collect()
}

/// A title and its media file, analysed as an HEVC film with stereo AAC,
/// whose file is `bytes` written under `dir`. Returns the media file's id.
async fn seed_source(ctx: &TestContext, dir: &Path, name: &str, bytes: &[u8]) -> String {
    seed_source_with(
        ctx,
        dir,
        name,
        bytes,
        serde_json::json!({
            "container_format": "matroska",
            "streams": [
                { "kind": "video", "codec": "hevc", "width": 1920, "height": 1080 },
                { "kind": "audio", "codec": "aac", "channels": 2 },
            ],
        }),
    )
    .await
}

/// [`seed_source`] with the analysis details given.
async fn seed_source_with(
    ctx: &TestContext,
    dir: &Path,
    name: &str,
    bytes: &[u8],
    details: serde_json::Value,
) -> String {
    let title_id = format!("title-{name}");
    ctx.titles
        .create(Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: title_id.clone(),
            name: format!("Synthetic Film {name}"),
            facet: MediaFacet::Movie,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: chrono::Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            root_folder_id: scryer_domain::root_folder_id_for_path("/synthetic-library"),
            folder_path: None,
        })
        .await
        .expect("title stored");
    let path = dir.join(format!("Synthetic.Film.{name}.2024.mkv"));
    std::fs::write(&path, bytes).expect("source written");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id,
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: bytes.len() as i64,
            ..Default::default()
        })
        .await
        .expect("media file stored");
    let mut analysis: MediaFileAnalysis = serde_json::from_value(serde_json::json!({
        "details": details,
    }))
    .expect("an analysis");
    // No later revision outdates it, so the synthetic source is not read.
    analysis.details.revision = i32::MAX.unsigned_abs();
    ctx.media_files
        .update_media_file_analysis(&file_id, analysis)
        .await
        .expect("analysis stored");
    file_id
}

/// A remote-worker AV1 profile the synthetic worker's libsvtav1 and libopus
/// can run.
/// The settings of the synthetic AV1 profile, under `name`.
fn profile_draft(name: &str) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: name.to_string(),
        kind: TranscodeProfileKind::Encode,
        level: Some(TranscodeLevel::Intermediate),
        video: Some(TranscodeVideo {
            format: TranscodeVideoFormat::Av1,
            resolution: TranscodeResolution::SameAsSource,
            quality_preset: None,
            quality_scale: Some(7),
            hdr: TranscodeHdr::Keep,
            bit_depth: TranscodeBitDepth::Ten,
            effort: TranscodeEffort::Slow,
            hardware: TranscodeHardware::CpuOnly,
            by_content: true,
        }),
        audio: Some(TranscodeAudio {
            action: TranscodeAudioAction::ConvertEveryTrack,
            format: TranscodeAudioFormat::Opus,
            quality_preset: None,
            bitrate_per_channel_kbps: Some(64),
            channels: TranscodeAudioChannels::SameAsSource,
            lossless: TranscodeLosslessAudio::Keep,
            languages: TranscodeAudioLanguages::All,
        }),
        expert: None,
    }
}

async fn seed_profile(ctx: &TestContext, admin: &scryer_domain::User) -> String {
    ctx.app
        .create_transcode_profile(admin, profile_draft("Synthetic AV1"))
        .await
        .expect("profile created")
        .id
}

async fn job(ctx: &TestContext, admin: &scryer_domain::User, id: &str) -> TranscodeJob {
    ctx.app.transcode_job(admin, id).await.expect("job read")
}

/// Wait until job `id`'s pieces are joined (the join's size and hash are
/// recorded on the job) and the job has ended, so its placement no longer
/// runs beside the test's next steps. The job as it ended.
async fn joined_and_ended(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    id: &str,
    what: &str,
) -> TranscodeJob {
    wait_until(what, || async move {
        let job = job(ctx, admin, id).await;
        job.output_blake3.is_some() && !job.state.is_open()
    })
    .await;
    job(ctx, admin, id).await
}

/// Upload all of `bytes` to `target` in blocks of `block`, then finish it;
/// the finish's answer.
async fn upload(
    send: &h2::client::SendRequest<Bytes>,
    job: &str,
    target: Target,
    from: usize,
    bytes: &[u8],
    block: usize,
) -> Answer {
    let mut at = from;
    while at < bytes.len() {
        let end = (at + block).min(bytes.len());
        let piece = bytes[at..end].to_vec();
        let route = Route::UploadBlock {
            job: job.to_string(),
            target,
            offset: at as u64,
        };
        let answer = request(send, &route, Some(crc64(&piece)), piece).await;
        assert_eq!(answer.status, 204, "{:?}", answer.reason());
        at = end;
    }
    let finish = UploadFinish {
        blake3: None,
        size: bytes.len() as u64,
        crc: crc64(bytes),
    };
    request(
        send,
        &Route::UploadFinish {
            job: job.to_string(),
            target,
        },
        None,
        serde_json::to_vec(&finish).expect("finish"),
    )
    .await
}

fn report(end: PassEnd) -> Vec<u8> {
    report_from(end, None)
}

/// A pass report that says how the pass read its source.
fn report_from(end: PassEnd, source: Option<SourceUse>) -> Vec<u8> {
    report_with(end, source, None)
}

/// A pass report that also says how many attachments the side piece holds.
fn report_with(end: PassEnd, source: Option<SourceUse>, attachments: Option<u32>) -> Vec<u8> {
    PassReport {
        phases: Vec::new(),
        title: None,
        menu_clips: None,
        menu_pages: None,
        reader: None,
        tried: Vec::new(),
        unreadable: Vec::new(),
        end,
        evidence: None,
        detail: "synthetic pass".to_string(),
        exit_code: Some(0),
        wall_ms: 1,
        peak_scratch_bytes: 0,
        cache: CacheFacts::default(),
        problems: Vec::new(),
        guard: None,
        guard_filter: None,
        guard_stream: None,
        source,
        attachments,
        ran: None,
        fault: None,
        hashes_unverified: false,
        carried: None,
        fields: None,
        title_scan: None,
        menu_text: None,
        titles: Vec::new(),
        read_cause: None,
        navigation_fault: None,
        kept: None,
        accepted: Vec::new(),
    }
    .encode()
    .expect("report")
}

/// The job and pass pushed for a job given to the worker: the handle and
/// size the worker reads by, and the pass's run.
async fn given(control: &mut Control, job_id: &str) -> (String, u64, u32) {
    let (handle, size) = match control.next().await {
        Push::Job {
            job, handle, size, ..
        } => {
            assert_eq!(job, job_id);
            (handle, size)
        }
        other => panic!("expected the job, got {other:?}"),
    };
    match control.next().await {
        Push::Pass {
            job,
            run,
            keep_from,
            ..
        } => {
            assert_eq!(job, job_id);
            assert_eq!(keep_from, Some(0));
            (handle, size, run)
        }
        other => panic!("expected the pass, got {other:?}"),
    }
}

/// The job and pass pushed for a job given to the worker when its source
/// may be mapped: the pass's run and the mapped file it carries.
async fn given_mapped(
    control: &mut Control,
    job_id: &str,
) -> (u32, Option<scryer_transcode_link::mapped::MappedSource>) {
    match control.next().await {
        Push::Job { job, .. } => assert_eq!(job, job_id),
        other => panic!("expected the job, got {other:?}"),
    }
    match control.next().await {
        Push::Pass {
            job, run, mapped, ..
        } => {
            assert_eq!(job, job_id);
            (run, mapped)
        }
        other => panic!("expected the pass, got {other:?}"),
    }
}

/// Read `length` bytes at `offset` and check them and their CRC64-NVMe
/// header against the source.
async fn read_checked(
    send: &h2::client::SendRequest<Bytes>,
    handle: &str,
    source: &[u8],
    offset: u64,
    length: u64,
) {
    let answer = request(
        send,
        &Route::Read {
            handle: handle.to_string(),
            offset,
            length,
        },
        None,
        Vec::new(),
    )
    .await;
    assert_eq!(answer.status, 200, "{:?}", answer.reason());
    let crc = answer
        .header(CRC_HEADER)
        .and_then(|value| parse_crc_header(value.as_bytes()))
        .expect("a CRC64-NVMe header");
    assert_eq!(crc, crc64(&answer.body));
    assert_eq!(
        answer.body,
        source[offset as usize..(offset + length) as usize]
    );
}

fn scratch(ctx: &TestContext) -> PathBuf {
    ctx.app_data_dir.path().join("transcode-scratch")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_runs_a_job_over_the_wire_resumes_it_and_is_cancelled() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(
        ctx.transcode_link
            .start_on(
                ctx.app.clone(),
                listener,
                address.to_string(),
                ServeLimits::default(),
            )
            .await
            .expect("the link listens"),
    );
    let stop = CancellationToken::new();
    let dispatcher = {
        let app = ctx.app.clone();
        let stop = stop.clone();
        tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
    };
    let library = tempfile::tempdir().expect("library folder");
    let profile = seed_profile(&ctx, &admin).await;

    // Enrol, check in with libsvtav1 and libopus, and open the control
    // stream before any job is queued.
    let registered = ctx
        .app
        .register_transcode_worker(&admin, "Synthetic worker", None)
        .await
        .expect("registered");
    let pin = CorePin::Fingerprint(
        ctx.transcode_link
            .fingerprint()
            .expect("listening")
            .to_string(),
    );
    let me = Identity::generate();
    let first = connect(address, &me, &pin, Some(&registered.enrolment_token))
        .await
        .expect("enrolled");
    assert_eq!(
        call(&first.send, &Route::CheckIn, check_in().encode().unwrap()).await,
        (204, None)
    );
    let mut control = Control::open(&first.send).await;
    assert_eq!(control.next().await, Push::Retain { jobs: Vec::new() });
    beat(&first.send, 1, JobState::Idle).await;

    // A job queued now is pushed with its pass.
    let source_a = source_bytes(2 * UNIT as usize + 1000, 1);
    let file_a = seed_source(&ctx, library.path(), "A", &source_a).await;
    let job_a = ctx
        .app
        .queue_transcode_job(&admin, &file_a, &profile)
        .await
        .expect("queued")
        .id;
    let (handle, size, run) = given(&mut control, &job_a).await;
    assert_eq!(size, source_a.len() as u64);
    assert_eq!(run, 1);
    assert_eq!(
        job(&ctx, &admin, &job_a).await.state,
        TranscodeJobState::Running
    );

    // Reads come with the CRC64-NVMe of what they carry.
    read_checked(&first.send, &handle, &source_a, 0, UNIT).await;

    // A block that does not match its CRC is refused and taken again.
    let video = synthetic_video_segment();
    assert!(video.len() > 3000);
    let video_target = Target::Video { run, index: 0 };
    let block = |offset: u64| Route::UploadBlock {
        job: job_a.clone(),
        target: video_target,
        offset,
    };
    let bad = request(
        &first.send,
        &block(0),
        Some(crc64(&video[..2000]) ^ 1),
        video[..2000].to_vec(),
    )
    .await;
    assert_eq!(
        (bad.status, bad.reason()),
        (409, Some(ErrorKind::UploadMismatch.code()))
    );
    let good = request(
        &first.send,
        &block(0),
        Some(crc64(&video[..2000])),
        video[..2000].to_vec(),
    )
    .await;
    assert_eq!(good.status, 204, "{:?}", good.reason());
    // A block below what was received in order is refused with where to
    // go on from.
    let behind = request(
        &first.send,
        &block(1000),
        Some(crc64(&video[1000..1500])),
        video[1000..1500].to_vec(),
    )
    .await;
    assert_eq!(
        (behind.status, behind.reason()),
        (409, Some(ErrorKind::UploadOffset.code()))
    );
    assert_eq!(behind.header(RECEIVED_HEADER), Some("2000"));

    // The connection drops mid-job. The worker comes back by its key, is
    // told to keep the job, given it again, and goes on with its run.
    drop(control);
    first.driver.abort();
    drop(first.send);
    let second = connect(address, &me, &CorePin::Key(first.core_public), None)
        .await
        .expect("reconnected by key");
    assert_eq!(
        call(&second.send, &Route::CheckIn, check_in().encode().unwrap()).await,
        (204, None)
    );
    let mut control = Control::open(&second.send).await;
    assert_eq!(
        control.next().await,
        Push::Retain {
            jobs: vec![job_a.clone()]
        }
    );
    match control.next().await {
        Push::Job {
            job, handle: again, ..
        } => {
            assert_eq!(job, job_a);
            assert_eq!(again, handle);
        }
        other => panic!("expected the job again, got {other:?}"),
    }
    beat(
        &second.send,
        2,
        JobState::Running {
            job: job_a.clone(),
            run: Some(run),
        },
    )
    .await;
    read_checked(&second.send, &handle, &source_a, UNIT, UNIT).await;
    read_checked(&second.send, &handle, &source_a, 2 * UNIT, 1000).await;

    // The upload goes on from the bytes received, and the side piece
    // follows. Each finish asks the worker to keep the whole source.
    let finished = upload(&second.send, &job_a, video_target, 2000, &video, 1000).await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    assert_eq!(finished.header(KEEP_FROM_HEADER), Some("0"));
    let side = synthetic_side_stream();
    let finished = upload(&second.send, &job_a, Target::Side { run }, 0, &side, 500).await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    assert_eq!(finished.header(KEEP_FROM_HEADER), Some("0"));
    let pieces_a = scratch(&ctx).join(&job_a);
    let held = job(&ctx, &admin, &job_a).await;
    assert_eq!(held.confirmed_segments, 1);
    assert_eq!(held.ledger.pieces.len(), 2);
    assert_eq!(
        std::fs::read(pieces_a.join("r1-v0.mkv")).expect("video piece"),
        video
    );
    assert_eq!(
        std::fs::read(pieces_a.join("r1-side.mkv")).expect("side piece"),
        side
    );

    // The pass ends: the job goes to its join and the worker drops it.
    let done = request(
        &second.send,
        &Route::Report {
            job: job_a.clone(),
            run,
        },
        None,
        report(PassEnd::PassDone),
    )
    .await;
    assert_eq!(done.status, 204, "{:?}", done.reason());
    assert_eq!(control.next().await, Push::Cancel { job: job_a.clone() });

    // The pieces are joined into one file in scratch, and the pieces go.
    let assembled = joined_and_ended(&ctx, &admin, &job_a, "job A is joined and has ended").await;
    let (copy, output) = ctx.transcode_joined_copy(&job_a);
    assert_eq!(output, pieces_a.join("r1-joined.mkv"));
    let joined = std::fs::read(&copy).expect("joined file");
    assert_eq!(assembled.output_size, Some(joined.len() as u64));
    // The hash itself is checked against the bytes in the assembler's own
    // tests.
    let digest = assembled.output_blake3.as_deref().expect("output hash");
    assert_eq!(digest.len(), 64);
    assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let packets =
        scryer_transcode_link::join::synth::read_packets(&joined).expect("joined matroska");
    assert_eq!(
        packets.iter().filter(|packet| packet.track == 1).count(),
        40
    );
    assert_eq!(
        packets.iter().filter(|packet| packet.track == 2).count(),
        50
    );
    // The pieces are removed after the join is recorded, with the queue's
    // lock released, so the job can show as ended before they are gone.
    wait_until("job A's joined pieces are deleted", || {
        let pieces = [pieces_a.join("r1-v0.mkv"), pieces_a.join("r1-side.mkv")];
        async move { pieces.iter().all(|piece| !piece.exists()) }
    })
    .await;

    // A second job goes to the freed worker; cancelling it pushes a cancel
    // and deletes only the upload file that job created.
    let source_b = source_bytes(UNIT as usize, 2);
    let file_b = seed_source(&ctx, library.path(), "B", &source_b).await;
    let job_b = ctx
        .app
        .queue_transcode_job(&admin, &file_b, &profile)
        .await
        .expect("queued")
        .id;
    let (_, _, run_b) = given(&mut control, &job_b).await;
    let partial = source_bytes(1000, 3);
    let answer = request(
        &second.send,
        &Route::UploadBlock {
            job: job_b.clone(),
            target: Target::Video {
                run: run_b,
                index: 0,
            },
            offset: 0,
        },
        Some(crc64(&partial)),
        partial,
    )
    .await;
    assert_eq!(answer.status, 204, "{:?}", answer.reason());
    let folder_b = scratch(&ctx).join(&job_b);
    let part_b = folder_b.join(format!("r{run_b}-v0.part"));
    assert!(part_b.exists());
    let unrelated = folder_b.join("synthetic-note.txt");
    std::fs::write(&unrelated, b"not the job's").expect("unrelated file");

    ctx.app
        .cancel_transcode_job(&admin, &job_b)
        .await
        .expect("cancelled");
    assert_eq!(control.next().await, Push::Cancel { job: job_b.clone() });
    wait_until("the cancelled job's upload file is deleted", || {
        let part_b = part_b.clone();
        async move { !part_b.exists() }
    })
    .await;
    assert!(unrelated.exists());
    assert_eq!(
        job(&ctx, &admin, &job_b).await.state,
        TranscodeJobState::Cancelled
    );

    // With the library mapped on the worker's host, a pass is given the
    // mapped file with its content proof, and runs to its join without a
    // single read over the link.
    let worker = registered.worker.worker.id.clone();
    ctx.app
        .set_transcode_storage_mappings(
            &admin,
            &ExecutorRef::Worker(worker.clone()),
            vec![StorageMappingInput {
                scryer_prefix: library.path().to_string_lossy().into_owned(),
                host_prefix: "/mnt/synthetic-library".to_string(),
            }],
        )
        .await
        .expect("mapped");
    let source_c = source_bytes(UNIT as usize + 500, 4);
    let file_c = seed_source(&ctx, library.path(), "C", &source_c).await;
    let job_c = ctx
        .app
        .queue_transcode_job(&admin, &file_c, &profile)
        .await
        .expect("queued")
        .id;
    let (run_c, mapped) = given_mapped(&mut control, &job_c).await;
    let mapped = mapped.expect("the pass carries the mapped file");
    assert_eq!(
        mapped.path,
        "/mnt/synthetic-library/Synthetic.Film.C.2024.mkv"
    );
    assert_eq!(mapped.size_bytes, source_c.len() as u64);
    let finished = upload(
        &second.send,
        &job_c,
        Target::Video {
            run: run_c,
            index: 0,
        },
        0,
        &video,
        1000,
    )
    .await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    let finished = upload(
        &second.send,
        &job_c,
        Target::Side { run: run_c },
        0,
        &side,
        500,
    )
    .await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    let done = request(
        &second.send,
        &Route::Report {
            job: job_c.clone(),
            run: run_c,
        },
        None,
        report_from(
            PassEnd::PassDone,
            Some(SourceUse {
                mode: SourceMode::Mapped,
                fallback: None,
            }),
        ),
    )
    .await;
    assert_eq!(done.status, 204, "{:?}", done.reason());
    assert_eq!(control.next().await, Push::Cancel { job: job_c.clone() });
    let assembled = joined_and_ended(&ctx, &admin, &job_c, "job C is joined and has ended").await;
    assert_eq!(assembled.ledger.sources.len(), 1);
    assert_eq!(
        assembled.ledger.sources[0].used.mode,
        TranscodeSourceMode::Mapped
    );

    // A mapped read that fails on the worker's host falls back: the next
    // run reads over the link, and the failure is not held against the job.
    let source_d = source_bytes(UNIT as usize, 5);
    let file_d = seed_source(&ctx, library.path(), "D", &source_d).await;
    let job_d = ctx
        .app
        .queue_transcode_job(&admin, &file_d, &profile)
        .await
        .expect("queued")
        .id;
    let (run_d, mapped) = given_mapped(&mut control, &job_d).await;
    assert!(mapped.is_some());
    let failed = request(
        &second.send,
        &Route::Report {
            job: job_d.clone(),
            run: run_d,
        },
        None,
        report_from(
            PassEnd::PassSourceFailed,
            Some(SourceUse {
                mode: SourceMode::Mapped,
                fallback: Some(link_mapped_codes::READ_FAILED.to_string()),
            }),
        ),
    )
    .await;
    assert_eq!(failed.status, 204, "{:?}", failed.reason());
    match control.next().await {
        Push::Pass {
            job, run, mapped, ..
        } => {
            assert_eq!(job, job_d);
            assert_eq!(run, run_d + 1);
            assert!(mapped.is_none(), "the next run reads over the link");
        }
        other => panic!("expected the next pass, got {other:?}"),
    }
    let held = job(&ctx, &admin, &job_d).await;
    assert_eq!(held.state, TranscodeJobState::Running);
    assert_eq!(held.failed_runs, 0);
    assert_eq!(
        held.ledger.sources[0].used.fallback.as_deref(),
        Some(link_mapped_codes::READ_FAILED)
    );
    ctx.app
        .cancel_transcode_job(&admin, &job_d)
        .await
        .expect("cancelled");
    assert_eq!(control.next().await, Push::Cancel { job: job_d.clone() });

    // The sources are never touched.
    for (name, bytes) in [
        ("A", &source_a),
        ("B", &source_b),
        ("C", &source_c),
        ("D", &source_d),
    ] {
        let path = library
            .path()
            .join(format!("Synthetic.Film.{name}.2024.mkv"));
        assert_eq!(&std::fs::read(path).expect("source kept"), bytes);
    }

    stop.cancel();
    tokio::time::timeout(BOUND, dispatcher)
        .await
        .expect("the dispatcher stopped")
        .expect("dispatcher");
}

/// The link listening and the dispatcher running for one test.
struct Wire {
    address: SocketAddr,
    stop: CancellationToken,
    dispatcher: JoinHandle<()>,
}

impl Wire {
    async fn start(ctx: &TestContext) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(
            ctx.transcode_link
                .start_on(
                    ctx.app.clone(),
                    listener,
                    address.to_string(),
                    ServeLimits::default(),
                )
                .await
                .expect("the link listens"),
        );
        let stop = CancellationToken::new();
        let dispatcher = {
            let app = ctx.app.clone();
            let stop = stop.clone();
            tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
        };
        Self {
            address,
            stop,
            dispatcher,
        }
    }

    /// Enrol a worker, check it in with `check_in` and open its control
    /// stream. Returns its connection, control stream and id.
    async fn enrol(
        &self,
        ctx: &TestContext,
        admin: &scryer_domain::User,
        name: &str,
        check_in: CheckIn,
    ) -> (Connected, Control, String) {
        let registered = ctx
            .app
            .register_transcode_worker(admin, name, None)
            .await
            .expect("registered");
        let pin = CorePin::Fingerprint(
            ctx.transcode_link
                .fingerprint()
                .expect("listening")
                .to_string(),
        );
        let me = Identity::generate();
        let connected = connect(self.address, &me, &pin, Some(&registered.enrolment_token))
            .await
            .expect("enrolled");
        assert_eq!(
            call(&connected.send, &Route::CheckIn, check_in.encode().unwrap()).await,
            (204, None)
        );
        let mut control = Control::open(&connected.send).await;
        // A job waiting for a worker like this one may be given to it as
        // soon as it checks in, before its control stream opens.
        assert!(matches!(control.next().await, Push::Retain { .. }));
        beat(&connected.send, 1, JobState::Idle).await;
        (connected, control, registered.worker.worker.id)
    }

    async fn stop(self) {
        self.stop.cancel();
        tokio::time::timeout(BOUND, self.dispatcher)
            .await
            .expect("the dispatcher stopped")
            .expect("dispatcher");
    }
}

/// The spec of the pass pushed for a job given to the worker.
async fn given_spec(
    control: &mut Control,
    job_id: &str,
) -> (u32, scryer_interface_transcode_link::command::PassSpec) {
    match control.next().await {
        Push::Job { job, .. } => assert_eq!(job, job_id),
        other => panic!("expected the job, got {other:?}"),
    }
    match control.next().await {
        Push::Pass { job, run, spec, .. } => {
            assert_eq!(job, job_id);
            (run, *spec)
        }
        other => panic!("expected the pass, got {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_eight_bit_source_raised_to_ten_goes_only_to_a_worker_that_reads_the_depth() {
    use scryer_interface_transcode_link::command::{BitDepth, fields};
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let wire = Wire::start(&ctx).await;
    let library = tempfile::tempdir().expect("library folder");
    // The profile asks for 10 bits.
    let profile = seed_profile(&ctx, &admin).await;

    // A worker that does not read `bit_depth` would encode at 8 bits and
    // say nothing; it is not given the job.
    let mut older = check_in();
    older.pass_fields.retain(|field| field != fields::BIT_DEPTH);
    let (_older, _older_control, older_id) = wire.enrol(&ctx, &admin, "Older worker", older).await;
    let source = source_bytes(UNIT as usize, 7);
    let file = seed_source_with(
        &ctx,
        library.path(),
        "Eight",
        &source,
        serde_json::json!({
            "container_format": "matroska",
            "streams": [
                { "kind": "video", "codec": "h264", "width": 1920, "height": 1080,
                  "metadata": { "bit_depth": 8 } },
                { "kind": "audio", "codec": "aac", "channels": 2 },
            ],
        }),
    )
    .await;
    let job_id = ctx
        .app
        .queue_transcode_job(&admin, &file, &profile)
        .await
        .expect("queued")
        .id;
    wait_until("the job waits for a newer worker", || {
        let ctx = &ctx;
        let admin = &admin;
        let job_id = &job_id;
        async move {
            let held = job(ctx, admin, job_id).await;
            // Not started, so Activity shows it on the waiting page.
            let waiting = ctx
                .app
                .waiting_transcode_jobs(admin, None, 0)
                .await
                .expect("waiting jobs")
                .jobs
                .into_iter()
                .find(|waiting| &waiting.id == job_id)
                .and_then(|waiting| waiting.waiting_for);
            held.state == TranscodeJobState::Queued
                && held.job_run_id.is_none()
                && waiting
                    == Some(
                        scryer_application::transcoding::jobs::refusal::JobReason::WaitingForNewerWorker.into(),
                    )
        }
    })
    .await;

    // A worker that reads it is given the pass with the output depth.
    let (_newer, mut control, newer_id) =
        wire.enrol(&ctx, &admin, "Newer worker", check_in()).await;
    let (_, spec) = given_spec(&mut control, &job_id).await;
    let video = spec.video.as_ref().expect("an encoded video");
    assert_eq!(video.bit_depth, BitDepth::Ten);
    assert!(spec.fields_used().contains(&fields::BIT_DEPTH));
    let held = job(&ctx, &admin, &job_id).await;
    assert_eq!(held.worker_id.as_deref(), Some(newer_id.as_str()));
    assert_ne!(held.worker_id.as_deref(), Some(older_id.as_str()));

    ctx.app
        .cancel_transcode_job(&admin, &job_id)
        .await
        .expect("cancelled");
    assert_eq!(
        control.next().await,
        Push::Cancel {
            job: job_id.clone()
        }
    );
    wire.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_source_with_an_attachment_is_joined_with_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let wire = Wire::start(&ctx).await;
    let library = tempfile::tempdir().expect("library folder");
    let profile = seed_profile(&ctx, &admin).await;
    let (worker, mut control, _) = wire.enrol(&ctx, &admin, "Worker", check_in()).await;

    let source = source_bytes(UNIT as usize, 8);
    let file = seed_source_with(
        &ctx,
        library.path(),
        "Fonts",
        &source,
        serde_json::json!({
            "container_format": "matroska",
            "streams": [
                { "kind": "video", "codec": "hevc", "width": 1920, "height": 1080,
                  "metadata": { "bit_depth": 10 } },
                { "kind": "audio", "codec": "aac", "channels": 2 },
            ],
            "attachments": [
                { "id": "1", "name": "synthetic.ttf", "media_type": "font/ttf", "size_bytes": 512 },
            ],
        }),
    )
    .await;
    let job_id = ctx
        .app
        .queue_transcode_job(&admin, &file, &profile)
        .await
        .expect("queued")
        .id;
    let (run, spec) = given_spec(&mut control, &job_id).await;
    assert!(
        spec.attachments,
        "the pass carries the source's attachments"
    );

    // The worker writes the video and a side piece that holds the font.
    let video = synthetic_video_segment();
    let font = scryer_transcode_link::join::synth::packet_bytes(9, 0, 512);
    let side = {
        use scryer_transcode_link::join::synth::{
            SynthFile, SynthPacket, SynthTrack, packet_bytes,
        };
        let file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::opus(1, 0xB1)],
            attachments: vec![(
                "synthetic.ttf".into(),
                "font/ttf".into(),
                font.clone(),
                0xC1,
            )],
            ..Default::default()
        };
        let packets: Vec<SynthPacket> = (0..50)
            .map(|k| SynthPacket::simple(1, k * 20, true, packet_bytes(2, k as u64, 24)))
            .collect();
        file.to_bytes(&packets)
    };
    let finished = upload(
        &worker.send,
        &job_id,
        Target::Video { run, index: 0 },
        0,
        &video,
        1000,
    )
    .await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    let finished = upload(&worker.send, &job_id, Target::Side { run }, 0, &side, 500).await;
    assert_eq!(finished.status, 204, "{:?}", finished.reason());
    let done = request(
        &worker.send,
        &Route::Report {
            job: job_id.clone(),
            run,
        },
        None,
        report_with(PassEnd::PassDone, None, Some(1)),
    )
    .await;
    assert_eq!(done.status, 204, "{:?}", done.reason());
    assert_eq!(
        control.next().await,
        Push::Cancel {
            job: job_id.clone()
        }
    );

    joined_and_ended(&ctx, &admin, &job_id, "the job is joined and has ended").await;
    let (copy, _) = ctx.transcode_joined_copy(&job_id);
    let details = scryer_application::probe_media_file(&copy).expect("the joined file reads");
    assert_eq!(details.attachments.len(), 1, "{:?}", details.attachments);
    assert_eq!(
        details.attachments[0].name.as_deref(),
        Some("synthetic.ttf")
    );
    assert_eq!(details.attachments[0].size_bytes, font.len() as u64);

    wire.stop().await;
}

// A worker Scryer starts over an SSH host's session: the real worker,
// started through the in-process SSH server, with its link on the command's
// standard input and output.

/// Set by an SSH host's worker script: the worker's own arguments.
#[cfg(unix)]
const SSH_WORKER_ARGS_ENV: &str = "SCRYER_TEST_SSH_WORKER_ARGS";

/// Not a test of its own. When this binary is started as an SSH host's
/// worker (by the script [`ssh_host_files`] writes), it runs the worker's
/// own command line, `scryer_transcode_worker::cli::run`, with the
/// arguments Scryer gave, and ends the process with its exit code;
/// otherwise it does nothing. The script moved the command's standard
/// output to descriptor 3, as the test harness writes to standard output
/// first; it is put back before the worker starts.
#[cfg(unix)]
#[test]
fn ssh_worker_entry() {
    let Ok(args) = std::env::var(SSH_WORKER_ARGS_ENV) else {
        return;
    };
    // SAFETY: descriptors 3 and 1 are this process's own; nothing else
    // writes to standard output from here on.
    let moved = unsafe { libc::dup2(3, 1) };
    assert_eq!(moved, 1, "standard output put back");
    let code = scryer_transcode_worker::cli::run(args.split(' ').map(std::ffi::OsString::from));
    // `ExitCode` gives no number on stable Rust: find the one it equals.
    let status = (0..=u8::MAX)
        .find(|n| std::process::ExitCode::from(*n) == code)
        .map_or(1, i32::from);
    std::process::exit(status)
}

/// A stand-in ffmpeg for the real worker: it answers the worker's probes
/// as an ffmpeg 8.1 with libsvtav1 and libopus, and a pass (the one call
/// naming a segment list) writes one synthetic video segment, its list and
/// a synthetic audio side stream on standard output. While the file `hold`
/// exists, a pass waits before writing anything.
#[cfg(unix)]
fn ssh_host_ffmpeg(segment: &Path, side: &Path, hold: &Path) -> String {
    format!(
        r#"#!/bin/sh
case "$*" in
*-segment_list*)
  while [ -e '{hold}' ]; do sleep 0.05; done
  cat '{segment}' > v0000.mkv
  printf 'v0000.mkv,0.0,1.6\n' >> v.csv
  cat '{side}'
  exit 0 ;;
"-hide_banner -version") cat <<'END'
ffmpeg version 8.1.1 Copyright (c) 2000-2026 the FFmpeg developers
built with gcc 14.2.0
configuration: --enable-gpl --enable-libsvtav1 --enable-libopus
libavutil      60. 26.101 / 60. 26.101
libavcodec     62. 28.101 / 62. 28.101
END
;;
"-hide_banner -encoders") cat <<'END'
Encoders:
 ------
 V....D libsvtav1            SVT-AV1(Scalable Video Technology for AV1) encoder (codec av1)
 A....D libopus              libopus Opus (codec opus)
END
;;
"-hide_banner -decoders") cat <<'END'
Decoders:
 ------
 VFS..D hevc                 HEVC (High Efficiency Video Coding)
 A....D aac                  AAC (Advanced Audio Coding)
END
;;
"-hide_banner -hwaccels") printf 'Hardware acceleration methods:\n\n' ;;
"-hide_banner -demuxers") printf 'Formats:\n ---\n D  matroska,webm   Matroska / WebM\n' ;;
"-hide_banner -muxers") printf 'Formats:\n ---\n  E  matroska        Matroska\n' ;;
"-hide_banner -filters") printf 'Filters:\n  ------\n'
  for f in aformat aresample crop format fps pad scale setparams setsar zscale; do
  printf ' .. %-16s V->V       A filter.\n' "$f"
done ;;
"-hide_banner -bsfs") printf 'Bitstream filters:\nhevc_mp4toannexb\n' ;;
"-hide_banner -protocols") printf 'Supported file protocols:\nInput:\n  file\n  pipe\nOutput:\n  file\n  pipe\n' ;;
"-hide_banner -buildconf") printf '\n  configuration:\n    --enable-gpl\n    --enable-libsvtav1\n    --enable-libopus\n' ;;
"-hide_banner -h encoder=libsvtav1") cat <<'END'
Encoder libsvtav1 [SVT-AV1(Scalable Video Technology for AV1) encoder]:
    General capabilities: delay threads
    Threading capabilities: other
    Supported pixel formats: yuv420p yuv420p10le
END
;;
*) exit 1 ;;
esac
"#,
        segment = segment.display(),
        side = side.display(),
        hold = hold.display(),
    )
}

/// The host's side of an SSH host, in `dir`: its scratch folder, the
/// stand-in ffmpeg, and the worker script that starts this test binary as
/// the worker. Returns (scratch, ffmpeg, worker script, hold file).
#[cfg(unix)]
fn ssh_host_files(dir: &Path) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let executable = |path: &Path, body: &str| {
        std::fs::write(path, body).expect("script written");
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    };
    let scratch = dir.join("scratch");
    std::fs::create_dir_all(&scratch).expect("scratch");
    let segment = dir.join("segment.mkv");
    std::fs::write(&segment, synthetic_video_segment()).expect("segment");
    let side = dir.join("side.mka");
    std::fs::write(&side, synthetic_side_stream()).expect("side stream");
    let hold = dir.join("hold");
    let ffmpeg = dir.join("ffmpeg");
    executable(&ffmpeg, &ssh_host_ffmpeg(&segment, &side, &hold));
    let me = std::env::current_exe().expect("this test binary");
    let worker = dir.join("scryer-transcode-worker");
    executable(
        &worker,
        &format!(
            "#!/bin/sh\nexec 3>&1 1>&2\n{SSH_WORKER_ARGS_ENV}=\"$* --scratch-floor-gib 0 --no-nice\" exec '{}' --exact ssh_worker_entry --nocapture --test-threads 1\n",
            me.display()
        ),
    );
    (scratch, ffmpeg, worker, hold)
}

/// The managed worker Scryer starts as its own worker, in `dir`: the real
/// worker, run by this test binary's [`ssh_worker_entry`] with the arguments
/// Scryer gives it. Scryer starts it with a cleared environment, so the
/// script sets what the entry reads itself.
#[cfg(unix)]
pub(crate) fn local_worker_script(dir: &std::path::Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let me = std::env::current_exe().expect("this test binary");
    let worker = dir.join("scryer-transcode-worker-local");
    std::fs::write(
        &worker,
        format!(
            "#!/bin/sh\nexec 3>&1 1>&2\n{SSH_WORKER_ARGS_ENV}=\"$*\" exec '{}' --exact ssh_worker_entry --nocapture --test-threads 1\n",
            me.display()
        ),
    )
    .expect("script written");
    std::fs::set_permissions(&worker, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    worker
}

/// The worker an SSH host runs, as its host shows it.
#[cfg(unix)]
async fn host_worker(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    host_id: &str,
) -> Option<TranscodeWorkerView> {
    ctx.app
        .transcode_ssh_host_workers(admin)
        .await
        .expect("the hosts' workers")
        .remove(host_id)
}

/// The worker's scratch lock file.
#[cfg(unix)]
fn scratch_lock(scratch: &Path) -> PathBuf {
    scratch.join("scryer-transcode").join(".lock")
}

/// Whether the worker's scratch folder is free: no worker process holds
/// its lock. The lock file must exist: a worker that never made it proves
/// nothing either way.
#[cfg(unix)]
fn scratch_free(scratch: &Path) -> bool {
    std::fs::OpenOptions::new()
        .write(true)
        .open(scratch_lock(scratch))
        .is_ok_and(|lock| lock.try_lock().is_ok())
}

/// An SSH host served by the in-process SSH server, with Scryer's link and
/// dispatcher running.
#[cfg(unix)]
struct SshRig {
    ctx: TestContext,
    admin: scryer_domain::User,
    server: scryer_tunnel::test_support::SshServerDouble,
    proxy_id: String,
    stop: CancellationToken,
    dispatcher: JoinHandle<()>,
    host_dir: tempfile::TempDir,
    scratch: PathBuf,
    ffmpeg: PathBuf,
    worker_script: PathBuf,
    hold: PathBuf,
}

#[cfg(unix)]
impl SshRig {
    async fn start() -> Self {
        use scryer_application::NewProxyConfig;
        use scryer_tunnel::test_support::{CLIENT_ED25519_PEM, SshServerDouble, SshServerOptions};

        let ctx = TestContext::new().await;
        let admin = ctx.app.find_or_create_default_user().await.expect("admin");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(
            ctx.transcode_link
                .start_on(
                    ctx.app.clone(),
                    listener,
                    address.to_string(),
                    ServeLimits::default(),
                )
                .await
                .expect("the link listens"),
        );
        let stop = CancellationToken::new();
        let dispatcher = {
            let app = ctx.app.clone();
            let stop = stop.clone();
            tokio::spawn(async move {
                app.run_transcode_dispatcher(stop).await;
            })
        };
        let host_dir = tempfile::tempdir().expect("host folder");
        let (scratch, ffmpeg, worker_script, hold) = ssh_host_files(host_dir.path());
        let server = SshServerDouble::start(SshServerOptions {
            allow_exec: true,
            ..SshServerOptions::default()
        })
        .await;
        let proxy = ctx
            .app
            .create_proxy_config(
                &admin,
                NewProxyConfig {
                    name: "Synthetic SSH host".to_string(),
                    provider_type: scryer_domain::ProxyProviderType::SshTunnel,
                    protocol: None,
                    base_url: format!("ssh://{}", server.addr()),
                    request_timeout_seconds: None,
                    is_enabled: true,
                    username: Some("operator".to_string()),
                    password: None,
                    remote_dns: None,
                    private_key: Some(CLIENT_ED25519_PEM.to_string()),
                    private_key_passphrase: None,
                    peer_public_key: None,
                    preshared_key: None,
                    tunnel_addresses: None,
                    tunnel_dns_servers: None,
                    tunnel_mtu: None,
                    tunnel_keepalive_seconds: None,
                    reach_through_proxy_config_id: None,
                },
            )
            .await
            .expect("proxy config");
        Self {
            ctx,
            admin,
            server,
            proxy_id: proxy.id,
            stop,
            dispatcher,
            host_dir,
            scratch,
            ffmpeg,
            worker_script,
            hold,
        }
    }

    /// Save an enabled host whose worker is at `worker_path`.
    async fn host(&self, worker_path: &Path) -> String {
        use scryer_application::transcoding::ssh_hosts::TranscodeSshHostInput;
        self.ctx
            .app
            .create_transcode_ssh_host(
                &self.admin,
                TranscodeSshHostInput {
                    name: "Synthetic SSH host".to_string(),
                    proxy_config_id: self.proxy_id.clone(),
                    ffmpeg_path: Some(self.ffmpeg.to_string_lossy().into_owned()),
                    worker_path: worker_path.to_string_lossy().into_owned(),
                    scratch_dir: self.scratch.to_string_lossy().into_owned(),
                    is_enabled: true,
                },
            )
            .await
            .expect("ssh host")
            .host
            .id
    }

    /// Save an enabled host running the real worker, and wait for it to
    /// check in.
    async fn running_host(&self) -> String {
        let host = self.host(&self.worker_script.clone()).await;
        wait_until("the started worker to check in", || async {
            host_worker(&self.ctx, &self.admin, &host)
                .await
                .is_some_and(|view| view.connected && view.status == WorkerStatus::Seen)
        })
        .await;
        host
    }

    /// How many times a worker was started on the host.
    fn starts(&self) -> usize {
        self.server
            .remote_records()
            .exec_commands
            .iter()
            .filter(|command| command.contains("--link-stdio"))
            .count()
    }

    /// Wait until `count` worker runs have ended on the host.
    async fn ended(&self, count: usize) {
        self.server
            .wait_for_remote(|records| {
                (records
                    .finished
                    .iter()
                    .filter(|finished| finished.command.contains("--link-stdio"))
                    .count()
                    >= count)
                    .then_some(())
            })
            .await;
    }

    /// A job queued for a synthetic source, running on the host's worker
    /// and held in its pass until the hold file goes.
    async fn held_job(&self, host: &str) -> String {
        std::fs::write(&self.hold, b"").expect("hold");
        let library = self.host_dir.path().join("library");
        std::fs::create_dir_all(&library).expect("library");
        let profile = seed_profile(&self.ctx, &self.admin).await;
        let source = source_bytes(2 * UNIT as usize + 1000, 7);
        let file = seed_source(&self.ctx, &library, "SSH held", &source).await;
        let job_id = self
            .ctx
            .app
            .queue_transcode_job(&self.admin, &file, &profile)
            .await
            .expect("queued")
            .id;
        let worker = scryer_application::transcoding::ssh_workers::executor_id(host);
        wait_until("the job to run on the host's worker", || async {
            let job = job(&self.ctx, &self.admin, &job_id).await;
            job.state == TranscodeJobState::Running && job.worker_id.as_deref() == Some(&worker)
        })
        .await;
        job_id
    }

    /// Wait until the job is back in the queue or running again, off the
    /// worker it was on, and return it.
    async fn given_back(&self, job_id: &str, worker: &str) -> TranscodeJob {
        wait_until("the job to be given back", || async {
            let job = job(&self.ctx, &self.admin, job_id).await;
            job.worker_id.as_deref() != Some(worker) || job.state != TranscodeJobState::Running
        })
        .await;
        job(&self.ctx, &self.admin, job_id).await
    }

    async fn finish(self) {
        let _ = std::fs::remove_file(&self.hold);
        self.stop.cancel();
        self.dispatcher.await.expect("the dispatcher stops");
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_ssh_host_runs_the_worker_scryer_starts_and_starts_it_again_when_the_session_ends() {
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    // Saving an enabled host starts its worker, which checks in as the
    // host's own worker record.
    let host = rig.running_host().await;
    assert!(
        scratch_lock(&rig.scratch).exists(),
        "the running worker made its scratch lock"
    );
    assert!(
        !scratch_free(&rig.scratch),
        "the running worker holds its scratch"
    );

    // A job runs on it to the end: read over the link, pieces uploaded,
    // joined and placed.
    let library = tempfile::tempdir().expect("library folder");
    let profile = seed_profile(ctx, admin).await;
    let source = source_bytes(2 * UNIT as usize + 1000, 7);
    let file = seed_source(ctx, library.path(), "SSH", &source).await;
    let job_id = ctx
        .app
        .queue_transcode_job(admin, &file, &profile)
        .await
        .expect("queued")
        .id;
    let ended = joined_and_ended(ctx, admin, &job_id, "the SSH host's job to end").await;
    let (copy, _) = ctx.transcode_joined_copy(&ended.id);
    let joined = std::fs::read(&copy).expect("joined file");
    assert_eq!(ended.output_size, Some(joined.len() as u64));
    // The host's worker is shown with the host, not among enrolled workers.
    let workers: Vec<String> = ctx
        .app
        .list_transcode_workers(admin)
        .await
        .expect("listed")
        .workers
        .into_iter()
        .map(|view| view.worker.id)
        .collect();
    assert!(workers.is_empty(), "{workers:?}");

    // A session that ends is opened again, and the host's worker started
    // again presents the same key.
    let first_key = host_worker(ctx, admin, &host)
        .await
        .expect("the host's worker")
        .worker
        .public_key;
    assert!(first_key.is_some());
    rig.server.drop_connections();
    wait_until("the worker to be started again", || async {
        rig.starts() == 2
            && host_worker(ctx, admin, &host)
                .await
                .is_some_and(|view| view.connected)
    })
    .await;
    assert_eq!(
        host_worker(ctx, admin, &host)
            .await
            .expect("the host's worker")
            .worker
            .public_key,
        first_key
    );

    // Turning the host off stops its worker: its input closes, which ends
    // the worker and frees its scratch folder.
    ctx.app
        .set_transcode_ssh_host_enabled(admin, &host, false)
        .await
        .expect("host turned off");
    rig.ended(2).await;
    wait_until("the scratch folder to be free", || async {
        scratch_free(&rig.scratch)
    })
    .await;
    wait_until("the worker to be disconnected", || async {
        !host_worker(ctx, admin, &host)
            .await
            .expect("the host's worker")
            .connected
    })
    .await;
    rig.finish().await;
}

/// Turning a host off, or removing it, while its worker runs a job gives
/// the job back at once, with no loss counted.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_job_on_a_host_turned_off_or_removed_goes_back_without_a_loss() {
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    let host = rig.running_host().await;
    let worker = scryer_application::transcoding::ssh_workers::executor_id(&host);
    let job_id = rig.held_job(&host).await;

    ctx.app
        .set_transcode_ssh_host_enabled(admin, &host, false)
        .await
        .expect("host turned off");
    let back = rig.given_back(&job_id, &worker).await;
    assert_eq!(back.state, TranscodeJobState::Queued);
    assert!(back.ledger.lost.is_none(), "{:?}", back.ledger.lost);

    // On again, the job runs there again; removing the host gives it back
    // the same way and removes the host's worker record.
    ctx.app
        .set_transcode_ssh_host_enabled(admin, &host, true)
        .await
        .expect("host turned on");
    wait_until("the job to run on the host again", || async {
        let job = job(ctx, admin, &job_id).await;
        job.state == TranscodeJobState::Running && job.worker_id.as_deref() == Some(&worker)
    })
    .await;
    ctx.app
        .remove_transcode_ssh_host(admin, &host)
        .await
        .expect("host removed");
    let back = rig.given_back(&job_id, &worker).await;
    assert_eq!(back.state, TranscodeJobState::Queued);
    assert!(back.ledger.lost.is_none(), "{:?}", back.ledger.lost);
    wait_until("the host's worker record to go", || async {
        host_worker(ctx, admin, &host).await.is_none()
    })
    .await;
    rig.finish().await;
}

/// A session that drops in the middle of a pass loses that run: the worker
/// is started again and the job runs again to a joined output.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_dropped_mid_pass_loses_the_run_and_the_job_runs_again() {
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    let host = rig.running_host().await;
    let job_id = rig.held_job(&host).await;
    let first_run = job(ctx, admin, &job_id).await.run;

    rig.server.drop_connections();
    std::fs::remove_file(&rig.hold).expect("hold released");
    wait_until("the job to be joined after running again", || async {
        job(ctx, admin, &job_id).await.output_blake3.is_some()
    })
    .await;
    let ended = job(ctx, admin, &job_id).await;
    assert!(ended.run > first_run, "it ran again");
    assert!(rig.starts() >= 2, "the worker was started again");
    rig.finish().await;
}

/// A worker that presents another key (its state folder was lost) is not
/// started again until its key is reset; then it links with the new key.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_with_a_new_key_waits_for_a_reset_and_then_links() {
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    let host = rig.running_host().await;
    let first_key = host_worker(ctx, admin, &host)
        .await
        .expect("the host's worker")
        .worker
        .public_key;

    // The worker's state folder goes; its next start presents a new key.
    std::fs::remove_dir_all(rig.scratch.join("scryer-transcode-state")).expect("state removed");
    rig.server.drop_connections();
    wait_until("the new key to be refused", || async {
        ctx.app
            .transcode_ssh_host_worker_state(&host)
            .last_exit_reason
            .as_ref()
            .map(|reason| reason.code())
            == Some(started_refusal::StartedWorkerReason::KeyMismatch.code())
    })
    .await;
    let starts = rig.starts();
    assert_eq!(starts, 2);
    assert_eq!(
        ctx.app
            .transcode_ssh_host_worker_state(&host)
            .starting_again_at,
        None,
        "it is not started again by itself"
    );

    ctx.app
        .reset_transcode_ssh_host_worker_key(admin, &host)
        .await
        .expect("key reset");
    wait_until("the worker to link with its new key", || async {
        host_worker(ctx, admin, &host)
            .await
            .is_some_and(|view| view.connected && view.worker.public_key.is_some())
    })
    .await;
    assert_eq!(rig.starts(), 3);
    assert_ne!(
        host_worker(ctx, admin, &host)
            .await
            .expect("the host's worker")
            .worker
            .public_key,
        first_key
    );
    rig.finish().await;
}

/// A change to how a host is reached starts its worker again. (A rename
/// does not: see the proxy workflow's tests.)
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_to_how_the_host_is_reached_starts_its_worker_again() {
    use scryer_application::ProxyConfigUpdate;
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    let host = rig.running_host().await;

    ctx.app
        .update_proxy_config(
            admin,
            ProxyConfigUpdate {
                id: rig.proxy_id.clone(),
                request_timeout_seconds: Some(45),
                ..ProxyConfigUpdate::default()
            },
        )
        .await
        .expect("timeout changed");
    wait_until("the worker to be started again", || async {
        rig.starts() == 2
            && host_worker(ctx, admin, &host)
                .await
                .is_some_and(|view| view.connected)
    })
    .await;
    rig.finish().await;
}

/// A worker path the host cannot run ends with the code for why.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_the_host_cannot_run_ends_with_why() {
    let rig = SshRig::start().await;
    let (ctx, admin) = (&rig.ctx, &rig.admin);
    let missing = rig.host_dir.path().join("no-such-worker");
    // Shells differ on `exec` of a missing file: dash and bash end with
    // 127, macOS's /bin/sh with 126. The code follows the host's status.
    let shell_status = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("exec '{}' 2>/dev/null", missing.display()))
        .status()
        .expect("the shell runs")
        .code();
    let expected = match shell_status {
        Some(127) => ssh_worker_refusal::SshWorkerReason::NotFound.code(),
        Some(126) => ssh_worker_refusal::SshWorkerReason::NotExecutable.code(),
        other => panic!("unexpected shell status {other:?}"),
    };
    let host = rig.host(&missing).await;
    wait_until("the missing worker to be reported", || async {
        ctx.app
            .transcode_ssh_host_worker_state(&host)
            .last_exit_reason
            .as_ref()
            .map(|reason| reason.code())
            == Some(expected)
    })
    .await;
    ctx.app
        .remove_transcode_ssh_host(admin, &host)
        .await
        .expect("host removed");

    let not_executable = rig.host_dir.path().join("not-executable");
    std::fs::write(&not_executable, b"#!/bin/sh\n").expect("written");
    let host = rig.host(&not_executable).await;
    wait_until("the unrunnable worker to be reported", || async {
        ctx.app
            .transcode_ssh_host_worker_state(&host)
            .last_exit_reason
            .as_ref()
            .map(|reason| reason.code())
            == Some(ssh_worker_refusal::SshWorkerReason::NotExecutable.code())
    })
    .await;
    rig.finish().await;
}

// "Transcode on this machine": Scryer starts the managed worker as a child,
// with the link on the child's standard streams. Here the managed worker is
// [`local_worker_script`], which runs the real worker.

/// Scryer's own worker as listed, once it has a record.
#[cfg(unix)]
async fn local_worker(
    ctx: &TestContext,
    admin: &scryer_domain::User,
) -> Option<TranscodeWorkerView> {
    ctx.app
        .transcode_local_worker(admin)
        .await
        .expect("the local worker reads")
        .worker
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scryer_runs_its_own_worker_while_transcoding_on_this_machine_is_on() {
    use scryer_application::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID;
    use scryer_application::transcoding::local_ffmpeg::ManagedBinary;
    use scryer_application::transcoding::local_worker::local_worker_scratch;
    use scryer_interface_transcode_link::command::{TrialEnd, TrialSpec};

    let ctx = TestContext::new().await;
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            scryer_infrastructure_sql::types::SettingDefinitionSeed {
                category: "transcoding".into(),
                scope: "system".into(),
                key_name: scryer_application::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY
                    .into(),
                data_type: "boolean".into(),
                default_value_json: "false".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("the switch is defined");
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    // No listening address is configured: Scryer's own worker reaches the
    // link over its streams and needs none.
    ctx.transcode_link
        .start_for_started_workers(ctx.app.clone())
        .await
        .expect("the link is ready");
    let stop = CancellationToken::new();
    let dispatcher = {
        let app = ctx.app.clone();
        let stop = stop.clone();
        tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
    };
    let tools = tempfile::tempdir().expect("tools folder");
    let (_, ffmpeg, _, _) = ssh_host_files(tools.path());
    // The stand-in also passes a trial: its input is generated by lavfi.
    let body = std::fs::read_to_string(&ffmpeg)
        .expect("stand-in")
        .replace("*) exit 1 ;;", "*lavfi*) exit 0 ;;\n*) exit 1 ;;");
    std::fs::write(&ffmpeg, body).expect("stand-in written");
    let worker_scratch = local_worker_scratch(&scratch(&ctx));

    // Installed, then switched on: the worker starts and checks in under
    // the local id.
    ctx.managed_worker
        .set_active(Some(local_worker_script(tools.path())));
    ctx.managed_ffmpeg.set_active(Some(ffmpeg.clone()));
    let mut changed = ctx.app.subscribe_local_transcode_worker();
    changed.borrow_and_update();
    ctx.app
        .set_transcode_local_ffmpeg_enabled(&admin, true)
        .await
        .expect("switched on");
    wait_until("Scryer's own worker to check in", || async {
        local_worker(&ctx, &admin).await.is_some_and(|view| {
            view.connected && view.status == WorkerStatus::Seen && view.takes_jobs
        })
    })
    .await;
    assert!(
        !scratch_free(&worker_scratch),
        "the running worker holds its scratch"
    );
    assert!(
        changed.has_changed().expect("the signal is open"),
        "its start and check-in are signalled"
    );
    let status = ctx
        .app
        .transcode_local_worker(&admin)
        .await
        .expect("the local worker reads");
    assert_eq!(status.last_exit, None, "no process ended yet");
    assert_eq!(status.restarting_at, None, "it is not waiting to start");
    let listed: Vec<String> = ctx
        .app
        .list_transcode_workers(&admin)
        .await
        .expect("listed")
        .workers
        .into_iter()
        .map(|view| view.worker.id)
        .collect();
    assert!(
        listed.is_empty(),
        "it is not listed among workers: {listed:?}"
    );

    // A job runs on it to the end: read over the link, pieces uploaded,
    // joined and placed.
    let library = tempfile::tempdir().expect("library folder");
    let profile = seed_profile(&ctx, &admin).await;
    let source = source_bytes(2 * UNIT as usize + 1000, 11);
    let file = seed_source(&ctx, library.path(), "Local", &source).await;
    let job_id = ctx
        .app
        .queue_transcode_job(&admin, &file, &profile)
        .await
        .expect("queued")
        .id;
    let ended = joined_and_ended(&ctx, &admin, &job_id, "the local worker's job to end").await;
    let (copy, _) = ctx.transcode_joined_copy(&ended.id);
    let joined = std::fs::read(&copy).expect("joined file");
    assert_eq!(ended.output_size, Some(joined.len() as u64));

    // A trial runs on it.
    let trial = ctx
        .app
        .run_trial_on_worker(
            LOCAL_EXECUTOR_ID,
            TrialSpec {
                video_arguments: vec![
                    "-c:v".into(),
                    "libsvtav1".into(),
                    "-crf".into(),
                    "30".into(),
                ],
                audio_arguments: Vec::new(),
            },
            Duration::from_secs(150),
        )
        .await
        .expect("the worker store reads")
        .expect("the trial runs");
    assert!(matches!(trial, TrialEnd::Passed { .. }), "{trial:?}");

    // A test that is still running is stopped by its user. The stand-in
    // now notes that it runs a trial, and holds it until the gate file
    // exists, which it never does.
    let gate = tools.path().join("trial-gate");
    let encoding = tools.path().join("trial-encoding");
    let held = std::fs::read_to_string(&ffmpeg).expect("stand-in").replace(
        "*lavfi*) exit 0 ;;",
        &format!(
            "*lavfi*)\n  : > '{}'\n  while [ ! -e '{}' ]; do sleep 0.05; done\n  exit 0 ;;",
            encoding.display(),
            gate.display()
        ),
    );
    std::fs::write(&ffmpeg, held).expect("stand-in rewritten");
    assert!(
        !ctx.app
            .cancel_transcode_arguments_test(&admin)
            .await
            .expect("cancel"),
        "no test runs yet"
    );
    let expert = scryer_application::transcode_profiles::TranscodeExpert {
        video_arguments: Some("-c:v libsvtav1 -crf 30".to_string()),
        audio_arguments: None,
    };
    let cancelled =
        Some(scryer_application::transcode_profiles::arguments_test::refusal::ArgumentsTestReason::Cancelled.code());

    // One cancel sent right behind the test stops it. The two run together,
    // the test first, as two requests do.
    let (stopped, asked_to_stop) = tokio::join!(
        biased;
        ctx.app.test_transcode_arguments(
            &admin,
            &expert,
            scryer_application::transcode_profiles::arguments_test::TestMachine::ScryerFfmpeg,
        ),
        ctx.app.cancel_transcode_arguments_test(&admin),
    );
    assert!(
        asked_to_stop.expect("cancel"),
        "a test that has just begun takes a cancel"
    );
    let stopped = stopped.expect("a stopped test is a result");
    assert!(!stopped.passed);
    assert_eq!(
        stopped.reason.as_ref().map(|reason| reason.code()),
        cancelled
    );
    // Should the test have reached its worker first, its note goes, so the
    // next one is read from its own run.
    let _ = std::fs::remove_file(&encoding);

    // One cancel stops a test its worker is encoding.
    let running = {
        let app = ctx.app.clone();
        let admin = admin.clone();
        let expert = expert.clone();
        tokio::spawn(async move {
            app.test_transcode_arguments(
                &admin,
                &expert,
                scryer_application::transcode_profiles::arguments_test::TestMachine::ScryerFfmpeg,
            )
            .await
        })
    };
    wait_until("the worker to encode the test", || async {
        encoding.exists()
    })
    .await;
    assert!(
        ctx.app
            .cancel_transcode_arguments_test(&admin)
            .await
            .expect("cancel"),
        "a running test takes a cancel"
    );
    let stopped = running
        .await
        .expect("the test's task ends")
        .expect("a stopped test is a result");
    assert!(!stopped.passed);
    assert_eq!(
        stopped.reason.as_ref().map(|reason| reason.code()),
        cancelled
    );
    assert!(
        !ctx.app
            .cancel_transcode_arguments_test(&admin)
            .await
            .expect("cancel"),
        "an ended test is not there to stop"
    );
    // Its worker is free again: the next trial is taken, and passes once
    // the gate opens.
    std::fs::write(&gate, b"").expect("gate opened");
    let again = ctx
        .app
        .run_trial_on_worker(
            LOCAL_EXECUTOR_ID,
            TrialSpec {
                video_arguments: vec!["-c:v".into(), "libsvtav1".into()],
                audio_arguments: Vec::new(),
            },
            Duration::from_secs(150),
        )
        .await
        .expect("the worker store reads")
        .expect("the trial runs");
    assert!(matches!(again, TrialEnd::Passed { .. }), "{again:?}");

    // Switched off, the worker ends and its scratch is free.
    ctx.app
        .set_transcode_local_ffmpeg_enabled(&admin, false)
        .await
        .expect("switched off");
    wait_until("the local worker to end", || async {
        scratch_free(&worker_scratch)
            && local_worker(&ctx, &admin)
                .await
                .is_some_and(|view| !view.connected)
    })
    .await;
    // A stop is not a wait to start again.
    let status = ctx
        .app
        .transcode_local_worker(&admin)
        .await
        .expect("the local worker reads");
    assert_eq!(status.restarting_at, None);

    // Its state folder, and with it its key, is lost while it is off: on
    // again, its record takes the new key it presents.
    let key_before = local_worker(&ctx, &admin)
        .await
        .expect("its record stays")
        .worker
        .public_key;
    assert!(key_before.is_some(), "its first start kept its key");
    std::fs::remove_dir_all(worker_scratch.join("scryer-transcode-state"))
        .expect("its state folder goes");
    ctx.app
        .set_transcode_local_ffmpeg_enabled(&admin, true)
        .await
        .expect("switched on");
    wait_for_local_ffmpeg(&ctx, &admin, "8.1.1").await;
    let key_after = local_worker(&ctx, &admin)
        .await
        .expect("its record")
        .worker
        .public_key;
    assert!(key_after.is_some());
    assert_ne!(key_after, key_before, "the record took the presented key");

    // Moved to another ffmpeg while it runs: the new worker starts only
    // once the one before has ended, so it never finds its scratch held.
    // The moved ffmpeg reports another version, so its worker is told apart.
    let moved = tools.path().join("ffmpeg-moved");
    std::fs::copy(&ffmpeg, &moved).expect("stand-in copied");
    let body = std::fs::read_to_string(&moved)
        .expect("stand-in")
        .replace("ffmpeg version 8.1.1", "ffmpeg version 8.1.2");
    std::fs::write(&moved, body).expect("stand-in written");
    ctx.managed_ffmpeg.set_active(Some(moved));
    ctx.app
        .set_transcode_local_ffmpeg_enabled(&admin, true)
        .await
        .expect("the queue is rung");
    wait_for_local_ffmpeg(&ctx, &admin, "8.1.2").await;
    let status = ctx
        .app
        .transcode_local_worker(&admin)
        .await
        .expect("the local worker reads");
    assert_eq!(status.last_exit, None, "no worker ended on its own");
    assert_eq!(status.restarting_at, None);

    // Scryer's shutdown stops it and waits for it to end.
    ctx.app.stop_transcoding_for_shutdown().await;
    assert!(
        scratch_free(&worker_scratch),
        "the worker ended before shutdown went on"
    );

    stop.cancel();
    dispatcher.await.expect("the dispatcher stops");
}

/// A comparison runs on Scryer's own worker: the worker copies the stretch
/// and encodes the copy, both reach Scryer's scratch under the names Scryer
/// builds, and the user's next comparison replaces it and its files.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_comparison_runs_on_scryers_own_worker_and_the_next_one_replaces_it() {
    use scryer_application::transcode_profiles::arguments_test::{TestMachine, refusal};
    use scryer_application::transcoding::compare::{
        CompareHalf, ComparisonRequest, ComparisonState,
    };
    use scryer_application::transcoding::local_ffmpeg::ManagedBinary;

    let ctx = TestContext::new().await;
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            scryer_infrastructure_sql::types::SettingDefinitionSeed {
                category: "transcoding".into(),
                scope: "system".into(),
                key_name: scryer_application::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY
                    .into(),
                data_type: "boolean".into(),
                default_value_json: "false".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("the switch is defined");
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(
        ctx.transcode_link
            .start_on(
                ctx.app.clone(),
                listener,
                address.to_string(),
                ServeLimits::default(),
            )
            .await
            .expect("the link listens"),
    );
    let stop = CancellationToken::new();
    let dispatcher = {
        let app = ctx.app.clone();
        let stop = stop.clone();
        tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
    };
    // The stand-in lists the mp4 muxer, and writes a comparison's commands
    // (each writes MP4) into the file each names last.
    let tools = tempfile::tempdir().expect("tools folder");
    let (_, ffmpeg, _, _) = ssh_host_files(tools.path());
    let body = std::fs::read_to_string(&ffmpeg)
        .expect("stand-in")
        .replace(
            "case \"$*\" in\n",
            "case \"$*\" in\n*\"-f mp4 \"*)\n  for last; do :; done\n  printf '%s\\n' \"$@\" > \"$last\"\n  exit 0 ;;\n",
        )
        .replace(
            "  E  matroska        Matroska\\n",
            "  E  matroska        Matroska\\n  E  mp4             MP4\\n",
        );
    std::fs::write(&ffmpeg, body).expect("stand-in written");
    ctx.managed_worker
        .set_active(Some(local_worker_script(tools.path())));
    ctx.managed_ffmpeg.set_active(Some(ffmpeg.clone()));
    ctx.app
        .set_transcode_local_ffmpeg_enabled(&admin, true)
        .await
        .expect("switched on");
    wait_for_local_ffmpeg(&ctx, &admin, "8.1.1").await;

    let library = tempfile::tempdir().expect("library folder");
    let source = source_bytes(2 * UNIT as usize + 1000, 23);
    let file = seed_source(&ctx, library.path(), "Compare", &source).await;
    // The form as it stands: never saved, and not named yet.
    let request = ComparisonRequest {
        media_file_id: file.clone(),
        profile: profile_draft(""),
        start_seconds: 12.5,
        machine: TestMachine::ScryerFfmpeg,
    };

    let first = ctx
        .app
        .start_transcode_comparison(&admin, request.clone())
        .await
        .expect("the comparison starts");
    assert_eq!(first.state, ComparisonState::Running);
    assert!(
        ctx.app
            .list_transcode_profiles(&admin)
            .await
            .expect("profiles list")
            .is_empty(),
        "a comparison stores no profile"
    );
    let ended = |id: String| {
        let ctx = &ctx;
        let admin = &admin;
        async move {
            wait_until("the comparison to end", || async {
                ctx.app
                    .transcode_comparison(admin)
                    .await
                    .expect("read")
                    .is_some_and(|c| c.id == id && c.state != ComparisonState::Running)
            })
            .await;
            ctx.app
                .transcode_comparison(admin)
                .await
                .expect("read")
                .expect("kept")
        }
    };
    let done = ended(first.id.clone()).await;
    assert_eq!(done.state, ComparisonState::Ready, "{done:?}");
    assert_eq!(done.length_seconds, 30.0);
    let mut halves = Vec::new();
    for half in [CompareHalf::Source, CompareHalf::Encode] {
        let (path, size) = ctx
            .app
            .transcode_comparison_file(&admin, &first.id, half)
            .await
            .expect("read")
            .expect("served once ready");
        assert_eq!(path, scratch(&ctx).join(&first.id).join(half.file_name()));
        let written = std::fs::read_to_string(&path).expect("the half arrived");
        assert_eq!(written.len() as u64, size);
        halves.push(written);
    }
    // The copy starts at the asked second and copies the video as it is.
    let copy: Vec<&str> = halves[0].lines().collect();
    assert!(copy.windows(2).any(|w| w == ["-ss", "12.50"]), "{copy:?}");
    assert!(copy.windows(2).any(|w| w == ["-c:v", "copy"]), "{copy:?}");
    // The encode is the profile's.
    assert!(
        halves[1].lines().any(|line| line == "libsvtav1"),
        "{}",
        halves[1]
    );

    // The next comparison replaces it, and its files go.
    let second = ctx
        .app
        .start_transcode_comparison(&admin, request.clone())
        .await
        .expect("the next comparison starts");
    assert!(
        !scratch(&ctx).join(&first.id).exists(),
        "the last one's files go"
    );
    assert!(
        ctx.app
            .transcode_comparison_file(&admin, &first.id, CompareHalf::Source)
            .await
            .expect("read")
            .is_none()
    );
    assert_eq!(ended(second.id.clone()).await.state, ComparisonState::Ready);

    // A start past the source's end is refused before any machine is asked.
    let refused = ctx
        .app
        .start_transcode_comparison(
            &admin,
            ComparisonRequest {
                start_seconds: -1.0,
                ..request.clone()
            },
        )
        .await
        .expect_err("refused");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::ArgumentsTestReason::StartOutOfRange.code())
    );
    assert_eq!(
        ctx.app
            .transcode_comparison(&admin)
            .await
            .expect("read")
            .map(|c| c.id),
        Some(second.id),
        "a refused comparison replaces nothing"
    );

    // From here the stand-in holds each of a comparison's commands until the
    // gate file exists, so a comparison stays running for as long as the
    // test needs it to.
    let gate = tools.path().join("gate");
    let held = std::fs::read_to_string(&ffmpeg).expect("stand-in").replace(
        "*\"-f mp4 \"*)\n",
        &format!(
            "*\"-f mp4 \"*)\n  while [ ! -e '{}' ]; do sleep 0.05; done\n",
            gate.display()
        ),
    );
    std::fs::write(&ffmpeg, held).expect("stand-in rewritten");
    let start = |request: ComparisonRequest| {
        let ctx = &ctx;
        let admin = &admin;
        async move { ctx.app.start_transcode_comparison(admin, request).await }
    };
    let third = start(request.clone()).await.expect("a held one starts");
    assert_eq!(third.state, ComparisonState::Running);

    // The actor's next comparison stops the one still running and takes its
    // machine: it is not refused as a machine that is already testing.
    let fourth = start(request.clone())
        .await
        .expect("a running comparison is replaced");
    assert_ne!(fourth.id, third.id);
    assert!(
        !ctx.app
            .cancel_transcode_comparison(&admin, &third.id)
            .await
            .expect("cancel"),
        "the replaced one is no longer there to stop"
    );

    // A running comparison is stopped, and nothing of it is kept.
    assert!(
        ctx.app
            .cancel_transcode_comparison(&admin, &fourth.id)
            .await
            .expect("cancel")
    );
    assert!(
        ctx.app
            .transcode_comparison(&admin)
            .await
            .expect("read")
            .is_none()
    );
    assert!(
        !ctx.app
            .cancel_transcode_comparison(&admin, &fourth.id)
            .await
            .expect("cancel"),
        "it is stopped once"
    );

    // The machine is free at once: the next comparison starts, and ends
    // when the gate opens.
    let fifth = start(request).await.expect("the machine is free again");
    std::fs::write(&gate, b"").expect("gate opened");
    assert_eq!(ended(fifth.id.clone()).await.state, ComparisonState::Ready);

    ctx.app.stop_transcoding_for_shutdown().await;
    stop.cancel();
    dispatcher.await.expect("the dispatcher stops");
}

/// Wait until Scryer's own worker is connected and takes jobs with an
/// ffmpeg whose version names `version`.
#[cfg(unix)]
async fn wait_for_local_ffmpeg(ctx: &TestContext, admin: &scryer_domain::User, version: &str) {
    wait_until("Scryer's own worker to connect on that ffmpeg", || async {
        local_worker(ctx, admin).await.is_some_and(|view| {
            view.connected
                && view.takes_jobs
                && view.worker.check_in.as_ref().is_some_and(|check_in| {
                    check_in
                        .ffmpeg
                        .version
                        .as_deref()
                        .is_some_and(|found| found.contains(version))
                })
        })
    })
    .await;
}
