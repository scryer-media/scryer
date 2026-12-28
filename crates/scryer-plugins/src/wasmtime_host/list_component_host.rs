//! Host for list-provider components.
//!
//! A list provider imports the shared encoded door
//! (`scryer:host/services@1.0.0`) and the typed, family-neutral runtime
//! (`scryer:runtime/host@1.0.0`), and exports a synchronous `describe` plus an
//! `async` `process`. Revision 1.1 adds the `scryer:payload/held` import and
//! keeps the exports, so one binding serves both.
//!
//! Instance-per-request: one `process` call per invocation, then the whole
//! `Store` is dropped, which is also what keeps a member credential carried in
//! a request from outliving the call that needed it.

use std::borrow::Cow;

use scryer_application::AppResult;
use scryer_plugin_sdk::PluginDescriptor;
use scryer_plugin_sdk::command::{PluginCommandRequest, PluginCommandResponse};
use wasmtime::Store;
use wasmtime::component::Linker;

use super::component_facts::ComponentFacts;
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

mod contract {
    wasmtime::component::bindgen!({
        world: "scryer:lists/list-provider@1.0.0",
        // Same layout rule as every family world: one canonical copy of each
        // shared package, pushed before the family package that imports it.
        path: ["wit/host-v1.0.0", "wit/runtime-v1.0.0", "wit/list-v1.0.0"],
        imports: { default: async },
        exports: { default: async },
    });
}
contract_invocation_errors!(contract);

/// Identifying context for one list component invocation.
pub(crate) type ListComponentInvocation<'a> = ComponentInvocation<'a>;

pub(crate) struct ListFamily;

impl InstanceFamily for ListFamily {
    type State = ();

    family_events! {
        noun: "list",
        target: "scryer_plugins::list",
        span: "list_plugin_invoke",
        // Guest stderr can echo request material, so it only ever reaches trace.
        stderr: trace(tail => tail),
    }
}

impl ComponentFamily for ListFamily {
    const FLAVOR: ModuleFlavor = ModuleFlavor::ListProvider;
    const DEADLINE: DeadlinePolicy = DeadlinePolicy::TrapWhenSpent;

    type Ctx = InstanceCtx<Self>;
    type Revision = ();
    type Bound = contract::ListProviderPre<InstanceCtx<Self>>;

    fn revision(_facts: &ComponentFacts) {}

    fn link(
        linker: &mut Linker<InstanceCtx<Self>>,
        _generations: WasiGenerations,
    ) -> Result<(), ComponentLoadError> {
        services_host::add_services_to_linker(linker)?;
        services_host::add_runtime_to_linker(linker)?;
        held_payload_host::add_to_linker(linker).map_err(|error| HostLoadError::Register {
            family: Self::FLAVOR,
            interface: HostInterface::Payload,
            error,
        })?;
        Ok(())
    }

    fn bind(
        (): (),
        component: &LinkedComponent<'_, InstanceCtx<Self>>,
    ) -> Result<Self::Bound, HostLoadError> {
        contract::ListProviderPre::new(component.instantiate_pre()?).map_err(|error| {
            HostLoadError::ExportsOfSharedBinding {
                family: Self::FLAVOR,
                contracts: "scryer:lists/list-provider@1.0.0 and @1.1.0",
                error,
            }
        })
    }
}

impl CommandFamily for ListFamily {
    const KIND: PluginHostKind = PluginHostKind::List;

    type Plugin = contract::ListProvider;
    type Content = HeldPayloads;
    type Reply = PluginCommandResponse;

    fn store_content(payloads: HeldPayloads) -> (HeldPayloads, ()) {
        (payloads, ())
    }

    async fn instantiate(
        bound: &Self::Bound,
        store: &mut Store<InstanceCtx<Self>>,
    ) -> wasmtime::Result<Self::Plugin> {
        bound.instantiate_async(store).await
    }

    async fn call_describe(
        plugin: &Self::Plugin,
        store: &mut Store<InstanceCtx<Self>>,
    ) -> wasmtime::Result<Vec<u8>> {
        plugin.call_describe(store).await
    }

    async fn call_process(
        plugin: &Self::Plugin,
        store: &mut Store<InstanceCtx<Self>>,
        request: Cow<'_, [u8]>,
    ) -> ProcessResult {
        let request = request.into_owned();
        store
            .run_concurrent(async move |accessor| plugin.call_process(accessor, request).await)
            .await
            .flatten()
            .map(|reply| reply.map_err(Into::into))
    }
}

/// Compile-and-link validation for a list component artifact.
pub(crate) fn validate_list_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    family_host::validate::<ListFamily>(wasm)
}

/// Extract a descriptor through the world's `describe` export.
pub(crate) fn list_component_describe(wasm: &[u8]) -> Result<PluginDescriptor, ComponentLoadError> {
    family_host::describe::<ListFamily>(wasm)
}

/// Instantiate the list component and run one command request→response
/// exchange. `payloads` is what the guest reaches through
/// `scryer:payload/held`.
pub(crate) async fn process_list_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payloads: HeldPayloads,
    invocation: ListComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    family_host::process_command::<ListFamily>(spec, request, payloads, invocation).await
}

#[cfg(test)]
pub(crate) mod tests;
