//! Test guests that work on content through `scryer:payload/held@1.0.0`, for
//! any family's world, and what one call holds while they run.

use scryer_plugin_sdk::PluginDescriptor;

use crate::test_alloc;

const PAGE: usize = 64 * 1024;
const RETURN: usize = 64;
const HELD_RETURN: usize = 128;
/// One read of [`HeldStep::Copy`].
const CHUNK: usize = PAGE;
/// Where a failed step leaves its two letters in the failure reply.
pub(crate) const FAULT: &str = "??";

/// The exports of the world a guest is built for.
#[derive(Clone, Copy)]
pub(crate) enum GuestWorld {
    /// 1.1 and 1.2 export the same functions.
    Indexer,
    IndexerV1_0,
    Subtitle,
    List,
    /// 1.1, whose `process` is asynchronous.
    Notification,
    /// 1.0, whose `process` is not.
    NotificationV1_0,
    /// Its `process` is not asynchronous, so its steps must not be either.
    Archive,
}

/// One piece of a request body.
#[derive(Clone, Copy)]
pub(crate) enum HeldPart<'a> {
    Bytes(&'a [u8]),
    Payload(u32),
    PayloadBase64(u32),
}

/// What a guest does before it answers. A payload is named by its number:
/// the store counts from zero, in the order payloads come to be.
#[derive(Clone, Copy)]
pub(crate) enum HeldStep<'a> {
    Http {
        url: &'a str,
        body: &'a [HeldPart<'a>],
        max_response_bytes: Option<u64>,
    },
    Create,
    Append {
        payload: u32,
        bytes: &'a [u8],
    },
    /// Append all of `from` to `to`, a chunk at a time.
    Copy {
        from: u32,
        to: u32,
    },
    Release {
        payload: u32,
    },
    /// Extract a zip archive.
    Extract {
        archive: u32,
    },
}

/// A reply of `head`, `unit` repeated, and `tail`, which the guest writes out
/// as one that carries its content does.
#[derive(Clone, Copy)]
pub(crate) struct GuestReply<'a> {
    pub(crate) head: &'a str,
    pub(crate) unit: &'a str,
    pub(crate) count: usize,
    pub(crate) tail: &'a str,
}

impl<'a> GuestReply<'a> {
    pub(crate) const fn whole(reply: &'a str) -> Self {
        Self {
            head: reply,
            unit: "",
            count: 0,
            tail: "",
        }
    }
}

fn wat_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
}

