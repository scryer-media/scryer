//! The link's ffmpeg facts as the worker record keeps them. A worker's
//! check-in and an SSH host's probe both read ffmpeg's listings with the
//! link's reader, and both keep the result through this one conversion.

use scryer_transcode_link::checkin::{
    CodecEntry, FfmpegCapabilities, LibVersion, Licence, Listing, MediaKind,
};
use scryer_transcode_link::messages::HwFamily;

use super::capabilities::{
    WorkerCodec, WorkerFfmpegBuild, WorkerFfmpegCapabilities, WorkerFfmpegLicence,
    WorkerFfmpegListing, WorkerHardwareFamily, WorkerLibVersion, WorkerLibraryVersion,
    WorkerMediaKind, WorkerVideoEncoder, WorkerVideoEncoderDetail,
};

/// What an ffmpeg build can do, as the link's reader found it.
pub fn ffmpeg_capabilities(caps: &FfmpegCapabilities) -> WorkerFfmpegCapabilities {
    WorkerFfmpegCapabilities {
        decoders: caps.decoders.iter().map(codec).collect(),
        encoders: caps.encoders.iter().map(codec).collect(),
        video_encoders: caps
            .video_encoders
            .iter()
            .map(|detail| WorkerVideoEncoderDetail {
                name: detail.name.clone(),
                encoder: video_encoder(detail.encoder),
                hardware: detail.hardware,
                hardware_devices: detail.hardware_devices.clone(),
                pixel_formats: detail.pixel_formats.clone(),
                bit_depths: detail.bit_depths.clone(),
                profiles: detail.profiles.clone(),
                dolby_vision: detail.dolby_vision,
            })
            .collect(),
        demuxers: caps.demuxers.clone(),
        muxers: caps.muxers.clone(),
        filters: caps.filters.clone(),
        bitstream_filters: caps.bitstream_filters.clone(),
        input_protocols: caps.input_protocols.clone(),
        output_protocols: caps.output_protocols.clone(),
        build: WorkerFfmpegBuild {
            configuration: caps.build.configuration.clone(),
            libraries: caps
                .build
                .libraries
                .iter()
                .map(|library| WorkerLibraryVersion {
                    name: library.name.clone(),
                    built: library.built.map(lib_version),
                    linked: library.linked.map(lib_version),
                })
                .collect(),
            licence: match caps.build.licence {
                Licence::Lgpl21OrLater => WorkerFfmpegLicence::Lgpl21OrLater,
                Licence::Lgpl3OrLater => WorkerFfmpegLicence::Lgpl3OrLater,
                Licence::Gpl2OrLater => WorkerFfmpegLicence::Gpl2OrLater,
                Licence::Gpl3OrLater => WorkerFfmpegLicence::Gpl3OrLater,
                Licence::Nonfree => WorkerFfmpegLicence::Nonfree,
                Licence::Unknown => WorkerFfmpegLicence::Unknown,
            },
            compiler: caps.build.compiler.clone(),
        },
        unavailable: caps
            .unavailable
            .iter()
            .map(|listing| match listing {
                Listing::Decoders => WorkerFfmpegListing::Decoders,
                Listing::Encoders => WorkerFfmpegListing::Encoders,
                Listing::EncoderHelp => WorkerFfmpegListing::EncoderHelp,
                Listing::Hwaccels => WorkerFfmpegListing::Hwaccels,
                Listing::Demuxers => WorkerFfmpegListing::Demuxers,
                Listing::Muxers => WorkerFfmpegListing::Muxers,
                Listing::Filters => WorkerFfmpegListing::Filters,
                Listing::BitstreamFilters => WorkerFfmpegListing::BitstreamFilters,
                Listing::Protocols => WorkerFfmpegListing::Protocols,
                Listing::BuildConf => WorkerFfmpegListing::BuildConf,
                Listing::Unknown => WorkerFfmpegListing::Unknown,
            })
            .collect(),
    }
}

fn codec(entry: &CodecEntry) -> WorkerCodec {
    WorkerCodec {
        name: entry.name.clone(),
        kind: match entry.kind {
            MediaKind::Video => WorkerMediaKind::Video,
            MediaKind::Audio => WorkerMediaKind::Audio,
            MediaKind::Subtitle => WorkerMediaKind::Subtitle,
            MediaKind::Data => WorkerMediaKind::Data,
            MediaKind::Attachment => WorkerMediaKind::Attachment,
            MediaKind::Unknown => WorkerMediaKind::Unknown,
        },
        frame_threads: entry.frame_threads,
        slice_threads: entry.slice_threads,
        experimental: entry.experimental,
        hardware: entry.hardware,
        family: entry.family.map(family),
        codec: entry.codec.clone(),
        description: entry.description.clone(),
    }
}

pub fn family(value: HwFamily) -> WorkerHardwareFamily {
    match value {
        HwFamily::Vaapi => WorkerHardwareFamily::Vaapi,
        HwFamily::Qsv => WorkerHardwareFamily::Qsv,
        HwFamily::Nvenc => WorkerHardwareFamily::Nvenc,
        HwFamily::Videotoolbox => WorkerHardwareFamily::Videotoolbox,
        HwFamily::Vulkan => WorkerHardwareFamily::Vulkan,
        HwFamily::Amf => WorkerHardwareFamily::Amf,
        HwFamily::Unknown => WorkerHardwareFamily::Unknown,
    }
}

fn video_encoder(value: scryer_transcode_command::VideoEncoder) -> WorkerVideoEncoder {
    use scryer_transcode_command::VideoEncoder as E;
    match value {
        E::SvtAv1 => WorkerVideoEncoder::SvtAv1,
        E::Aom => WorkerVideoEncoder::Aom,
        E::X265 => WorkerVideoEncoder::X265,
        E::Av1Vaapi => WorkerVideoEncoder::Av1Vaapi,
        E::HevcVaapi => WorkerVideoEncoder::HevcVaapi,
        E::Av1Qsv => WorkerVideoEncoder::Av1Qsv,
        E::HevcQsv => WorkerVideoEncoder::HevcQsv,
        E::Av1Nvenc => WorkerVideoEncoder::Av1Nvenc,
        E::HevcNvenc => WorkerVideoEncoder::HevcNvenc,
        E::HevcVideotoolbox => WorkerVideoEncoder::HevcVideotoolbox,
        E::Av1Vulkan => WorkerVideoEncoder::Av1Vulkan,
        E::HevcVulkan => WorkerVideoEncoder::HevcVulkan,
        E::Av1Amf => WorkerVideoEncoder::Av1Amf,
        E::HevcAmf => WorkerVideoEncoder::HevcAmf,
        E::X264 => WorkerVideoEncoder::X264,
        E::H264Vaapi => WorkerVideoEncoder::H264Vaapi,
        E::H264Qsv => WorkerVideoEncoder::H264Qsv,
        E::H264Nvenc => WorkerVideoEncoder::H264Nvenc,
        E::H264Videotoolbox => WorkerVideoEncoder::H264Videotoolbox,
        E::H264Vulkan => WorkerVideoEncoder::H264Vulkan,
        E::H264Amf => WorkerVideoEncoder::H264Amf,
        E::Unknown => WorkerVideoEncoder::Unknown,
    }
}

fn lib_version(value: LibVersion) -> WorkerLibVersion {
    WorkerLibVersion {
        major: value.major,
        minor: value.minor,
        micro: value.micro,
    }
}
