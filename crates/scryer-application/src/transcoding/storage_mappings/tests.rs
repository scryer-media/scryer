use super::*;

fn mapping(scryer: &str, host: &str) -> StorageMapping {
    checked_mappings(vec![StorageMappingInput {
        scryer_prefix: scryer.to_string(),
        host_prefix: host.to_string(),
    }])
    .expect("valid mapping")
    .remove(0)
}

fn input(scryer: &str, host: &str) -> StorageMappingInput {
    StorageMappingInput {
        scryer_prefix: scryer.to_string(),
        host_prefix: host.to_string(),
    }
}

fn refusal_of(inputs: Vec<StorageMappingInput>) -> (String, Vec<(String, String)>) {
    let error = checked_mappings(inputs).expect_err("refused");
    let reason = error.validation_reason().expect("coded").to_string();
    let facts = error
        .refusal_facts()
        .iter()
        .filter_map(|fact| match &fact.value {
            crate::RefusalFactValue::Text(value) => Some((fact.key.to_string(), value.clone())),
            crate::RefusalFactValue::List(_) => None,
        })
        .collect();
    (reason, facts)
}

#[test]
fn matches_whole_components_only() {
    let mappings = [mapping("/media/films", "/mnt/films")];
    assert_eq!(
        host_path_for(&mappings, "/media/films/Sample Film (2001)/a.mkv").as_deref(),
        Some("/mnt/films/Sample Film (2001)/a.mkv")
    );
    assert_eq!(host_path_for(&mappings, "/media/films2/a.mkv"), None);
    assert_eq!(host_path_for(&mappings, "/media/film/a.mkv"), None);
}

#[test]
fn longest_prefix_wins_whatever_the_order() {
    let mappings = [
        mapping("/media", "/mnt/all"),
        mapping("/media/films/4k", "/fast/films-4k"),
        mapping("/media/films", "/mnt/films"),
    ];
    assert_eq!(
        host_path_for(&mappings, "/media/films/4k/x/a.mkv").as_deref(),
        Some("/fast/films-4k/x/a.mkv")
    );
    assert_eq!(
        host_path_for(&mappings, "/media/films/hd/a.mkv").as_deref(),
        Some("/mnt/films/hd/a.mkv")
    );
    assert_eq!(
        host_path_for(&mappings, "/media/shows/a.mkv").as_deref(),
        Some("/mnt/all/shows/a.mkv")
    );
}

#[test]
fn trailing_and_repeated_separators_are_normalised() {
    let stored = mapping("/media/films/", "/mnt//films///");
    assert_eq!(stored.scryer_prefix, "/media/films");
    assert_eq!(stored.host_prefix, "/mnt/films");
    assert_eq!(
        host_path_for(&[stored], "/media/films//a.mkv").as_deref(),
        Some("/mnt/films/a.mkv")
    );
    let root = mapping("/", "D:\\");
    assert_eq!(root.scryer_prefix, "/");
    assert_eq!(root.host_prefix, "D:\\");
    assert_eq!(
        host_path_for(&[root], "/a/b.mkv").as_deref(),
        Some("D:\\a\\b.mkv")
    );
}

#[test]
fn posix_source_onto_windows_drive_and_unc_hosts() {
    let drive = [mapping("/media/films", "d:/Films")];
    assert_eq!(
        host_path_for(&drive, "/media/films/Sample Film/a.mkv").as_deref(),
        Some("D:\\Films\\Sample Film\\a.mkv")
    );
    let unc = [mapping("/media/films", "\\\\nas-test\\media\\films")];
    assert_eq!(
        host_path_for(&unc, "/media/films/Sample Film/a.mkv").as_deref(),
        Some("\\\\nas-test\\media\\films\\Sample Film\\a.mkv")
    );
    let unc_root = [mapping("/media", "//nas-test/media")];
    assert_eq!(
        host_path_for(&unc_root, "/media/a.mkv").as_deref(),
        Some("\\\\nas-test\\media\\a.mkv")
    );
}

