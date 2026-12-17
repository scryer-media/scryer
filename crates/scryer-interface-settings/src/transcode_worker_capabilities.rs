//! What a transcode worker's ffmpeg and hardware can do, as GraphQL types
//! that mirror the worker's report.

use async_graphql::{Enum, SimpleObject};
use scryer_application::transcoding::workers::capabilities as domain;

/// What kind of stream a codec handles.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerMediaKind",
    remote = "domain::WorkerMediaKind",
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
    remote = "domain::WorkerHardwareFamily",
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
    remote = "domain::WorkerVideoEncoder",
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
    remote = "domain::WorkerFfmpegLicence",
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
    remote = "domain::WorkerFfmpegListing",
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
    remote = "domain::WorkerGpuVendor",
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
    remote = "domain::WorkerProbeKind",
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
    remote = "domain::WorkerProbeFailure",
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
    name: String,
    /// The kind of stream it handles.
    kind: TranscodeWorkerMediaKindValue,
    /// Whether it supports frame threading.
    frame_threads: bool,
    /// Whether it supports slice threading.
    slice_threads: bool,
    /// Whether ffmpeg marks it experimental.
    experimental: bool,
    /// Whether it runs on hardware.
    hardware: bool,
    /// Its hardware family, when it has one.
    family: Option<TranscodeWorkerHardwareFamilyValue>,
    /// The codec it handles, when ffmpeg names one.
    codec: Option<String>,
    /// ffmpeg's description of it.
    description: String,
}

impl From<domain::WorkerCodec> for TranscodeWorkerCodecPayload {
    fn from(value: domain::WorkerCodec) -> Self {
        Self {
            name: value.name,
            kind: value.kind.into(),
            frame_threads: value.frame_threads,
            slice_threads: value.slice_threads,
            experimental: value.experimental,
            hardware: value.hardware,
            family: value.family.map(Into::into),
            codec: value.codec,
            description: value.description,
        }
    }
}

/// What one of the video encoders a pass may name supports.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerVideoEncoderDetail")]
pub struct TranscodeWorkerVideoEncoderDetailPayload {
    /// ffmpeg's name for it.
    name: String,
    /// The encoder this is.
    encoder: TranscodeWorkerVideoEncoderValue,
    /// Whether it runs on hardware.
    hardware: bool,
    /// The hardware device types it takes.
    hardware_devices: Vec<String>,
    /// The pixel formats it accepts.
    pixel_formats: Vec<String>,
    /// The bit depths it can encode.
    bit_depths: Vec<i32>,
    /// The profiles it offers.
    profiles: Vec<String>,
}

impl From<domain::WorkerVideoEncoderDetail> for TranscodeWorkerVideoEncoderDetailPayload {
    fn from(value: domain::WorkerVideoEncoderDetail) -> Self {
        Self {
            name: value.name,
            encoder: value.encoder.into(),
            hardware: value.hardware,
            hardware_devices: value.hardware_devices,
            pixel_formats: value.pixel_formats,
            bit_depths: value.bit_depths.into_iter().map(i32::from).collect(),
            profiles: value.profiles,
        }
    }
}

/// A library version.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerLibVersion")]
pub struct TranscodeWorkerLibVersionPayload {
    /// The major version.
    major: i64,
    /// The minor version.
    minor: i64,
    /// The micro version.
    micro: i64,
}

impl From<domain::WorkerLibVersion> for TranscodeWorkerLibVersionPayload {
    fn from(value: domain::WorkerLibVersion) -> Self {
        Self {
            major: i64::from(value.major),
            minor: i64::from(value.minor),
            micro: i64::from(value.micro),
        }
    }
}

/// One of ffmpeg's libraries.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerLibraryVersion")]
pub struct TranscodeWorkerLibraryVersionPayload {
    /// The library's name, such as `libavcodec`.
    name: String,
    /// The version ffmpeg was built against.
    built: Option<TranscodeWorkerLibVersionPayload>,
    /// The version it runs with.
    linked: Option<TranscodeWorkerLibVersionPayload>,
}

impl From<domain::WorkerLibraryVersion> for TranscodeWorkerLibraryVersionPayload {
    fn from(value: domain::WorkerLibraryVersion) -> Self {
        Self {
            name: value.name,
            built: value.built.map(Into::into),
            linked: value.linked.map(Into::into),
        }
    }
}

/// How the worker's ffmpeg was built.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerFfmpegBuild")]
pub struct TranscodeWorkerFfmpegBuildPayload {
    /// Its configure flags.
    configuration: Vec<String>,
    /// The versions of ffmpeg's libraries.
    libraries: Vec<TranscodeWorkerLibraryVersionPayload>,
    /// The licence the build is under.
    licence: TranscodeWorkerFfmpegLicenceValue,
    /// The compiler it was built with, when ffmpeg names it.
    compiler: Option<String>,
}

impl From<domain::WorkerFfmpegBuild> for TranscodeWorkerFfmpegBuildPayload {
    fn from(value: domain::WorkerFfmpegBuild) -> Self {
        Self {
            configuration: value.configuration,
            libraries: value.libraries.into_iter().map(Into::into).collect(),
            licence: value.licence.into(),
            compiler: value.compiler,
        }
    }
}