/// A guest that runs `steps` in every operation and answers `reply`. When the
/// host refuses a step it answers `failed`, with [`FAULT`] replaced by the
/// error's case and the case nested in it, both counted from `a`.
///
/// It imports the interface only when it has steps, so one without them is an
/// artifact of the family's older contract.
pub(crate) fn guest(
    world: GuestWorld,
    descriptor: &PluginDescriptor,
    steps: &[HeldStep<'_>],
    reply: GuestReply<'_>,
    failed: &str,
) -> Vec<u8> {
    let mut data = String::new();
    let mut next = 1024usize;
    let mut place = |bytes: &[u8]| {
        let at = next.next_multiple_of(8);
        next = at + bytes.len();
        data.push_str(&format!(
            "    (data (i32.const {at}) \"{}\")\n",
            wat_bytes(bytes)
        ));
        at
    };
    let descriptor = serde_json::to_string(descriptor).expect("the descriptor serializes");
    let descriptor_ptr = place(descriptor.as_bytes());
    let failed_ptr = place(failed.as_bytes());
    let fault_ptr = failed_ptr + failed.find(FAULT).unwrap_or(0);
    let (head_ptr, unit_ptr, tail_ptr) = (
        place(reply.head.as_bytes()),
        place(reply.unit.as_bytes()),
        place(reply.tail.as_bytes()),
    );
    let get_ptr = place(b"GET");
    let post_ptr = place(b"POST");

    let checked =
        format!("(if (i32.load8_u (i32.const {HELD_RETURN})) (then (return (call $fault))))");
    let mut run = String::new();
    for step in steps {
        let code = match step {
            HeldStep::Http {
                url,
                body,
                max_response_bytes,
            } => {
                let url_ptr = place(url.as_bytes());
                let words = body
                    .iter()
                    .flat_map(|part| match part {
                        HeldPart::Bytes(bytes) => [0, place(bytes), bytes.len()],
                        HeldPart::Payload(id) => [1, *id as usize, 0],
                        HeldPart::PayloadBase64(id) => [2, *id as usize, 0],
                    })
                    .flat_map(|word| u32::try_from(word).expect("fits").to_le_bytes())
                    .collect::<Vec<_>>();
                let body_ptr = place(&words);
                let (method_ptr, method_len) = if body.is_empty() {
                    (get_ptr, 3)
                } else {
                    (post_ptr, 4)
                };
                format!(
                    "(call $http (i32.const {method_ptr}) (i32.const {method_len})
        (i32.const {url_ptr}) (i32.const {}) (i32.const 0) (i32.const 0)
        (i32.const {body_ptr}) (i32.const {}) (i32.const {}) (i64.const {})
        (i32.const {HELD_RETURN})) {checked}",
                    url.len(),
                    body.len(),
                    i32::from(max_response_bytes.is_some()),
                    max_response_bytes.unwrap_or_default(),
                )
            }
            HeldStep::Create => {
                format!("(call $create (i32.const {HELD_RETURN})) {checked}")
            }
            HeldStep::Append { payload, bytes } => format!(
                "(call $append (i32.const {payload}) (i32.const {}) (i32.const {})
        (i32.const {HELD_RETURN})) {checked}",
                place(bytes),
                bytes.len(),
            ),
            HeldStep::Copy { from, to } => format!(
                "(local.set $at (i64.const 0))
      (local.set $mark (global.get $bump))
      (block $done (loop $more
        (global.set $bump (local.get $mark))
        (call $read (i32.const {from}) (local.get $at) (i32.const {CHUNK})
          (i32.const {HELD_RETURN})) {checked}
        (local.set $i (i32.load (i32.const {})))
        (br_if $done (i32.eqz (local.get $i)))
        (local.set $at (i64.add (local.get $at) (i64.extend_i32_u (local.get $i))))
        (call $append (i32.const {to}) (i32.load (i32.const {})) (local.get $i)
          (i32.const {HELD_RETURN})) {checked}
        (br $more)))",
                HELD_RETURN + 12,
                HELD_RETURN + 8,
            ),
            HeldStep::Release { payload } => format!("(call $release (i32.const {payload}))"),
            HeldStep::Extract { archive } => format!(
                "(call $extract (i32.const {archive}) (i32.const 1)
        (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0)
        (i32.const {HELD_RETURN})) {checked}"
            ),
        };
        run.push_str("      ");
        run.push_str(&code);
        run.push('\n');
    }

    let reply_len = reply.head.len() + reply.unit.len() * reply.count + reply.tail.len();
    let heap = next.next_multiple_of(PAGE);
    let (held_import, held_lowered, held_core_import, held_core_export) = if steps.is_empty() {
        ("", "", "", "")
    } else {
        (
            HELD_IMPORT,
            HELD_LOWERED,
            HELD_CORE_IMPORT,
            HELD_CORE_EXPORT,
        )
    };
    let (archive_import, archive_lowered, archive_core_import, archive_core_export) = if steps
        .iter()
        .any(|step| matches!(step, HeldStep::Extract { .. }))
    {
        (
            ARCHIVE_IMPORT,
            ARCHIVE_LOWERED,
            ARCHIVE_CORE_IMPORT,
            ARCHIVE_CORE_EXPORT,
        )
    } else {
        ("", "", "", "")
    };
    let exports = match world {
        GuestWorld::Indexer => ["search", "search-plan", "action"].as_slice(),
        GuestWorld::IndexerV1_0 => ["search", "action"].as_slice(),
        GuestWorld::Subtitle
        | GuestWorld::List
        | GuestWorld::Notification
        | GuestWorld::NotificationV1_0
        | GuestWorld::Archive => ["process"].as_slice(),
    }
    .iter()
    .map(|name| {
        format!(
            "  (func (export \"{name}\") (type $run-ty)
    (canon lift (core func $maini \"run\") (memory $mem) (realloc $realloc)))\n"
        )
    })
    .collect::<String>();

    let run_async = match world {
        GuestWorld::Indexer
        | GuestWorld::IndexerV1_0
        | GuestWorld::Subtitle
        | GuestWorld::List
        | GuestWorld::Notification => "async",
        GuestWorld::NotificationV1_0 | GuestWorld::Archive => "",
    };

    wat::parse_str(format!(
        r#"(component
{held_import}
{archive_import}
  (type $ie (enum "failed" "cancelled" "invalid-response"))
  (export $ieX "invocation-error" (type $ie))
  (type $describe-ty (func (result (list u8))))
  (type $run-ty (func {run_async} (param "request" (list u8))
    (result (result (list u8) (error $ieX)))))
  (core module $libc
    (memory (export "memory") {pages})
    (global $bump (export "bump") (mut i32) (i32.const {heap}))
    (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $ptr i32) (local $short i32)
      (local.set $ptr (global.get $bump))
      (global.set $bump
        (i32.and (i32.add (i32.add (local.get $ptr) (local.get 3)) (i32.const 7))
          (i32.const -8)))
      (local.set $short (i32.sub (global.get $bump)
        (i32.mul (memory.size) (i32.const {PAGE}))))
      (if (i32.gt_s (local.get $short) (i32.const 0))
        (then (drop (memory.grow
          (i32.add (i32.div_u (local.get $short) (i32.const {PAGE})) (i32.const 1))))))
      (local.get $ptr))
  )
  (core instance $libci (instantiate $libc))
  (alias core export $libci "memory" (core memory $mem))
  (alias core export $libci "cabi_realloc" (core func $realloc))
{held_lowered}
{archive_lowered}
  (core module $main
    (import "libc" "memory" (memory 1))
    (import "libc" "bump" (global $bump (mut i32)))
    (import "libc" "cabi_realloc" (func $realloc (param i32 i32 i32 i32) (result i32)))
{held_core_import}
{archive_core_import}
{data}
    (func $alloc (param $len i32) (result i32)
      (call $realloc (i32.const 0) (i32.const 0) (i32.const 8) (local.get $len)))
    (func (export "describe") (result i32)
      (i32.store (i32.const {RETURN}) (i32.const {descriptor_ptr}))
      (i32.store offset=4 (i32.const {RETURN}) (i32.const {descriptor_len}))
      (i32.const {RETURN}))
    (func $answer (param $ptr i32) (param $len i32) (result i32)
      (i32.store8 (i32.const {RETURN}) (i32.const 0))
      (i32.store offset=4 (i32.const {RETURN}) (local.get $ptr))
      (i32.store offset=8 (i32.const {RETURN}) (local.get $len))
      (i32.const {RETURN}))
    (func $fault (result i32)
      (i32.store8 (i32.const {fault_ptr})
        (i32.add (i32.const 97) (i32.load8_u (i32.const {fault_case}))))
      (i32.store8 offset=1 (i32.const {fault_ptr})
        (i32.add (i32.const 97)
          (i32.and (i32.load8_u (i32.const {nested_case})) (i32.const 15))))
      (call $answer (i32.const {failed_ptr}) (i32.const {failed_len})))
    (func (export "run") (param $request i32) (param $request_len i32) (result i32)
      (local $i i32) (local $mark i32) (local $at i64)
      (local $out i32) (local $to i32)
{run}
      (local.set $out (call $alloc (i32.const {reply_len})))
      (memory.copy (local.get $out) (i32.const {head_ptr}) (i32.const {head_len}))
      (local.set $to (i32.add (local.get $out) (i32.const {head_len})))
      (local.set $i (i32.const {count}))
      (block $written (loop $more
        (br_if $written (i32.eqz (local.get $i)))
        (memory.copy (local.get $to) (i32.const {unit_ptr}) (i32.const {unit_len}))
        (local.set $to (i32.add (local.get $to) (i32.const {unit_len})))
        (local.set $i (i32.sub (local.get $i) (i32.const 1)))
        (br $more)))
      (memory.copy (local.get $to) (i32.const {tail_ptr}) (i32.const {tail_len}))
      (call $answer (local.get $out) (i32.const {reply_len})))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
{held_core_export}
{archive_core_export}))
  (func (export "describe") (type $describe-ty)
    (canon lift (core func $maini "describe") (memory $mem) (realloc $realloc)))
{exports})"#,
        pages = heap / PAGE,
        descriptor_len = descriptor.len(),
        failed_len = failed.len(),
        fault_case = HELD_RETURN + 8,
        nested_case = HELD_RETURN + 16,
        head_len = reply.head.len(),
        unit_len = reply.unit.len(),
        tail_len = reply.tail.len(),
        count = reply.count,
    ))
    .expect("the guest assembles")
}

