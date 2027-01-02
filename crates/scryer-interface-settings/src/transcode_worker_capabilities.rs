//! What a transcode worker's ffmpeg and hardware can do, as GraphQL types
//! that mirror the worker's report.

use crate::resolve::*;
use graphql_turbo::{Enum, SimpleObject};

/// What kind of stream a codec handles.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerMediaKind",
    remote = "app_capabilities::WorkerMediaKind",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerMediaKindValue {
    /// A video stream.
    Video,
    /// An audio stream.
    Audio,
    /// A subtitle stream.
    Subtitle,
    /// A data stream.
    Data,
    /// An attachment, such as a font.
    Attachment,
    /// Not reported, or a kind this Scryer does not know.
    Unknown,
}

/// A hardware family a worker can run a pipeline on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerHardwareFamily",
    remote = "app_capabilities::WorkerHardwareFamily",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerHardwareFamilyValue {
    /// VA-API, on Linux GPUs.
    Vaapi,
    /// Intel Quick Sync Video.
    Qsv,
    /// NVIDIA NVENC.
    Nvenc,
    /// Apple VideoToolbox.
    Videotoolbox,
    /// Vulkan video.
    Vulkan,
    /// AMD AMF.
    Amf,
    /// A family this Scryer does not know.
    Unknown,
}

/// A video encoder a pass may name.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerVideoEncoder",
    remote = "app_capabilities::WorkerVideoEncoder",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerVideoEncoderValue {
    /// SVT-AV1, in software.
    #[graphql(name = "SVT_AV1")]
    SvtAv1,
    /// libaom AV1, in software.
    Aom,
    /// x265 HEVC, in software.
    #[graphql(name = "X265")]
    X265,
    /// AV1 through VA-API.
    #[graphql(name = "AV1_VAAPI")]
    Av1Vaapi,
    /// HEVC through VA-API.
    HevcVaapi,
    /// AV1 through Quick Sync Video.
    #[graphql(name = "AV1_QSV")]
    Av1Qsv,
    /// HEVC through Quick Sync Video.
    HevcQsv,
    /// AV1 through NVENC.
    #[graphql(name = "AV1_NVENC")]
    Av1Nvenc,
    /// HEVC through NVENC.
    HevcNvenc,
    /// HEVC through VideoToolbox.
    HevcVideotoolbox,
    /// AV1 through Vulkan video.
    #[graphql(name = "AV1_VULKAN")]
    Av1Vulkan,
    /// HEVC through Vulkan video.
    HevcVulkan,
    /// AV1 through AMF.
    #[graphql(name = "AV1_AMF")]
    Av1Amf,
    /// HEVC through AMF.
    HevcAmf,
    /// x264, H.264 in software.
    #[graphql(name = "X264")]
    X264,
    /// H.264 through VA-API.
    #[graphql(name = "H264_VAAPI")]
    H264Vaapi,
    /// H.264 through Quick Sync Video.
    #[graphql(name = "H264_QSV")]
    H264Qsv,
    /// H.264 through NVENC.
    #[graphql(name = "H264_NVENC")]
    H264Nvenc,
    /// H.264 through VideoToolbox.
    #[graphql(name = "H264_VIDEOTOOLBOX")]
    H264Videotoolbox,
    /// H.264 through Vulkan video.
    #[graphql(name = "H264_VULKAN")]
    H264Vulkan,
    /// H.264 through AMF.
    #[graphql(name = "H264_AMF")]
    H264Amf,
    /// An encoder this Scryer does not know.
    Unknown,
}

/// The licence an ffmpeg build is under, from its configure flags.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerFfmpegLicence",
    remote = "app_capabilities::WorkerFfmpegLicence",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerFfmpegLicenceValue {
    /// LGPL version 2.1 or later.
    #[graphql(name = "LGPL21_OR_LATER")]
    Lgpl21OrLater,
    /// LGPL version 3 or later.
    #[graphql(name = "LGPL3_OR_LATER")]
    Lgpl3OrLater,
    /// GPL version 2 or later.
    #[graphql(name = "GPL2_OR_LATER")]
    Gpl2OrLater,
    /// GPL version 3 or later.
    #[graphql(name = "GPL3_OR_LATER")]
    Gpl3OrLater,
    /// Built with `--enable-nonfree`: it may not be redistributed.
    Nonfree,
    /// Not reported, or not recognised from the configure flags.
    Unknown,
}

