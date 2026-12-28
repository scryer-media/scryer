//! Host for subtitle-provider components.
//!
//! A subtitle provider needs *config, state, HTTP and host-owned archive
//! extraction*, which [`HostServices`](super::host_services::HostServices)
//! implements once. The `process` payload is the SDK's
//! [`PluginCommandRequest`]/[`PluginCommandResponse`] JSON envelope.
//!
//! # Contracts
//!
//! `scryer:subtitle/subtitle-provider@1.0.0` imports the encoded door alone.
//! `@1.1.0` lifts `process` into the canonical ABI's async form and imports the
//! typed runtime, `scryer:runtime/host@1.0.0`, beside it. A later revision adds
//! the payload imports, for content the host keeps, and leaves the exports as
//! they are, so the 1.1 binding serves it too. An installed 1.0 provider runs
//! as it did before.

use std::borrow::Cow;

use scryer_application::AppResult;
use scryer_plugin_sdk::PluginDescriptor;
use scryer_plugin_sdk::command::{PluginCommandRequest, PluginCommandResponse};
use wasmtime::Store;
use wasmtime::component::Linker;

use super::component_facts::{ComponentFacts, ContractImport};
use super::deadline::DeadlinePolicy;
use super::error::{
    ComponentLoadError, HostInterface, HostLoadError, PluginHostKind, contract_invocation_errors,
};
use super::family_host::{
    self, CommandFamily, ComponentFamily, ComponentInvocation, InstanceCtx, InstanceFamily,
    LinkedComponent, ProcessResult, family_events,
};
use super::held_payload::HeldPayloads;
use super::module_cache::ModuleFlavor;
use super::wasi::WasiGenerations;
use super::{held_payload_host, services_host};
use crate::runtime_backing::PluginInstanceSpec;

mod contract_v1_0 {
    wasmtime::component::bindgen!({
        world: "scryer:subtitle/subtitle-provider@1.0.0",
        // Two packages, two paths. The shared host package is pushed first so
        // the family package's `import scryer:host/services@1.0.0` resolves
        // against it: one canonical copy of `scryer:host`, no `deps/`
        // duplicates and no symlinks to keep in sync.
        path: ["wit/host-v1.0.0", "wit/subtitle-v1.0.0"],
        imports: { default: async },
        exports: { default: async },
    });
}

mod contract_v1_1 {
    wasmtime::component::bindgen!({
        world: "scryer:subtitle/subtitle-provider@1.1.0",
        path: ["wit/host-v1.0.0", "wit/runtime-v1.0.0", "wit/subtitle-v1.1.0"],
        imports: { default: async },
        // `describe` is a plain sync export and `process` is an `async func`;
        // this makes the former callable on the async store the shared engine
        // gives us, and leaves the latter driven through `run_concurrent`.
        exports: { default: async },
    });
}
contract_invocation_errors!(contract_v1_0, contract_v1_1);

/// Identifying context for one subtitle component invocation.
pub(crate) type SubtitleComponentInvocation<'a> = ComponentInvocation<'a>;

/// Which revision of the subtitle world an artifact is bound to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SubtitleContractVersion {
    V1_0,
    V1_1,
}

impl SubtitleContractVersion {
    const fn as_str(self) -> &'static str {
        match self {
            Self::V1_0 => "scryer:subtitle/subtitle-provider@1.0.0",
            Self::V1_1 => "scryer:subtitle/subtitle-provider@1.1.0",
        }
    }
}

pub(crate) struct SubtitleFamily;

type Ctx = InstanceCtx<SubtitleFamily>;

impl InstanceFamily for SubtitleFamily {
    type State = ();

    family_events! {
        noun: "subtitle",
        target: "scryer_plugins::subtitle",
        span: "subtitle_plugin_invoke",
        stderr: debug(tail => tail),
    }
}

pub(crate) enum SubtitleBound {
    V1_0(contract_v1_0::SubtitleProviderPre<Ctx>),
    V1_1(contract_v1_1::SubtitleProviderPre<Ctx>),
}

impl SubtitleBound {
    const fn contract_version(&self) -> SubtitleContractVersion {
        match self {
            Self::V1_0(_) => SubtitleContractVersion::V1_0,
            Self::V1_1(_) => SubtitleContractVersion::V1_1,
        }
    }
}

pub(crate) enum SubtitlePlugin {
    V1_0(contract_v1_0::SubtitleProvider),
    V1_1(contract_v1_1::SubtitleProvider),
}

impl ComponentFamily for SubtitleFamily {
    const FLAVOR: ModuleFlavor = ModuleFlavor::Subtitle;
    const DEADLINE: DeadlinePolicy = DeadlinePolicy::TrapWhenSpent;

    type Ctx = Ctx;
    type Revision = SubtitleContractVersion;
    type Bound = SubtitleBound;

