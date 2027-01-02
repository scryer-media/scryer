//! Host for download-client components.
//!
//! A download client needs *config, plugin state, HTTP and host-owned archive
//! extraction*, which [`HostServices`] implements once. Contract 1.0 reaches
//! them through the encoded door (`scryer:host/services@1.0.0`) and carries the
//! SDK's [`PluginCommandRequest`]/[`PluginCommandResponse`] JSON envelope on
//! `process`.
//!
//! Plugin state is what makes the shared service layer load-bearing for this
//! family rather than merely available: the guest instance is dropped after
//! every `process` call, so a client that authenticates once keeps its session
//! cookie in the host's state map. The [`HostServices`] handed to
//! [`process_download_client_component`] belongs to the configured client, not
//! to the invocation, so the cookie outlives the instance that stored it.
//!
//! The only folders this family is given are the ones a client's own settings
//! name, for a plugin whose descriptor asks for them (see
//! `download_client_adapter::client_folder_grants`); every other client gets
//! none.
//!
//! # Contract 1.1
//!
//! What an artifact imports decides which contract it speaks, and a 1.0 client
//! runs as it did before. 1.1 adds the typed runtime import and the `payload`
//! interface: the torrent or NZB of an add stays on the host, and the guest
//! names the place in a request body where it goes. Both HTTP doors of 1.1 end
//! in [`HostServices`], so allowed hosts, the assigned proxy, redirects and the
//! invocation's deadline are applied by the same code as for 1.0.

use std::borrow::Cow;

use bytes::Bytes;
use scryer_application::AppResult;
use scryer_plugin_sdk::PluginDescriptor;
use scryer_plugin_sdk::command::{PluginCommandRequest, PluginCommandResponse};
use wasmtime::Store;
use wasmtime::component::{Accessor, HasSelf, Linker};

use super::component_facts::{ComponentFacts, ContractImport};
use super::deadline::DeadlinePolicy;
use super::error::{
    self, ComponentLoadError, FailureDetail, HostInterface, HostLoadError, PluginHostKind,
    RunFailure, contract_invocation_errors,
};
use super::family_host::{
    self, CommandFamily, ComponentFamily, ComponentInvocation, InstanceCtx, InstanceFamily,
    LinkedComponent, ProcessResult, family_events,
};
use super::guest_http;
use super::held_payload::{ComposedHead, ComposedHttpError, GuestBodyPart, HeldPayloads};
use super::host_services::HostServices;
use super::module_cache::ModuleFlavor;
use super::services_host::{self, http_response, runtime};
use super::wasi::WasiGenerations;
use crate::plugin_http_host::HostHttpErrorKind;
use crate::runtime_backing::PluginInstanceSpec;

mod contract_v1_0 {
    wasmtime::component::bindgen!({
        world: "scryer:download-client/download-client@1.0.0",
        // Two packages, two paths, host package first, so that
        // `import scryer:host/services@1.0.0` resolves against one canonical
        // copy of `scryer:host` with no `deps/` duplicates and no symlinks to
        // keep in sync.
        path: ["wit/host-v1.0.0", "wit/download-client-v1.0.0"],
        imports: { default: async },
        exports: { default: async },
    });
}

mod contract_v1_1 {
    wasmtime::component::bindgen!({
        world: "scryer:download-client/download-client@1.1.0",
        path: [
            "wit/host-v1.0.0",
            "wit/runtime-v1.0.0",
            "wit/download-client-v1.1.0",
        ],
        // The payload interface answers in the runtime's own types.
        with: {
            "scryer:runtime/host@1.0.0": crate::wasmtime_host::services_host::runtime,
        },
        imports: { default: async },
        exports: { default: async },
    });
}
contract_invocation_errors!(contract_v1_0, contract_v1_1);

use contract_v1_1::scryer::download_client::payload;

const CONTRACT_V1_0: &str = "scryer:download-client/download-client@1.0.0";
const CONTRACT_V1_1: &str = "scryer:download-client/download-client@1.1.0";

/// Identifying context for one download-client component invocation.
pub(crate) type DownloadClientComponentInvocation<'a> = ComponentInvocation<'a>;

/// Which revision of the download-client world an artifact implements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DownloadClientContractVersion {
    V1_0,
    V1_1,
}

