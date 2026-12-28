//! What one add holds in memory, and what it puts on the wire.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::time::Duration;

use scryer_application::StagedNzbRef;
use scryer_plugin_sdk::command::PluginCommandResponse;
use scryer_plugin_sdk::host::{PluginHostRequest, PluginHttpRequest};

use super::component_routing_tests::descriptor;
use super::tests::sample_request;
use super::*;
use crate::test_alloc;

const PAGE: usize = 64 * 1024;
const RETURN_PTR: usize = 64;
const HOST_RETURN_PTR: usize = 96;
const ANSWER_PTR: usize = 1024;
/// Where the encoded HTTP request starts; its body is the zeroed memory after.
const HTTP_PTR: usize = PAGE;

fn wat_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
}

/// A postcard `PluginHostRequest::Http` up to its body bytes, which are the
/// last field of the message.
fn http_request_head(url: &str, body_len: usize) -> Vec<u8> {
    let mut head = postcard::to_allocvec(&PluginHostRequest::Http(PluginHttpRequest {
        url: url.to_string(),
        method: Some("POST".to_string()),
        headers: BTreeMap::new(),
        body: vec![0; body_len],
    }))
    .expect("the request encodes");
    head.truncate(head.len() - body_len);
    head
}

/// A download client that takes an add request, posts `body_len` bytes through
/// the shared host call when a URL is given and the add is larger than a page,
/// and answers with an item id.
fn adding_component(post: Option<(&str, usize)>) -> Vec<u8> {
    adding_component_reporting(post, None)
}

/// [`adding_component`], reporting a host call the host refused as an add that
/// failed with `refused`. It traps on one when there is no code to report.
fn adding_component_reporting(
    post: Option<(&str, usize)>,
    refused: Option<PluginErrorCode>,
) -> Vec<u8> {
    let encoded = |result| {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::Add(result)),
        ))
        .expect("the answer serializes")
    };
    let answer = encoded(PluginResult::Ok(PluginDownloadClientAddResponse {
        client_item_id: "item-1".to_string(),
        info_hash: None,
    }));
    let refusal = refused.map(|code| {
        encoded(PluginResult::Err(PluginError {
            code,
            public_message: "the add failed".to_string(),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        }))
    });
    let (head, body_len) =
        post.map_or_default(|(url, body_len)| (http_request_head(url, body_len), body_len));
    let http_len = if post.is_some() {
        head.len() + body_len
    } else {
        0
    };
    let refusal_ptr = HTTP_PTR + http_len;
    let (refusal_data, on_refusal) = match &refusal {
        Some(refusal) => (
            format!(
                "(data (i32.const {refusal_ptr}) \"{}\")",
                wat_bytes(refusal.as_bytes())
            ),
            format!(
                "(i32.store8 (i32.const {RETURN_PTR}) (i32.const 0))
          (i32.store offset=4 (i32.const {RETURN_PTR}) (i32.const {refusal_ptr}))
          (i32.store offset=8 (i32.const {RETURN_PTR}) (i32.const {}))
          (return (i32.const {RETURN_PTR}))",
                refusal.len()
            ),
        ),
        None => (String::new(), "(unreachable)".to_string()),
    };
    let heap = (refusal_ptr + refusal.map_or(0, |refusal| refusal.len())).next_multiple_of(PAGE);
    let pages = heap / PAGE;
    wat::parse_str(format!(
        r#"(component
  (import "scryer:host/services@1.0.0" (instance $host
    (type (enum "invalid-request" "failed"))
    (export "host-error" (type (eq 0)))
    (export "host-call" (func
      (param "request" (list u8))
      (result (result (list u8) (error 1)))))
  ))
  (type $ie (enum "failed" "cancelled" "invalid-response"))
  (export $ieX "invocation-error" (type $ie))
  (type $describe-ty (func (result (list u8))))
  (type $process-ty (func (param "request" (list u8))
    (result (result (list u8) (error $ieX)))))
  (core module $libc
    (memory (export "memory") {pages})
    (global $bump (mut i32) (i32.const {heap}))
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
  (core func $host_call_low
    (canon lower (func $host "host-call") (memory $mem) (realloc $realloc)))
  (core module $main
    (import "libc" "memory" (memory 1))
    (import "host" "call" (func $host_call (param i32 i32 i32)))
    (data (i32.const {ANSWER_PTR}) "{answer}")
    (data (i32.const {HTTP_PTR}) "{head}")
    {refusal_data}
    (func (export "describe") (result i32)
      (i32.store (i32.const {RETURN_PTR}) (i32.const {ANSWER_PTR}))
      (i32.store offset=4 (i32.const {RETURN_PTR}) (i32.const 0))
      (i32.const {RETURN_PTR}))
    (func (export "process") (param $ptr i32) (param $len i32) (result i32)
      (if (i32.and (i32.gt_u (i32.const {http_len}) (i32.const 0))
            (i32.gt_u (local.get $len) (i32.const {PAGE}))) (then
        (call $host_call (i32.const {HTTP_PTR}) (i32.const {http_len})
          (i32.const {HOST_RETURN_PTR}))
        (if (i32.load8_u (i32.const {HOST_RETURN_PTR})) (then
          {on_refusal}))))
      (i32.store8 (i32.const {RETURN_PTR}) (i32.const 0))
      (i32.store offset=4 (i32.const {RETURN_PTR}) (i32.const {ANSWER_PTR}))
      (i32.store offset=8 (i32.const {RETURN_PTR}) (i32.const {answer_len}))
      (i32.const {RETURN_PTR}))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "host" (instance (export "call" (func $host_call_low))))))
  (func (export "describe") (type $describe-ty)
    (canon lift (core func $maini "describe") (memory $mem) (realloc $realloc)))
  (func (export "process") (type $process-ty)
    (canon lift (core func $maini "process") (memory $mem) (realloc $realloc)))
)"#,
        answer = wat_bytes(answer.as_bytes()),
        answer_len = answer.len(),
        head = wat_bytes(&head),
    ))
    .expect("the fixture assembles")
}

