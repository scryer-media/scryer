// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
pub mod customization;
pub mod settings;

pub mod config_store {
    pub use crate::settings::crypto::*;
}

pub mod encryption {
    pub use scryer_infrastructure_crypto::*;
}

pub mod postgres {
    pub use scryer_infrastructure_sql::timestamp;
}

pub mod queries {
    pub use scryer_infrastructure_sql::runtime as sql_runtime;
}

pub mod storage {
    pub mod sql {
        pub use scryer_infrastructure_sql::json;
    }
}

pub mod types {
    pub use scryer_infrastructure_sql::types::*;
}

mod error_reasons;

#[cfg(test)]
mod release_migration;
