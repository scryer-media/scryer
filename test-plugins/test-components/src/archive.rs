//! An archive extractor whose archive is a list of steps.
//!
//! The steps are those of [`crate::run_steps`], on the output folder. A step
//! that fails ends the run with `failed` and the kind of the error.

use std::fs;
use std::io;
use std::path::Path;

use scryer_plugin_sdk::{
    ArchiveExtractorCapabilities, ArchiveExtractorDescriptor, ArchivePluginExtractedFile,
    ArchivePluginOperation, ArchivePluginProcessRequest, ArchivePluginProcessResponse,
    ArchivePluginStatus, ProviderDescriptor,
};

/// The host's checksum import, which each contract binds for itself.
pub type Crc32 = fn(u32, &[u8]) -> u32;

/// Why there is no answer at all.
pub enum NoAnswer {
    /// The request is not one.
    Request,
    /// The answer could not be written.
    Answer,
}

fn collect(
    root: &Path,
    folder: &Path,
    crc32: Crc32,
    files: &mut Vec<ArchivePluginExtractedFile>,
) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, crc32, files)?;
        } else {
            let contents = fs::read(&path)?;
            files.push(ArchivePluginExtractedFile {
                relative_path: path
                    .strip_prefix(root)
                    .map_err(io::Error::other)?
                    .to_string_lossy()
                    .into_owned(),
                size: Some(contents.len() as u64),
                checksum: Some(format!("{:08x}", crc32(0, &contents))),
            });
        }
    }
    Ok(())
}

fn extract(
    archive: &str,
    output: &str,
    crc32: Crc32,
) -> io::Result<Vec<ArchivePluginExtractedFile>> {
    let output = Path::new(output);
    crate::run_steps(output, &fs::read_to_string(archive)?)?;
    let mut files = Vec::new();
    collect(output, output, crc32, &mut files)?;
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

/// The reply to `describe`.
pub fn describe() -> Vec<u8> {
    crate::describe(&crate::descriptor(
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

/// The reply to `process`.
pub fn process(request: &[u8], crc32: Crc32) -> Result<Vec<u8>, NoAnswer> {
    let request: ArchivePluginProcessRequest =
        serde_json::from_slice(request).map_err(|_| NoAnswer::Request)?;
    let result = match request.operation {
        ArchivePluginOperation::Inspect { .. } => {
            crate::probe("archive").map(|held| (Vec::new(), Some(held)))
        }
        ArchivePluginOperation::ExtractArchive {
            archive_path,
            output_dir,
            ..
        } => extract(&archive_path, &output_dir, crc32).map(|files| (files, None)),
    };
    let response = match result {
        Ok((files, message)) => reply(ArchivePluginStatus::Ok, files, message),
        Err(error) => reply(
            ArchivePluginStatus::Failed,
            Vec::new(),
            Some(format!("{:?}", error.kind())),
        ),
    };
    serde_json::to_vec(&response).map_err(|_| NoAnswer::Answer)
}
