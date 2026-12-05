use super::*;

#[test]
fn values_a_newer_worker_sends_decode_as_unknown() {
    let json = serde_json::json!({
        "ffmpeg": {
            "decoders": [
                { "name": "h264", "kind": "hologram", "family": "npu", "codec": "h264" },
                { "name": "minimal" }
            ],
            "video_encoders": [{ "encoder": "vvc_npu" }, {}],
            "build": { "licence": "gpl4" },
            "unavailable": ["teleport"],
            "field_from_the_future": 1
        },
        "devices": [{ "id": "gpu0", "vendor": "newco" }],
        "probes": [{ "kind": "measure", "name": "x", "family": "npu", "failure": "melted" }]
    })
    .to_string();
    let caps = WorkerCapabilities::from_stored(&json).expect("decodes");
    assert_eq!(caps.ffmpeg.decoders[0].kind, WorkerMediaKind::Unknown);
    assert_eq!(
        caps.ffmpeg.decoders[0].family,
        Some(WorkerHardwareFamily::Unknown)
    );
    assert_eq!(
        caps.ffmpeg.decoders[1],
        WorkerCodec {
            name: "minimal".to_string(),
            ..WorkerCodec::default()
        }
    );
    assert_eq!(
        caps.ffmpeg.video_encoders[0].encoder,
        WorkerVideoEncoder::Unknown
    );
    assert_eq!(
        caps.ffmpeg.video_encoders[1].encoder,
        WorkerVideoEncoder::Unknown
    );
    assert_eq!(caps.ffmpeg.build.licence, WorkerFfmpegLicence::Unknown);
    assert_eq!(caps.ffmpeg.unavailable, [WorkerFfmpegListing::Unknown]);
    assert_eq!(caps.devices[0].vendor, WorkerGpuVendor::Unknown);
    assert_eq!(caps.probes[0].kind, WorkerProbeKind::Unknown);
    assert_eq!(caps.probes[0].failure, Some(WorkerProbeFailure::Unknown));
}

#[test]
fn the_stored_digest_follows_the_content() {
    let mut caps = WorkerCapabilities::default();
    caps.hwaccels.push("vaapi".to_string());
    let first = caps.to_stored().expect("encodes");
    assert_eq!(caps.to_stored().expect("encodes"), first);
    assert_eq!(
        WorkerCapabilities::from_stored(&first.json).as_ref(),
        Some(&caps)
    );
    caps.hwaccels.push("cuda".to_string());
    assert_ne!(caps.to_stored().expect("encodes").digest, first.digest);
    assert_eq!(first.digest.len(), 64);
}
