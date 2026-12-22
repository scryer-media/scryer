//! Android's trusted root certificates, read as files.
//!
//! The Android app writes the system's trusted roots, the user's own
//! included, to one PEM file before it starts the server and names it in
//! `SSL_CERT_FILE`. A server started without the app (from a shell, for a
//! device check) has no such file and reads the system's own certificate
//! folders, which hold the roots Android ships and none the user added.

// These are the operating system's trust store, read where the platform
// verifier reads it on other systems; each read below says so to the guard.
#![allow(clippy::disallowed_methods)]
// Only the parsing is built for the host, for its tests.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;

const ROOTS_FILE_ENV: &str = "SSL_CERT_FILE";

/// Where Android keeps its roots, one PEM file each: the updatable module
/// first, then the system image.
const SYSTEM_ROOT_FOLDERS: [&str; 2] = [
    "/apex/com.android.conscrypt/cacerts",
    "/system/etc/security/cacerts",
];

/// Far above any real trust store; a larger file is not one.
const ROOTS_FILE_LIMIT_BYTES: u64 = 64 * 1024 * 1024;
/// Far above one certificate with its printed form after it.
const ROOT_FILE_LIMIT_BYTES: u64 = 1024 * 1024;
/// Far above the few hundred roots a release ships.
const ROOT_FOLDER_LIMIT_ENTRIES: usize = 16 * 1024;

/// The system's roots. A successful read is kept for the life of the process;
/// a failed one is tried again by the next caller.
pub(crate) fn system_roots() -> Result<Vec<CertificateDer<'static>>, String> {
    static ROOTS: OnceLock<Vec<CertificateDer<'static>>> = OnceLock::new();
    if let Some(roots) = ROOTS.get() {
        return Ok(roots.clone());
    }
    let roots = read_system_roots()?;
    Ok(ROOTS.get_or_init(|| roots).clone())
}

fn read_system_roots() -> Result<Vec<CertificateDer<'static>>, String> {
    if let Some(file) = std::env::var_os(ROOTS_FILE_ENV).filter(|file| !file.is_empty()) {
        let pem = read_bounded(Path::new(&file), ROOTS_FILE_LIMIT_BYTES).map_err(|error| {
            format!("failed to read the root certificates {ROOTS_FILE_ENV} names: {error}")
        })?;
        let roots = certificates_in(&pem);
        if roots.is_empty() {
            return Err(format!(
                "the file {ROOTS_FILE_ENV} names holds no root certificate"
            ));
        }
        return Ok(roots);
    }
    SYSTEM_ROOT_FOLDERS
        .iter()
        .map(|folder| roots_in_folder(Path::new(folder)))
        .find(|roots| !roots.is_empty())
        .ok_or_else(|| "failed to load platform root certificates: none could be read".to_string())
}

/// Every certificate the folder's files hold. A file that cannot be read or
/// holds none is passed over, as a folder that cannot be listed is.
// disk-guard: Android's own trust store folder; this crate has no disk owner.
fn roots_in_folder(folder: &Path) -> Vec<CertificateDer<'static>> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .take(ROOT_FOLDER_LIMIT_ENTRIES)
        .filter_map(Result::ok)
        .filter_map(|entry| read_bounded(&entry.path(), ROOT_FILE_LIMIT_BYTES).ok())
        .flat_map(|pem| certificates_in(&pem))
        .collect()
}

/// The certificates in PEM text; anything around or between them is skipped.
fn certificates_in(pem: &[u8]) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem)
        .filter_map(Result::ok)
        .collect()
}

/// The whole file, refused when it is larger than `limit`.
// disk-guard: a trust store file, read once and bounded; this crate has no
// disk owner.
fn read_bounded(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::new(
            std::io::ErrorKind::FileTooLarge,
            "larger than a trust store can be",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::TEST_EXTRA_CA_PEM;

    #[test]
    fn a_certificate_is_read_past_the_text_printed_around_it() {
        let printed = format!("Subject: synthetic\n{TEST_EXTRA_CA_PEM}Certificate:\n    Data:\n");
        assert_eq!(certificates_in(printed.as_bytes()).len(), 1);
        let two = format!("{TEST_EXTRA_CA_PEM}\n{TEST_EXTRA_CA_PEM}");
        assert_eq!(certificates_in(two.as_bytes()).len(), 2);
    }

    #[test]
    fn text_that_holds_no_certificate_yields_none() {
        assert!(certificates_in(b"").is_empty());
        assert!(certificates_in(b"not a certificate").is_empty());
        assert!(
            certificates_in(
                b"-----BEGIN CERTIFICATE-----\nnot base64\n-----END CERTIFICATE-----\n"
            )
            .is_empty()
        );
    }
}
