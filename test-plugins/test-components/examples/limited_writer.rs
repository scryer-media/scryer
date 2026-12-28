//! A guest that writes files from an `async` export. It belongs to no plugin
//! family: the test links it to the filesystem limits alone.

use std::path::Path;

wit_bindgen::generate!({
    inline: "
        package scryer-test:limits@1.0.0;

        world limited-writer {
            /// Run the steps on the output folder. The error is its kind.
            export run: async func(steps: string) -> result<_, string>;
        }
    ",
});

struct Writer;

impl Guest for Writer {
    async fn run(steps: String) -> Result<(), String> {
        test_components::run_steps(Path::new("/scryer/output"), &steps)
            .map_err(|error| format!("{:?}", error.kind()))
    }
}

export!(Writer);