/// Everything the worker's ffmpeg lists.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerFfmpegCapabilities")]
pub struct TranscodeWorkerFfmpegCapabilitiesPayload {
    /// Every decoder ffmpeg lists.
    decoders: Vec<TranscodeWorkerCodecPayload>,
    /// Every encoder ffmpeg lists.
    encoders: Vec<TranscodeWorkerCodecPayload>,
    /// The video encoders a pass may name that this ffmpeg has.
    video_encoders: Vec<TranscodeWorkerVideoEncoderDetailPayload>,
    /// The demuxers ffmpeg lists.
    demuxers: Vec<String>,
    /// The muxers ffmpeg lists.
    muxers: Vec<String>,
    /// The filters ffmpeg lists.
    filters: Vec<String>,
    /// The bitstream filters ffmpeg lists.
    bitstream_filters: Vec<String>,
    /// The protocols ffmpeg can read from.
    input_protocols: Vec<String>,
    /// The protocols ffmpeg can write to.
    output_protocols: Vec<String>,
    /// How ffmpeg was built.
    build: TranscodeWorkerFfmpegBuildPayload,
    /// Listings the worker could not read.
    unavailable: Vec<TranscodeWorkerFfmpegListingValue>,
}

impl From<domain::WorkerFfmpegCapabilities> for TranscodeWorkerFfmpegCapabilitiesPayload {
    fn from(value: domain::WorkerFfmpegCapabilities) -> Self {
        let codecs = |list: Vec<domain::WorkerCodec>| list.into_iter().map(Into::into).collect();
        Self {
            decoders: codecs(value.decoders),
            encoders: codecs(value.encoders),
            video_encoders: value.video_encoders.into_iter().map(Into::into).collect(),
            demuxers: value.demuxers,
            muxers: value.muxers,
            filters: value.filters,
            bitstream_filters: value.bitstream_filters,
            input_protocols: value.input_protocols,
            output_protocols: value.output_protocols,
            build: value.build.into(),
            unavailable: value.unavailable.into_iter().map(Into::into).collect(),
        }
    }
}

/// A GPU the worker found.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerGpuDevice")]
pub struct TranscodeWorkerGpuDevicePayload {
    /// The id the worker gave it, such as `gpu0`.
    id: String,
    /// Families whose probes ran on it.
    families: Vec<TranscodeWorkerHardwareFamilyValue>,
    /// Its maker.
    vendor: TranscodeWorkerGpuVendorValue,
    /// Its PCI vendor id, when the system shows it.
    vendor_id: Option<i32>,
    /// Its PCI device id, when the system shows it.
    device_id: Option<i32>,
    /// The kernel driver bound to it.
    driver: Option<String>,
    /// Hardware encoders whose encode probe passed on it.
    encoders: Vec<String>,
    /// Codecs whose hardware decode probe passed on it.
    decoders: Vec<String>,
}

impl From<domain::WorkerGpuDevice> for TranscodeWorkerGpuDevicePayload {
    fn from(value: domain::WorkerGpuDevice) -> Self {
        Self {
            id: value.id,
            families: value.families.into_iter().map(Into::into).collect(),
            vendor: value.vendor.into(),
            vendor_id: value.vendor_id.map(i32::from),
            device_id: value.device_id.map(i32::from),
            driver: value.driver,
            encoders: value.encoders,
            decoders: value.decoders,
        }
    }
}

/// One probe encode or decode on hardware.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerHardwareProbe")]
pub struct TranscodeWorkerHardwareProbePayload {
    /// Whether it encoded or decoded.
    kind: TranscodeWorkerProbeKindValue,
    /// The encoder (`hevc_vaapi`) or decoded codec.
    name: String,
    /// The hardware family it ran on.
    family: TranscodeWorkerHardwareFamilyValue,
    /// The GPU it ran on; null for families that need no device (NVENC,
    /// VideoToolbox, Vulkan).
    device: Option<String>,
    /// Why it failed; null when it passed.
    failure: Option<TranscodeWorkerProbeFailureValue>,
}

impl From<domain::WorkerHardwareProbe> for TranscodeWorkerHardwareProbePayload {
    fn from(value: domain::WorkerHardwareProbe) -> Self {
        Self {
            kind: value.kind.into(),
            name: value.name,
            family: value.family.into(),
            device: value.device,
            failure: value.failure.map(Into::into),
        }
    }
}

/// What a worker's ffmpeg and hardware can do, as it reported at its last
/// check-in.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCapabilities")]
pub struct TranscodeWorkerCapabilitiesPayload {
    /// What the worker's ffmpeg lists and how it was built.
    ffmpeg: TranscodeWorkerFfmpegCapabilitiesPayload,
    /// The hardware decode methods ffmpeg was built with.
    hwaccels: Vec<String>,
    /// The GPUs the worker found.
    devices: Vec<TranscodeWorkerGpuDevicePayload>,
    /// Every hardware probe, passed or not.
    probes: Vec<TranscodeWorkerHardwareProbePayload>,
}

impl From<domain::WorkerCapabilities> for TranscodeWorkerCapabilitiesPayload {
    fn from(value: domain::WorkerCapabilities) -> Self {
        Self {
            ffmpeg: value.ffmpeg.into(),
            hwaccels: value.hwaccels,
            devices: value.devices.into_iter().map(Into::into).collect(),
            probes: value.probes.into_iter().map(Into::into).collect(),
        }
    }
}
