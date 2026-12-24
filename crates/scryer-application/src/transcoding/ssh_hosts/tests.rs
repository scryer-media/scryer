use super::*;

#[test]
fn ffmpeg_path_is_a_program_name_or_an_absolute_path() {
    assert_eq!(checked_ffmpeg_path(None).unwrap(), DEFAULT_FFMPEG_PATH);
    assert_eq!(
        checked_ffmpeg_path(Some("  ")).unwrap(),
        DEFAULT_FFMPEG_PATH
    );
    assert_eq!(checked_ffmpeg_path(Some("ffmpeg7")).unwrap(), "ffmpeg7");
    assert_eq!(
        checked_ffmpeg_path(Some("ffmpeg.exe")).unwrap(),
        "ffmpeg.exe"
    );
    assert_eq!(
        checked_ffmpeg_path(Some("/opt/ffmpeg/bin/ffmpeg")).unwrap(),
        "/opt/ffmpeg/bin/ffmpeg"
    );
    assert_eq!(
        checked_ffmpeg_path(Some("C:\\Program Files\\ffmpeg\\ffmpeg.exe")).unwrap(),
        "C:\\Program Files\\ffmpeg\\ffmpeg.exe"
    );
    for bad in [
        "bin/ffmpeg",
        "..",
        "C:ffmpeg",
        "ff\nmpeg",
        "/opt/../ffmpeg",
        "-ffmpeg",
        "/opt/ff\\mpeg",
    ] {
        let error = checked_ffmpeg_path(Some(bad)).expect_err(bad);
        assert_eq!(
            error.validation_reason(),
            Some(refusal::SshHostReason::FfmpegPathInvalid.code()),
            "{bad:?}"
        );
    }
    let long = format!("/{}", "f".repeat(MAX_FFMPEG_PATH_CHARS));
    assert_eq!(
        checked_ffmpeg_path(Some(&long))
            .unwrap_err()
            .validation_reason(),
        Some(refusal::SshHostReason::FfmpegPathInvalid.code())
    );
}

#[test]
fn scratch_dir_is_absolute_and_stored_in_its_own_style() {
    assert_eq!(checked_scratch_dir(" /var/tmp/x/ ").unwrap(), "/var/tmp/x");
    assert_eq!(checked_scratch_dir("e:/scratch").unwrap(), "E:\\scratch");
    assert_eq!(
        checked_scratch_dir("").unwrap_err().validation_reason(),
        Some(refusal::SshHostReason::ScratchDirRequired.code())
    );
    assert_eq!(
        checked_scratch_dir("tmp").unwrap_err().validation_reason(),
        Some(refusal::SshHostReason::ScratchDirInvalid.code())
    );
}

#[test]
fn a_scratch_dir_a_pass_would_misread_is_refused() {
    for bad in ["/var/tmp/50%", "/var/tmp/a\nb", "/var/tmp/a\tb"] {
        assert_eq!(
            checked_scratch_dir(bad).unwrap_err().validation_reason(),
            Some(refusal::SshHostReason::ScratchDirUnsafe.code()),
            "{bad:?}"
        );
    }
    assert_eq!(
        checked_scratch_dir("/var/tmp/scryer scratch").unwrap(),
        "/var/tmp/scryer scratch"
    );
}

#[test]
fn worker_path_is_an_absolute_path_the_host_runs_as_written() {
    assert_eq!(
        checked_worker_path(" /usr/local/bin/scryer-transcode-worker ").unwrap(),
        "/usr/local/bin/scryer-transcode-worker"
    );
    assert_eq!(
        checked_worker_path("c:/Program Files/Scryer/scryer-transcode-worker.exe").unwrap(),
        "C:\\Program Files\\Scryer\\scryer-transcode-worker.exe"
    );
    assert_eq!(
        checked_worker_path("/opt/scryer worker/bin/worker").unwrap(),
        "/opt/scryer worker/bin/worker"
    );
    for blank in ["", "   "] {
        assert_eq!(
            checked_worker_path(blank).unwrap_err().validation_reason(),
            Some(refusal::SshHostReason::WorkerPathRequired.code()),
            "{blank:?}"
        );
    }
    let long = format!("/{}", "w".repeat(MAX_FFMPEG_PATH_CHARS));
    for bad in [
        "scryer-transcode-worker",
        "bin/scryer-transcode-worker",
        "-oProxyCommand=x",
        "--help",
        "/usr/bin/scryer\ntranscode",
        "/usr/bin/scryer\\worker",
        "/opt/../worker",
        "C:worker.exe",
        long.as_str(),
    ] {
        assert_eq!(
            checked_worker_path(bad).unwrap_err().validation_reason(),
            Some(refusal::SshHostReason::WorkerPathInvalid.code()),
            "{bad:?}"
        );
    }
}

#[test]
fn a_posix_scratch_dir_with_a_backslash_is_refused() {
    assert_eq!(
        checked_scratch_dir("/var/tmp/a\\b")
            .unwrap_err()
            .validation_reason(),
        Some(refusal::SshHostReason::ScratchDirInvalid.code())
    );
    assert_eq!(checked_scratch_dir("D:\\scratch").unwrap(), "D:\\scratch");
}