const HELD_IMPORT: &str = r#"  (import "scryer:payload/held@1.0.0" (instance $held
    ;; Every type is spelled out with its own index.
    ;;  0, 1 header
    (type (record (field "name" string) (field "value" string)))
    (export "header" (type (eq 0)))
    ;;  2 list<header>, 3 list<u8>
    (type (list 1))
    (type (list u8))
    ;;  4, 5 payload-id
    (type u32)
    (export "payload-id" (type (eq 4)))
    ;;  6, 7 part
    (type (variant (case "bytes" 3) (case "payload" 5) (case "payload-base64" 5)))
    (export "part" (type (eq 6)))
    ;;  8 list<part>, 9 option<u64>
    (type (list 7))
    (type (option u64))
    ;; 10, 11 http-request
    (type (record (field "method" string) (field "url" string) (field "headers" 2)
                  (field "body" 8) (field "max-response-bytes" 9)))
    (export "http-request" (type (eq 10)))
    ;; 12, 13 http-response
    (type (record (field "status" u16) (field "headers" 2) (field "body" 5)
                  (field "length" u64)))
    (export "http-response" (type (eq 12)))
    ;; 14, 15 size-refusal
    (type (record (field "size" u64) (field "limit" u64)))
    (export "size-refusal" (type (eq 14)))
    ;; 16, 17 payload-error
    (type (variant (case "not-available") (case "unknown-payload") (case "read-only")
                   (case "too-large" u64) (case "too-many")))
    (export "payload-error" (type (eq 16)))
    ;; 18, 19 http-error
    (type (variant (case "payload" 17) (case "repeated-payload")
                   (case "request-too-large" 15) (case "response-too-large" u64)
                   (case "invalid-request") (case "forbidden-origin")
                   (case "route-unavailable") (case "redirect-failed") (case "timeout")
                   (case "cancelled") (case "quota-refused") (case "capacity")
                   (case "transport")))
    (export "http-error" (type (eq 18)))
    ;; 20 http, 21 create, 22 append, 23 read
    (type (result 13 (error 19)))
    (type (result 5 (error 17)))
    (type (result (error 17)))
    (type (result 3 (error 17)))
    (export "http" (func async (param "request" 11) (result 20)))
    (export "create" (func (result 21)))
    (export "append" (func (param "payload" 5) (param "bytes" 3) (result 22)))
    (export "read" (func (param "payload" 5) (param "offset" u64) (param "length" u32)
      (result 23)))
    (export "release" (func (param "payload" 5)))
  ))"#;

