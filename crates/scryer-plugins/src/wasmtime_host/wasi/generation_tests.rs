//! The same guest built for each WASI target behaves the same.
//!
//! The guests are `test-plugins/test-components`, which the nextest setup script
//! builds: one per plugin family, a second archive extractor whose `process` is
//! `async`, and one that only writes files under the filesystem limits. The
//! indexer's test is with its adapter.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use scryer_application::{AppError, RUNNABLE_WASI_TARGETS, WasiTarget};
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginDownloadClientCommand, PluginListCommand,
    PluginNotificationCommand, PluginSubtitleCommand,
};
use scryer_plugin_sdk::{
    ArchiveExtractionLimits, ArchivePluginFormat, ArchivePluginOperation,
    ArchivePluginProcessRequest, ArchivePluginProcessResponse, ArchivePluginStatus,
    ListPluginFetchRequest, PluginDescriptor, PluginKind,
};
use wasmtime::Store;
use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime_wasi::FsPerms;

use super::tests::Guest;
use super::{
    CapturedOutput, WasiGeneration, WasiGenerations, add_filesystem_limits_to_linker,
    add_to_linker, context_builder, run_guest, settle_filesystem_writes,
};
use crate::error_reasons::PluginHostReason;
use crate::runtime_backing::{PluginInstanceSpec, PreopenSpec};
use crate::wasmtime_host::archive_component_host::{
    self as archive, ArchiveInvocation, archive_component_describe,
};
use crate::wasmtime_host::archive_filesystem_limits::FilesystemLimits;
use crate::wasmtime_host::download_client_component_host::{
    DownloadClientComponentInvocation, download_client_component_describe,
    process_download_client_component, validate_download_client_component,
};
use crate::wasmtime_host::engine;
use crate::wasmtime_host::error::{
    ComponentLoadError, FailureDetail, FailureKind, HostLoadError, RunFailure,
};
use crate::wasmtime_host::family_host;
use crate::wasmtime_host::held_payload::HeldPayloads;
use crate::wasmtime_host::host_services::HostServices;
use crate::wasmtime_host::list_component_host::{
    ListComponentInvocation, ListFamily, list_component_describe, process_list_component,
    validate_list_component,
};
use crate::wasmtime_host::notification_component_host::{
    NotificationComponentInvocation, notification_component_describe,
    process_notification_component, tests as notification, validate_notification_component,
};
use crate::wasmtime_host::subtitle_component_host::{
    SubtitleComponentInvocation, process_subtitle_component, subtitle_component_describe,
    tests as subtitle, validate_subtitle_component,
};