#[test]
fn windows_source_onto_posix_host() {
    let mappings = [mapping("E:\\Media", "/srv/media")];
    assert_eq!(
        host_path_for(&mappings, "e:\\Media\\Films\\a.mkv").as_deref(),
        Some("/srv/media/Films/a.mkv")
    );
    let unc = [mapping("\\\\NAS-TEST\\Media", "/srv/media")];
    assert_eq!(
        host_path_for(&unc, "\\\\nas-test\\media\\Films\\a.mkv").as_deref(),
        Some("/srv/media/Films/a.mkv")
    );
}

#[test]
fn a_name_windows_cannot_hold_is_left_unmapped() {
    let mappings = [mapping("/media", "D:\\Media")];
    assert_eq!(host_path_for(&mappings, "/media/What: A Film/a.mkv"), None);
    assert_eq!(host_path_for(&mappings, "/media/back\\slash.mkv"), None);
}

#[test]
fn non_ascii_and_spaces_pass_through_unchanged() {
    let mappings = [mapping("/média/Фильмы", "\\\\nas-test\\共有\\映画")];
    assert_eq!(
        host_path_for(&mappings, "/média/Фильмы/Été à Paris (1999)/ファイル 1.mkv").as_deref(),
        Some("\\\\nas-test\\共有\\映画\\Été à Paris (1999)\\ファイル 1.mkv")
    );
}

#[test]
fn a_path_outside_every_mapping_has_no_host_path() {
    let mappings = [
        mapping("/media/films", "/mnt/films"),
        mapping("/media/shows", "/mnt/shows"),
    ];
    assert_eq!(host_path_for(&mappings, "/downloads/a.mkv"), None);
    assert_eq!(host_path_for(&mappings, "/media"), None);
    assert_eq!(host_path_for(&mappings, "relative/a.mkv"), None);
    assert_eq!(host_path_for(&[], "/media/films/a.mkv"), None);
}

#[test]
fn folder_case_is_exact_but_drive_and_share_case_is_not() {
    let posix = [mapping("/media/Films", "/mnt/films")];
    assert_eq!(host_path_for(&posix, "/media/films/a.mkv"), None);
    let drive = [mapping("e:\\Media", "/srv")];
    assert!(host_path_for(&drive, "E:\\Media\\a.mkv").is_some());
    assert_eq!(host_path_for(&drive, "E:\\media\\a.mkv"), None);
    let unc = [mapping("\\\\Nas-Test\\Share", "/srv")];
    assert!(host_path_for(&unc, "\\\\NAS-TEST\\SHARE\\a.mkv").is_some());
}

#[test]
fn refuses_relative_empty_dotted_and_device_paths_with_facts() {
    let (reason, facts) = refusal_of(vec![input("/media", "/mnt"), input("media", "/mnt")]);
    assert_eq!(
        reason,
        refusal::StorageMappingReason::PathNotAbsolute.code()
    );
    assert!(facts.contains(&(refusal::MAPPING_INDEX_FACT.into(), "1".into())));
    assert!(facts.contains(&(
        refusal::SIDE_FACT.into(),
        refusal::MappingSide::Scryer.code().into()
    )));

    let (reason, facts) = refusal_of(vec![input("/media", "  ")]);
    assert_eq!(reason, refusal::StorageMappingReason::PathRequired.code());
    assert!(facts.contains(&(
        refusal::SIDE_FACT.into(),
        refusal::MappingSide::Host.code().into()
    )));

    assert_eq!(
        refusal_of(vec![input("/media", "C:films")]).0,
        refusal::StorageMappingReason::PathNotAbsolute.code()
    );
    assert_eq!(
        refusal_of(vec![input("/media/../etc", "/mnt")]).0,
        refusal::StorageMappingReason::PathInvalid.code()
    );
    assert_eq!(
        refusal_of(vec![input("/media", "\\\\?\\C:\\x")]).0,
        refusal::StorageMappingReason::PathInvalid.code()
    );
    assert_eq!(
        refusal_of(vec![input("/media", "\\\\server-only")]).0,
        refusal::StorageMappingReason::PathInvalid.code()
    );
    assert_eq!(
        refusal_of(vec![input("/media", "D:\\a|b")]).0,
        refusal::StorageMappingReason::PathInvalid.code()
    );
    assert_eq!(
        refusal_of(vec![input("/me\ndia", "/mnt")]).0,
        refusal::StorageMappingReason::PathInvalid.code()
    );
}