pub(crate) struct DownloadClientFamily;

type Ctx = InstanceCtx<DownloadClientFamily>;

/// The torrent or NZB of the add an instance serves, among its held payloads.
pub(crate) struct AddPayload(Option<u32>);

impl InstanceFamily for DownloadClientFamily {
    type State = AddPayload;

    family_events! {
        noun: "download client",
        target: "scryer_plugins::download_client",
        span: "download_client_plugin_invoke",
        stderr: debug(tail => tail),
    }

    /// Whether sending the same request again can help is what this family's
    /// guests ask of a failure.
    fn transport_error(kind: HostHttpErrorKind) -> runtime::TransportError {
        use runtime::TransportError;
        match kind {
            // Sending the same request again cannot help.
            HostHttpErrorKind::InvalidRequest | HostHttpErrorKind::RequestTooLarge => {
                TransportError::InvalidRequest
            }
            // Nothing is wrong with the request; the route or the server may
            // change.
            HostHttpErrorKind::Transport
            | HostHttpErrorKind::RouteUnavailable
            | HostHttpErrorKind::RedirectFailed => TransportError::Transport,
            HostHttpErrorKind::ForbiddenOrigin
            | HostHttpErrorKind::Timeout
            | HostHttpErrorKind::ResponseTooLarge
            | HostHttpErrorKind::Cancelled
            | HostHttpErrorKind::QuotaRefused
            | HostHttpErrorKind::Capacity => services_host::transport_error(kind),
        }
    }
}

/// The payload held for this command, and requests that carry it.
impl payload::Host for Ctx {
    async fn info(&mut self) -> Option<payload::PayloadInfo> {
        let length = self.payloads.length(self.state.0?).ok()?;
        Some(payload::PayloadInfo {
            length: length as u64,
        })
    }

    async fn read(&mut self, offset: u64, length: u32) -> Vec<u8> {
        self.state
            .0
            .and_then(|payload| self.payloads.read(payload, offset, length).ok())
            .unwrap_or_default()
    }
}

impl payload::HostWithStore<Ctx> for HasSelf<Ctx> {
    async fn http(
        accessor: &Accessor<Ctx, Self>,
        head: payload::HttpHead,
        body: Vec<payload::Part>,
    ) -> Result<runtime::HttpResponse, payload::HttpError> {
        use payload::{HttpError, Part};

        let (host_services, payloads, payload) = accessor.with(|mut access| {
            let ctx = access.get();
            (ctx.host_services.clone(), ctx.payloads.clone(), ctx.state.0)
        });
        let parts = body
            .into_iter()
            .map(|part| match part {
                Part::Bytes(bytes) => Ok(GuestBodyPart::Bytes(bytes)),
                Part::Payload => payload
                    .map(GuestBodyPart::Payload)
                    .ok_or(HttpError::NoPayload),
                Part::PayloadBase64 => payload
                    .map(GuestBodyPart::PayloadBase64)
                    .ok_or(HttpError::NoPayload),
            })
            .collect::<Result<_, _>>()?;
        guest_http::dispatch_composed_http_request(
            &host_services,
            &payloads,
            ComposedHead {
                method: head.method,
                url: head.url,
                headers: head
                    .headers
                    .into_iter()
                    .map(|header| (header.name, header.value))
                    .collect(),
            },
            parts,
            HostServices::send_http,
        )
        .await
        .map(http_response)
        .map_err(|error| match error {
            ComposedHttpError::Payload(_) => HttpError::NoPayload,
            ComposedHttpError::RepeatedPayload => HttpError::RepeatedPayload,
            ComposedHttpError::PartsTooLarge { .. } => HttpError::PartsTooLarge,
            ComposedHttpError::Transport(kind) => {
                HttpError::Transport(DownloadClientFamily::transport_error(kind))
            }
        })
    }
}

pub(crate) enum DownloadClientBound {
    V1_0(contract_v1_0::DownloadClientPre<Ctx>),
    V1_1(contract_v1_1::DownloadClientPre<Ctx>),
}

pub(crate) enum DownloadClientPlugin {
    V1_0(contract_v1_0::DownloadClient),
    V1_1(contract_v1_1::DownloadClient),
}

