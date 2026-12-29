//! What a job will encode, composed once when it is queued from the media
//! file's analysis and the profile, and the pass made from it once a worker
//! is chosen.
//!
//! A plan is stored with the job, so the job runs as it was queued even if
//! the profile changes later. Video is AV1, HEVC or H.264 and output is always
//! Matroska. Defaults favour quality. A profile setting a pass cannot carry
//! out is refused with [`refusal::JobReason::SettingUnsupported`] and the setting's
//! name, never dropped quietly.

use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind};
use scryer_transcode_command::codes as command_codes;
use serde::{Deserialize, Serialize};

use super::notice::{self, PlanNotice};
use super::refusal;
use crate::transcode_profiles::not_carried_out;
use crate::transcode_profiles::{
    TranscodeAudio, TranscodeAudioAction, TranscodeAudioChannels, TranscodeAudioLanguages,
    TranscodeBitDepth, TranscodeEffort, TranscodeHardware, TranscodeHdr, TranscodeLosslessAudio,
    TranscodeProfile, TranscodeQualityPreset, TranscodeResolution, TranscodeVideo,
    TranscodeVideoFormat,
};
use crate::transcoding::workers::WorkerCheckIn;
use crate::transcoding::workers::capabilities::WorkerFfmpegCapabilities;
use crate::{AppError, AppResult, RefusalFact};
use std::collections::{BTreeMap, BTreeSet};

/// A source container a pass reads, by the demuxer it pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedSourceFormat {
    Matroska,
    Mov,
    Mpegts,
    Avi,
    Flv,
    Asf,
    Ogg,
    Mxf,
    Mpeg,
}

impl PlannedSourceFormat {
    /// The source format for a container name the analysis reports.
    pub fn from_container(name: &str) -> Option<Self> {
        Some(match name {
            "matroska" | "webm" | "matroska,webm" => Self::Matroska,
            "mp4" | "mov" | "m4v" | "3gp" | "mov,mp4,m4a,3gp,3g2,mj2" => Self::Mov,
            "mpegts" => Self::Mpegts,
            "avi" => Self::Avi,
            "flv" => Self::Flv,
            "asf" => Self::Asf,
            "ogg" | "ogm" => Self::Ogg,
            "mxf" => Self::Mxf,
            "mpeg" => Self::Mpeg,
            _ => return None,
        })
    }

    /// Whether a pass names this format's streams by their container id
    /// (MP4/MOV track id, MPEG-TS PID) rather than by position.
    pub fn addressable_by_id(self) -> bool {
        matches!(self, Self::Mov | Self::Mpegts)
    }
}

/// A video encoder a pass may name: AV1, HEVC and H.264.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedEncoder {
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
}

impl PlannedEncoder {
    pub const ALL: [Self; 21] = [
        Self::SvtAv1,
        Self::Aom,
        Self::X265,
        Self::Av1Vaapi,
        Self::HevcVaapi,
        Self::Av1Qsv,
        Self::HevcQsv,
        Self::Av1Nvenc,
        Self::HevcNvenc,
        Self::HevcVideotoolbox,
        Self::Av1Vulkan,
        Self::HevcVulkan,
        Self::Av1Amf,
        Self::HevcAmf,
        Self::X264,
        Self::H264Vaapi,
        Self::H264Qsv,
        Self::H264Nvenc,
        Self::H264Videotoolbox,
        Self::H264Vulkan,
        Self::H264Amf,
    ];

    /// Hardware encoders in the order they are preferred.
    const HARDWARE_ORDER: [Self; 17] = [
        Self::Av1Nvenc,
        Self::HevcNvenc,
        Self::H264Nvenc,
        Self::Av1Qsv,
        Self::HevcQsv,
        Self::H264Qsv,
        Self::Av1Vaapi,
        Self::HevcVaapi,
        Self::H264Vaapi,
        Self::Av1Amf,
        Self::HevcAmf,
        Self::H264Amf,
        Self::HevcVideotoolbox,
        Self::H264Videotoolbox,
        Self::Av1Vulkan,
        Self::HevcVulkan,
        Self::H264Vulkan,
    ];

    /// Software encoders in the order they are preferred.
    const SOFTWARE_ORDER: [Self; 4] = [Self::SvtAv1, Self::Aom, Self::X265, Self::X264];
    /// The order for a small file ([`tries_aom_first`]): libaom first.
    const SMALL_FILE_SOFTWARE_ORDER: [Self; 4] = [Self::Aom, Self::SvtAv1, Self::X265, Self::X264];

    /// ffmpeg's name for the encoder, as a worker's check-in lists it.
    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            Self::SvtAv1 => "libsvtav1",
            Self::Aom => "libaom-av1",
            Self::X265 => "libx265",
            Self::Av1Vaapi => "av1_vaapi",
            Self::HevcVaapi => "hevc_vaapi",
            Self::Av1Qsv => "av1_qsv",
            Self::HevcQsv => "hevc_qsv",
            Self::Av1Nvenc => "av1_nvenc",
            Self::HevcNvenc => "hevc_nvenc",
            Self::HevcVideotoolbox => "hevc_videotoolbox",
            Self::Av1Vulkan => "av1_vulkan",
            Self::HevcVulkan => "hevc_vulkan",
            Self::Av1Amf => "av1_amf",
            Self::HevcAmf => "hevc_amf",
            Self::X264 => "libx264",
            Self::H264Vaapi => "h264_vaapi",
            Self::H264Qsv => "h264_qsv",
            Self::H264Nvenc => "h264_nvenc",
            Self::H264Videotoolbox => "h264_videotoolbox",
            Self::H264Vulkan => "h264_vulkan",
            Self::H264Amf => "h264_amf",
        }
    }

    pub fn from_ffmpeg_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|encoder| encoder.ffmpeg_name() == name)
    }

    pub fn is_software(self) -> bool {
        matches!(self, Self::SvtAv1 | Self::Aom | Self::X265 | Self::X264)
    }

    pub fn is_nvenc(self) -> bool {
        matches!(self, Self::Av1Nvenc | Self::HevcNvenc | Self::H264Nvenc)
    }

    /// Whether the encoder keeps a maximum bit rate only over a buffer, and
    /// takes an odd-sized 4:2:0 picture only cropped: x265 and x264.
    pub fn is_x26x(self) -> bool {
        matches!(self, Self::X265 | Self::X264)
    }

    /// Whether a pass may ask the encoder to carry the source's Dolby
    /// Vision: the AV1 software encoders, which write it as profile 10, and
    /// x265, which writes profile 5 or 8. The hardware encoders have no
    /// option for it.
    pub fn writes_dolby_vision(self) -> bool {
        matches!(self, Self::SvtAv1 | Self::Aom | Self::X265)
    }

    /// Whether the encoder keeps a maximum bit rate, with or without a
    /// rate-control buffer: x265 and x264 by their VBV, SVT-AV1 as a capped
    /// rate factor (it has no buffer for one), libaom in constrained quality
    /// mode and NVENC by its maximum rate.
    pub fn keeps_rate_cap(self, buffer: bool) -> bool {
        match self {
            Self::X265 | Self::X264 | Self::Aom => true,
            Self::SvtAv1 => !buffer,
            encoder => encoder.is_nvenc(),
        }
    }

    pub fn format(self) -> TranscodeVideoFormat {
        match self {
            Self::X265
            | Self::HevcVaapi
            | Self::HevcQsv
            | Self::HevcNvenc
            | Self::HevcVideotoolbox
            | Self::HevcVulkan
            | Self::HevcAmf => TranscodeVideoFormat::Hevc,
            Self::X264
            | Self::H264Vaapi
            | Self::H264Qsv
            | Self::H264Nvenc
            | Self::H264Videotoolbox
            | Self::H264Vulkan
            | Self::H264Amf => TranscodeVideoFormat::H264,
            _ => TranscodeVideoFormat::Av1,
        }
    }
}

/// x265's speed presets, which x264 shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum X265Preset {
    Ultrafast,
    Superfast,
    Veryfast,
    Faster,
    Fast,
    Medium,
    Slow,
    Slower,
    Veryslow,
    Placebo,
}

/// A speed preset in the chosen encoder's own scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PassPreset {
    SvtAv1 { level: u8 },
    Aom { cpu_used: u8 },
    X265 { speed: X265Preset },
    Nvenc { level: u8 },
    X264 { speed: X265Preset },
}

/// How the encoder spends bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PassRate {
    Crf {
        value: u8,
    },
    Cq {
        value: u8,
    },
    /// A hardware encoder's own constant quality, on its own scale.
    Quality {
        value: u8,
    },
    Bitrate {
        bits_per_second: u32,
    },
}

/// The quality the profile asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlannedQuality {
    Preset {
        preset: TranscodeQualityPreset,
    },
    /// 1 to 10, higher is better and larger.
    Scale {
        value: u8,
    },
    /// An Expert rate factor, used as the encoder's own CRF or CQ.
    Factor {
        value: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedPrimaries {
    Bt709,
    Bt2020,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedTransfer {
    Bt709,
    Smpte2084,
    AribStdB67,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedMatrix {
    Bt709,
    Bt2020Nc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedRange {
    Tv,
    Pc,
}

/// The source's colour description, carried into the encode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedColour {
    pub primaries: Option<PlannedPrimaries>,
    pub transfer: Option<PlannedTransfer>,
    pub matrix: Option<PlannedMatrix>,
    pub range: Option<PlannedRange>,
}

/// HDR10 static metadata: chromaticities in 1/50000, luminance in 1/10000
/// cd/m², light levels in cd/m².
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedHdr {
    pub mastering: Option<PlannedMastering>,
    pub content_light: Option<[u16; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedMastering {
    pub red: [u16; 2],
    pub green: [u16; 2],
    pub blue: [u16; 2],
    pub white: [u16; 2],
    pub max_luminance: u32,
    pub min_luminance: u32,
}

/// The size a picture is scaled to: both sides even, within the profile's
/// resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlannedScale {
    pub width: u32,
    pub height: u32,
}

/// The transfer of an HDR picture a tone map reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedTonemapSource {
    /// SMPTE ST 2084: HDR10, and the HDR10 base of Dolby Vision 7 and 8.1.
    Pq,
    /// ARIB STD-B67.
    Hlg,
}

/// A source whose pictures may be interlaced or telecined: the worker
/// samples them before the encode and treats them by what it finds. A hard
/// telecine is inverse telecined to film rate; interlaced or mixed
/// pictures are deinterlaced into one frame per field; progressive
/// pictures are left alone. A soft telecine, film flagged to be shown at
/// 30000/1001, is given film's rate by a worker that is asked for it
/// ([`Self::film_rate`]) when every one of its frames fits it.
///
/// What asking costs: the samples (at most about 3,600 decoded frames), and
/// one software decode of the whole source only when the samples say soft
/// telecine, ended at the first frame that does not fit and by the worker's
/// own bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlannedFields {
    /// The source's duration, which places the samples.
    pub duration_us: u64,
    /// The pictures are whole frames, and only film's rate is asked about:
    /// a DVD's film and its video both read this way, because the analysis
    /// does not count the flags that repeat a field. An executor that cannot
    /// answer encodes the pictures as they are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub film_only: bool,
    /// The current run asks for film's rate: chosen for the run's executor
    /// by [`note_encoder`], and left as it was once a treatment is
    /// [`found`](Self::found).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub film_rate: bool,
    /// What the job's first pass to sample the pictures found. Every later
    /// pass of the job (a resume, a retry, another machine) takes this
    /// treatment instead of sampling again, so all of the job's segments
    /// are treated alike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<FoundFields>,
}

impl PlannedFields {
    /// Pictures of a source `duration_us` long to sample, nothing found of
    /// them yet.
    pub fn sampled(duration_us: u64) -> Self {
        Self {
            duration_us,
            film_only: false,
            film_rate: false,
            found: None,
        }
    }

    /// The treatment a pass before this one found; `None` when nothing was,
    /// or one this version does not know.
    pub fn known(&self) -> Option<FieldTreatment> {
        self.found
            .map(|found| found.treatment)
            .filter(|treatment| *treatment != FieldTreatment::Unknown)
    }

    /// Whether the pass treats the pictures' fields: it samples them, or a
    /// pass before it found a treatment.
    pub fn treats(&self) -> bool {
        match self.known() {
            Some(treatment) => treatment != FieldTreatment::None,
            None => self.film_rate || !self.film_only,
        }
    }

    /// Whether only an executor that can treat fields runs the plan,
    /// whatever an earlier run was asked.
    pub fn needs_treating(&self) -> bool {
        match self.known() {
            Some(treatment) => treatment != FieldTreatment::None,
            None => !self.film_only,
        }
    }

    /// Whether the pass's samples are still to say if the source goes to
    /// film's rate. Two runs that each asked may answer differently: the
    /// read of every frame has a time bound.
    pub fn film_rate_open(&self) -> bool {
        self.film_rate && self.known().is_none()
    }

    /// These fields for a run that asks for film's rate as `film_rate` says;
    /// unchanged once a treatment is found.
    fn asking(self, film_rate: bool) -> Self {
        match self.known() {
            Some(_) => self,
            None => Self { film_rate, ..self },
        }
    }

    /// These fields for a comparison, which keeps its copy's times and so
    /// does not ask for film's rate; `None` when nothing else was asked.
    pub fn for_comparison(self) -> Option<Self> {
        let fields = self.asking(false);
        fields.treats().then_some(fields)
    }

    /// Keep what a pass's samples found, unless a pass before it already
    /// did. Whether the plan changed.
    pub fn keep_found(&mut self, found: FoundFields) -> bool {
        if self
            .found
            .is_some_and(|kept| kept.treatment != FieldTreatment::Unknown)
            || found.treatment == FieldTreatment::Unknown
        {
            return false;
        }
        self.found = Some(found);
        true
    }
}

/// What a pass's samples found the source's pictures to be, and the
/// treatment its worker gave them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FoundFields {
    pub class: crate::transcoding::record::FieldsOutcome,
    pub treatment: FieldTreatment,
    /// Whether a soft telecine went to film's rate, when the pass asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub film_rate: Option<crate::transcoding::record::FilmRateOutcome>,
}

/// A treatment of a source's fields, named so a later pass repeats it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum FieldTreatment {
    /// Whole frames: left as they are.
    None,
    /// Deinterlaced into one frame per field.
    Deinterlace,
    /// Inverse telecined to film rate, its film frames counted from the
    /// source's first frame at `first_frame_us`.
    InverseTelecine { first_frame_us: u64 },
    /// Film flagged for 3:2 pulldown, its frames set to film rate from the
    /// source's first frame at `first_frame_us`.
    FilmRate { first_frame_us: u64 },
    /// A treatment this version does not know: the pass samples again.
    #[serde(other)]
    Unknown,
}

/// An HDR picture tone mapped to SDR before the encoder, after any scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlannedTonemap {
    pub source: PlannedTonemapSource,
    /// The brightest the source gets, in cd/m²: its MaxCLL, else its
    /// mastering display's peak, within [`TONEMAP_PEAK_NITS`]; `None`
    /// when it states neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_nits: Option<u16>,
}

/// The peaks a tone map takes, in cd/m².
pub const TONEMAP_PEAK_NITS: std::ops::RangeInclusive<u16> =
    scryer_transcode_command::MIN_TONEMAP_PEAK_NITS
        ..=scryer_transcode_command::MAX_TONEMAP_PEAK_NITS;

/// The video encode a plan asks for, before an encoder is chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedVideo {
    /// The source stream encoded.
    pub stream: u32,
    pub format: TranscodeVideoFormat,
    pub hardware: TranscodeHardware,
    /// The Expert profile's encoder; the only one the job runs on.
    pub pinned_encoder: Option<PlannedEncoder>,
    pub quality: PlannedQuality,
    pub effort: TranscodeEffort,
    /// The Expert profile's preset, in the pinned encoder's own words.
    pub preset: Option<PassPreset>,
    pub film_grain: Option<u8>,
    pub key_interval: Option<u32>,
    /// The source video's bit rate, for encoders that take a bit rate.
    pub source_bits_per_second: Option<u64>,
    pub source_pixels: Option<u64>,
    /// The picture's pixels times the source's frame rate, where the
    /// source states or shows one.
    pub source_pixels_per_second: Option<u64>,
    pub colour: Option<PlannedColour>,
    pub hdr: Option<PlannedHdr>,
    /// The depth the encode writes.
    pub bit_depth: PlannedBitDepth,
    /// The source video's bit depth, when the analysis read it.
    pub source_bit_depth: Option<u8>,
    /// The source picture's width or height is odd. x265 cannot encode
    /// that, so a pass with x265 crops it to an even size.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub odd_size: bool,
    /// The size the pass scales the picture down to, by the profile's
    /// resolution; `None` encodes the source's own size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<PlannedScale>,
    /// Convert the source's HDR picture to SDR: the profile writes SDR. The
    /// encode then states no colour, HDR metadata or Dolby Vision of its
    /// own; the worker tags it BT.709.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tonemap: Option<PlannedTonemap>,
    /// Sample the source's pictures and treat their fields before the
    /// scale: its stream declares interlaced pictures, or the analysis
    /// found some. Only a worker whose ffmpeg has the field filters runs
    /// the pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<PlannedFields>,
    /// The Expert profile's maximum bit rate; only an encoder that keeps it
    /// is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_cap: Option<PlannedRateCap>,
    /// Carry the source's Dolby Vision into the encode, as the profile
    /// [`PlannedVideo::dolby_vision_profile`] names: only an encoder that
    /// writes it is chosen, and the output must have it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dolby_vision: bool,
    /// The Dolby Vision source is profile 5, whose base layer is an IPT
    /// picture no player shows without Dolby Vision. An HEVC encode writes
    /// profile 5 again, so it states no colour or HDR10 metadata of its
    /// own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dolby_vision_ipt: bool,
    /// The HRD an x265 Dolby Vision encode keeps, from the output's size
    /// and frame rate (see [`dolby_vision_hrd`]). x265 writes its Dolby
    /// Vision profiles only over a VBV; the rate factor still decides the
    /// size beneath it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dolby_vision_hrd: Option<PlannedRateCap>,
    /// The Dolby Vision source is dual layer (profile 7). The encode has no
    /// enhancement layer, so it runs only on Scryer's ffmpeg at the fix
    /// level whose RPUs say so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dolby_vision_dual_layer: bool,
    /// The colour description comes from the container, not the coded
    /// stream: the decoder does not put it on the frames, so only a relabel
    /// of the frames carries it into the encode.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub container_colour: bool,
    /// The source video's display turn. The pass keeps the stored picture,
    /// and the joined video track carries this turn whatever the worker's
    /// ffmpeg wrote. `None` when the source states none, or a pose that is
    /// not a plain turn (a mirror).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<PlannedTurn>,
    /// An Expert profile's video arguments, which stand in for every
    /// modelled setting of the encode and name its encoder
    /// ([`Self::pinned_encoder`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert: Option<Vec<String>>,
}

/// A display turn, counter-clockwise as a display matrix states it, in
/// thousandths of a degree and in (-180, 180].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PlannedTurn(pub i32);

/// Thousandths of a degree in a full turn.
const FULL_TURN: i64 = 360_000;
/// Thousandths of a degree within which two turns are the same: a display
/// matrix is 16.16 fixed point.
const SAME_TURN: i64 = 10;

impl PlannedTurn {
    /// The turn of `degrees`, or `None` for no turn at all.
    pub fn from_degrees(degrees: f64) -> Option<Self> {
        if !degrees.is_finite() {
            return None;
        }
        let m = ((degrees * 1000.0).round() as i64).rem_euclid(FULL_TURN);
        if m <= SAME_TURN || m >= FULL_TURN - SAME_TURN {
            return None;
        }
        let folded = if m > FULL_TURN / 2 { m - FULL_TURN } else { m };
        i32::try_from(folded).ok().map(Self)
    }

    pub fn degrees(self) -> f64 {
        f64::from(self.0) / 1000.0
    }

    /// Whether `other` is the same turn, modulo a full turn.
    pub fn same(self, other: Self) -> bool {
        let d = (i64::from(self.0) - i64::from(other.0)).rem_euclid(FULL_TURN);
        d.min(FULL_TURN - d) <= SAME_TURN
    }
}

/// The display turn `stream` states, as its plan records it. A mirrored
/// picture states none: the analysis reads no turn from a reflection.
pub fn planned_turn(stream: &StreamDetail) -> Option<PlannedTurn> {
    stream
        .metadata
        .rotation_degrees
        .and_then(PlannedTurn::from_degrees)
}

/// The Dolby Vision profile an AV1 encode writes.
pub const AV1_DOLBY_VISION_PROFILE: u8 = 10;
/// The Dolby Vision profile an HEVC encode writes over an HDR10, HLG or SDR
/// base layer (8.1, 8.4 and 8.2), profile 7's included.
pub const HEVC_DOLBY_VISION_PROFILE: u8 = 8;
/// The Dolby Vision profile an HEVC encode of a profile 5 source writes.
pub const HEVC_IPT_DOLBY_VISION_PROFILE: u8 = 5;

impl PlannedVideo {
    /// The Dolby Vision profile the encode writes, when it carries it.
    /// ffmpeg chooses it (`dovi_configure_ext` in libavcodec/dovi_rpuenc.c)
    /// from the codec and, for HEVC, the colour tags: unspecified or IPT
    /// colour is profile 5, any other profile 8.
    pub fn dolby_vision_profile(&self) -> Option<u8> {
        if !self.dolby_vision {
            return None;
        }
        match self.format {
            TranscodeVideoFormat::Av1 => Some(AV1_DOLBY_VISION_PROFILE),
            TranscodeVideoFormat::Hevc if self.dolby_vision_ipt => {
                Some(HEVC_IPT_DOLBY_VISION_PROFILE)
            }
            TranscodeVideoFormat::Hevc => Some(HEVC_DOLBY_VISION_PROFILE),
            // H.264 is SDR.
            TranscodeVideoFormat::H264 => None,
        }
    }
}

/// The highest rate and buffer an x265 Dolby Vision encode keeps, for a
/// picture of `width` by `height` at `fps` frames a second.
///
/// The rate is the high-tier bit rate of the Dolby Vision level ffmpeg
/// signals for that picture: the first level of `dv_levels` in
/// libavcodec/dovi_rpuenc.c whose pixel rate and width hold it. The high
/// tier is the one a high-quality 4K encode needs; the main tier would hold
/// a UHD disc's rate to 25 Mbit/s. The buffer is the high-tier CPB of the
/// HEVC level x265 then signals: the first level of `levels` in x265's
/// encoder/level.cpp that holds the picture, its sample rate and that bit
/// rate.
pub fn dolby_vision_hrd(width: u32, height: u32, fps: f64) -> PlannedRateCap {
    // (most pixels a second, widest picture, high tier Mbit/s)
    const DV_LEVELS: [(u64, u32, u32); 13] = [
        (1280 * 720 * 24, 1280, 50),
        (1280 * 720 * 30, 1280, 50),
        (1920 * 1080 * 24, 1920, 70),
        (1920 * 1080 * 30, 2560, 70),
        (1920 * 1080 * 60, 3840, 70),
        (3840 * 2160 * 24, 3840, 130),
        (3840 * 2160 * 30, 3840, 130),
        (3840 * 2160 * 48, 3840, 130),
        (3840 * 2160 * 60, 3840, 130),
        (3840 * 2160 * 120, 3840, 240),
        (3840 * 2160 * 120, 7680, 240),
        (7680 * 4320 * 60, 7680, 450),
        (7680 * 4320 * 120, 7680, 800),
    ];
    // HEVC levels 4 to 6.2 (the ones with a high tier): (most luma
    // samples, most luma samples a second, high tier kbit/s, high tier CPB
    // kbit).
    const HEVC_LEVELS: [(u64, u64, u32, u32); 8] = [
        (2_228_224, 66_846_720, 30_000, 30_000),
        (2_228_224, 133_693_440, 50_000, 50_000),
        (8_912_896, 267_386_880, 100_000, 100_000),
        (8_912_896, 534_773_760, 160_000, 160_000),
        (8_912_896, 1_069_547_520, 240_000, 240_000),
        (35_651_584, 1_069_547_520, 240_000, 240_000),
        (35_651_584, 2_139_095_040, 480_000, 480_000),
        (35_651_584, 4_278_190_080, 800_000, 800_000),
    ];
    let samples = u64::from(width) * u64::from(height);
    let per_second = (samples as f64 * fps) as u64;
    let (_, _, mbps) = DV_LEVELS
        .iter()
        .copied()
        .find(|(pps, widest, _)| per_second <= *pps && width <= *widest)
        .unwrap_or(DV_LEVELS[DV_LEVELS.len() - 1]);
    let max_kbps = mbps * 1000;
    let side = |most: u64| f64::from(width.max(height)) <= (most as f64 * 8.0).sqrt();
    let buffer_kbits = HEVC_LEVELS
        .iter()
        .find(|(most, rate, high, _)| {
            samples <= *most && per_second <= *rate && max_kbps <= *high && side(*most)
        })
        .map_or(max_kbps, |level| level.3);
    PlannedRateCap {
        max_kbps,
        buffer_kbits: Some(buffer_kbits),
    }
}

/// A maximum bit rate and the buffer it is kept over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedRateCap {
    pub max_kbps: u32,
    /// None: the encoder's own buffer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buffer_kbits: Option<u32>,
}

/// The bit depth a pass encodes at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedBitDepth {
    /// The source's own depth; nothing is converted.
    #[default]
    Source,
    Eight,
    Ten,
}

/// A source stream the pass writes beside the encoded video.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlannedTrack {
    Copy {
        stream: u32,
        /// A subtitle track: its codec and whether it is copied or written
        /// as SRT.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subtitle: Option<PlannedSubtitle>,
        /// The default flag the output sets, when the track order moved the
        /// source's default audio track off the first audio place. None:
        /// the source's flag.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
    Opus {
        stream: u32,
        channels: u8,
        bits_per_second: u32,
        /// A track added beside the source's (the stereo track): it has no
        /// title and is not the default.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        added: bool,
        /// The default flag the output sets, when the track order moved the
        /// source's default audio track off the first audio place. None:
        /// the source's flag.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
    /// An audio track encoded as an Expert profile's audio arguments say
    /// ([`TranscodePlan::audio_arguments`]).
    Audio {
        stream: u32,
        /// As for [`Self::Copy`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
}

impl PlannedTrack {
    /// A source stream copied as it is.
    pub fn copy(stream: u32) -> Self {
        Self::Copy {
            stream,
            subtitle: None,
            default: None,
        }
    }

    /// The source stream the track is made from.
    pub fn stream(&self) -> u32 {
        match self {
            Self::Copy { stream, .. } | Self::Opus { stream, .. } | Self::Audio { stream, .. } => {
                *stream
            }
        }
    }

    fn default_flag(&self) -> Option<bool> {
        match self {
            Self::Copy { default, .. }
            | Self::Opus { default, .. }
            | Self::Audio { default, .. } => *default,
        }
    }

    fn set_default(&mut self, flag: bool) {
        match self {
            Self::Copy { default, .. }
            | Self::Opus { default, .. }
            | Self::Audio { default, .. } => *default = Some(flag),
        }
    }

    fn is_added(&self) -> bool {
        matches!(self, Self::Opus { added: true, .. })
    }
}

/// A subtitle side track.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedSubtitle {
    /// The codec, by mediaprobe's name.
    pub codec: String,
    pub action: PlannedSubtitleAction,
}

impl PlannedSubtitle {
    /// The codec as a pass names it; a name the command does not know is
    /// `Unknown`, which a worker refuses.
    pub fn command_codec(&self) -> scryer_transcode_command::SubtitleCodec {
        subtitle_codec(&self.codec)
    }
}

fn subtitle_codec(name: &str) -> scryer_transcode_command::SubtitleCodec {
    // The codec's wire name, read without building a JSON value.
    <scryer_transcode_command::SubtitleCodec as serde::Deserialize>::deserialize(
        serde::de::value::StrDeserializer::<serde::de::value::Error>::new(name),
    )
    .unwrap_or(scryer_transcode_command::SubtitleCodec::Unknown)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedSubtitleAction {
    /// Copied as it is: Matroska holds the codec.
    Copy,
    /// Decoded and written as SRT.
    Srt,
}

/// What a job encodes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePlan {
    /// The profile the plan was composed from, as it stood then.
    pub profile: crate::transcoding::record::ProfileSnapshot,
    pub source_format: PlannedSourceFormat,
    pub video: Option<PlannedVideo>,
    pub tracks: Vec<PlannedTrack>,
    /// How many attached files (fonts and the like) the side stream must
    /// carry: the source's attachments. A pass that ends with another count
    /// fails its run.
    pub attachments: u32,
    /// How many of [`Self::attachments`] are cover pictures, which ffmpeg
    /// reads as picture streams rather than attachments ([`source_covers`]).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub covers: u32,
    /// Whether Scryer's ffmpeg build writes every one of those covers back
    /// as a Matroska attachment.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub covers_convertible: bool,
    /// Whether the current run's pass carries the covers: chosen for the
    /// run's executor by [`note_encoder`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carry_covers: bool,
    /// Whether the current run's hevc_videotoolbox encode writes the
    /// source's HDR metadata: chosen for the run's executor by
    /// [`note_encoder`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub videotoolbox_hdr: bool,
    /// Whether the current run's executor reads the SVT-AV1 variance boost
    /// the tuning table may set: chosen for the run's executor by
    /// [`note_encoder`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub variance_boost: bool,
    /// Whether the current run's hardware encoder takes its constant
    /// quality: chosen for the run's encoder and executor by
    /// [`note_encoder`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hardware_quality: bool,
    /// Whether the current run's ffmpeg is Scryer's build, the only one
    /// whose SVT-AV1 the tuning table's SVT-AV1 cells are written for:
    /// chosen for the run's executor by [`note_encoder`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scryer_ffmpeg: bool,
    /// The title's content type, read when the job was queued; `None` when
    /// the file's title was not found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<crate::transcoding::content::ContentClassification>,
    /// The container id of each source stream the plan uses, by its index,
    /// for a source a pass addresses streams in by id (MP4/MOV, MPEG-TS);
    /// empty for others.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stream_ids: BTreeMap<u32, u32>,
    /// What the output will not carry from the source; none stops the job.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<PlanNotice>,
    /// The time a run encodes, in microseconds: the source's duration from
    /// its analysis. A job's progress is the encoded time over it; with no
    /// known duration the progress has no total.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_us: Option<u64>,
    /// A disc job's copy of its title: each pass copies one play item's
    /// streams ([`remux_pass`]). `None` for every other plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remux: Option<PlanRemux>,
    /// The source's timing the joined file is checked against, from the
    /// analysis the plan was composed from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_timing: Option<super::output_check::SourceTiming>,
    /// The video stream whose pictures are read again before the job
    /// starts, as [`compose_scan_later`] left it; `None` once settled and
    /// for every plan composed whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_pending: Option<u32>,
    /// The revision of the analysis the plan was composed from. One below
    /// [`scryer_media_types::ANALYSIS_REVISION`] is provisional: the plan is
    /// composed again, from a current analysis, before the job's first
    /// start. A plan stored without it reads as the oldest.
    #[serde(default)]
    pub analysis_revision: u32,
    /// An Expert profile's audio arguments, which encode every
    /// [`PlannedTrack::Audio`] track; empty when the profile's audio is
    /// modelled or copied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_arguments: Vec<String>,
    /// A disc job's audio languages the profile keeps, read from the
    /// title's settings when the job was queued, for planning its copied
    /// title; empty for every other plan, whose tracks already hold them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep_languages: Vec<String>,
}

/// What every copy pass of a disc job asks of the executor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlanRemux {
    /// A track is Blu-ray LPCM, written as FLAC.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lpcm: bool,
    /// A DVD title's video codec, which each copy reads its program stream's
    /// video as; `None` for a Blu-ray title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvd_video: Option<super::disc::DvdVideoCodec>,
}

/// The source duration a plan's progress is measured against, in
/// microseconds: the analysed duration when it is finite and positive.
fn duration_us(source: &AnalysisDetails) -> Option<u64> {
    source
        .duration_seconds
        .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
        .map(|seconds| (seconds * 1_000_000.0).round().min(u64::MAX as f64) as u64)
        .filter(|us| *us > 0)
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl TranscodePlan {
    /// The plan of an optical read, which encodes nothing: it names no
    /// profile, no streams and no duration.
    pub fn optical_read() -> Self {
        Self {
            remux: None,
            source_timing: None,
            scan_pending: None,
            analysis_revision: scryer_media_types::ANALYSIS_REVISION,
            profile: crate::transcoding::record::ProfileSnapshot {
                profile_id: String::new(),
                name: String::new(),
                kind: crate::transcode_profiles::TranscodeProfileKind::Remux,
                level: None,
                video: None,
                audio: None,
                expert: None,
                revision: 0,
            },
            source_format: PlannedSourceFormat::Mpegts,
            video: None,
            tracks: Vec::new(),
            attachments: 0,
            covers: 0,
            covers_convertible: false,
            carry_covers: false,
            videotoolbox_hdr: false,
            variance_boost: false,
            hardware_quality: false,
            scryer_ffmpeg: false,
            content: None,
            stream_ids: Default::default(),
            notices: Vec::new(),
            duration_us: None,
            audio_arguments: Vec::new(),
            keep_languages: Vec::new(),
        }
    }

    /// Whether an analysis of an older revision left nothing to plan from,
    /// so what the job writes is known only once its source is read again
    /// ([`compose_scan_later`]).
    pub fn is_unread(&self) -> bool {
        self.analysis_revision < scryer_media_types::ANALYSIS_REVISION
            && self.video.is_none()
            && self.tracks.is_empty()
            && self.remux.is_none()
    }

    /// Whether an Expert profile's arguments encode a side of the plan.
    pub fn is_expert(&self) -> bool {
        self.video
            .as_ref()
            .is_some_and(|video| video.expert.is_some())
            || !self.audio_arguments.is_empty()
    }

    /// The attachments a pass's side stream carries: the source's, when
    /// the pass writes a side stream, with its cover pictures only when the
    /// run carries them. With no track beside the video there is none, and
    /// the join takes them from the Matroska source itself.
    pub fn side_attachments(&self) -> u32 {
        if self.tracks.is_empty() {
            0
        } else if self.carry_covers {
            self.attachments
        } else {
            self.other_attachments()
        }
    }

    /// The source's attachments that are not cover pictures.
    fn other_attachments(&self) -> u32 {
        self.attachments.saturating_sub(self.covers)
    }

    /// Whether a pass copies the source's attachments into its side stream.
    fn pass_attachments(&self) -> bool {
        !self.tracks.is_empty() && self.other_attachments() > 0
    }

    /// Whether the join reads the source's header for the chapters and
    /// attachments: a Matroska source whose pass writes no side stream.
    /// FFmpeg cannot write a side stream with no track to carry them.
    pub fn join_reads_source_metadata(&self) -> bool {
        self.tracks.is_empty()
            && self.video.is_some()
            && self.source_format == PlannedSourceFormat::Matroska
    }
}

/// The video encode of a pass, its encoder chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassVideo {
    pub encoder: PlannedEncoder,
    pub rate: PassRate,
    pub preset: Option<PassPreset>,
    pub film_grain: Option<u8>,
    pub key_interval: Option<u32>,
    pub colour: Option<PlannedColour>,
    pub hdr: Option<PlannedHdr>,
    pub bit_depth: PlannedBitDepth,
    /// The source stream encoded, by its index among all the source's
    /// streams; `None` leaves the worker to find the main video.
    pub stream: Option<u32>,
    /// The maximum bit rate, with the buffer the encoder keeps it over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_cap: Option<PlannedRateCap>,
    /// Crop an odd-sized picture to an even size before the encoder (x265,
    /// which refuses odd 4:2:0 sizes); the output loses its last row or
    /// column and keeps its pixel aspect ratio.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub crop_even: bool,
    /// [`PlannedVideo::scale`]: resize the picture before the encoder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<PlannedScale>,
    /// [`PlannedVideo::tonemap`]: convert the picture to SDR after the
    /// scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tonemap: Option<PlannedTonemap>,
    /// [`PlannedVideo::fields`]: sample the source's pictures and treat
    /// their fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<PlannedFields>,
    /// Turn the encoder's Dolby Vision on: the plan's
    /// [`PlannedVideo::dolby_vision`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dolby_vision: bool,
    /// [`PlannedVideo::dolby_vision_dual_layer`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dolby_vision_dual_layer: bool,
    /// The settings the tuning table chose for the title's content type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tuning: Vec<crate::transcoding::tuning::TunedSetting>,
    /// [`PlannedVideo::expert`]: the pass's modelled settings are not
    /// given to the encoder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert: Option<Vec<String>>,
}

/// One pass of a job, as the link sends it to a worker: one ffmpeg reading
/// the whole source once and writing one video segment and one side
/// stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePass {
    pub source_format: PlannedSourceFormat,
    pub video: Option<PassVideo>,
    pub tracks: Vec<PlannedTrack>,
    /// Copy the source's attachments into the side stream.
    pub attachments: bool,
    /// Carry the source's cover pictures into the side stream as
    /// attachments.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub covers: bool,
    /// The plan's [`TranscodePlan::stream_ids`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stream_ids: BTreeMap<u32, u32>,
    /// The CPU threads the executor gives the pass's software work; `None`
    /// leaves the choice to each library there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threads: Option<u16>,
    /// A disc job's copy pass: the streams of one play item, copied into
    /// one Matroska stream. Such a pass has no video encode and no other
    /// track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remux: Option<RemuxSide>,
    /// Where a run that continues the pieces an earlier run left starts;
    /// `None` reads the source from its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<PassResume>,
    /// The Opus tracks, by index in [`Self::tracks`], whose source stream
    /// has a measured grid: each is placed on it, and restarted on it when
    /// the run goes on from a held piece.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub opus: BTreeMap<usize, PassOpus>,
    /// [`TranscodePlan::audio_arguments`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_arguments: Vec<String>,
    /// The longest an Expert video's output may run, in microseconds from
    /// its first frame ([`expert_length_us`]); `None` for a modelled video.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_us: Option<u64>,
    /// What the pass is of a title only its worker has; `None` for a source
    /// Scryer has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<super::worker_title::PassTitle>,
}

/// How long an Expert video's output may run: the source's duration and a
/// margin of a hundredth of it and ten seconds, so the bound never cuts a
/// whole encode and still stops a filter that pads without end.
pub fn expert_length_us(duration_us: u64) -> u64 {
    duration_us
        .saturating_add(duration_us / 100)
        .saturating_add(10_000_000)
}

/// An Opus track of a pass that is placed on its source stream's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassOpus {
    pub grid: super::resume::OpusGrid,
    /// Source samples before this, on the source's timeline, are not
    /// encoded; `None` from the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim_samples: Option<i64>,
    /// Encoded packets dropped first: the restarted encoder's warm-up.
    pub preroll_packets: u32,
}

/// Where a run starts that keeps what earlier runs of its job finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassResume {
    /// The input seek, in centiseconds of the source from its start.
    pub seek_cs: u32,
    /// The number of the run's first video segment: the segments before
    /// it are held.
    pub first_segment: u32,
    /// Video frames before this source time (µs) are not encoded: they are
    /// in the held segments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim_us: Option<u64>,
}

/// The streams a copy pass writes, by packet id, in output order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemuxSide {
    pub tracks: Vec<super::disc::RemuxTrack>,
    /// A track is Blu-ray LPCM, written as FLAC: the plan's
    /// [`PlanRemux::lpcm`], kept on a pass made for checking an executor,
    /// which names no track.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lpcm: bool,
    /// The plan's [`PlanRemux::dvd_video`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvd_video: Option<super::disc::DvdVideoCodec>,
}

impl RemuxSide {
    fn lpcm(&self) -> bool {
        self.lpcm
            || self
                .tracks
                .iter()
                .any(|track| matches!(track, super::disc::RemuxTrack::Lpcm { .. }))
    }
}

impl TranscodePass {
    /// The pass fields this pass sets that a worker must name in its
    /// check-in before it is given the pass, by the names in
    /// [`scryer_transcode_command::fields`]. A worker that does not know a
    /// field ignores it without saying so.
    pub fn fields_used(&self) -> Vec<&'static str> {
        use scryer_transcode_command::fields;
        if self.builds_title() {
            // The copy of each play item, which the worker runs itself.
            return vec![fields::REMUX, fields::PROBE, fields::STREAM_ID];
        }
        let mut used = Vec::new();
        if let Some(video) = &self.video {
            if video.bit_depth != PlannedBitDepth::Source {
                used.push(fields::BIT_DEPTH);
            }
            if video.stream.is_some() {
                used.push(fields::VIDEO_STREAM);
            }
        }
        let streams = StreamDemands::of(
            self.source_format,
            &self.tracks,
            self.attachments,
            &self.stream_ids,
            self.remux.as_ref().map(|side| PlanRemux {
                lpcm: side.lpcm(),
                dvd_video: side.dvd_video,
            }),
        );
        if streams.attachments {
            used.push(fields::ATTACHMENTS);
        }
        if streams.probe {
            used.push(fields::PROBE);
        }
        if streams.stream_ids {
            used.push(fields::STREAM_ID);
        }
        if streams.added_track {
            used.push(fields::TITLE);
        }
        if streams.default_flags {
            used.push(fields::DEFAULT);
        }
        if streams.subtitles {
            used.push(fields::SUBTITLE);
        }
        if streams.remux {
            used.push(fields::REMUX);
        }
        if self.threads.is_some() {
            used.push(fields::THREADS);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.rate_cap.is_some())
        {
            used.push(fields::RATE_CAP);
        }
        if self.video.is_some() && self.remux.is_none() {
            used.push(fields::CUT_EVERY);
        }
        if self.video.as_ref().is_some_and(|video| video.crop_even) {
            used.push(fields::CROP_EVEN);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.scale.is_some())
        {
            used.push(fields::SCALE);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.encoder.format() == TranscodeVideoFormat::H264)
        {
            used.push(fields::H264);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.tonemap.is_some())
        {
            used.push(fields::TONEMAP);
        }
        if self
            .video
            .as_ref()
            .and_then(|video| video.fields)
            .is_some_and(|fields| fields.treats())
        {
            used.push(fields::FIELDS);
        }
        if self
            .video
            .as_ref()
            .and_then(|video| video.fields)
            .is_some_and(|fields| match fields.known() {
                Some(treatment) => matches!(treatment, FieldTreatment::FilmRate { .. }),
                None => fields.film_rate,
            })
        {
            used.push(fields::FILM_RATE);
        }
        if self.covers {
            used.push(fields::COVERS);
        }
        if self.video.as_ref().is_some_and(|video| {
            video.encoder == PlannedEncoder::HevcVideotoolbox && video.hdr.is_some()
        }) {
            used.push(fields::VIDEOTOOLBOX_HDR);
        }
        if self.video.as_ref().is_some_and(|video| video.dolby_vision) {
            used.push(fields::DOLBY_VISION);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.dolby_vision_dual_layer)
        {
            used.push(fields::DOLBY_VISION_DUAL_LAYER);
        }
        if self
            .video
            .as_ref()
            .is_some_and(|video| video.expert.is_some())
        {
            used.push(fields::EXPERT_VIDEO);
        }
        if streams.expert_audio {
            used.push(fields::EXPERT_AUDIO);
        }
        if self.length_us.is_some() {
            used.push(fields::EXPERT_LENGTH);
        }
        let tuned = self.video.iter().flat_map(|video| &video.tuning);
        for field in tuned.filter_map(|setting| setting.pass_field()) {
            if !used.contains(&field) {
                used.push(field);
            }
        }
        used
    }

    /// Whether the pass only makes a title's file on its worker.
    pub fn builds_title(&self) -> bool {
        self.title == Some(super::worker_title::PassTitle::Build)
    }

    /// Give the pass the executor's thread count, when the executor reads
    /// it. Returns the count left out because the executor does not: the
    /// pass then runs without it.
    pub fn with_threads(
        &mut self,
        threads: crate::transcoding::threads::ExecutorThreads,
        check_in: &WorkerCheckIn,
    ) -> Option<u16> {
        use scryer_transcode_command::fields;
        let count = threads.count()?;
        if check_in
            .pass_fields
            .iter()
            .any(|read| read == fields::THREADS)
        {
            self.threads = Some(count);
            None
        } else {
            self.threads = None;
            Some(count)
        }
    }

    /// Whether a worker with this check-in reads every field the pass sets.
    pub fn read_by(&self, check_in: &WorkerCheckIn) -> bool {
        self.fields_used()
            .iter()
            .all(|field| reads_field(check_in, field))
    }
}

/// What a pass's streams, apart from its video encode, ask of the executor:
/// each decides one pass field [`TranscodePass::fields_used`] names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StreamDemands {
    /// The source is MPEG-TS, which the executor probes first.
    pub probe: bool,
    /// The side stream copies the source's attachments.
    pub attachments: bool,
    /// Tracks keep their source stream ids.
    pub stream_ids: bool,
    /// A stereo track is added, with a title.
    pub added_track: bool,
    /// A track's default flag is set.
    pub default_flags: bool,
    /// A subtitle track is copied.
    pub subtitles: bool,
    /// The pass copies a disc's play item ([`TranscodePass::remux`]).
    pub remux: bool,
    /// The copy converts Blu-ray LPCM to FLAC. The executor's ffmpeg must
    /// list the `pcm_bluray` decoder and the `flac` encoder; a worker's
    /// check-in does not carry its decoder listing, so the executor checks
    /// both when it builds the pass and refuses it without them.
    pub lpcm: bool,
    /// Audio tracks are encoded as an Expert profile's audio arguments say.
    pub expert_audio: bool,
}

impl StreamDemands {
    fn of(
        source_format: PlannedSourceFormat,
        tracks: &[PlannedTrack],
        attachments: bool,
        stream_ids: &BTreeMap<u32, u32>,
        remux: Option<PlanRemux>,
    ) -> Self {
        let added_track = tracks
            .iter()
            .any(|track| matches!(track, PlannedTrack::Opus { added: true, .. }));
        Self {
            // A copy always tells ffmpeg how far to look for its streams.
            probe: source_format == PlannedSourceFormat::Mpegts || remux.is_some(),
            attachments,
            // A copy names every stream it takes by its packet id.
            stream_ids: !stream_ids.is_empty() || remux.is_some(),
            added_track,
            default_flags: added_track || tracks.iter().any(|track| track.default_flag().is_some()),
            subtitles: tracks.iter().any(|track| {
                matches!(
                    track,
                    PlannedTrack::Copy {
                        subtitle: Some(_),
                        ..
                    }
                )
            }),
            remux: remux.is_some(),
            lpcm: remux.is_some_and(|remux| remux.lpcm),
            expert_audio: tracks
                .iter()
                .any(|track| matches!(track, PlannedTrack::Audio { .. })),
        }
    }

    /// What every pass of the plan asks of its streams, whatever executor
    /// runs it.
    pub fn of_plan(plan: &TranscodePlan) -> Self {
        Self::of(
            plan.source_format,
            &plan.tracks,
            plan.pass_attachments(),
            &plan.stream_ids,
            plan.remux,
        )
    }
}

/// What [`choose_encoder`] reads of a plan's video: two videos with the
/// same needs run on the same encoder of every worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EncoderNeeds {
    pub pinned_encoder: Option<PlannedEncoder>,
    pub format: TranscodeVideoFormat,
    pub hardware: TranscodeHardware,
    pub film_grain: bool,
    pub bit_depth: PlannedBitDepth,
    /// [`deep_depth_needed`].
    pub deep_depth: Option<u8>,
    pub odd_size: bool,
    /// [`PlannedVideo::scale`] is set: only a worker that reads the field
    /// runs the plan.
    pub scales: bool,
    /// [`PlannedVideo::tonemap`] is set: only a worker whose ffmpeg lists
    /// the tone map's filters runs the plan.
    pub tonemap: bool,
    /// [`PlannedVideo::fields`] must be treated
    /// ([`PlannedFields::needs_treating`]): only a worker whose ffmpeg lists
    /// the field treatments' filters runs the plan.
    pub fields: bool,
    /// The maximum bit rate, by whether it names its own buffer; `None`
    /// with no maximum.
    pub rate_cap_buffer: Option<bool>,
    /// [`PlannedVideo::dolby_vision`].
    pub dolby_vision: bool,
    /// [`tries_aom_first`]: a software AV1 encode tries libaom before
    /// SVT-AV1.
    pub aom_first: bool,
    /// [`PlannedVideo::expert`]: only the pinned encoder runs it.
    pub expert: bool,
}

impl EncoderNeeds {
    /// The least an encode with `profile` asks of a worker, whatever its
    /// source: a worker without it runs none of them. `None` when the
    /// profile copies the video.
    pub fn least_of(
        profile: &crate::transcode_profiles::TranscodeProfile,
    ) -> AppResult<Option<Self>> {
        let (pinned_encoder, format, hardware) =
            match (super::expert::profile_arguments(profile)?, &profile.video) {
                (Some(expert), _) if expert.video.is_empty() => return Ok(None),
                (Some(expert), _) => {
                    let encoder = super::expert::video_encoder(&expert.video)?;
                    let hardware = if encoder.is_software() {
                        TranscodeHardware::CpuOnly
                    } else {
                        TranscodeHardware::GpuOnly
                    };
                    (Some(encoder), encoder.format(), hardware)
                }
                (None, Some(video)) => (None, video.format, video.hardware),
                (None, None) => return Ok(None),
            };
        Ok(Some(Self {
            pinned_encoder,
            format,
            hardware,
            film_grain: false,
            bit_depth: PlannedBitDepth::Source,
            deep_depth: None,
            odd_size: false,
            scales: false,
            tonemap: false,
            fields: false,
            rate_cap_buffer: None,
            dolby_vision: false,
            aom_first: false,
            expert: pinned_encoder.is_some(),
        }))
    }

    pub fn of(video: &PlannedVideo) -> Self {
        Self {
            pinned_encoder: video.pinned_encoder,
            format: video.format,
            hardware: video.hardware,
            film_grain: video.film_grain.is_some(),
            bit_depth: video.bit_depth,
            // The arguments choose the encode's depth.
            deep_depth: deep_depth_needed(video).filter(|_| video.expert.is_none()),
            odd_size: video.odd_size,
            scales: video.scale.is_some(),
            tonemap: video.tonemap.is_some(),
            fields: video.fields.is_some_and(|fields| fields.needs_treating()),
            rate_cap_buffer: video.rate_cap.map(|cap| cap.buffer_kbits.is_some()),
            dolby_vision: video.dolby_vision,
            aom_first: tries_aom_first(video),
            expert: video.expert.is_some(),
        }
    }
}

/// Everything of a plan that decides which workers can run it and on which
/// encoder: what [`choose_encoder`] reads, and what decides the pass fields
/// a worker must read ([`TranscodePass::read_by`] of [`resolve_on`]). Plans
/// with the same key have the same capable workers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CapabilityKey {
    /// `None` for a plan with no video encode.
    pub video: Option<EncoderNeeds>,
    pub streams: StreamDemands,
    pub fixes: FixNeeds,
    /// [`TranscodePlan::is_unread`]: any worker may take it.
    pub unread: bool,
}

impl CapabilityKey {
    pub fn of(plan: &TranscodePlan) -> Self {
        Self {
            video: plan.video.as_ref().map(EncoderNeeds::of),
            streams: StreamDemands::of_plan(plan),
            fixes: FixNeeds::of(plan),
            unread: plan.is_unread(),
        }
    }
}

/// What of a plan only a build of Scryer's ffmpeg at a given fix level, or
/// any build with the right filters, runs correctly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FixNeeds {
    /// [`PlannedVideo::dolby_vision_dual_layer`].
    pub dolby_vision_dual_layer: bool,
    /// [`PlanRemux::lpcm`].
    pub lpcm: bool,
    /// [`PlannedVideo::container_colour`]: the encode needs `setparams`.
    pub container_colour: bool,
    /// [`PlannedVideo::odd_size`]: an x265 encode needs `crop`.
    pub odd_size: bool,
}

impl FixNeeds {
    pub fn of(plan: &TranscodePlan) -> Self {
        let video = plan.video.as_ref();
        Self {
            dolby_vision_dual_layer: video.is_some_and(|video| video.dolby_vision_dual_layer),
            lpcm: plan.remux.is_some_and(|remux| remux.lpcm),
            container_colour: video.is_some_and(|video| video.container_colour),
            odd_size: video.is_some_and(|video| video.odd_size),
        }
    }
}

/// Whether a worker can copy a disc's titles into their own files: a copy
/// uses no encoder, which a worker that takes hardware jobs only refuses.
pub(crate) fn copies_disc_titles(check_in: &WorkerCheckIn) -> bool {
    !check_in.hardware_only && reads_field(check_in, scryer_transcode_command::fields::REMUX)
}

pub(crate) fn reads_field(check_in: &WorkerCheckIn, field: &str) -> bool {
    check_in.pass_fields.iter().any(|read| read == field)
}

fn unsupported(setting: &str) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::JobReason::SettingUnsupported,
        format!("A transcode cannot carry out the profile's {setting} setting yet."),
        vec![RefusalFact::new(refusal::SETTING_FACT, setting)],
    )
}

/// The analysis a stored file is planned from. An analysis written before
/// it named the file's container (revision 3 and older) keeps its streams
/// but no container; the file's stored `container_format`, which that same
/// analysis wrote, names it until the file is analysed again. Only such an
/// analysis is copied.
pub fn stored_source(file: &crate::TitleMediaFile) -> std::borrow::Cow<'_, AnalysisDetails> {
    use std::borrow::Cow;
    let details = &file.analysis_details;
    match (&details.container_format, &file.container_format) {
        (None, Some(stored)) if !details.streams.is_empty() => {
            let mut details = details.clone();
            details.container_format = Some(stored.clone());
            Cow::Owned(details)
        }
        _ => Cow::Borrowed(details),
    }
}

/// Whether a stored file is a disc, whose analysis is the library refresh's
/// to renew.
fn is_disc(file: &crate::TitleMediaFile) -> bool {
    file.analysis_details.disc.is_some()
        || scryer_domain::is_disc_image(std::path::Path::new(&file.file_path))
}

/// Whether a stored file's analysis is from an older revision, so facts a
/// plan rests on (object audio, Dolby Vision, the picture scan) may be
/// missing from it. Such a file is analysed again before it is planned.
pub(crate) fn analysis_outdated(file: &crate::TitleMediaFile) -> bool {
    file.analysis_details.revision < scryer_media_types::ANALYSIS_REVISION && !is_disc(file)
}

/// Refuses what no read of `file` can change, from what is stored alone: a
/// stream pointer, which holds an address and no media, and settings of
/// `profile` a transcode does not carry out.
pub(crate) fn refuse_whatever_is_read(
    profile: &TranscodeProfile,
    file: &crate::TitleMediaFile,
) -> AppResult<()> {
    if scryer_domain::canonical_video_extension(std::path::Path::new(&file.file_path))
        == Some("strm")
    {
        return Err(AppError::validation_refused(
            refusal::JobReason::SourceFormatUnsupported,
            "The media file is a stream pointer, which holds no media to transcode.",
        ));
    }
    if super::expert::profile_arguments(profile)?.is_none() {
        let in_video = profile
            .video
            .as_ref()
            .and_then(|video| not_carried_out::in_video(video).next());
        let in_audio = profile
            .audio
            .as_ref()
            .and_then(|audio| not_carried_out::in_audio(audio).next());
        if let Some(field) = in_video.or(in_audio) {
            return Err(unsupported(field));
        }
    }
    Ok(())
}

/// Refuses a file queued with others whose outdated analysis a recent read
/// of the same bytes could not renew: another read would end the same.
pub(crate) fn refuse_once_read_in_vain(file: &crate::TitleMediaFile) -> AppResult<()> {
    if analysis_outdated(file)
        && crate::media::refresh::recently_failed_analysis(file, chrono::Utc::now())
    {
        return Err(source_analysis_failed());
    }
    Ok(())
}

/// The refusal of a source that was read and gave no complete analysis.
pub(crate) fn source_analysis_failed() -> AppError {
    AppError::validation_refused(
        refusal::JobReason::SourceAnalysisFailed,
        "The media file was analyzed again and gave no complete analysis.",
    )
}

/// The analysis of the file a stored file was made from, as its source
/// snapshot keeps it.
fn produced_from(file: &crate::TitleMediaFile) -> Option<&AnalysisDetails> {
    file.source
        .as_deref()
        .and_then(|source| source.analysis.as_ref())
        .map(|analysis| &analysis.details)
}

/// [`compose_from`] for a stored file, from the analysis it has now. A file
/// made from another is planned with what its source had, so a stereo track
/// an earlier encode added is not added again.
pub fn compose_file(
    profile: &TranscodeProfile,
    file: &crate::TitleMediaFile,
    keep_languages: &[String],
) -> AppResult<TranscodePlan> {
    compose_from(
        profile,
        &stored_source(file),
        produced_from(file),
        keep_languages,
    )
}

/// Make the plan for `source` with `profile`.
///
/// `keep_languages` holds the normalized audio languages a profile that
/// keeps the original and preferred languages writes: the title's original
/// language and its preferred, optional and required languages. Other
/// profiles ignore it.
pub fn compose(
    profile: &TranscodeProfile,
    source: &AnalysisDetails,
    keep_languages: &[String],
) -> AppResult<TranscodePlan> {
    compose_from(profile, source, None, keep_languages)
}

/// [`compose`] for a file Scryer knows the provenance of: `produced_from`
/// is the analysis of the file it was made from, as its source snapshot
/// keeps it. A stereo track an earlier encode added is then known by what
/// the file has and its source did not, even when the file's own analysis
/// leaves its channel count out.
pub fn compose_from(
    profile: &TranscodeProfile,
    source: &AnalysisDetails,
    produced_from: Option<&AnalysisDetails>,
    keep_languages: &[String],
) -> AppResult<TranscodePlan> {
    compose_scanned(profile, source, produced_from, keep_languages, false, None)
}

/// [`compose`] with Expert arguments given in place of the profile's own:
/// what a job of an Expert profile plans.
pub fn compose_expert(
    profile: &TranscodeProfile,
    expert: super::expert::ExpertArguments,
    source: &AnalysisDetails,
) -> AppResult<TranscodePlan> {
    compose_scanned(profile, source, None, &[], false, Some(expert))
}

/// [`compose_file`] for a job queued with others, whose source is read
/// again, when it must be, only as the job is about to start: the whole plan
/// is then composed anew. Until then a video the analysis cannot say is
/// progressive ([`refusal::JobReason::SourceScanUnknown`]) is planned as the rest,
/// and the plan's [`TranscodePlan::scan_pending`] names it. What an outdated
/// analysis refuses is not held against the file: the job is queued with a
/// plan that writes nothing yet ([`TranscodePlan::is_unread`]). Only what no
/// read can change is refused here ([`refuse_whatever_is_read`],
/// [`refuse_once_read_in_vain`]).
pub fn compose_scan_later(
    profile: &TranscodeProfile,
    file: &crate::TitleMediaFile,
    keep_languages: &[String],
) -> AppResult<TranscodePlan> {
    refuse_whatever_is_read(profile, file)?;
    refuse_once_read_in_vain(file)?;
    let source = stored_source(file);
    match compose_scanned(
        profile,
        &source,
        produced_from(file),
        keep_languages,
        true,
        None,
    ) {
        Err(error) if analysis_outdated(file) && error.validation_reason().is_some() => {
            Ok(compose_unread(profile, &source))
        }
        composed => composed,
    }
}

fn compose_unread(profile: &TranscodeProfile, source: &AnalysisDetails) -> TranscodePlan {
    TranscodePlan {
        profile: crate::transcoding::record::ProfileSnapshot::of(profile),
        source_format: source
            .container_format
            .as_deref()
            .and_then(PlannedSourceFormat::from_container)
            .unwrap_or(PlannedSourceFormat::Matroska),
        video: None,
        tracks: Vec::new(),
        attachments: 0,
        covers: 0,
        covers_convertible: false,
        carry_covers: false,
        videotoolbox_hdr: false,
        variance_boost: false,
        hardware_quality: false,
        scryer_ffmpeg: false,
        content: None,
        stream_ids: BTreeMap::new(),
        notices: Vec::new(),
        duration_us: duration_us(source),
        remux: None,
        source_timing: None,
        scan_pending: None,
        analysis_revision: source.revision,
        audio_arguments: Vec::new(),
        keep_languages: Vec::new(),
    }
}

fn compose_scanned(
    profile: &TranscodeProfile,
    source: &AnalysisDetails,
    produced_from: Option<&AnalysisDetails>,
    keep_languages: &[String],
    scan_later: bool,
    expert: Option<super::expert::ExpertArguments>,
) -> AppResult<TranscodePlan> {
    if source.streams.is_empty() {
        return Err(AppError::validation_refused(
            refusal::JobReason::SourceNotAnalyzed,
            "The media file has not been analyzed, so its streams are not known.",
        ));
    }
    let source_format = source
        .container_format
        .as_deref()
        .and_then(PlannedSourceFormat::from_container)
        .ok_or_else(|| {
            AppError::validation_refused(
                refusal::JobReason::SourceFormatUnsupported,
                "The media file's container is not one a transcode reads.",
            )
        })?;
    let attachments = u32::try_from(source.attachments.len()).map_err(|_| {
        AppError::validation_refused(
            refusal::JobReason::SourceFormatUnsupported,
            "The media file has more attachments than a transcode reads.",
        )
    })?;
    let covers = source_covers(source_format, &source.attachments);
    let main_video = main_video_index(source);
    let expert = match expert {
        Some(expert) => Some(expert),
        None => super::expert::profile_arguments(profile)?,
    };
    // An Expert side's output is bounded by the source's length
    // ([`expert_length_us`]), which must be known.
    if let Some(expert) = &expert {
        let field = if !expert.video.is_empty() {
            Some(super::expert::VIDEO_FIELD)
        } else if !expert.audio.is_empty() {
            Some(super::expert::AUDIO_FIELD)
        } else {
            None
        };
        if let Some(field) = field
            && duration_us(source).is_none()
        {
            return Err(AppError::validation_refused_with_facts(
                refusal::JobReason::ExpertDurationUnknown,
                "Expert arguments need a source whose length is known.",
                vec![RefusalFact::new(refusal::FIELD_FACT, field)],
            ));
        }
    }
    let mut tracks = Vec::new();
    let mut notices = Vec::new();
    let mut video = None;
    let mut scan_pending = None;
    let mut cover_streams = false;
    for (index, stream) in source.streams.iter().enumerate() {
        let index = stream_index(index)?;
        match stream.kind {
            // A cover picture copied as a track becomes a one-frame video
            // track; covers travel as attachments ([`source_covers`]) or
            // not at all, and a cover known only as a stream is left out.
            StreamKind::Video if is_attached_picture(stream) => {
                cover_streams = true;
                notices.push(
                    PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried)
                        .with(notice::STREAM_FACT, index.to_string()),
                );
            }
            StreamKind::Video if Some(index) == main_video => match (&expert, &profile.video) {
                (Some(expert), _) if expert.video.is_empty() => {
                    tracks.push(PlannedTrack::copy(index));
                }
                (Some(expert), _) => {
                    let scan = match picture_scan_check(index, stream, false) {
                        Err(error)
                            if scan_later
                                && refusal::JobReason::of(&error)
                                    == Some(refusal::JobReason::SourceScanUnknown) =>
                        {
                            scan_pending = Some(index);
                            PictureScan::Progressive
                        }
                        other => other?,
                    };
                    let (_, scan) = scan_outcome(scan, source);
                    video = Some(plan_expert_video(index, stream, &expert.video, source)?);
                    notices.extend(encode_notices(stream, source));
                    notices.extend(scan);
                }
                (None, Some(settings)) => {
                    // Treated whenever the source's duration places the
                    // samples, so no scan is left pending.
                    let treat = duration_us(source).is_some();
                    let scan = match picture_scan_check(index, stream, treat) {
                        Err(error)
                            if scan_later
                                && refusal::JobReason::of(&error)
                                    == Some(refusal::JobReason::SourceScanUnknown) =>
                        {
                            scan_pending = Some(index);
                            PictureScan::Progressive
                        }
                        other => other?,
                    };
                    let (fields, scan) = scan_outcome(scan, source);
                    let mut planned = plan_video(index, stream, settings, source)?;
                    planned.fields = fields;
                    video = Some(planned);
                    notices.extend(encode_notices(stream, source));
                    notices.extend(scan);
                }
                (None, None) => tracks.push(PlannedTrack::copy(index)),
            },
            StreamKind::Video => tracks.push(PlannedTrack::copy(index)),
            StreamKind::Subtitle => tracks.push(PlannedTrack::Copy {
                stream: index,
                subtitle: Some(plan_subtitle(index, stream)?),
                default: None,
            }),
            StreamKind::Audio => {}
        }
    }
    let added_before = produced_from
        .map(|from| added_stereo_languages(source, from))
        .unwrap_or_default();
    let audio_arguments = match &expert {
        Some(expert) => {
            plan_expert_audio(&expert.audio, source, &mut tracks)?;
            expert.audio.clone()
        }
        None => {
            plan_audio(
                profile.audio.as_ref(),
                source,
                keep_languages,
                &added_before,
                &mut tracks,
                &mut notices,
            )?;
            Vec::new()
        }
    };
    let ordered_by = if expert.is_some() {
        None
    } else {
        profile.audio.as_ref()
    };
    order_tracks(&mut tracks, source, ordered_by, keep_languages);
    if video.is_none() && tracks.is_empty() {
        return Err(AppError::validation_refused(
            refusal::JobReason::SourceNotAnalyzed,
            "The media file has no stream a transcode can write.",
        ));
    }
    if attachments > covers.count
        && tracks.is_empty()
        && source_format != PlannedSourceFormat::Matroska
    {
        // Attachments travel in the side stream, which a pass writes only
        // when it has a track beside the video. With none, the join reads
        // them from the source's own header, which only a Matroska source
        // has; the pass builder refuses the pass otherwise. Cover pictures
        // are left out with a notice instead.
        return Err(AppError::validation_refused_with_facts(
            refusal::JobReason::AttachmentsWithoutSideTrack,
            "The media file has attachments but no audio or subtitle track to carry them beside the video.",
            vec![RefusalFact::new(refusal::GUARD_FACT, command_codes::BOUNDS)],
        ));
    }
    let stream_ids = if source_format.addressable_by_id() {
        let used = video
            .as_ref()
            .map(|video| video.stream)
            .into_iter()
            .chain(tracks.iter().map(PlannedTrack::stream));
        container_ids(source, used)
    } else {
        BTreeMap::new()
    };
    let source_timing = super::output_check::SourceTiming::of(
        source,
        source_format,
        video.as_ref().map(|video: &PlannedVideo| video.stream),
    );
    Ok(TranscodePlan {
        profile: crate::transcoding::record::ProfileSnapshot::of(profile),
        source_format,
        video,
        tracks,
        attachments,
        covers: covers.count,
        // A cover the analysis gives as a stream would come out beside
        // the ones counted, so none is carried.
        covers_convertible: covers.convertible && !cover_streams,
        carry_covers: false,
        videotoolbox_hdr: false,
        variance_boost: false,
        hardware_quality: false,
        scryer_ffmpeg: false,
        content: None,
        stream_ids,
        notices,
        duration_us: duration_us(source),
        remux: None,
        source_timing: Some(source_timing),
        scan_pending,
        analysis_revision: source.revision,
        audio_arguments,
        keep_languages: Vec::new(),
    })
}

/// Whether `profile` leaves the media file as it is, so the file gets no
/// job and its original-file setting never acts on it. A Remux profile
/// applies to Blu-ray and DVD discs only, which an import queues as disc jobs: it
/// leaves every media file as it is, whatever its container. An Encode
/// profile always converts something.
pub fn changes_nothing(profile: &TranscodeProfile) -> bool {
    profile.is_remux()
}

/// The cover pictures among a source's attachments, as ffmpeg reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceCovers {
    /// How many attachments ffmpeg reads as picture streams (with the
    /// attached-picture disposition) rather than as attachments, so that
    /// mapping the attachments does not take them.
    pub count: u32,
    /// Whether Scryer's ffmpeg build converts every one of them back into a
    /// Matroska attachment: PNG, JPEG, GIF and TIFF only.
    pub convertible: bool,
}

/// Picture types ffmpeg's Matroska demuxer reads as cover pictures, by the
/// start of the attachment's media type (case as written).
const MATROSKA_COVER_TYPES: [&str; 4] = ["image/gif", "image/jpeg", "image/png", "image/tiff"];

/// The cover pictures among `attachments`, for a source in `format`.
///
/// In MP4/MOV the analysis reports only the cover pictures (`covr`) as
/// attachments, and ffmpeg reads each as a picture stream: JPEG and PNG are
/// converted, a BMP is not. In Matroska an attachment whose media type
/// starts with one of [`MATROSKA_COVER_TYPES`] is read as a picture
/// stream; every other one stays an attachment. Other containers carry no
/// attachment the plan counts as a cover.
pub fn source_covers(
    format: PlannedSourceFormat,
    attachments: &[scryer_media_types::Attachment],
) -> SourceCovers {
    let media_type = |attachment: &scryer_media_types::Attachment| {
        attachment
            .media_type
            .as_deref()
            .unwrap_or_default()
            .to_string()
    };
    let (count, convertible) = match format {
        PlannedSourceFormat::Mov => (
            attachments.len(),
            attachments.iter().all(|attachment| {
                matches!(media_type(attachment).as_str(), "image/jpeg" | "image/png")
            }),
        ),
        PlannedSourceFormat::Matroska => (
            attachments
                .iter()
                .filter(|attachment| {
                    let media_type = media_type(attachment);
                    MATROSKA_COVER_TYPES
                        .iter()
                        .any(|cover| media_type.starts_with(cover))
                })
                .count(),
            true,
        ),
        _ => (0, true),
    };
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    SourceCovers {
        count,
        convertible: count > 0 && convertible,
    }
}

/// Put the side tracks in the output's order, which no pass changes: other
/// video (cover art) first, then audio, then subtitles, each in the
/// source's order. Audio kept by language follows the order of the
/// languages kept (the original first), and an added stereo track follows
/// the track it is made from. When that order leaves the source's default
/// audio track off the first audio place, the first audio track becomes the
/// default and no other audio track is.
fn order_tracks(
    tracks: &mut [PlannedTrack],
    source: &AnalysisDetails,
    audio: Option<&TranscodeAudio>,
    keep_languages: &[String],
) {
    let detail = |track: &PlannedTrack| {
        usize::try_from(track.stream())
            .ok()
            .and_then(|index| source.streams.get(index))
    };
    let by_language = audio
        .is_some_and(|audio| audio.languages == TranscodeAudioLanguages::OriginalAndUser)
        && !keep_languages.is_empty();
    let rank = |track: &PlannedTrack| {
        let stream = detail(track);
        let group = match stream.map(|stream| &stream.kind) {
            Some(StreamKind::Audio) => 1,
            Some(StreamKind::Subtitle) => 2,
            _ => 0,
        };
        let language = match stream {
            Some(stream) if by_language && group == 1 => audio_language(stream)
                .and_then(|code| keep_languages.iter().position(|kept| *kept == code))
                .unwrap_or(keep_languages.len()),
            _ => 0,
        };
        (group, language, track.stream(), track.is_added())
    };
    tracks.sort_by_key(rank);

    let is_default = |track: &PlannedTrack| detail(track).is_some_and(StreamDetail::is_default);
    let audio_tracks: Vec<usize> = (0..tracks.len())
        .filter(|at| {
            !tracks[*at].is_added()
                && detail(&tracks[*at]).is_some_and(|stream| stream.kind == StreamKind::Audio)
        })
        .collect();
    let Some(&first) = audio_tracks.first() else {
        return;
    };
    // Only a default past the first audio place needs moving; with none,
    // players take the first audio track.
    if !audio_tracks[1..].iter().any(|at| is_default(&tracks[*at])) {
        return;
    }
    tracks[first].set_default(true);
    for at in &audio_tracks[1..] {
        if is_default(&tracks[*at]) {
            tracks[*at].set_default(false);
        }
    }
}

/// What an encode of `stream` will not carry from it. Copying the video
/// keeps all of it, so these are noted only for an encode.
fn encode_notices(stream: &StreamDetail, source: &AnalysisDetails) -> Vec<PlanNotice> {
    let mut notices = Vec::new();
    if stream.metadata.hdr.hdr10plus == Some(true) {
        notices.push(PlanNotice::new(notice::PlanNoticeCode::LosesHdr10Plus));
    }
    let id = stream.metadata.id.as_deref();
    let mut standards: Vec<String> = Vec::new();
    for service in &source.caption_services {
        if id.is_none_or(|id| id == service.stream_id) && !standards.contains(&service.standard) {
            standards.push(service.standard.clone());
        }
    }
    if !standards.is_empty() {
        standards.truncate(notice::MAX_LISTED);
        notices.push(
            PlanNotice::new(notice::PlanNoticeCode::LosesEmbeddedCaptions)
                .with_list(notice::CAPTION_STANDARDS_FACT, standards),
        );
    }
    if stream.hdr_format().is_some() {
        let colour = colour_of(stream).unwrap_or_default();
        let mut missing = Vec::new();
        if colour.primaries.is_none() {
            missing.push(notice::COLOUR_PRIMARIES.to_string());
        }
        if colour.transfer.is_none() {
            missing.push(notice::COLOUR_TRANSFER.to_string());
        }
        if colour.matrix.is_none() {
            missing.push(notice::COLOUR_MATRIX.to_string());
        }
        if !missing.is_empty() {
            notices.push(
                PlanNotice::new(notice::PlanNoticeCode::HdrColourIncomplete)
                    .with_list(notice::MISSING_COLOUR_FACT, missing),
            );
        }
    }
    // Every encode is 4:2:0. A grey picture loses nothing by it.
    if let Some(chroma) = stream.metadata.chroma_subsampling
        && !matches!(
            chroma,
            scryer_media_types::ChromaSubsampling::Yuv420
                | scryer_media_types::ChromaSubsampling::Monochrome
        )
    {
        notices.push(
            PlanNotice::new(notice::PlanNoticeCode::ChromaSubsampledTo420)
                .with(notice::CHROMA_SUBSAMPLING_FACT, chroma.as_str()),
        );
    }
    notices
}

/// Settle the run on the chosen encoder and the executor's `check_in`:
/// whether the pass carries the source's cover pictures and whether
/// hevc_videotoolbox writes the source's HDR metadata, both only on
/// Scryer's ffmpeg build ([`RunChoices::on`]). Then note on the plan what
/// the run leaves out: covers it does not carry, and an HDR source on an
/// encoder the pass gives no mastering metadata to. Replaces the choices
/// and notes an earlier run left.
pub fn note_encoder(
    plan: &mut TranscodePlan,
    encoder: Option<PlannedEncoder>,
    check_in: Option<&WorkerCheckIn>,
) {
    let choices = RunChoices::on(plan, encoder, check_in);
    plan.carry_covers = choices.carry_covers;
    plan.videotoolbox_hdr = choices.videotoolbox_hdr;
    plan.variance_boost = choices.variance_boost;
    plan.hardware_quality = choices.hardware_quality;
    plan.scryer_ffmpeg = choices.scryer_ffmpeg;
    if let Some(video) = plan.video.as_mut() {
        video.fields = video.fields.map(|fields| fields.asking(choices.film_rate));
    }
    // The note a cover known only as a stream left at planning names it,
    // and stays.
    plan.notices.retain(|held| {
        held.code.known() != Some(notice::PlanNoticeCode::HdrMasteringNotWritten)
            && !(held.code.known() == Some(notice::PlanNoticeCode::CoverNotCarried)
                && held.facts.is_empty())
    });
    if plan.covers > 0 && !plan.carry_covers && !plan.join_reads_source_metadata() {
        plan.notices
            .push(PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried));
    }
    let Some(encoder) = encoder else {
        return;
    };
    let dropped = plan.video.as_ref().is_some_and(|video| video.hdr.is_some())
        && resolve(plan, Some(encoder))
            .video
            .is_some_and(|video| video.hdr.is_none());
    if dropped {
        plan.notices.push(
            PlanNotice::new(notice::PlanNoticeCode::HdrMasteringNotWritten)
                .with(notice::ENCODER_FACT, encoder.ffmpeg_name()),
        );
    }
}

/// The container ids of the `used` streams, when every one of them has one;
/// empty otherwise, so the pass addresses them all by index.
fn container_ids(source: &AnalysisDetails, used: impl Iterator<Item = u32>) -> BTreeMap<u32, u32> {
    let mut ids = BTreeMap::new();
    for index in used {
        let id = usize::try_from(index)
            .ok()
            .and_then(|index| source.streams.get(index))
            .and_then(|stream| stream.metadata.id.as_deref())
            .and_then(|id| id.parse::<u32>().ok());
        match id {
            Some(id) => {
                ids.insert(index, id);
            }
            None => return BTreeMap::new(),
        }
    }
    ids
}

/// How a subtitle track is carried: copied when Matroska holds its codec,
/// written as SRT when it is MP4 timed text or CEA-608 captions. Anything
/// else cannot be carried, and the job is refused.
fn plan_subtitle(index: u32, stream: &StreamDetail) -> AppResult<PlannedSubtitle> {
    use scryer_transcode_command::SubtitleCodec;
    let name = stream
        .codec
        .as_ref()
        .map(|codec| codec.as_str().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let codec = subtitle_codec(&name);
    let action = if codec.matroska_holds() {
        Some(PlannedSubtitleAction::Copy)
    } else if matches!(codec, SubtitleCodec::MovText | SubtitleCodec::Eia608) {
        Some(PlannedSubtitleAction::Srt)
    } else {
        None
    };
    match action {
        Some(action) => Ok(PlannedSubtitle {
            codec: name,
            action,
        }),
        None => Err(AppError::validation_refused_with_facts(
            refusal::JobReason::SubtitleUnsupported,
            "The media file has a subtitle track a transcode cannot carry.",
            vec![
                RefusalFact::new(refusal::STREAM_FACT, index.to_string()),
                RefusalFact::new(refusal::CODEC_FACT, name),
            ],
        )),
    }
}

fn stream_index(index: usize) -> AppResult<u32> {
    u32::try_from(index).map_err(|_| {
        AppError::validation_refused(
            refusal::JobReason::SourceFormatUnsupported,
            "The media file has more streams than a transcode reads.",
        )
    })
}

fn is_attached_picture(stream: &StreamDetail) -> bool {
    stream.metadata.disposition.attached_picture == Some(true)
}

/// The analysis's selected video, or the first video that is not cover art.
fn main_video_index(source: &AnalysisDetails) -> Option<u32> {
    let selected = source.selected_video();
    source
        .streams
        .iter()
        .position(|stream| selected.is_some_and(|chosen| std::ptr::eq(chosen, stream)))
        .or_else(|| {
            source
                .streams
                .iter()
                .position(|stream| stream.kind == StreamKind::Video && !is_attached_picture(stream))
        })
        .and_then(|index| u32::try_from(index).ok())
}

/// What a video's scanned pictures ask of its encode
/// ([`picture_scan_check`]).
#[derive(Debug)]
enum PictureScan {
    /// Every picture read is progressive, or the stream states it is: the
    /// encode takes the frames as they are.
    Progressive,
    /// The encode goes ahead as it is, with a notice that not every picture
    /// could be told apart.
    Undecided(PlanNotice),
    /// The worker samples the pictures and treats their fields
    /// ([`PlannedVideo::fields`]).
    Treat,
    /// Every picture read is progressive, but the source may be film
    /// flagged for 3:2 pulldown: a worker that gives film its rate samples
    /// it ([`PlannedFields::film_only`]).
    AskFilmRate,
}

/// Whether whole-frame pictures may be film flagged for 3:2 pulldown: MPEG-2
/// video at a nominal 30000/1001, which is what a DVD's film is.
fn may_be_flagged_film(stream: &StreamDetail) -> bool {
    use scryer_media_types::Codec;
    const NTSC_FPS: f64 = 30_000.0 / 1_001.0;
    let metadata = &stream.metadata;
    let nominal = metadata
        .declared_frame_rate
        .and_then(|rate| rate.as_f64())
        .or(metadata.nominal_frame_rate_fps);
    stream.codec.as_ref() == Some(&Codec::Mpeg2Video)
        && nominal.is_some_and(|fps| (fps - NTSC_FPS).abs() < 0.01)
}

/// Whether an encode of the video may start, by how its pictures are
/// scanned. A video the analysis did not find wholly progressive, whether
/// by the pictures it read or the field order the stream states, is
/// treated when `treat` says the encode can: the worker samples its
/// pictures and inverse telecines or deinterlaces them by what it finds.
/// One found wholly progressive is sampled only when it may be flagged film
/// ([`may_be_flagged_film`]).
///
/// An encode that cannot treat them (an Expert encode, whose arguments
/// stand in for every modelled setting, or a source with no duration to
/// place samples by) keeps the earlier rules: most pictures it could decide
/// being interlaced refuses; otherwise the encode goes ahead, with a notice
/// when not every picture read is progressive. Without pictures read, a
/// declared interlaced order refuses, as unknown when the codec's pictures
/// are ones the analysis reads (an older analysis, whose order came from
/// the sequence header alone), and no order at all gets the notice.
fn picture_scan_check(index: u32, stream: &StreamDetail, treat: bool) -> AppResult<PictureScan> {
    use scryer_media_types::Codec;
    let codec = stream.codec.as_ref();
    if matches!(codec, Some(Codec::Av1 | Codec::Vp8 | Codec::Vp9)) {
        // These codecs have no field coding.
        return Ok(PictureScan::Progressive);
    }
    let order = stream.metadata.field_order.as_deref();
    let scan = stream.metadata.picture_scan.as_ref();
    let progressive = match scan {
        Some(scan) => scan.progressive == scan.pictures,
        None => order == Some("progressive"),
    };
    if progressive {
        return Ok(if treat && may_be_flagged_film(stream) {
            PictureScan::AskFilmRate
        } else {
            PictureScan::Progressive
        });
    }
    if treat {
        return Ok(PictureScan::Treat);
    }
    let interlaced_order = order.filter(|order| *order != "progressive");
    let interlaced = |pictures: &[RefusalFact]| {
        let mut facts = vec![
            RefusalFact::new(refusal::STREAM_FACT, index.to_string()),
            RefusalFact::new(
                refusal::FIELD_ORDER_FACT,
                interlaced_order.unwrap_or("interlaced"),
            ),
        ];
        facts.extend_from_slice(pictures);
        AppError::validation_refused_with_facts(
            refusal::JobReason::SourceInterlaced,
            "The source video is interlaced, and this encode cannot treat its fields.",
            facts,
        )
    };
    let undecided = |scan: Option<&scryer_media_types::PictureScan>| {
        let mut notice = PlanNotice::new(notice::PlanNoticeCode::ScanUndecided)
            .with(notice::STREAM_FACT, index.to_string());
        if let Some(scan) = scan {
            notice = notice
                .with(notice::PICTURES_FACT, scan.pictures.to_string())
                .with(
                    notice::PROGRESSIVE_PICTURES_FACT,
                    scan.progressive.to_string(),
                )
                .with(
                    notice::INTERLACED_PICTURES_FACT,
                    scan.interlaced.to_string(),
                );
        }
        PictureScan::Undecided(notice)
    };
    match scan {
        Some(scan) if scan.interlaced > 0 && scan.interlaced >= scan.progressive => {
            Err(interlaced(&[
                RefusalFact::new(refusal::PICTURES_FACT, scan.pictures.to_string()),
                RefusalFact::new(
                    refusal::INTERLACED_PICTURES_FACT,
                    scan.interlaced.to_string(),
                ),
            ]))
        }
        Some(scan) => Ok(undecided(Some(scan))),
        None if interlaced_order.is_some()
            && matches!(
                codec,
                Some(Codec::H264 | Codec::Hevc | Codec::Mpeg1Video | Codec::Mpeg2Video)
            ) =>
        {
            Err(AppError::validation_refused_with_facts(
                refusal::JobReason::SourceScanUnknown,
                "The analysis did not read the source video's pictures, so it cannot tell whether they are interlaced.",
                vec![
                    RefusalFact::new(refusal::STREAM_FACT, index.to_string()),
                    RefusalFact::new(
                        refusal::CODEC_FACT,
                        codec.map(Codec::as_str).unwrap_or("unknown"),
                    ),
                ],
            ))
        }
        None if interlaced_order.is_some() => Err(interlaced(&[])),
        None => Ok(undecided(None)),
    }
}

/// The field treatment a scan asks of an encode, and the notice it gives.
fn scan_outcome(
    scan: PictureScan,
    source: &AnalysisDetails,
) -> (Option<PlannedFields>, Option<PlanNotice>) {
    match scan {
        PictureScan::Progressive => (None, None),
        PictureScan::Undecided(notice) => (None, Some(notice)),
        PictureScan::Treat => (duration_us(source).map(PlannedFields::sampled), None),
        PictureScan::AskFilmRate => (
            duration_us(source).map(|duration_us| PlannedFields {
                film_only: true,
                ..PlannedFields::sampled(duration_us)
            }),
            None,
        ),
    }
}

/// The video of an Expert profile's encode: its arguments, checked, and
/// the encoder they name, which is the only one the job runs on. None of
/// the modelled choices apply: no content tuning, no HDR or colour
/// handling of Scryer's own, no rate cap, no depth, crop or scale. The
/// source's display turn is still carried by the join.
fn plan_expert_video(
    index: u32,
    stream: &StreamDetail,
    arguments: &[String],
    source: &AnalysisDetails,
) -> AppResult<PlannedVideo> {
    use scryer_transcode_command::expert::Side;
    super::expert::check(arguments, Side::Video)?;
    let encoder = super::expert::video_encoder(arguments)?;
    // A profile 5 picture is IPT, which nothing shows without the Dolby
    // Vision the arguments cannot carry over.
    if stream.hdr_format().is_some()
        && let Some(dovi) = &stream.metadata.hdr.dovi
        && dovi.base_layer_compatibility_id.is_none_or(|id| id == 0)
        && stream.metadata.hdr.dolby_vision == Some(true)
    {
        return Err(AppError::validation_refused_with_facts(
            refusal::JobReason::SettingUnsupported,
            "Expert arguments cannot encode a Dolby Vision picture that has no base layer of its own.",
            vec![RefusalFact::new(
                refusal::SETTING_FACT,
                super::expert::VIDEO_FIELD,
            )],
        ));
    }
    let (width, height) = stream.picture_size();
    let pixels = width
        .zip(height)
        .and_then(|(w, h)| u64::try_from(i64::from(w) * i64::from(h)).ok());
    Ok(PlannedVideo {
        stream: index,
        format: encoder.format(),
        hardware: if encoder.is_software() {
            TranscodeHardware::CpuOnly
        } else {
            TranscodeHardware::GpuOnly
        },
        pinned_encoder: Some(encoder),
        // Unread: the arguments set the encoder's rate.
        quality: PlannedQuality::Preset {
            preset: TranscodeQualityPreset::High,
        },
        effort: TranscodeEffort::Normal,
        preset: None,
        film_grain: None,
        key_interval: None,
        source_bits_per_second: stream
            .metadata
            .bitrate_bps
            .or(stream.metadata.estimated_bitrate_bps)
            .or(source.overall_bitrate_bps),
        source_pixels: pixels,
        source_pixels_per_second: pixels
            .zip(read_frame_rate(stream))
            .map(|(pixels, fps)| (pixels as f64 * fps) as u64),
        colour: None,
        hdr: None,
        bit_depth: PlannedBitDepth::Source,
        source_bit_depth: stream
            .metadata
            .bit_depth
            .and_then(|depth| u8::try_from(depth).ok())
            .filter(|depth| *depth > 0),
        odd_size: false,
        scale: None,
        tonemap: None,
        fields: None,
        rate_cap: None,
        dolby_vision: false,
        dolby_vision_ipt: false,
        dolby_vision_hrd: None,
        dolby_vision_dual_layer: false,
        turn: planned_turn(stream),
        container_colour: false,
        expert: Some(arguments.to_vec()),
    })
}

/// The audio of an Expert profile's encode: every audio track, encoded as
/// the arguments say, or copied when there are none.
fn plan_expert_audio(
    arguments: &[String],
    source: &AnalysisDetails,
    tracks: &mut Vec<PlannedTrack>,
) -> AppResult<()> {
    use scryer_transcode_command::expert::Side;
    if !arguments.is_empty() {
        super::expert::check(arguments, Side::Audio)?;
    }
    for (index, stream) in source.streams.iter().enumerate() {
        if stream.kind != StreamKind::Audio {
            continue;
        }
        let index = stream_index(index)?;
        tracks.push(if arguments.is_empty() {
            PlannedTrack::copy(index)
        } else {
            PlannedTrack::Audio {
                stream: index,
                default: None,
            }
        });
    }
    Ok(())
}

fn plan_video(
    index: u32,
    stream: &StreamDetail,
    settings: &TranscodeVideo,
    source: &AnalysisDetails,
) -> AppResult<PlannedVideo> {
    let (width, height) = stream.picture_size();
    let hdr_format = stream.hdr_format();
    let is_hdr = hdr_format.is_some();
    if let Some(field) = not_carried_out::in_video(settings).next() {
        return Err(unsupported(field));
    }
    let scale = planned_scale(settings.resolution, width, height)?;
    // A profile that writes SDR tone maps an HDR source; an SDR source is
    // encoded as it is.
    let to_sdr = writes_sdr(settings);
    let tonemap = if to_sdr {
        tone_map_source(stream)?.map(|source| PlannedTonemap {
            source,
            peak_nits: tone_map_peak(stream),
        })
    } else {
        None
    };
    // H.264 states no wide-gamut colour without a tone map.
    if settings.format.sdr_only() && tonemap.is_none() && wide_gamut(stream) {
        return Err(unsupported("video.format"));
    }
    // A scaled picture does not keep Dolby Vision: its RPU is not carried
    // across a change of size, so the pass drops it as "Keep HDR, drop
    // Dolby Vision" does, whatever the profile's HDR setting.
    let keeps = !to_sdr && keeps_dolby_vision(settings.hdr);
    let dolby_vision = keeps && scale.is_none() && has_dolby_vision(stream);
    let mut dolby_vision_ipt = false;
    // Written as SDR, the Dolby Vision is dropped with the rest of the HDR
    // metadata; a profile 5 source was refused above.
    if dolby_vision {
        dolby_vision_ipt = dolby_vision_encodable(stream, settings.format)?;
        if let Some(setting) = dolby_vision_ruled_out_by(settings) {
            return Err(dolby_vision_setting_refused(setting));
        }
    } else if !to_sdr
        && is_hdr
        && let Some(dovi) = &stream.metadata.hdr.dovi
    {
        // Dropped on purpose, or by the scale: its base layer is kept only
        // when it is a picture of its own.
        let compatible = dovi.base_layer_compatibility_id.is_some_and(|id| id != 0);
        if !compatible && stream.metadata.hdr.dolby_vision == Some(true) {
            let dropped_by = if keeps && scale.is_some() {
                RESOLUTION_SETTING
            } else {
                "video.hdr"
            };
            return Err(unsupported(dropped_by));
        }
    }
    let pixels = |w: Option<i32>, h: Option<i32>| {
        w.zip(h)
            .and_then(|(w, h)| u64::try_from(i64::from(w) * i64::from(h)).ok())
    };
    let source_pixels = pixels(width, height);
    // The picture the encoder is given: the scaled size, or the source's.
    let (width, height) = match scale {
        Some(scale) => (
            i32::try_from(scale.width).ok(),
            i32::try_from(scale.height).ok(),
        ),
        None => (width, height),
    };
    // A pass encodes at the source's own bit depth: it sets no pixel
    // format, so a depth the source does not have cannot be produced yet.
    let source_bit_depth = stream
        .metadata
        .bit_depth
        .and_then(|depth| u8::try_from(depth).ok())
        .filter(|depth| *depth > 0);
    // H.264, and a tone map, write 8 bits at the source's depth (the
    // worker converts the picture), so a tone map that keeps more states
    // ten.
    let eight_at_source = settings.format.sdr_only() || tonemap.is_some();
    let bit_depth = match settings.bit_depth {
        _ if settings.format.sdr_only() => PlannedBitDepth::Source,
        TranscodeBitDepth::Ten if tonemap.is_some() => PlannedBitDepth::Ten,
        TranscodeBitDepth::SameAsSource | TranscodeBitDepth::Eight if tonemap.is_some() => {
            if settings.bit_depth == TranscodeBitDepth::SameAsSource
                && source_bit_depth.is_some_and(|depth| depth > 8)
            {
                PlannedBitDepth::Ten
            } else {
                PlannedBitDepth::Source
            }
        }
        // A 10-bit source is already at the depth asked for.
        TranscodeBitDepth::Ten if source_bit_depth == Some(10) => PlannedBitDepth::Source,
        TranscodeBitDepth::Ten => PlannedBitDepth::Ten,
        TranscodeBitDepth::SameAsSource => PlannedBitDepth::Source,
        // An 8-bit source, or one whose depth was not read, is encoded at
        // its own depth; only a deeper one is cut to 8 bits.
        TranscodeBitDepth::Eight if source_bit_depth.is_some_and(|depth| depth > 8) => {
            PlannedBitDepth::Eight
        }
        TranscodeBitDepth::Eight => PlannedBitDepth::Source,
    };
    // Every encode is 4:2:0. At the source's depth a hardware encoder is
    // given no pixel format and may keep a 4:2:2 or 4:4:4 source's chroma,
    // so such a source is encoded at a stated 10 bits, which every encoder
    // takes as 4:2:0 and which keeps the most of the source's detail. A
    // profile that asks for 8 bits keeps them.
    let not_420 = stream.metadata.chroma_subsampling.is_some_and(|chroma| {
        !matches!(
            chroma,
            scryer_media_types::ChromaSubsampling::Yuv420
                | scryer_media_types::ChromaSubsampling::Monochrome
        )
    });
    let bit_depth = if not_420
        && bit_depth == PlannedBitDepth::Source
        && settings.bit_depth != TranscodeBitDepth::Eight
        && !eight_at_source
    {
        PlannedBitDepth::Ten
    } else {
        bit_depth
    };
    // The pass builder makes 8-bit output only of a picture it is told is
    // SDR; an HDR picture cut to 8 bits is refused there, so it is refused
    // here by the same code.
    if bit_depth == PlannedBitDepth::Eight
        && (is_hdr
            || colour_of(stream).and_then(|colour| colour.transfer) != Some(PlannedTransfer::Bt709))
    {
        return Err(bit_depth_refused());
    }
    let planned = PlannedVideo {
        stream: index,
        format: settings.format,
        hardware: settings.hardware,
        pinned_encoder: None,
        quality: match (settings.quality_preset, settings.quality_scale) {
            (_, Some(value)) => PlannedQuality::Scale { value },
            (Some(preset), None) => PlannedQuality::Preset { preset },
            (None, None) => PlannedQuality::Preset {
                preset: TranscodeQualityPreset::High,
            },
        },
        effort: settings.effort,
        preset: None,
        film_grain: None,
        key_interval: None,
        // A scaled picture's share of the source's rate, by its pixels.
        source_bits_per_second: stream
            .metadata
            .bitrate_bps
            .or(stream.metadata.estimated_bitrate_bps)
            .or(source.overall_bitrate_bps)
            .map(|bps| match (scale, source_pixels, pixels(width, height)) {
                (Some(_), Some(before), Some(after)) if before > 0 => {
                    (bps as f64 * after as f64 / before as f64) as u64
                }
                _ => bps,
            }),
        source_pixels: pixels(width, height),
        source_pixels_per_second: pixels(width, height)
            .zip(read_frame_rate(stream))
            .map(|(pixels, fps)| (pixels as f64 * fps) as u64),
        // A profile 5 picture keeps the decoder's own colour tags, which
        // tell ffmpeg to write profile 5 again; HDR10 tags or metadata
        // would relabel its IPT base as HDR10. A tone-mapped picture is
        // tagged BT.709 by the worker, and SDR carries no HDR metadata.
        colour: colour_of(stream).filter(|_| !dolby_vision_ipt && tonemap.is_none()),
        hdr: is_hdr
            .then(|| hdr_of(stream))
            .flatten()
            .filter(|_| !dolby_vision_ipt && !to_sdr),
        bit_depth,
        source_bit_depth,
        odd_size: width.is_some_and(|w| w % 2 != 0) || height.is_some_and(|h| h % 2 != 0),
        scale,
        tonemap,
        // Set by the picture scan ([`picture_scan_check`]).
        fields: None,
        rate_cap: None,
        dolby_vision,
        dolby_vision_ipt,
        dolby_vision_hrd: (dolby_vision && settings.format == TranscodeVideoFormat::Hevc).then(
            || {
                // x265 crops an odd picture to even; a size not read is
                // taken as 4K.
                let even = |side: Option<i32>, unread: u32| {
                    side.and_then(|side| u32::try_from(side).ok())
                        .map_or(unread, |side| side & !1)
                };
                dolby_vision_hrd(even(width, 3840), even(height, 2160), frame_rate(stream))
            },
        ),
        dolby_vision_dual_layer: dolby_vision && dolby_vision_dual_layer(stream),
        turn: planned_turn(stream),
        container_colour: !dolby_vision_ipt
            && tonemap.is_none()
            && colour_of(stream).is_some()
            && stream.metadata.color.provenance != scryer_media_types::Provenance::Bitstream,
        expert: None,
    };
    // 8-bit output is made by software encoders only.
    if planned.bit_depth == PlannedBitDepth::Eight
        && (settings.hardware == TranscodeHardware::GpuOnly
            || planned
                .pinned_encoder
                .is_some_and(|encoder| !encoder.is_software()))
    {
        return Err(bit_depth_refused());
    }
    Ok(planned)
}

/// Whether the profile writes SDR: H.264 always, other formats when their
/// HDR setting converts to SDR.
pub fn writes_sdr(settings: &TranscodeVideo) -> bool {
    settings.format.sdr_only() || settings.hdr == TranscodeHdr::ToSdr
}

/// The transfer a tone map reads from `stream`, or `None` for an SDR
/// picture, from the analysis already in hand: the colour tags, then the
/// Dolby Vision base layer's signal, then the HDR formats it read. A Dolby
/// Vision profile 5 picture, which has no HDR10 base, is refused; so is an
/// HDR picture whose transfer none of these say.
fn tone_map_source(stream: &StreamDetail) -> AppResult<Option<PlannedTonemapSource>> {
    let hdr = &stream.metadata.hdr;
    let dovi = hdr.dovi.as_ref();
    let profile = dovi.and_then(|dovi| dovi.profile);
    let compatibility = dovi.and_then(|dovi| dovi.base_layer_compatibility_id);
    if profile == Some(5) {
        return Err(tone_map_refused(
            refusal::JobReason::TonemapDolbyVisionIpt,
            "The media file is Dolby Vision profile 5, which has no HDR10 picture to convert to SDR.",
            profile,
            compatibility,
        ));
    }
    match colour_of(stream).and_then(|colour| colour.transfer) {
        Some(PlannedTransfer::Smpte2084) => return Ok(Some(PlannedTonemapSource::Pq)),
        Some(PlannedTransfer::AribStdB67) => return Ok(Some(PlannedTonemapSource::Hlg)),
        Some(PlannedTransfer::Bt709) => return Ok(None),
        None => {}
    }
    if stream.hdr_format().is_none() {
        return Ok(None);
    }
    let source = match compatibility {
        Some(1 | 6) => Some(PlannedTonemapSource::Pq),
        Some(4) => Some(PlannedTonemapSource::Hlg),
        Some(2) => return Ok(None),
        _ if hdr.hlg == Some(true) => Some(PlannedTonemapSource::Hlg),
        _ if hdr.hdr10 == Some(true) || hdr.hdr10plus == Some(true) => {
            Some(PlannedTonemapSource::Pq)
        }
        _ => None,
    };
    source.map(Some).ok_or_else(|| {
        tone_map_refused(
            refusal::JobReason::TonemapSourceUnknown,
            "The media file is HDR, and its analysis does not say which transfer to convert to SDR from.",
            profile,
            compatibility,
        )
    })
}

fn tone_map_refused(
    reason: refusal::JobReason,
    message: &str,
    profile: Option<u8>,
    compatibility: Option<u8>,
) -> AppError {
    let mut facts = vec![RefusalFact::new(refusal::SETTING_FACT, "video.hdr")];
    if let Some(profile) = profile {
        facts.push(RefusalFact::new(
            refusal::DOVI_PROFILE_FACT,
            profile.to_string(),
        ));
    }
    if let Some(compatibility) = compatibility {
        facts.push(RefusalFact::new(
            refusal::DOVI_COMPATIBILITY_FACT,
            compatibility.to_string(),
        ));
    }
    AppError::validation_refused_with_facts(reason, message, facts)
}

/// The peak a tone map takes for `stream`: its MaxCLL, else its mastering
/// display's peak, held within [`TONEMAP_PEAK_NITS`]; `None` when it states
/// neither.
fn tone_map_peak(stream: &StreamDetail) -> Option<u16> {
    let colour = &stream.metadata.color;
    let max_cll = colour
        .content_light
        .as_ref()
        .and_then(|light| light.max_cll)
        .map(f64::from);
    let mastering = colour
        .mastering_display
        .as_ref()
        .and_then(|display| display.max_luminance);
    let peak = max_cll
        .filter(|nits| nits.is_finite() && *nits > 0.0)
        .or_else(|| mastering.filter(|nits| nits.is_finite() && *nits > 0.0))?;
    let (low, high) = (*TONEMAP_PEAK_NITS.start(), *TONEMAP_PEAK_NITS.end());
    Some(peak.round().clamp(f64::from(low), f64::from(high)) as u16)
}

/// Whether `stream` states BT.2020 primaries or matrix: a picture an SDR
/// format cannot describe without a tone map.
fn wide_gamut(stream: &StreamDetail) -> bool {
    colour_of(stream).is_some_and(|colour| {
        colour.primaries == Some(PlannedPrimaries::Bt2020)
            || colour.matrix == Some(PlannedMatrix::Bt2020Nc)
    })
}

/// The bit depth the pass builder refuses, by its own guard code.
fn bit_depth_refused() -> AppError {
    AppError::validation_refused_with_facts(
        refusal::JobReason::SettingUnsupported,
        "8-bit output is made only by a software encoder, of a picture that is not HDR.",
        vec![
            RefusalFact::new(refusal::SETTING_FACT, "video.bitDepth"),
            RefusalFact::new(refusal::GUARD_FACT, command_codes::BIT_DEPTH),
        ],
    )
}

/// Whether a profile's HDR setting keeps a source's Dolby Vision: every
/// setting but "Keep HDR, drop Dolby Vision" and "Convert to SDR".
pub fn keeps_dolby_vision(hdr: TranscodeHdr) -> bool {
    matches!(hdr, TranscodeHdr::Keep | TranscodeHdr::Automatic)
}

/// Whether the video stream has Dolby Vision: a configuration record, or
/// the analysis says so without one.
/// Whether the source's Dolby Vision is dual layer: profile 7, or a stated
/// enhancement layer.
fn dolby_vision_dual_layer(stream: &StreamDetail) -> bool {
    stream
        .metadata
        .hdr
        .dovi
        .as_ref()
        .is_some_and(|dovi| dovi.profile == Some(7) || dovi.enhancement_layer_present == Some(true))
}

/// The source's frame rate, as declared, measured or stated; 60 when none
/// is read, which never gives a lower Dolby Vision level than the
/// picture's.
fn frame_rate(stream: &StreamDetail) -> f64 {
    read_frame_rate(stream).unwrap_or(60.0)
}

/// The source's frame rate, as declared, measured or stated.
fn read_frame_rate(stream: &StreamDetail) -> Option<f64> {
    let metadata = &stream.metadata;
    metadata
        .declared_frame_rate
        .and_then(|rate| rate.as_f64())
        .or_else(|| metadata.observed_frame_rate.and_then(|rate| rate.as_f64()))
        .or(metadata.nominal_frame_rate_fps)
        .filter(|fps| fps.is_finite() && *fps > 0.0)
}

fn has_dolby_vision(stream: &StreamDetail) -> bool {
    stream.metadata.hdr.dovi.is_some() || stream.metadata.hdr.dolby_vision == Some(true)
}

/// Refuses Dolby Vision an encode to `format` cannot carry, and says
/// whether the source is profile 5 (an IPT base layer).
///
/// ffmpeg's encoders are not given the source's RPU before they start, so
/// `dovi_configure_ext` (libavcodec/dovi_rpuenc.c) chooses the profile and
/// base-layer signal from the codec and the colour tags alone: BT.2020 with
/// PQ (HDR10), BT.2020 with HLG, or BT.709 (SDR) become 10.1, 10.4 and 10.2
/// on AV1, and 8.1, 8.4 and 8.2 on HEVC. Profile 7 or 8 base layers are one
/// of these when the tags say the same as the record. Profile 7's
/// enhancement layer is not carried into the encode; its RPU is.
///
/// On HEVC alone, unspecified or IPT colour is profile 5 again; AV1 has no
/// such signal and would label the IPT picture by its tags, so a profile 5
/// source is encoded to HEVC only. x265 writes 8.1 only with a mastering
/// display: ffmpeg hands it the one the source's first frame carries (a
/// global frame side data, cloned to the encoder in `fftools`), which the
/// probe of the file need not have read, so it is not asked for here.
fn dolby_vision_encodable(stream: &StreamDetail, format: TranscodeVideoFormat) -> AppResult<bool> {
    let dovi = stream.metadata.hdr.dovi.as_ref();
    let profile = dovi.and_then(|dovi| dovi.profile);
    let compatibility = dovi.and_then(|dovi| dovi.base_layer_compatibility_id);
    let hevc = stream
        .codec
        .as_ref()
        .is_some_and(|codec| codec.as_str() == "hevc");
    let colour = colour_of(stream).unwrap_or_default();
    let bt2020 = colour.primaries == Some(PlannedPrimaries::Bt2020)
        && colour.matrix == Some(PlannedMatrix::Bt2020Nc);
    let base_layer_tagged = match compatibility {
        // HDR10, and profile 7's HDR10 base layer.
        Some(1 | 6) => bt2020 && colour.transfer == Some(PlannedTransfer::Smpte2084),
        Some(4) => bt2020 && colour.transfer == Some(PlannedTransfer::AribStdB67),
        Some(2) => {
            colour.primaries == Some(PlannedPrimaries::Bt709)
                && colour.matrix == Some(PlannedMatrix::Bt709)
                && colour.transfer == Some(PlannedTransfer::Bt709)
        }
        _ => false,
    };
    let raw = &stream.metadata.color;
    // ffmpeg reads profile 5 from IPT colour (matrix 15), or from matrix
    // and transfer both unspecified (2, or not stated at all).
    let unspecified = |value: Option<u32>| value.is_none_or(|value| value == 2);
    let ipt_tagged =
        raw.matrix == Some(15) || (unspecified(raw.matrix) && unspecified(raw.transfer));
    let on_hevc = format == TranscodeVideoFormat::Hevc;
    if hevc && on_hevc && profile == Some(5) && ipt_tagged {
        return Ok(true);
    }
    if hevc && matches!(profile, Some(7 | 8)) && base_layer_tagged {
        return Ok(false);
    }
    let mut facts = Vec::new();
    if let Some(profile) = profile {
        facts.push(RefusalFact::new(
            refusal::DOVI_PROFILE_FACT,
            profile.to_string(),
        ));
    }
    if let Some(compatibility) = compatibility {
        facts.push(RefusalFact::new(
            refusal::DOVI_COMPATIBILITY_FACT,
            compatibility.to_string(),
        ));
    }
    Err(AppError::validation_refused_with_facts(
        refusal::JobReason::DolbyVisionSourceUnsupported,
        "The media file's Dolby Vision cannot be carried into an encode.",
        facts,
    ))
}

/// The profile video setting that rules out every encoder that writes
/// Dolby Vision, if one does: only software encoders carry it, at 10 bits
/// (SVT-AV1 or libaom for AV1, x265 for HEVC).
pub fn dolby_vision_ruled_out_by(settings: &TranscodeVideo) -> Option<&'static str> {
    if settings.hardware == TranscodeHardware::GpuOnly {
        return Some("video.hardware");
    }
    if settings.bit_depth == TranscodeBitDepth::Eight {
        return Some("video.bitDepth");
    }
    None
}

fn dolby_vision_setting_refused(setting: &'static str) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::JobReason::DolbyVisionSettingUnsupported,
        "The media file has Dolby Vision, which only a 10-bit encode by SVT-AV1, libaom or x265 carries.",
        vec![RefusalFact::new(refusal::SETTING_FACT, setting)],
    )
}

/// The profile setting a scale is refused or loses Dolby Vision by.
const RESOLUTION_SETTING: &str = "video.resolution";

fn resolution_height(resolution: TranscodeResolution) -> Option<u32> {
    match resolution {
        TranscodeResolution::SameAsSource => None,
        TranscodeResolution::P2160 => Some(2160),
        TranscodeResolution::P1080 => Some(1080),
        TranscodeResolution::P720 => Some(720),
        TranscodeResolution::P480 => Some(480),
    }
}

/// Whether `resolution` scales down a disc title's picture, before its size
/// is read: any size below 2160p, the most a Blu-ray holds. A 2160p
/// profile leaves a disc's picture as it is.
pub fn scales_a_disc(resolution: TranscodeResolution) -> bool {
    resolution_height(resolution).is_some_and(|height| height < 2160)
}

/// `numerator / denominator` rounded to the nearest even number, at least 2.
fn nearest_even(numerator: u64, denominator: u64) -> u32 {
    let halves = (numerator + denominator) / (2 * denominator);
    u32::try_from(halves.max(1) * 2).unwrap_or(!1)
}

/// The size a profile's resolution scales the stored picture down to: the
/// largest even size within a 16:9 box of that height (3840x2160,
/// 1920x1080, 1280x720 and 854x480) that keeps the picture's shape. The
/// scaler keeps the display aspect ratio of an anamorphic picture by its
/// pixel aspect ratio. A picture already within the box is never scaled
/// up: `None`, as for "Same as source". A picture whose size the analysis
/// did not read cannot be scaled to a set size, and is refused.
fn planned_scale(
    resolution: TranscodeResolution,
    width: Option<i32>,
    height: Option<i32>,
) -> AppResult<Option<PlannedScale>> {
    let Some(box_height) = resolution_height(resolution) else {
        return Ok(None);
    };
    let box_width = nearest_even(u64::from(box_height) * 16, 9);
    let side = |side: Option<i32>| {
        side.and_then(|side| u32::try_from(side).ok())
            .filter(|side| *side > 0)
    };
    let (Some(width), Some(height)) = (side(width), side(height)) else {
        return Err(unsupported(RESOLUTION_SETTING));
    };
    if width <= box_width && height <= box_height {
        return Ok(None);
    }
    let (w, h) = (u64::from(width), u64::from(height));
    // The side that reaches the box first sets the scale.
    let scale = if w * u64::from(box_height) > u64::from(box_width) * h {
        PlannedScale {
            width: box_width,
            height: nearest_even(h * u64::from(box_width), w),
        }
    } else {
        PlannedScale {
            width: nearest_even(w * u64::from(box_height), h),
            height: box_height,
        }
    };
    Ok(Some(scale))
}

fn colour_of(stream: &StreamDetail) -> Option<PlannedColour> {
    let colour = &stream.metadata.color;
    let planned = PlannedColour {
        primaries: match colour.primaries {
            Some(1) => Some(PlannedPrimaries::Bt709),
            Some(9) => Some(PlannedPrimaries::Bt2020),
            _ => None,
        },
        transfer: match colour.transfer {
            Some(1) => Some(PlannedTransfer::Bt709),
            Some(16) => Some(PlannedTransfer::Smpte2084),
            Some(18) => Some(PlannedTransfer::AribStdB67),
            _ => None,
        },
        matrix: match colour.matrix {
            Some(1) => Some(PlannedMatrix::Bt709),
            Some(9) => Some(PlannedMatrix::Bt2020Nc),
            _ => None,
        },
        range: colour.full_range.map(|full| {
            if full {
                PlannedRange::Pc
            } else {
                PlannedRange::Tv
            }
        }),
    };
    (planned != PlannedColour::default()).then_some(planned)
}

fn hdr_of(stream: &StreamDetail) -> Option<PlannedHdr> {
    let colour = &stream.metadata.color;
    let chroma = |x: Option<f64>, y: Option<f64>| -> Option<[u16; 2]> {
        let scale = |v: f64| {
            let scaled = (v * 50_000.0).round();
            (0.0..=50_000.0).contains(&scaled).then_some(scaled as u16)
        };
        Some([scale(x?)?, scale(y?)?])
    };
    let mastering = colour.mastering_display.as_ref().and_then(|m| {
        let luminance = |v: f64| {
            let scaled = (v * 10_000.0).round();
            (0.0..=1e8).contains(&scaled).then_some(scaled as u32)
        };
        let planned = PlannedMastering {
            red: chroma(m.red_x, m.red_y)?,
            green: chroma(m.green_x, m.green_y)?,
            blue: chroma(m.blue_x, m.blue_y)?,
            white: chroma(m.white_x, m.white_y)?,
            max_luminance: luminance(m.max_luminance?)?,
            min_luminance: luminance(m.min_luminance?)?,
        };
        (planned.max_luminance > 0 && planned.min_luminance < planned.max_luminance)
            .then_some(planned)
    });
    let content_light = colour.content_light.as_ref().and_then(|light| {
        Some([
            u16::try_from(light.max_cll?).ok()?,
            u16::try_from(light.max_fall?).ok()?,
        ])
    });
    (mastering.is_some() || content_light.is_some()).then_some(PlannedHdr {
        mastering,
        content_light,
    })
}

/// Whether an audio stream is lossless.
fn is_lossless(stream: &StreamDetail) -> bool {
    let Some(codec) = &stream.codec else {
        return false;
    };
    let name = codec.as_str();
    matches!(name, "truehd" | "flac" | "mlp" | "alac" | "wmalossless")
        || name.starts_with("pcm_")
        || (name == "dts"
            && stream
                .metadata
                .profile
                .as_deref()
                .is_some_and(|profile| profile.contains("MA")))
}

/// The object-based audio a lossy codec carries that an Opus encode would
/// drop, by its `objectAudio` fact name: Dolby Atmos in E-AC-3, and DTS:X
/// in a lossy DTS stream. Only the probe's typed fact counts, never a
/// profile name.
fn lossy_object_audio(
    codec: &str,
    object: Option<scryer_media_types::ObjectAudio>,
) -> Option<&'static str> {
    use scryer_media_types::ObjectAudio;
    match (codec, object?) {
        ("eac3", ObjectAudio::DolbyAtmos) => Some("dolby_atmos"),
        ("dts", ObjectAudio::DtsX) => Some("dts_x"),
        _ => None,
    }
}

fn is_opus(stream: &StreamDetail) -> bool {
    stream
        .codec
        .as_ref()
        .is_some_and(|codec| codec.as_str() == "opus")
}

/// Whether an Opus track already has no more channels than `channels`
/// allows, so copying it honours the choice. A track whose channel count is
/// not known is taken to fit.
fn opus_fits_channels(stream: &StreamDetail, channels: TranscodeAudioChannels) -> bool {
    let Some(count) = stream.channels.filter(|count| *count > 0) else {
        return true;
    };
    match channels {
        TranscodeAudioChannels::SameAsSource => true,
        TranscodeAudioChannels::Stereo => count <= 2,
        TranscodeAudioChannels::Surround51 => count <= 6,
    }
}

/// Keep the audio tracks in `keep` and those whose language is not stated.
/// When nothing is known to keep, or no track would remain, every track is
/// kept: a transcode never writes a file without the source's audio.
fn keep_audio_languages(audio: &mut Vec<(u32, &StreamDetail)>, keep: &[String]) {
    if keep.is_empty() {
        return;
    }
    let kept: Vec<(u32, &StreamDetail)> = audio
        .iter()
        .copied()
        .filter(|(_, detail)| {
            match detail
                .language
                .as_deref()
                .and_then(crate::normalize_detected_audio_language_code)
                .filter(|code| code != "und")
            {
                Some(code) => keep.contains(&code),
                None => true,
            }
        })
        .collect();
    if !kept.is_empty() {
        *audio = kept;
    }
}

/// Opus bounds, as the pass checks them.
const OPUS_MAX_CHANNELS: u8 = 8;
const OPUS_MIN_BPS: u32 = 6_000;
const OPUS_MAX_BPS: u32 = 510_000;

fn plan_audio(
    settings: Option<&TranscodeAudio>,
    source: &AnalysisDetails,
    keep_languages: &[String],
    added_before: &BTreeSet<Option<String>>,
    tracks: &mut Vec<PlannedTrack>,
    notices: &mut Vec<PlanNotice>,
) -> AppResult<()> {
    let mut audio: Vec<(u32, &StreamDetail)> = source
        .streams
        .iter()
        .enumerate()
        .filter(|(_, stream)| stream.kind == StreamKind::Audio)
        .filter_map(|(index, stream)| Some((u32::try_from(index).ok()?, stream)))
        .collect();
    let Some(settings) = settings else {
        tracks.extend(audio.iter().map(|(stream, _)| PlannedTrack::copy(*stream)));
        return Ok(());
    };
    if let Some(field) = not_carried_out::in_audio(settings).next() {
        return Err(unsupported(field));
    }
    if settings.languages == TranscodeAudioLanguages::OriginalAndUser {
        keep_audio_languages(&mut audio, keep_languages);
    }
    let per_channel_kbps = u32::from(settings.bitrate_per_channel_kbps.unwrap_or(
        match settings.quality_preset {
            Some(TranscodeQualityPreset::Balanced) => 64,
            Some(TranscodeQualityPreset::SmallFile) => 48,
            Some(TranscodeQualityPreset::High) | None => 96,
        },
    ));
    let opus = |stream: u32, detail: &StreamDetail, channels: TranscodeAudioChannels| {
        let source_channels = detail
            .channels
            .and_then(|channels| u8::try_from(channels).ok())
            .filter(|channels| *channels > 0)
            .unwrap_or(2);
        let channels = match channels {
            TranscodeAudioChannels::Stereo => source_channels.min(2),
            TranscodeAudioChannels::SameAsSource => source_channels,
            TranscodeAudioChannels::Surround51 => source_channels.min(6),
        }
        .min(OPUS_MAX_CHANNELS);
        let target = per_channel_kbps * 1000 * u32::from(channels);
        // Re-encoding a lossy track at a higher rate than it has only
        // spends bits on its artifacts.
        let source_cap = (!is_lossless(detail))
            .then(|| {
                detail
                    .metadata
                    .bitrate_bps
                    .or(detail.metadata.estimated_bitrate_bps)
            })
            .flatten()
            .filter(|bps| *bps > 0)
            .map(|bps| u32::try_from(bps).unwrap_or(u32::MAX));
        let bits_per_second = source_cap
            .map_or(target, |cap| target.min(cap))
            .clamp(OPUS_MIN_BPS, OPUS_MAX_BPS);
        PlannedTrack::Opus {
            stream,
            channels,
            bits_per_second,
            added: false,
            default: None,
        }
    };
    match settings.action {
        TranscodeAudioAction::ConvertEveryTrack => {
            for (stream, detail) in &audio {
                // Lossy object audio is copied: converting it keeps the
                // bed and loses the objects, for no gain in size.
                let objects = (!is_lossless(detail))
                    .then(|| {
                        lossy_object_audio(
                            detail.codec.as_ref()?.as_str(),
                            detail.metadata.object_audio,
                        )
                    })
                    .flatten();
                if let Some(objects) = objects {
                    notices.push(
                        PlanNotice::new(notice::PlanNoticeCode::ObjectAudioCopied)
                            .with(notice::STREAM_FACT, stream.to_string())
                            .with(notice::OBJECT_AUDIO_FACT, objects),
                    );
                }
                let keep = (is_opus(detail) && opus_fits_channels(detail, settings.channels))
                    || objects.is_some()
                    || (settings.lossless == TranscodeLosslessAudio::Keep && is_lossless(detail));
                tracks.push(if keep {
                    PlannedTrack::copy(*stream)
                } else {
                    opus(*stream, detail, settings.channels)
                });
            }
        }
        TranscodeAudioAction::AddStereoTrack => {
            tracks.extend(audio.iter().map(|(stream, _)| PlannedTrack::copy(*stream)));
            if let Some((stream, detail)) = stereo_source(&audio)
                .filter(|(_, detail)| !added_before.contains(&audio_language(detail)))
            {
                let mut stereo = opus(stream, detail, TranscodeAudioChannels::Stereo);
                if let PlannedTrack::Opus { added, .. } = &mut stereo {
                    *added = true;
                }
                tracks.push(stereo);
            }
        }
    }
    Ok(())
}

/// Whether an audio track serves an audience beside the main programme:
/// commentary, or a description for the visually impaired.
fn is_aside(detail: &StreamDetail) -> bool {
    detail.is_commentary() || detail.metadata.disposition.visual_impaired == Some(true)
}

fn audio_language(detail: &StreamDetail) -> Option<String> {
    detail
        .language
        .as_deref()
        .and_then(crate::normalize_detected_audio_language_code)
        .filter(|code| code != "und")
}

fn channel_count(detail: &StreamDetail) -> Option<i32> {
    detail.channels.filter(|channels| *channels > 0)
}

/// The kept track a stereo track is made from, or `None` when one would add
/// nothing. The source is the default main-programme track, else the first;
/// commentary and described-video tracks are used only when nothing else is
/// kept. A source of two channels or fewer, or of an unknown count, has
/// nothing to fold down. A stereo or mono main-programme track already kept
/// in the source's language makes another one redundant, so a file this has
/// run on gets no second stereo track when it runs again.
fn stereo_source<'a>(audio: &[(u32, &'a StreamDetail)]) -> Option<(u32, &'a StreamDetail)> {
    let main: Vec<(u32, &StreamDetail)> = audio
        .iter()
        .copied()
        .filter(|(_, detail)| !is_aside(detail))
        .collect();
    let pool = if main.is_empty() { audio } else { &main };
    let (stream, detail) = pool
        .iter()
        .copied()
        .find(|(_, detail)| detail.is_default())
        .or_else(|| pool.first().copied())?;
    if channel_count(detail).is_none_or(|channels| channels <= 2) {
        return None;
    }
    let language = audio_language(detail);
    let has_stereo = pool.iter().any(|(_, other)| {
        channel_count(other).is_some_and(|channels| channels <= 2)
            && audio_language(other) == language
    });
    (!has_stereo).then_some((stream, detail))
}

/// The languages, by their normalised code (`None` for none), in which
/// `file` has a stereo track an encode added: more Opus tracks of two
/// channels or fewer, or of an unknown count, than the file it was produced
/// from had in that language. Decided from stream facts alone; a track's
/// title is never read.
fn added_stereo_languages(
    file: &AnalysisDetails,
    produced_from: &AnalysisDetails,
) -> BTreeSet<Option<String>> {
    let small_opus = |analysis: &AnalysisDetails| {
        let mut by_language: BTreeMap<Option<String>, usize> = BTreeMap::new();
        for stream in analysis
            .streams
            .iter()
            .filter(|stream| stream.kind == StreamKind::Audio && is_opus(stream))
            .filter(|stream| channel_count(stream).is_none_or(|channels| channels <= 2))
        {
            *by_language.entry(audio_language(stream)).or_default() += 1;
        }
        by_language
    };
    let before = small_opus(produced_from);
    small_opus(file)
        .into_iter()
        .filter(|(language, count)| *count > before.get(language).copied().unwrap_or(0))
        .map(|(language, _)| language)
        .collect()
}

/// Encoders a worker can run, as its check-in reports them.
pub(crate) fn worker_offers(check_in: &WorkerCheckIn, encoder: PlannedEncoder) -> bool {
    if encoder.is_software() {
        !check_in.hardware_only && EncoderSet::named(&check_in.ffmpeg.encoders).contains(encoder)
    } else {
        EncoderSet::named(&check_in.hardware_encoders_passed).contains(encoder)
    }
}

/// The encoders a worker's list names. A worker reports encoders by
/// ffmpeg's names, among them ones no pass names; this is the one reading
/// of such a list, and nothing past it compares a name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct EncoderSet(u32);

impl EncoderSet {
    pub(crate) fn named<'a>(names: impl IntoIterator<Item = &'a String>) -> Self {
        Self(
            names
                .into_iter()
                .filter_map(|name| PlannedEncoder::from_ffmpeg_name(name))
                .fold(0, |set, encoder| set | Self::bit(encoder)),
        )
    }

    pub(crate) fn contains(self, encoder: PlannedEncoder) -> bool {
        self.0 & Self::bit(encoder) != 0
    }

    fn bit(encoder: PlannedEncoder) -> u32 {
        1 << encoder as u32
    }
}

/// The filters a tone map runs (`zscale`, `tonemap` and `sidedata`).
pub const TONE_MAP_FILTERS: [&str; 3] = ["zscale", "tonemap", "sidedata"];

/// Whether a worker's ffmpeg lists every filter a tone map runs.
pub fn lists_tone_map_filters(capabilities: &WorkerFfmpegCapabilities) -> bool {
    TONE_MAP_FILTERS
        .iter()
        .all(|wanted| capabilities.filters.iter().any(|filter| filter == wanted))
}

/// Whether a worker's ffmpeg lists everything a field treatment
/// ([`PlannedVideo::fields`]) runs: the filters that sample the pictures
/// and both treatments' filters, and the encoder and muxer the samples are
/// written through.
pub fn lists_field_filters(capabilities: &WorkerFfmpegCapabilities) -> bool {
    use scryer_transcode_command::translate::{
        DEINTERLACE_FILTERS, FIELD_SCAN_ENCODER, FIELD_SCAN_FILTERS, FIELD_SCAN_MUXER,
        INVERSE_TELECINE_FILTERS,
    };
    FIELD_SCAN_FILTERS
        .iter()
        .chain(DEINTERLACE_FILTERS.iter())
        .chain(INVERSE_TELECINE_FILTERS.iter())
        .all(|wanted| capabilities.filters.iter().any(|filter| filter == wanted))
        && capabilities
            .muxers
            .iter()
            .any(|muxer| muxer == FIELD_SCAN_MUXER)
        && capabilities
            .encoders
            .iter()
            .any(|encoder| encoder.name == FIELD_SCAN_ENCODER)
}

/// The bit depths each of a worker's video encoders writes, by ffmpeg name,
/// as its capabilities list them, the encoders that list a Dolby Vision
/// option, and whether its ffmpeg lists the tone map's filters and the
/// field treatments'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EncoderDepths {
    depths: BTreeMap<PlannedEncoder, Vec<u8>>,
    dolby_vision: BTreeSet<PlannedEncoder>,
    tone_maps: bool,
    treats_fields: bool,
}

impl EncoderDepths {
    pub fn from_capabilities(capabilities: &WorkerFfmpegCapabilities) -> Self {
        let encoders = &capabilities.video_encoders;
        Self {
            depths: encoders
                .iter()
                .filter_map(|detail| {
                    let encoder = PlannedEncoder::from_ffmpeg_name(&detail.name)?;
                    Some((encoder, detail.bit_depths.clone()))
                })
                .collect(),
            dolby_vision: encoders
                .iter()
                .filter(|detail| detail.dolby_vision)
                .filter_map(|detail| PlannedEncoder::from_ffmpeg_name(&detail.name))
                .collect(),
            tone_maps: lists_tone_map_filters(capabilities),
            treats_fields: lists_field_filters(capabilities),
        }
    }

    /// Whether the worker's ffmpeg lists every filter a tone map runs.
    pub fn tone_maps(&self) -> bool {
        self.tone_maps
    }

    /// These depths with the tone map's filters listed, to tell a worker
    /// that lacks only those filters from one that cannot run the job.
    pub fn with_tone_maps(&self) -> Self {
        Self {
            tone_maps: true,
            ..self.clone()
        }
    }

    /// Whether the worker's ffmpeg lists everything a field treatment runs
    /// ([`lists_field_filters`]).
    pub fn treats_fields(&self) -> bool {
        self.treats_fields
    }

    /// These depths with the field treatments' filters listed, to tell a
    /// worker that lacks only those from one that cannot run the job.
    pub fn with_field_filters(&self) -> Self {
        Self {
            treats_fields: true,
            ..self.clone()
        }
    }

    fn writes(&self, encoder: PlannedEncoder, depth: u8) -> bool {
        self.depths
            .get(&encoder)
            .is_some_and(|depths| depths.contains(&depth))
    }

    /// Whether the worker's ffmpeg lists the encoder's Dolby Vision option.
    fn writes_dolby_vision(&self, encoder: PlannedEncoder) -> bool {
        encoder.writes_dolby_vision() && self.dolby_vision.contains(&encoder)
    }

    /// These depths, as if every listed encoder also listed its Dolby Vision
    /// option: to tell a worker that lacks only that option from one that
    /// cannot run the encoder at all.
    pub fn with_every_dolby_vision(&self) -> Self {
        Self {
            depths: self.depths.clone(),
            dolby_vision: self.depths.keys().copied().collect(),
            tone_maps: self.tone_maps,
            treats_fields: self.treats_fields,
        }
    }
}

/// The depth beyond 8 bits an encoder must list to run the video: 10 when
/// the plan asks for it, or when it keeps a deeper source's depth. H.264,
/// and a tone map at the source's depth, write 8 bits.
pub fn deep_depth_needed(video: &PlannedVideo) -> Option<u8> {
    if video.format.sdr_only()
        || (video.tonemap.is_some() && video.bit_depth == PlannedBitDepth::Source)
    {
        return None;
    }
    match video.bit_depth {
        PlannedBitDepth::Ten => Some(10),
        PlannedBitDepth::Source if video.source_bit_depth.is_some_and(|depth| depth > 8) => {
            Some(10)
        }
        PlannedBitDepth::Source | PlannedBitDepth::Eight => None,
    }
}

/// The encoder a worker would run the plan's video on, or `None` when it
/// cannot run it. A plan with no video encode runs anywhere, except on a
/// worker that takes hardware jobs only. One not read yet
/// ([`TranscodePlan::is_unread`]) may go to any worker, to be read.
///
/// `depths` are what the worker's encoders list; a worker that reported
/// none passes an empty set. `None` leaves the bit depth out of the choice,
/// to tell a worker that lacks only the depth from one that cannot run the
/// encoder at all.
pub fn choose_encoder(
    plan: &TranscodePlan,
    check_in: &WorkerCheckIn,
    depths: Option<&EncoderDepths>,
) -> Option<Option<PlannedEncoder>> {
    if plan.is_unread() {
        return Some(None);
    }
    choose_encoder_for(
        plan.video.as_ref().map(EncoderNeeds::of).as_ref(),
        check_in,
        depths,
    )
}

/// Whether a software AV1 encode tries libaom before SVT-AV1: at the
/// Smaller file preset and at scales 1 to 4, where libaom at its default
/// speed gives decent quality at a lower bit rate. A CRF the profile gives
/// keeps SVT-AV1 first.
fn tries_aom_first(video: &PlannedVideo) -> bool {
    video.format == TranscodeVideoFormat::Av1
        && match video.quality {
            PlannedQuality::Preset { preset } => preset == TranscodeQualityPreset::SmallFile,
            PlannedQuality::Scale { value } => value <= 4,
            PlannedQuality::Factor { .. } => false,
        }
}

/// [`choose_encoder`] for a video's needs; `None` for no video encode.
pub fn choose_encoder_for(
    needs: Option<&EncoderNeeds>,
    check_in: &WorkerCheckIn,
    depths: Option<&EncoderDepths>,
) -> Option<Option<PlannedEncoder>> {
    let Some(video) = needs else {
        return (!check_in.hardware_only).then_some(None);
    };
    // Any encoder takes a scaled picture, but only from a worker that reads
    // the scale; one that does not would encode the source's size.
    if video.scales && !reads_field(check_in, scryer_transcode_command::fields::SCALE) {
        return None;
    }
    // A tone map runs only on an ffmpeg that lists its filters. Leaving the
    // depths out leaves the listing out too.
    if video.tonemap && depths.is_some_and(|depths| !depths.tone_maps) {
        return None;
    }
    // So does a field treatment, and only on a worker that reads the
    // field: one that does not would encode the fields as they are.
    if video.fields
        && (depths.is_some_and(|depths| !depths.treats_fields)
            || !reads_field(check_in, scryer_transcode_command::fields::FIELDS))
    {
        return None;
    }
    let deep = video.deep_depth;
    // A hardware encoder's depths are the ones it wrote in the worker's
    // probe, when the worker probes them; its listed depths otherwise.
    let proven = |encoder: PlannedEncoder, depth: u8| {
        check_in
            .proven_depths
            .as_ref()
            .filter(|_| !encoder.is_software())
            .map(|proven| {
                proven
                    .iter()
                    .find(|(name, _)| PlannedEncoder::from_ffmpeg_name(name) == Some(encoder))
                    .is_some_and(|(_, depths)| depths.contains(&depth))
            })
    };
    let depth_fits = |encoder: PlannedEncoder| {
        (video.bit_depth != PlannedBitDepth::Eight || encoder.is_software())
            && match (deep, depths) {
                (Some(depth), Some(depths)) => {
                    proven(encoder, depth).unwrap_or_else(|| depths.writes(encoder, depth))
                }
                _ => true,
            }
    };
    // x265 and x264 take an odd-sized picture only cropped, which a worker
    // that does not read the crop field would not do.
    let crops = |encoder: PlannedEncoder| {
        !(video.odd_size && encoder.is_x26x())
            || check_in
                .pass_fields
                .iter()
                .any(|field| field == scryer_transcode_command::fields::CROP_EVEN)
    };
    // Dolby Vision is carried only by an encoder that writes it, on a
    // worker whose ffmpeg lists its option. Leaving the depths out leaves
    // the listing out too.
    let carries = |encoder: PlannedEncoder| {
        !video.dolby_vision
            || (encoder.writes_dolby_vision()
                && depths.is_none_or(|depths| depths.writes_dolby_vision(encoder)))
    };
    if let Some(pinned) = video.pinned_encoder {
        return (worker_offers(check_in, pinned)
            && depth_fits(pinned)
            && crops(pinned)
            && carries(pinned))
        .then_some(Some(pinned));
    }
    let wanted = |encoder: &PlannedEncoder| {
        carries(*encoder)
            && encoder.format() == video.format
            && (!video.film_grain || *encoder == PlannedEncoder::SvtAv1)
            && video
                .rate_cap_buffer
                .is_none_or(|buffer| encoder.keeps_rate_cap(buffer))
            && crops(*encoder)
            && worker_offers(check_in, *encoder)
            && depth_fits(*encoder)
    };
    let hardware = || {
        PlannedEncoder::HARDWARE_ORDER
            .into_iter()
            .find(|encoder| wanted(encoder))
    };
    // A small file tries libaom first; anything that rules libaom out
    // leaves SVT-AV1 next.
    let order = if video.aom_first {
        PlannedEncoder::SMALL_FILE_SOFTWARE_ORDER
    } else {
        PlannedEncoder::SOFTWARE_ORDER
    };
    let software = || order.into_iter().find(|encoder| wanted(encoder));
    let chosen = match video.hardware {
        TranscodeHardware::CpuOnly => software(),
        TranscodeHardware::GpuOnly => hardware(),
        TranscodeHardware::PreferGpu => hardware().or_else(software),
    };
    chosen.map(Some)
}

/// What a run does that depends on the executor's ffmpeg build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunChoices {
    /// The side stream carries the source's cover pictures.
    pub carry_covers: bool,
    /// hevc_videotoolbox writes the source's HDR metadata.
    pub videotoolbox_hdr: bool,
    /// The executor reads the SVT-AV1 variance boost the tuning table may
    /// set.
    pub variance_boost: bool,
    /// The hardware encoder takes its constant quality: the executor's
    /// probe encoded in that mode, and it reads the field (NVENC's `-cq`
    /// needs none).
    pub hardware_quality: bool,
    /// The executor's ffmpeg is Scryer's build, as its check-in reports
    /// it.
    pub scryer_ffmpeg: bool,
    /// The run asks for film's rate ([`PlannedFields::film_rate`]).
    pub film_rate: bool,
}

impl RunChoices {
    /// The choices the plan's current run settled ([`note_encoder`]).
    pub fn settled(plan: &TranscodePlan) -> Self {
        Self {
            carry_covers: plan.carry_covers,
            videotoolbox_hdr: plan.videotoolbox_hdr,
            variance_boost: plan.variance_boost,
            hardware_quality: plan.hardware_quality,
            scryer_ffmpeg: plan.scryer_ffmpeg,
            film_rate: plan
                .video
                .as_ref()
                .and_then(|video| video.fields)
                .is_some_and(|fields| fields.film_rate),
        }
    }

    /// The choices for a run on an executor with `check_in`; none without
    /// one. Each needs Scryer's ffmpeg build at its fix level and an
    /// executor that reads the pass field, so an executor that does not is
    /// given the pass without it. Covers are carried when they travel in
    /// the side stream and every one is a picture that build converts.
    pub fn on(
        plan: &TranscodePlan,
        encoder: Option<PlannedEncoder>,
        check_in: Option<&WorkerCheckIn>,
    ) -> Self {
        use scryer_transcode_command::{ForkLevel, fields};
        let Some(check_in) = check_in else {
            return Self::default();
        };
        let has = |level: ForkLevel, field: &str| {
            check_in.ffmpeg.reaches(level) && reads_field(check_in, field)
        };
        Self {
            carry_covers: plan.covers > 0
                && plan.covers_convertible
                && !plan.tracks.is_empty()
                && has(ForkLevel::COVER_ATTACHMENTS, fields::COVERS),
            videotoolbox_hdr: has(ForkLevel::VIDEOTOOLBOX_HDR, fields::VIDEOTOOLBOX_HDR),
            // An encoder parameter, not a fix of Scryer's build: any
            // executor that reads the field passes it to SVT-AV1.
            variance_boost: reads_field(check_in, fields::VARIANCE_BOOST),
            // A mode the driver or the platform may not offer
            // (VideoToolbox's `-q:v` is Apple silicon only); the worker's
            // probe encodes in it.
            hardware_quality: encoder.is_some_and(|encoder| {
                EncoderSet::named(&check_in.proven_quality).contains(encoder)
                    && (encoder.is_nvenc() || reads_field(check_in, fields::RATE_QUALITY))
            }),
            scryer_ffmpeg: check_in.ffmpeg.fork_level.is_some(),
            // An executor that does not name the field is not asked. Whole
            // frames are sampled only for this, so an executor is not chosen
            // by the filters that takes; Scryer's build has them all from
            // the level that reads discs.
            film_rate: plan
                .video
                .as_ref()
                .and_then(|video| video.fields)
                .is_some_and(|fields| {
                    reads_field(check_in, fields::FILM_RATE)
                        && (!fields.film_only || has(ForkLevel::DISC_AND_MENU_WORK, fields::FIELDS))
                }),
        }
    }
}

/// The pass for the plan on `encoder`, as [`choose_encoder`] picked it,
/// with the choices the plan's current run settled.
pub fn resolve(plan: &TranscodePlan, encoder: Option<PlannedEncoder>) -> TranscodePass {
    resolve_with(plan, encoder, RunChoices::settled(plan))
}

/// The pass for the plan on `encoder` for a run on an executor with
/// `check_in`: what that executor would be given.
pub fn resolve_on(
    plan: &TranscodePlan,
    encoder: Option<PlannedEncoder>,
    check_in: &WorkerCheckIn,
) -> TranscodePass {
    resolve_with(plan, encoder, RunChoices::on(plan, encoder, Some(check_in)))
}

fn resolve_with(
    plan: &TranscodePlan,
    encoder: Option<PlannedEncoder>,
    choices: RunChoices,
) -> TranscodePass {
    let video = plan.video.as_ref().zip(encoder).map(|(video, encoder)| {
        let tuning = if video.expert.is_some() {
            Vec::new()
        } else {
            crate::transcoding::tuning::for_pass(plan, encoder, choices).settings
        };
        PassVideo {
            encoder,
            rate: tuned_rate(rate_for(video, encoder, choices), video.quality, &tuning),
            preset: video
                .preset
                .or_else(|| default_preset(encoder, video.quality, video.effort)),
            film_grain: video
                .film_grain
                .filter(|_| encoder == PlannedEncoder::SvtAv1),
            key_interval: video.key_interval,
            colour: video.colour,
            hdr: video.hdr.filter(|_| match encoder {
                PlannedEncoder::SvtAv1 | PlannedEncoder::X265 => true,
                // It takes the metadata from the decoded frames, on
                // Scryer's ffmpeg build only.
                PlannedEncoder::HevcVideotoolbox => choices.videotoolbox_hdr,
                _ => false,
            }),
            bit_depth: video.bit_depth,
            stream: Some(video.stream),
            rate_cap: match video
                .dolby_vision_hrd
                .filter(|_| encoder == PlannedEncoder::X265)
            {
                // The profile's own cap wins, within the Dolby Vision HRD.
                Some(hrd) => Some(match video.rate_cap {
                    Some(cap) => PlannedRateCap {
                        max_kbps: cap.max_kbps.min(hrd.max_kbps),
                        buffer_kbits: match (cap.buffer_kbits, hrd.buffer_kbits) {
                            (Some(own), Some(most)) => Some(own.min(most)),
                            (own, most) => own.or(most),
                        },
                    },
                    None => hrd,
                }),
                None => video.rate_cap.map(|cap| PlannedRateCap {
                    buffer_kbits: cap.buffer_kbits.or_else(|| {
                        // x265 and x264 keep a maximum only over a buffer.
                        encoder.is_x26x().then(|| {
                            cap.max_kbps
                                .saturating_mul(2)
                                .min(crate::transcode_profiles::MAX_RATE_BUFFER_KBITS)
                        })
                    }),
                    ..cap
                }),
            },
            crop_even: video.odd_size && encoder.is_x26x(),
            scale: video.scale,
            tonemap: video.tonemap,
            fields: video.fields.map(|fields| fields.asking(choices.film_rate)),
            // Set whatever the encoder: one that cannot write it refuses
            // the pass rather than dropping it.
            dolby_vision: video.dolby_vision,
            dolby_vision_dual_layer: video.dolby_vision_dual_layer,
            tuning,
            expert: video.expert.clone(),
        }
    });
    TranscodePass {
        source_format: plan.source_format,
        video,
        tracks: plan.tracks.clone(),
        attachments: plan.pass_attachments(),
        covers: choices.carry_covers,
        stream_ids: plan.stream_ids.clone(),
        // The executor's thread setting is added where the pass is given.
        threads: None,
        remux: plan.remux.map(|remux| RemuxSide {
            tracks: Vec::new(),
            lpcm: remux.lpcm,
            dvd_video: remux.dvd_video,
        }),
        // Set where the run is started, from what the job holds.
        resume: None,
        opus: Default::default(),
        audio_arguments: plan.audio_arguments.clone(),
        length_us: plan
            .is_expert()
            .then_some(plan.duration_us)
            .flatten()
            .map(expert_length_us),
        title: None,
    }
}

/// A disc job's copy pass for one play item: its streams by packet id,
/// read from the item's byte ranges, as the plan's source format (MPEG-TS
/// for a Blu-ray, an MPEG program stream for a DVD).
pub fn remux_pass(plan: &TranscodePlan, item: &super::disc::DiscItem) -> TranscodePass {
    TranscodePass {
        source_format: plan.source_format,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: BTreeMap::new(),
        threads: None,
        remux: Some(RemuxSide {
            tracks: item.tracks.clone(),
            lpcm: plan.remux.is_some_and(|remux| remux.lpcm),
            dvd_video: plan.remux.and_then(|remux| remux.dvd_video),
        }),
        resume: None,
        opus: Default::default(),
        audio_arguments: Vec::new(),
        length_us: None,
        title: None,
    }
}

/// The pass in which a title's worker makes its file: the title's play
/// items and how they join travel with the job's source.
pub fn title_build_pass(plan: &TranscodePlan) -> TranscodePass {
    TranscodePass {
        source_format: plan.source_format,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: BTreeMap::new(),
        threads: None,
        remux: None,
        resume: None,
        opus: Default::default(),
        audio_arguments: Vec::new(),
        length_us: None,
        title: Some(super::worker_title::PassTitle::Build),
    }
}

/// The plan of a disc job's copy: the title's play items copied into one
/// Matroska file, with the profile kept for the encode that may follow.
pub fn compose_disc(
    profile: &TranscodeProfile,
    disc: &super::disc::DiscRemux,
) -> AppResult<TranscodePlan> {
    let ticks = disc.items.iter().fold(0u64, |sum, item| {
        sum.saturating_add(u64::from(item.out_45k.saturating_sub(item.in_45k)))
    });
    let lpcm = disc.items.iter().any(|item| {
        item.tracks
            .iter()
            .any(|track| matches!(track, super::disc::RemuxTrack::Lpcm { .. }))
    });
    Ok(TranscodePlan {
        profile: crate::transcoding::record::ProfileSnapshot::of(profile),
        // A DVD title's video object files are an MPEG program stream.
        source_format: if disc.dvd.is_some() {
            PlannedSourceFormat::Mpeg
        } else {
            PlannedSourceFormat::Mpegts
        },
        video: None,
        tracks: Vec::new(),
        attachments: 0,
        covers: 0,
        covers_convertible: false,
        carry_covers: false,
        videotoolbox_hdr: false,
        variance_boost: false,
        hardware_quality: false,
        scryer_ffmpeg: false,
        content: None,
        stream_ids: BTreeMap::new(),
        notices: Vec::new(),
        duration_us: (ticks > 0).then(|| ticks.saturating_mul(1_000_000) / 45_000),
        remux: Some(PlanRemux {
            lpcm,
            dvd_video: disc.dvd.as_ref().map(|dvd| dvd.video),
        }),
        source_timing: None,
        scan_pending: None,
        analysis_revision: scryer_media_types::ANALYSIS_REVISION,
        audio_arguments: Vec::new(),
        keep_languages: Vec::new(),
    })
}

/// The encoder's speed where the profile gives none, by effort.
fn default_preset(
    encoder: PlannedEncoder,
    quality: PlannedQuality,
    effort: TranscodeEffort,
) -> Option<PassPreset> {
    fn by_effort<T>(effort: TranscodeEffort, slow: T, normal: T, fast: T) -> T {
        match effort {
            TranscodeEffort::Slow => slow,
            TranscodeEffort::Normal => normal,
            TranscodeEffort::Fast => fast,
        }
    }
    let pick = |slow, normal, fast| by_effort::<u8>(effort, slow, normal, fast);
    match encoder {
        PlannedEncoder::SvtAv1 => Some(PassPreset::SvtAv1 {
            level: pick(3, 4, 6),
        }),
        // Only a simple profile has the Smaller file preset, and it is at
        // Slow without offering the choice.
        PlannedEncoder::Aom => Some(PassPreset::Aom {
            cpu_used: match quality {
                PlannedQuality::Preset {
                    preset: TranscodeQualityPreset::SmallFile,
                } => 5,
                _ => pick(4, 5, 6),
            },
        }),
        PlannedEncoder::X265 => Some(PassPreset::X265 {
            speed: by_effort(
                effort,
                X265Preset::Slower,
                X265Preset::Slow,
                X265Preset::Medium,
            ),
        }),
        PlannedEncoder::X264 => Some(PassPreset::X264 {
            speed: by_effort(
                effort,
                X265Preset::Slower,
                X265Preset::Slow,
                X265Preset::Medium,
            ),
        }),
        encoder if encoder.is_nvenc() => Some(PassPreset::Nvenc {
            level: pick(7, 6, 5),
        }),
        _ => None,
    }
}

/// The quality on a 1 to 10 scale, from the named presets.
fn scale_of(quality: PlannedQuality) -> Option<u8> {
    match quality {
        PlannedQuality::Preset { preset } => Some(match preset {
            TranscodeQualityPreset::High => 8,
            TranscodeQualityPreset::Balanced => 6,
            TranscodeQualityPreset::SmallFile => 4,
        }),
        PlannedQuality::Scale { value } => Some(value.clamp(1, 10)),
        PlannedQuality::Factor { .. } => None,
    }
}

/// A rate factor from `best` (scale 10) to `worst` (scale 1).
fn factor(scale: u8, best: u8, worst: u8) -> u8 {
    let steps = u32::from(scale.clamp(1, 10) - 1);
    let span = u32::from(worst - best);
    worst - u8::try_from((span * steps + 4) / 9).unwrap_or(0)
}

/// x265's animation tune lowers its CRF from the quality scale by 2: at the
/// same CRF the tune gives anime a file about 15% smaller and about 1 dB
/// lower in XPSNR, and 2 lower gives about the untuned size at a slightly
/// higher score. A CRF the profile gives is used as given.
fn tuned_rate(
    rate: PassRate,
    quality: PlannedQuality,
    tuning: &[crate::transcoding::tuning::TunedSetting],
) -> PassRate {
    use crate::transcoding::tuning::{TunedSetting, X265TuneValue};
    let animation = tuning.contains(&TunedSetting::X265Tune {
        value: X265TuneValue::Animation,
    });
    match rate {
        PassRate::Crf { value }
            if animation && !matches!(quality, PlannedQuality::Factor { .. }) =>
        {
            PassRate::Crf {
                value: value.saturating_sub(2),
            }
        }
        rate => rate,
    }
}

fn rate_for(video: &PlannedVideo, encoder: PlannedEncoder, choices: RunChoices) -> PassRate {
    if let PlannedQuality::Factor { value } = video.quality {
        return if encoder.is_nvenc() {
            PassRate::Cq { value }
        } else {
            PassRate::Crf { value }
        };
    }
    let scale = scale_of(video.quality).unwrap_or(8);
    let row = usize::from(scale.clamp(1, 10) - 1);
    let line = |(best, worst): (u8, u8)| factor(scale, best, worst);
    match encoder {
        PlannedEncoder::SvtAv1 | PlannedEncoder::Aom => PassRate::Crf {
            value: AV1_CRF[row],
        },
        PlannedEncoder::X265 => PassRate::Crf {
            value: line(X265_CRF),
        },
        PlannedEncoder::X264 => PassRate::Crf {
            value: line(X264_CRF),
        },
        // A hardware encoder's constant quality, where the run's worker
        // proved the mode, on the encoder's own scale. Only VideoToolbox's
        // is higher-better, and steep: on a grainy 1080p film, quality 64
        // is about a quarter of the size of 72, and 82 more than twice 72's
        // size for 4 dB. The others are
        // quantiser-like: QSV's and VAAPI's ICQ, AMF's and Vulkan's QP on
        // HEVC's 0 to 51 and AV1's 0 to 255 index. A constant quality
        // spends little on easy pictures, where a bit rate overspends.
        PlannedEncoder::Av1Nvenc if choices.hardware_quality => PassRate::Cq {
            value: line(AV1_NVENC_CQ),
        },
        PlannedEncoder::HevcNvenc if choices.hardware_quality => PassRate::Cq {
            value: line(HEVC_NVENC_CQ),
        },
        PlannedEncoder::H264Nvenc if choices.hardware_quality => PassRate::Cq {
            value: line(H264_NVENC_CQ),
        },
        PlannedEncoder::HevcVideotoolbox if choices.hardware_quality => PassRate::Quality {
            value: VIDEOTOOLBOX_QUALITY[row],
        },
        PlannedEncoder::H264Videotoolbox if choices.hardware_quality => PassRate::Quality {
            value: H264_VIDEOTOOLBOX_QUALITY[row],
        },
        PlannedEncoder::HevcQsv
        | PlannedEncoder::Av1Qsv
        | PlannedEncoder::HevcVaapi
        | PlannedEncoder::HevcAmf
        | PlannedEncoder::HevcVulkan
            if choices.hardware_quality =>
        {
            PassRate::Quality {
                value: line(HEVC_QUALITY),
            }
        }
        PlannedEncoder::H264Qsv
        | PlannedEncoder::H264Vaapi
        | PlannedEncoder::H264Amf
        | PlannedEncoder::H264Vulkan
            if choices.hardware_quality =>
        {
            PassRate::Quality {
                value: line(H264_QUALITY),
            }
        }
        PlannedEncoder::Av1Amf | PlannedEncoder::Av1Vulkan if choices.hardware_quality => {
            PassRate::Quality {
                value: line(AV1_QUALITY),
            }
        }
        // Without a proven mode, and on AV1 over VAAPI, whose value has two
        // scales by the driver's mode: a bit rate.
        _ => PassRate::Bitrate {
            bits_per_second: bitrate_for(video, encoder, scale),
        },
    }
}

/// The CRF of SVT-AV1 and libaom for scales 1 to 10: Smaller file (4) at
/// 33. libaom runs first at scales 1 to 4, and elsewhere only where
/// SVT-AV1 cannot.
const AV1_CRF: [u8; 10] = [40, 38, 35, 33, 30, 28, 25, 23, 20, 18];

// The rate factor or constant quality of each encoder at scale 10 and at
// scale 1, `(best, worst)`, on a straight line between ([`factor`]).
const X265_CRF: (u8, u8) = (16, 30);
const X264_CRF: (u8, u8) = (14, 26);
const AV1_NVENC_CQ: (u8, u8) = (18, 40);
const HEVC_NVENC_CQ: (u8, u8) = (16, 34);
const H264_NVENC_CQ: (u8, u8) = (16, 34);
/// QSV's and VAAPI's ICQ, and AMF's and Vulkan's QP, on HEVC's 0 to 51.
const HEVC_QUALITY: (u8, u8) = (18, 34);
/// The same on H.264's 0 to 51.
const H264_QUALITY: (u8, u8) = (18, 34);
/// AMF's and Vulkan's QP on AV1's 0 to 255 index.
const AV1_QUALITY: (u8, u8) = (72, 160);

/// VideoToolbox's `-q:v` for scales 1 to 10: Small file (4) at 60, Balanced
/// (6) at 64, High (8) at 68, and no higher than 72, past which size climbs
/// fast.
const VIDEOTOOLBOX_QUALITY: [u8; 10] = [52, 54, 57, 60, 62, 64, 66, 68, 70, 72];
/// h264_videotoolbox's `-q:v` for scales 1 to 10, matched by VMAF to
/// HEVC's row at the same scale.
const H264_VIDEOTOOLBOX_QUALITY: [u8; 10] = [59, 63, 66, 69, 73, 75, 77, 79, 82, 83];

/// A target bit rate for encoders that take only a bit rate: a share of the
/// source's, more of it at higher quality, less for AV1 and more for H.264,
/// and at least the floor of [`floor_bits_per_second`]. Never above the
/// source's own rate.
fn bitrate_for(video: &PlannedVideo, encoder: PlannedEncoder, scale: u8) -> u32 {
    let scale = scale.clamp(1, 10);
    let share = 0.2 + 0.05 * f64::from(scale);
    let format = encoder.format();
    let codec = codec_rate_share(format);
    let known = video
        .source_bits_per_second
        .filter(|bps| *bps > 0)
        .map(|bps| bps as f64);
    let source = known
        .or_else(|| video.source_pixels.map(|pixels| pixels as f64 * 3.0))
        .unwrap_or(8_000_000.0);
    let floor = floor_bits_per_second(video, scale, format) as f64;
    let target = (source * share * codec).max(floor);
    known
        .map_or(target, |bps| target.min(bps))
        .min(f64::from(u32::MAX)) as u32
}

/// The bit rate a format needs for HEVC's quality, as a share of HEVC's.
fn codec_rate_share(format: TranscodeVideoFormat) -> f64 {
    match format {
        TranscodeVideoFormat::Av1 => 0.85,
        TranscodeVideoFormat::Hevc => 1.0,
        TranscodeVideoFormat::H264 => 1.4,
    }
}

/// The least bit rate asked of an encoder that takes only a bit rate:
/// 0.012 + 0.003 x scale bits a pixel a second (0.030 at Balanced), 85% of
/// that for AV1 and 140% for H.264. Below it hevc_videotoolbox broke up after scene changes
/// on flat animation, whose worst frames fell to about 31 dB PSNR-Y at
/// under half the Balanced floor. A picture or frame rate not read counts as 1080p at
/// 24 frames a second.
fn floor_bits_per_second(video: &PlannedVideo, scale: u8, format: TranscodeVideoFormat) -> u64 {
    let pixels_per_second = video
        .source_pixels_per_second
        .or_else(|| video.source_pixels.map(|pixels| pixels.saturating_mul(24)))
        .unwrap_or(1920 * 1080 * 24);
    let thousandths = 12 + 3 * u64::from(scale);
    let floor = pixels_per_second.saturating_mul(thousandths) / 1000;
    match format {
        TranscodeVideoFormat::Av1 => floor.saturating_mul(85) / 100,
        TranscodeVideoFormat::Hevc => floor,
        TranscodeVideoFormat::H264 => floor.saturating_mul(140) / 100,
    }
}

#[cfg(test)]
pub(crate) fn tests_snapshot() -> crate::transcoding::record::ProfileSnapshot {
    crate::transcoding::record::ProfileSnapshot {
        profile_id: "profile-synthetic".to_string(),
        name: "Synthetic".to_string(),
        kind: crate::transcode_profiles::TranscodeProfileKind::Remux,
        level: None,
        video: None,
        audio: None,
        expert: None,
        revision: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_factors_run_from_best_to_worst_across_the_scale() {
        assert_eq!(factor(10, 18, 40), 18);
        assert_eq!(factor(1, 18, 40), 40);
        assert!(factor(8, 18, 40) < factor(6, 18, 40));
        assert!(factor(6, 18, 40) < factor(4, 18, 40));
    }

    #[test]
    fn every_encoder_name_reads_back() {
        for encoder in PlannedEncoder::ALL {
            assert_eq!(
                PlannedEncoder::from_ffmpeg_name(encoder.ffmpeg_name()),
                Some(encoder)
            );
        }
        assert_eq!(PlannedEncoder::from_ffmpeg_name("mpeg2video"), None);
        assert_eq!(PlannedEncoder::from_ffmpeg_name("libx262"), None);
    }

    fn profile(video: TranscodeVideo, audio: TranscodeAudio) -> TranscodeProfile {
        TranscodeProfile {
            id: "synthetic-profile".into(),
            name: "Synthetic".into(),
            kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
            level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
            video: Some(video),
            audio: Some(audio),
            expert: None,
            revision: 1,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn video_stream(bit_depth: Option<i32>) -> StreamDetail {
        let mut stream = StreamDetail {
            kind: StreamKind::Video,
            codec: Some("hevc".into()),
            width: Some(1920),
            height: Some(1080),
            ..Default::default()
        };
        stream.metadata.bit_depth = bit_depth;
        stream.metadata.field_order = Some("progressive".into());
        stream
    }

    fn audio_stream(language: Option<&str>) -> StreamDetail {
        StreamDetail {
            kind: StreamKind::Audio,
            codec: Some("aac".into()),
            channels: Some(2),
            language: language.map(str::to_string),
            ..Default::default()
        }
    }

    fn source(streams: Vec<StreamDetail>) -> AnalysisDetails {
        AnalysisDetails {
            container_format: Some("matroska".into()),
            streams,
            ..Default::default()
        }
    }

    fn intermediate_video() -> TranscodeVideo {
        let mut video = crate::transcode_profiles::tests::simple_video();
        video.quality_preset = None;
        video.quality_scale = Some(7);
        video.hdr = TranscodeHdr::Keep;
        video
    }

    fn refused_setting(error: AppError) -> (Option<&'static str>, Vec<String>) {
        let facts = error
            .refusal_facts()
            .iter()
            .map(|fact| format!("{}={:?}", fact.key, fact.value))
            .collect();
        (error.validation_reason(), facts)
    }

    /// One single-value fact as [`refused_setting`] lists it.
    fn text_fact(key: &str, value: &str) -> String {
        format!(
            "{key}={:?}",
            crate::RefusalFactValue::Text(value.to_string())
        )
    }

    fn audio_streams_planned(plan: &TranscodePlan) -> Vec<u32> {
        plan.tracks
            .iter()
            .filter_map(|track| match track {
                PlannedTrack::Opus { stream, .. } => Some(*stream),
                PlannedTrack::Copy { .. } | PlannedTrack::Audio { .. } => None,
            })
            .collect()
    }

    #[test]
    fn original_and_preferred_keeps_those_languages_and_unlabelled_tracks() {
        let mut audio = crate::transcode_profiles::tests::simple_audio();
        audio.languages = TranscodeAudioLanguages::OriginalAndUser;
        let source = source(vec![
            video_stream(Some(10)),
            audio_stream(Some("ja")),
            audio_stream(Some("eng")),
            audio_stream(Some("fre")),
            audio_stream(None),
        ]);
        let keep = vec!["jpn".to_string(), "eng".to_string()];
        let plan = compose(
            &profile(intermediate_video(), audio.clone()),
            &source,
            &keep,
        )
        .unwrap();
        assert_eq!(audio_streams_planned(&plan), vec![1, 2, 4]);

        // Every language is kept when the profile keeps all of them.
        audio.languages = TranscodeAudioLanguages::All;
        let plan = compose(
            &profile(intermediate_video(), audio.clone()),
            &source,
            &keep,
        )
        .unwrap();
        assert_eq!(audio_streams_planned(&plan), vec![1, 2, 3, 4]);

        // A filter that would leave no audio keeps it all instead.
        audio.languages = TranscodeAudioLanguages::OriginalAndUser;
        let only_french = source_with_languages(&[Some("fre"), Some("ger")]);
        let plan = compose(
            &profile(intermediate_video(), audio),
            &only_french,
            &["jpn".to_string()],
        )
        .unwrap();
        assert_eq!(audio_streams_planned(&plan), vec![1, 2]);
    }

    #[test]
    fn an_expert_profile_plans_the_arguments_it_holds_and_holds_dolby_vision() {
        use crate::transcode_profiles::{TranscodeExpert, TranscodeLevel};
        let mut expert = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        expert.level = Some(TranscodeLevel::Expert);
        expert.video = None;
        expert.audio = None;
        expert.expert = Some(TranscodeExpert {
            video_arguments: Some("-c:v libsvtav1 -crf 28".into()),
            audio_arguments: None,
        });
        let mut source = source_with_languages(&[Some("eng")]);
        source.duration_seconds = Some(60.0);
        let plan = compose(&expert, &source, &[]).unwrap();
        let video = plan.video.as_ref().unwrap();
        assert_eq!(video.expert, Some(words("-c:v libsvtav1 -crf 28")));
        assert_eq!(video.pinned_encoder, Some(PlannedEncoder::SvtAv1));
        // The arguments own the picture: nothing is scaled for them.
        assert_eq!(video.scale, None);
        // Arguments the guard refuses are refused when the job is planned,
        // with the guard's code and the profile field.
        expert.expert = Some(TranscodeExpert {
            video_arguments: Some("-c:v libsvtav1 -ss 10".into()),
            audio_arguments: None,
        });
        let error = compose(&expert, &source, &[]).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(scryer_transcode_command::codes::EXPERT_OPTION)
        );
        expert.expert = Some(TranscodeExpert {
            video_arguments: Some("-c:v libsvtav1 -crf 28".into()),
            audio_arguments: None,
        });
        // Its video arguments name an encoder nothing shows writes Dolby
        // Vision; its copied video with converted audio needs the copy.
        assert!(super::super::disc::dolby_vision_lost_by(&expert));
        assert!(!super::super::disc::dolby_vision_needs_copy(&expert));
        expert.expert = Some(TranscodeExpert {
            video_arguments: None,
            audio_arguments: Some("-c:a libopus -b:a 128k".into()),
        });
        assert!(super::super::disc::dolby_vision_needs_copy(&expert));
        assert!(super::super::disc::dolby_vision_lost_by(&expert));
    }

    fn source_with_languages(languages: &[Option<&str>]) -> AnalysisDetails {
        let mut streams = vec![video_stream(Some(10))];
        streams.extend(languages.iter().map(|language| audio_stream(*language)));
        source(streams)
    }

    fn planned_depth(
        depth: Option<i32>,
        transfer: Option<u32>,
        setting: TranscodeBitDepth,
        hardware: TranscodeHardware,
    ) -> AppResult<PlannedVideo> {
        let mut video = intermediate_video();
        video.bit_depth = setting;
        video.hardware = hardware;
        let mut stream = video_stream(depth);
        stream.metadata.color.transfer = transfer;
        compose(
            &profile(video, crate::transcode_profiles::tests::simple_audio()),
            &source(vec![stream, audio_stream(None)]),
            &[],
        )
        .map(|plan| plan.video.expect("the plan encodes video"))
    }

    #[test]
    fn every_bit_depth_plans_from_every_source_depth() {
        use PlannedBitDepth as Out;
        use TranscodeBitDepth as Set;
        let cpu = TranscodeHardware::CpuOnly;
        for (depth, setting, planned) in [
            (Some(8), Set::Ten, Out::Ten),
            (Some(10), Set::Ten, Out::Source),
            (None, Set::Ten, Out::Ten),
            (Some(8), Set::SameAsSource, Out::Source),
            (Some(10), Set::SameAsSource, Out::Source),
            (Some(8), Set::Eight, Out::Source),
            (None, Set::Eight, Out::Source),
        ] {
            let video = planned_depth(depth, None, setting, cpu)
                .unwrap_or_else(|error| panic!("{depth:?} {setting:?}: {error:?}"));
            assert_eq!(video.bit_depth, planned, "{depth:?} {setting:?}");
            assert_eq!(video.source_bit_depth, depth.map(|d| d as u8));
        }
        // A deeper SDR source is cut to 8 bits by a software encoder.
        let video = planned_depth(Some(10), Some(1), Set::Eight, cpu).unwrap();
        assert_eq!(video.bit_depth, Out::Eight);
        let pass = resolve(
            &TranscodePlan {
                remux: None,
                source_timing: None,
                scan_pending: None,
                analysis_revision: scryer_media_types::ANALYSIS_REVISION,
                profile: super::tests_snapshot(),
                source_format: PlannedSourceFormat::Matroska,
                video: Some(video),
                tracks: Vec::new(),
                attachments: 0,
                covers: 0,
                covers_convertible: false,
                carry_covers: false,
                videotoolbox_hdr: false,
                variance_boost: false,
                hardware_quality: false,
                scryer_ffmpeg: false,
                content: None,
                stream_ids: BTreeMap::new(),
                notices: Vec::new(),
                duration_us: None,
                audio_arguments: Vec::new(),
                keep_languages: Vec::new(),
            },
            Some(PlannedEncoder::SvtAv1),
        );
        assert_eq!(pass.video.unwrap().bit_depth, Out::Eight);
    }

    #[test]
    fn eight_bit_output_is_refused_only_where_the_pass_builder_refuses_it() {
        let refused = |result: AppResult<PlannedVideo>| {
            let (reason, facts) = refused_setting(result.expect_err("refused"));
            assert_eq!(reason, Some(refusal::JobReason::SettingUnsupported.code()));
            assert!(
                facts.iter().any(|fact| fact.contains("video.bitDepth")),
                "{facts:?}"
            );
            assert!(
                facts
                    .iter()
                    .any(|fact| fact.contains(command_codes::BIT_DEPTH)),
                "{facts:?}"
            );
        };
        // An HDR picture, or one not stated SDR, is not cut to 8 bits.
        refused(planned_depth(
            Some(10),
            Some(16),
            TranscodeBitDepth::Eight,
            TranscodeHardware::CpuOnly,
        ));
        refused(planned_depth(
            Some(10),
            None,
            TranscodeBitDepth::Eight,
            TranscodeHardware::CpuOnly,
        ));
        // Hardware encoders do not make 8-bit output.
        refused(planned_depth(
            Some(10),
            Some(1),
            TranscodeBitDepth::Eight,
            TranscodeHardware::GpuOnly,
        ));
        // Preferring a GPU still plans: the choice falls to software.
        let video = planned_depth(
            Some(10),
            Some(1),
            TranscodeBitDepth::Eight,
            TranscodeHardware::PreferGpu,
        )
        .unwrap();
        assert_eq!(video.bit_depth, PlannedBitDepth::Eight);
    }

    /// A disc's copy is one Matroska file from every play item: its length
    /// is the items' windows summed, it says when a stream is LPCM, and a
    /// worker runs its passes only when it reads the copy and stream-id
    /// fields.
    #[test]
    fn a_disc_copy_plans_its_length_and_asks_for_the_copy_fields() {
        use super::super::disc::{DiscItem, DiscRemux, DiscStage, RemuxTrack};
        use scryer_transcode_command::fields;
        let item = |in_45k: u32, out_45k: u32, tracks: Vec<RemuxTrack>| DiscItem {
            carried: None,
            clip_path: "BDMV/STREAM/00001.m2ts".into(),
            offset: 0,
            length: 6144,
            continued: Vec::new(),
            in_45k,
            out_45k,
            connection: 1,
            tracks,
        };
        let disc = DiscRemux {
            root: "/downloads/Synthetic Film (2001)".into(),
            title_id: "00800.mpls".into(),
            tracks: Vec::new(),
            items: vec![
                item(
                    90_000,
                    180_000,
                    vec![RemuxTrack::Copy { stream_id: 0x1011 }],
                ),
                item(0, 45_000, vec![RemuxTrack::Lpcm { stream_id: 0x1100 }]),
            ],
            chapters: Vec::new(),
            forced_subtitle: None,
            stage: DiscStage::Remux,
            clip_records: Default::default(),
            appended: 0,
            dolby_vision_layer: None,
            dvd: None,
            delivered: false,
            worker_copy: None,
            worker_title: None,
        };
        let profile = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let plan = compose_disc(&profile, &disc).unwrap();
        assert_eq!(plan.duration_us, Some(3_000_000));
        assert_eq!(
            plan.remux,
            Some(PlanRemux {
                lpcm: true,
                dvd_video: None
            })
        );
        assert_eq!(plan.source_format, PlannedSourceFormat::Mpegts);

        let pass = remux_pass(&plan, &disc.items[0]);
        let used = pass.fields_used();
        for field in [fields::REMUX, fields::STREAM_ID, fields::PROBE] {
            assert!(used.contains(&field), "{field} in {used:?}");
        }
        assert!(!pass.read_by(&WorkerCheckIn::default()));
        let knows_all = WorkerCheckIn {
            pass_fields: fields::ALL.iter().map(|field| field.to_string()).collect(),
            ..WorkerCheckIn::default()
        };
        assert!(pass.read_by(&knows_all));

        // A DVD title's copy reads its video objects as a program stream,
        // and still tells ffmpeg how far to look for its streams.
        let mut dvd = disc.clone();
        dvd.dvd = Some(super::super::disc::DvdPicture {
            video: super::super::disc::DvdVideoCodec::Mpeg2,
            width: 720,
            height: 480,
            palette: vec![0; 16],
        });
        let plan = compose_disc(&profile, &dvd).unwrap();
        assert_eq!(plan.source_format, PlannedSourceFormat::Mpeg);
        let pass = remux_pass(&plan, &dvd.items[0]);
        assert_eq!(pass.source_format, PlannedSourceFormat::Mpeg);
        assert!(pass.fields_used().contains(&fields::PROBE));
        let spec = super::super::pass_spec::pass_spec(&pass);
        assert_eq!(
            spec.source.as_ref().map(|source| source.format),
            Some(scryer_transcode_command::SourceFormat::Mpeg)
        );
        // Its video is read as the IFO names it; a Blu-ray's is probed.
        assert_eq!(
            spec.source.and_then(|source| source.video_codec),
            Some(scryer_transcode_command::InputVideoCodec::Mpeg2video)
        );
        let mut mpeg1 = dvd.clone();
        if let Some(picture) = mpeg1.dvd.as_mut() {
            picture.video = super::super::disc::DvdVideoCodec::Mpeg1;
        }
        let plan = compose_disc(&profile, &mpeg1).unwrap();
        let spec = super::super::pass_spec::pass_spec(&remux_pass(&plan, &mpeg1.items[0]));
        assert_eq!(
            spec.source.and_then(|source| source.video_codec),
            Some(scryer_transcode_command::InputVideoCodec::Mpeg1video)
        );
        let plan = compose_disc(&profile, &disc).unwrap();
        let spec = super::super::pass_spec::pass_spec(&remux_pass(&plan, &disc.items[0]));
        assert_eq!(spec.source.and_then(|source| source.video_codec), None);
    }

    fn check_in_offering(encoders: &[&str], hardware: &[&str]) -> WorkerCheckIn {
        let mut check_in = WorkerCheckIn::default();
        check_in.ffmpeg.found = true;
        check_in.ffmpeg.encoders = encoders.iter().map(|name| name.to_string()).collect();
        check_in.hardware_encoders_passed = hardware.iter().map(|name| name.to_string()).collect();
        check_in
    }

    /// A plan around `video` with no tracks, for the capability key tests.
    fn keyed_plan(video: Option<PlannedVideo>) -> TranscodePlan {
        TranscodePlan {
            remux: None,
            source_timing: None,
            scan_pending: None,
            analysis_revision: scryer_media_types::ANALYSIS_REVISION,
            profile: super::tests_snapshot(),
            source_format: PlannedSourceFormat::Matroska,
            video,
            tracks: Vec::new(),
            attachments: 0,
            covers: 0,
            covers_convertible: false,
            carry_covers: false,
            videotoolbox_hdr: false,
            variance_boost: false,
            hardware_quality: false,
            scryer_ffmpeg: false,
            content: None,
            stream_ids: Default::default(),
            notices: Vec::new(),
            duration_us: None,
            audio_arguments: Vec::new(),
            keep_languages: Vec::new(),
        }
    }

    fn keyed_video() -> PlannedVideo {
        PlannedVideo {
            stream: 0,
            format: TranscodeVideoFormat::Hevc,
            hardware: TranscodeHardware::PreferGpu,
            pinned_encoder: None,
            quality: PlannedQuality::Preset {
                preset: TranscodeQualityPreset::SmallFile,
            },
            effort: TranscodeEffort::Normal,
            preset: None,
            film_grain: None,
            key_interval: None,
            source_bits_per_second: None,
            source_pixels: None,
            source_pixels_per_second: None,
            colour: None,
            hdr: None,
            bit_depth: PlannedBitDepth::Source,
            source_bit_depth: Some(10),
            odd_size: false,
            scale: None,
            tonemap: None,
            fields: None,
            rate_cap: None,
            dolby_vision: false,
            dolby_vision_ipt: false,
            dolby_vision_hrd: None,
            dolby_vision_dual_layer: false,
            container_colour: false,
            turn: None,
            expert: None,
        }
    }

    /// Plans that each differ from the base in one field: those the key
    /// leaves out first, then those it holds. `true` marks a keyed field.
    fn keyed_variants() -> Vec<(&'static str, bool, TranscodePlan)> {
        let base = keyed_plan(Some(keyed_video()));
        let video = |change: &dyn Fn(&mut PlannedVideo)| {
            let mut video = keyed_video();
            change(&mut video);
            keyed_plan(Some(video))
        };
        let plan = |change: &dyn Fn(&mut TranscodePlan)| {
            let mut plan = base.clone();
            change(&mut plan);
            plan
        };
        let cap = |buffer_kbits| PlannedRateCap {
            max_kbps: 8_000,
            buffer_kbits,
        };
        vec![
            ("base", false, base.clone()),
            ("stream", false, video(&|v| v.stream = 3)),
            (
                "key interval",
                false,
                video(&|v| v.key_interval = Some(240)),
            ),
            (
                "source rate",
                false,
                video(&|v| v.source_bits_per_second = Some(8_000_000)),
            ),
            (
                "source pixels",
                false,
                video(&|v| v.source_pixels = Some(1)),
            ),
            (
                "effort",
                false,
                video(&|v| v.effort = TranscodeEffort::Slow),
            ),
            (
                "quality",
                false,
                video(&|v| v.quality = PlannedQuality::Scale { value: 3 }),
            ),
            (
                "colour",
                false,
                video(&|v| v.colour = Some(PlannedColour::default())),
            ),
            (
                "hdr",
                false,
                video(&|v| v.hdr = Some(PlannedHdr::default())),
            ),
            (
                "covers",
                false,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::copy(1)];
                    p.attachments = 2;
                    p.covers = 2;
                    p.covers_convertible = true;
                }),
            ),
            (
                "track count",
                false,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::copy(1), PlannedTrack::copy(2)];
                }),
            ),
            ("no video", true, keyed_plan(None)),
            (
                "pinned",
                true,
                video(&|v| v.pinned_encoder = Some(PlannedEncoder::X265)),
            ),
            (
                "format",
                true,
                video(&|v| v.format = TranscodeVideoFormat::Av1),
            ),
            (
                "hardware",
                true,
                video(&|v| v.hardware = TranscodeHardware::GpuOnly),
            ),
            ("film grain", true, video(&|v| v.film_grain = Some(8))),
            (
                "eight bit",
                true,
                video(&|v| v.bit_depth = PlannedBitDepth::Eight),
            ),
            (
                "ten bit",
                true,
                video(&|v| v.bit_depth = PlannedBitDepth::Ten),
            ),
            (
                "source depth",
                true,
                video(&|v| v.source_bit_depth = Some(8)),
            ),
            ("odd size", true, video(&|v| v.odd_size = true)),
            ("dolby vision", true, video(&|v| v.dolby_vision = true)),
            ("rate cap", true, video(&|v| v.rate_cap = Some(cap(None)))),
            (
                "rate cap buffer",
                true,
                video(&|v| v.rate_cap = Some(cap(Some(12_000)))),
            ),
            (
                "mpeg-ts",
                true,
                plan(&|p| p.source_format = PlannedSourceFormat::Mpegts),
            ),
            (
                "attachments",
                true,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::copy(1)];
                    p.attachments = 1;
                }),
            ),
            (
                "stream ids",
                true,
                plan(&|p| {
                    p.stream_ids = [(0, 1)].into_iter().collect();
                }),
            ),
            (
                "added track",
                true,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::Opus {
                        stream: 1,
                        channels: 2,
                        bits_per_second: 128_000,
                        added: true,
                        default: None,
                    }];
                }),
            ),
            (
                "default flag",
                true,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::Copy {
                        stream: 1,
                        subtitle: None,
                        default: Some(true),
                    }];
                }),
            ),
            (
                "subtitle",
                true,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::Copy {
                        stream: 1,
                        subtitle: Some(PlannedSubtitle {
                            codec: "subrip".into(),
                            action: PlannedSubtitleAction::Copy,
                        }),
                        default: None,
                    }];
                }),
            ),
            (
                "expert video",
                true,
                video(&|v| v.expert = Some(vec!["-crf".into(), "20".into()])),
            ),
            (
                "expert audio",
                true,
                plan(&|p| {
                    p.tracks = vec![PlannedTrack::Audio {
                        stream: 1,
                        default: None,
                    }];
                    p.audio_arguments = vec!["-c:a".into(), "libopus".into()];
                }),
            ),
        ]
    }

    /// Check-ins across encoder sets, each reading no pass field, every
    /// one, or every one but one.
    fn keyed_check_ins() -> Vec<WorkerCheckIn> {
        use scryer_transcode_command::fields;
        let offers: [(&[&str], &[&str]); 6] = [
            (&["libx265"], &[]),
            (&["libx265"], &["hevc_vaapi"]),
            (&[], &["hevc_nvenc"]),
            (&["libsvtav1"], &["av1_vaapi"]),
            (&["libsvtav1", "libaom-av1", "libx265"], &[]),
            (&[], &["hevc_vaapi"]),
        ];
        let mut field_sets: Vec<Vec<String>> = vec![
            Vec::new(),
            fields::ALL.iter().map(|field| field.to_string()).collect(),
        ];
        for left_out in fields::ALL {
            field_sets.push(
                fields::ALL
                    .iter()
                    .filter(|field| *field != left_out)
                    .map(|field| field.to_string())
                    .collect(),
            );
        }
        let mut check_ins = Vec::new();
        for (software, hardware) in offers {
            for pass_fields in &field_sets {
                for hardware_only in [false, true] {
                    let mut check_in = check_in_offering(software, hardware);
                    check_in.pass_fields = pass_fields.clone();
                    check_in.hardware_only = hardware_only;
                    check_ins.push(check_in);
                }
            }
        }
        check_ins
    }

    /// What the dispatch round decides of a plan on a worker: the encoder
    /// it would run, whether the worker reads every field of that pass, and
    /// whether it could run it but for the bit depth.
    #[allow(clippy::type_complexity)]
    fn eligibility(
        plan: &TranscodePlan,
        check_in: &WorkerCheckIn,
        listed: &EncoderDepths,
    ) -> (
        Option<(Option<PlannedEncoder>, bool)>,
        Option<Option<PlannedEncoder>>,
    ) {
        let chosen = choose_encoder(plan, check_in, Some(listed)).map(|encoder| {
            (
                encoder,
                resolve_on(plan, encoder, check_in).read_by(check_in),
            )
        });
        (chosen, choose_encoder(plan, check_in, None))
    }

    #[test]
    fn a_capability_key_splits_on_each_field_that_decides_workers_and_no_other() {
        let variants = keyed_variants();
        let base = CapabilityKey::of(&variants[0].2);
        for (name, keyed, plan) in &variants {
            assert_eq!(CapabilityKey::of(plan) != base, *keyed, "{name}");
        }
        // Keyed variants differ from each other as well.
        let keyed: Vec<_> = variants.iter().filter(|(_, keyed, _)| *keyed).collect();
        for (index, (name, _, plan)) in keyed.iter().enumerate() {
            for (other, _, other_plan) in &keyed[index + 1..] {
                assert_ne!(
                    CapabilityKey::of(plan),
                    CapabilityKey::of(other_plan),
                    "{name} / {other}"
                );
            }
        }
    }

    #[test]
    fn plans_with_one_capability_key_have_the_same_capable_workers() {
        let variants = keyed_variants();
        let check_ins = keyed_check_ins();
        let listings = [
            EncoderDepths::default(),
            depths(&[
                ("libx265", &[8, 10]),
                ("libsvtav1", &[8, 10]),
                ("libaom-av1", &[8, 10]),
                ("hevc_vaapi", &[8, 10]),
                ("hevc_nvenc", &[8, 10]),
                ("av1_vaapi", &[8, 10]),
            ]),
        ];
        for (name, _, plan) in &variants {
            for (other, _, other_plan) in &variants {
                if CapabilityKey::of(plan) != CapabilityKey::of(other_plan) {
                    continue;
                }
                for check_in in &check_ins {
                    for listed in &listings {
                        assert_eq!(
                            eligibility(plan, check_in, listed),
                            eligibility(other_plan, check_in, listed),
                            "{name} / {other}: {check_in:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn odd_size_and_a_rate_cap_each_change_which_workers_can_run_a_plan() {
        use scryer_transcode_command::fields;
        let variants = keyed_variants();
        let of = |wanted: &str| {
            variants
                .iter()
                .find(|(name, _, _)| *name == wanted)
                .map(|(_, _, plan)| plan.clone())
                .unwrap()
        };
        let base = of("base");
        let all_fields: Vec<String> = fields::ALL.iter().map(|field| field.to_string()).collect();
        // Every encoder lists the 10 bits the base keeps, so only the field
        // under test decides.
        let listed = depths(&[
            ("libx265", &[8, 10]),
            ("hevc_vaapi", &[8, 10]),
            ("libsvtav1", &[8, 10]),
        ]);

        // x265 runs an odd-sized picture only where the crop is read.
        let odd = of("odd size");
        let mut no_crop = check_in_offering(&["libx265"], &[]);
        no_crop.pass_fields = all_fields
            .iter()
            .filter(|field| *field != fields::CROP_EVEN)
            .cloned()
            .collect();
        assert_eq!(
            eligibility(&base, &no_crop, &listed).0,
            Some((Some(PlannedEncoder::X265), true))
        );
        assert_eq!(eligibility(&odd, &no_crop, &listed).0, None);
        assert_ne!(CapabilityKey::of(&odd), CapabilityKey::of(&base));

        // VAAPI cannot keep a maximum rate; x265 can, over a buffer.
        let capped = of("rate cap");
        let mut vaapi = check_in_offering(&[], &["hevc_vaapi"]);
        vaapi.pass_fields = all_fields.clone();
        assert_eq!(
            eligibility(&base, &vaapi, &listed).0,
            Some((Some(PlannedEncoder::HevcVaapi), true))
        );
        assert_eq!(eligibility(&capped, &vaapi, &listed).0, None);
        assert_ne!(CapabilityKey::of(&capped), CapabilityKey::of(&base));
        // SVT-AV1 keeps a cap only without a buffer of its own.
        let av1 = |cap: Option<PlannedRateCap>| {
            let mut video = keyed_video();
            video.format = TranscodeVideoFormat::Av1;
            video.hardware = TranscodeHardware::CpuOnly;
            video.rate_cap = cap;
            keyed_plan(Some(video))
        };
        let unbuffered = av1(Some(PlannedRateCap {
            max_kbps: 8_000,
            buffer_kbits: None,
        }));
        let buffered = av1(Some(PlannedRateCap {
            max_kbps: 8_000,
            buffer_kbits: Some(12_000),
        }));
        let mut svt = check_in_offering(&["libsvtav1"], &[]);
        svt.pass_fields = all_fields;
        assert_eq!(
            eligibility(&unbuffered, &svt, &listed).0,
            Some((Some(PlannedEncoder::SvtAv1), true))
        );
        assert_eq!(eligibility(&buffered, &svt, &listed).0, None);
        assert_ne!(CapabilityKey::of(&unbuffered), CapabilityKey::of(&buffered));
    }

    fn encoder_named(name: &str) -> PlannedEncoder {
        PlannedEncoder::from_ffmpeg_name(name).expect("an encoder a pass names")
    }

    fn depths(listed: &[(&str, &[u8])]) -> EncoderDepths {
        EncoderDepths {
            depths: listed
                .iter()
                .map(|(name, depths)| (encoder_named(name), depths.to_vec()))
                .collect(),
            dolby_vision: BTreeSet::new(),
            tone_maps: true,
            treats_fields: true,
        }
    }

    #[test]
    fn deep_output_needs_an_encoder_that_lists_ten_bits() {
        let video = planned_depth(
            Some(8),
            None,
            TranscodeBitDepth::Ten,
            TranscodeHardware::PreferGpu,
        )
        .unwrap();
        let plan = TranscodePlan {
            remux: None,
            source_timing: None,
            scan_pending: None,
            analysis_revision: scryer_media_types::ANALYSIS_REVISION,
            profile: super::tests_snapshot(),
            source_format: PlannedSourceFormat::Matroska,
            video: Some(video),
            tracks: Vec::new(),
            attachments: 0,
            covers: 0,
            covers_convertible: false,
            carry_covers: false,
            videotoolbox_hdr: false,
            variance_boost: false,
            hardware_quality: false,
            scryer_ffmpeg: false,
            content: None,
            stream_ids: BTreeMap::new(),
            notices: Vec::new(),
            duration_us: None,
            audio_arguments: Vec::new(),
            keep_languages: Vec::new(),
        };
        let check_in = check_in_offering(&["libsvtav1"], &["av1_nvenc"]);
        // The hardware encoder lists only 8 bits, so the software one runs it.
        let listed = depths(&[("libsvtav1", &[8, 10]), ("av1_nvenc", &[8])]);
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&listed)),
            Some(Some(PlannedEncoder::SvtAv1))
        );
        // No encoder lists 10 bits, or the worker listed nothing: none runs it.
        let eight_only = depths(&[("libsvtav1", &[8]), ("av1_nvenc", &[8])]);
        assert_eq!(choose_encoder(&plan, &check_in, Some(&eight_only)), None);
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&EncoderDepths::default())),
            None
        );
        // Leaving the depth out tells that the encoder itself is offered.
        assert_eq!(
            choose_encoder(&plan, &check_in, None),
            Some(Some(PlannedEncoder::Av1Nvenc))
        );
        assert_eq!(
            resolve(&plan, Some(PlannedEncoder::SvtAv1))
                .video
                .unwrap()
                .bit_depth,
            PlannedBitDepth::Ten
        );
    }

    use scryer_transcode_command::fields;

    /// A 10-bit HEVC stream tagged BT.2020 with `transfer`, carrying a
    /// Dolby Vision record of `profile` and `compatibility`, when given.
    fn dolby_vision_stream(transfer: u32, dovi: Option<(u8, u8)>) -> StreamDetail {
        let mut stream = video_stream(Some(10));
        stream.metadata.color.primaries = Some(9);
        stream.metadata.color.transfer = Some(transfer);
        stream.metadata.color.matrix = Some(9);
        stream.metadata.color.full_range = Some(false);
        stream.metadata.hdr.hdr10 = Some(transfer == 16);
        stream.metadata.hdr.hlg = Some(transfer == 18);
        if let Some((profile, compatibility)) = dovi {
            stream.metadata.hdr.dolby_vision = Some(true);
            stream.metadata.hdr.dovi = Some(scryer_media_types::DolbyVision {
                profile: Some(profile),
                level: Some(6),
                base_layer_compatibility_id: Some(compatibility),
                rpu_present: Some(true),
                enhancement_layer_present: Some(profile == 7),
                base_layer_present: Some(true),
            });
        }
        stream
    }

    fn av1_video() -> TranscodeVideo {
        let mut video = intermediate_video();
        video.format = TranscodeVideoFormat::Av1;
        video.hardware = TranscodeHardware::CpuOnly;
        video
    }

    fn planned_with(video: TranscodeVideo, stream: StreamDetail) -> AppResult<TranscodePlan> {
        compose(
            &profile(video, crate::transcode_profiles::tests::simple_audio()),
            &source(vec![stream, audio_stream(Some("en"))]),
            &[],
        )
    }

    #[test]
    fn a_dolby_vision_source_is_encoded_to_av1_with_dolby_vision_turned_on() {
        // Profile 8.1 over HDR10, and profile 7 over its HDR10 base layer, as
        // a disc title's merged layers read.
        for dovi in [(8, 1), (7, 6)] {
            let plan = planned_with(av1_video(), dolby_vision_stream(16, Some(dovi)))
                .unwrap_or_else(|error| panic!("{dovi:?}: {error}"));
            let video = plan.video.as_ref().expect("video");
            assert!(video.dolby_vision, "{dovi:?}");
            let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
            assert!(pass.video.as_ref().expect("pass video").dolby_vision);
            assert!(pass.fields_used().contains(&fields::DOLBY_VISION));
            // Only profile 7 is dual layer, and needs the fixed build.
            let dual = dovi.0 == 7;
            assert_eq!(
                plan.video.as_ref().unwrap().dolby_vision_dual_layer,
                dual,
                "{dovi:?}"
            );
            assert_eq!(
                pass.video.as_ref().unwrap().dolby_vision_dual_layer,
                dual,
                "{dovi:?}"
            );
            assert_eq!(
                pass.fields_used()
                    .contains(&fields::DOLBY_VISION_DUAL_LAYER),
                dual
            );
            assert_eq!(FixNeeds::of(&plan).dolby_vision_dual_layer, dual);
        }
        // Profile 8.4 over HLG.
        let plan = planned_with(av1_video(), dolby_vision_stream(18, Some((8, 4)))).unwrap();
        assert!(plan.video.as_ref().unwrap().dolby_vision);
        // The simple profile's automatic HDR keeps it as well.
        let mut automatic = av1_video();
        automatic.hdr = TranscodeHdr::Automatic;
        let plan = planned_with(automatic, dolby_vision_stream(16, Some((8, 1)))).unwrap();
        assert!(plan.video.as_ref().unwrap().dolby_vision);
    }

    #[test]
    fn colour_only_the_container_carries_is_marked_for_a_relabel() {
        use scryer_media_types::Provenance;
        for (provenance, container) in [
            (Provenance::Bitstream, false),
            (Provenance::Container, true),
            (Provenance::Unknown, true),
        ] {
            let mut stream = dolby_vision_stream(16, None);
            stream.metadata.color.provenance = provenance;
            let plan = planned_with(av1_video(), stream).unwrap();
            assert_eq!(
                plan.video.as_ref().unwrap().container_colour,
                container,
                "{provenance:?}"
            );
            assert_eq!(
                FixNeeds::of(&plan).container_colour,
                container,
                "{provenance:?}"
            );
        }
        // No colour description: nothing to relabel.
        let mut stream = video_stream(Some(10));
        stream.metadata.color = Default::default();
        let plan = planned_with(av1_video(), stream).unwrap();
        assert!(!plan.video.as_ref().unwrap().container_colour);
    }

    #[test]
    fn a_source_without_dolby_vision_plans_as_before() {
        for transfer in [16, 18, 1] {
            let plan = planned_with(av1_video(), dolby_vision_stream(transfer, None)).unwrap();
            let video = plan.video.as_ref().unwrap();
            assert!(!video.dolby_vision, "{transfer}");
            let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
            assert!(!pass.video.as_ref().unwrap().dolby_vision);
            assert!(!pass.fields_used().contains(&fields::DOLBY_VISION));
            assert!(
                !CapabilityKey::of(&plan).video.unwrap().dolby_vision,
                "{transfer}"
            );
        }
    }

    #[test]
    fn dolby_vision_no_encode_can_signal_is_refused_with_its_record() {
        let refused = |stream| refused_setting(planned_with(av1_video(), stream).unwrap_err());
        // Profile 5 has no base layer a player can show by itself.
        assert_eq!(
            refused(dolby_vision_stream(16, Some((5, 0)))),
            (
                Some(refusal::JobReason::DolbyVisionSourceUnsupported.code()),
                vec![
                    text_fact(refusal::DOVI_PROFILE_FACT, "5"),
                    text_fact(refusal::DOVI_COMPATIBILITY_FACT, "0"),
                ]
            )
        );
        // A base layer whose tags disagree with its record.
        assert_eq!(
            refused(dolby_vision_stream(18, Some((8, 1)))).0,
            Some(refusal::JobReason::DolbyVisionSourceUnsupported.code())
        );
        // Dolby Vision in an AV1 source.
        let mut av1 = dolby_vision_stream(16, Some((10, 1)));
        av1.codec = Some("av1".into());
        assert_eq!(
            refused(av1).0,
            Some(refusal::JobReason::DolbyVisionSourceUnsupported.code())
        );
        // Dolby Vision with no record to read.
        let mut unread = dolby_vision_stream(16, None);
        unread.metadata.hdr.dolby_vision = Some(true);
        assert_eq!(
            refused(unread),
            (
                Some(refusal::JobReason::DolbyVisionSourceUnsupported.code()),
                Vec::new()
            )
        );
    }

    #[test]
    fn settings_that_rule_out_every_dolby_vision_encoder_are_refused() {
        let setting = |change: &dyn Fn(&mut TranscodeVideo)| {
            let mut video = av1_video();
            change(&mut video);
            refused_setting(
                planned_with(video, mastered(dolby_vision_stream(16, Some((8, 1))))).unwrap_err(),
            )
        };
        let expect = |name: &str| {
            (
                Some(refusal::JobReason::DolbyVisionSettingUnsupported.code()),
                vec![text_fact(refusal::SETTING_FACT, name)],
            )
        };
        assert_eq!(
            setting(&|v| v.hardware = TranscodeHardware::GpuOnly),
            expect("video.hardware")
        );
        assert_eq!(
            setting(&|v| v.bit_depth = TranscodeBitDepth::Eight),
            expect("video.bitDepth")
        );
    }

    #[test]
    fn dropping_dolby_vision_on_purpose_keeps_the_hdr10_base_layer() {
        let mut video = av1_video();
        video.hdr = TranscodeHdr::KeepDropDolbyVision;
        let plan = planned_with(video.clone(), dolby_vision_stream(16, Some((8, 1)))).unwrap();
        assert!(!plan.video.as_ref().unwrap().dolby_vision);
        // Profile 5 has no base layer to keep.
        assert_eq!(
            refused_setting(
                planned_with(video, dolby_vision_stream(16, Some((5, 0)))).unwrap_err()
            ),
            (
                Some(refusal::JobReason::SettingUnsupported.code()),
                vec![text_fact(refusal::SETTING_FACT, "video.hdr")]
            )
        );
    }

    fn h264_video() -> TranscodeVideo {
        let mut video = intermediate_video();
        video.format = TranscodeVideoFormat::H264;
        video.hardware = TranscodeHardware::CpuOnly;
        video.hdr = TranscodeHdr::ToSdr;
        video.bit_depth = TranscodeBitDepth::Eight;
        video
    }

    fn sdr_video() -> TranscodeVideo {
        let mut video = av1_video();
        video.hdr = TranscodeHdr::ToSdr;
        video
    }

    #[test]
    fn an_sdr_profile_tone_maps_an_hdr_source_and_drops_its_hdr() {
        let mut stream = mastered(dolby_vision_stream(16, Some((8, 1))));
        stream.metadata.color.content_light = Some(scryer_media_types::ContentLight {
            max_cll: Some(4000),
            max_fall: Some(400),
        });
        let plan = planned_with(sdr_video(), stream).unwrap();
        let video = plan.video.as_ref().unwrap();
        assert_eq!(
            video.tonemap,
            Some(PlannedTonemap {
                source: PlannedTonemapSource::Pq,
                peak_nits: Some(4000),
            })
        );
        assert!(!video.dolby_vision);
        assert!(video.colour.is_none());
        assert!(video.hdr.is_none());
        assert!(!video.container_colour);
        // A 10-bit profile keeps 10 bits after the tone map.
        assert_eq!(video.bit_depth, PlannedBitDepth::Ten);
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        let pass_video = pass.video.as_ref().unwrap();
        assert_eq!(pass_video.tonemap, video.tonemap);
        assert!(pass_video.colour.is_none() && pass_video.hdr.is_none());
        assert!(pass.fields_used().contains(&fields::TONEMAP));
        assert!(!pass.fields_used().contains(&fields::DOLBY_VISION));
        assert!(CapabilityKey::of(&plan).video.unwrap().tonemap);
    }

    #[test]
    fn a_tone_map_reads_the_transfer_and_the_brightest_the_source_states() {
        let planned = |stream| {
            planned_with(sdr_video(), stream)
                .unwrap()
                .video
                .unwrap()
                .tonemap
        };
        // HLG, with no brightness stated.
        assert_eq!(
            planned(dolby_vision_stream(18, None)),
            Some(PlannedTonemap {
                source: PlannedTonemapSource::Hlg,
                peak_nits: None,
            })
        );
        // The mastering display's peak when no MaxCLL is stated.
        assert_eq!(
            planned(mastered(dolby_vision_stream(16, None))).and_then(|tonemap| tonemap.peak_nits),
            Some(1000)
        );
        // Held within the range the worker takes.
        let mut dim = dolby_vision_stream(16, None);
        dim.metadata.color.content_light = Some(scryer_media_types::ContentLight {
            max_cll: Some(50),
            max_fall: None,
        });
        assert_eq!(
            planned(dim).and_then(|tonemap| tonemap.peak_nits),
            Some(*TONEMAP_PEAK_NITS.start())
        );
        // A Dolby Vision 8.4 record names HLG when the tags say nothing.
        let mut untagged = dolby_vision_stream(18, Some((8, 4)));
        untagged.metadata.color.transfer = None;
        assert_eq!(
            planned(untagged).map(|tonemap| tonemap.source),
            Some(PlannedTonemapSource::Hlg)
        );
        // An SDR source is encoded as it is.
        assert_eq!(planned(video_stream(Some(10))), None);
    }

    #[test]
    fn an_sdr_profile_refuses_what_it_cannot_tone_map() {
        let refused = |stream| refused_setting(planned_with(sdr_video(), stream).unwrap_err());
        assert_eq!(
            refused(dolby_vision_stream(16, Some((5, 0)))),
            (
                Some(refusal::JobReason::TonemapDolbyVisionIpt.code()),
                vec![
                    text_fact(refusal::SETTING_FACT, "video.hdr"),
                    text_fact(refusal::DOVI_PROFILE_FACT, "5"),
                    text_fact(refusal::DOVI_COMPATIBILITY_FACT, "0"),
                ]
            )
        );
        // Dolby Vision with no transfer tagged and a record that names none.
        let mut unknown = dolby_vision_stream(16, Some((8, 0)));
        unknown.metadata.color.transfer = None;
        unknown.metadata.hdr.hdr10 = None;
        assert_eq!(
            refused(unknown).0,
            Some(refusal::JobReason::TonemapSourceUnknown.code())
        );
    }

    #[test]
    fn h264_is_planned_as_8_bit_sdr() {
        let plan = planned_with(h264_video(), dolby_vision_stream(16, Some((8, 1)))).unwrap();
        let video = plan.video.as_ref().unwrap();
        assert_eq!(video.format, TranscodeVideoFormat::H264);
        assert_eq!(video.bit_depth, PlannedBitDepth::Source);
        assert_eq!(deep_depth_needed(video), None);
        assert_eq!(
            video.tonemap.map(|tonemap| tonemap.source),
            Some(PlannedTonemapSource::Pq)
        );
        assert!(!video.dolby_vision);
        let pass = resolve(&plan, Some(PlannedEncoder::X264));
        let pass_video = pass.video.as_ref().unwrap();
        assert!(matches!(pass_video.rate, PassRate::Crf { .. }));
        assert!(matches!(pass_video.preset, Some(PassPreset::X264 { .. })));
        let used = pass.fields_used();
        assert!(used.contains(&fields::H264) && used.contains(&fields::TONEMAP));
        // An SDR source needs no tone map.
        let sdr = planned_with(h264_video(), video_stream(Some(8))).unwrap();
        assert_eq!(sdr.video.as_ref().unwrap().tonemap, None);
        // A wide-gamut picture with no HDR transfer cannot be written as
        // H.264's BT.709.
        let mut wide = video_stream(Some(10));
        wide.metadata.color.primaries = Some(9);
        wide.metadata.color.transfer = Some(1);
        wide.metadata.color.matrix = Some(9);
        assert_eq!(
            refused_setting(planned_with(h264_video(), wide).unwrap_err()),
            (
                Some(refusal::JobReason::SettingUnsupported.code()),
                vec![text_fact(refusal::SETTING_FACT, "video.format")]
            )
        );
    }

    #[test]
    fn a_tone_map_runs_only_where_ffmpeg_lists_its_filters() {
        let plan = planned_with(sdr_video(), dolby_vision_stream(16, None)).unwrap();
        let needs = EncoderNeeds::of(plan.video.as_ref().unwrap());
        assert!(needs.tonemap);
        let mut check_in = WorkerCheckIn::default();
        check_in.ffmpeg.found = true;
        check_in.ffmpeg.encoders = vec!["libsvtav1".into()];
        let mut lacking = depths(&[("libsvtav1", &[8, 10])]);
        lacking.tone_maps = false;
        assert_eq!(
            choose_encoder_for(Some(&needs), &check_in, Some(&lacking)),
            None
        );
        assert_eq!(
            choose_encoder_for(Some(&needs), &check_in, Some(&lacking.with_tone_maps())),
            Some(Some(PlannedEncoder::SvtAv1))
        );
        let mut capabilities = WorkerFfmpegCapabilities {
            filters: vec!["zscale".into(), "tonemap".into()],
            ..Default::default()
        };
        assert!(!lists_tone_map_filters(&capabilities));
        capabilities.filters.push("sidedata".into());
        assert!(lists_tone_map_filters(&capabilities));
    }

    #[test]
    fn a_field_treatment_runs_only_where_ffmpeg_lists_its_filters_and_the_worker_reads_it() {
        let mut picture = video_stream(Some(8));
        picture.codec = Some("mpeg2video".into());
        picture.metadata.field_order = Some("top_first".into());
        let mut source = source(vec![picture, audio_stream(None)]);
        source.duration_seconds = Some(60.0);
        let plan = compose(
            &profile(
                intermediate_video(),
                crate::transcode_profiles::tests::simple_audio(),
            ),
            &source,
            &[],
        )
        .unwrap();
        let needs = EncoderNeeds::of(plan.video.as_ref().unwrap());
        assert!(needs.fields);
        let mut check_in = WorkerCheckIn::default();
        check_in.ffmpeg.found = true;
        check_in.ffmpeg.encoders = vec!["libsvtav1".into()];
        check_in.pass_fields = vec![fields::FIELDS.to_string()];
        let mut lacking = depths(&[("libsvtav1", &[8, 10])]);
        lacking.treats_fields = false;
        assert_eq!(
            choose_encoder_for(Some(&needs), &check_in, Some(&lacking)),
            None
        );
        let listing = lacking.with_field_filters();
        assert_eq!(
            choose_encoder_for(Some(&needs), &check_in, Some(&listing)),
            Some(Some(PlannedEncoder::SvtAv1))
        );
        // A worker that does not read the treatment would encode the fields
        // as they are.
        check_in.pass_fields.clear();
        assert_eq!(
            choose_encoder_for(Some(&needs), &check_in, Some(&listing)),
            None
        );
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(pass.fields_used().contains(&fields::FIELDS));

        let filters = [
            "idet",
            "metadata",
            "bwdif",
            "fieldmatch",
            "yadif",
            "decimate",
            "settb",
            "setpts",
            "trim",
        ];
        let full = WorkerFfmpegCapabilities {
            filters: filters.iter().map(|filter| filter.to_string()).collect(),
            muxers: vec!["null".into()],
            encoders: vec![crate::transcoding::workers::capabilities::WorkerCodec {
                name: "rawvideo".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(lists_field_filters(&full));
        for missing in filters {
            let mut short = full.clone();
            short.filters.retain(|filter| filter != missing);
            assert!(!lists_field_filters(&short), "{missing}");
        }
        let mut no_null = full.clone();
        no_null.muxers.clear();
        assert!(!lists_field_filters(&no_null));
        let mut no_rawvideo = full;
        no_rawvideo.encoders.clear();
        assert!(!lists_field_filters(&no_rawvideo));
    }

    fn hevc_video() -> TranscodeVideo {
        let mut video = intermediate_video();
        video.format = TranscodeVideoFormat::Hevc;
        video.hardware = TranscodeHardware::PreferGpu;
        video
    }

    /// A 10-bit HEVC stream of `width` by `height`.
    fn sized(mut stream: StreamDetail, width: i32, height: i32) -> StreamDetail {
        stream.width = Some(width);
        stream.height = Some(height);
        stream
    }

    fn hevc_at(resolution: TranscodeResolution) -> TranscodeVideo {
        let mut video = hevc_video();
        video.resolution = resolution;
        video
    }

    /// The `-vf` chain a Linux worker's ffmpeg is given for `pass`.
    fn filter_chain(pass: &TranscodePass) -> Option<String> {
        use scryer_transcode_command as command;
        let spec = super::super::pass_spec::pass_spec(pass);
        spec.validate().expect("the spec is valid");
        let devices = std::collections::HashMap::from([(
            "gpu0".to_string(),
            "/dev/dri/renderD128".to_string(),
        )]);
        let dialect = command::Dialect::for_build(Some(command::FFMPEG_FLOOR), command::Os::Linux)
            .expect("dialect");
        let argv = command::translate(
            &spec,
            &dialect,
            &command::PassContext {
                input: command::Input::Link("http://127.0.0.1:1/source.mkv"),
                devices: &devices,
                filters: command::Filters::Unknown,
                decoders: Default::default(),
                encoders: Default::default(),
                fork: None,
            },
        )
        .expect("the pass translates")
        .argv;
        let at = argv.iter().position(|arg| arg == "-vf")?;
        Some(argv[at + 1].clone())
    }

    #[test]
    fn a_larger_picture_is_scaled_down_within_the_resolution_and_never_up() {
        use TranscodeResolution::*;
        let scaled = |resolution, width, height| {
            let plan = planned_with(
                hevc_at(resolution),
                sized(video_stream(Some(10)), width, height),
            )
            .unwrap_or_else(|error| panic!("{width}x{height}: {error}"));
            plan.video
                .unwrap()
                .scale
                .map(|scale| (scale.width, scale.height))
        };
        for (resolution, source, expected) in [
            (P1080, (3840, 2160), Some((1920, 1080))),
            // Scope: the width reaches the 16:9 box first.
            (P1080, (3840, 1608), Some((1920, 804))),
            (P720, (1440, 1080), Some((960, 720))),
            (P480, (3840, 2160), Some((854, 480))),
            (P480, (720, 576), Some((600, 480))),
            (P2160, (4096, 2160), Some((3840, 2026))),
            // A portrait picture keeps its shape.
            (P1080, (1080, 1920), Some((608, 1080))),
            // Odd sides come out even.
            (P720, (1918, 1078), Some((1280, 720))),
            (P1080, (1921, 1081), Some((1920, 1080))),
            // At or within the size: left as it is, never scaled up.
            (P1080, (1920, 1080), None),
            (P1080, (1280, 720), None),
            (P2160, (1920, 1080), None),
            (P480, (854, 480), None),
            (SameAsSource, (3840, 2160), None),
        ] {
            assert_eq!(
                scaled(resolution, source.0, source.1),
                expected,
                "{resolution:?} {source:?}"
            );
        }
    }

    #[test]
    fn a_simple_profile_scales_as_the_other_levels_do() {
        let mut video = crate::transcode_profiles::tests::simple_video();
        video.resolution = TranscodeResolution::P720;
        let mut simple = profile(video, crate::transcode_profiles::tests::simple_audio());
        simple.level = Some(crate::transcode_profiles::TranscodeLevel::Simple);
        let plan = compose(
            &simple,
            &source(vec![
                sized(video_stream(Some(10)), 1920, 1080),
                audio_stream(Some("en")),
            ]),
            &[],
        )
        .unwrap();
        assert_eq!(
            plan.video.unwrap().scale,
            Some(PlannedScale {
                width: 1280,
                height: 720
            })
        );
    }

    #[test]
    fn a_scaled_pass_resizes_after_the_trim_and_before_the_format_conversion() {
        let plan = planned_with(
            hevc_at(TranscodeResolution::P1080),
            sized(video_stream(Some(10)), 3840, 2160),
        )
        .unwrap();
        let video = plan.video.as_ref().unwrap();
        // Rates are judged by the picture the encoder is given.
        assert_eq!(video.source_pixels, Some(1920 * 1080));
        let mut pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(pass.fields_used().contains(&fields::SCALE));
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some("scale=w=1920:h=1080:flags=lanczos,format=pix_fmts=yuv420p|yuv420p10le")
        );
        // A resumed pass scales the same, after its trim.
        pass.resume = Some(PassResume {
            seek_cs: 30_000,
            first_segment: 2,
            trim_us: Some(300_150_674),
        });
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some(
                "trim=start=300.150674,scale=w=1920:h=1080:flags=lanczos,format=pix_fmts=yuv420p|yuv420p10le"
            )
        );
        // A hardware encoder is given the picture scaled in memory, before
        // its upload.
        let pass = resolve(&plan, Some(PlannedEncoder::HevcVaapi));
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some("scale=w=1920:h=1080:flags=lanczos,format=pix_fmts=nv12|p010le,hwupload")
        );
    }

    #[test]
    fn a_picture_within_the_resolution_is_not_scaled() {
        let plan = planned_with(
            hevc_at(TranscodeResolution::P2160),
            sized(video_stream(Some(10)), 1920, 1080),
        )
        .unwrap();
        assert_eq!(plan.video.as_ref().unwrap().scale, None);
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(!pass.fields_used().contains(&fields::SCALE));
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some("format=pix_fmts=yuv420p|yuv420p10le")
        );
    }

    #[test]
    fn an_odd_picture_scaled_to_an_even_size_is_not_cropped() {
        let odd = sized(video_stream(Some(10)), 1921, 1081);
        let plan = planned_with(hevc_at(TranscodeResolution::P1080), odd.clone()).unwrap();
        assert!(!plan.video.as_ref().unwrap().odd_size);
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(!pass.video.as_ref().unwrap().crop_even);
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some("scale=w=1920:h=1080:flags=lanczos,format=pix_fmts=yuv420p|yuv420p10le")
        );
        // At its own size it is cropped, as before.
        let plan = planned_with(hevc_at(TranscodeResolution::SameAsSource), odd).unwrap();
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert_eq!(
            filter_chain(&pass).as_deref(),
            Some(
                "crop=w=floor(iw/2)*2:h=floor(ih/2)*2:x=0:y=0,format=pix_fmts=yuv420p|yuv420p10le"
            )
        );
    }

    #[test]
    fn only_a_worker_that_reads_the_scale_runs_a_scaled_plan() {
        let plan = planned_with(
            hevc_at(TranscodeResolution::P720),
            sized(video_stream(Some(10)), 1920, 1080),
        )
        .unwrap();
        assert!(CapabilityKey::of(&plan).video.unwrap().scales);
        let mut older = check_in_offering(&["libx265"], &[]);
        older.pass_fields = fields::ALL
            .iter()
            .filter(|field| **field != fields::SCALE)
            .map(|field| field.to_string())
            .collect();
        assert_eq!(choose_encoder(&plan, &older, None), None);
        let mut newer = older.clone();
        newer.pass_fields = fields::ALL.iter().map(|field| field.to_string()).collect();
        assert_eq!(
            choose_encoder(&plan, &newer, None),
            Some(Some(PlannedEncoder::X265))
        );
        // The same worker runs a plan that does not scale.
        let plain = planned_with(
            hevc_at(TranscodeResolution::P1080),
            sized(video_stream(Some(10)), 1920, 1080),
        )
        .unwrap();
        assert_eq!(
            choose_encoder(&plain, &older, None),
            Some(Some(PlannedEncoder::X265))
        );
    }

    #[test]
    fn a_picture_whose_size_was_not_read_is_not_scaled_to_a_set_size() {
        let mut unread = video_stream(Some(10));
        unread.height = None;
        assert_eq!(
            refused_setting(
                planned_with(hevc_at(TranscodeResolution::P1080), unread.clone()).unwrap_err()
            ),
            (
                Some(refusal::JobReason::SettingUnsupported.code()),
                vec![text_fact(refusal::SETTING_FACT, "video.resolution")]
            )
        );
        // "Same as source" needs no size.
        assert!(planned_with(hevc_at(TranscodeResolution::SameAsSource), unread).is_ok());
    }

    #[test]
    fn a_scaled_dolby_vision_picture_keeps_its_hdr10_base_layer_only() {
        let uhd = |dovi| sized(mastered(dolby_vision_stream(16, Some(dovi))), 3840, 2160);
        for hdr in [TranscodeHdr::Keep, TranscodeHdr::Automatic] {
            let mut video = av1_video();
            video.hdr = hdr;
            video.resolution = TranscodeResolution::P1080;
            let plan = planned_with(video.clone(), uhd((8, 1))).unwrap();
            let planned = plan.video.as_ref().unwrap();
            assert!(!planned.dolby_vision, "{hdr:?}");
            assert_eq!(planned.dolby_vision_hrd, None);
            // As "Keep HDR, drop Dolby Vision" plans it: the colour and HDR10
            // metadata stay.
            let mut dropped = video.clone();
            dropped.hdr = TranscodeHdr::KeepDropDolbyVision;
            let on_purpose = planned_with(dropped, uhd((8, 1))).unwrap();
            assert_eq!(planned, on_purpose.video.as_ref().unwrap(), "{hdr:?}");
            assert!(planned.hdr.is_some());
            let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
            assert!(!pass.fields_used().contains(&fields::DOLBY_VISION));
            // Profile 5 has no base layer to keep.
            assert_eq!(
                refused_setting(planned_with(video.clone(), uhd((5, 0))).unwrap_err()),
                (
                    Some(refusal::JobReason::SettingUnsupported.code()),
                    vec![text_fact(refusal::SETTING_FACT, "video.resolution")]
                ),
                "{hdr:?}"
            );
        }
        // Not scaled, it keeps Dolby Vision.
        let mut video = av1_video();
        video.resolution = TranscodeResolution::P2160;
        assert!(
            planned_with(video, uhd((8, 1)))
                .unwrap()
                .video
                .unwrap()
                .dolby_vision
        );
        // Dropped on purpose and scaled, profile 5 is refused by the HDR
        // setting, as before.
        let mut video = av1_video();
        video.hdr = TranscodeHdr::KeepDropDolbyVision;
        video.resolution = TranscodeResolution::P1080;
        assert_eq!(
            refused_setting(planned_with(video, uhd((5, 0))).unwrap_err()).1,
            vec![text_fact(refusal::SETTING_FACT, "video.hdr")]
        );
    }

    #[test]
    fn a_disc_profile_that_scales_below_2160p_loses_dolby_vision() {
        use super::super::disc::dolby_vision_lost_by;
        let audio = crate::transcode_profiles::tests::simple_audio();
        let at = |resolution, hdr| {
            let mut video = av1_video();
            video.resolution = resolution;
            video.hdr = hdr;
            dolby_vision_lost_by(&profile(video, audio.clone()))
        };
        for resolution in [
            TranscodeResolution::P1080,
            TranscodeResolution::P720,
            TranscodeResolution::P480,
        ] {
            assert!(at(resolution, TranscodeHdr::Keep), "{resolution:?}");
            assert!(at(resolution, TranscodeHdr::Automatic), "{resolution:?}");
            assert!(
                !at(resolution, TranscodeHdr::KeepDropDolbyVision),
                "{resolution:?}"
            );
        }
        assert!(!at(TranscodeResolution::P2160, TranscodeHdr::Keep));
        assert!(!at(TranscodeResolution::SameAsSource, TranscodeHdr::Keep));
    }

    /// A Dolby Vision stream with the mastering display its HDR10 base
    /// layer states.
    fn mastered(mut stream: StreamDetail) -> StreamDetail {
        stream.metadata.color.mastering_display = Some(scryer_media_types::MasteringDisplay {
            red_x: Some(0.708),
            red_y: Some(0.292),
            green_x: Some(0.17),
            green_y: Some(0.797),
            blue_x: Some(0.131),
            blue_y: Some(0.046),
            white_x: Some(0.3127),
            white_y: Some(0.329),
            min_luminance: Some(0.0001),
            max_luminance: Some(1000.0),
        });
        stream
    }

    /// A profile 5 stream: an IPT base layer whose colour is unspecified.
    fn ipt_stream() -> StreamDetail {
        let mut stream = dolby_vision_stream(16, Some((5, 0)));
        stream.metadata.color.primaries = Some(2);
        stream.metadata.color.transfer = Some(2);
        stream.metadata.color.matrix = Some(2);
        stream.metadata.color.full_range = Some(true);
        stream.metadata.hdr.hdr10 = Some(false);
        stream
    }

    #[test]
    fn a_dolby_vision_source_is_encoded_to_hevc_by_x265_over_the_dolby_vision_hrd() {
        let mut check_in = check_in_offering(&["libx265"], &["hevc_nvenc"]);
        check_in.pass_fields = fields::ALL.iter().map(|field| field.to_string()).collect();
        let mut listed = depths(&[("libx265", &[8, 10]), ("hevc_nvenc", &[8, 10])]);
        listed.dolby_vision.insert(encoder_named("libx265"));
        listed.dolby_vision.insert(encoder_named("hevc_nvenc"));
        // 8.1, profile 7 over its HDR10 base layer, 8.4 over HLG and 8.2
        // over SDR become profile 8; profile 5 stays profile 5.
        for (stream, profile, dual) in [
            (mastered(dolby_vision_stream(16, Some((8, 1)))), 8, false),
            (mastered(dolby_vision_stream(16, Some((7, 6)))), 8, true),
            (dolby_vision_stream(18, Some((8, 4))), 8, false),
            (ipt_stream(), 5, false),
        ] {
            let plan = planned_with(hevc_video(), stream)
                .unwrap_or_else(|error| panic!("{profile}: {error}"));
            let video = plan.video.as_ref().unwrap();
            assert!(video.dolby_vision);
            assert_eq!(video.dolby_vision_profile(), Some(profile));
            assert_eq!(video.dolby_vision_dual_layer, dual);
            assert_eq!(FixNeeds::of(&plan).dolby_vision_dual_layer, dual);
            // The encoder is left open: x265 writes it, NVENC does not.
            assert_eq!(
                choose_encoder(&plan, &check_in, Some(&listed)),
                Some(Some(PlannedEncoder::X265))
            );
            let pass = resolve(&plan, Some(PlannedEncoder::X265));
            let pass_video = pass.video.as_ref().unwrap();
            assert!(pass_video.dolby_vision);
            // 1920x1080 with no frame rate read, taken as 60: Dolby Vision
            // level 5, under HEVC level 5 high tier.
            assert_eq!(
                pass_video.rate_cap,
                Some(PlannedRateCap {
                    max_kbps: 70_000,
                    buffer_kbits: Some(100_000),
                })
            );
            assert!(pass.fields_used().contains(&fields::DOLBY_VISION));
            if profile == 5 {
                // Nothing relabels the IPT base layer as HDR10.
                assert_eq!((pass_video.colour, pass_video.hdr), (None, None));
                assert!(!video.container_colour);
            } else {
                assert!(pass_video.colour.is_some());
            }
        }
        let plan = planned_with(
            hevc_video(),
            mastered(dolby_vision_stream(16, Some((8, 1)))),
        )
        .unwrap();
        assert!(
            resolve(&plan, Some(PlannedEncoder::X265))
                .video
                .unwrap()
                .hdr
                .and_then(|hdr| hdr.mastering)
                .is_some(),
            "8.1 states its HDR10 base layer's mastering display"
        );
        // Without x265 it waits; a pinned hardware encoder is refused.
        let nvenc_only = check_in_offering(&[], &["hevc_nvenc"]);
        assert_eq!(choose_encoder(&plan, &nvenc_only, Some(&listed)), None);
        // An AV1 encode keeps profile 10.
        let plan =
            planned_with(av1_video(), mastered(dolby_vision_stream(16, Some((8, 1))))).unwrap();
        assert_eq!(
            plan.video.as_ref().unwrap().dolby_vision_profile(),
            Some(10)
        );
        assert_eq!(plan.video.as_ref().unwrap().dolby_vision_hrd, None);
    }

    #[test]
    fn dolby_vision_hevc_cannot_write_is_refused_with_a_code() {
        let refused = |video, stream| refused_setting(planned_with(video, stream).unwrap_err()).0;
        // The probe need not have read the mastering display that ffmpeg
        // hands x265 from the first frame, so 8.1 is planned without one.
        assert!(planned_with(hevc_video(), dolby_vision_stream(16, Some((8, 1)))).is_ok());
        // HDR10 tags on a profile 5 stream would make ffmpeg write 8.1.
        assert_eq!(
            refused(hevc_video(), dolby_vision_stream(16, Some((5, 0)))),
            Some(refusal::JobReason::DolbyVisionSourceUnsupported.code())
        );
        // AV1 has no profile 5.
        assert_eq!(
            refused(av1_video(), ipt_stream()),
            Some(refusal::JobReason::DolbyVisionSourceUnsupported.code())
        );
        // IPT colour itself is profile 5.
        let mut ipt = ipt_stream();
        ipt.metadata.color.matrix = Some(15);
        ipt.metadata.color.transfer = Some(16);
        let plan = planned_with(hevc_video(), ipt).unwrap();
        assert_eq!(plan.video.unwrap().dolby_vision_profile(), Some(5));
    }

    #[test]
    fn the_dolby_vision_hrd_is_the_levels_high_tier() {
        let hrd = |w, h, fps| {
            let cap = dolby_vision_hrd(w, h, fps);
            (cap.max_kbps, cap.buffer_kbits.unwrap())
        };
        // Level 6 at 130 Mbit/s; x265 signals HEVC 5.1 high tier.
        assert_eq!(hrd(3840, 2160, 24_000.0 / 1001.0), (130_000, 160_000));
        assert_eq!(hrd(3840, 2160, 60.0), (130_000, 160_000));
        // Level 10, HEVC 5.2.
        assert_eq!(hrd(3840, 2160, 120.0), (240_000, 240_000));
        // Level 3 at 70 Mbit/s; HEVC 5 high tier holds it.
        assert_eq!(hrd(1920, 1080, 24.0), (70_000, 100_000));
        // Level 1, HEVC 4.1 high tier.
        assert_eq!(hrd(1280, 720, 24.0), (50_000, 50_000));
        // Past every level: the last.
        assert_eq!(hrd(7680, 4320, 240.0), (800_000, 800_000));
    }

    #[test]
    fn the_profiles_own_cap_wins_within_the_dolby_vision_hrd() {
        let capped = |cap| {
            let mut plan = planned_with(
                hevc_video(),
                mastered(dolby_vision_stream(16, Some((8, 1)))),
            )
            .unwrap();
            plan.video.as_mut().unwrap().rate_cap = cap;
            resolve(&plan, Some(PlannedEncoder::X265))
                .video
                .unwrap()
                .rate_cap
        };
        let cap = |max_kbps, buffer_kbits| {
            Some(PlannedRateCap {
                max_kbps,
                buffer_kbits,
            })
        };
        assert_eq!(capped(cap(20_000, None)), cap(20_000, Some(100_000)));
        assert_eq!(capped(cap(20_000, Some(30_000))), cap(20_000, Some(30_000)));
        assert_eq!(
            capped(cap(200_000, Some(400_000))),
            cap(70_000, Some(100_000))
        );
    }

    /// The Smaller file preset and scales 1 to 4 put libaom before SVT-AV1
    /// for a software AV1 encode; every other quality keeps SVT-AV1 first.
    /// It is an order: where libaom cannot run the plan, SVT-AV1 still does.
    #[test]
    fn the_smaller_file_preset_prefers_libaom_for_software_av1() {
        let both = check_in_offering(
            &["libsvtav1", "libaom-av1", "libx265"],
            &["hevc_videotoolbox"],
        );
        let svt_only = check_in_offering(&["libsvtav1", "libx265"], &[]);
        let plan_of = |format, hardware, quality: Option<TranscodeQualityPreset>| {
            let mut video = crate::transcode_profiles::tests::simple_video();
            video.format = format;
            video.hardware = hardware;
            video.quality_preset = quality;
            if quality.is_none() {
                video.quality_scale = Some(4);
            }
            planned_with(video, video_stream(Some(10))).unwrap()
        };
        let av1 = |quality| {
            plan_of(
                TranscodeVideoFormat::Av1,
                TranscodeHardware::CpuOnly,
                quality,
            )
        };
        let chosen = |plan: &TranscodePlan, check_in: &WorkerCheckIn| {
            choose_encoder(plan, check_in, None).flatten()
        };
        let small = Some(TranscodeQualityPreset::SmallFile);
        assert_eq!(chosen(&av1(small), &both), Some(PlannedEncoder::Aom));
        for other in [
            Some(TranscodeQualityPreset::Balanced),
            Some(TranscodeQualityPreset::High),
        ] {
            assert_eq!(
                chosen(&av1(other), &both),
                Some(PlannedEncoder::SvtAv1),
                "{other:?}"
            );
        }
        // The low end of the scale means a small file too.
        let scaled = |value| {
            let mut plan = av1(None);
            plan.video.as_mut().unwrap().quality = PlannedQuality::Scale { value };
            plan
        };
        for value in 1..=10 {
            let first = if value <= 4 {
                PlannedEncoder::Aom
            } else {
                PlannedEncoder::SvtAv1
            };
            assert_eq!(chosen(&scaled(value), &both), Some(first), "{value}");
            assert_eq!(
                chosen(&scaled(value), &svt_only),
                Some(PlannedEncoder::SvtAv1),
                "{value}"
            );
        }
        // Both run Smaller file at CRF 33.
        let crf = |plan: &TranscodePlan, encoder| resolve(plan, Some(encoder)).video.unwrap().rate;
        for encoder in [PlannedEncoder::Aom, PlannedEncoder::SvtAv1] {
            assert_eq!(
                crf(&av1(small), encoder),
                PassRate::Crf { value: 33 },
                "{encoder:?}"
            );
        }
        let mut typed = av1(small);
        typed.video.as_mut().unwrap().quality = PlannedQuality::Factor { value: 30 };
        assert_eq!(chosen(&typed, &both), Some(PlannedEncoder::SvtAv1));
        // Where libaom is ruled out or missing, SVT-AV1 runs it.
        let mut grain = av1(small);
        grain.video.as_mut().unwrap().film_grain = Some(8);
        assert_eq!(chosen(&grain, &both), Some(PlannedEncoder::SvtAv1));
        assert_eq!(chosen(&av1(small), &svt_only), Some(PlannedEncoder::SvtAv1));
        let mut dolby = av1(small);
        dolby.video.as_mut().unwrap().dolby_vision = true;
        let mut listed = depths(&[("libsvtav1", &[8, 10]), ("libaom-av1", &[8, 10])]);
        listed.dolby_vision.insert(encoder_named("libsvtav1"));
        assert_eq!(
            choose_encoder(&dolby, &both, Some(&listed)).flatten(),
            Some(PlannedEncoder::SvtAv1)
        );
        listed.dolby_vision.insert(encoder_named("libaom-av1"));
        assert_eq!(
            choose_encoder(&dolby, &both, Some(&listed)).flatten(),
            Some(PlannedEncoder::Aom)
        );
        // An encoder the profile names wins.
        let mut pinned = av1(small);
        pinned.video.as_mut().unwrap().pinned_encoder = Some(PlannedEncoder::SvtAv1);
        assert_eq!(chosen(&pinned, &both), Some(PlannedEncoder::SvtAv1));
        // HEVC is unchanged, and a hardware-first profile keeps its order.
        let hevc = plan_of(
            TranscodeVideoFormat::Hevc,
            TranscodeHardware::CpuOnly,
            small,
        );
        assert_eq!(chosen(&hevc, &both), Some(PlannedEncoder::X265));
        let gpu = plan_of(
            TranscodeVideoFormat::Hevc,
            TranscodeHardware::PreferGpu,
            small,
        );
        assert_eq!(chosen(&gpu, &both), Some(PlannedEncoder::HevcVideotoolbox));
        // Plans that differ only in the preset run on different encoders,
        // so they do not share a capability key.
        assert_ne!(
            CapabilityKey::of(&av1(small)),
            CapabilityKey::of(&av1(Some(TranscodeQualityPreset::Balanced)))
        );
        assert_ne!(CapabilityKey::of(&scaled(4)), CapabilityKey::of(&scaled(5)));
        assert_eq!(
            CapabilityKey::of(&scaled(1)),
            CapabilityKey::of(&av1(small))
        );
    }

    /// libaom's default speed is cpu-used 4 at Slow, 5 at Normal and 6 at
    /// Fast, in the pass and in the run's record. The Smaller file preset,
    /// whose profiles offer no effort, is at 5. A preset the profile gives
    /// is used as given.
    #[test]
    fn libaom_runs_cpu_used_four_to_six_by_effort_and_five_at_smaller_file() {
        use crate::transcoding::record::{
            EncoderInput, PresetSource, RecordExecutor, ToolIdentity, TranscodeRecord,
        };
        let both = check_in_offering(&["libsvtav1", "libaom-av1"], &[]);
        let mut video = crate::transcode_profiles::tests::simple_video();
        video.format = TranscodeVideoFormat::Av1;
        video.hardware = TranscodeHardware::CpuOnly;
        video.quality_preset = Some(TranscodeQualityPreset::SmallFile);
        let base = planned_with(video, video_stream(Some(10))).unwrap();
        let smaller = PlannedQuality::Preset {
            preset: TranscodeQualityPreset::SmallFile,
        };
        let run = |quality, effort, preset: Option<PassPreset>| {
            let mut plan = base.clone();
            let video = plan.video.as_mut().unwrap();
            video.quality = quality;
            video.effort = effort;
            video.preset = preset;
            let encoder = choose_encoder(&plan, &both, None).flatten();
            assert_eq!(encoder, Some(PlannedEncoder::Aom), "{effort:?}");
            let pass = resolve(&plan, encoder);
            let record = TranscodeRecord::of_run(
                &plan,
                1,
                &pass,
                EncoderInput::run_by_scryer(&pass),
                ToolIdentity::of(RecordExecutor::ScryerFfmpeg, encoder, None),
            );
            let video = pass.video.unwrap();
            assert_eq!(record.choices.encoder, Some(PlannedEncoder::Aom));
            assert_eq!(record.choices.preset, video.preset);
            assert_eq!(record.choices.rate, Some(video.rate));
            (video.preset, video.rate, record.choices.preset_source)
        };
        let small = PassRate::Crf { value: 33 };
        for (effort, cpu_used) in [
            (TranscodeEffort::Slow, 4),
            (TranscodeEffort::Normal, 5),
            (TranscodeEffort::Fast, 6),
        ] {
            assert_eq!(
                run(PlannedQuality::Scale { value: 4 }, effort, None),
                (
                    Some(PassPreset::Aom { cpu_used }),
                    small,
                    Some(PresetSource::EffortDefault)
                ),
                "{effort:?}"
            );
        }
        // A simple profile is at Slow without having chosen it.
        assert_eq!(base.video.as_ref().unwrap().effort, TranscodeEffort::Slow);
        assert_eq!(
            run(smaller, TranscodeEffort::Slow, None).0,
            Some(PassPreset::Aom { cpu_used: 5 })
        );
        let given = Some(PassPreset::Aom { cpu_used: 2 });
        assert_eq!(
            run(smaller, TranscodeEffort::Normal, given),
            (given, small, Some(PresetSource::Profile))
        );
    }

    #[test]
    fn dolby_vision_runs_only_on_an_encoder_whose_ffmpeg_lists_it() {
        let plan = planned_with(av1_video(), dolby_vision_stream(16, Some((8, 1)))).unwrap();
        let mut check_in = check_in_offering(&["libsvtav1", "libaom-av1"], &["av1_nvenc"]);
        check_in.pass_fields = fields::ALL.iter().map(|field| field.to_string()).collect();
        let mut listed = depths(&[
            ("libsvtav1", &[8, 10]),
            ("libaom-av1", &[8, 10]),
            ("av1_nvenc", &[8, 10]),
        ]);
        // Nothing lists the option: nothing runs it.
        assert_eq!(choose_encoder(&plan, &check_in, Some(&listed)), None);
        // A hardware encoder that lists it is still not one that writes it.
        listed.dolby_vision.insert(encoder_named("av1_nvenc"));
        assert_eq!(choose_encoder(&plan, &check_in, Some(&listed)), None);
        listed.dolby_vision.insert(encoder_named("libaom-av1"));
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&listed)),
            Some(Some(PlannedEncoder::Aom))
        );
        listed.dolby_vision.insert(encoder_named("libsvtav1"));
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&listed)),
            Some(Some(PlannedEncoder::SvtAv1))
        );
        // A worker that does not read the field cannot run it.
        check_in
            .pass_fields
            .retain(|field| field != fields::DOLBY_VISION);
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(!pass.read_by(&check_in));
    }

    #[test]
    fn a_source_with_attachments_plans_to_carry_them() {
        let attachment = scryer_media_types::Attachment {
            id: "1".into(),
            name: Some("synthetic.ttf".into()),
            media_type: Some("font/ttf".into()),
            size_bytes: 512,
            data_offset: None,
        };
        let mut with_audio = source_with_languages(&[None]);
        with_audio.attachments = vec![attachment.clone()];
        let profile = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let plan = compose(&profile, &with_audio, &[]).unwrap();
        assert_eq!(plan.attachments, 1);
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(pass.attachments);
        assert_eq!(pass.video.as_ref().and_then(|video| video.stream), Some(0));
        use scryer_transcode_command::fields;
        assert!(pass.fields_used().contains(&fields::ATTACHMENTS));
        let older = WorkerCheckIn::default();
        assert!(!pass.read_by(&older));
        let newer = WorkerCheckIn {
            pass_fields: fields::ALL.iter().map(|field| field.to_string()).collect(),
            ..WorkerCheckIn::default()
        };
        assert!(pass.read_by(&newer));

        assert_eq!(plan.side_attachments(), 1);
        assert!(!plan.join_reads_source_metadata());

        // With no track beside the video there is no side stream: the join
        // reads a Matroska source's own header for them instead.
        let mut video_only = source(vec![video_stream(Some(10))]);
        video_only.attachments = vec![attachment];
        let mut no_audio = profile.clone();
        no_audio.audio = None;
        let plan = compose(&no_audio, &video_only, &[]).unwrap();
        assert_eq!(plan.attachments, 1);
        assert_eq!(plan.side_attachments(), 0);
        assert!(plan.join_reads_source_metadata());
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(!pass.attachments);
        assert!(pass.tracks.is_empty());

        // Any other container has no header the join reads: refused.
        video_only.container_format = Some("avi".into());
        let error = compose(&no_audio, &video_only, &[]).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(refusal::JobReason::AttachmentsWithoutSideTrack.code())
        );
    }

    #[test]
    fn cover_art_known_only_as_a_stream_is_left_out_with_a_notice() {
        let mut cover = video_stream(Some(8));
        cover.codec = Some("mjpeg".into());
        cover.metadata.disposition.attached_picture = Some(true);
        let mut with_cover = source(vec![video_stream(Some(10)), audio_stream(None), cover]);
        with_cover.attachments = vec![scryer_media_types::Attachment {
            id: "1".into(),
            name: Some("cover.jpg".into()),
            media_type: Some("image/jpeg".into()),
            size_bytes: 512,
            data_offset: None,
        }];
        let mut plan = compose(
            &profile(
                intermediate_video(),
                crate::transcode_profiles::tests::simple_audio(),
            ),
            &with_cover,
            &[],
        )
        .unwrap();
        assert_eq!(plan.video.as_ref().map(|video| video.stream), Some(0));
        assert!(
            plan.tracks.iter().all(|track| track.stream() != 2),
            "{:?}",
            plan.tracks
        );
        assert_eq!(
            plan.notices,
            vec![
                PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried)
                    .with(notice::STREAM_FACT, "2")
            ]
        );
        // The picture stream would come out beside the counted cover, so no
        // run carries covers, and the stream's note stays.
        assert!(!plan.covers_convertible);
        let fork = executor(Some(2), true);
        note_encoder(&mut plan, Some(PlannedEncoder::SvtAv1), Some(&fork));
        assert!(!plan.carry_covers);
        assert_eq!(plan.side_attachments(), 0);
        assert_eq!(
            plan.notices,
            vec![
                PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried)
                    .with(notice::STREAM_FACT, "2"),
                PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried),
            ]
        );
    }

    fn audio_track(language: &str, channels: i32) -> StreamDetail {
        let mut stream = audio_stream(Some(language));
        stream.codec = Some("ac3".into());
        stream.channels = Some(channels);
        stream
    }

    fn stereo_plan(audio: Vec<StreamDetail>) -> Vec<PlannedTrack> {
        stereo_plan_from(audio, None)
    }

    /// The plan for a file with `audio`, made from a file with
    /// `produced_from` when that is known.
    fn stereo_plan_from(
        audio: Vec<StreamDetail>,
        produced_from: Option<Vec<StreamDetail>>,
    ) -> Vec<PlannedTrack> {
        let mut settings = crate::transcode_profiles::tests::simple_audio();
        settings.action = TranscodeAudioAction::AddStereoTrack;
        let with_video = |audio: Vec<StreamDetail>| {
            let mut streams = vec![video_stream(Some(10))];
            streams.extend(audio);
            source(streams)
        };
        let produced_from = produced_from.map(with_video);
        compose_from(
            &profile(intermediate_video(), settings),
            &with_video(audio),
            produced_from.as_ref(),
            &[],
        )
        .unwrap()
        .tracks
    }

    fn stereo_added(tracks: &[PlannedTrack]) -> Vec<(u32, u8)> {
        tracks
            .iter()
            .filter_map(|track| match track {
                PlannedTrack::Opus {
                    stream, channels, ..
                } => Some((*stream, *channels)),
                PlannedTrack::Copy { .. } | PlannedTrack::Audio { .. } => None,
            })
            .collect()
    }

    #[test]
    fn a_stereo_track_is_added_only_when_it_adds_something() {
        // A surround main track with no stereo beside it gets one.
        assert_eq!(
            stereo_added(&stereo_plan(vec![audio_track("eng", 6)])),
            vec![(1, 2)]
        );
        // A stereo or mono track in that language already serves.
        assert!(
            stereo_added(&stereo_plan(vec![
                audio_track("eng", 6),
                audio_track("eng", 2)
            ]))
            .is_empty()
        );
        assert!(
            stereo_added(&stereo_plan(vec![
                audio_track("eng", 6),
                audio_track("eng", 1)
            ]))
            .is_empty()
        );
        // One in another language does not.
        assert_eq!(
            stereo_added(&stereo_plan(vec![
                audio_track("eng", 6),
                audio_track("fre", 2)
            ])),
            vec![(1, 2)]
        );
        // A mono or stereo main track has nothing to fold down.
        assert!(stereo_added(&stereo_plan(vec![audio_track("eng", 1)])).is_empty());
        assert!(stereo_added(&stereo_plan(vec![audio_track("eng", 2)])).is_empty());
    }

    #[test]
    fn a_stereo_track_is_never_made_from_commentary_or_description_when_another_exists() {
        let mut commentary = audio_track("eng", 6);
        commentary.metadata.disposition.commentary = Some(true);
        commentary.metadata.disposition.default = Some(true);
        let mut described = audio_track("eng", 6);
        described.metadata.disposition.visual_impaired = Some(true);
        assert_eq!(
            stereo_added(&stereo_plan(vec![
                commentary.clone(),
                described.clone(),
                audio_track("eng", 6),
            ])),
            vec![(3, 2)]
        );
        // A stereo commentary track does not stand in for the main one.
        let mut stereo_commentary = audio_track("eng", 2);
        stereo_commentary.metadata.disposition.commentary = Some(true);
        assert_eq!(
            stereo_added(&stereo_plan(vec![audio_track("eng", 6), stereo_commentary])),
            vec![(1, 2)]
        );
    }

    #[test]
    fn lossy_object_audio_is_copied_with_a_notice_when_every_track_is_converted() {
        let planned = |object: Option<scryer_media_types::ObjectAudio>,
                       profile_text: Option<&str>| {
            let mut settings = crate::transcode_profiles::tests::simple_audio();
            settings.action = TranscodeAudioAction::ConvertEveryTrack;
            let mut track = audio_stream(Some("eng"));
            track.codec = Some("eac3".into());
            track.channels = Some(6);
            track.metadata.object_audio = object;
            track.metadata.profile = profile_text.map(String::from);
            let plan = compose(
                &profile(intermediate_video(), settings),
                &source(vec![video_stream(Some(10)), track]),
                &[],
            )
            .unwrap();
            // The audio track; the video is not one of the plan's tracks.
            let copied = matches!(plan.tracks[..], [PlannedTrack::Copy { .. }]);
            let notices = plan
                .notices
                .into_iter()
                .filter(|n| n.code.known() == Some(notice::PlanNoticeCode::ObjectAudioCopied))
                .collect::<Vec<_>>();
            (copied, notices)
        };
        let (copied, notices) = planned(Some(scryer_media_types::ObjectAudio::DolbyAtmos), None);
        assert!(copied);
        assert_eq!(
            notices,
            vec![
                PlanNotice::new(notice::PlanNoticeCode::ObjectAudioCopied)
                    .with(notice::STREAM_FACT, "1")
                    .with(notice::OBJECT_AUDIO_FACT, "dolby_atmos")
            ]
        );
        // Plain E-AC-3 is converted; a profile's words alone decide nothing.
        for text in [None, Some("Dolby Digital Plus + Dolby Atmos")] {
            assert_eq!(planned(None, text), (false, vec![]), "{text:?}");
        }
        // The typed value only counts for the codec that carries it lossily.
        assert_eq!(
            lossy_object_audio("truehd", Some(scryer_media_types::ObjectAudio::DolbyAtmos)),
            None
        );
        assert_eq!(
            lossy_object_audio("dts", Some(scryer_media_types::ObjectAudio::DtsX)),
            Some("dts_x")
        );
    }

    fn opus_rates(tracks: &[PlannedTrack]) -> Vec<u32> {
        tracks
            .iter()
            .filter_map(|track| match track {
                PlannedTrack::Opus {
                    bits_per_second, ..
                } => Some(*bits_per_second),
                PlannedTrack::Copy { .. } | PlannedTrack::Audio { .. } => None,
            })
            .collect()
    }

    #[test]
    fn an_opus_track_is_copied_only_when_it_fits_the_channel_choice() {
        // `None` is a copied track, `Some(n)` an Opus encode with n channels.
        let planned = |channels: TranscodeAudioChannels, source_channels: Option<i32>| {
            let mut settings = crate::transcode_profiles::tests::simple_audio();
            settings.action = TranscodeAudioAction::ConvertEveryTrack;
            settings.channels = channels;
            let mut track = audio_stream(Some("eng"));
            track.codec = Some("opus".into());
            track.channels = source_channels;
            compose(
                &profile(intermediate_video(), settings),
                &source(vec![video_stream(Some(10)), track]),
                &[],
            )
            .unwrap()
            .tracks
            .iter()
            .map(|track| match track {
                PlannedTrack::Copy { .. } | PlannedTrack::Audio { .. } => None,
                PlannedTrack::Opus { channels, .. } => Some(*channels),
            })
            .collect::<Vec<_>>()
        };
        use TranscodeAudioChannels::{SameAsSource, Stereo, Surround51};
        for (channels, source, expected) in [
            (Stereo, Some(2), None),
            (Stereo, Some(6), Some(2)),
            (Stereo, Some(8), Some(2)),
            (Surround51, Some(2), None),
            (Surround51, Some(6), None),
            (Surround51, Some(8), Some(6)),
            (SameAsSource, Some(2), None),
            (SameAsSource, Some(6), None),
            (SameAsSource, Some(8), None),
            // An unknown count is copied as it is.
            (Stereo, None, None),
        ] {
            assert_eq!(
                planned(channels, source),
                vec![expected],
                "{channels:?} from {source:?} channels"
            );
        }
    }

    #[test]
    fn opus_never_exceeds_a_lossy_source_tracks_rate() {
        let plan_of = |track: StreamDetail| {
            compose(
                &profile(
                    intermediate_video(),
                    crate::transcode_profiles::tests::simple_audio(),
                ),
                &source(vec![video_stream(Some(10)), track]),
                &[],
            )
            .unwrap()
            .tracks
        };
        let uncapped = opus_rates(&plan_of(audio_track("eng", 2)))[0];
        // A lossy track below the planned rate caps it.
        let mut thin = audio_track("eng", 2);
        thin.metadata.bitrate_bps = Some(96_000);
        assert!(uncapped > 96_000, "{uncapped}");
        assert_eq!(opus_rates(&plan_of(thin)), vec![96_000]);
        // So does an estimated rate.
        let mut estimated = audio_track("eng", 2);
        estimated.metadata.estimated_bitrate_bps = Some(80_000);
        assert_eq!(opus_rates(&plan_of(estimated)), vec![80_000]);
        // A rate above the plan's changes nothing.
        let mut rich = audio_track("eng", 2);
        rich.metadata.bitrate_bps = Some(640_000);
        assert_eq!(opus_rates(&plan_of(rich)), vec![uncapped]);
    }

    #[test]
    fn the_hardware_floor_never_lifts_the_rate_above_the_source() {
        let video = |source_bits_per_second| PlannedVideo {
            stream: 0,
            format: TranscodeVideoFormat::Hevc,
            hardware: TranscodeHardware::GpuOnly,
            pinned_encoder: None,
            quality: PlannedQuality::Preset {
                preset: TranscodeQualityPreset::SmallFile,
            },
            effort: TranscodeEffort::Normal,
            preset: None,
            film_grain: None,
            key_interval: None,
            source_bits_per_second,
            source_pixels: None,
            source_pixels_per_second: None,
            colour: None,
            hdr: None,
            bit_depth: PlannedBitDepth::Source,
            source_bit_depth: None,
            odd_size: false,
            scale: None,
            tonemap: None,
            fields: None,
            rate_cap: None,
            dolby_vision: false,
            dolby_vision_ipt: false,
            dolby_vision_hrd: None,
            dolby_vision_dual_layer: false,
            container_colour: false,
            turn: None,
            expert: None,
        };
        let rate = |source| bitrate_for(&video(source), PlannedEncoder::HevcVaapi, 1);
        // A low-rate source is not given more than it has.
        assert_eq!(rate(Some(300_000)), 300_000);
        // The floor still holds where the share would fall below it: with
        // no picture read, 1080p at 24 frames a second.
        assert_eq!(rate(Some(1_500_000)), 746_496);
        assert_eq!(rate(Some(20_000_000)), 5_000_000);
        assert_eq!(rate(None), 2_000_000);
    }

    #[test]
    fn side_tracks_are_video_then_audio_then_subtitles() {
        let subtitle = StreamDetail {
            kind: StreamKind::Subtitle,
            codec: Some("subrip".into()),
            ..Default::default()
        };
        let mut settings = crate::transcode_profiles::tests::simple_audio();
        settings.action = TranscodeAudioAction::AddStereoTrack;
        let plan = compose(
            &profile(intermediate_video(), settings),
            &source(vec![
                video_stream(Some(10)),
                audio_track("eng", 6),
                subtitle.clone(),
                audio_track("fre", 2),
                subtitle,
            ]),
            &[],
        )
        .unwrap();
        let order: Vec<(u32, bool)> = plan
            .tracks
            .iter()
            .map(|track| (track.stream(), matches!(track, PlannedTrack::Opus { .. })))
            .collect();
        assert_eq!(
            order,
            vec![(1, false), (1, true), (3, false), (2, false), (4, false)]
        );
    }

    #[test]
    fn audio_follows_the_kept_languages_and_the_first_is_the_default() {
        let mut settings = crate::transcode_profiles::tests::simple_audio();
        settings.action = TranscodeAudioAction::AddStereoTrack;
        settings.languages = TranscodeAudioLanguages::OriginalAndUser;
        let mut french = audio_track("fre", 6);
        french.metadata.disposition.default = Some(true);
        let other_video = video_stream(Some(8));
        let plan = compose(
            &profile(intermediate_video(), settings),
            &source(vec![
                video_stream(Some(10)),
                french,
                audio_track("eng", 6),
                other_video,
            ]),
            &["eng".to_string(), "fra".to_string()],
        )
        .unwrap();
        // The other video, then English (kept first), then French with the
        // stereo track made from it, the source's default.
        let order: Vec<(u32, bool, Option<bool>)> = plan
            .tracks
            .iter()
            .map(|track| (track.stream(), track.is_added(), track.default_flag()))
            .collect();
        assert_eq!(
            order,
            vec![
                (3, false, None),
                (2, false, Some(true)),
                (1, false, Some(false)),
                (1, true, None),
            ]
        );
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(
            pass.fields_used()
                .contains(&scryer_transcode_command::fields::DEFAULT)
        );
        let spec = super::super::pass_spec::pass_spec(&pass);
        let defaults: Vec<scryer_transcode_command::DefaultFlag> = spec
            .tracks
            .iter()
            .map(|track| match track {
                scryer_transcode_command::SideTrack::Copy { default, .. }
                | scryer_transcode_command::SideTrack::Opus { default, .. } => *default,
                _ => unreachable!(),
            })
            .collect();
        use scryer_transcode_command::DefaultFlag::{Keep, Off, On};
        assert_eq!(defaults, vec![Keep, On, Off, Off]);

        // Kept in the source's order with its default first, nothing is set.
        let mut settings = crate::transcode_profiles::tests::simple_audio();
        settings.languages = TranscodeAudioLanguages::All;
        let mut english = audio_track("eng", 2);
        english.metadata.disposition.default = Some(true);
        let plan = compose(
            &profile(intermediate_video(), settings),
            &source(vec![video_stream(Some(10)), english, audio_track("fre", 2)]),
            &[],
        )
        .unwrap();
        assert!(
            plan.tracks
                .iter()
                .all(|track| track.default_flag().is_none())
        );
    }

    #[test]
    fn adding_a_stereo_track_again_adds_nothing() {
        let mut main = audio_track("eng", 6);
        main.metadata.disposition.default = Some(true);
        assert_eq!(stereo_added(&stereo_plan(vec![main.clone()])), vec![(1, 2)]);
        // The output: the surround track kept, then its stereo track in the
        // same language, which ffmpeg copies the default flag onto.
        let mut stereo = main.clone();
        stereo.codec = Some("opus".into());
        stereo.channels = Some(2);
        assert!(stereo_added(&stereo_plan(vec![main, stereo])).is_empty());
    }

    #[test]
    fn a_stereo_track_an_earlier_encode_added_is_known_by_provenance() {
        let main = audio_track("eng", 6);
        // The added track as an analysis that left its channel count out
        // reads it: stream facts alone cannot say it is stereo.
        let mut added = audio_track("eng", 2);
        added.codec = Some("opus".into());
        added.channels = None;
        assert_eq!(
            stereo_added(&stereo_plan(vec![main.clone(), added.clone()])),
            vec![(1, 2)],
            "without provenance the track is not known for stereo"
        );
        // Its source had only the surround track: the Opus track is the
        // one an encode added, and no other is added.
        assert!(
            stereo_added(&stereo_plan_from(
                vec![main.clone(), added.clone()],
                Some(vec![main.clone()])
            ))
            .is_empty()
        );
        // An Opus track the source already had was not added by an encode.
        assert_eq!(
            stereo_added(&stereo_plan_from(
                vec![main.clone(), added.clone()],
                Some(vec![main.clone(), added.clone()])
            )),
            vec![(1, 2)]
        );
        // One added in another language says nothing about this one.
        let mut other = added.clone();
        other.language = Some("fre".into());
        assert_eq!(
            stereo_added(&stereo_plan_from(
                vec![main.clone(), other],
                Some(vec![main.clone()])
            )),
            vec![(1, 2)]
        );
        // A track's title plays no part.
        let mut titled = added.clone();
        titled.name = Some("Stereo".into());
        assert_eq!(
            stereo_added(&stereo_plan_from(
                vec![main.clone(), titled],
                Some(vec![main.clone(), added])
            )),
            vec![(1, 2)]
        );
    }

    /// Every setting on the shared list is refused, by its own name, for a
    /// source that needs it: a 2160p HDR10 picture with stereo audio.
    #[test]
    fn every_setting_not_carried_out_is_refused_for_a_source_that_needs_it() {
        let mut needs = dolby_vision_stream(16, None);
        needs.width = Some(3840);
        needs.height = Some(2160);
        let needs = source(vec![needs, audio_stream(None)]);
        for field in not_carried_out::all() {
            let video = intermediate_video();
            let mut audio = crate::transcode_profiles::tests::simple_audio();
            match field {
                "audio.format" => {
                    audio.format = crate::transcode_profiles::TranscodeAudioFormat::Aac
                }
                other => panic!("{other} needs a case here"),
            }
            let error = compose(&profile(video, audio), &needs, &[]).expect_err(field);
            assert_eq!(
                refused_setting(error),
                (
                    Some(refusal::JobReason::SettingUnsupported.code()),
                    vec![text_fact(refusal::SETTING_FACT, field)]
                ),
                "{field}"
            );
        }
    }

    fn subtitle_stream(codec: &str) -> StreamDetail {
        StreamDetail {
            kind: StreamKind::Subtitle,
            codec: Some(codec.into()),
            ..Default::default()
        }
    }

    fn plan_with(streams: Vec<StreamDetail>) -> AppResult<TranscodePlan> {
        compose(
            &profile(
                intermediate_video(),
                crate::transcode_profiles::tests::simple_audio(),
            ),
            &source(streams),
            &[],
        )
    }

    #[test]
    fn subtitles_are_copied_converted_to_srt_or_refused_by_codec() {
        let plan = plan_with(vec![
            video_stream(Some(10)),
            audio_stream(None),
            subtitle_stream("subrip"),
            subtitle_stream("hdmv_pgs_subtitle"),
            subtitle_stream("mov_text"),
        ])
        .unwrap();
        let subtitles: Vec<(u32, PlannedSubtitleAction)> = plan
            .tracks
            .iter()
            .filter_map(|track| match track {
                PlannedTrack::Copy {
                    stream,
                    subtitle: Some(subtitle),
                    ..
                } => Some((*stream, subtitle.action)),
                _ => None,
            })
            .collect();
        assert_eq!(
            subtitles,
            vec![
                (2, PlannedSubtitleAction::Copy),
                (3, PlannedSubtitleAction::Copy),
                (4, PlannedSubtitleAction::Srt),
            ]
        );
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(
            pass.fields_used()
                .contains(&scryer_transcode_command::fields::SUBTITLE)
        );

        for codec in ["ttml", "dvb_teletext", "synthetic_unknown"] {
            let error = plan_with(vec![
                video_stream(Some(10)),
                audio_stream(None),
                subtitle_stream(codec),
            ])
            .unwrap_err();
            let (reason, facts) = refused_setting(error);
            assert_eq!(
                reason,
                Some(refusal::JobReason::SubtitleUnsupported.code()),
                "{codec}"
            );
            assert!(
                facts.iter().any(|fact| fact.starts_with("stream=")),
                "{facts:?}"
            );
            assert!(
                facts.iter().any(|fact| fact.starts_with("codec=")),
                "{facts:?}"
            );
        }
    }

    #[test]
    fn mp4_and_mpegts_streams_are_named_by_their_container_id() {
        let mut streams = vec![video_stream(Some(10)), audio_stream(None)];
        streams[0].metadata.id = Some("1".into());
        streams[1].metadata.id = Some("2".into());
        let mut mp4 = source(streams.clone());
        mp4.container_format = Some("mp4".into());
        let profile = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let plan = compose(&profile, &mp4, &[]).unwrap();
        assert_eq!(plan.stream_ids, BTreeMap::from([(0, 1), (1, 2)]));
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(
            pass.fields_used()
                .contains(&scryer_transcode_command::fields::STREAM_ID)
        );

        // MPEG-TS also widens the probe.
        let mut ts = source(streams.clone());
        ts.container_format = Some("mpegts".into());
        let plan = compose(&profile, &ts, &[]).unwrap();
        let used = resolve(&plan, Some(PlannedEncoder::SvtAv1)).fields_used();
        assert!(used.contains(&scryer_transcode_command::fields::PROBE));

        // Matroska stays positional, and so does a source missing an id.
        let plan = compose(&profile, &source(streams.clone()), &[]).unwrap();
        assert!(plan.stream_ids.is_empty());
        let mut partial = streams;
        partial[1].metadata.id = None;
        let mut mp4 = source(partial);
        mp4.container_format = Some("mp4".into());
        assert!(compose(&profile, &mp4, &[]).unwrap().stream_ids.is_empty());
    }

    #[test]
    fn only_the_added_stereo_track_is_marked_added() {
        let tracks = stereo_plan(vec![audio_track("eng", 6)]);
        let added: Vec<(u32, bool)> = tracks
            .iter()
            .filter_map(|track| match track {
                PlannedTrack::Opus { stream, added, .. } => Some((*stream, *added)),
                PlannedTrack::Copy { .. } | PlannedTrack::Audio { .. } => None,
            })
            .collect();
        assert_eq!(added, vec![(1, true)]);
    }

    #[test]
    fn x265_crops_an_odd_sized_picture_for_a_worker_that_reads_the_crop() {
        use scryer_transcode_command::fields;
        let mut odd = video_stream(Some(10));
        odd.width = Some(1919);
        let mut hevc = intermediate_video();
        hevc.format = TranscodeVideoFormat::Hevc;
        hevc.hardware = TranscodeHardware::CpuOnly;
        let audio = crate::transcode_profiles::tests::simple_audio();
        let plan = compose(
            &profile(hevc.clone(), audio.clone()),
            &source(vec![odd.clone(), audio_stream(None)]),
            &[],
        )
        .unwrap();
        assert!(plan.video.as_ref().unwrap().odd_size);
        // A worker that does not read the crop field is not given x265.
        let older = check_in_offering(&["libx265"], &[]);
        assert_eq!(choose_encoder(&plan, &older, None), None);
        let mut newer = older.clone();
        newer.pass_fields = fields::ALL.iter().map(|field| field.to_string()).collect();
        assert_eq!(
            choose_encoder(&plan, &newer, None),
            Some(Some(PlannedEncoder::X265))
        );
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(pass.video.as_ref().unwrap().crop_even);
        assert!(pass.fields_used().contains(&fields::CROP_EVEN));
        assert!(!pass.read_by(&older));
        let spec = super::super::pass_spec::pass_spec(&pass);
        spec.validate().expect("the spec is valid");
        assert!(spec.video.as_ref().unwrap().crop_even);

        // An even picture is never cropped.
        let plan = compose(
            &profile(intermediate_video(), audio),
            &source(vec![video_stream(Some(10)), audio_stream(None)]),
            &[],
        )
        .unwrap();
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(!pass.video.as_ref().unwrap().crop_even);
        assert!(!pass.fields_used().contains(&fields::CROP_EVEN));
    }

    #[test]
    fn only_an_encoder_that_keeps_the_rate_cap_is_chosen() {
        use scryer_transcode_command::fields;
        let audio = crate::transcode_profiles::tests::simple_audio();
        let plan_for = |format, buffer_kbits| {
            let mut video = intermediate_video();
            video.format = format;
            video.hardware = TranscodeHardware::PreferGpu;
            let mut plan = compose(
                &profile(video, audio.clone()),
                &source(vec![video_stream(Some(10)), audio_stream(None)]),
                &[],
            )
            .unwrap();
            plan.video.as_mut().unwrap().rate_cap = Some(PlannedRateCap {
                max_kbps: 8_000,
                buffer_kbits,
            });
            plan
        };
        // VAAPI cannot keep a cap: the software encoder runs it.
        let hevc = plan_for(TranscodeVideoFormat::Hevc, None);
        let offered = check_in_offering(&["libx265"], &["hevc_vaapi"]);
        assert_eq!(
            choose_encoder(&hevc, &offered, None),
            Some(Some(PlannedEncoder::X265))
        );
        assert_eq!(
            choose_encoder(&hevc, &check_in_offering(&[], &["hevc_vaapi"]), None),
            None
        );
        // x265 keeps it only over a buffer: twice the cap unless one is set.
        let pass = resolve(&hevc, Some(PlannedEncoder::X265));
        let cap = pass.video.as_ref().unwrap().rate_cap;
        assert_eq!(
            cap,
            Some(PlannedRateCap {
                max_kbps: 8_000,
                buffer_kbits: Some(16_000),
            })
        );
        assert!(pass.fields_used().contains(&fields::RATE_CAP));
        let spec = super::super::pass_spec::pass_spec(&pass);
        spec.validate().expect("the spec is valid");
        assert_eq!(
            spec.video.unwrap().cap,
            Some(scryer_transcode_command::RateCap {
                max_kbps: 8_000,
                buffer_kbits: Some(16_000),
            })
        );
        // NVENC keeps the operator's own buffer.
        let buffered = plan_for(TranscodeVideoFormat::Hevc, Some(12_000));
        let offered = check_in_offering(&["libx265"], &["hevc_nvenc"]);
        let encoder = choose_encoder(&buffered, &offered, None).unwrap();
        assert_eq!(encoder, Some(PlannedEncoder::HevcNvenc));
        let pass = resolve(&buffered, encoder);
        assert_eq!(
            pass.video.unwrap().rate_cap.unwrap().buffer_kbits,
            Some(12_000)
        );

        // SVT-AV1 caps without a buffer, and takes no buffer of the encoder's.
        let av1 = plan_for(TranscodeVideoFormat::Av1, None);
        let offered = check_in_offering(&["libsvtav1"], &["av1_vaapi"]);
        let encoder = choose_encoder(&av1, &offered, None).unwrap();
        assert_eq!(encoder, Some(PlannedEncoder::SvtAv1));
        let spec = super::super::pass_spec::pass_spec(&resolve(&av1, encoder));
        spec.validate().expect("the spec is valid");
        assert_eq!(
            spec.video.unwrap().cap,
            Some(scryer_transcode_command::RateCap {
                max_kbps: 8_000,
                buffer_kbits: None,
            })
        );
    }

    #[test]
    fn a_png_cover_is_left_out_with_a_notice() {
        let mut cover = video_stream(Some(8));
        cover.codec = Some("png".into());
        cover.metadata.disposition.attached_picture = Some(true);
        let plan = plan_with(vec![video_stream(Some(10)), audio_stream(None), cover]).unwrap();
        assert!(plan.tracks.iter().all(|track| track.stream() != 2));
        assert_eq!(
            plan.notices,
            vec![
                PlanNotice::new(notice::PlanNoticeCode::CoverNotCarried)
                    .with(notice::STREAM_FACT, "2")
            ]
        );
    }

    #[test]
    fn a_hardware_encoders_proven_depths_outrank_its_listed_ones() {
        let video = planned_depth(
            Some(8),
            None,
            TranscodeBitDepth::Ten,
            TranscodeHardware::GpuOnly,
        )
        .unwrap();
        let plan = TranscodePlan {
            remux: None,
            source_timing: None,
            scan_pending: None,
            analysis_revision: scryer_media_types::ANALYSIS_REVISION,
            profile: super::tests_snapshot(),
            source_format: PlannedSourceFormat::Matroska,
            video: Some(video),
            tracks: Vec::new(),
            attachments: 0,
            covers: 0,
            covers_convertible: false,
            carry_covers: false,
            videotoolbox_hdr: false,
            variance_boost: false,
            hardware_quality: false,
            scryer_ffmpeg: false,
            content: None,
            stream_ids: BTreeMap::new(),
            notices: Vec::new(),
            duration_us: None,
            audio_arguments: Vec::new(),
            keep_languages: Vec::new(),
        };
        let listed_ten = depths(&[("av1_vaapi", &[8, 10])]);
        let listed_eight = depths(&[("av1_vaapi", &[8])]);
        let mut check_in = check_in_offering(&["av1_vaapi"], &["av1_vaapi"]);
        // Listed depths stand for a worker that proves none.
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&listed_ten)),
            Some(Some(PlannedEncoder::Av1Vaapi))
        );
        // A probe that wrote only 8 bits overrules a listed 10.
        check_in.proven_depths = Some(BTreeMap::from([("av1_vaapi".into(), vec![8])]));
        assert_eq!(choose_encoder(&plan, &check_in, Some(&listed_ten)), None);
        // A probe that wrote 10 bits qualifies an encoder that lists only 8.
        check_in.proven_depths = Some(BTreeMap::from([("av1_vaapi".into(), vec![8, 10])]));
        assert_eq!(
            choose_encoder(&plan, &check_in, Some(&listed_eight)),
            Some(Some(PlannedEncoder::Av1Vaapi))
        );
    }

    #[test]
    fn an_encode_of_pictures_not_known_progressive_treats_their_fields() {
        let encode = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let scan = |pictures, progressive, interlaced| {
            let mut scan = scryer_media_types::PictureScan::default();
            scan.pictures = pictures;
            scan.progressive = progressive;
            scan.interlaced = interlaced;
            scan
        };
        let with =
            |codec: &str, order: Option<&str>, read: Option<scryer_media_types::PictureScan>| {
                let mut picture = video_stream(Some(10));
                picture.codec = Some(codec.into());
                picture.metadata.field_order = order.map(str::to_string);
                picture.metadata.picture_scan = read;
                let mut source = source(vec![picture, audio_stream(None)]);
                source.duration_seconds = Some(1331.5);
                source
            };
        let measure = Some(PlannedFields::sampled(1_331_500_000));
        let planned = |source: &AnalysisDetails| {
            let plan = compose(&encode, source, &[]).expect("planned");
            assert!(
                plan.notices.iter().all(
                    |notice| notice.code.known() != Some(notice::PlanNoticeCode::ScanUndecided)
                ),
                "{:?}",
                plan.notices
            );
            plan.video.expect("encoded").fields
        };

        // Pictures read or declared progressive are taken as they are.
        assert_eq!(
            planned(&with("h264", Some("interlaced"), Some(scan(16, 16, 0)))),
            None
        );
        assert_eq!(planned(&with("vc1", Some("progressive"), None)), None);
        for codec in ["av1", "vp8", "vp9"] {
            assert_eq!(planned(&with(codec, None, None)), None, "{codec}");
        }
        // Anything else is sampled and treated: interlaced pictures, a few
        // of them, pictures left open, a declared interlaced order with no
        // pictures read (whatever the codec), and no order at all.
        for source in [
            with("h264", Some("top_first"), Some(scan(16, 4, 12))),
            with("mpeg2video", Some("interlaced"), Some(scan(4, 2, 2))),
            with("h264", Some("interlaced"), Some(scan(16, 15, 1))),
            with("h264", Some("interlaced"), Some(scan(16, 0, 0))),
            with("vc1", Some("bottom_first"), None),
            with("h264", Some("interlaced"), None),
            with("mpeg2video", None, None),
        ] {
            assert_eq!(planned(&source), measure);
        }

        // A treated plan needs a worker whose ffmpeg lists the filters, and
        // its pass carries the treatment.
        let plan = compose(&encode, &with("mpeg2video", Some("top_first"), None), &[]).unwrap();
        assert!(CapabilityKey::of(&plan).video.unwrap().fields);
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert_eq!(pass.video.as_ref().unwrap().fields, measure);
        assert_eq!(
            super::super::pass_spec::pass_spec(&pass)
                .video
                .unwrap()
                .fields,
            Some(scryer_transcode_command::Fields::Measure {
                duration_us: 1_331_500_000,
                film_rate: false,
            })
        );

        // An Expert encode's arguments own the picture: it is not treated,
        // and interlaced pictures are refused as before.
        let refused = expert_plan(
            "-c:v libsvtav1 -crf 28",
            "-c:a copy",
            &with("h264", Some("top_first"), Some(scan(16, 4, 12))),
        )
        .expect_err("refused");
        assert_eq!(
            refused.validation_reason(),
            Some(refusal::JobReason::SourceInterlaced.code())
        );
    }

    /// What the first pass's samples found is kept on the plan, and the
    /// job's later passes repeat its treatment instead of sampling again.
    #[test]
    fn a_found_treatment_is_carried_into_later_passes() {
        use crate::transcoding::record::FieldsOutcome;
        use scryer_transcode_command::Fields;

        let encode = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let mut source = source(vec![video_stream(Some(10)), audio_stream(None)]);
        source.streams[0].codec = Some("mpeg2video".into());
        source.streams[0].metadata.field_order = Some("top_first".into());
        source.duration_seconds = Some(1331.5);
        let plan = compose(&encode, &source, &[]).expect("planned");
        let spec_fields = |plan: &TranscodePlan| {
            let pass = resolve(plan, Some(PlannedEncoder::SvtAv1));
            let used = pass.fields_used().contains(&fields::FIELDS);
            let needs = plan
                .video
                .as_ref()
                .map(|video| EncoderNeeds::of(video).fields);
            (
                super::super::pass_spec::pass_spec(&pass)
                    .video
                    .and_then(|video| video.fields),
                used,
                needs,
            )
        };
        assert_eq!(
            spec_fields(&plan),
            (
                Some(Fields::Measure {
                    duration_us: 1_331_500_000,
                    film_rate: false,
                }),
                true,
                Some(true)
            )
        );

        let found = |class, treatment| FoundFields {
            class,
            treatment,
            film_rate: None,
        };
        let telecine = found(
            FieldsOutcome::HardTelecine,
            FieldTreatment::InverseTelecine {
                first_frame_us: 66_733,
            },
        );
        for (kept, spec) in [
            (
                telecine,
                (
                    Some(Fields::InverseTelecine {
                        first_frame_us: 66_733,
                    }),
                    true,
                    Some(true),
                ),
            ),
            (
                found(FieldsOutcome::Mixed, FieldTreatment::Deinterlace),
                (Some(Fields::Deinterlace), true, Some(true)),
            ),
            // Whole frames: later passes neither sample nor need the
            // filters.
            (
                found(FieldsOutcome::Progressive, FieldTreatment::None),
                (None, false, Some(false)),
            ),
        ] {
            let mut plan = plan.clone();
            let fields = plan.video.as_mut().and_then(|video| video.fields.as_mut());
            assert!(fields.unwrap().keep_found(kept), "{kept:?}");
            assert_eq!(spec_fields(&plan), spec, "{kept:?}");
            // The plan stores the treatment by name.
            let stored: TranscodePlan =
                serde_json::from_value(serde_json::to_value(&plan).unwrap()).unwrap();
            assert_eq!(stored, plan);
        }

        // The first found is kept; an unknown one is never kept, and one
        // kept from a newer worker gives way.
        let mut fields = PlannedFields::sampled(1);
        let unknown = found(FieldsOutcome::Unknown, FieldTreatment::Unknown);
        assert!(!fields.keep_found(unknown));
        assert!(fields.keep_found(telecine));
        assert!(!fields.keep_found(found(
            FieldsOutcome::Interlaced,
            FieldTreatment::Deinterlace
        )));
        assert_eq!(fields.found, Some(telecine));
        fields.found = Some(unknown);
        assert!(fields.treats());
        assert_eq!(
            super::super::pass_spec::field_treatment(fields),
            Some(Fields::Measure {
                duration_us: 1,
                film_rate: false,
            })
        );
        assert!(fields.keep_found(telecine));
    }

    /// Whole-frame MPEG-2 at 30000/1001 may be flagged film: only a worker
    /// that gives film its rate, on Scryer's ffmpeg, samples it; any other
    /// runs the plan as it is. What was found is repeated, and film's rate
    /// needs a worker that knows it.
    #[test]
    fn whole_frame_ntsc_mpeg2_is_sampled_for_film_rate_where_a_worker_can() {
        use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
        use scryer_transcode_command::Fields;

        let encode = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let planned = |codec: &str, fps: f64, scan: Option<(u32, u32)>| {
            let mut source = source(vec![video_stream(Some(8)), audio_stream(None)]);
            source.streams[0].codec = Some(codec.into());
            source.streams[0].metadata.nominal_frame_rate_fps = Some(fps);
            source.streams[0].metadata.picture_scan = scan.map(|(pictures, progressive)| {
                let mut scan = scryer_media_types::PictureScan::default();
                scan.pictures = pictures;
                scan.progressive = progressive;
                scan.interlaced = pictures - progressive;
                scan
            });
            source.duration_seconds = Some(1331.5);
            compose(&encode, &source, &[]).expect("planned")
        };
        let ntsc = 30_000.0 / 1_001.0;
        let fields_of = |plan: &TranscodePlan| plan.video.as_ref().and_then(|video| video.fields);
        let asked = PlannedFields {
            film_only: true,
            ..PlannedFields::sampled(1_331_500_000)
        };
        for scan in [None, Some((16, 16))] {
            assert_eq!(fields_of(&planned("mpeg2video", ntsc, scan)), Some(asked));
        }
        assert_eq!(fields_of(&planned("mpeg2video", 25.0, None)), None);
        assert_eq!(fields_of(&planned("mpeg2video", 30.0, None)), None);
        assert_eq!(fields_of(&planned("h264", ntsc, None)), None);

        let plan = planned("mpeg2video", ntsc, Some((16, 16)));
        assert!(!EncoderNeeds::of(plan.video.as_ref().unwrap()).fields);
        let encoder = Some(PlannedEncoder::SvtAv1);
        let able = executor(Some(7), true);
        let mut unaware = able.clone();
        unaware
            .pass_fields
            .retain(|field| field != fields::FILM_RATE);
        let spec = |plan: &TranscodePlan, check_in: &WorkerCheckIn| {
            let pass = resolve_on(plan, encoder, check_in);
            let mut noted = plan.clone();
            note_encoder(&mut noted, encoder, Some(check_in));
            assert_eq!(
                resolve(&noted, encoder).video.unwrap().fields,
                pass.video.as_ref().unwrap().fields,
                "the run is given what it was chosen by"
            );
            (
                super::super::pass_spec::pass_spec(&pass)
                    .video
                    .and_then(|video| video.fields),
                pass.read_by(check_in),
            )
        };
        let measure = Some(Fields::Measure {
            duration_us: 1_331_500_000,
            film_rate: true,
        });
        assert_eq!(spec(&plan, &able), (measure, true));
        for other in [&unaware, &executor(Some(6), true), &executor(None, true)] {
            assert_eq!(spec(&plan, other), (None, true));
        }
        // A run on a worker that cannot follows one on a worker that can.
        let mut moved = plan.clone();
        note_encoder(&mut moved, encoder, Some(&able));
        assert!(fields_of(&moved).unwrap().film_rate_open());
        assert!(!EncoderNeeds::of(moved.video.as_ref().unwrap()).fields);
        assert_eq!(spec(&moved, &unaware), (None, true));

        // An interlaced source is sampled either way, and asked for film's
        // rate only where the worker knows it.
        let interlaced = planned("mpeg2video", ntsc, Some((16, 4)));
        assert_eq!(spec(&interlaced, &able), (measure, true));
        assert_eq!(
            spec(&interlaced, &unaware),
            (
                Some(Fields::Measure {
                    duration_us: 1_331_500_000,
                    film_rate: false,
                }),
                true
            )
        );
        // A comparison does not ask, and does not sample whole frames.
        assert_eq!(fields_of(&moved).unwrap().for_comparison(), None);
        assert_eq!(
            fields_of(&interlaced).unwrap().for_comparison(),
            Some(PlannedFields::sampled(1_331_500_000))
        );

        // Found: repeated by name on every later pass.
        let mut found = moved.clone();
        assert!(
            found
                .video
                .as_mut()
                .and_then(|video| video.fields.as_mut())
                .unwrap()
                .keep_found(FoundFields {
                    class: FieldsOutcome::SoftTelecine,
                    treatment: FieldTreatment::FilmRate {
                        first_frame_us: 66_733,
                    },
                    film_rate: Some(FilmRateOutcome::Applied),
                })
        );
        assert!(EncoderNeeds::of(found.video.as_ref().unwrap()).fields);
        let repeated = Some(Fields::FilmRate {
            first_frame_us: 66_733,
        });
        assert_eq!(spec(&found, &able), (repeated, true));
        assert_eq!(spec(&found, &unaware), (repeated, false));
        let stored = serde_json::to_value(&found).unwrap();
        assert_eq!(
            stored["video"]["fields"]["found"],
            serde_json::json!({
                "class": "soft_telecine",
                "treatment": {"kind": "film_rate", "first_frame_us": 66_733},
                "film_rate": {"kind": "applied"},
            })
        );
        assert_eq!(
            serde_json::from_value::<TranscodePlan>(stored).unwrap(),
            found
        );
    }

    /// Without a duration to place the samples by, an encode keeps the
    /// rules of an encode that does not treat fields.
    #[test]
    fn an_encode_of_interlaced_pictures_is_refused_and_one_left_open_noted() {
        let encode = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        let scan = |pictures, progressive, interlaced| {
            let mut scan = scryer_media_types::PictureScan::default();
            scan.pictures = pictures;
            scan.progressive = progressive;
            scan.interlaced = interlaced;
            scan
        };
        let with =
            |codec: &str, order: Option<&str>, read: Option<scryer_media_types::PictureScan>| {
                let mut picture = video_stream(Some(10));
                picture.codec = Some(codec.into());
                picture.metadata.field_order = order.map(str::to_string);
                picture.metadata.picture_scan = read;
                source(vec![picture, audio_stream(None)])
            };
        let scan_notices = |source: &AnalysisDetails| {
            let plan = compose(&encode, source, &[]).expect("planned");
            plan.notices
                .into_iter()
                .filter(|notice| notice.code.known() == Some(notice::PlanNoticeCode::ScanUndecided))
                .map(|notice| {
                    notice
                        .facts
                        .iter()
                        .map(|fact| {
                            format!("{}={}", fact.key, fact.value.clone().unwrap_or_default())
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        let refused = |source: &AnalysisDetails| {
            refused_setting(compose(&encode, source, &[]).expect_err("refused"))
        };

        // Every picture read progressive, whatever the sequence declares.
        let progressive = with("h264", Some("interlaced"), Some(scan(16, 16, 0)));
        assert!(scan_notices(&progressive).is_empty());
        // Mostly interlaced pictures are refused, with the counts.
        let combed = with("h264", Some("top_first"), Some(scan(16, 4, 12)));
        assert_eq!(
            refused(&combed),
            (
                Some(refusal::JobReason::SourceInterlaced.code()),
                vec![
                    text_fact(refusal::STREAM_FACT, "0"),
                    text_fact(refusal::FIELD_ORDER_FACT, "top_first"),
                    text_fact(refusal::PICTURES_FACT, "16"),
                    text_fact(refusal::INTERLACED_PICTURES_FACT, "12"),
                ]
            )
        );
        let even = with("mpeg2video", Some("interlaced"), Some(scan(4, 2, 2)));
        assert_eq!(
            refused(&even).0,
            Some(refusal::JobReason::SourceInterlaced.code())
        );
        // A stray interlaced picture, or pictures the bitstream leaves open,
        // go ahead with a notice.
        let stray = with("h264", Some("interlaced"), Some(scan(16, 15, 1)));
        assert_eq!(
            scan_notices(&stray),
            vec![vec![
                "stream=0".to_string(),
                "pictures=16".into(),
                "progressivePictures=15".into(),
                "interlacedPictures=1".into(),
            ]]
        );
        let open = with("h264", Some("interlaced"), Some(scan(16, 0, 0)));
        assert_eq!(scan_notices(&open).len(), 1);

        // Without pictures read: a declared progressive order goes ahead, a
        // declared interlaced one is refused (as unknown for a codec whose
        // pictures the analysis reads), and none at all is noted.
        assert!(scan_notices(&with("vc1", Some("progressive"), None)).is_empty());
        assert_eq!(
            refused(&with("vc1", Some("bottom_first"), None)),
            (
                Some(refusal::JobReason::SourceInterlaced.code()),
                vec![
                    text_fact(refusal::STREAM_FACT, "0"),
                    text_fact(refusal::FIELD_ORDER_FACT, "bottom_first"),
                ]
            )
        );
        assert_eq!(
            refused(&with("h264", Some("interlaced"), None)),
            (
                Some(refusal::JobReason::SourceScanUnknown.code()),
                vec![
                    text_fact(refusal::STREAM_FACT, "0"),
                    text_fact(refusal::CODEC_FACT, "h264"),
                ]
            )
        );
        assert_eq!(
            scan_notices(&with("vc1", None, None)),
            vec![vec!["stream=0".to_string()]]
        );
        // These codecs code progressive frames only.
        for codec in ["av1", "vp8", "vp9"] {
            assert!(scan_notices(&with(codec, None, None)).is_empty(), "{codec}");
        }
        // Copying the video copies its fields as they are.
        let mut copy = encode.clone();
        copy.video = None;
        assert!(compose(&copy, &combed, &[]).is_ok());
        assert!(compose(&copy, &with("h264", Some("interlaced"), None), &[]).is_ok());
    }

    #[test]
    fn an_encode_notes_what_it_drops_from_the_source() {
        let mut picture = video_stream(Some(10));
        picture.metadata.id = Some("0".into());
        picture.metadata.hdr.hdr10plus = Some(true);
        picture.metadata.hdr.pq = Some(true);
        picture.metadata.hdr.hdr10 = Some(true);
        picture.metadata.color.transfer = Some(16);
        picture.metadata.chroma_subsampling = Some(scryer_media_types::ChromaSubsampling::Yuv422);
        let mut with_captions = source(vec![picture, audio_stream(None)]);
        with_captions.caption_services = vec![scryer_media_types::CaptionService {
            stream_id: "0".into(),
            standard: "CEA-608".into(),
            service_number: Some(1),
            language: None,
        }];
        let plan = compose(
            &profile(
                intermediate_video(),
                crate::transcode_profiles::tests::simple_audio(),
            ),
            &with_captions,
            &[],
        )
        .unwrap();
        let codes: Vec<&str> = plan.notices.iter().map(|n| n.code.code()).collect();
        assert_eq!(
            codes,
            vec![
                notice::PlanNoticeCode::LosesHdr10Plus.code(),
                notice::PlanNoticeCode::LosesEmbeddedCaptions.code(),
                notice::PlanNoticeCode::HdrColourIncomplete.code(),
                notice::PlanNoticeCode::ChromaSubsampledTo420.code(),
            ]
        );
        assert_eq!(plan.notices[3].facts[0].value.as_deref(), Some("4:2:2"));
        // Held to 4:2:0 on every encoder: a stated 10 bits, not the source's.
        assert_eq!(plan.video.as_ref().unwrap().bit_depth, PlannedBitDepth::Ten);
        assert_eq!(plan.notices[1].facts[0].values, vec!["CEA-608".to_string()]);
        assert_eq!(
            plan.notices[2].facts[0].values,
            vec!["primaries".to_string(), "matrix".to_string()]
        );

        // Copying the video keeps all of it: nothing is noted.
        let mut copy = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        copy.video = None;
        assert!(
            compose(&copy, &with_captions, &[])
                .unwrap()
                .notices
                .is_empty()
        );
    }

    #[test]
    fn a_run_on_an_encoder_given_no_hdr_metadata_is_noted() {
        let mut picture = video_stream(Some(10));
        picture.metadata.hdr.pq = Some(true);
        picture.metadata.hdr.hdr10 = Some(true);
        picture.metadata.color.primaries = Some(9);
        picture.metadata.color.transfer = Some(16);
        picture.metadata.color.matrix = Some(9);
        picture.metadata.color.content_light = Some(scryer_media_types::ContentLight {
            max_cll: Some(1000),
            max_fall: Some(400),
        });
        let mut plan = plan_with(vec![picture, audio_stream(None)]).unwrap();
        assert!(
            plan.video.as_ref().unwrap().hdr.is_some(),
            "{:?}",
            plan.video
        );
        note_encoder(&mut plan, Some(PlannedEncoder::Av1Nvenc), None);
        assert_eq!(
            plan.notices,
            vec![
                PlanNotice::new(notice::PlanNoticeCode::HdrMasteringNotWritten)
                    .with(notice::ENCODER_FACT, "av1_nvenc")
            ]
        );
        // The next run on a software encoder carries it, and the note goes.
        note_encoder(&mut plan, Some(PlannedEncoder::SvtAv1), None);
        assert!(plan.notices.is_empty());
    }

    /// A check-in whose ffmpeg is at `fork_level` and that reads every
    /// pass field, or only those before `covers` and `videotoolbox_hdr`.
    fn executor(fork_level: Option<u32>, reads_new_fields: bool) -> WorkerCheckIn {
        use scryer_transcode_command::fields;
        let mut check_in = check_in_offering(&["libsvtav1", "libx265"], &["hevc_videotoolbox"]);
        check_in.ffmpeg.fork_level = fork_level;
        check_in.pass_fields = fields::ALL
            .iter()
            .filter(|field| {
                reads_new_fields || ![fields::COVERS, fields::VIDEOTOOLBOX_HDR].contains(field)
            })
            .map(|field| field.to_string())
            .collect();
        check_in
    }

    #[test]
    fn videotoolbox_writes_hdr_metadata_on_scryers_ffmpeg_only() {
        use scryer_transcode_command::fields;
        let mut picture = video_stream(Some(10));
        picture.metadata.hdr.pq = Some(true);
        picture.metadata.hdr.hdr10 = Some(true);
        picture.metadata.color.primaries = Some(9);
        picture.metadata.color.transfer = Some(16);
        picture.metadata.color.matrix = Some(9);
        picture.metadata.color.content_light = Some(scryer_media_types::ContentLight {
            max_cll: Some(1000),
            max_fall: Some(400),
        });
        let mut plan = plan_with(vec![picture, audio_stream(None)]).unwrap();
        let hdr = plan.video.as_ref().unwrap().hdr;
        assert!(hdr.is_some());
        let vt = Some(PlannedEncoder::HevcVideotoolbox);
        let not_written = vec![
            PlanNotice::new(notice::PlanNoticeCode::HdrMasteringNotWritten)
                .with(notice::ENCODER_FACT, "hevc_videotoolbox"),
        ];

        // A stock build, fix level 1, and a fork-2 worker that does not read
        // the field: no metadata, the notice, and a pass the worker reads.
        for check_in in [
            executor(None, true),
            executor(Some(1), true),
            executor(Some(2), false),
        ] {
            note_encoder(&mut plan, vt, Some(&check_in));
            assert!(!plan.videotoolbox_hdr);
            assert_eq!(plan.notices, not_written, "{:?}", check_in.ffmpeg);
            let pass = resolve(&plan, vt);
            assert_eq!(pass.video.as_ref().unwrap().hdr, None);
            assert!(!pass.fields_used().contains(&fields::VIDEOTOOLBOX_HDR));
            assert!(pass.read_by(&check_in));
            assert_eq!(resolve_on(&plan, vt, &check_in), pass);
        }

        // Fix level 2 with the field read: the metadata, and no notice.
        let fork = executor(Some(2), true);
        note_encoder(&mut plan, vt, Some(&fork));
        assert!(plan.videotoolbox_hdr);
        assert!(plan.notices.is_empty(), "{:?}", plan.notices);
        let pass = resolve(&plan, vt);
        assert_eq!(pass.video.as_ref().unwrap().hdr, hdr);
        assert!(pass.fields_used().contains(&fields::VIDEOTOOLBOX_HDR));
        assert!(pass.read_by(&fork));
        let spec = super::super::pass_spec::pass_spec(&pass);
        assert!(spec.validate().is_ok());
        assert!(spec.video.unwrap().hdr.is_some());

        // A later run back on a stock build drops it again.
        note_encoder(&mut plan, vt, Some(&executor(None, true)));
        assert!(!plan.videotoolbox_hdr);
        assert_eq!(plan.notices, not_written);

        // Other hardware encoders are unchanged on the fork.
        note_encoder(&mut plan, Some(PlannedEncoder::HevcNvenc), Some(&fork));
        assert_eq!(
            resolve(&plan, Some(PlannedEncoder::HevcNvenc))
                .video
                .unwrap()
                .hdr,
            None
        );
        assert_eq!(
            plan.notices[0].code.code(),
            notice::PlanNoticeCode::HdrMasteringNotWritten.code()
        );
    }

    fn attachment(
        id: &str,
        name: Option<&str>,
        media_type: Option<&str>,
    ) -> scryer_media_types::Attachment {
        scryer_media_types::Attachment {
            id: id.into(),
            name: name.map(str::to_string),
            media_type: media_type.map(str::to_string),
            size_bytes: 512,
            data_offset: None,
        }
    }

    #[test]
    fn covers_are_the_attachments_ffmpeg_reads_as_pictures() {
        use PlannedSourceFormat::*;
        let mp4 = |types: &[Option<&str>]| {
            let attachments: Vec<_> = types
                .iter()
                .enumerate()
                .map(|(at, media_type)| attachment(&at.to_string(), None, *media_type))
                .collect();
            source_covers(Mov, &attachments)
        };
        let covers = |count, convertible| SourceCovers { count, convertible };
        // Every MP4 attachment is a cover; JPEG and PNG convert, BMP and an
        // unknown type do not.
        assert_eq!(mp4(&[]), covers(0, false));
        assert_eq!(mp4(&[Some("image/jpeg")]), covers(1, true));
        assert_eq!(
            mp4(&[Some("image/jpeg"), Some("image/png")]),
            covers(2, true)
        );
        assert_eq!(
            mp4(&[Some("image/jpeg"), Some("image/bmp")]),
            covers(2, false)
        );
        assert_eq!(mp4(&[None]), covers(1, false));

        // Matroska: a media type starting with one of the four picture
        // types, case as written, is a cover; everything else stays an
        // attachment.
        let mkv = source_covers(
            Matroska,
            &[
                attachment("1", Some("cover.jpg"), Some("image/jpeg")),
                attachment("2", Some("cover.png"), Some("image/png")),
                attachment("3", Some("small_cover.gif"), Some("image/gif")),
                attachment("4", Some("cover.tif"), Some("image/tiff")),
                attachment("5", Some("cover.jpg"), Some("image/jpeg; charset=binary")),
                attachment("6", Some("font.ttf"), Some("application/x-truetype-font")),
                attachment("7", Some("cover.bmp"), Some("image/bmp")),
                attachment("8", Some("cover.webp"), Some("image/webp")),
                attachment("9", Some("COVER.JPG"), Some("IMAGE/JPEG")),
                attachment("10", Some("unknown"), None),
            ],
        );
        assert_eq!(mkv, covers(5, true));
        assert_eq!(
            source_covers(
                Matroska,
                &[attachment("1", Some("font.ttf"), Some("font/ttf"))]
            ),
            covers(0, false)
        );
        // Other containers have none the plan counts.
        assert_eq!(
            source_covers(Avi, &[attachment("1", None, Some("image/jpeg"))]),
            covers(0, false)
        );
    }

    /// A plan with an audio track for a source in `container` with
    /// `attachments`.
    fn plan_with_attachments(
        container: &str,
        attachments: Vec<scryer_media_types::Attachment>,
        audio: bool,
    ) -> TranscodePlan {
        let mut streams = vec![video_stream(Some(10))];
        if audio {
            streams.push(audio_stream(None));
        }
        let mut file = source(streams);
        file.container_format = Some(container.into());
        file.attachments = attachments;
        let mut profile = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        if !audio {
            profile.audio = None;
        }
        compose(&profile, &file, &[]).unwrap()
    }

    /// What one run on `check_in` expects and is given: the side stream's
    /// attachment count, the pass's `attachments` and `covers`, and whether
    /// the job notes uncarried covers.
    fn run_on(plan: &mut TranscodePlan, check_in: &WorkerCheckIn) -> (u32, bool, bool, bool) {
        let encoder = choose_encoder(plan, check_in, None).expect("the worker runs the plan");
        // A worker is never left out for the covers it cannot carry.
        let offered = resolve_on(plan, encoder, check_in);
        assert!(offered.read_by(check_in), "{:?}", check_in.ffmpeg);
        note_encoder(plan, encoder, Some(check_in));
        let pass = resolve(plan, encoder);
        assert_eq!(pass, offered, "the run is given what it was offered for");
        let noted = plan.notices.iter().any(|held| {
            held.code.known() == Some(notice::PlanNoticeCode::CoverNotCarried)
                && held.facts.is_empty()
        });
        let command = super::super::pass_spec::pass_spec(&pass);
        assert!(command.validate().is_ok());
        assert_eq!(command.covers, pass.covers);
        (
            plan.side_attachments(),
            pass.attachments,
            pass.covers,
            noted,
        )
    }

    #[test]
    fn covers_are_carried_only_on_scryers_ffmpeg_at_fix_level_two() {
        use scryer_transcode_command::fields;
        let stock = executor(None, true);
        let fork_one = executor(Some(1), true);
        let fork_two = executor(Some(2), true);
        let fork_two_older_worker = executor(Some(2), false);

        // MP4 with a JPEG and a PNG cover and an audio track: no other
        // attachment, so only the covers travel.
        let mut plan = plan_with_attachments(
            "mp4",
            vec![
                attachment("0", None, Some("image/jpeg")),
                attachment("1", None, Some("image/png")),
            ],
            true,
        );
        assert_eq!(
            (plan.attachments, plan.covers, plan.covers_convertible),
            (2, 2, true)
        );
        assert_eq!(run_on(&mut plan, &stock), (0, false, false, true));
        assert_eq!(run_on(&mut plan, &fork_one), (0, false, false, true));
        assert_eq!(
            run_on(&mut plan, &fork_two_older_worker),
            (0, false, false, true)
        );
        assert_eq!(run_on(&mut plan, &fork_two), (2, false, true, false));
        let encoder = choose_encoder(&plan, &fork_two, None).unwrap();
        assert!(
            resolve(&plan, encoder)
                .fields_used()
                .contains(&fields::COVERS)
        );
        // Back on a stock build the next run leaves them out again.
        assert_eq!(run_on(&mut plan, &stock), (0, false, false, true));
        assert_eq!(
            plan.notices
                .iter()
                .filter(|held| held.code.known() == Some(notice::PlanNoticeCode::CoverNotCarried))
                .count(),
            1,
            "one note per run, not one per run so far"
        );

        // A BMP beside a JPEG: Scryer's build would write the BMP as a
        // video track, so none is carried anywhere.
        let mut mixed = plan_with_attachments(
            "mp4",
            vec![
                attachment("0", None, Some("image/jpeg")),
                attachment("1", None, Some("image/bmp")),
            ],
            true,
        );
        assert_eq!((mixed.covers, mixed.covers_convertible), (2, false));
        assert_eq!(run_on(&mut mixed, &fork_two), (0, false, false, true));

        // Matroska with a font and a cover: the font always travels, the
        // cover only on fix level 2.
        let mut mkv = plan_with_attachments(
            "matroska",
            vec![
                attachment(
                    "1",
                    Some("synthetic.ttf"),
                    Some("application/x-truetype-font"),
                ),
                attachment("2", Some("cover.jpg"), Some("image/jpeg")),
            ],
            true,
        );
        assert_eq!((mkv.attachments, mkv.covers), (2, 1));
        assert_eq!(run_on(&mut mkv, &stock), (1, true, false, true));
        assert_eq!(run_on(&mut mkv, &fork_one), (1, true, false, true));
        assert_eq!(
            run_on(&mut mkv, &fork_two_older_worker),
            (1, true, false, true)
        );
        assert_eq!(run_on(&mut mkv, &fork_two), (2, true, true, false));

        // Matroska with no side track: the join copies the source's
        // attachments, covers included, on any build.
        let mut joined = plan_with_attachments(
            "matroska",
            vec![
                attachment(
                    "1",
                    Some("synthetic.ttf"),
                    Some("application/x-truetype-font"),
                ),
                attachment("2", Some("cover.jpg"), Some("image/jpeg")),
            ],
            false,
        );
        assert!(joined.join_reads_source_metadata());
        for check_in in [&stock, &fork_two] {
            assert_eq!(run_on(&mut joined, check_in), (0, false, false, false));
        }

        // MP4 with covers and no side track: nothing carries them, and the
        // job is not refused for them.
        let mut bare = plan_with_attachments(
            "mp4",
            vec![attachment("0", None, Some("image/jpeg"))],
            false,
        );
        assert!(bare.tracks.is_empty());
        for check_in in [&stock, &fork_two] {
            assert_eq!(run_on(&mut bare, check_in), (0, false, false, true));
        }
    }

    #[test]
    fn a_stored_plan_from_before_covers_were_counted_runs_as_it_did() {
        let stored = format!(
            r#"{{"profile":{},"source_format":"mov","video":null,"tracks":[{{"kind":"copy","stream":1}}],"attachments":1}}"#,
            serde_json::to_string(&super::tests_snapshot()).unwrap()
        );
        let mut plan: TranscodePlan = scryer_codec::json::from_str(&stored).unwrap();
        assert_eq!(
            (plan.covers, plan.carry_covers, plan.videotoolbox_hdr),
            (0, false, false)
        );
        note_encoder(&mut plan, None, Some(&executor(Some(2), true)));
        assert!(!plan.carry_covers);
        assert_eq!(plan.side_attachments(), 1);
        let pass = resolve(&plan, None);
        assert!(pass.attachments && !pass.covers);
        let json = serde_json::to_string(&pass).unwrap();
        assert!(!json.contains("covers"), "{json}");
    }

    /// Every content type on every encoder, at every effort, from SDR and
    /// PQ sources at 8 and 10 bits, on Scryer's ffmpeg build and on another
    /// ffmpeg, gives a spec the worker accepts that names the fields the
    /// pass sets, and carries exactly the table's settings that build
    /// takes.
    #[test]
    fn every_tuned_pass_gives_a_valid_spec() {
        use crate::transcoding::content::{ContentClassification, ContentType};
        use crate::transcoding::tuning::{SvtAv1TuneValue, TunedSetting, X265TuneValue};
        let mut checked = 0;
        for content in ContentType::ALL {
            for encoder in PlannedEncoder::ALL {
                for effort in [
                    TranscodeEffort::Slow,
                    TranscodeEffort::Normal,
                    TranscodeEffort::Fast,
                ] {
                    for pq in [false, true] {
                        for depth in [8, 10] {
                            for scryer_ffmpeg in [false, true] {
                                let mut video = intermediate_video();
                                video.format = encoder.format();
                                video.effort = effort;
                                let mut picture = video_stream(Some(depth));
                                if pq {
                                    picture.metadata.hdr.pq = Some(true);
                                    picture.metadata.hdr.hdr10 = Some(true);
                                    picture.metadata.color.primaries = Some(9);
                                    picture.metadata.color.transfer = Some(16);
                                    picture.metadata.color.matrix = Some(9);
                                    picture.metadata.color.content_light =
                                        Some(scryer_media_types::ContentLight {
                                            max_cll: Some(1000),
                                            max_fall: Some(400),
                                        });
                                } else {
                                    picture.metadata.color.transfer = Some(1);
                                }
                                let case = format!(
                                    "{content:?} {encoder:?} {effort:?} pq={pq} {depth} \
                                 scryer_ffmpeg={scryer_ffmpeg}"
                                );
                                let mut plan = compose(
                                    &profile(
                                        video,
                                        crate::transcode_profiles::tests::simple_audio(),
                                    ),
                                    &source(vec![picture, audio_stream(None)]),
                                    &[],
                                )
                                .unwrap_or_else(|error| panic!("{case}: {error:?}"));
                                plan.content = Some(ContentClassification {
                                    content_type: content,
                                    evidence: Vec::new(),
                                });
                                let choices = RunChoices {
                                    variance_boost: true,
                                    scryer_ffmpeg,
                                    ..RunChoices::default()
                                };
                                let pass = resolve_with(&plan, Some(encoder), choices);
                                let expected = match (encoder, content) {
                                    (PlannedEncoder::SvtAv1, ContentType::Anime)
                                        if scryer_ffmpeg =>
                                    {
                                        vec![TunedSetting::SvtAv1VarianceBoostStrength { value: 1 }]
                                    }
                                    (PlannedEncoder::SvtAv1, _) if scryer_ffmpeg => {
                                        vec![TunedSetting::SvtAv1Tune {
                                            value: SvtAv1TuneValue::VisualQuality,
                                        }]
                                    }
                                    (PlannedEncoder::X265, ContentType::Anime) => {
                                        vec![TunedSetting::X265Tune {
                                            value: X265TuneValue::Animation,
                                        }]
                                    }
                                    _ => Vec::new(),
                                };
                                assert_eq!(
                                    pass.video.as_ref().map(|video| video.tuning.clone()),
                                    Some(expected),
                                    "{case}"
                                );
                                let spec = super::super::pass_spec::pass_spec(&pass);
                                spec.validate()
                                    .unwrap_or_else(|error| panic!("{case}: {error:?}"));
                                let mut planned = pass.fields_used();
                                let mut named = spec.fields_used();
                                planned.sort_unstable();
                                named.sort_unstable();
                                assert_eq!(planned, named, "{case}");
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 4 * PlannedEncoder::ALL.len() * 3 * 2 * 2 * 2);
    }

    /// A hardware encoder gets its constant quality only from a worker whose
    /// probe encoded in that mode and that reads the field; every other run,
    /// and AV1 over VAAPI, keeps a bit rate. NVENC's `-cq` goes the same way.
    #[test]
    fn a_hardware_encoder_takes_a_constant_quality_only_where_its_worker_proved_it() {
        let mut video = intermediate_video();
        video.format = TranscodeVideoFormat::Hevc;
        let plan = planned_with(video, video_stream(Some(10))).unwrap();
        let rate = |encoder, hardware_quality| {
            resolve_with(
                &plan,
                Some(encoder),
                RunChoices {
                    hardware_quality,
                    ..RunChoices::default()
                },
            )
            .video
            .unwrap()
            .rate
        };
        // Quality scale 7 of 10, on each encoder's own scale.
        let quality = |value| PassRate::Quality { value };
        for (encoder, proven) in [
            (
                PlannedEncoder::HevcVideotoolbox,
                quality(VIDEOTOOLBOX_QUALITY[6]),
            ),
            (PlannedEncoder::HevcQsv, quality(factor(7, 18, 34))),
            (PlannedEncoder::Av1Qsv, quality(factor(7, 18, 34))),
            (PlannedEncoder::HevcVaapi, quality(factor(7, 18, 34))),
            (PlannedEncoder::HevcAmf, quality(factor(7, 18, 34))),
            (PlannedEncoder::HevcVulkan, quality(factor(7, 18, 34))),
            (PlannedEncoder::Av1Amf, quality(factor(7, 72, 160))),
            (PlannedEncoder::Av1Vulkan, quality(factor(7, 72, 160))),
            (
                PlannedEncoder::HevcNvenc,
                PassRate::Cq {
                    value: factor(7, 16, 34),
                },
            ),
            (
                PlannedEncoder::Av1Nvenc,
                PassRate::Cq {
                    value: factor(7, 18, 40),
                },
            ),
        ] {
            assert_eq!(rate(encoder, true), proven, "{encoder:?}");
            assert!(
                matches!(rate(encoder, false), PassRate::Bitrate { .. }),
                "{encoder:?}"
            );
            if let PassRate::Quality { value } = proven {
                let range = crate::transcoding::jobs::pass_spec::pass_encoder(encoder)
                    .quality_range()
                    .unwrap();
                assert!(range.contains(&value), "{encoder:?} {value}");
            }
        }
        assert!(matches!(
            rate(PlannedEncoder::Av1Vaapi, true),
            PassRate::Bitrate { .. }
        ));
        let offered = |encoder: PlannedEncoder, proven: &[&str], reads: bool| {
            let mut check_in = executor(None, true);
            check_in.proven_quality = proven.iter().map(|name| name.to_string()).collect();
            if !reads {
                check_in
                    .pass_fields
                    .retain(|field| field != scryer_transcode_command::fields::RATE_QUALITY);
            }
            RunChoices::on(&plan, Some(encoder), Some(&check_in)).hardware_quality
        };
        assert!(offered(
            PlannedEncoder::HevcVideotoolbox,
            &["hevc_videotoolbox"],
            true
        ));
        assert!(!offered(PlannedEncoder::HevcVideotoolbox, &[], true));
        assert!(!offered(
            PlannedEncoder::HevcVideotoolbox,
            &["hevc_videotoolbox"],
            false
        ));
        assert!(!offered(
            PlannedEncoder::HevcQsv,
            &["hevc_videotoolbox"],
            true
        ));
        assert!(offered(PlannedEncoder::HevcQsv, &["hevc_qsv"], true));
        // `-cq` is not a new field: a worker that proved it may run it.
        assert!(offered(PlannedEncoder::HevcNvenc, &["hevc_nvenc"], false));
        assert!(!offered(PlannedEncoder::HevcNvenc, &[], true));
        // The choice is the run's: it is settled from the plan it was noted on.
        let mut noted = plan.clone();
        let mut check_in = executor(None, true);
        check_in.proven_quality = vec!["hevc_qsv".into()];
        note_encoder(&mut noted, Some(PlannedEncoder::HevcQsv), Some(&check_in));
        assert!(RunChoices::settled(&noted).hardware_quality);
        note_encoder(&mut noted, Some(PlannedEncoder::HevcAmf), Some(&check_in));
        assert!(!RunChoices::settled(&noted).hardware_quality);
    }

    /// VideoToolbox's constant quality runs 52 to 72 over the scale, with
    /// Balanced at 64: above 72 the size climbs steeply for little gain.
    #[test]
    fn videotoolbox_quality_rises_over_the_scale_with_balanced_at_64() {
        let proven = RunChoices {
            hardware_quality: true,
            ..RunChoices::default()
        };
        let rate = |video: TranscodeVideo| {
            let mut video = video;
            video.format = TranscodeVideoFormat::Hevc;
            let plan = planned_with(video, video_stream(Some(10))).unwrap();
            match resolve_with(&plan, Some(PlannedEncoder::HevcVideotoolbox), proven)
                .video
                .unwrap()
                .rate
            {
                PassRate::Quality { value } => value,
                other => panic!("{other:?}"),
            }
        };
        let preset = |preset| {
            let mut video = crate::transcode_profiles::tests::simple_video();
            video.quality_preset = Some(preset);
            rate(video)
        };
        assert_eq!(preset(TranscodeQualityPreset::Balanced), 64);
        assert_eq!(preset(TranscodeQualityPreset::High), 68);
        assert_eq!(preset(TranscodeQualityPreset::SmallFile), 60);
        let scaled: Vec<u8> = (1..=10)
            .map(|scale| {
                let mut video = intermediate_video();
                video.quality_scale = Some(scale);
                rate(video)
            })
            .collect();
        assert_eq!(scaled.first(), Some(&52));
        assert_eq!(scaled.last(), Some(&72));
        assert!(
            scaled.windows(2).all(|pair| pair[0] < pair[1]),
            "{scaled:?}"
        );
    }

    /// A bit rate encoder gets at least a floor by pixels a second: 0.030
    /// bits a pixel at Balanced on HEVC, more at higher quality, less for
    /// AV1, and never above the source's own rate.
    #[test]
    fn a_bit_rate_has_a_floor_by_pixels_a_second_scale_and_codec() {
        let bitrate = |format, encoder, scale: Option<u8>, size: (i32, i32), source_bps| {
            let mut video = match scale {
                Some(scale) => {
                    let mut video = intermediate_video();
                    video.quality_scale = Some(scale);
                    video
                }
                None => crate::transcode_profiles::tests::simple_video(),
            };
            video.format = format;
            let mut stream = video_stream(Some(10));
            stream.width = Some(size.0);
            stream.height = Some(size.1);
            stream.metadata.nominal_frame_rate_fps = Some(24.0);
            stream.metadata.bitrate_bps = Some(source_bps);
            let plan = planned_with(video, stream).unwrap();
            match resolve_with(&plan, Some(encoder), RunChoices::default())
                .video
                .unwrap()
                .rate
            {
                PassRate::Bitrate { bits_per_second } => bits_per_second,
                other => panic!("{other:?}"),
            }
        };
        let hevc = |scale, size, bps| {
            bitrate(
                TranscodeVideoFormat::Hevc,
                PlannedEncoder::HevcVideotoolbox,
                scale,
                size,
                bps,
            )
        };
        let hd = (1920, 1080);
        // Half of a 2 Mbps source is under the floor: 1920 x 1080 x 24 x
        // 0.030.
        assert_eq!(hevc(None, hd, 2_000_000), 1_492_992);
        // The floor rises with the scale.
        assert_eq!(hevc(Some(1), hd, 20_000_000), 5_000_000);
        assert_eq!(hevc(Some(1), hd, 2_000_000), 746_496);
        assert_eq!(hevc(Some(10), hd, 2_000_000), 2_000_000);
        assert_eq!(hevc(Some(10), hd, 2_500_000), 2_090_188);
        // Four times the pixels, four times the floor.
        assert_eq!(hevc(None, (3840, 2160), 8_000_000), 5_971_968);
        // AV1 needs less.
        assert_eq!(
            bitrate(
                TranscodeVideoFormat::Av1,
                PlannedEncoder::Av1Vaapi,
                None,
                hd,
                2_000_000
            ),
            1_269_043
        );
        // Never above the source's own rate.
        assert_eq!(hevc(None, hd, 1_287_545), 1_287_545);
    }

    /// x265's animation tune runs a quality-scale CRF 2 lower, and the run's
    /// record names that CRF. A CRF the profile gives is used as given.
    #[test]
    fn the_animation_tune_lowers_a_scaled_x265_crf_by_two() {
        use crate::transcoding::content::{ContentClassification, ContentType};
        use crate::transcoding::record::{
            EncoderInput, RecordExecutor, ToolIdentity, TranscodeRecord,
        };
        let mut video = crate::transcode_profiles::tests::simple_video();
        video.format = TranscodeVideoFormat::Hevc;
        let base = planned_with(video, video_stream(Some(10))).unwrap();
        let of = |content, quality: Option<PlannedQuality>| {
            let mut plan = base.clone();
            plan.content = Some(ContentClassification {
                content_type: content,
                evidence: Vec::new(),
            });
            if let (Some(quality), Some(video)) = (quality, plan.video.as_mut()) {
                video.quality = quality;
            }
            let pass = resolve_with(&plan, Some(PlannedEncoder::X265), RunChoices::default());
            let record = TranscodeRecord::of_run(
                &plan,
                1,
                &pass,
                EncoderInput::run_by_scryer(&pass),
                ToolIdentity::of(
                    RecordExecutor::ScryerFfmpeg,
                    Some(PlannedEncoder::X265),
                    None,
                ),
            );
            let rate = pass.video.unwrap().rate;
            assert_eq!(record.choices.rate, Some(rate), "{content:?}");
            rate
        };
        let balanced = factor(6, 16, 30);
        assert_eq!(
            of(ContentType::Anime, None),
            PassRate::Crf {
                value: balanced - 2
            }
        );
        for content in [
            ContentType::Animation,
            ContentType::Action,
            ContentType::Standard,
        ] {
            assert_eq!(
                of(content, None),
                PassRate::Crf { value: balanced },
                "{content:?}"
            );
        }
        let typed = Some(PlannedQuality::Factor { value: 22 });
        assert_eq!(of(ContentType::Anime, typed), PassRate::Crf { value: 22 });
    }

    /// An executor that does not read the variance boost, or whose ffmpeg
    /// is not Scryer's build, is given the pass without it, and the run's
    /// record names what was left out and why.
    #[test]
    fn a_tuned_setting_the_executor_does_not_read_is_left_out() {
        use crate::transcoding::content::{ContentClassification, ContentType};
        use crate::transcoding::tuning::{TuningSkip, reason};
        let mut plan = plan_with(vec![video_stream(Some(10)), audio_stream(None)]).unwrap();
        plan.content = Some(ContentClassification {
            content_type: ContentType::Anime,
            evidence: Vec::new(),
        });
        let skip = |why: reason::TuningReason| {
            vec![TuningSkip {
                setting: "svtav1.variance-boost-strength".to_string(),
                reason: why.into(),
            }]
        };
        let unread = RunChoices {
            scryer_ffmpeg: true,
            ..RunChoices::default()
        };
        let pass = resolve_with(&plan, Some(PlannedEncoder::SvtAv1), unread);
        assert!(pass.video.unwrap().tuning.is_empty());
        let tuning = crate::transcoding::tuning::for_pass(&plan, PlannedEncoder::SvtAv1, unread);
        assert!(tuning.changes.is_empty());
        assert_eq!(tuning.skipped, skip(reason::TuningReason::FieldNotRead));
        let other_ffmpeg = RunChoices {
            variance_boost: true,
            ..RunChoices::default()
        };
        let pass = resolve_with(&plan, Some(PlannedEncoder::SvtAv1), other_ffmpeg);
        assert!(pass.video.unwrap().tuning.is_empty());
        let tuning =
            crate::transcoding::tuning::for_pass(&plan, PlannedEncoder::SvtAv1, other_ffmpeg);
        assert!(tuning.changes.is_empty());
        assert_eq!(tuning.skipped, skip(reason::TuningReason::NotScryerFfmpeg));
        // The run settles the build from the executor's check-in.
        note_encoder(&mut plan, None, Some(&executor(None, true)));
        assert!(!RunChoices::settled(&plan).scryer_ffmpeg);
        note_encoder(&mut plan, None, Some(&executor(Some(1), true)));
        assert!(RunChoices::settled(&plan).scryer_ffmpeg);
        // The profile's setting turned off gives every title the base.
        if let Some(video) = plan.profile.video.as_mut() {
            video.by_content = false;
        }
        let read = RunChoices {
            variance_boost: true,
            scryer_ffmpeg: true,
            ..RunChoices::default()
        };
        let base = |plan: &TranscodePlan| {
            [PlannedEncoder::SvtAv1, PlannedEncoder::X265]
                .map(|encoder| crate::transcoding::tuning::for_pass(plan, encoder, read).settings)
        };
        let expected = [
            vec![crate::transcoding::tuning::TunedSetting::SvtAv1Tune {
                value: crate::transcoding::tuning::SvtAv1TuneValue::VisualQuality,
            }],
            Vec::new(),
        ];
        assert_eq!(base(&plan), expected);
        // So does a title not found when the job was queued: it is not
        // guessed at.
        if let Some(video) = plan.profile.video.as_mut() {
            video.by_content = true;
        }
        plan.content = None;
        assert_eq!(base(&plan), expected);
    }

    #[test]
    fn the_plan_records_the_sources_display_turn_from_mov_and_matroska() {
        let audio = crate::transcode_profiles::tests::simple_audio();
        // The analysis states a turn in [-180, 180): a MOV matrix and a
        // Matroska roll of 180 and 270 read as -180 and -90.
        for container in ["mov,mp4,m4a,3gp,3g2,mj2", "matroska"] {
            for (stated, planned) in [
                (Some(90.0), Some(90_000)),
                (Some(-180.0), Some(180_000)),
                (Some(-90.0), Some(-90_000)),
                (Some(270.0), Some(-90_000)),
                (Some(-0.0), None),
                (Some(360.0), None),
                (None, None),
            ] {
                let mut video = video_stream(Some(10));
                video.metadata.rotation_degrees = stated;
                let mut source = source(vec![video, audio_stream(Some("eng"))]);
                source.container_format = Some(container.into());
                let plan =
                    compose(&profile(intermediate_video(), audio.clone()), &source, &[]).unwrap();
                let turn = plan.video.as_ref().unwrap().turn;
                assert_eq!(turn.map(|t| t.0), planned, "{container} {stated:?}");
            }
        }
    }

    #[test]
    fn a_plan_without_a_turn_serializes_as_before() {
        let video = keyed_video();
        assert_eq!(video.turn, None);
        let json = serde_json::to_value(&video).unwrap();
        assert!(json.get("turn").is_none());
        let turned = PlannedVideo {
            turn: PlannedTurn::from_degrees(90.0),
            ..video
        };
        let json = serde_json::to_value(&turned).unwrap();
        assert_eq!(json["turn"], 90_000);
        let back: PlannedVideo = serde_json::from_value(json).unwrap();
        assert_eq!(back, turned);
    }

    #[test]
    fn turns_are_the_same_modulo_a_full_turn() {
        let turn = |d| PlannedTurn::from_degrees(d).unwrap();
        assert_eq!(turn(-180.0), turn(180.0));
        assert_eq!(turn(180.0).0, 180_000);
        assert!(turn(90.0).same(turn(450.0)));
        assert!(turn(180.0).same(turn(-179.995)));
        assert!(!turn(90.0).same(turn(-90.0)));
        assert_eq!(PlannedTurn::from_degrees(f64::NAN), None);
        assert_eq!(PlannedTurn::from_degrees(0.004), None);
    }

    fn expert(video: &str, audio: &str) -> super::super::expert::ExpertArguments {
        super::super::expert::ExpertArguments::from_text(Some(video), Some(audio)).unwrap()
    }

    /// An Expert plan of `source`, an hour long unless it says otherwise.
    fn expert_plan(video: &str, audio: &str, source: &AnalysisDetails) -> AppResult<TranscodePlan> {
        let mut source = source.clone();
        source.duration_seconds.get_or_insert(3600.0);
        expert_plan_of(video, audio, &source)
    }

    fn expert_plan_of(
        video: &str,
        audio: &str,
        source: &AnalysisDetails,
    ) -> AppResult<TranscodePlan> {
        let profile = profile(
            intermediate_video(),
            crate::transcode_profiles::tests::simple_audio(),
        );
        compose_expert(&profile, expert(video, audio), source)
    }

    fn words(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_string).collect()
    }

    #[test]
    fn an_expert_profile_plans_its_arguments_in_place_of_the_modelled_settings() {
        let mut hdr = video_stream(Some(10));
        hdr.metadata.color.transfer = Some(16);
        hdr.metadata.color.primaries = Some(9);
        let source = source(vec![
            hdr,
            audio_stream(Some("eng")),
            audio_stream(Some("jpn")),
        ]);
        let plan = expert_plan(
            "-c:v libx265 -crf 18 -preset slow",
            "-c:a libopus -b:a 96k",
            &source,
        )
        .unwrap();
        let video = plan.video.as_ref().unwrap();
        assert_eq!(
            video.expert,
            Some(words("-c:v libx265 -crf 18 -preset slow"))
        );
        assert_eq!(video.pinned_encoder, Some(PlannedEncoder::X265));
        assert_eq!(video.format, TranscodeVideoFormat::Hevc);
        // None of Scryer's own HDR, colour, depth or rate handling.
        assert_eq!(
            (video.hdr, video.colour, video.rate_cap),
            (None, None, None)
        );
        assert_eq!(video.bit_depth, PlannedBitDepth::Source);
        assert!(!video.container_colour && !video.dolby_vision && !video.odd_size);
        // Every audio track, whatever its language, encoded by the arguments.
        assert_eq!(
            plan.tracks,
            vec![
                PlannedTrack::Audio {
                    stream: 1,
                    default: None
                },
                PlannedTrack::Audio {
                    stream: 2,
                    default: None
                },
            ]
        );
        assert_eq!(plan.audio_arguments, words("-c:a libopus -b:a 96k"));

        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        let pass_video = pass.video.as_ref().unwrap();
        assert!(pass_video.tuning.is_empty());
        assert_eq!(pass_video.expert, video.expert);
        assert_eq!(pass.audio_arguments, plan.audio_arguments);
        use scryer_transcode_command::fields;
        let used = pass.fields_used();
        assert!(used.contains(&fields::EXPERT_VIDEO) && used.contains(&fields::EXPERT_AUDIO));
        let spec = super::super::pass_spec::pass_spec(&pass);
        let encode = spec.video.as_ref().unwrap();
        assert_eq!(encode.expert, video.expert);
        assert_eq!(
            (encode.rate, encode.preset, encode.colour, encode.hdr),
            (None, None, None, None)
        );
        assert_eq!(spec.audio_arguments, plan.audio_arguments);
        assert!(matches!(
            spec.tracks[0],
            scryer_transcode_command::SideTrack::Audio { stream: 1, .. }
        ));
        assert_eq!(
            spec.length_us,
            Some(3_600_000_000 + 36_000_000 + 10_000_000)
        );
        assert_eq!(
            spec.fields_used(),
            vec![
                fields::VIDEO_STREAM,
                fields::CUT_EVERY,
                fields::EXPERT_VIDEO,
                fields::EXPERT_AUDIO,
                fields::EXPERT_LENGTH
            ]
        );
        assert!(
            [
                fields::EXPERT_VIDEO,
                fields::EXPERT_AUDIO,
                fields::EXPERT_LENGTH
            ]
            .iter()
            .all(|field| used.contains(field))
        );
    }

    #[test]
    fn a_blank_expert_side_is_copied() {
        let source = source(vec![video_stream(Some(8)), audio_stream(Some("eng"))]);
        let plan = expert_plan("-c:v libsvtav1 -crf 30", "", &source).unwrap();
        assert!(plan.video.is_some());
        assert_eq!(plan.tracks, vec![PlannedTrack::copy(1)]);
        assert!(plan.audio_arguments.is_empty());
        let pass = resolve(&plan, Some(PlannedEncoder::SvtAv1));
        assert!(
            !pass
                .fields_used()
                .contains(&scryer_transcode_command::fields::EXPERT_AUDIO)
        );

        let plan = expert_plan("", "-c:a libopus", &source).unwrap();
        assert!(plan.video.is_none());
        assert_eq!(
            plan.tracks,
            vec![
                PlannedTrack::copy(0),
                PlannedTrack::Audio {
                    stream: 1,
                    default: None
                }
            ]
        );
    }

    #[test]
    fn expert_arguments_that_name_no_known_encoder_or_reach_past_the_encode_are_refused() {
        let source = source(vec![video_stream(Some(8)), audio_stream(Some("eng"))]);
        use scryer_transcode_command::codes;
        // The guard's own code is the reason, the argument at fault a fact.
        for (video, audio, reason, argument) in [
            (
                "-c:v mpeg2video -q:v 2",
                "",
                refusal::JobReason::ExpertEncoderUnknown.code(),
                None,
            ),
            ("-crf 20", "", codes::EXPERT_ENCODER, None),
            ("-c:v libx265 -ss 30", "", codes::EXPERT_OPTION, Some("-ss")),
            (
                "-c:v libx265 -f matroska",
                "",
                codes::EXPERT_OPTION,
                Some("-f"),
            ),
            (
                "-c:v libx265 out.mkv",
                "",
                codes::EXPERT_WORD,
                Some("out.mkv"),
            ),
            (
                "",
                "-c:a libopus -i other.mka",
                codes::EXPERT_OPTION,
                Some("-i"),
            ),
            ("", "-c:a copy", codes::EXPERT_ENCODER, Some("copy")),
            ("-c:v libx265 -an", "", codes::EXPERT_OPTION, Some("-an")),
        ] {
            let error = expert_plan(video, audio, &source).unwrap_err();
            assert_eq!(error.validation_reason(), Some(reason), "{video} | {audio}");
            let fact = |key| {
                error
                    .refusal_facts()
                    .iter()
                    .find(|fact| fact.key == key)
                    .map(|fact| fact.value.clone())
            };
            assert_eq!(
                fact(refusal::ARGUMENT_FACT),
                argument.map(|a| crate::RefusalFactValue::Text(a.into())),
                "{video} | {audio}"
            );
        }
        let error = expert_plan("-vcodec libx265", "", &source).unwrap_err();
        assert_eq!(error.validation_reason(), Some(codes::EXPERT_SPELLING));
        assert!(
            error
                .refusal_facts()
                .contains(&RefusalFact::new(refusal::ACCEPTED_FACT, "-c:v"))
        );
        assert!(error.refusal_facts().contains(&RefusalFact::new(
            refusal::FIELD_FACT,
            super::super::expert::VIDEO_FIELD
        )));
    }

    #[test]
    fn an_expert_side_needs_a_source_whose_length_is_known_and_is_bounded_by_it() {
        let unknown = source(vec![video_stream(Some(8)), audio_stream(Some("eng"))]);
        let error = expert_plan_of("", "-c:a libopus", &unknown).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(refusal::JobReason::ExpertDurationUnknown.code())
        );
        assert!(error.refusal_facts().contains(&RefusalFact::new(
            refusal::FIELD_FACT,
            super::super::expert::AUDIO_FIELD
        )));
        // Blank on both sides copies everything and needs no length.
        assert!(expert_plan_of("", "", &unknown).is_ok());
        // Audio alone is bounded too, and its pass is one a worker takes.
        let plan = expert_plan("", "-c:a libopus -af apad", &unknown).unwrap();
        let pass = resolve(&plan, None);
        assert_eq!(pass.length_us, Some(expert_length_us(3_600_000_000)));
        let spec = super::super::pass_spec::pass_spec(&pass);
        spec.validate().unwrap();
        assert_eq!(
            spec.fields_used(),
            vec![
                scryer_transcode_command::fields::EXPERT_AUDIO,
                scryer_transcode_command::fields::EXPERT_LENGTH
            ]
        );
        assert_eq!(pass.fields_used(), spec.fields_used());
    }

    #[test]
    fn an_expert_encode_runs_only_where_its_encoder_is_offered() {
        let source = source(vec![video_stream(Some(10))]);
        let plan = expert_plan("-c:v hevc_nvenc -cq 24", "", &source).unwrap();
        let offers = |software: &[&str], hardware: &[&str]| {
            let mut check_in = check_in_offering(software, hardware);
            check_in.pass_fields = scryer_transcode_command::fields::ALL
                .iter()
                .map(|field| field.to_string())
                .collect();
            let chosen = choose_encoder(&plan, &check_in, Some(&EncoderDepths::default()));
            chosen.map(|encoder| {
                (
                    encoder,
                    resolve_on(&plan, encoder, &check_in).read_by(&check_in),
                )
            })
        };
        assert_eq!(offers(&["libx265"], &["hevc_vaapi"]), None);
        // The depth is the arguments' to choose: an encoder that lists no
        // depth still runs a 10-bit source.
        assert_eq!(
            offers(&[], &["hevc_nvenc"]),
            Some((Some(PlannedEncoder::HevcNvenc), true))
        );
        let mut old = check_in_offering(&[], &["hevc_nvenc"]);
        old.pass_fields = scryer_transcode_command::fields::ALL
            .iter()
            .filter(|field| **field != scryer_transcode_command::fields::EXPERT_VIDEO)
            .map(|field| field.to_string())
            .collect();
        let encoder = choose_encoder(&plan, &old, None).unwrap();
        assert!(!resolve_on(&plan, encoder, &old).read_by(&old));
    }

    #[test]
    fn an_expert_audio_track_starts_over_while_the_video_goes_on() {
        let source = source(vec![
            video_stream(Some(8)),
            audio_stream(Some("eng")),
            audio_stream(None),
        ]);
        let mut plan = expert_plan("-c:v libx265", "-c:a libopus", &source).unwrap();
        plan.tracks.push(PlannedTrack::copy(2));
        let pass = resolve(&plan, Some(PlannedEncoder::X265));
        assert!(super::super::resume::starts_over(&pass, 0));
        assert!(super::super::resume::starts_over(&pass, 1));
        assert!(!super::super::resume::starts_over(&pass, 2));
        let point = super::super::resume::resume_point(
            &pass,
            Some(super::super::resume::HeldVideo {
                segments: 3,
                first_ts: 0,
                last_ts: 450_000,
            }),
            &[],
        );
        let resume = point.resume.unwrap();
        assert_eq!((resume.seek_cs, resume.first_segment), (0, 3));
        assert_eq!(resume.trim_us, Some(450_000_501));
        assert_eq!(point.starts, vec![None, None, None]);
    }
}