#[test]
fn refuses_a_repeated_scryer_prefix_even_written_differently() {
    let (reason, facts) = refusal_of(vec![
        input("/media/films", "/mnt/a"),
        input("/media//films/", "/mnt/b"),
    ]);
    assert_eq!(
        reason,
        refusal::StorageMappingReason::DuplicateScryerPrefix.code()
    );
    assert!(facts.contains(&(refusal::MAPPING_INDEX_FACT.into(), "1".into())));
    // The same host path under two Scryer paths is allowed.
    assert!(checked_mappings(vec![input("/a", "/mnt"), input("/b", "/mnt")]).is_ok());
}

#[test]
fn refuses_too_many_mappings_and_overlong_paths() {
    let many = (0..=MAX_MAPPINGS_PER_EXECUTOR)
        .map(|n| input(&format!("/media/{n}"), "/mnt"))
        .collect();
    let (reason, facts) = refusal_of(many);
    assert_eq!(reason, refusal::StorageMappingReason::TooMany.code());
    assert!(facts.contains(&(
        refusal::MAX_MAPPINGS_FACT.into(),
        MAX_MAPPINGS_PER_EXECUTOR.to_string()
    )));
    let exactly = (0..MAX_MAPPINGS_PER_EXECUTOR)
        .map(|n| input(&format!("/media/{n}"), "/mnt"))
        .collect();
    assert_eq!(
        checked_mappings(exactly).expect("at the limit").len(),
        MAX_MAPPINGS_PER_EXECUTOR
    );

    let long = format!("/{}", "a".repeat(MAX_PATH_CHARS));
    let (reason, facts) = refusal_of(vec![input("/media", &long)]);
    assert_eq!(reason, refusal::StorageMappingReason::PathTooLong.code());
    assert!(facts.contains(&(
        refusal::MAX_PATH_CHARS_FACT.into(),
        MAX_PATH_CHARS.to_string()
    )));
}

fn synthetic_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|n| (n.wrapping_mul(31) % 251) as u8).collect()
}

#[tokio::test]
async fn mapped_source_translates_and_carries_scryer_disks_proof() {
    let dir = tempfile::tempdir().expect("temp dir");
    let folder = dir.path().join("Sample Film (2001)");
    std::fs::create_dir(&folder).expect("folder");
    let file = folder.join("sample-film.mkv");
    // Larger than two sample windows, so both ends are read.
    let bytes = synthetic_bytes(scryer_disk::CONTENT_SAMPLE_BYTES * 2 + 12_345);
    std::fs::write(&file, &bytes).expect("write");

    let scryer_root = dir.path().to_str().expect("utf-8 temp path");
    let mappings = [mapping(scryer_root, "D:\\Media")];
    let source = mapped_source(&mappings, file.to_str().expect("utf-8"), None)
        .await
        .expect("mapped");

    let expected =
        scryer_disk::sample_reader(&mut std::io::Cursor::new(&bytes), bytes.len() as u64)
            .expect("sample");
    assert_eq!(
        source.host_path,
        "D:\\Media\\Sample Film (2001)\\sample-film.mkv"
    );
    assert_eq!(source.size_bytes, expected.size_bytes);
    assert_eq!(source.sample_bytes, expected.sample_bytes);
    assert_eq!(
        blake3::Hash::from_bytes(source.sample_blake3)
            .to_hex()
            .as_str(),
        expected.sample_blake3
    );
}

#[tokio::test]
async fn mapped_source_proof_of_a_small_file_matches_too() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("tiny.mkv");
    let bytes = synthetic_bytes(4_096);
    std::fs::write(&file, &bytes).expect("write");
    let mappings = [mapping(dir.path().to_str().expect("utf-8"), "/srv/media")];
    let source = mapped_source(&mappings, file.to_str().expect("utf-8"), None)
        .await
        .expect("mapped");
    let expected =
        scryer_disk::sample_reader(&mut std::io::Cursor::new(&bytes), bytes.len() as u64)
            .expect("sample");
    assert_eq!(source.host_path, "/srv/media/tiny.mkv");
    assert_eq!(
        (source.size_bytes, source.sample_bytes),
        (expected.size_bytes, expected.sample_bytes)
    );
    assert_eq!(
        blake3::Hash::from_bytes(source.sample_blake3)
            .to_hex()
            .as_str(),
        expected.sample_blake3
    );
}

