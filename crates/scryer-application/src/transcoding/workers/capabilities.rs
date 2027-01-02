//! What a worker's ffmpeg and hardware can do, as the worker reported it at
//! its last check-in.
//!
//! This mirrors the link's `capabilities::FfmpegCapabilities` and the
//! hardware part of its check-in field by field. It is kept as one document
//! per worker, beside the worker's row, and replaced whole when a check-in
//! carries a different one. A heartbeat never carries it. The link bounds
//! the check-in (16 MiB) and scrubs its text before sending; Scryer keeps
//! what arrives as it is.

use serde::{Deserialize, Serialize};

/// What kind of stream a codec handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerMediaKind {
    Video,
    Audio,
    Subtitle,
    Data,
    Attachment,
    #[default]
    #[serde(other)]
    Unknown,
}

/// A hardware family a worker can run a pipeline on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerHardwareFamily {
    Vaapi,
    Qsv,
    Nvenc,
    Videotoolbox,
    Vulkan,
    Amf,
    /// A family a newer worker knows and this Scryer does not.
    #[default]
    #[serde(other)]
    Unknown,
}

/// A video encoder a pass may name: AV1, HEVC and H.264.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerVideoEncoder {
    SvtAv1,
    Aom,
    X265,
    Av1Vaapi,
    HevcVaapi,
    Av1Qsv,
    HevcQsv,
    Av1Nvenc,
    HevcNvenc,
    HevcVideotoolbox,
    Av1Vulkan,
    HevcVulkan,
    Av1Amf,
    HevcAmf,
    X264,
    H264Vaapi,
    H264Qsv,
    H264Nvenc,
    H264Videotoolbox,
    H264Vulkan,
    H264Amf,
    #[default]
    #[serde(other)]
    Unknown,
}

/// The licence an ffmpeg build is under, from its configure flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerFfmpegLicence {
    Lgpl21OrLater,
    Lgpl3OrLater,
    Gpl2OrLater,
    Gpl3OrLater,
    /// Built with `--enable-nonfree`: it may not be redistributed.
    Nonfree,
    #[default]
    #[serde(other)]
    Unknown,
}

/// One of ffmpeg's listings, named when the worker could not read it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerFfmpegListing {
    Decoders,
    Encoders,
    EncoderHelp,
    Hwaccels,
    Demuxers,
    Muxers,
    Filters,
    BitstreamFilters,
    Protocols,
    BuildConf,
    #[default]
    #[serde(other)]
    Unknown,
}

/// A GPU's maker, from its PCI vendor id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerGpuVendor {
    Intel,
    Amd,
    Nvidia,
    Apple,
    Qualcomm,
    Arm,
    Virtio,
    #[default]
    #[serde(other)]
    Unknown,
}

/// Whether a hardware probe encoded or decoded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerProbeKind {
    Encode,
    Decode,
    #[default]
    #[serde(other)]
    Unknown,
}

/// Why a hardware probe failed, decided by the worker from the process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerProbeFailure {
    DeviceMissing,
    SpawnFailed,
    ExitedNonZero,
    Timeout,
    NoOutput,
    #[default]
    #[serde(other)]
    Unknown,
}

/// One decoder or encoder ffmpeg lists.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerCodec {
    pub name: String,
    pub kind: WorkerMediaKind,
    pub frame_threads: bool,
    pub slice_threads: bool,
    pub experimental: bool,
    pub hardware: bool,
    pub family: Option<WorkerHardwareFamily>,
    /// The codec it handles, when ffmpeg names one.
    pub codec: Option<String>,
    pub description: String,
}

/// What one of the video encoders a pass may name supports.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerVideoEncoderDetail {
    pub name: String,
    pub encoder: WorkerVideoEncoder,
    pub hardware: bool,
    pub hardware_devices: Vec<String>,
    pub pixel_formats: Vec<String>,
    pub bit_depths: Vec<u8>,
    pub profiles: Vec<String>,
    /// It lists a `-dolbyvision` option.
    pub dolby_vision: bool,
}

/// A library version, `major.minor.micro`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerLibVersion {
    pub major: u32,
    pub minor: u32,
    pub micro: u32,
}

/// One of ffmpeg's libraries, as built and as linked.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerLibraryVersion {
    pub name: String,
    pub built: Option<WorkerLibVersion>,
    pub linked: Option<WorkerLibVersion>,
}

/// How the ffmpeg was built.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerFfmpegBuild {
    pub configuration: Vec<String>,
    pub libraries: Vec<WorkerLibraryVersion>,
    pub licence: WorkerFfmpegLicence,
    pub compiler: Option<String>,
}

/// Everything the worker's ffmpeg lists.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerFfmpegCapabilities {
    pub decoders: Vec<WorkerCodec>,
    pub encoders: Vec<WorkerCodec>,
    pub video_encoders: Vec<WorkerVideoEncoderDetail>,
    pub demuxers: Vec<String>,
    pub muxers: Vec<String>,
    pub filters: Vec<String>,
    pub bitstream_filters: Vec<String>,
    pub input_protocols: Vec<String>,
    pub output_protocols: Vec<String>,
    pub build: WorkerFfmpegBuild,
    /// Listings the worker could not read.
    pub unavailable: Vec<WorkerFfmpegListing>,
}

/// A GPU the worker found, by the id it gave it (`gpu0`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerGpuDevice {
    pub id: String,
    /// Families whose probes ran on it.
    pub families: Vec<WorkerHardwareFamily>,
    pub vendor: WorkerGpuVendor,
    pub vendor_id: Option<u16>,
    pub device_id: Option<u16>,
    /// The kernel driver bound to it.
    pub driver: Option<String>,
    /// Hardware encoders whose encode probe passed on it.
    pub encoders: Vec<String>,
    /// Codecs whose hardware decode probe passed on it.
    pub decoders: Vec<String>,
}

/// One probe encode or decode on hardware. Families that need no render
/// node (NVENC, VideoToolbox, Vulkan) probe with no device.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerHardwareProbe {
    pub kind: WorkerProbeKind,
    /// Encoder name (`hevc_vaapi`) or decoded codec name.
    pub name: String,
    pub family: WorkerHardwareFamily,
    pub device: Option<String>,
    /// `None` when the probe passed.
    pub failure: Option<WorkerProbeFailure>,
}

/// What a worker's ffmpeg and hardware can do.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerCapabilities {
    pub ffmpeg: WorkerFfmpegCapabilities,
    /// The hardware decode methods ffmpeg was built with (`-hwaccels`).
    pub hwaccels: Vec<String>,
    pub devices: Vec<WorkerGpuDevice>,
    /// Every hardware probe, passed or not.
    pub probes: Vec<WorkerHardwareProbe>,
}

impl WorkerCapabilities {
    /// The document as stored, with the BLAKE3 digest that tells whether a
    /// later check-in changed it.
    #[expect(clippy::disallowed_methods, reason = "hashed")]
    pub fn to_stored(&self) -> Option<StoredWorkerCapabilities> {
        // serde_json on purpose: hashed.
        let json = serde_json::to_string(self).ok()?;
        let digest = blake3::hash(json.as_bytes()).to_hex().to_string();
        Some(StoredWorkerCapabilities { digest, json })
    }

    /// A stored document read back; `None` when it no longer decodes.
    pub fn from_stored(json: &str) -> Option<Self> {
        scryer_codec::json::from_str(json).ok()
    }
}

/// A capabilities document ready to store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredWorkerCapabilities {
    /// BLAKE3 of `json`, hex.
    pub digest: String,
    pub json: String,
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