/// One piece of the body the 1.1 fixture asks for.
enum FixturePart<'a> {
    Bytes(&'a [u8]),
    Payload,
    PayloadBase64,
    /// The add request, as the guest received it.
    Request,
    /// `payload.info`: the length, little endian.
    Length,
    /// `payload.read`.
    Read {
        offset: u64,
        length: u32,
    },
}

/// A `scryer:download-client/download-client@1.1.0` component whose `process`
/// sends one request through `payload.http` and then answers an add: `item-1`
/// when a response came back, or `http-error-<case><transport case>`.
fn holding_component(
    descriptor: &PluginDescriptor,
    url: &str,
    headers: &[(&str, &str)],
    parts: &[FixturePart<'_>],
) -> Vec<u8> {
    const INFO_RET: usize = 128;
    const READ_RET: usize = 160;
    const HTTP_ARGS: usize = 192;
    const HTTP_RET: usize = 256;

    let answer = |item: &str| {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::Add(
                PluginResult::Ok(PluginDownloadClientAddResponse {
                    client_item_id: item.to_string(),
                    info_hash: None,
                }),
            )),
        ))
        .expect("the answer serializes")
    };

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
    let words = |words: &[usize]| {
        words
            .iter()
            .flat_map(|word| u32::try_from(*word).expect("fits").to_le_bytes())
            .collect::<Vec<u8>>()
    };

    let descriptor = serde_json::to_string(descriptor).expect("the descriptor serializes");
    let descriptor_ptr = place(descriptor.as_bytes());
    let ok = answer("item-1");
    let ok_ptr = place(ok.as_bytes());
    let failed = answer("http-error-00");
    let failed_ptr = place(failed.as_bytes());
    let digits = failed_ptr + failed.find("-00").expect("the digits") + 1;
    let url_ptr = place(url.as_bytes());
    let method_ptr = place(b"POST");
    let header_words = headers
        .iter()
        .flat_map(|(name, value)| {
            [
                place(name.as_bytes()),
                name.len(),
                place(value.as_bytes()),
                value.len(),
            ]
        })
        .collect::<Vec<_>>();
    let headers_ptr = place(&words(&header_words));

    // A part is its case, then a pointer and a length the last two ignore.
    let mut part_words = Vec::new();
    let mut fills = String::new();
    for (index, part) in parts.iter().enumerate() {
        let field = |offset: usize| {
            format!(
                "(i32.add (global.get $parts) (i32.const {}))",
                index * 12 + offset
            )
        };
        let mut fill = |before: String, pointer: &str, length: &str| {
            fills.push_str(&format!(
                "      {before}\n      (i32.store {} {pointer})\n      (i32.store {} {length})\n",
                field(4),
                field(8),
            ));
        };
        part_words.extend(match part {
            FixturePart::Bytes(bytes) => [0, place(bytes), bytes.len()],
            FixturePart::Payload => [1, 0, 0],
            FixturePart::PayloadBase64 => [2, 0, 0],
            FixturePart::Request => {
                fill(String::new(), "(local.get $ptr)", "(local.get $len)");
                [0, 0, 0]
            }
            FixturePart::Length => {
                fill(
                    format!(
                        "(call $info (i32.const {INFO_RET}))
      (if (i32.eqz (i32.load8_u (i32.const {INFO_RET}))) (then (unreachable)))"
                    ),
                    &format!("(i32.const {})", INFO_RET + 8),
                    "(i32.const 8)",
                );
                [0, 0, 0]
            }
            FixturePart::Read { offset, length } => {
                fill(
                    format!(
                        "(call $read (i64.const {offset}) (i32.const {length}) (i32.const {READ_RET}))"
                    ),
                    &format!("(i32.load (i32.const {READ_RET}))"),
                    &format!("(i32.load (i32.const {}))", READ_RET + 4),
                );
                [0, 0, 0]
            }
        });
    }
    let parts_ptr = place(&words(&part_words));
    let http_args = [
        method_ptr,
        4,
        url_ptr,
        url.len(),
        headers_ptr,
        headers.len(),
        parts_ptr,
        parts.len(),
    ]
    .iter()
    .enumerate()
    .map(|(index, word)| {
        format!(
            "      (i32.store (i32.const {}) (i32.const {word}))\n",
            HTTP_ARGS + index * 4
        )
    })
    .collect::<String>();
    let heap = next.next_multiple_of(PAGE);

    wat::parse_str(format!(
        r#"(component
  (import "scryer:download-client/payload@1.1.0" (instance $payload
    ;; Every type is spelled out with its own index.
    ;;  0, 1 header
    (type (record (field "name" string) (field "value" string)))
    (export "header" (type (eq 0)))
    ;;  2 list<header>, 3 list<u8>
    (type (list 1))
    (type (list u8))
    ;;  4, 5 http-response
    (type (record (field "status" u16) (field "headers" 2) (field "body" 3)))
    (export "http-response" (type (eq 4)))
    ;;  6, 7 transport-error
    (type (enum "invalid-request" "forbidden-origin" "timeout" "cancelled"
                "response-too-large" "capacity" "transport"))
    (export "transport-error" (type (eq 6)))
    ;;  8, 9 payload-info
    (type (record (field "length" u64)))
    (export "payload-info" (type (eq 8)))
    ;; 10, 11 part
    (type (variant (case "bytes" 3) (case "payload") (case "payload-base64")))
    (export "part" (type (eq 10)))
    ;; 12, 13 http-head
    (type (record (field "method" string) (field "url" string) (field "headers" 2)))
    (export "http-head" (type (eq 12)))
    ;; 14, 15 http-error
    (type (variant (case "no-payload") (case "repeated-payload") (case "parts-too-large")
                   (case "transport" 7)))
    (export "http-error" (type (eq 14)))
    ;; 16 option<payload-info>, 17 list<part>, 18 result<http-response, http-error>
    (type (option 9))
    (type (list 11))
    (type (result 5 (error 15)))
    (export "info" (func (result 16)))
    (export "read" (func (param "offset" u64) (param "length" u32) (result 3)))
    (export "http" (func async (param "head" 13) (param "body" 17) (result 18)))
  ))

  (type $ie (enum "failed" "cancelled" "invalid-response"))
  (export $ieX "invocation-error" (type $ie))
  (type $describe-ty (func (result (list u8))))
  (type $process-ty (func async (param "request" (list u8))
    (result (result (list u8) (error $ieX)))))

  (core module $libc
    (memory (export "memory") {pages})
    (global $bump (mut i32) (i32.const {heap}))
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

  (core func $info_low
    (canon lower (func $payload "info") (memory $mem) (realloc $realloc)))
  (core func $read_low
    (canon lower (func $payload "read") (memory $mem) (realloc $realloc)))
  (core func $http_low
    (canon lower (func $payload "http") async (memory $mem) (realloc $realloc)))
  (core func $task_return
    (canon task.return (result (result (list u8) (error $ieX))) (memory $mem)))
  (core func $wsn (canon waitable-set.new))
  (core func $wsd (canon waitable-set.drop))
  (core func $wj (canon waitable.join))
  (core func $sd (canon subtask.drop))

  (core module $main
    (import "libc" "memory" (memory 1))
    (import "host" "info" (func $info (param i32)))
    (import "host" "read" (func $read (param i64 i32 i32)))
    (import "host" "http" (func $http (param i32 i32) (result i32)))
    (import "host" "return" (func $ret (param i32 i32 i32)))
    (import "host" "wsn" (func $wsn (result i32)))
    (import "host" "wsd" (func $wsd (param i32)))
    (import "host" "wj" (func $wj (param i32 i32)))
    (import "host" "sd" (func $sd (param i32)))
{data}
    (global $set (mut i32) (i32.const 0))
    (global $parts i32 (i32.const {parts_ptr}))

    (func (export "describe") (result i32)
      (i32.store (i32.const {RETURN_PTR}) (i32.const {descriptor_ptr}))
      (i32.store offset=4 (i32.const {RETURN_PTR}) (i32.const {descriptor_len}))
      (i32.const {RETURN_PTR}))

    (func $finish
      (if (i32.eqz (i32.load8_u (i32.const {HTTP_RET})))
        (then (call $ret (i32.const 0) (i32.const {ok_ptr}) (i32.const {ok_len})))
        (else
          (i32.store8 (i32.const {digits})
            (i32.add (i32.const 48) (i32.load8_u offset=4 (i32.const {HTTP_RET}))))
          (if (i32.eq (i32.load8_u offset=4 (i32.const {HTTP_RET})) (i32.const 3))
            (then (i32.store8 offset=1 (i32.const {digits})
              (i32.add (i32.const 48) (i32.load8_u offset=5 (i32.const {HTTP_RET}))))))
          (call $ret (i32.const 0) (i32.const {failed_ptr}) (i32.const {failed_len})))))

    (func (export "process") (param $ptr i32) (param $len i32) (result i32)
      (local $status i32) (local $subtask i32)
{fills}{http_args}
      (local.set $status (call $http (i32.const {HTTP_ARGS}) (i32.const {HTTP_RET})))
      ;; Status 2 is `returned`: the host answered without suspending the task.
      (if (i32.eq (i32.and (local.get $status) (i32.const 15)) (i32.const 2))
        (then (call $finish) (return (i32.const 0))))
      (local.set $subtask (i32.shr_u (local.get $status) (i32.const 4)))
      (global.set $set (call $wsn))
      (call $wj (local.get $subtask) (global.get $set))
      (i32.or (i32.const 2) (i32.shl (global.get $set) (i32.const 4))))

    (func (export "callback") (param $event i32) (param $waitable i32)
      (param $code i32) (result i32)
      (call $sd (local.get $waitable))
      (call $wsd (global.get $set))
      (call $finish)
      (i32.const 0))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "host" (instance
      (export "info" (func $info_low))
      (export "read" (func $read_low))
      (export "http" (func $http_low))
      (export "return" (func $task_return))
      (export "wsn" (func $wsn))
      (export "wsd" (func $wsd))
      (export "wj" (func $wj))
      (export "sd" (func $sd))))))

  (alias core export $maini "callback" (core func $cb))
  (func (export "describe") (type $describe-ty)
    (canon lift (core func $maini "describe") (memory $mem) (realloc $realloc)))
  (func (export "process") (type $process-ty)
    (canon lift (core func $maini "process") async (callback $cb)
      (memory $mem) (realloc $realloc)))
)"#,
        pages = heap / PAGE,
        descriptor_len = descriptor.len(),
        ok_len = ok.len(),
        failed_len = failed.len(),
    ))
    .expect("the fixture assembles")
}

