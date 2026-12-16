//! What a disc job reads and writes: one Blu-ray title copied play item by
//! play item into one Matroska file, then encoded like any file when its
//! profile asks for that.
//!
//! The description is made once, when the import queues the job, from the
//! disc reader's report, and stored with the job. The disc folder itself is
//! only ever read.

use serde::{Deserialize, Serialize};

/// The title's file a disc job's copy writes, in the job's scratch folder.
pub const TITLE_FILE: &str = "title.mkv";
/// The progress record of [`TITLE_FILE`], beside it.
pub const TITLE_RECORD_FILE: &str = "title.mkv.append";

/// The title's file and its progress record for the job `job_id`, in the
/// job's folder of Scryer's transcode scratch.
pub fn title_files(scratch: &std::path::Path, job_id: &str) -> [std::path::PathBuf; 2] {
    let dir = scratch.join(job_id);
    [dir.join(TITLE_FILE), dir.join(TITLE_RECORD_FILE)]
}

/// A disc job's title, its play items and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscRemux {
    /// The disc folder: the directory that holds `BDMV`.
    pub root: String,
    /// The playlist the film plays, as the disc reader names titles.
    pub title_id: String,
    /// The output tracks, in output order: the video, then the audio, then
    /// the subtitles, each in the order a player numbers them.
    pub tracks: Vec<DiscTrack>,
    /// The play items, in play order.
    pub items: Vec<DiscItem>,
    /// Chapter marks on the title's timeline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters: Vec<DiscChapter>,
    /// The index in [`Self::tracks`] of the subtitle track that carries only
    /// forced captions, when one is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_subtitle: Option<u32>,
    pub stage: DiscStage,
    /// Per clip the title plays, by its path relative to [`Self::root`] as
    /// [`DiscItem::clip_path`] names it: the disk service's record of the
    /// file it reads, taken when the job is queued. Each item's clip is
    /// held to its record before the item is added.
    pub clip_records: std::collections::BTreeMap<String, String>,
    /// How many play items, from the first, the title's file holds.
    pub appended: u32,
    /// The packet id of the Dolby Vision enhancement layer every clip
    /// carries beside the video, when the title has one. Each item's copy
    /// then reads it as its last stream ([`DiscItem::tracks`] ends with it),
    /// and the join merges it into the video track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dolby_vision_layer: Option<u16>,
}

impl DiscRemux {
    /// Record each clip the title plays, through any links, once per
    /// clip. `Err` is the first clip that has no record, with why: the disk
    /// service's [`crate::disk::Fit`]. Blocking; one probe per distinct
    /// clip.
    pub(crate) fn record_clips_blocking(
        &mut self,
        disk: &crate::disk::Disk,
    ) -> Result<(), (String, crate::disk::Fit)> {
        let root = crate::stored_paths::stored_path_to_path_buf(&self.root);
        let mut records = std::collections::BTreeMap::new();
        for item in &self.items {
            if records.contains_key(&item.clip_path) {
                continue;
            }
            let record = disk
                .record_followed_blocking(&root.join(&item.clip_path))
                .map_err(|fit| (item.clip_path.clone(), fit))?;
            records.insert(item.clip_path.clone(), record);
        }
        self.clip_records = records;
        Ok(())
    }

    /// Whether the clip play item `item` was copied from still holds the
    /// file recorded of it when the job was queued, as the disk service
    /// judges it. An item or clip with no record did not read. Blocking;
    /// one probe.
    pub(crate) fn item_clip_fit_blocking(
        &self,
        disk: &crate::disk::Disk,
        item: usize,
    ) -> crate::disk::Fit {
        let Some(item) = self.items.get(item) else {
            return crate::disk::Fit::Unread(format!("the title has no play item {item}"));
        };
        let Some(record) = self.clip_records.get(&item.clip_path) else {
            return crate::disk::Fit::Unread(format!(
                "no record was taken of clip {}",
                item.clip_path
            ));
        };
        disk.still_fits_record_followed_blocking(&self.extent(item).path, record)
    }

    /// The play item copied next: the first the title's file does not
    /// hold; past the last when every one is appended.
    pub fn next_item(&self) -> usize {
        self.appended as usize
    }

    /// The byte range of the item's clip that its copy reads.
    pub fn extent(&self, item: &DiscItem) -> super::SourceExtent {
        super::SourceExtent {
            path: crate::stored_paths::stored_path_to_path_buf(&self.root).join(&item.clip_path),
            offset: item.offset,
            length: item.length,
        }
    }

    /// The bytes every play item reads, summed.
    pub fn total_bytes(&self) -> u64 {
        self.items
            .iter()
            .fold(0u64, |sum, item| sum.saturating_add(item.length))
    }

    /// Whether the title carries a Dolby Vision enhancement layer.
    pub fn has_dolby_vision(&self) -> bool {
        self.dolby_vision_layer.is_some()
    }

    /// The largest number of bytes one play item reads.
    pub fn largest_item_bytes(&self) -> u64 {
        self.items.iter().map(|item| item.length).max().unwrap_or(0)
    }

    /// The bytes of the items not yet added to the title.
    pub fn unappended_bytes(&self) -> u64 {
        self.items
            .iter()
            .skip(self.next_item())
            .fold(0u64, |sum, item| sum.saturating_add(item.length))
    }
}