/// One of ffmpeg's listings.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerFfmpegListing",
    remote = "app_capabilities::WorkerFfmpegListing",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerFfmpegListingValue {
    /// The decoder listing.
    Decoders,
    /// The encoder listing.
    Encoders,
    /// The per-encoder help that gives pixel formats and profiles.
    EncoderHelp,
    /// The hardware decode method listing.
    Hwaccels,
    /// The demuxer listing.
    Demuxers,
    /// The muxer listing.
    Muxers,
    /// The filter listing.
    Filters,
    /// The bitstream filter listing.
    BitstreamFilters,
    /// The protocol listing.
    Protocols,
    /// The build configuration.
    BuildConf,
    /// A listing this Scryer does not know.
    Unknown,
}

/// A GPU's maker, from its PCI vendor id.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerGpuVendor",
    remote = "app_capabilities::WorkerGpuVendor",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerGpuVendorValue {
    /// Intel.
    Intel,
    /// AMD.
    Amd,
    /// NVIDIA.
    Nvidia,
    /// Apple.
    Apple,
    /// Qualcomm.
    Qualcomm,
    /// Arm.
    Arm,
    /// A virtual GPU.
    Virtio,
    /// A vendor id this Scryer does not know, or none.
    Unknown,
}

/// Whether a hardware probe encoded or decoded.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerProbeKind",
    remote = "app_capabilities::WorkerProbeKind",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerProbeKindValue {
    /// The probe encoded a short clip.
    Encode,
    /// The probe decoded a short clip.
    Decode,
    /// A kind this Scryer does not know.
    Unknown,
}

/// Why a hardware probe failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerProbeFailure",
    remote = "app_capabilities::WorkerProbeFailure",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerProbeFailureValue {
    /// The family needs a device and none was found.
    DeviceMissing,
    /// ffmpeg could not be started.
    SpawnFailed,
    /// ffmpeg exited non-zero or was killed.
    ExitedNonZero,
    /// The probe ran past its time limit.
    Timeout,
    /// ffmpeg exited cleanly but produced nothing.
    NoOutput,
    /// A failure this Scryer does not know.
    Unknown,
}

/// One decoder or encoder the worker's ffmpeg lists.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCodec")]
pub struct TranscodeWorkerCodecPayload {
    /// ffmpeg's name for it.
    pub(crate) name: String,
    /// The kind of stream it handles.
    pub(crate) kind: TranscodeWorkerMediaKindValue,
    /// Whether it supports frame threading.
    pub(crate) frame_threads: bool,
    /// Whether it supports slice threading.
    pub(crate) slice_threads: bool,
    /// Whether ffmpeg marks it experimental.
    pub(crate) experimental: bool,
    /// Whether it runs on hardware.
    pub(crate) hardware: bool,
    /// Its hardware family, when it has one.
    pub(crate) family: Option<TranscodeWorkerHardwareFamilyValue>,
    /// The codec it handles, when ffmpeg names one.
    pub(crate) codec: Option<String>,
    /// ffmpeg's description of it.
    pub(crate) description: String,
}

/// What one of the video encoders a pass may name supports.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerVideoEncoderDetail")]
pub struct TranscodeWorkerVideoEncoderDetailPayload {
    /// ffmpeg's name for it.
    pub(crate) name: String,
    /// The encoder this is.
    pub(crate) encoder: TranscodeWorkerVideoEncoderValue,
    /// Whether it runs on hardware.
    pub(crate) hardware: bool,
    /// The hardware device types it takes.
    pub(crate) hardware_devices: Vec<String>,
    /// The pixel formats it accepts.
    pub(crate) pixel_formats: Vec<String>,
    /// The bit depths it can encode.
    pub(crate) bit_depths: Vec<i32>,
    /// The profiles it offers.
    pub(crate) profiles: Vec<String>,
}

/// A library version.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerLibVersion")]
pub struct TranscodeWorkerLibVersionPayload {
    /// The major version.
    pub(crate) major: i64,
    /// The minor version.
    pub(crate) minor: i64,
    /// The micro version.
    pub(crate) micro: i64,
}

/// One of ffmpeg's libraries.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerLibraryVersion")]
pub struct TranscodeWorkerLibraryVersionPayload {
    /// The library's name, such as `libavcodec`.
    pub(crate) name: String,
    /// The version ffmpeg was built against.
    pub(crate) built: Option<TranscodeWorkerLibVersionPayload>,
    /// The version it runs with.
    pub(crate) linked: Option<TranscodeWorkerLibVersionPayload>,
}