/// `http` is awaited in place: the guest has one thing to do at a time.
const HELD_LOWERED: &str = r#"  (core func $http_low
    (canon lower (func $held "http") (memory $mem) (realloc $realloc)))
  (core func $create_low (canon lower (func $held "create") (memory $mem)))
  (core func $append_low (canon lower (func $held "append") (memory $mem)))
  (core func $read_low
    (canon lower (func $held "read") (memory $mem) (realloc $realloc)))
  (core func $release_low (canon lower (func $held "release")))"#;

const HELD_CORE_IMPORT: &str = r#"    (import "held" "http" (func $http
      (param i32 i32 i32 i32 i32 i32 i32 i32 i32 i64 i32)))
    (import "held" "create" (func $create (param i32)))
    (import "held" "append" (func $append (param i32 i32 i32 i32)))
    (import "held" "read" (func $read (param i32 i64 i32 i32)))
    (import "held" "release" (func $release (param i32)))"#;

const HELD_CORE_EXPORT: &str = r#"    (with "held" (instance
      (export "http" (func $http_low))
      (export "create" (func $create_low))
      (export "append" (func $append_low))
      (export "read" (func $read_low))
      (export "release" (func $release_low))))"#;

/// Its error lies in memory as those of the held interface do.
const ARCHIVE_IMPORT: &str = r#"  (alias export $held "payload-id" (type $held-id))
  (alias export $held "payload-error" (type $held-error))
  (import "scryer:payload/archive@1.0.0" (instance $archive
    (alias outer 1 $held-id (type $id-in))
    (export "payload-id" (type $id (eq $id-in)))
    (alias outer 1 $held-error (type $error-in))
    (export "payload-error" (type $payload-error (eq $error-in)))
    (type $format-in (enum "rar" "zip" "seven-zip" "xz"))
    (export "format" (type $format (eq $format-in)))
    (type $text (option string))
    (type $request-in (record (field "archive" $id) (field "format" $format)
                              (field "filename" $text) (field "password" $text)))
    (export "extract-request" (type $request (eq $request-in)))
    (type $file-in (record (field "path" string) (field "content" $id) (field "length" u64)))
    (export "extracted-file" (type $file (eq $file-in)))
    (type $refusal-in (variant (case "payload" $payload-error) (case "too-many-files" u32)
                               (case "unsupported") (case "password-required")
                               (case "password-invalid") (case "refused") (case "failed")))
    (export "extract-error" (type $refusal (eq $refusal-in)))
    (type $files (list $file))
    (type $answer (result $files (error $refusal)))
    (export "extract" (func async (param "request" $request) (result $answer)))
  ))"#;

