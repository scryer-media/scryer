//! The extractor of `test_components::archive`, whose `process` is a plain function.

use scryer::archive::crypto;
use test_components::archive::{self, NoAnswer};

wit_bindgen::generate!({
    world: "archive-extractor",
    path: "../../crates/scryer-plugins/wit/archive-v1.1.0",
});

struct Archive;

impl Guest for Archive {
    fn describe() -> Vec<u8> {
        archive::describe()
    }

    fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        archive::process(&request, crypto::crc32).map_err(|error| match error {
            NoAnswer::Request => InvocationError::InvalidResponse,
            NoAnswer::Answer => InvocationError::Failed,
        })
    }
}

export!(Archive);