#[tokio::test]
async fn a_source_outside_every_mapping_is_no_mapping_and_is_not_opened() {
    let mappings = [mapping("/media/films", "/mnt/films")];
    // The path does not exist; an attempt to open it would be unreadable.
    let outcome = mapped_source(&mappings, "/media/films2/missing.mkv", None).await;
    assert_eq!(outcome, Err(MappedSourceUnavailable::NoMapping));
    assert_eq!(
        MappedSourceUnavailable::NoMapping.code(),
        refusal::unavailable::MappedSourceReason::NoMapping.code()
    );
}

#[tokio::test]
async fn a_missing_source_is_unreadable() {
    let dir = tempfile::tempdir().expect("temp dir");
    let missing = dir.path().join("missing.mkv");
    let mappings = [mapping(dir.path().to_str().expect("utf-8"), "/srv")];
    let outcome = mapped_source(&mappings, missing.to_str().expect("utf-8"), None).await;
    assert_eq!(
        outcome,
        Err(MappedSourceUnavailable::SourceUnreadable(
            std::io::ErrorKind::NotFound
        ))
    );
    assert_eq!(
        outcome.unwrap_err().code(),
        refusal::unavailable::MappedSourceReason::SourceUnreadable.code()
    );
}

#[tokio::test]
async fn a_folder_in_the_sources_place_is_unreadable_and_gets_no_proof() {
    let dir = tempfile::tempdir().expect("temp dir");
    let folder = dir.path().join("sample-film.mkv");
    std::fs::create_dir(&folder).expect("folder");
    let mappings = [mapping(dir.path().to_str().expect("utf-8"), "/srv")];
    let outcome = mapped_source(&mappings, folder.to_str().expect("utf-8"), None).await;
    let Err(why) = outcome else {
        panic!("a folder must never get a proof: {outcome:?}");
    };
    assert_eq!(
        why.code(),
        refusal::unavailable::MappedSourceReason::SourceUnreadable.code()
    );
    // Windows refuses to open a folder for reading at all; elsewhere the
    // open succeeds and the kind check on the handle refuses it.
    if cfg!(unix) {
        assert_eq!(
            why,
            MappedSourceUnavailable::SourceUnreadable(std::io::ErrorKind::InvalidInput)
        );
    }
}

#[tokio::test]
async fn an_empty_sources_proof_is_the_empty_sample() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("empty.mkv");
    std::fs::write(&file, b"").expect("write");
    let mappings = [mapping(dir.path().to_str().expect("utf-8"), "/srv")];
    let source = mapped_source(&mappings, file.to_str().expect("utf-8"), None)
        .await
        .expect("mapped");
    assert_eq!((source.size_bytes, source.sample_bytes), (0, 0));
    assert_eq!(source.sample_blake3, *blake3::hash(b"").as_bytes());
}

#[tokio::test]
async fn a_stored_proof_is_used_without_opening_the_file() {
    let mappings = [mapping("/media", "/srv/media")];
    let digest = blake3::hash(b"synthetic");
    let stored = ContentSample {
        size_bytes: 10,
        sample_bytes: 10,
        sample_blake3: digest.to_hex().to_string(),
    };
    // The file does not exist, so a proof taken now would fail.
    let source = mapped_source(&mappings, "/media/not-on-disk.mkv", Some(stored))
        .await
        .expect("mapped");
    assert_eq!(source.host_path, "/srv/media/not-on-disk.mkv");
    assert_eq!(source.sample_blake3, *digest.as_bytes());
}

#[tokio::test]
async fn malformed_stored_hex_is_proof_malformed() {
    let mappings = [mapping("/media", "/srv/media")];
    for bad in ["", "zz", &"0".repeat(63), &"g".repeat(64), &"0".repeat(65)] {
        let stored = ContentSample {
            size_bytes: 1,
            sample_bytes: 1,
            sample_blake3: bad.to_string(),
        };
        let outcome = mapped_source(&mappings, "/media/a.mkv", Some(stored)).await;
        assert_eq!(
            outcome,
            Err(MappedSourceUnavailable::ProofMalformed),
            "{bad:?}"
        );
    }
    assert_eq!(
        MappedSourceUnavailable::ProofMalformed.code(),
        refusal::unavailable::MappedSourceReason::ProofMalformed.code()
    );
}
