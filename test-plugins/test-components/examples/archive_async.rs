//! The extractor of `test_components::archive`, whose `process` is an `async` one.

use scryer::archive1_1_0::crypto;
use test_components::archive::{self, NoAnswer};

wit_bindgen::generate!({
    world: "scryer:archive/archive-extractor@1.3.0",
    path: [
        "../../crates/scryer-plugins/wit/payload-v1.0.0",
        "../../crates/scryer-plugins/wit/archive-v1.1.0",
        "../../crates/scryer-plugins/wit/archive-v1.3.0",
    ],
    generate_all,
});

struct Archive;

impl Guest for Archive {
    fn describe() -> Vec<u8> {
        archive::describe()
    }

    async fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        archive::process(&request, crypto::crc32).map_err(|error| match error {
            NoAnswer::Request => InvocationError::InvalidResponse,
            NoAnswer::Answer => InvocationError::Failed,
        })
    }
}

export!(Archive);