/// One request as a local server read it.
struct SeenRequest {
    head: String,
    body_len: usize,
    /// The body, for a server that keeps it.
    body: Vec<u8>,
}

impl SeenRequest {
    fn header_values(&self, wanted: &str) -> Vec<&str> {
        self.head
            .lines()
            .filter_map(|line| line.split_once(':'))
            .filter(|(name, _)| name.eq_ignore_ascii_case(wanted))
            .map(|(_, value)| value.trim())
            .collect()
    }
}

/// A server that gives one connection each of `answers`, in order. It reads
/// bodies through a fixed buffer and keeps them only when asked to.
fn local_server(
    answers: Vec<&'static str>,
    keep_bodies: bool,
) -> (String, std::thread::JoinHandle<Vec<SeenRequest>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
    let url = format!("http://{}/add", listener.local_addr().expect("an address"));
    let server = std::thread::spawn(move || {
        answers
            .into_iter()
            .map(|answer| {
                let (mut stream, _) = listener.accept().expect("a connection");
                let seen = read_request(&mut stream, keep_bodies);
                stream.write_all(answer.as_bytes()).expect("the answer");
                seen
            })
            .collect()
    });
    (url, server)
}

const OK: &str = "HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nOk";

fn read_request(stream: &mut std::net::TcpStream, keep_body: bool) -> SeenRequest {
    stream
        .set_read_timeout(Some(Duration::from_mins(2)))
        .expect("a read bound");
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).expect("a whole request head");
        head.push(byte[0]);
    }
    let mut seen = SeenRequest {
        head: String::from_utf8(head).expect("an ASCII head"),
        body_len: 0,
        body: Vec::new(),
    };
    let length: usize = match seen.header_values("content-length").as_slice() {
        [length] => length.parse().expect("a number"),
        [] => 0,
        lengths => panic!("one declared length, not {lengths:?}"),
    };
    let mut buffer = [0u8; 16 * 1024];
    while seen.body_len < length {
        let read = stream.read(&mut buffer).expect("the body");
        assert_ne!(read, 0, "the body ended early");
        seen.body_len += read;
        if keep_body {
            seen.body.extend_from_slice(&buffer[..read]);
        }
    }
    seen
}