impl ComponentFamily for DownloadClientFamily {
    const FLAVOR: ModuleFlavor = ModuleFlavor::DownloadClient;
    const DEADLINE: DeadlinePolicy = DeadlinePolicy::TrapWhenSpent;

    type Ctx = Ctx;
    type Revision = DownloadClientContractVersion;
    type Bound = DownloadClientBound;

    /// Either import is enough: a 1.1 guest that never touches one of them
    /// does not name it.
    fn revision(facts: &ComponentFacts) -> DownloadClientContractVersion {
        if facts.imports(ContractImport::RuntimeHost)
            || facts.imports(ContractImport::DownloadClientPayload)
        {
            DownloadClientContractVersion::V1_1
        } else {
            DownloadClientContractVersion::V1_0
        }
    }

    fn link(
        linker: &mut Linker<Ctx>,
        _generations: WasiGenerations,
    ) -> Result<(), ComponentLoadError> {
        services_host::add_services_to_linker(linker)?;
        services_host::add_runtime_to_linker(linker)?;
        payload::add_to_linker::<Ctx, HasSelf<Ctx>>(linker, |ctx| ctx).map_err(|error| {
            HostLoadError::Register {
                family: Self::FLAVOR,
                interface: HostInterface::Payload,
                error,
            }
        })?;
        Ok(())
    }

    fn bind(
        revision: DownloadClientContractVersion,
        component: &LinkedComponent<'_, Ctx>,
    ) -> Result<DownloadClientBound, HostLoadError> {
        match revision {
            DownloadClientContractVersion::V1_0 => component
                .bind(CONTRACT_V1_0, contract_v1_0::DownloadClientPre::new)
                .map(DownloadClientBound::V1_0),
            DownloadClientContractVersion::V1_1 => component
                .bind(CONTRACT_V1_1, contract_v1_1::DownloadClientPre::new)
                .map(DownloadClientBound::V1_1),
        }
    }
}

impl CommandFamily for DownloadClientFamily {
    const KIND: PluginHostKind = PluginHostKind::DownloadClient;

    type Plugin = DownloadClientPlugin;
    type Content = Option<Bytes>;
    type Reply = PluginCommandResponse;

    /// The store holds the torrent or NZB of the add it serves, and nothing
    /// else.
    fn store_content(payload: Option<Bytes>) -> (HeldPayloads, AddPayload) {
        let payloads = HeldPayloads::open(payload.as_ref().map_or(0, Bytes::len));
        let payload = payload.and_then(|payload| payloads.supply(payload).ok());
        (payloads, AddPayload(payload))
    }

    async fn instantiate(
        bound: &DownloadClientBound,
        store: &mut Store<Ctx>,
    ) -> wasmtime::Result<DownloadClientPlugin> {
        Ok(match bound {
            DownloadClientBound::V1_0(pre) => {
                DownloadClientPlugin::V1_0(pre.instantiate_async(store).await?)
            }
            DownloadClientBound::V1_1(pre) => {
                DownloadClientPlugin::V1_1(pre.instantiate_async(store).await?)
            }
        })
    }

    async fn call_describe(
        plugin: &DownloadClientPlugin,
        store: &mut Store<Ctx>,
    ) -> wasmtime::Result<Vec<u8>> {
        match plugin {
            DownloadClientPlugin::V1_0(plugin) => plugin.call_describe(store).await,
            DownloadClientPlugin::V1_1(plugin) => plugin.call_describe(store).await,
        }
    }

    async fn call_process(
        plugin: &DownloadClientPlugin,
        store: &mut Store<Ctx>,
        request: Cow<'_, [u8]>,
    ) -> ProcessResult {
        match plugin {
            DownloadClientPlugin::V1_0(plugin) => plugin
                .call_process(store, &request)
                .await
                .map(|reply| reply.map_err(Into::into)),
            DownloadClientPlugin::V1_1(plugin) => {
                let request = request.into_owned();
                store
                    .run_concurrent(async move |accessor| {
                        plugin.call_process(accessor, request).await
                    })
                    .await
                    .flatten()
                    .map(|reply| reply.map_err(Into::into))
            }
        }
    }

