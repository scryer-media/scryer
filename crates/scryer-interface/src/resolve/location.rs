use crate::context::to_gql_error;
use crate::mappers::location_destination_into_application;
use crate::types::{LocationDestinationInput, LocationRootScopeTargetInput};
use graphql_turbo::{ID, Result as GqlResult};
use scryer_application::AppError;
use scryer_application::location::classify::DestinationRequest;

/// The one destination form a start confirms.
///
/// `StartLocationOperationInput` offers two and the schema cannot say "pick
/// exactly one", so this is where that is said. Sending none, or both, is a
/// request that does not describe a plan, and it is refused before the
/// application is asked to rebuild anything.

pub(crate) enum StartLocationTarget {
    Selection {
        title_ids: Vec<String>,
        destination: DestinationRequest,
    },
    RootScope(LocationRootScopeTargetInput),
}

pub(crate) fn start_location_target(
    title_ids: Option<Vec<ID>>,
    destination: Option<LocationDestinationInput>,
    root_scope: Option<LocationRootScopeTargetInput>,
) -> GqlResult<StartLocationTarget> {
    let names_a_selection = title_ids.is_some() || destination.is_some();
    match (names_a_selection, root_scope) {
        (false, Some(target)) => Ok(StartLocationTarget::RootScope(target)),
        (true, None) => Ok(StartLocationTarget::Selection {
            // A client that predates the root-scoped variants always sends
            // both, so it lands here with exactly the request it always sent.
            title_ids: title_ids
                .unwrap_or_default()
                .into_iter()
                .map(|id| id.to_string())
                .collect(),
            destination: location_destination_into_application(destination.unwrap_or(
                LocationDestinationInput {
                    library_id: None,
                    root_id: None,
                },
            )),
        }),
        _ => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::LocationTargetInvalid,
            "name exactly one of a title selection or a root-scoped target",
        ))),
    }
}
