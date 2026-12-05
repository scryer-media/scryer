#![recursion_limit = "256"]
//! A worker's side of the link, driven with the link crate's own handshake
//! and h2 client against Scryer's listener: enrolment with the string the
//! register mutation gives, check-in, heartbeat, log, the control stream,
//! reconnecting by key, and revocation ending the connection.

mod common;

use std::net::SocketAddr;
use std::time::Duration;

use common::TestContext;
use scryer_application::transcoding::workers::{TranscodeWorkerView, WorkerStatus};
use scryer_interface_transcode_link::bytes::Bytes;
use scryer_interface_transcode_link::h2;
use scryer_interface_transcode_link::link as scryer_transcode_link;
use scryer_transcode_link::accept::{ServeLimits, h2_client_builder};
use scryer_transcode_link::api::{REASON_HEADER, Route};
use scryer_transcode_link::body::send_all;
use scryer_transcode_link::checkin::{
    CheckIn, CodecEntry, Ffmpeg, FfmpegBuild, FfmpegCapabilities, FfmpegRelease, FfmpegSource,
    GpuDevice, GpuVendor, Hardware, Heartbeat, HwProbe, LibVersion, LibraryVersion, Licence,
    Listing, MediaKind, ProbeFailure, ProbeKind, Problem, ProblemCode, Runtime, RuntimeEvidence,
    RuntimeKind, ScratchConfig, ScratchStatus, Status, System, WriteTest,
};
use scryer_transcode_link::enrol::Enrolment;
use scryer_transcode_link::handshake::{ClientHello, CorePin, client_handshake};
use scryer_transcode_link::log::{Batch, Level, Record, Source};
use scryer_transcode_link::messages::{HwFamily, Push, PushReader};
use scryer_transcode_link::version::{Distribution, HelloFacts, Platform, ProtocolRange, Semver};
use scryer_transcode_link::{ErrorKind, Identity, worker_id};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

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
        uptime_s: 1,
        memory_available_bytes: Some(1 << 32),
        scratch: ScratchStatus {
            total_bytes: Some(1 << 40),
            free_bytes: Some(1 << 39),
            below_floor: false,
            spill_bytes: 0,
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
        },
        hardware_only: false,
        cache_ram_cap_bytes: 1 << 30,
        scratch: ScratchConfig {
            label: None,
            floor_bytes: 1 << 30,
        },
        status: status(1, Vec::new()),
    }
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
        .register_transcode_worker(&admin, "Synthetic worker")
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
        ctx.transcode_link.fingerprint()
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
    assert_eq!(
        call(&first.send, &Route::Heartbeat, heartbeat.encode().unwrap()).await,
        (204, None)
    );
    let view = listed(&ctx, &admin, &worker).await;
    assert_eq!(
        view.worker.check_in.expect("checked in").health_problems,
        vec![ProblemCode::ScratchBelowFloor.code().to_string()]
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
        .register_transcode_worker(&admin, "Synthetic worker")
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