/// Whether `profile` copies a title's video while it converts its audio.
/// That rewrite keeps a Dolby Vision enhancement layer's NAL units, but
/// only an ffmpeg from 9.0 writes the layer's configuration (`hvcE`) back,
/// and an executor's ffmpeg may be older, so such a title is not given to
/// it.
pub fn dolby_vision_needs_copy(profile: &crate::transcode_profiles::TranscodeProfile) -> bool {
    match super::expert::profile_arguments(profile) {
        Ok(Some(expert)) => expert.video.is_empty() && !expert.audio.is_empty(),
        Ok(None) => profile.video.is_none() && profile.audio.is_some(),
        // Arguments the guard refuses never encode anything.
        Err(_) => false,
    }
}

/// Whether `profile` would lose a Dolby Vision title's Dolby Vision: it
/// converts the audio and copies the video ([`dolby_vision_needs_copy`]),
/// it keeps Dolby Vision and encodes the video with settings that rule out
/// every encoder that writes it or that scale the picture down, which drops
/// it, or an Expert profile's arguments encode the video. A profile that
/// drops Dolby Vision on purpose, or copies everything, loses nothing it was
/// asked to keep.
pub fn dolby_vision_lost_by(profile: &crate::transcode_profiles::TranscodeProfile) -> bool {
    // An Expert profile's video arguments make no Dolby Vision; a profile
    // whose arguments the guard refuses is held rather than guessed at.
    match super::expert::profile_arguments(profile) {
        Ok(Some(expert)) if !expert.video.is_empty() => return true,
        Err(_) => return true,
        _ => {}
    }
    dolby_vision_needs_copy(profile)
        || profile.video.as_ref().is_some_and(|video| {
            super::plan::keeps_dolby_vision(video.hdr)
                && (super::plan::dolby_vision_ruled_out_by(video).is_some()
                    || super::plan::scales_a_disc(video.resolution))
        })
}

/// Which part of the work a disc job is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscStage {
    /// Each play item is copied and added to the title's file.
    #[default]
    Remux,
    /// The title's file is encoded as the profile says.
    Encode,
}

/// One output track of the title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscTrack {
    pub kind: DiscTrackKind,
    /// The packet id that carries the stream in every clip.
    pub pid: u16,
    /// The disc's coding type byte.
    pub coding_type: u8,
    /// The Matroska codec id the track is written with: what each piece
    /// must carry in this track's place.
    pub codec_id: String,
    /// ISO 639-2, lower case; `None` when the disc states none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscTrackKind {
    Video,
    Audio,
    Subtitle,
}

/// One play item: the byte range of its clip the copy reads, its window on
/// the clip's clock, and how each output track is copied from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscItem {
    /// The clip, relative to the disc folder (`BDMV/STREAM/00010.m2ts`).
    pub clip_path: String,
    /// Where the range starts in the clip file.
    pub offset: u64,
    /// How many bytes the range holds.
    pub length: u64,
    /// The item's in-time and out-time on its clip's 45 kHz clock.
    pub in_45k: u32,
    pub out_45k: u32,
    /// The playlist's connection condition: `1` a cut, `5` and `6` seamless.
    pub connection: u8,
    /// Per output track, in output order: how the copy writes it. A title
    /// with a Dolby Vision enhancement layer has one more, last: the
    /// layer's copy, which is not an output track of its own.
    pub tracks: Vec<RemuxTrack>,
}

/// How a copy pass writes one stream of a play item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RemuxTrack {
    /// Copied as it is.
    Copy { stream_id: u32 },
    /// Blu-ray LPCM, written losslessly as FLAC.
    Lpcm { stream_id: u32 },
    /// HDMV TrueHD. Its packet id also carries an AC-3 core, which the copy
    /// writes as the next stream of the piece and the join leaves out.
    Truehd { stream_id: u32 },
}

impl RemuxTrack {
    /// The packet id the track is read from.
    pub fn stream_id(self) -> u32 {
        match self {
            Self::Copy { stream_id }
            | Self::Lpcm { stream_id }
            | Self::Truehd { stream_id, .. } => stream_id,
        }
    }
}

/// A chapter mark on the title's timeline, which starts at zero with the
/// first item's in-time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscChapter {
    pub at_45k: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Blu-ray LPCM audio.
pub const CODING_LPCM: u8 = 0x80;
/// Blu-ray Dolby TrueHD audio, carried with an AC-3 core on its packet id.
pub const CODING_TRUEHD: u8 = 0x83;
/// HEVC video; also the coding of a Dolby Vision enhancement layer.
pub const CODING_HEVC: u8 = 0x24;
/// The playlist sub-path type of a Dolby Vision enhancement layer.
pub const SUBPATH_DOLBY_VISION_LAYER: u8 = 10;

/// The Matroska codec id a copy writes for a Blu-ray coding type; `None`
/// for one the copy does not carry.
pub fn matroska_codec_id(coding_type: u8) -> Option<&'static str> {
    Some(match coding_type {
        0x01 => "V_MPEG1",
        0x02 => "V_MPEG2",
        0x1b => "V_MPEG4/ISO/AVC",
        0x24 => "V_MPEGH/ISO/HEVC",
        0xea => "V_MS/VFW/FOURCC",
        CODING_LPCM => "A_FLAC",
        0x81 => "A_AC3",
        0x82 | 0x85 | 0x86 => "A_DTS",
        CODING_TRUEHD => "A_TRUEHD",
        0x84 => "A_EAC3",
        0x90 => "S_HDMV/PGS",
        _ => return None,
    })
}
