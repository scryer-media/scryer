pub mod access_store;
pub mod oidc_store;
pub mod store;
pub mod totp_store;
pub mod webauthn_store;

use scryer_application::{AppResult, FactorEnrollment};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, SqlTx};

/// User ids bound into one `IN (...)` read, well under the bind limit of
/// either engine.
pub(crate) const USER_ID_BATCH: usize = 500;

/// Whether an enrolment may still install its factor. Read in the transaction
/// that installs it, once the user's row is locked there.
pub(crate) async fn enrollment_admitted(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    enrollment: FactorEnrollment,
) -> AppResult<bool> {
    match enrollment {
        FactorEnrollment::Additional => Ok(true),
        FactorEnrollment::FirstOnly => SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT user_id FROM totp_credentials WHERE user_id = {}
             UNION ALL
             SELECT user_id FROM webauthn_credentials WHERE user_id = {}
             LIMIT 1",
            &[
                SqlArg::Text(user_id.to_string()),
                SqlArg::Text(user_id.to_string()),
            ],
        )
        .await
        .map(|factor| factor.is_none()),
    }
}