    /// Any one of the later imports is enough: a guest that never touches one
    /// of them does not name it.
    fn revision(facts: &ComponentFacts) -> SubtitleContractVersion {
        if facts.imports(ContractImport::RuntimeHost)
            || facts.imports(ContractImport::HeldPayload)
            || facts.imports(ContractImport::HeldArchive)
        {
            SubtitleContractVersion::V1_1
        } else {
            SubtitleContractVersion::V1_0
        }
    }

    fn link(
        linker: &mut Linker<Ctx>,
        _generations: WasiGenerations,
    ) -> Result<(), ComponentLoadError> {
        services_host::add_services_to_linker(linker)?;
        services_host::add_runtime_to_linker(linker)?;
        held_payload_host::add_to_linker(linker).map_err(|error| HostLoadError::Register {
            family: Self::FLAVOR,
            interface: HostInterface::Payload,
            error,
        })?;
        held_payload_host::add_archive_to_linker(linker).map_err(|error| {
            HostLoadError::Register {
                family: Self::FLAVOR,
                interface: HostInterface::Archive,
                error,
            }
        })?;
        Ok(())
    }

    /// The revision the imports name is tried first. When its exports do not
    /// fit, the other one may still.
    fn bind(
        revision: SubtitleContractVersion,
        component: &LinkedComponent<'_, Ctx>,
    ) -> Result<SubtitleBound, HostLoadError> {
        component.bind_either(
            match revision {
                SubtitleContractVersion::V1_0 => false,
                SubtitleContractVersion::V1_1 => true,
            },
            (SubtitleContractVersion::V1_1.as_str(), |pre| {
                contract_v1_1::SubtitleProviderPre::new(pre).map(SubtitleBound::V1_1)
            }),
            (SubtitleContractVersion::V1_0.as_str(), |pre| {
                contract_v1_0::SubtitleProviderPre::new(pre).map(SubtitleBound::V1_0)
            }),
        )
    }
}

impl CommandFamily for SubtitleFamily {
    const KIND: PluginHostKind = PluginHostKind::Subtitle;

    type Plugin = SubtitlePlugin;
    type Content = HeldPayloads;
    type Reply = PluginCommandResponse;

    fn store_content(payloads: HeldPayloads) -> (HeldPayloads, ()) {
        (payloads, ())
    }

    async fn instantiate(
        bound: &SubtitleBound,
        store: &mut Store<Ctx>,
    ) -> wasmtime::Result<SubtitlePlugin> {
        Ok(match bound {
            SubtitleBound::V1_0(pre) => SubtitlePlugin::V1_0(pre.instantiate_async(store).await?),
            SubtitleBound::V1_1(pre) => SubtitlePlugin::V1_1(pre.instantiate_async(store).await?),
        })
    }

    async fn call_describe(
        plugin: &SubtitlePlugin,
        store: &mut Store<Ctx>,
    ) -> wasmtime::Result<Vec<u8>> {
        match plugin {
            SubtitlePlugin::V1_0(plugin) => plugin.call_describe(store).await,
            SubtitlePlugin::V1_1(plugin) => plugin.call_describe(store).await,
        }
    }

    async fn call_process(
        plugin: &SubtitlePlugin,
        store: &mut Store<Ctx>,
        request: Cow<'_, [u8]>,
    ) -> ProcessResult {
        match plugin {
            SubtitlePlugin::V1_0(plugin) => plugin
                .call_process(store, &request)
                .await
                .map(|reply| reply.map_err(Into::into)),
            SubtitlePlugin::V1_1(plugin) => {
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

    fn contract(bound: &SubtitleBound) -> Option<&'static str> {
        Some(bound.contract_version().as_str())
    }
}

/// Compile-and-link validation for a subtitle component artifact.
pub(crate) fn validate_subtitle_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    family_host::validate::<SubtitleFamily>(wasm)
}

/// Extract a descriptor through the world's `describe` export.
pub(crate) fn subtitle_component_describe(
    wasm: &[u8],
) -> Result<PluginDescriptor, ComponentLoadError> {
    family_host::describe::<SubtitleFamily>(wasm)
}

/// Instantiate the subtitle component and run one command request→response
/// exchange. `payloads` is what the guest reaches through
/// `scryer:payload/held` and `scryer:payload/archive`.
pub(crate) async fn process_subtitle_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payloads: HeldPayloads,
    invocation: SubtitleComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    family_host::process_command::<SubtitleFamily>(spec, request, payloads, invocation).await
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::wasmtime_host::engine;
    use crate::wasmtime_host::family_host::FamilyRuntime;
    use crate::wasmtime_host::host_services::HostServices;
    use std::sync::Arc;
    use std::time::Duration;

    type SubtitleComponentRuntime = FamilyRuntime<SubtitleFamily>;

    impl FamilyRuntime<SubtitleFamily> {
        fn contract_version(&self) -> SubtitleContractVersion {
            self.bound.contract_version()
        }
    }
    use std::assert_matches;
    use std::collections::BTreeMap;