fn built(component: &str, target: WasiTarget) -> Vec<u8> {
    let file = match target {
        WasiTarget::Wasip2 => "plugin.wasm",
        WasiTarget::Wasip3 => "plugin-wasip3.wasm",
    };
    let fixtures = std::env::var_os("SCRYER_TEST_PLUGIN_FIXTURES_DIR")
        .expect("cargo nextest must build the test plugin fixtures before this test");
    let path = Path::new(&fixtures).join(component).join(file);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn spec(component: &str, target: WasiTarget) -> PluginInstanceSpec {
    PluginInstanceSpec {
        wasm: Arc::new(built(component, target)),
        preopens: Vec::new(),
        timeout: Duration::from_mins(2),
        memory_max_bytes: None,
        host_services: HostServices::disabled(),
    }
}

/// The builds are what their file names say, down to the filesystem.
#[test]
fn each_build_imports_the_filesystem_of_its_generation() {
    for component in [
        "archive",
        "archive_async",
        "download_client",
        "limited_writer",
        "list",
        "notification",
        "subtitle",
    ] {
        for target in RUNNABLE_WASI_TARGETS {
            let compiled =
                Component::new(engine::shared_async_engine(), built(component, *target)).unwrap();
            let (generation, version) = match target {
                WasiTarget::Wasip2 => (WasiGeneration::Preview2, "@0.2."),
                WasiTarget::Wasip3 => (WasiGeneration::Preview3, "@0.3."),
            };
            assert!(
                WasiGenerations::detect(&compiled)
                    .unwrap()
                    .contains(generation)
            );
            let component_type = compiled.component_type();
            let imports = component_type
                .imports(compiled.engine())
                .map(|(name, _)| name.to_string())
                .collect::<Vec<_>>();
            assert!(
                imports.iter().any(
                    |name| name.starts_with("wasi:filesystem/types@") && name.contains(version)
                ),
                "{component} for {}: {imports:?}",
                target.as_str()
            );
        }
    }
}

/// The extractor whose `process` is a plain function is not here: its Preview 3
/// build is refused.
#[test]
fn every_build_of_a_family_describes_itself_the_same() {
    type Describe = fn(&[u8]) -> Result<PluginDescriptor, ComponentLoadError>;
    let families: [(&str, PluginKind, Describe); 5] = [
        (
            "archive_async",
            PluginKind::ArchiveExtractor,
            archive_component_describe,
        ),
        (
            "download_client",
            PluginKind::DownloadClient,
            download_client_component_describe,
        ),
        ("list", PluginKind::ListProvider, list_component_describe),
        (
            "notification",
            PluginKind::Notification,
            notification_component_describe,
        ),
        (
            "subtitle",
            PluginKind::SubtitleProvider,
            subtitle_component_describe,
        ),
    ];
    for (component, kind, describe) in families {
        let descriptions = RUNNABLE_WASI_TARGETS
            .iter()
            .map(|target| {
                let wasm = built(component, *target);
                let descriptor = describe(&wasm)
                    .unwrap_or_else(|error| panic!("{component} {}: {error}", target.as_str()));
                assert_eq!(descriptor.kind(), kind);
                // An upload carries no target, so the loader goes by the file.
                let (loaded, _) = crate::loader::load_from_bytes(&wasm)
                    .unwrap_or_else(|error| panic!("{component} {}: {error}", target.as_str()));
                let descriptor = serde_json::to_value(descriptor).unwrap();
                assert_eq!(serde_json::to_value(loaded).unwrap(), descriptor);
                descriptor
            })
            .collect::<Vec<_>>();
        assert!(
            descriptions.windows(2).all(|pair| pair[0] == pair[1]),
            "{component}: {descriptions:?}"
        );
    }
}

/// The answers of every build to one call, as documents. Each must carry what
/// the guest wrote to, and read back from, its scratch folder.
fn assert_same_answers(component: &str, answers: &[serde_json::Value]) {
    assert_eq!(answers.len(), RUNNABLE_WASI_TARGETS.len());
    for answer in answers {
        assert_eq!(answer, &answers[0], "{component}");
        assert!(
            answer
                .to_string()
                .contains(&format!("{component}:written+appended")),
            "{component}: {answer}"
        );
    }
}

/// The refusal reaches the application with its own reason.
fn assert_files_refused(error: AppError) {
    assert_eq!(
        error.validation_reason(),
        Some(PluginHostReason::WasiFilesUnsupported.code()),
        "{error}"
    );
}

/// From a plain `process` an extractor built for Preview 3 could not read its
/// archive, so it is refused wherever it is taken in: as an upload, with an
/// embedded descriptor, and when an installed one is run.
#[tokio::test(flavor = "multi_thread")]
async fn a_plain_archive_extractor_with_preview_3_files_is_refused() {
    let wasm = built("archive", WasiTarget::Wasip3);
    assert_files_refused(crate::loader::load_from_bytes(&wasm).unwrap_err().into());
    assert_files_refused(
        archive_component_describe(&wasm)
            .unwrap_err()
            .into_app_error("test"),
    );
    assert_files_refused(
        archive::validate_archive_component(&wasm)
            .unwrap_err()
            .into_app_error("test"),
    );
    let (answer, left) = extract("archive", WasiTarget::Wasip3, "write a 1").await;
    assert_files_refused(answer.unwrap_err());
    assert_eq!(left, 0);
}

/// Every build of an extractor that the host runs: the plain `process` with
/// Preview 2 files, and the `async` one with either.
const EXTRACTORS: [(&str, WasiTarget); 3] = [
    ("archive", WasiTarget::Wasip2),
    ("archive_async", WasiTarget::Wasip2),
    ("archive_async", WasiTarget::Wasip3),
];

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_archive_guest_uses_its_scratch_folder() {
    let request = ArchivePluginProcessRequest {
        operation: ArchivePluginOperation::Inspect {
            source_dir: "/scryer/source".to_string(),
            archive_path: None,
        },
    };
    for (component, target) in EXTRACTORS {
        let response = archive::process_archive_component(
            &spec(component, target),
            &serde_json::to_vec(&request).unwrap(),
            archive_invocation(),
        )
        .await
        .unwrap();
        assert_eq!(
            response.message.as_deref(),
            Some("archive:written+appended"),
            "{component} for {}",
            target.as_str()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_subtitle_guest_answers_the_same() {
    let mut answers = Vec::new();
    for target in RUNNABLE_WASI_TARGETS {
        let spec = PluginInstanceSpec {
            host_services: subtitle::configured_host_services(),
            ..spec("subtitle", *target)
        };
        let response = process_subtitle_component(
            &spec,
            subtitle::search_command_request(),
            HeldPayloads::default(),
            SubtitleComponentInvocation {
                plugin_id: "test-subtitles",
                plugin_version: "1.0.0",
                operation: "search",
            },
        )
        .await
        .unwrap();
        answers.push(serde_json::to_value(response.response).unwrap());
    }
    assert_same_answers("subtitle", &answers);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_download_client_guest_answers_the_same() {
    let mut answers = Vec::new();
    for target in RUNNABLE_WASI_TARGETS {
        let response = process_download_client_component(
            &spec("download_client", *target),
            PluginCommandRequest::new(PluginCommand::DownloadClient(
                PluginDownloadClientCommand::TestConnection,
            )),
            None,
            DownloadClientComponentInvocation {
                plugin_id: "test-download-client",
                plugin_version: "1.0.0",
                operation: "test_connection",
            },
        )
        .await
        .unwrap();
        answers.push(serde_json::to_value(response.response).unwrap());
    }
    assert_same_answers("download-client", &answers);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_notification_guest_answers_the_same() {
    let mut answers = Vec::new();
    for target in RUNNABLE_WASI_TARGETS {
        let response = process_notification_component(
            &spec("notification", *target),
            notification::send_request(),
            HeldPayloads::default(),
            NotificationComponentInvocation {
                plugin_id: "test-notification",
                plugin_version: "1.0.0",
                operation: "notification_send",
            },
        )
        .await
        .unwrap();
        answers.push(serde_json::to_value(response.response).unwrap());
    }
    assert_same_answers("notification", &answers);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_list_guest_answers_the_same() {
    let mut answers = Vec::new();
    for target in RUNNABLE_WASI_TARGETS {
        let response = process_list_component(
            &spec("list", *target),
            PluginCommandRequest::new(PluginCommand::List(PluginListCommand::Fetch(
                ListPluginFetchRequest {
                    source_type: "user_list".to_string(),
                    params: Default::default(),
                    credential: None,
                    page_cursor: None,
                    since_fingerprint: None,
                },
            ))),
            HeldPayloads::default(),
            ListComponentInvocation {
                plugin_id: "test-lists",
                plugin_version: "1.0.0",
                operation: "fetch",
            },
        )
        .await
        .unwrap();
        answers.push(serde_json::to_value(response.response).unwrap());
    }
    assert_same_answers("list", &answers);
}

fn archive_invocation() -> ArchiveInvocation<'static> {
    ArchiveInvocation {
        plugin_id: "test-archive",
        plugin_version: "1.0.0",
        operation: "test",
    }
}

/// Eight bytes, two files and one folder of output, and four bytes of scratch.
const BUDGET: ArchiveExtractionLimits = ArchiveExtractionLimits {
    max_input_bytes: 1024,
    max_output_bytes: 8,
    max_entries: 2,
    max_directories: 1,
    max_scratch_bytes: 4,
};

/// Run `steps` in the archive guest within [`BUDGET`]. Returns its answer and
/// the total size of the files left in the output folder.
async fn extract(
    component: &str,
    target: WasiTarget,
    steps: &str,
) -> (Result<ArchivePluginProcessResponse, AppError>, u64) {
    extract_with(spec(component, target), steps).await
}

/// [`extract`] with the module, timeout and memory cap of `spec`.
async fn extract_with(
    spec: PluginInstanceSpec,
    steps: &str,
) -> (Result<ArchivePluginProcessResponse, AppError>, u64) {
    let source = tempfile::tempdir().unwrap();
    let output = tempfile::tempdir().unwrap();
    std::fs::write(source.path().join("steps"), steps).unwrap();
    let request = ArchivePluginProcessRequest {
        operation: ArchivePluginOperation::ExtractArchive {
            archive_path: "/scryer/source/steps".to_string(),
            output_dir: "/scryer/output".to_string(),
            format: ArchivePluginFormat::Zip,
            password: None,
        },
    };
    let spec = PluginInstanceSpec {
        preopens: vec![
            PreopenSpec::read_only(source.path(), "/scryer/source"),
            PreopenSpec::writable(output.path(), "/scryer/output"),
        ],
        ..spec
    };
    let answer = archive::process_archive_component_with_limits(
        &spec,
        &serde_json::to_vec(&request).unwrap(),
        archive_invocation(),
        BUDGET,
    )
    .await;
    let left = std::fs::read_dir(output.path())
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap())
        .filter(std::fs::Metadata::is_file)
        .map(|file| file.len())
        .sum();
    (answer, left)
}

fn extracted(answer: &ArchivePluginProcessResponse) -> Vec<(&str, u64, &str)> {
    answer
        .files
        .iter()
        .map(|file| {
            (
                file.relative_path.as_str(),
                file.size.unwrap(),
                file.checksum.as_deref().unwrap(),
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_archive_guest_extracts_the_same_files() {
    for (component, target) in EXTRACTORS {
        let build = format!("{component} for {}", target.as_str());
        // The checksums are the CRC-32 of that many `x`.
        for (steps, files, total) in [
            (
                "folder d\nwrite d/a 5\nwrite b 3",
                &[("b", 3, "1c9bea0a"), ("d/a", 5, "42d1e778")][..],
                3,
            ),
            (
                "write a 3\nsymlink a s",
                &[("a", 3, "1c9bea0a"), ("s", 3, "1c9bea0a")][..],
                3,
            ),
            // Scratch has its own budget.
            ("write /tmp/a 4\nwrite b 3", &[("b", 3, "1c9bea0a")][..], 3),
        ] {
            let (answer, left) = extract(component, target, steps).await;
            let answer = answer.unwrap();
            assert_eq!(
                answer.status,
                ArchivePluginStatus::Ok,
                "{build}: {answer:?}"
            );
            assert_eq!(extracted(&answer), files, "{build} {steps:?}");
            assert_eq!(left, total, "{build} {steps:?}");
        }
    }
}

/// The archive host puts the budget in front of its guest.
#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_archive_guest_is_stopped_at_its_budget() {
    for (component, target) in EXTRACTORS {
        for steps in [
            "write a 9",
            "write a 5\nappend a 4",
            "write a 1\nresize a 9",
            "write /tmp/a 5",
            "write a 1\nwrite b 1\nwrite c 1",
            "write a 1\nwrite b 1\nlink a c",
            "write a 1\nwrite b 1\nsymlink a c",
            "folder d\nfolder e",
        ] {
            let (answer, left) = extract(component, target, steps).await;
            assert!(
                matches!(answer, Err(AppError::ArchiveExtractionFailed { .. })),
                "{component} for {} {steps:?}: {answer:?}",
                target.as_str()
            );
            assert!(left <= BUDGET.max_output_bytes, "{steps:?} left {left}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn no_build_of_the_archive_guest_moves_scratch_files_into_the_output() {
    for (component, target) in EXTRACTORS {
        for steps in [
            "write /tmp/a 1\nrename /tmp/a a",
            "write /tmp/a 1\nlink /tmp/a a",
        ] {
            let (answer, left) = extract(component, target, steps).await;
            let answer = answer.unwrap();
            assert_eq!(answer.status, ArchivePluginStatus::Failed, "{answer:?}");
            assert_eq!(
                answer.message.as_deref(),
                Some("PermissionDenied"),
                "{component} for {} {steps:?}",
                target.as_str()
            );
            assert_eq!(left, 0);
        }
    }
}

/// A guest that waits runs no code that could notice the deadline, and one that
/// never waits gives nothing else a turn. Both end at it.
#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_async_archive_guest_ends_at_its_deadline() {
    for target in RUNNABLE_WASI_TARGETS {
        let spec = PluginInstanceSpec {
            timeout: Duration::from_millis(500),
            ..spec("archive_async", *target)
        };
        // The time to compile the module also counts, and is not what is tested.
        archive::validate_archive_component(&spec.wasm).unwrap();
        for steps in ["wait 86400", "spin"] {
            let (answer, left) = extract_with(spec.clone(), steps).await;
            let Err(AppError::Repository(message)) = answer else {
                panic!("{} {steps:?}: {answer:?}", target.as_str());
            };
            assert!(
                message.starts_with(
                    "archive extractor plugin test-archive@1.0.0 timed out during test after 500ms"
                ),
                "{} {steps:?}: {message}",
                target.as_str()
            );
            assert_eq!(left, 0);
        }
    }
}

/// Far more than any guest here needs to be ended, so that one that is not
/// fails its test instead of hanging it.
const NEVER_ENDED: Duration = Duration::from_mins(5);

/// Every family whose instance serves one call ends a guest that waits.
#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_a_guest_that_waits_ends_at_its_deadline() {
    // The time to compile the module also counts, and is not what is tested.
    fn short_spec(
        component: &str,
        target: WasiTarget,
        compile: fn(&[u8]) -> Result<(), ComponentLoadError>,
    ) -> PluginInstanceSpec {
        let spec = PluginInstanceSpec {
            timeout: Duration::from_millis(500),
            ..spec(component, target)
        };
        compile(&spec.wasm).unwrap();
        spec
    }

    let mut waiting_send = notification::send_request();
    let PluginCommand::Notification(PluginNotificationCommand::Send(send)) =
        &mut waiting_send.command
    else {
        panic!("the fixture request sends a notification");
    };
    send.summary_title = "wait".to_string();
    let mut waiting_search = subtitle::search_command_request();
    let PluginCommand::Subtitle(PluginSubtitleCommand::Search(search)) =
        &mut waiting_search.command
    else {
        panic!("the fixture request searches for subtitles");
    };
    search.title = "wait".to_string();

    for target in RUNNABLE_WASI_TARGETS {
        let list = short_spec("list", *target, validate_list_component);
        let channel = short_spec("notification", *target, validate_notification_component);
        let client = short_spec(
            "download_client",
            *target,
            validate_download_client_component,
        );
        let subtitles = short_spec("subtitle", *target, validate_subtitle_component);
        let calls = async {
            [
                process_list_component(
                    &list,
                    PluginCommandRequest::new(PluginCommand::List(PluginListCommand::Fetch(
                        ListPluginFetchRequest {
                            source_type: "wait".to_string(),
                            params: Default::default(),
                            credential: None,
                            page_cursor: None,
                            since_fingerprint: None,
                        },
                    ))),
                    HeldPayloads::default(),
                    ListComponentInvocation {
                        plugin_id: "waits",
                        plugin_version: "1.0.0",
                        operation: "test",
                    },
                )
                .await,
                process_notification_component(
                    &channel,
                    waiting_send.clone(),
                    HeldPayloads::default(),
                    NotificationComponentInvocation {
                        plugin_id: "waits",
                        plugin_version: "1.0.0",
                        operation: "test",
                    },
                )
                .await,
                process_download_client_component(
                    &client,
                    PluginCommandRequest::new(PluginCommand::DownloadClient(
                        PluginDownloadClientCommand::Status,
                    )),
                    None,
                    DownloadClientComponentInvocation {
                        plugin_id: "waits",
                        plugin_version: "1.0.0",
                        operation: "test",
                    },
                )
                .await,
                process_subtitle_component(
                    &subtitles,
                    waiting_search.clone(),
                    HeldPayloads::default(),
                    SubtitleComponentInvocation {
                        plugin_id: "waits",
                        plugin_version: "1.0.0",
                        operation: "test",
                    },
                )
                .await,
            ]
        };
        let answers = tokio::time::timeout(NEVER_ENDED, calls)
            .await
            .unwrap_or_else(|_| panic!("{}: a guest was not ended", target.as_str()));
        for answer in answers {
            let Err(AppError::Repository(message)) = answer else {
                panic!("{}: {answer:?}", target.as_str());
            };
            assert!(
                message.contains("waits@1.0.0 timed out during test after 500ms"),
                "{}: {message}",
                target.as_str()
            );
        }
    }
}

/// A list provider that waits a day on a clock, while it starts or when it is
/// asked for its descriptor. A Preview 2 guest can wait in both; a Preview 3
/// one that tried would trap, since neither is `async`.
fn waits_before_it_describes(while_starting: bool) -> Vec<u8> {
    let (start, describe) = if while_starting {
        ("(start $wait)", "")
    } else {
        ("", "(call $wait)")
    };
    wat::parse_str(format!(
        r#"(component
  (import "wasi:io/poll@0.2.0" (instance $poll
    (export "pollable" (type $pollable (sub resource)))
    (export "[method]pollable.block" (func (param "self" (borrow $pollable))))))
  (alias export $poll "pollable" (type $pollable))
  (import "wasi:clocks/monotonic-clock@0.2.0" (instance $clock
    (alias outer 1 $pollable (type $outer))
    (export "pollable" (type $pollable (eq $outer)))
    (export "subscribe-duration" (func (param "when" u64) (result (own $pollable))))))
  (type $error (enum "failed" "cancelled" "invalid-response"))
  (export $errorX "invocation-error" (type $error))
  (core func $subscribe (canon lower (func $clock "subscribe-duration")))
  (core func $block (canon lower (func $poll "[method]pollable.block")))
  (core module $main
    (import "wasi" "subscribe" (func $subscribe (param i64) (result i32)))
    (import "wasi" "block" (func $block (param i32)))
    (memory (export "memory") 1)
    (func (export "realloc") (param i32 i32 i32 i32) (result i32) (i32.const 1024))
    (func $wait (call $block (call $subscribe (i64.const 86400000000000))))
    {start}
    (func (export "describe") (result i32) {describe} (i32.const 0))
    (func (export "process") (param i32 i32) (result i32) (i32.const 0)))
  (core instance $main (instantiate $main (with "wasi" (instance
    (export "subscribe" (func $subscribe)) (export "block" (func $block))))))
  (alias core export $main "memory" (core memory $memory))
  (alias core export $main "realloc" (core func $realloc))
  (func (export "describe") (result (list u8))
    (canon lift (core func $main "describe") (memory $memory)))
  (func (export "process") (param "request" (list u8))
      (result (result (list u8) (error $errorX)))
    (canon lift (core func $main "process")
      (memory $memory) (realloc $realloc))))"#
    ))
    .expect("the component assembles")
}

/// The host asks every installed plugin for its descriptor when it starts, so
/// a guest that never answers must not hold it up.
#[tokio::test(flavor = "multi_thread")]
async fn a_guest_that_waits_before_it_describes_itself_ends_at_its_deadline() {
    for while_starting in [true, false] {
        let wasm = waits_before_it_describes(while_starting);
        // The time to compile the module also counts, and is not what is tested.
        validate_list_component(&wasm).unwrap();
        let described = tokio::task::spawn_blocking(move || {
            family_host::describe_within::<ListFamily>(&wasm, Duration::from_millis(500))
        });
        let error = tokio::time::timeout(NEVER_ENDED, described)
            .await
            .expect("the guest is ended")
            .unwrap()
            .unwrap_err();
        let ComponentLoadError::Host(error) = error else {
            panic!("{error}");
        };
        let failure = match &*error {
            HostLoadError::DescribeInstantiate { failure, .. } if while_starting => failure,
            HostLoadError::DescribeFailed { failure, .. } if !while_starting => failure,
            other => panic!("while starting: {while_starting}: {other}"),
        };
        assert!(
            matches!(
                failure,
                RunFailure {
                    kind: FailureKind::Timeout,
                    detail: FailureDetail::DeadlineExceeded,
                }
            ),
            "{failure:?}"
        );
    }
}

/// Dropping the call, which is how a job is cancelled, ends a guest that waits
/// or runs.
#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_async_archive_guest_can_be_cancelled() {
    for target in RUNNABLE_WASI_TARGETS {
        let spec = spec("archive_async", *target);
        archive::validate_archive_component(&spec.wasm).unwrap();
        for steps in ["wait 86400", "spin"] {
            let call = extract_with(spec.clone(), steps);
            assert!(
                tokio::time::timeout(Duration::from_millis(500), call)
                    .await
                    .is_err(),
                "{} {steps:?}",
                target.as_str()
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_the_archive_guest_is_held_to_its_memory() {
    for (component, target) in EXTRACTORS {
        let spec = PluginInstanceSpec {
            memory_max_bytes: Some(16 * 1024 * 1024),
            ..spec(component, target)
        };
        let (answer, _) = extract_with(spec.clone(), "hold 1048576").await;
        assert_eq!(answer.unwrap().status, ArchivePluginStatus::Ok);
        let (answer, _) = extract_with(spec, "hold 33554432").await;
        let Err(AppError::Repository(message)) = answer else {
            panic!("{component} for {}: {answer:?}", target.as_str());
        };
        assert!(
            message.contains("exceeded its memory limit"),
            "{component} for {}: {message}",
            target.as_str()
        );
    }
}

/// How a run of the writer ended.
#[derive(Debug, Eq, PartialEq)]
enum Ended {
    /// Every step was made.
    Done,
    /// A step failed with this kind of error.
    Failed(String),
    /// The budget ended the guest.
    OverBudget,
}

fn files_under(root: &Path, folder: &Path, found: &mut Vec<(String, u64)>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(root, &path, found);
        } else {
            let name = path.strip_prefix(root).unwrap().to_str().unwrap();
            found.push((name.to_string(), path.metadata().unwrap().len()));
        }
    }
    found.sort();
}

/// Run `steps` within [`BUDGET`] in the guest that writes from an `async`
/// export. Returns how it ended and the files left in the output folder.
async fn write_limited(target: WasiTarget, steps: &str) -> (Ended, Vec<(String, u64)>) {
    let engine = engine::shared_async_engine();
    let component = Component::new(engine, built("limited_writer", target)).unwrap();
    let generations = WasiGenerations::detect(&component).unwrap();
    let mut linker = Linker::new(engine);
    add_to_linker(generations, &mut linker).unwrap();
    add_filesystem_limits_to_linker(generations, &mut linker).unwrap();

    let output = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let printed = CapturedOutput::new(1024);
    let mut wasi = context_builder(generations, &printed, &printed);
    wasi.preopened_dir(output.path(), "/scryer/output", FsPerms::ReadWrite)
        .unwrap()
        .preopened_dir(scratch.path(), "/tmp", FsPerms::ReadWrite)
        .unwrap();
    let mut store = Store::new(
        engine,
        Guest {
            table: ResourceTable::new(),
            wasi: wasi.build(),
            filesystem_limits: FilesystemLimits::new(BUDGET),
        },
    );
    store.set_epoch_deadline(engine::deadline_ticks(Duration::from_mins(2)));
    let instance = linker
        .instantiate_async(&mut store, &component)
        .await
        .unwrap();
    let run = instance
        .get_typed_func::<(String,), (Result<(), String>,)>(&mut store, "run")
        .unwrap();
    let ended = run_guest(
        generations,
        run.call_async(&mut store, (steps.to_string(),)),
    )
    .await;
    settle_filesystem_writes(generations, store.data_mut())
        .await
        .unwrap();
    let ended = match ended {
        _ if store.data().filesystem_limits.denied => Ended::OverBudget,
        Ok((Ok(()),)) => Ended::Done,
        Ok((Err(kind),)) => Ended::Failed(kind),
        Err(error) => panic!("{} {steps:?}: {error:?}", target.as_str()),
    };
    let mut files = Vec::new();
    files_under(output.path(), output.path(), &mut files);
    (ended, files)
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_a_guest_writes_within_its_budget() {
    let cases: [(&str, &[(&str, u64)]); 10] = [
        ("write a 8", &[("a", 8)]),
        // A byte written twice is one byte of the budget.
        ("write a 8\noverwrite a 8", &[("a", 8)]),
        ("write a 8\nwrite a 8", &[("a", 8)]),
        ("write a 5\nappend a 3", &[("a", 8)]),
        ("write a 1\nresize a 8", &[("a", 8)]),
        ("folder d\nwrite d/a 8", &[("d/a", 8)]),
        ("write a 4\nwrite b 4", &[("a", 4), ("b", 4)]),
        ("write a 8\nrename a b", &[("b", 8)]),
        ("write a 7\nsymlink a s", &[("a", 7), ("s", 7)]),
        // Scratch has its own budget.
        ("write /tmp/a 4\nwrite a 8", &[("a", 8)]),
    ];
    for (steps, expected) in cases {
        for target in RUNNABLE_WASI_TARGETS {
            let (ended, files) = write_limited(*target, steps).await;
            assert_eq!(ended, Ended::Done, "{} {steps:?}", target.as_str());
            let files = files
                .iter()
                .map(|(name, size)| (name.as_str(), *size))
                .collect::<Vec<_>>();
            assert_eq!(files, expected, "{} {steps:?}", target.as_str());
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn every_build_of_a_guest_is_stopped_at_its_budget() {
    for steps in [
        "write a 9",
        "write a 5\nappend a 4",
        "write a 8\noverwrite a 9",
        "write a 1\nresize a 9",
        "write a 5\nwrite b 4",
        "write /tmp/a 5",
        "write /tmp/a 4\nappend /tmp/a 1",
        "write a 1\nwrite b 1\nwrite c 1",
        "write a 1\nwrite b 1\nlink a c",
        "write a 1\nwrite b 1\nsymlink a c",
        "folder d\nfolder e",
    ] {
        for target in RUNNABLE_WASI_TARGETS {
            let (ended, files) = write_limited(*target, steps).await;
            assert_eq!(ended, Ended::OverBudget, "{} {steps:?}", target.as_str());
            let left = files.iter().map(|(_, size)| size).sum::<u64>();
            assert!(left <= BUDGET.max_output_bytes, "{steps:?} left {left}");
        }
    }
}

/// Moving a scratch file into the output would carry bytes past the budget of
/// the output.
#[tokio::test(flavor = "multi_thread")]
async fn no_build_moves_or_links_scratch_files_into_the_output() {
    for steps in [
        "write /tmp/a 1\nrename /tmp/a a",
        "write /tmp/a 1\nlink /tmp/a a",
    ] {
        for target in RUNNABLE_WASI_TARGETS {
            let (ended, files) = write_limited(*target, steps).await;
            assert_eq!(
                ended,
                Ended::Failed("PermissionDenied".to_string()),
                "{} {steps:?}",
                target.as_str()
            );
            assert_eq!(files, []);
        }
    }
}
