use graphql_turbo::Result as GqlResult;
use scryer_interface_core::to_gql_error;

/// Resolve an approver's lease override into the application layer's
/// `Option<Option<i64>>`.
///
/// The double option is the honest shape and GraphQL has no way to spell it, so
/// two fields carry it: `None` means "grant what the requester asked for",
/// `Some(None)` is an explicit forever, and `Some(Some(n))` is a finite
/// override. Supplying both at once is refused rather than resolved by
/// precedence — an approver who typed a number *and* ticked forever has not
/// said what they want.

pub(crate) fn lease_override(
    lease_days: Option<i32>,
    lease_forever: Option<bool>,
) -> GqlResult<Option<Option<i64>>> {
    match (lease_days, lease_forever.unwrap_or(false)) {
        (Some(_), true) => Err(to_gql_error(
            scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::RequestLeaseConflict,
                "approve accepts either 'leaseDays' or 'leaseForever', not both",
            ),
        )),
        (Some(days), false) => Ok(Some(Some(i64::from(days)))),
        (None, true) => Ok(Some(None)),
        (None, false) => Ok(None),
    }
}