    use scryer_plugin_sdk::command::{
        PluginCommand, PluginCommandResult, PluginSubtitleCommand, PluginSubtitleCommandResult,
    };
    use scryer_plugin_sdk::host::{
        PluginConfigGetRequest, PluginConfigGetResponse, PluginHostRequest, PluginHostResponse,
    };
    use scryer_plugin_sdk::{
        PluginResult, SubtitlePluginCandidate, SubtitlePluginSearchRequest,
        SubtitlePluginSearchResponse, SubtitleQueryMediaKind,
    };

    /// Guest memory layout for the hand-built fixture component below.
    const DESCRIPTOR_PTR: usize = 0;
    const OK_RESPONSE_PTR: usize = 8192;
    const FAIL_RESPONSE_PTR: usize = 16384;
    const HOST_REQUEST_PTR: usize = 24576;
    const EXPECTED_RESPONSE_PTR: usize = 24832;
    const DESCRIBE_RETURN_PTR: usize = 25600;
    const PROCESS_RETURN_PTR: usize = 25616;
    const HOST_RETURN_PTR: usize = 25632;

    /// The config key/value the fixture round-trips through `host-call`. The
    /// value only exists in the host's `HostServices` config, so a guest can
    /// only produce the expected response bytes by actually reaching the
    /// service layer.
    const FIXTURE_CONFIG_KEY: &str = "api_key";
    const FIXTURE_CONFIG_VALUE: &str = "fixture-host-call-secret";

    /// WAT data-string escaping: every byte as `\xx`.
    fn wat_bytes(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
    }