fn client(wasm: Vec<u8>) -> WasmDownloadClient {
    client_with(wasm, descriptor())
}

/// A client whose plugin declares `host_held_payload`.
fn holding_client(wasm: Vec<u8>) -> WasmDownloadClient {
    client_with(wasm, holding_descriptor())
}

fn holding_descriptor() -> PluginDescriptor {
    let mut descriptor = descriptor();
    let crate::types::ProviderDescriptor::DownloadClient(provider) = &mut descriptor.provider
    else {
        unreachable!("the fixture is a download client");
    };
    provider.capabilities.host_held_payload = true;
    descriptor
}

fn client_with(wasm: Vec<u8>, descriptor: PluginDescriptor) -> WasmDownloadClient {
    WasmDownloadClient::new_component(
        wasm,
        descriptor,
        "config-1".to_string(),
        "Fixture".to_string(),
        HostServices::with_archive_provider(
            "fixture-download-client".to_string(),
            BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            DOWNLOAD_CLIENT_PLUGIN_TIMEOUT,
            None,
            None,
        ),
        Vec::new(),
    )
}

fn torrent_request(raw: usize) -> DownloadClientAddRequest {
    torrent_request_of(vec![b'd'; raw])
}

fn torrent_request_of(bytes: Vec<u8>) -> DownloadClientAddRequest {
    let mut request = sample_request();
    request.source_kind = Some(DownloadSourceKind::TorrentFile);
    request.resolved_download_artifact = Some(ResolvedDownloadArtifact::TorrentFile {
        bytes: bytes.into(),
        file_name: Some("example.torrent".to_string()),
        content_type: None,
        info_hash_hint: None,
    });
    request
}