/// How the worker's ffmpeg was built.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerFfmpegBuild")]
pub struct TranscodeWorkerFfmpegBuildPayload {
    /// Its configure flags.
    pub(crate) configuration: Vec<String>,
    /// The versions of ffmpeg's libraries.
    pub(crate) libraries: Vec<TranscodeWorkerLibraryVersionPayload>,
    /// The licence the build is under.
    pub(crate) licence: TranscodeWorkerFfmpegLicenceValue,
    /// The compiler it was built with, when ffmpeg names it.
    pub(crate) compiler: Option<String>,
}

/// Everything the worker's ffmpeg lists.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerFfmpegCapabilities")]
pub struct TranscodeWorkerFfmpegCapabilitiesPayload {
    /// Every decoder ffmpeg lists.
    pub(crate) decoders: Vec<TranscodeWorkerCodecPayload>,
    /// Every encoder ffmpeg lists.
    pub(crate) encoders: Vec<TranscodeWorkerCodecPayload>,
    /// The video encoders a pass may name that this ffmpeg has.
    pub(crate) video_encoders: Vec<TranscodeWorkerVideoEncoderDetailPayload>,
    /// The demuxers ffmpeg lists.
    pub(crate) demuxers: Vec<String>,
    /// The muxers ffmpeg lists.
    pub(crate) muxers: Vec<String>,
    /// The filters ffmpeg lists.
    pub(crate) filters: Vec<String>,
    /// The bitstream filters ffmpeg lists.
    pub(crate) bitstream_filters: Vec<String>,
    /// The protocols ffmpeg can read from.
    pub(crate) input_protocols: Vec<String>,
    /// The protocols ffmpeg can write to.
    pub(crate) output_protocols: Vec<String>,
    /// How ffmpeg was built.
    pub(crate) build: TranscodeWorkerFfmpegBuildPayload,
    /// Listings the worker could not read.
    pub(crate) unavailable: Vec<TranscodeWorkerFfmpegListingValue>,
}

/// A GPU the worker found.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerGpuDevice")]
pub struct TranscodeWorkerGpuDevicePayload {
    /// The id the worker gave it, such as `gpu0`.
    pub(crate) id: String,
    /// Families whose probes ran on it.
    pub(crate) families: Vec<TranscodeWorkerHardwareFamilyValue>,
    /// Its maker.
    pub(crate) vendor: TranscodeWorkerGpuVendorValue,
    /// Its PCI vendor id, when the system shows it.
    pub(crate) vendor_id: Option<i32>,
    /// Its PCI device id, when the system shows it.
    pub(crate) device_id: Option<i32>,
    /// The kernel driver bound to it.
    pub(crate) driver: Option<String>,
    /// Hardware encoders whose encode probe passed on it.
    pub(crate) encoders: Vec<String>,
    /// Codecs whose hardware decode probe passed on it.
    pub(crate) decoders: Vec<String>,
}

/// One probe encode or decode on hardware.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerHardwareProbe")]
pub struct TranscodeWorkerHardwareProbePayload {
    /// Whether it encoded or decoded.
    pub(crate) kind: TranscodeWorkerProbeKindValue,
    /// The encoder (`hevc_vaapi`) or decoded codec.
    pub(crate) name: String,
    /// The hardware family it ran on.
    pub(crate) family: TranscodeWorkerHardwareFamilyValue,
    /// The GPU it ran on; null for families that need no device (NVENC,
    /// VideoToolbox, Vulkan).
    pub(crate) device: Option<String>,
    /// Why it failed; null when it passed.
    pub(crate) failure: Option<TranscodeWorkerProbeFailureValue>,
}

/// What a worker's ffmpeg and hardware can do, as it reported at its last
/// check-in.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCapabilities")]
pub struct TranscodeWorkerCapabilitiesPayload {
    /// What the worker's ffmpeg lists and how it was built.
    pub(crate) ffmpeg: TranscodeWorkerFfmpegCapabilitiesPayload,
    /// The hardware decode methods ffmpeg was built with.
    pub(crate) hwaccels: Vec<String>,
    /// The GPUs the worker found.
    pub(crate) devices: Vec<TranscodeWorkerGpuDevicePayload>,
    /// Every hardware probe, passed or not.
    pub(crate) probes: Vec<TranscodeWorkerHardwareProbePayload>,
}