    pub(crate) fn host_request_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostRequest::ConfigGet(PluginConfigGetRequest {
            key: FIXTURE_CONFIG_KEY.to_string(),
        }))
        .expect("fixture host request must encode")
    }

    pub(crate) fn expected_host_response_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostResponse::ConfigGet(PluginResult::Ok(
            PluginConfigGetResponse {
                value: Some(FIXTURE_CONFIG_VALUE.to_string()),
            },
        )))
        .expect("fixture host response must encode")
    }

    fn subtitle_descriptor_json() -> String {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-subtitle".to_string(),
            name: "Fixture Subtitle".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: scryer_plugin_sdk::ProviderDescriptor::Subtitle(
                scryer_plugin_sdk::SubtitleDescriptor {
                    provider_type: "fixture-subtitles".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    capabilities: scryer_plugin_sdk::SubtitleCapabilities::default(),
                },
            ),
        };
        serde_json::to_string(&descriptor).expect("fixture descriptor must serialize")
    }

    /// The document the guest returns once the host-call round trip verified.
    fn ok_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(PluginCommandResult::Subtitle(
            PluginSubtitleCommandResult::Search(PluginResult::Ok(SubtitlePluginSearchResponse {
                results: vec![SubtitlePluginCandidate {
                    // The evidence: the guest names the value it could only
                    // have learned by calling the host.
                    provider_file_id: format!("host-call:{FIXTURE_CONFIG_VALUE}"),
                    language: "eng".to_string(),
                    release_info: None,
                    hearing_impaired: false,
                    forced: false,
                    ai_translated: false,
                    machine_translated: false,
                    uploader: None,
                    download_count: None,
                    match_hints: Vec::new(),
                }],
            })),
        )))
        .expect("fixture ok response must serialize")
    }

    /// The document the guest returns when the round trip did NOT verify.
    fn fail_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(PluginCommandResult::Subtitle(
            PluginSubtitleCommandResult::Search(PluginResult::Err(
                scryer_plugin_sdk::PluginError {
                    code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                    public_message: "shared host-call binding mismatch".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                    details: None,
                },
            )),
        )))
        .expect("fixture fail response must serialize")
    }

    /// A minimal but real `scryer:subtitle/subtitle-provider@1.0.0` component.
    ///
    /// `describe` returns a static descriptor document. `process` gates its
    /// response on two facts that only a correctly wired host can make true:
    /// the request bytes arrived as JSON (first byte is `{`), and one
    /// `scryer:host/services@1.0.0` `host-call` carrying a postcard
    /// `PluginHostRequest::ConfigGet` came back byte-for-byte equal to the
    /// postcard `PluginHostResponse` the service layer must produce for this
    /// plugin's configured value. It answers with the ok document when both
    /// hold and the failure document otherwise, so the assertion is about the
    /// shared binding, not about a trap.
    pub(crate) fn fixture_component_wat(
        descriptor_json: &str,
        ok_json: &str,
        fail_json: &str,
        host_request: &[u8],
        expected_response: &[u8],
    ) -> String {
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
    (data (i32.const {host_req_ptr}) "{host_req}")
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
      ;; One shared host-call round trip.
      (call $host_call
        (i32.const {host_req_ptr}) (i32.const {host_req_len}) (i32.const {host_ret}))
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
            host_req_ptr = HOST_REQUEST_PTR,
            host_req = wat_bytes(host_request),
            host_req_len = host_request.len(),
            expected_ptr = EXPECTED_RESPONSE_PTR,
            expected = wat_bytes(expected_response),
            expected_len = expected_response.len(),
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

    /// Guest memory layout for the 1.1 fixture component below.
    const V1_1_DESCRIPTOR_PTR: usize = 0;
    const V1_1_OK_RESPONSE_PTR: usize = 8192;
    const V1_1_FAIL_RESPONSE_PTR: usize = 16384;
    const V1_1_METHOD_PTR: usize = 24576;
    const V1_1_URL_PTR: usize = 24608;
    const V1_1_STATE_KEY_PTR: usize = 24704;
    const V1_1_STATE_VALUE_PTR: usize = 24736;
    /// A 32-byte, 4-aligned `http-request` record.
    const V1_1_HTTP_ARGS_PTR: usize = 24768;
    /// A 24-byte, 4-aligned `result<http-response, transport-error>`.
    const V1_1_HTTP_RESULT_PTR: usize = 24832;
    const V1_1_DESCRIBE_RETURN_PTR: usize = 25600;

    /// The host the 1.1 fixture asks for. It is deliberately absent from the
    /// fixture's allowed hosts, so the typed `http` import must come back as an
    /// error rather than reaching the network from a unit test.
    const V1_1_FIXTURE_URL: &str = "https://fixture.invalid/subtitles";
    const V1_1_STATE_KEY: &str = "cursor";
    const V1_1_STATE_VALUE: &str = "1";

    /// The 1.1 world's `transport-error` discriminants, in declaration order.
    pub(crate) const V1_1_FORBIDDEN_ORIGIN: u8 = 1;

    fn subtitle_descriptor_json_v1_1() -> String {
        subtitle_descriptor_json().replace("fixture-subtitle", "fixture-subtitle-1-1")
    }

    /// The document the 1.1 guest returns once every runtime-host observation
    /// held.
    fn ok_response_json_v1_1() -> String {
        serde_json::to_string(&PluginCommandResponse::new(PluginCommandResult::Subtitle(
            PluginSubtitleCommandResult::Search(PluginResult::Ok(SubtitlePluginSearchResponse {
                results: vec![SubtitlePluginCandidate {
                    provider_file_id: "runtime-host:forbidden+cas".to_string(),
                    language: "eng".to_string(),
                    release_info: None,
                    hearing_impaired: false,
                    forced: false,
                    ai_translated: false,
                    machine_translated: false,
                    uploader: None,
                    download_count: None,
                    match_hints: Vec::new(),
                }],
            })),
        )))
        .expect("fixture ok response must serialize")
    }

    fn fail_response_json_v1_1() -> String {
        serde_json::to_string(&PluginCommandResponse::new(PluginCommandResult::Subtitle(
            PluginSubtitleCommandResult::Search(PluginResult::Err(
                scryer_plugin_sdk::PluginError {
                    code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                    public_message: "runtime host binding mismatch".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                    details: None,
                },
            )),
        )))
        .expect("fixture fail response must serialize")
    }

    /// A minimal but real `scryer:subtitle/subtitle-provider@1.1.0` component.
    ///
    /// This is the async half of the contract exercised end to end without a
    /// guest toolchain in the loop. `process` is `canon lift ... async` with a
    /// callback, which is the shape wit-bindgen emits, so the export really is
    /// driven through the store's concurrent scheduler rather than called
    /// straight through.
    ///
    /// The guest gates its answer on three facts a mis-wired host cannot make
    /// true at once:
    ///
    /// 1. the command envelope arrived as JSON (first byte `{`);
    /// 2. two `state-cas` calls against the *same* key both from `none`: the
    ///    first must win and the second must lose. Get-then-set would let both
    ///    win, so this is the atomicity assertion, not a smoke test;
    /// 3. one typed `http` call to a host outside the plugin's allowed hosts
    ///    comes back `err(forbidden-origin)` — proof the typed import is
    ///    projected onto the same policy layer the encoded door uses, rather
    ///    than onto a second HTTP client.
    ///
    /// The `http` import is `canon lower ... async`, so the call really does
    /// suspend the guest task: the fixture stores the returned subtask in a
    /// waitable set, returns the `WAIT` callback code, and finishes inside its
    /// callback. A host that answered `http` synchronously would take the
    /// early-return branch instead and still pass, which is intended — the
    /// fixture asserts the answer, not the scheduling path.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fixture_component_v1_1_wat(
        descriptor_json: &str,
        ok_json: &str,
        fail_json: &str,
        expected_transport_error: u8,
    ) -> String {
        format!(
            r#"(component
  (import "scryer:runtime/host@1.0.0" (instance $rt
    ;; Every type an imported instance type mentions has to be spelled out with
    ;; its own index, including the anonymous `list` and `option` types: an
    ;; inline `(list 1)` inside a record silently claims the next type index and
    ;; shifts every `(type (eq N))` after it, which is how you end up exporting
    ;; `list<header>` under the name `http-request`.
    ;;  0 header
    (type (record (field "name" string) (field "value" string)))
    ;;  1 exported alias for `header`
    (export "header" (type (eq 0)))
    ;;  2 list<header>
    (type (list 1))
    ;;  3 list<u8>
    (type (list u8))
    ;;  4 http-request
    (type (record
      (field "method" string)
      (field "url" string)
      (field "headers" 2)
      (field "body" 3)))
    ;;  5 exported alias for `http-request`
    (export "http-request" (type (eq 4)))
    ;;  6 http-response
    (type (record
      (field "status" u16)
      (field "headers" 2)
      (field "body" 3)))
    ;;  7 exported alias for `http-response`
    (export "http-response" (type (eq 6)))
    ;;  8 transport-error
    (type (enum "invalid-request" "forbidden-origin" "timeout" "cancelled"
                "response-too-large" "capacity" "transport"))
    ;;  9 exported alias for `transport-error`
    (export "transport-error" (type (eq 8)))
    ;; 10 result<http-response, transport-error>
    (type (result 7 (error 9)))
    ;; 11 option<list<u8>>
    (type (option 3))
    (export "http" (func async (param "request" 5) (result 10)))
    (export "state-cas" (func
      (param "key" string)
      (param "expected" 11)
      (param "replacement" 11)
      (result bool)))
  ))

  (type $ie (enum "failed" "cancelled" "invalid-response"))
  (export $ieX "invocation-error" (type $ie))
  (type $describe-ty (func (result (list u8))))
  (type $process-ty (func async (param "request" (list u8))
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

  (core func $http_low
    (canon lower (func $rt "http") async (memory $mem) (realloc $realloc)))
  (core func $cas_low
    (canon lower (func $rt "state-cas") (memory $mem) (realloc $realloc)))
  (core func $task_return
    (canon task.return (result (result (list u8) (error $ieX))) (memory $mem)))
  (core func $wsn (canon waitable-set.new))
  (core func $wsd (canon waitable-set.drop))
  (core func $wj (canon waitable.join))
  (core func $sd (canon subtask.drop))

  (core module $main
    (import "libc" "memory" (memory 2))
    (import "host" "http" (func $http (param i32 i32) (result i32)))
    (import "host" "cas" (func $cas
      (param i32 i32 i32 i32 i32 i32 i32 i32) (result i32)))
    (import "host" "return" (func $ret (param i32 i32 i32)))
    (import "host" "wsn" (func $wsn (result i32)))
    (import "host" "wsd" (func $wsd (param i32)))
    (import "host" "wj" (func $wj (param i32 i32)))
    (import "host" "sd" (func $sd (param i32)))

    (data (i32.const {descriptor_ptr}) "{descriptor}")
    (data (i32.const {ok_ptr}) "{ok}")
    (data (i32.const {fail_ptr}) "{fail}")
    (data (i32.const {method_ptr}) "GET")
    (data (i32.const {url_ptr}) "{url}")
    (data (i32.const {key_ptr}) "{key}")
    (data (i32.const {value_ptr}) "{value}")

    (global $ok (mut i32) (i32.const 1))
    (global $set (mut i32) (i32.const 0))

    (func (export "describe") (result i32)
      (i32.store (i32.const {describe_ret}) (i32.const {descriptor_ptr}))
      (i32.store (i32.const {describe_ret_len}) (i32.const {descriptor_len}))
      (i32.const {describe_ret}))

    (func $finish
      (if (global.get $ok)
        (then (call $ret (i32.const 0) (i32.const {ok_ptr}) (i32.const {ok_len})))
        (else (call $ret (i32.const 0) (i32.const {fail_ptr}) (i32.const {fail_len})))))

    ;; The typed http answer must be err(<expected transport-error>).
    (func $check_http
      (if (i32.ne (i32.load8_u (i32.const {http_result_ptr})) (i32.const 1))
        (then (global.set $ok (i32.const 0))))
      (if (i32.ne (i32.load8_u (i32.const {http_error_ptr}))
                  (i32.const {expected_transport_error}))
        (then (global.set $ok (i32.const 0)))))

    (func (export "process") (param $ptr i32) (param $len i32) (result i32)
      (local $status i32)
      (local $subtask i32)
      (if (i32.eqz (local.get $len))
        (then (global.set $ok (i32.const 0)))
        (else (if (i32.ne (i32.load8_u (local.get $ptr)) (i32.const 123))
          (then (global.set $ok (i32.const 0))))))
      ;; A compare-and-swap from absent must win exactly once.
      (if (i32.ne
            (call $cas (i32.const {key_ptr}) (i32.const {key_len})
              (i32.const 0) (i32.const 0) (i32.const 0)
              (i32.const 1) (i32.const {value_ptr}) (i32.const {value_len}))
            (i32.const 1))
        (then (global.set $ok (i32.const 0))))
      (if (i32.ne
            (call $cas (i32.const {key_ptr}) (i32.const {key_len})
              (i32.const 0) (i32.const 0) (i32.const 0)
              (i32.const 1) (i32.const {value_ptr}) (i32.const {value_len}))
            (i32.const 0))
        (then (global.set $ok (i32.const 0))))
      ;; One typed http request, lowered async.
      (i32.store (i32.const {http_args_ptr}) (i32.const {method_ptr}))
      (i32.store (i32.const {http_args_method_len}) (i32.const 3))
      (i32.store (i32.const {http_args_url_ptr}) (i32.const {url_ptr}))
      (i32.store (i32.const {http_args_url_len}) (i32.const {url_len}))
      (i32.store (i32.const {http_args_headers_ptr}) (i32.const 0))
      (i32.store (i32.const {http_args_headers_len}) (i32.const 0))
      (i32.store (i32.const {http_args_body_ptr}) (i32.const 0))
      (i32.store (i32.const {http_args_body_len}) (i32.const 0))
      (local.set $status
        (call $http (i32.const {http_args_ptr}) (i32.const {http_result_ptr})))
      ;; status 2 is `returned`: the host answered without suspending us.
      (if (i32.eq (i32.and (local.get $status) (i32.const 15)) (i32.const 2))
        (then
          (call $check_http)
          (call $finish)
          (return (i32.const 0))))
      (local.set $subtask (i32.shr_u (local.get $status) (i32.const 4)))
      (global.set $set (call $wsn))
      (call $wj (local.get $subtask) (global.get $set))
      ;; callback code 2 is `wait`, packed with the waitable set to wait on.
      (i32.or (i32.const 2) (i32.shl (global.get $set) (i32.const 4))))

    (func (export "callback") (param $event i32) (param $waitable i32)
      (param $code i32) (result i32)
      (call $sd (local.get $waitable))
      (call $wsd (global.get $set))
      (call $check_http)
      (call $finish)
      ;; callback code 0 is `exit`.
      (i32.const 0))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "host" (instance
      (export "http" (func $http_low))
      (export "cas" (func $cas_low))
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
            descriptor_ptr = V1_1_DESCRIPTOR_PTR,
            descriptor = descriptor_json.replace('"', "\\\""),
            descriptor_len = descriptor_json.len(),
            ok_ptr = V1_1_OK_RESPONSE_PTR,
            ok = ok_json.replace('"', "\\\""),
            ok_len = ok_json.len(),
            fail_ptr = V1_1_FAIL_RESPONSE_PTR,
            fail = fail_json.replace('"', "\\\""),
            fail_len = fail_json.len(),
            method_ptr = V1_1_METHOD_PTR,
            url_ptr = V1_1_URL_PTR,
            url = V1_1_FIXTURE_URL,
            url_len = V1_1_FIXTURE_URL.len(),
            key_ptr = V1_1_STATE_KEY_PTR,
            key = V1_1_STATE_KEY,
            key_len = V1_1_STATE_KEY.len(),
            value_ptr = V1_1_STATE_VALUE_PTR,
            value = V1_1_STATE_VALUE,
            value_len = V1_1_STATE_VALUE.len(),
            http_args_ptr = V1_1_HTTP_ARGS_PTR,
            http_args_method_len = V1_1_HTTP_ARGS_PTR + 4,
            http_args_url_ptr = V1_1_HTTP_ARGS_PTR + 8,
            http_args_url_len = V1_1_HTTP_ARGS_PTR + 12,
            http_args_headers_ptr = V1_1_HTTP_ARGS_PTR + 16,
            http_args_headers_len = V1_1_HTTP_ARGS_PTR + 20,
            http_args_body_ptr = V1_1_HTTP_ARGS_PTR + 24,
            http_args_body_len = V1_1_HTTP_ARGS_PTR + 28,
            http_result_ptr = V1_1_HTTP_RESULT_PTR,
            http_error_ptr = V1_1_HTTP_RESULT_PTR + 4,
            describe_ret = V1_1_DESCRIBE_RETURN_PTR,
            describe_ret_len = V1_1_DESCRIBE_RETURN_PTR + 4,
        )
    }

    pub(crate) fn fixture_component_v1_1() -> Vec<u8> {
        wat::parse_str(fixture_component_v1_1_wat(
            &subtitle_descriptor_json_v1_1(),
            &ok_response_json_v1_1(),
            &fail_response_json_v1_1(),
            V1_1_FORBIDDEN_ORIGIN,
        ))
        .expect("fixture subtitle 1.1 component WAT must assemble")
    }

    pub(crate) fn fixture_component() -> Vec<u8> {
        wat::parse_str(fixture_component_wat(
            &subtitle_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &host_request_bytes(),
            &expected_host_response_bytes(),
        ))
        .expect("fixture subtitle component WAT must assemble")
    }

    /// A fixture built against a host response the service layer will never
    /// produce, so the guest takes its failure branch. This is what makes the
    /// round-trip assertion meaningful rather than incidental.
    fn mismatched_fixture_component() -> Vec<u8> {
        let mut expected = expected_host_response_bytes();
        expected.push(0xff);
        wat::parse_str(fixture_component_wat(
            &subtitle_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &host_request_bytes(),
            &expected,
        ))
        .expect("fixture subtitle component WAT must assemble")
    }

    pub(crate) fn configured_host_services() -> HostServices {
        let mut config = BTreeMap::new();
        config.insert(
            FIXTURE_CONFIG_KEY.to_string(),
            FIXTURE_CONFIG_VALUE.to_string(),
        );
        HostServices::with_archive_provider(
            "fixture-subtitle".to_string(),
            config,
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(30),
            None,
            None,
        )
    }

    pub(crate) fn test_spec(wasm: Vec<u8>, host_services: HostServices) -> PluginInstanceSpec {
        PluginInstanceSpec {
            wasm: Arc::new(wasm),
            preopens: Vec::new(),
            timeout: Duration::from_secs(30),
            memory_max_bytes: None,
            host_services,
        }
    }

    pub(crate) fn search_command_request() -> PluginCommandRequest {
        PluginCommandRequest::new(PluginCommand::Subtitle(PluginSubtitleCommand::Search(
            SubtitlePluginSearchRequest {
                media_kind: SubtitleQueryMediaKind::Movie,
                facet: None,
                file_hash: None,
                imdb_id: None,
                series_imdb_id: None,
                title: "Fixture Movie".to_string(),
                title_aliases: Vec::new(),
                title_candidates: Vec::new(),
                year: Some(2026),
                season: None,
                episode: None,
                absolute_episode: None,
                community_entry: None,
                external_ids: Default::default(),
                languages: vec!["eng".to_string()],
                release_group: None,
                source: None,
                video_codec: None,
                audio_codec: None,
                resolution: None,
                hearing_impaired: None,
                include_ai_translated: false,
                include_machine_translated: false,
            },
        )))
    }

    fn invocation() -> SubtitleComponentInvocation<'static> {
        SubtitleComponentInvocation {
            plugin_id: "fixture-subtitle",
            plugin_version: "1.0.0",
            operation: "Search",
        }
    }

    fn search_result(
        response: PluginCommandResponse,
    ) -> PluginResult<SubtitlePluginSearchResponse> {
        let PluginCommandResult::Subtitle(PluginSubtitleCommandResult::Search(result)) =
            response.response
        else {
            panic!("fixture must answer a search command with a search result");
        };
        result
    }

    #[test]
    fn a_core_module_subtitle_artifact_fails_world_validation() {
        let core_module = wat::parse_str(r#"(module (memory (export "memory") 1))"#)
            .expect("core module WAT must parse");

        let error = validate_subtitle_component(&core_module)
            .expect_err("a core module must not validate as a subtitle component");
        assert!(
            error.to_string().contains("component") || error.to_string().contains("compile"),
            "{error}"
        );
    }

    #[test]
    fn an_arbitrary_component_fails_world_validation() {
        let wasm = wat::parse_str("(component)").expect("component WAT must parse");

        let error = validate_subtitle_component(&wasm)
            .expect_err("an arbitrary component must not pass subtitle-world validation");
        // The dual-contract loader reports both attempts, so the message names
        // each world it tried and why the component did not fit it.
        assert!(
            error
                .to_string()
                .contains("scryer:subtitle/subtitle-provider@1.1.0")
                && error.to_string().contains("@1.0.0")
                && error.to_string().contains("describe"),
            "{error}"
        );
    }

    #[test]
    fn the_1_1_fixture_component_passes_world_validation() {
        validate_subtitle_component(&fixture_component_v1_1())
            .expect("the 1.1 fixture must satisfy scryer:subtitle/subtitle-provider@1.1.0");
    }

    /// The host must tell the two revisions apart on the artifact alone: the
    /// same linker serves both, and the newer contract is tried first.
    #[test]
    fn each_fixture_binds_to_its_own_contract() {
        let v1_0 =
            SubtitleComponentRuntime::new(engine::shared_async_engine(), &fixture_component())
                .expect("the 1.0 fixture must bind");
        assert_eq!(v1_0.contract_version(), SubtitleContractVersion::V1_0);

        let v1_1 =
            SubtitleComponentRuntime::new(engine::shared_async_engine(), &fixture_component_v1_1())
                .expect("the 1.1 fixture must bind");
        assert_eq!(v1_1.contract_version(), SubtitleContractVersion::V1_1);

        // 1.2 adds an import to 1.1 and binds through the same exports.
        let descriptor = serde_json::from_str(&subtitle_descriptor_json()).expect("a descriptor");
        let v1_2 = crate::held_guest_tests::guest(
            crate::held_guest_tests::GuestWorld::Subtitle,
            &descriptor,
            &[crate::held_guest_tests::HeldStep::Create],
            crate::held_guest_tests::GuestReply::whole("{}"),
            "{}",
        );
        let v1_2 = SubtitleComponentRuntime::new(engine::shared_async_engine(), &v1_2)
            .expect("a guest of the held payloads must bind");
        assert_eq!(v1_2.contract_version(), SubtitleContractVersion::V1_1);
    }

    #[test]
    fn describe_returns_the_guest_descriptor_on_contract_1_1() {
        let descriptor = subtitle_component_describe(&fixture_component_v1_1())
            .expect("the 1.1 fixture must self-describe through the world's describe export");

        assert_eq!(descriptor.id, "fixture-subtitle-1-1");
    }

    /// The 1.1 end-to-end path: an async `process` export driven through the
    /// store's concurrent scheduler, a typed `http` import that lands on the
    /// same allowed-hosts policy the encoded door enforces, and a `state-cas`
    /// that is genuinely atomic against the plugin's own state map.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_drives_the_async_export_and_the_typed_runtime_imports() {
        let spec = test_spec(fixture_component_v1_1(), configured_host_services());

        let response = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect("the 1.1 fixture component must complete one process exchange");

        let PluginResult::Ok(search) = search_result(response) else {
            panic!(
                "a plugin error means a typed runtime import did not behave as the world promises",
            );
        };
        assert_eq!(search.results.len(), 1);
        assert_eq!(
            search.results[0].provider_file_id,
            "runtime-host:forbidden+cas"
        );
    }

    /// The negative half of the assertion above: a guest that expects the wrong
    /// `transport-error` takes its failure branch, so the success is about the
    /// projection onto the policy layer and not about `http` merely returning.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_typed_http_answer_the_guest_did_not_expect_drives_the_failure_branch() {
        let wasm = wat::parse_str(fixture_component_v1_1_wat(
            &subtitle_descriptor_json_v1_1(),
            &ok_response_json_v1_1(),
            &fail_response_json_v1_1(),
            // `timeout`, which this request cannot produce.
            2,
        ))
        .expect("fixture subtitle 1.1 component WAT must assemble");
        let spec = test_spec(wasm, configured_host_services());

        let response = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect("the 1.1 fixture component must still complete the exchange");

        let PluginResult::Err(error) = search_result(response) else {
            panic!("a mismatched transport error must not produce a successful search");
        };
        assert!(
            error
                .public_message
                .contains("runtime host binding mismatch"),
            "{}",
            error.public_message
        );
    }

    #[test]
    fn the_fixture_component_passes_world_validation() {
        validate_subtitle_component(&fixture_component())
            .expect("the fixture must satisfy scryer:subtitle/subtitle-provider@1.0.0");
    }

    /// The archive world and the subtitle world export the same two functions
    /// and are told apart only by what they import, so a subtitle component
    /// must not silently link as an archive extractor.
    #[test]
    fn a_subtitle_component_does_not_validate_as_an_archive_component() {
        let error = crate::wasmtime_host::validate_archive_component(&fixture_component())
            .expect_err("a subtitle component must not satisfy the archive world");
        assert_matches!(error, ComponentLoadError::Host(_));
    }

    #[test]
    fn describe_returns_the_guest_descriptor() {
        let descriptor = subtitle_component_describe(&fixture_component())
            .expect("the fixture must self-describe through the world's describe export");

        assert_eq!(descriptor.id, "fixture-subtitle");
        assert_matches!(
            descriptor.provider,
            scryer_plugin_sdk::ProviderDescriptor::Subtitle(_)
        );
    }

    /// The end-to-end host path: the command envelope crosses as JSON, the
    /// shared `scryer:host/services@1.0.0` import is callable and reaches the
    /// plugin's own `HostServices` config, and the response deserializes into
    /// the SDK command types.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_round_trips_the_command_envelope_through_the_shared_host_call() {
        let spec = test_spec(fixture_component(), configured_host_services());

        let response = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect("the fixture component must complete one process exchange");

        let PluginResult::Ok(search) = search_result(response) else {
            panic!("a plugin error means the shared host-call did not round-trip intact");
        };
        assert_eq!(search.results.len(), 1);
        assert_eq!(
            search.results[0].provider_file_id,
            format!("host-call:{FIXTURE_CONFIG_VALUE}"),
            "the guest must have learned the configured value through host-call",
        );
    }

    /// A guest whose expectation of the host response is wrong takes its
    /// failure branch — proof that the success above is the round trip and not
    /// a guest that ignores the host.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_mismatched_host_response_drives_the_guest_failure_branch() {
        let spec = test_spec(mismatched_fixture_component(), configured_host_services());

        let response = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect("the fixture component must still complete the exchange");

        let PluginResult::Err(error) = search_result(response) else {
            panic!("a mismatched host response must not produce a successful search");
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

        let response = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect("a disabled host must not fail the invocation itself");

        assert_matches!(
            search_result(response),
            PluginResult::Err(_),
            "an unconfigured service must not look like a successful lookup",
        );
    }

    /// A `process` response that is not a `PluginCommandResponse` is a protocol
    /// failure, not a silent empty result.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_non_json_process_response_is_a_protocol_failure() {
        let wasm = wat::parse_str(fixture_component_wat(
            &subtitle_descriptor_json(),
            "not json at all",
            "not json either",
            &host_request_bytes(),
            &expected_host_response_bytes(),
        ))
        .expect("fixture subtitle component WAT must assemble");
        let spec = test_spec(wasm, configured_host_services());

        let error = process_subtitle_component(
            &spec,
            search_command_request(),
            HeldPayloads::default(),
            invocation(),
        )
        .await
        .expect_err("a malformed response document must fail the invocation");

        assert!(
            error.to_string().contains("PluginCommandResponse"),
            "{error}"
        );
    }
}