async fn add(client: &WasmDownloadClient, request: &DownloadClientAddRequest) -> String {
    client
        .submit_download(request)
        .await
        .expect("the add is accepted")
        .job_id
}

/// A payload longer than one base64 step, and not a multiple of three.
fn torrent_bytes() -> Vec<u8> {
    (0..60_001u32).map(|index| (index % 251) as u8).collect()
}

/// The three ways clients put a torrent in a request: as a multipart file, as
/// base64 in JSON and as base64 in XML-RPC. The guest supplies the framing and
/// the host puts the payload in its place, under an exact length.
#[tokio::test(flavor = "multi_thread")]
async fn a_held_torrent_is_sent_in_every_shape_clients_use() {
    let torrent = torrent_bytes();
    let encoded = BASE64.encode(&torrent);
    let shapes: [(&str, FixturePart<'_>, &[u8], &str, &str); 3] = [
        (
            "multipart/form-data; boundary=b",
            FixturePart::Payload,
            &torrent,
            "--b\r\ncontent-disposition: form-data; name=\"torrents\"\r\n\r\n",
            "\r\n--b--\r\n",
        ),
        (
            "application/json",
            FixturePart::PayloadBase64,
            encoded.as_bytes(),
            r#"{"method":"torrent-add","arguments":{"metainfo":""#,
            r#""}}"#,
        ),
        (
            "text/xml",
            FixturePart::PayloadBase64,
            encoded.as_bytes(),
            "<methodCall><methodName>load.raw_start</methodName><params><param><value><base64>",
            "</base64></value></param></params></methodCall>",
        ),
    ];
    for (content_type, payload, carried, before, after) in shapes {
        let (url, server) = local_server(vec![OK], true);
        let client = holding_client(holding_component(
            &holding_descriptor(),
            &url,
            // The host frames the body: a length from the guest is dropped.
            &[("content-type", content_type), ("Content-Length", "3")],
            &[
                FixturePart::Bytes(before.as_bytes()),
                payload,
                FixturePart::Bytes(after.as_bytes()),
            ],
        ));
        let item = add(&client, &torrent_request_of(torrent.clone())).await;
        assert_eq!(item, "item-1", "{content_type}");

        let seen = server.join().expect("the server finishes");
        let expected = [before.as_bytes(), carried, after.as_bytes()].concat();
        assert!(seen[0].head.starts_with("POST /add "), "{}", seen[0].head);
        assert_eq!(seen[0].header_values("content-type"), [content_type]);
        assert_eq!(
            seen[0].header_values("content-length"),
            [expected.len().to_string()]
        );
        assert!(seen[0].header_values("transfer-encoding").is_empty());
        assert!(seen[0].body == expected, "{content_type}: the body differs");
    }
}

/// A plugin that holds its payload on the host is told what the payload is and
/// never handed it, and `info` and `read` reach the same bytes.
#[tokio::test(flavor = "multi_thread")]
async fn a_held_payload_is_named_in_the_request_and_read_from_the_host() {
    let torrent = torrent_bytes();
    let (url, server) = local_server(vec![OK], true);
    let client = holding_client(holding_component(
        &holding_descriptor(),
        &url,
        &[],
        &[
            FixturePart::Length,
            FixturePart::Read {
                offset: 59_998,
                length: 100,
            },
            FixturePart::Read {
                offset: 60_001,
                length: 100,
            },
            FixturePart::Request,
        ],
    ));
    assert_eq!(
        add(&client, &torrent_request_of(torrent.clone())).await,
        "item-1"
    );

    let seen = server.join().expect("the server finishes");
    let (length, rest) = seen[0].body.split_at(8);
    assert_eq!(length, 60_001u64.to_le_bytes());
    let (tail, request) = rest.split_at(3);
    assert_eq!(tail, &torrent[59_998..]);
    let request: serde_json::Value = serde_json::from_slice(request).expect("a JSON request");
    let source = find_object(&request, "torrent_file_name").expect("the add source");
    assert_eq!(source["kind"], "torrent_bytes");
    assert!(
        source
            .get("torrent_bytes_base64")
            .is_none_or(serde_json::Value::is_null)
    );
    assert!(
        source
            .get("nzb_bytes_base64")
            .is_none_or(serde_json::Value::is_null)
    );
}

/// The first object in `value` that has `key`.
fn find_object<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match value {
        serde_json::Value::Object(fields) if fields.contains_key(key) => Some(value),
        serde_json::Value::Object(fields) => {
            fields.values().find_map(|field| find_object(field, key))
        }
        serde_json::Value::Array(items) => items.iter().find_map(|item| find_object(item, key)),
        _ => None,
    }
}

