//! An archive extractor whose archive is a list of steps.
//!
//! The steps are those of `test_components::run_steps`, on the output folder. A
//! step that fails ends the run with `failed` and the kind of the error.

use std::fs;
use std::io;
use std::path::Path;

use scryer::archive::crypto;
use scryer_plugin_sdk::{
    ArchiveExtractorCapabilities, ArchiveExtractorDescriptor, ArchivePluginExtractedFile,
    ArchivePluginOperation, ArchivePluginProcessRequest, ArchivePluginProcessResponse,
    ArchivePluginStatus, ProviderDescriptor,
};

wit_bindgen::generate!({
    world: "archive-extractor",
    path: "../../crates/scryer-plugins/wit/archive-v1.1.0",
});

struct Archive;

fn collect(
    root: &Path,
    folder: &Path,
    files: &mut Vec<ArchivePluginExtractedFile>,
) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, files)?;
        } else {
            let contents = fs::read(&path)?;
            files.push(ArchivePluginExtractedFile {
                relative_path: path
                    .strip_prefix(root)
                    .map_err(io::Error::other)?
                    .to_string_lossy()
                    .into_owned(),
                size: Some(contents.len() as u64),
                checksum: Some(format!("{:08x}", crypto::crc32(0, &contents))),
            });
        }
    }
    Ok(())
}

fn extract(archive: &str, output: &str) -> io::Result<Vec<ArchivePluginExtractedFile>> {
    let output = Path::new(output);
    test_components::run_steps(output, &fs::read_to_string(archive)?)?;
    let mut files = Vec::new();
    collect(output, output, &mut files)?;
    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(files)
}

fn reply(
    status: ArchivePluginStatus,
    files: Vec<ArchivePluginExtractedFile>,
    message: Option<String>,
) -> ArchivePluginProcessResponse {
    ArchivePluginProcessResponse {
        status,
        replaced_source_paths: Vec::new(),
        processed_recovery_paths: Vec::new(),
        files,
        expanded_bytes: None,
        copied_bytes: None,
        staged_bytes: None,
        error_code: None,
        message,
    }
}

impl Guest for Archive {
    fn describe() -> Vec<u8> {
        test_components::describe(&test_components::descriptor(
            "test-archive",
            "Test Archive",
            ProviderDescriptor::ArchiveExtractor(ArchiveExtractorDescriptor {
                provider_type: "archive-extraction".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: ArchiveExtractorCapabilities::default(),
            }),
        ))
    }

    fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: ArchivePluginProcessRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let result = match request.operation {
            ArchivePluginOperation::Inspect { .. } => {
                test_components::probe("archive").map(|held| (Vec::new(), Some(held)))
            }
            ArchivePluginOperation::ExtractArchive {
                archive_path,
                output_dir,
                ..
            } => extract(&archive_path, &output_dir).map(|files| (files, None)),
        };
        let response = match result {
            Ok((files, message)) => reply(ArchivePluginStatus::Ok, files, message),
            Err(error) => reply(
                ArchivePluginStatus::Failed,
                Vec::new(),
                Some(format!("{:?}", error.kind())),
            ),
        };
        serde_json::to_vec(&response).map_err(|_| InvocationError::Failed)
    }
}

export!(Archive);
