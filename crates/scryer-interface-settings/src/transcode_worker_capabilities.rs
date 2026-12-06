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
    Video,
    Audio,
    Subtitle,
    Data,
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
    Vaapi,
    Qsv,
    Nvenc,
    Videotoolbox,
    Vulkan,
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
    #[graphql(name = "SVT_AV1")]
    SvtAv1,
    Aom,
    #[graphql(name = "X265")]
    X265,
    #[graphql(name = "AV1_VAAPI")]
    Av1Vaapi,
    HevcVaapi,
    #[graphql(name = "AV1_QSV")]
    Av1Qsv,
    HevcQsv,
    #[graphql(name = "AV1_NVENC")]
    Av1Nvenc,
    HevcNvenc,
    HevcVideotoolbox,
    #[graphql(name = "AV1_VULKAN")]
    Av1Vulkan,
    HevcVulkan,
    #[graphql(name = "AV1_AMF")]
    Av1Amf,
    HevcAmf,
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
    #[graphql(name = "LGPL21_OR_LATER")]
    Lgpl21OrLater,
    #[graphql(name = "LGPL3_OR_LATER")]
    Lgpl3OrLater,
    #[graphql(name = "GPL2_OR_LATER")]
    Gpl2OrLater,
    #[graphql(name = "GPL3_OR_LATER")]
    Gpl3OrLater,
    /// Built with `--enable-nonfree`: it may not be redistributed.
    Nonfree,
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
    Intel,
    Amd,
    Nvidia,
    Apple,
    Qualcomm,
    Arm,
    /// A virtual GPU.
    Virtio,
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
    Encode,
    Decode,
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
    Unknown,
}

/// One decoder or encoder the worker's ffmpeg lists.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCodec")]
pub struct TranscodeWorkerCodecPayload {
    name: String,
    kind: TranscodeWorkerMediaKindValue,
    frame_threads: bool,
    slice_threads: bool,
    experimental: bool,
    /// Whether it runs on hardware.
    hardware: bool,
    /// Its hardware family, when it has one.
    family: Option<TranscodeWorkerHardwareFamilyValue>,
    /// The codec it handles, when ffmpeg names one.
    codec: Option<String>,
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
    encoder: TranscodeWorkerVideoEncoderValue,
    hardware: bool,
    /// The hardware device types it takes.
    hardware_devices: Vec<String>,
    pixel_formats: Vec<String>,
    bit_depths: Vec<i32>,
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
    major: i64,
    minor: i64,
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
    libraries: Vec<TranscodeWorkerLibraryVersionPayload>,
    licence: TranscodeWorkerFfmpegLicenceValue,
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
    decoders: Vec<TranscodeWorkerCodecPayload>,
    encoders: Vec<TranscodeWorkerCodecPayload>,
    /// The video encoders a pass may name that this ffmpeg has.
    video_encoders: Vec<TranscodeWorkerVideoEncoderDetailPayload>,
    demuxers: Vec<String>,
    muxers: Vec<String>,
    filters: Vec<String>,
    bitstream_filters: Vec<String>,
    input_protocols: Vec<String>,
    output_protocols: Vec<String>,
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
    kind: TranscodeWorkerProbeKindValue,
    /// The encoder (`hevc_vaapi`) or decoded codec.
    name: String,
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
    ffmpeg: TranscodeWorkerFfmpegCapabilitiesPayload,
    /// The hardware decode methods ffmpeg was built with.
    hwaccels: Vec<String>,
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