/// A 1.1 client that does not declare the capability is handed what a 1.0
/// client is: the base64 in the request, and no payload to refer to.
#[tokio::test(flavor = "multi_thread")]
async fn without_the_capability_the_payload_travels_in_the_request() {
    let (url, server) = local_server(vec![OK], true);
    let sends_request = client(holding_component(
        &descriptor(),
        &url,
        &[],
        &[FixturePart::Request],
    ));
    let request = torrent_request_of(b"torrent".to_vec());
    assert_eq!(add(&sends_request, &request).await, "item-1");
    let seen = server.join().expect("the server finishes");
    let sent: serde_json::Value = serde_json::from_slice(&seen[0].body).expect("a JSON request");
    let source = find_object(&sent, "torrent_file_name").expect("the add source");
    assert_eq!(source["torrent_bytes_base64"], "dG9ycmVudA==");

    let names_payload = client(holding_component(
        &descriptor(),
        "http://127.0.0.1:9/add",
        &[],
        &[FixturePart::Payload],
    ));
    // Case 0 is `no-payload`.
    assert_eq!(add(&names_payload, &request).await, "http-error-00");
}

/// Every refusal reaches the guest as its own case, before anything is sent.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_composed_request_names_its_cause() {
    let oversized = vec![b' '; crate::wasmtime_host::host_services::MAX_HOST_REQUEST_BYTES];
    let cases: [(&str, &str, &[FixturePart<'_>], &str); 3] = [
        (
            "repeated-payload",
            "http://127.0.0.1:9/add",
            &[FixturePart::Payload, FixturePart::PayloadBase64],
            "http-error-10",
        ),
        (
            "parts-too-large",
            "http://127.0.0.1:9/add",
            &[FixturePart::Bytes(&oversized), FixturePart::Payload],
            "http-error-20",
        ),
        (
            "transport(forbidden-origin)",
            "http://outside.example/add",
            &[FixturePart::Payload],
            "http-error-31",
        ),
    ];
    for (case, url, parts, expected) in cases {
        let client = holding_client(holding_component(&holding_descriptor(), url, &[], parts));
        let item = add(&client, &torrent_request(16)).await;
        assert_eq!(item, expected, "{case}");
    }
}

/// The host refused the request itself, so the add names the size whatever a
/// 1.0 client makes of the refusal, a trap included.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_the_host_refused_for_its_size_names_the_client_and_the_sizes() {
    let url = "http://127.0.0.1:9/add";
    let limit = crate::wasmtime_host::host_services::MAX_HOST_REQUEST_BYTES;
    let sent = http_request_head(url, limit).len() + limit;
    for reported in [
        Some(PluginErrorCode::Temporary),
        Some(PluginErrorCode::Permanent),
        None,
    ] {
        let client = client(adding_component_reporting(
            Some((url, limit)),
            reported.clone(),
        ));
        let error = client
            .submit_download(&torrent_request(2 * PAGE))
            .await
            .expect_err("the add is refused");
        assert_too_large(&error, sent, &format!("{reported:?}"));
    }
}