const ARCHIVE_LOWERED: &str = r#"  (core func $extract_low
    (canon lower (func $archive "extract") (memory $mem) (realloc $realloc)))"#;

const ARCHIVE_CORE_IMPORT: &str = r#"    (import "archive" "extract" (func $extract
      (param i32 i32 i32 i32 i32 i32 i32 i32 i32)))"#;

const ARCHIVE_CORE_EXPORT: &str =
    r#"    (with "archive" (instance (export "extract" (func $extract_low))))"#;

/// A server that answers one request with `length` spaces, from a fixed buffer.
pub(crate) fn serve_once(length: usize) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
    let url = format!("http://{}/file", listener.local_addr().expect("an address"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).expect("a whole request head");
            head.push(byte[0]);
        }
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n"
        )
        .expect("the head");
        let chunk = [b' '; 16 * 1024];
        let mut left = length;
        while left > 0 {
            let now = left.min(chunk.len());
            stream.write_all(&chunk[..now]).expect("the body");
            left -= now;
        }
    });
    (url, server)
}

/// The most a process holds above what it held before, while `call` runs. Only
/// for an ignored measurement, which has its process to itself.
pub(crate) async fn peak_while<R>(call: impl Future<Output = R>) -> (R, isize) {
    let baseline = test_alloc::process_live_bytes();
    test_alloc::reset_process_peak();
    let result = call.await;
    (result, test_alloc::process_peak_bytes() - baseline)
}