    /// A 1.0 guest would take an add without its bytes for a link.
    fn refusal(bound: &DownloadClientBound, payload: &Option<Bytes>) -> Option<RunFailure> {
        match bound {
            DownloadClientBound::V1_0(_) if payload.is_some() => Some(error::protocol_failure(
                FailureDetail::HeldPayloadNotInContract {
                    family: Self::FLAVOR,
                    contract: CONTRACT_V1_0,
                },
            )),
            DownloadClientBound::V1_0(_) | DownloadClientBound::V1_1(_) => None,
        }
    }
}

/// Compile-and-link validation for a download-client component artifact.
pub(crate) fn validate_download_client_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    family_host::validate::<DownloadClientFamily>(wasm)
}

/// Extract a descriptor through the world's `describe` export.
pub(crate) fn download_client_component_describe(
    wasm: &[u8],
) -> Result<PluginDescriptor, ComponentLoadError> {
    family_host::describe::<DownloadClientFamily>(wasm)
}

/// Instantiate the download-client component and run one command
/// request→response exchange. `payload` is the torrent or NZB of an add, for a
/// plugin that lets the host keep it.
pub(crate) async fn process_download_client_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payload: Option<Bytes>,
    invocation: DownloadClientComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    family_host::process_command::<DownloadClientFamily>(spec, request, payload, invocation).await
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::wasmtime_host::family_host::FamilyRuntime;
    use std::sync::Arc;
    use std::time::Duration;

    async fn prepare_download_client_component(
        wasm: Arc<Vec<u8>>,
        timeout: Duration,
    ) -> Result<Arc<FamilyRuntime<DownloadClientFamily>>, ComponentLoadError> {
        family_host::prepare(wasm, timeout).await
    }
    use std::assert_matches;
    use std::collections::BTreeMap;

    use scryer_plugin_sdk::PluginResult;
    use scryer_plugin_sdk::command::{
        PluginCommand, PluginCommandResult, PluginDownloadClientCommand,
        PluginDownloadClientCommandResult,
    };
    use scryer_plugin_sdk::host::{
        PluginHostRequest, PluginHostResponse, PluginStateGetRequest, PluginStateGetResponse,
        PluginStateSetRequest,
    };

    /// Guest memory layout for the hand-built fixture component below.
    const DESCRIPTOR_PTR: usize = 0;
    const OK_RESPONSE_PTR: usize = 8192;
    const FAIL_RESPONSE_PTR: usize = 12288;
    const STATE_SET_REQUEST_PTR: usize = 16384;
    const STATE_GET_REQUEST_PTR: usize = 20480;
    const EXPECTED_RESPONSE_PTR: usize = 24576;
    const DESCRIBE_RETURN_PTR: usize = 25600;
    const PROCESS_RETURN_PTR: usize = 25616;
    const HOST_RETURN_PTR: usize = 25632;

    /// The state key/value the fixture round-trips through `host-call`. This is
    /// the cookie-persistence path in miniature: the value exists only in the
    /// host's `HostServices` state map, so a guest can only produce the expected
    /// response bytes by actually reaching the service layer.
    const FIXTURE_STATE_KEY: &str = "session_cookie";
    pub(crate) const FIXTURE_STATE_VALUE: &str = "fixture-session-cookie";

    /// WAT data-string escaping: every byte as `\xx`.
    fn wat_bytes(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
    }

    fn state_set_request_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostRequest::StateSet(PluginStateSetRequest {
            key: FIXTURE_STATE_KEY.to_string(),
            value: FIXTURE_STATE_VALUE.as_bytes().to_vec(),
        }))
        .expect("fixture state-set request must encode")
    }

    fn state_get_request_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostRequest::StateGet(PluginStateGetRequest {
            key: FIXTURE_STATE_KEY.to_string(),
        }))
        .expect("fixture state-get request must encode")
    }

    fn expected_state_get_response_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostResponse::StateGet(PluginResult::Ok(
            PluginStateGetResponse {
                value: Some(FIXTURE_STATE_VALUE.as_bytes().to_vec()),
            },
        )))
        .expect("fixture state-get response must encode")
    }

    fn download_client_descriptor_json() -> String {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-download-client".to_string(),
            name: "Fixture Download Client".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: scryer_plugin_sdk::ProviderDescriptor::DownloadClient(
                scryer_plugin_sdk::DownloadClientDescriptor {
                    provider_type: "fixture-download-client".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    accepted_inputs: Vec::new(),
                    isolation_modes: Vec::new(),
                    capabilities: scryer_plugin_sdk::DownloadClientCapabilities::default(),
                },
            ),
        };
        serde_json::to_string(&descriptor).expect("fixture descriptor must serialize")
    }

    /// The document the guest returns once the state round trip verified.
    fn ok_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
                // The evidence: the guest names the value it could only have
                // read back out of the host's own state map.
                PluginResult::Ok(format!("host-call:{FIXTURE_STATE_VALUE}")),
            )),
        ))
        .expect("fixture ok response must serialize")
    }

    /// The document the guest returns when the round trip did NOT verify.
    fn fail_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
                PluginResult::Err(scryer_plugin_sdk::PluginError {
                    code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                    public_message: "shared host-call binding mismatch".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                    details: None,
                }),
            )),
        ))
        .expect("fixture fail response must serialize")
    }

    /// A minimal but real `scryer:download-client/download-client@1.0.0`
    /// component.
    ///
    /// `describe` returns a static descriptor document. `process` gates its
    /// response on facts that only a correctly wired host can make true: the
    /// request bytes arrived as JSON (first byte is `{`), and a
    /// `scryer:host/services@1.0.0` `StateGet` came back byte-for-byte equal to
    /// the postcard `PluginHostResponse` the service layer must produce for the
    /// value this family persists between invocations. When `state_set` is on
    /// the guest writes that value itself first, which is the within-invocation
    /// round trip; when it is off the guest only reads, which is how the
    /// cross-invocation persistence of a session cookie becomes observable. It
    /// answers with the ok document when the comparison holds and the failure
    /// document otherwise, so the assertion is about the shared binding, not
    /// about a trap.
    fn fixture_component_wat(
        descriptor_json: &str,
        ok_json: &str,
        fail_json: &str,
        state_set_request: &[u8],
        state_get_request: &[u8],
        expected_response: &[u8],
        state_set: bool,
    ) -> String {
        let set_call = if state_set {
            format!(
                r#"      (call $host_call
        (i32.const {set_ptr}) (i32.const {set_len}) (i32.const {host_ret}))
      (if (i32.ne (i32.load8_u (i32.const {host_ret})) (i32.const 0))
        (then (return (call $fail))))"#,
                set_ptr = STATE_SET_REQUEST_PTR,
                set_len = state_set_request.len(),
                host_ret = HOST_RETURN_PTR,
            )
        } else {
            "      ;; read-only guest: no state is written before the read-back".to_string()
        };

        format!(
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
    (memory (export "memory") 2)
    (global $bump (mut i32) (i32.const 32768))
    (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $ptr i32)
      (global.set $bump
        (i32.and (i32.add (global.get $bump) (i32.const 7)) (i32.const -8)))
      (local.set $ptr (global.get $bump))
      (global.set $bump (i32.add (global.get $bump) (local.get 3)))
      (local.get $ptr))
  )
  (core instance $libci (instantiate $libc))
  (alias core export $libci "memory" (core memory $mem))
  (alias core export $libci "cabi_realloc" (core func $realloc))

  (core func $host_call_low
    (canon lower (func $host "host-call") (memory $mem) (realloc $realloc)))

  (core module $main
    (import "libc" "memory" (memory 2))
    (import "host" "call" (func $host_call (param i32 i32 i32)))
    (data (i32.const {descriptor_ptr}) "{descriptor}")
    (data (i32.const {ok_ptr}) "{ok}")
    (data (i32.const {fail_ptr}) "{fail}")
    (data (i32.const {set_ptr}) "{set_req}")
    (data (i32.const {get_ptr}) "{get_req}")
    (data (i32.const {expected_ptr}) "{expected}")

    (func $respond (param $ptr i32) (param $len i32) (result i32)
      (i32.store8 (i32.const {process_ret}) (i32.const 0))
      (i32.store (i32.const {process_ret_ptr}) (local.get $ptr))
      (i32.store (i32.const {process_ret_len}) (local.get $len))
      (i32.const {process_ret}))

    (func $fail (result i32)
      (call $respond (i32.const {fail_ptr}) (i32.const {fail_len})))

    (func (export "describe") (result i32)
      (i32.store (i32.const {describe_ret}) (i32.const {descriptor_ptr}))
      (i32.store (i32.const {describe_ret_len}) (i32.const {descriptor_len}))
      (i32.const {describe_ret}))

    (func (export "process") (param $ptr i32) (param $len i32) (result i32)
      (local $index i32)
      (local $response i32)
      ;; The request must have crossed the boundary as JSON.
      (if (i32.eqz (local.get $len)) (then (return (call $fail))))
      (if (i32.ne (i32.load8_u (local.get $ptr)) (i32.const 123))
        (then (return (call $fail))))
      ;; Persist the client's session value, when this fixture writes at all.
{set_call}
      ;; Read it back through the same shared host-call.
      (call $host_call
        (i32.const {get_ptr}) (i32.const {get_len}) (i32.const {host_ret}))
      (if (i32.ne (i32.load8_u (i32.const {host_ret})) (i32.const 0))
        (then (return (call $fail))))
      (if (i32.ne (i32.load (i32.const {host_ret_len})) (i32.const {expected_len}))
        (then (return (call $fail))))
      (local.set $response (i32.load (i32.const {host_ret_ptr})))
      (local.set $index (i32.const 0))
      (block $compared
        (loop $compare
          (br_if $compared (i32.ge_u (local.get $index) (i32.const {expected_len})))
          (if (i32.ne
                (i32.load8_u (i32.add (local.get $response) (local.get $index)))
                (i32.load8_u (i32.add (i32.const {expected_ptr}) (local.get $index))))
            (then (return (call $fail))))
          (local.set $index (i32.add (local.get $index) (i32.const 1)))
          (br $compare)))
      (call $respond (i32.const {ok_ptr}) (i32.const {ok_len})))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "host" (instance (export "call" (func $host_call_low))))))

  (func (export "describe") (type $describe-ty)
    (canon lift (core func $maini "describe") (memory $mem) (realloc $realloc)))
  (func (export "process") (type $process-ty)
    (canon lift (core func $maini "process") (memory $mem) (realloc $realloc)))
)"#,
            descriptor_ptr = DESCRIPTOR_PTR,
            descriptor = descriptor_json.replace('"', "\\\""),
            descriptor_len = descriptor_json.len(),
            ok_ptr = OK_RESPONSE_PTR,
            ok = ok_json.replace('"', "\\\""),
            ok_len = ok_json.len(),
            fail_ptr = FAIL_RESPONSE_PTR,
            fail = fail_json.replace('"', "\\\""),
            fail_len = fail_json.len(),
            set_ptr = STATE_SET_REQUEST_PTR,
            set_req = wat_bytes(state_set_request),
            get_ptr = STATE_GET_REQUEST_PTR,
            get_req = wat_bytes(state_get_request),
            get_len = state_get_request.len(),
            expected_ptr = EXPECTED_RESPONSE_PTR,
            expected = wat_bytes(expected_response),
            expected_len = expected_response.len(),
            set_call = set_call,
            describe_ret = DESCRIBE_RETURN_PTR,
            describe_ret_len = DESCRIBE_RETURN_PTR + 4,
            process_ret = PROCESS_RETURN_PTR,
            process_ret_ptr = PROCESS_RETURN_PTR + 4,
            process_ret_len = PROCESS_RETURN_PTR + 8,
            host_ret = HOST_RETURN_PTR,
            host_ret_ptr = HOST_RETURN_PTR + 4,
            host_ret_len = HOST_RETURN_PTR + 8,
        )
    }

    /// The fixture that writes its session value and reads it straight back.
    pub(crate) fn fixture_component() -> Vec<u8> {
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            true,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    /// The fixture that only reads: it succeeds exactly when a *previous*
    /// invocation left the value in the client's host state.
    fn read_only_fixture_component() -> Vec<u8> {
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            false,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    /// A fixture built against a host response the service layer will never
    /// produce, so the guest takes its failure branch. This is what makes the
    /// round-trip assertion meaningful rather than incidental.
    fn mismatched_fixture_component() -> Vec<u8> {
        let mut expected = expected_state_get_response_bytes();
        expected.push(0xff);
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected,
            true,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    fn configured_host_services() -> HostServices {
        HostServices::with_archive_provider(
            "fixture-download-client".to_string(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(30),
            None,
            None,
        )
    }

    fn test_spec(wasm: Vec<u8>, host_services: HostServices) -> PluginInstanceSpec {
        PluginInstanceSpec {
            wasm: Arc::new(wasm),
            preopens: Vec::new(),
            timeout: Duration::from_secs(30),
            memory_max_bytes: None,
            host_services,
        }
    }

    fn test_connection_request() -> PluginCommandRequest {
        PluginCommandRequest::new(PluginCommand::DownloadClient(
            PluginDownloadClientCommand::TestConnection,
        ))
    }

    fn invocation() -> DownloadClientComponentInvocation<'static> {
        DownloadClientComponentInvocation {
            plugin_id: "fixture-download-client",
            plugin_version: "1.0.0",
            operation: "test_connection",
        }
    }

    fn test_connection_result(response: PluginCommandResponse) -> PluginResult<String> {
        let PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
            result,
        )) = response.response
        else {
            panic!("fixture must answer a test-connection command with a test-connection result");
        };
        result
    }

    #[test]
    fn a_core_module_download_client_artifact_fails_world_validation() {
        let core_module = wat::parse_str(r#"(module (memory (export "memory") 1))"#)
            .expect("core module WAT must parse");

        let error = validate_download_client_component(&core_module)
            .expect_err("a core module must not validate as a download client component");
        assert!(
            error.to_string().contains("component") || error.to_string().contains("compile"),
            "{error}"
        );
    }

    #[test]
    fn an_arbitrary_component_fails_world_validation() {
        let wasm = wat::parse_str("(component)").expect("component WAT must parse");

        let error = validate_download_client_component(&wasm)
            .expect_err("an arbitrary component must not pass download-client-world validation");
        assert!(
            error.to_string().contains("exports do not match"),
            "{error}"
        );
    }

    #[test]
    fn the_fixture_component_passes_world_validation() {
        validate_download_client_component(&fixture_component())
            .expect("the fixture must satisfy scryer:download-client/download-client@1.0.0");
    }

    /// Invocations of the same bytes share one linked binding, each still
    /// running in a fresh `Store`, while different bytes never receive it.
    #[tokio::test(flavor = "multi_thread")]
    async fn invocations_share_a_binding_only_for_the_same_module() {
        let wasm = Arc::new(fixture_component());
        let first = prepare_download_client_component(Arc::clone(&wasm), Duration::from_secs(30))
            .await
            .expect("the fixture must prepare");
        let second = prepare_download_client_component(
            Arc::new(fixture_component()),
            Duration::from_secs(30),
        )
        .await
        .expect("the same bytes must prepare again");
        let changed = prepare_download_client_component(
            Arc::new(read_only_fixture_component()),
            Duration::from_secs(30),
        )
        .await
        .expect("a changed module must prepare");

        assert!(Arc::ptr_eq(&first, &second));
        assert!(!Arc::ptr_eq(&first, &changed));
        assert!(!Arc::ptr_eq(&first.module, &changed.module));

        let spec = test_spec(fixture_component(), configured_host_services());
        for _ in 0..2 {
            let response = process_download_client_component(
                &spec,
                test_connection_request(),
                None,
                invocation(),
            )
            .await
            .expect("each invocation must complete on the shared binding");
            assert_matches!(test_connection_result(response), PluginResult::Ok(_));
        }
    }

    /// The archive world exports the same two functions and is told apart only
    /// by what it imports, so a download-client component must not silently
    /// link as an archive extractor.
    #[test]
    fn a_download_client_component_does_not_validate_as_an_archive_component() {
        let error = crate::wasmtime_host::validate_archive_component(&fixture_component())
            .expect_err("a download client component must not satisfy the archive world");
        assert_matches!(error, ComponentLoadError::Host(_));
    }

    /// The subtitle and download-client worlds import the same shared services
    /// interface and export the same two functions, so at the component-type
    /// level they are the *same* world and each validates as the other. That is
    /// not a gap: family separation is the descriptor's job — the loader picks
    /// a backing from `PluginDescriptor::provider` — and this test pins the
    /// property so a future world change does not silently start relying on
    /// structural separation that was never there.
    #[test]
    fn the_subtitle_world_is_structurally_the_same_world() {
        let subtitle = crate::wasmtime_host::subtitle_component_host::tests::fixture_component();

        validate_download_client_component(&subtitle)
            .expect("the two families share a world shape; only the descriptor tells them apart");
        crate::wasmtime_host::validate_subtitle_component(&fixture_component())
            .expect("and symmetrically");
    }

    #[test]
    fn describe_returns_the_guest_descriptor() {
        let descriptor = download_client_component_describe(&fixture_component())
            .expect("the fixture must self-describe through the world's describe export");

        assert_eq!(descriptor.id, "fixture-download-client");
        assert_matches!(
            descriptor.provider,
            scryer_plugin_sdk::ProviderDescriptor::DownloadClient(_)
        );
    }

    /// The end-to-end host path: the command envelope crosses as JSON, the
    /// shared `scryer:host/services@1.0.0` import is callable and reaches the
    /// client's own `HostServices` state, and the response deserializes into the
    /// SDK command types.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_round_trips_the_command_envelope_through_the_shared_host_call() {
        let spec = test_spec(fixture_component(), configured_host_services());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("the fixture component must complete one process exchange");

        let PluginResult::Ok(message) = test_connection_result(response) else {
            panic!("a plugin error means the shared host-call did not round-trip intact");
        };
        assert_eq!(
            message,
            format!("host-call:{FIXTURE_STATE_VALUE}"),
            "the guest must have read the persisted value back through host-call",
        );
    }

    /// The cookie-persistence contract: the state a client writes during one
    /// `process` call is still there for the next one, even though the guest
    /// instance in between was dropped. A read-only guest sees nothing before
    /// the writing guest has run and sees the value afterwards.
    #[tokio::test(flavor = "multi_thread")]
    async fn client_state_outlives_the_instance_that_stored_it() {
        let host_services = configured_host_services();
        let reader = test_spec(read_only_fixture_component(), host_services.clone());
        let writer = test_spec(fixture_component(), host_services.clone());

        let before = process_download_client_component(
            &reader,
            test_connection_request(),
            None,
            invocation(),
        )
        .await
        .expect("a read before any write must still complete the exchange");
        assert_matches!(
            test_connection_result(before),
            PluginResult::Err(_),
            "an empty state map must not look like a stored session value",
        );

        process_download_client_component(&writer, test_connection_request(), None, invocation())
            .await
            .expect("the writing fixture must complete its exchange");

        let after = process_download_client_component(
            &reader,
            test_connection_request(),
            None,
            invocation(),
        )
        .await
        .expect("the read-back invocation must complete");
        assert_matches!(
            test_connection_result(after),
            PluginResult::Ok(_),
            "state written by an earlier invocation must survive into the next one",
        );
    }

    /// A guest whose expectation of the host response is wrong takes its
    /// failure branch — proof that the success above is the round trip and not
    /// a guest that ignores the host.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_mismatched_host_response_drives_the_guest_failure_branch() {
        let spec = test_spec(mismatched_fixture_component(), configured_host_services());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("the fixture component must still complete the exchange");

        let PluginResult::Err(error) = test_connection_result(response) else {
            panic!("a mismatched host response must not produce a successful exchange");
        };
        assert!(
            error.public_message.contains("host-call binding mismatch"),
            "{}",
            error.public_message
        );
    }

    /// A host with no services configured answers in-band with `Unsupported`
    /// rather than failing the transport, so the guest sees different bytes and
    /// takes its failure branch — the capability-availability contract the WIT
    /// documents.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_disabled_host_reports_unsupported_in_band() {
        let spec = test_spec(fixture_component(), HostServices::disabled());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("a disabled host must not fail the invocation itself");

        assert_matches!(
            test_connection_result(response),
            PluginResult::Err(_),
            "an unconfigured service must not look like a stored session value",
        );
    }

    /// A `process` response that is not a `PluginCommandResponse` is a protocol
    /// failure, not a silent empty result.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_non_json_process_response_is_a_protocol_failure() {
        let wasm = wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            "not json at all",
            "not json either",
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            true,
        ))
        .expect("fixture download client component WAT must assemble");
        let spec = test_spec(wasm, configured_host_services());

        let error =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect_err("a malformed response document must fail the invocation");

        assert!(
            error.to_string().contains("PluginCommandResponse"),
            "{error}"
        );
    }
}