fn assert_too_large(error: &AppError, request_bytes: usize, case: &str) {
    assert_eq!(
        DownloadSubmitRefusal::of(error),
        Some(DownloadSubmitRefusal::PayloadTooLargeForClient),
        "{case}: {error:?}"
    );
    let limit = crate::wasmtime_host::host_services::MAX_HOST_REQUEST_BYTES;
    assert_eq!(
        error.refusal_facts(),
        [
            scryer_application::RefusalFact::new("clientName", "Fixture"),
            scryer_application::RefusalFact::new("requestBytes", request_bytes.to_string()),
            scryer_application::RefusalFact::new("limitBytes", limit.to_string()),
        ],
        "{case}"
    );
}

/// The host sends the payload again when a redirect keeps the body.
#[tokio::test(flavor = "multi_thread")]
async fn a_redirect_sends_the_held_payload_again() {
    let (url, server) = local_server(
        vec![
            "HTTP/1.1 307 Temporary Redirect\r\nlocation: /moved\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            OK,
        ],
        true,
    );
    let client = holding_client(holding_component(
        &holding_descriptor(),
        &url,
        &[],
        &[
            FixturePart::Bytes(b"{\"metainfo\":\""),
            FixturePart::PayloadBase64,
            FixturePart::Bytes(b"\"}"),
        ],
    ));
    let item = add(&client, &torrent_request_of(b"torrent".to_vec())).await;
    assert_eq!(item, "item-1");
    let seen = server.join().expect("the server finishes");
    assert!(seen[1].head.starts_with("POST /moved "), "{}", seen[1].head);
    for request in &seen {
        assert_eq!(request.body, b"{\"metainfo\":\"dG9ycmVudA==\"}");
    }
}

/// A client built for contract 1.0 still loads, is handed the same bytes in its
/// request, and sends them through the shared host call.
#[tokio::test(flavor = "multi_thread")]
async fn a_contract_1_0_client_adds_as_before() {
    let raw = 2 * PAGE;
    let (url, server) = local_server(vec![OK], true);
    let wasm = adding_component(Some((&url, 1000)));
    crate::wasmtime_host::validate_download_client_component(&wasm)
        .expect("a 1.0 component validates");
    assert_eq!(add(&client(wasm), &torrent_request(raw)).await, "item-1");
    let seen = server.join().expect("the server finishes");
    assert_eq!(seen[0].body, vec![0; 1000]);
}

/// Declaring the capability on a 1.0 client is a load error, and an add that
/// reached one all the same fails instead of arriving without its bytes.
#[tokio::test(flavor = "multi_thread")]
async fn a_1_0_client_cannot_hold_its_payload_on_the_host() {
    let error = holding_client(adding_component(None))
        .submit_download(&torrent_request(16))
        .await
        .expect_err("the add is refused");
    assert!(error.to_string().contains("host_held_payload"), "{error}");
}

#[test]
fn a_1_1_client_describes_the_capability() {
    let wasm = holding_component(
        &holding_descriptor(),
        "http://127.0.0.1:9/add",
        &[],
        &[FixturePart::Payload],
    );
    let described = crate::wasmtime_host::download_client_component_describe(&wasm)
        .expect("a 1.1 component describes itself");
    assert_eq!(
        serde_json::to_value(described).expect("a descriptor encodes"),
        serde_json::to_value(holding_descriptor()).expect("a descriptor encodes"),
    );
}

fn staged(nzb: &[u8], raw_size_bytes: u64) -> (Vec<u8>, StagedNzbRef) {
    let compressed = zstd::stream::encode_all(nzb, 1).expect("the fixture compresses");
    let reference = StagedNzbRef {
        password_candidates: Default::default(),
        id: "staged-1".to_string(),
        compressed_path: "/staged/1.nzb.zst".into(),
        raw_size_bytes,
    };
    (compressed, reference)
}

/// Both forms carry the NZB staging recorded, whole.
#[test]
fn a_staged_nzb_inflates_into_the_form_its_plugin_takes() {
    let nzb = torrent_bytes();
    for recorded in [nzb.len() as u64, 0] {
        let (compressed, reference) = staged(&nzb, recorded);
        assert_eq!(
            read_staged_nzb(
                compressed.as_slice(),
                &reference,
                AddBytesPlacement::InRequest
            )
            .expect("the staged file reads"),
            AddBytes::NzbBase64(BASE64.encode(&nzb)),
            "{recorded}"
        );
        assert_eq!(
            read_staged_nzb(compressed.as_slice(), &reference, AddBytesPlacement::Held)
                .expect("the staged file reads"),
            AddBytes::HeldNzb(nzb.clone().into()),
            "{recorded}"
        );
    }
}

