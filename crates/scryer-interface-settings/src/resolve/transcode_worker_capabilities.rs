use crate::transcode_worker_capabilities::*;
use scryer_application::transcoding::workers::capabilities as app_capabilities;

impl From<app_capabilities::WorkerCodec> for TranscodeWorkerCodecPayload {
    fn from(value: app_capabilities::WorkerCodec) -> Self {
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

impl From<app_capabilities::WorkerVideoEncoderDetail> for TranscodeWorkerVideoEncoderDetailPayload {
    fn from(value: app_capabilities::WorkerVideoEncoderDetail) -> Self {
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

impl From<app_capabilities::WorkerLibVersion> for TranscodeWorkerLibVersionPayload {
    fn from(value: app_capabilities::WorkerLibVersion) -> Self {
        Self {
            major: i64::from(value.major),
            minor: i64::from(value.minor),
            micro: i64::from(value.micro),
        }
    }
}

impl From<app_capabilities::WorkerLibraryVersion> for TranscodeWorkerLibraryVersionPayload {
    fn from(value: app_capabilities::WorkerLibraryVersion) -> Self {
        Self {
            name: value.name,
            built: value.built.map(Into::into),
            linked: value.linked.map(Into::into),
        }
    }
}

impl From<app_capabilities::WorkerFfmpegBuild> for TranscodeWorkerFfmpegBuildPayload {
    fn from(value: app_capabilities::WorkerFfmpegBuild) -> Self {
        Self {
            configuration: value.configuration,
            libraries: value.libraries.into_iter().map(Into::into).collect(),
            licence: value.licence.into(),
            compiler: value.compiler,
        }
    }
}

impl From<app_capabilities::WorkerFfmpegCapabilities> for TranscodeWorkerFfmpegCapabilitiesPayload {
    fn from(value: app_capabilities::WorkerFfmpegCapabilities) -> Self {
        let codecs =
            |list: Vec<app_capabilities::WorkerCodec>| list.into_iter().map(Into::into).collect();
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

impl From<app_capabilities::WorkerGpuDevice> for TranscodeWorkerGpuDevicePayload {
    fn from(value: app_capabilities::WorkerGpuDevice) -> Self {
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

impl From<app_capabilities::WorkerHardwareProbe> for TranscodeWorkerHardwareProbePayload {
    fn from(value: app_capabilities::WorkerHardwareProbe) -> Self {
        Self {
            kind: value.kind.into(),
            name: value.name,
            family: value.family.into(),
            device: value.device,
            failure: value.failure.map(Into::into),
        }
    }
}

impl From<app_capabilities::WorkerCapabilities> for TranscodeWorkerCapabilitiesPayload {
    fn from(value: app_capabilities::WorkerCapabilities) -> Self {
        Self {
            ffmpeg: value.ffmpeg.into(),
            hwaccels: value.hwaccels,
            devices: value.devices.into_iter().map(Into::into).collect(),
            probes: value.probes.into_iter().map(Into::into).collect(),
        }
    }
}
