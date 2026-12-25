use crate::context::*;
use crate::metrics_extension::GraphqlMetricsExtension;
use async_graphql::SchemaError;
use scryer_application::{AppUseCase, application_upgrade::InstallationAssessment};
use scryer_interface_core::{ApiContext, AuthRuntimeStateHandle, LogBuffer, RestoreContext};

/// Every `build_schema*` returns the schema, or what is wrong with its
/// definition, which is the same for every instance of one build.
pub fn build_schema(
    app: AppUseCase,
    auth_runtime: AuthRuntimeStateHandle,
) -> Result<ApiSchema, SchemaError> {
    build_schema_with_log_buffer_and_restore(app, auth_runtime, None, None)
}

pub fn build_schema_with_log_buffer(
    app: AppUseCase,
    auth_runtime: AuthRuntimeStateHandle,
    log_buffer: Option<LogBuffer>,
) -> Result<ApiSchema, SchemaError> {
    build_schema_with_log_buffer_and_restore(app, auth_runtime, log_buffer, None)
}

pub fn build_schema_with_log_buffer_and_restore(
    app: AppUseCase,
    auth_runtime: AuthRuntimeStateHandle,
    log_buffer: Option<LogBuffer>,
    restore: Option<RestoreContext>,
) -> Result<ApiSchema, SchemaError> {
    build_schema_with_log_buffer_and_restore_and_application_upgrade(
        app,
        auth_runtime,
        log_buffer,
        restore,
        InstallationAssessment::default(),
    )
}

pub fn build_schema_with_log_buffer_and_restore_and_application_upgrade(
    app: AppUseCase,
    auth_runtime: AuthRuntimeStateHandle,
    log_buffer: Option<LogBuffer>,
    restore: Option<RestoreContext>,
    application_upgrade_assessment: InstallationAssessment,
) -> Result<ApiSchema, SchemaError> {
    // Access changes made anywhere close the affected users' live
    // connections on this schema's runtime.
    app.set_connection_revoker(std::sync::Arc::new(auth_runtime.clone()));
    let mut builder = schema_builder()
        // Per-operation serving metrics; a no-op unless a recorder is installed.
        .extension(GraphqlMetricsExtension)
        .data(ApiContext {
            app,
            auth_runtime,
            restore,
            application_upgrade_assessment,
        })
        .data(scryer_interface_core::toast_history::ToastHistoryStore::new());
    if let Some(buf) = log_buffer {
        builder = builder.data(buf);
    }
    builder.finish()
}