/// Inflating is bounded by the recorded size, or by what staging accepts when
/// there is none, and a shorter file is refused.
#[test]
fn a_staged_nzb_of_another_size_is_refused() {
    let nzb = torrent_bytes();
    let unsized_limit = usize::try_from(UNSIZED_STAGED_NZB_MAX_BYTES).expect("fits");
    let bomb = vec![b' '; unsized_limit + 1];
    for (case, content, recorded) in [
        ("longer", nzb.as_slice(), nzb.len() as u64 - 1),
        ("shorter", nzb.as_slice(), nzb.len() as u64 + 1),
        ("unsized", bomb.as_slice(), 0),
    ] {
        let (compressed, reference) = staged(content, recorded);
        for placement in [AddBytesPlacement::InRequest, AddBytesPlacement::Held] {
            assert!(
                read_staged_nzb(compressed.as_slice(), &reference, placement).is_err(),
                "{case} {placement:?}"
            );
        }
    }
}

/// A resolved artifact held on the host is the artifact, not a copy of it.
#[tokio::test]
async fn a_held_artifact_shares_the_resolved_buffer() {
    let request = torrent_request(64);
    let Some(ResolvedDownloadArtifact::TorrentFile { bytes, .. }) =
        &request.resolved_download_artifact
    else {
        unreachable!("a torrent file request");
    };
    let (kind, source) = plugin_add_source(&request, AddBytesPlacement::Held)
        .await
        .expect("nothing to load");
    assert_eq!(kind, DownloadSourceKind::TorrentFile);
    let held = source
        .bytes
        .as_ref()
        .and_then(AddBytes::held)
        .expect("held bytes");
    assert_eq!(held.as_ptr(), bytes.as_ptr());

    // The request says the same, but for the bytes.
    let (_, in_request) = plugin_add_source(&request, AddBytesPlacement::InRequest)
        .await
        .expect("nothing to load");
    let held = build_plugin_add_request(&request, kind, source);
    let mut carried = build_plugin_add_request(&request, kind, in_request);
    assert_eq!(
        carried.source.torrent_bytes_base64.take(),
        Some(BASE64.encode(bytes))
    );
    assert_eq!(
        serde_json::to_value(held).expect("a request encodes"),
        serde_json::to_value(carried).expect("a request encodes"),
    );
}

/// Reports, never gates: the most the process holds during one add, in
/// multiples of the torrent's size. Guest memory is mapped, not allocated, so
/// it is not counted. Run alone.
#[tokio::test]
#[ignore = "measurement"]
async fn report_what_one_torrent_add_holds() {
    const MIB: usize = 1024 * 1024;
    for (raw, posts) in [(10 * MIB, true), (10 * MIB, false), (40 * MIB, false)] {
        let server = posts.then(|| local_server(vec![OK], false));
        let client = client(adding_component(
            server.as_ref().map(|(url, _)| (url.as_str(), raw)),
        ));
        let peak = peak_of_one_add(&client, raw).await;
        if let Some((_, server)) = server {
            assert_eq!(server.join().expect("the server finishes")[0].body_len, raw);
        }
        report(&format!("contract=1.0 posts={posts}"), raw, peak);
    }
    for raw in [10 * MIB, 40 * MIB] {
        for (shape, part) in [
            ("raw", FixturePart::Payload),
            ("base64", FixturePart::PayloadBase64),
        ] {
            // The fixture posts for the small first add too.
            let (url, server) = local_server(vec![OK, OK], false);
            let client = holding_client(holding_component(
                &holding_descriptor(),
                &url,
                &[],
                &[FixturePart::Bytes(b"["), part, FixturePart::Bytes(b"]")],
            ));
            let peak = peak_of_one_add(&client, raw).await;
            let sent = server.join().expect("the server finishes")[1].body_len;
            assert!(sent > raw, "{sent}");
            report(&format!("contract=1.1 posts={shape}"), raw, peak);
        }
    }
}

fn report(case: &str, raw: usize, peak: isize) {
    println!(
        "MEASURE torrent add {case} raw={raw} peak={peak} ({:.2} x raw)",
        peak as f64 / raw as f64
    );
}

/// The most live memory above the baseline while one add runs, the torrent
/// itself included.
async fn peak_of_one_add(client: &WasmDownloadClient, raw: usize) -> isize {
    // Compile the component and start the shared services first.
    add(client, &torrent_request(16)).await;

    let baseline = test_alloc::process_live_bytes();
    test_alloc::reset_process_peak();
    let request = torrent_request(raw);
    // The submission pipeline and the router each keep their own request.
    let routed = request.clone();
    let effective = routed.clone();
    add(client, &effective).await;
    test_alloc::process_peak_bytes() - baseline
}
