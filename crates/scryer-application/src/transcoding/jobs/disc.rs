//! What a disc job reads and writes: one Blu-ray or DVD title copied play
//! item by play item into one Matroska file, then encoded like any file when
//! its profile asks for that. A DVD title's play items are its runs of
//! cells that play on from one another in its video object files.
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

#[cfg(feature = "runtime-media-analysis")]
/// A stretch of a disc's clip in a file of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldRange {
    pub(crate) range: scryer_transcode_command::MergedRange,
    /// The file, as a play item names its clip.
    pub(crate) file: String,
}

#[cfg(feature = "runtime-media-analysis")]
/// Stretches of clips, found by what they hold.
pub(crate) struct HeldRanges<'a> {
    /// By clip, its path in upper case: the stretches by where they start,
    /// each with its place in the list they came in.
    by_clip: std::collections::HashMap<String, Vec<(usize, &'a HeldRange)>>,
}

#[cfg(feature = "runtime-media-analysis")]
impl<'a> HeldRanges<'a> {
    pub(crate) fn new(ranges: &'a [HeldRange]) -> Self {
        let mut by_clip = std::collections::HashMap::<String, Vec<_>>::new();
        for (index, held) in ranges.iter().enumerate() {
            by_clip
                .entry(held.range.path.to_ascii_uppercase())
                .or_default()
                .push((index, held));
        }
        for clip in by_clip.values_mut() {
            clip.sort_by_key(|(_, held)| held.range.offset);
        }
        Self { by_clip }
    }

    /// The place in the list of the one stretch that holds the `length`
    /// bytes of the clip `path` from `offset`, and where in it they start.
    pub(crate) fn find(&self, path: &str, offset: u64, length: u64) -> Option<(usize, u64)> {
        let (index, _, at) = self.held(path, offset, length)?;
        Some((index, at))
    }

    fn held(&self, path: &str, offset: u64, length: u64) -> Option<(usize, &'a HeldRange, u64)> {
        let clip = self.by_clip.get(&path.to_ascii_uppercase())?;
        let after = clip.partition_point(|(_, held)| held.range.offset <= offset);
        let (index, held) = *clip.get(after.checked_sub(1)?)?;
        let at = offset - held.range.offset;
        (at.checked_add(length)? <= held.range.length).then_some((index, held, at))
    }
}

/// A disc job's title, its play items and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscRemux {
    /// The disc folder: the directory that holds `BDMV` or `VIDEO_TS`.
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
    /// What a DVD title's copy needs beside its streams; `None` for a
    /// Blu-ray title. Its pieces are MPEG program streams, and its streams
    /// are named by the ids ffmpeg's program stream reader gives them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvd: Option<DvdPicture>,
    /// Whether the title came from the disc as one file, made by MakeMKV,
    /// instead of being copied item by item. The file is the import's own,
    /// in the import's folder: the job never removes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub delivered: bool,
    /// The copy of the disc the title's worker holds, with the files the
    /// title plays: the copy pass reads them there, and only that worker can
    /// run it. `None` when the disc folder is Scryer's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_copy: Option<scryer_domain::OpticalHeldCopy>,
    /// The title's file that worker made in its own scratch, which it also
    /// encodes. `None` until it has, and for a title whose file is Scryer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_title: Option<super::worker_title::WorkerTitle>,
}

/// A DVD title's picture size and subpicture palette, which its VobSub
/// subtitle tracks carry in their codec private data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DvdPicture {
    /// The title's video codec, from its IFO.
    pub video: DvdVideoCodec,
    pub width: u32,
    pub height: u32,
    /// The title's sixteen subpicture colours, each `0x00YYCrCb`.
    pub palette: Vec<u32>,
}

impl DvdPicture {
    /// The VobSub codec private data of the title's subtitle tracks: the
    /// index file's `size` and `palette` lines, the colours as RGB.
    pub fn vobsub_private(&self) -> String {
        let colours: Vec<String> = self
            .palette
            .iter()
            .map(|&colour| {
                let [_, y, cr, cb] = colour.to_be_bytes();
                let [r, g, b] = ycrcb_to_rgb(y, cr, cb);
                format!("{r:02x}{g:02x}{b:02x}")
            })
            .collect();
        format!(
            "size: {}x{}\npalette: {}\n",
            self.width,
            self.height,
            colours.join(", ")
        )
    }
}

/// A studio-range BT.601 colour as full-range RGB, as DVD players show a
/// subpicture palette entry.
fn ycrcb_to_rgb(y: u8, cr: u8, cb: u8) -> [u8; 3] {
    let y = 1.164 * (f64::from(y) - 16.0);
    let cr = f64::from(cr) - 128.0;
    let cb = f64::from(cb) - 128.0;
    let clamp = |value: f64| value.round().clamp(0.0, 255.0) as u8;
    [
        clamp(y + 1.596 * cr),
        clamp(y - 0.813 * cr - 0.391 * cb),
        clamp(y + 2.018 * cb),
    ]
}

impl DiscRemux {
    /// The title as bytes that name it: the same title gives the same bytes.
    pub fn identity(&self) -> Vec<u8> {
        scryer_codec::json::to_vec(self).unwrap_or_default()
    }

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
        for path in self.items.iter().flat_map(DiscItem::clip_paths) {
            if records.contains_key(path) {
                continue;
            }
            let record = disk
                .record_followed_blocking(&root.join(path))
                .map_err(|fit| (path.to_owned(), fit))?;
            records.insert(path.to_owned(), record);
        }
        self.clip_records = records;
        Ok(())
    }

    /// Whether each clip play item `item` was copied from still holds the
    /// file recorded of it when the job was queued, as the disk service
    /// judges it: the first that does not. An item or clip with no record
    /// did not read. Blocking; one probe per clip the item reads.
    pub(crate) fn item_clip_fit_blocking(
        &self,
        disk: &crate::disk::Disk,
        item: usize,
    ) -> crate::disk::Fit {
        let Some(item) = self.items.get(item) else {
            return crate::disk::Fit::Unread(format!("the title has no play item {item}"));
        };
        // Its worker read the clip from its own copy, against the hash the
        // copy was recorded with, and ends the pass where one differs.
        if self.worker_copy.is_some() {
            return crate::disk::Fit::Fits;
        }
        for (path, extent) in item.clip_paths().zip(self.extents(item)) {
            let Some(record) = self.clip_records.get(path) else {
                return crate::disk::Fit::Unread(format!("no record was taken of clip {path}"));
            };
            let fit = disk.still_fits_record_followed_blocking(&extent.path, record);
            if !matches!(fit, crate::disk::Fit::Fits) {
                return fit;
            }
        }
        crate::disk::Fit::Fits
    }

    /// The play item copied next: the first the title's file does not
    /// hold; past the last when every one is appended. A DVD title keeps
    /// every item's piece and appends them together, so until every item is
    /// copied it is the first item with no piece kept.
    pub fn next_item(&self) -> usize {
        let copied = self.copied_items();
        if self.dvd.is_some() && copied < self.items.len() {
            return copied;
        }
        self.appended as usize
    }

    /// How many play items, from the first, have their piece kept for the
    /// title: a DVD title's items whose copy recorded the streams it
    /// carried. A Blu-ray title keeps none.
    pub fn copied_items(&self) -> usize {
        if self.dvd.is_none() {
            return 0;
        }
        self.items
            .iter()
            .take_while(|item| item.carried.is_some())
            .count()
    }

    /// How much of the title the items copied before the next one play, in
    /// microseconds: each item is copied by a run that counts from its own
    /// start.
    pub fn copied_us(&self) -> u64 {
        self.items
            .iter()
            .take(self.next_item())
            .fold(0u64, |sum, item| {
                sum.saturating_add(u64::from(item.out_45k.saturating_sub(item.in_45k)))
            })
            .saturating_mul(1_000_000)
            / 45_000
    }

    /// Whether every play item of a DVD title has its piece kept, so the
    /// pieces are appended together.
    pub fn every_item_copied(&self) -> bool {
        self.dvd.is_some() && self.copied_items() == self.items.len()
    }

    /// The bytes of the items whose piece is not kept yet.
    pub fn uncopied_bytes(&self) -> u64 {
        self.items
            .iter()
            .skip(self.copied_items())
            .fold(0u64, |sum, item| sum.saturating_add(item.bytes()))
    }

    /// The room in scratch the title still needs: a Blu-ray title the bytes
    /// it has still to add and the largest item's piece; a DVD title the
    /// pieces it has still to copy and the whole title's file beside them.
    pub fn scratch_need(&self) -> u64 {
        if self.dvd.is_some() {
            return self
                .uncopied_bytes()
                .saturating_add(self.unappended_bytes());
        }
        self.unappended_bytes()
            .saturating_add(self.largest_item_bytes())
    }

    /// The byte ranges the item's copy reads, in order: its clip's, then
    /// those of [`DiscItem::continued`].
    pub fn extents(&self, item: &DiscItem) -> Vec<super::SourceExtent> {
        let root = crate::stored_paths::stored_path_to_path_buf(&self.root);
        std::iter::once((&item.clip_path, item.offset, item.length))
            .chain(
                item.continued
                    .iter()
                    .map(|part| (&part.clip_path, part.offset, part.length)),
            )
            .map(|(path, offset, length)| super::SourceExtent {
                path: root.join(path),
                offset,
                length,
            })
            .collect()
    }

    /// The byte ranges of the worker's copy a play item reads, in play
    /// order. `None` when the disc folder is Scryer's own, or when the
    /// worker's copy lacks a file the item plays.
    pub fn kept_extents(&self, item: &DiscItem) -> Option<super::KeptDiscSource> {
        let copy = self.worker_copy.as_ref()?;
        let extents = std::iter::once((&item.clip_path, item.offset, item.length))
            .chain(
                item.continued
                    .iter()
                    .map(|part| (&part.clip_path, part.offset, part.length)),
            )
            .map(|(path, offset, length)| {
                let file = copy.files.iter().position(|file| file.path == *path)?;
                Some(super::KeptDiscExtent {
                    file,
                    offset,
                    length,
                })
            })
            .collect::<Option<_>>()?;
        Some(super::KeptDiscSource {
            copy: copy.clone(),
            extents,
            title: None,
        })
    }

    /// Whether the title's file is, or is to be, its worker's: made there of
    /// the copy it holds, and encoded there.
    pub fn is_worker_title(&self) -> bool {
        self.worker_copy.is_some()
            && match self.stage {
                DiscStage::Remux => false,
                DiscStage::Title => true,
                DiscStage::Encode => self.worker_title.is_some(),
            }
    }

    /// The whole title as its worker makes it: the byte ranges of its copy
    /// every play item reads, end to end, and how they become the title.
    pub fn kept_title(&self) -> Option<super::KeptDiscSource> {
        let extents = self
            .items
            .iter()
            .map(|item| self.kept_extents(item).map(|kept| kept.extents))
            .collect::<Option<Vec<_>>>()?;
        Some(super::KeptDiscSource {
            copy: self.worker_copy.clone()?,
            extents: extents.into_iter().flatten().collect(),
            title: Some(Box::new(Self {
                // A handle of the source names what is read, not how far the
                // job is with it.
                stage: DiscStage::Title,
                worker_title: None,
                ..self.clone()
            })),
        })
    }

    /// The room the title's worker needs to make its file: the file, the
    /// largest play item's piece beside it.
    pub fn worker_title_need(&self) -> u64 {
        self.total_bytes().saturating_add(self.largest_item_bytes())
    }

    #[cfg(feature = "runtime-media-analysis")]
    /// Take the files the title plays from `copy`, which a worker holds, as
    /// what its copy passes read. Gives back the first clip the copy lacks,
    /// or holds shorter than the title plays it.
    pub(crate) fn read_from_worker(
        &mut self,
        copy: &scryer_domain::OpticalHeldCopy,
    ) -> Result<(), String> {
        let held: std::collections::HashMap<String, &scryer_domain::OpticalHeldFile> = copy
            .files
            .iter()
            .map(|file| (file.path.to_ascii_uppercase(), file))
            .collect();
        let mut played = std::collections::BTreeMap::new();
        for item in &self.items {
            let parts = std::iter::once((&item.clip_path, item.offset, item.length)).chain(
                item.continued
                    .iter()
                    .map(|part| (&part.clip_path, part.offset, part.length)),
            );
            for (path, offset, length) in parts {
                let file = held
                    .get(&path.to_ascii_uppercase())
                    .filter(|file| {
                        offset
                            .checked_add(length)
                            .is_some_and(|end| end <= file.size)
                    })
                    .ok_or_else(|| path.clone())?;
                played
                    .entry(path.clone())
                    .or_insert_with(|| scryer_domain::OpticalHeldFile {
                        path: path.clone(),
                        ..(*file).clone()
                    });
            }
        }
        self.worker_copy = Some(scryer_domain::OpticalHeldCopy {
            worker_id: copy.worker_id.clone(),
            read: copy.read.clone(),
            files: played.into_values().collect(),
        });
        Ok(())
    }

    #[cfg(feature = "runtime-media-analysis")]
    /// Take what the title plays from `ranges`, files of their own that each
    /// hold one stretch of a clip: every play item then names its file and
    /// where in it it starts. Gives back the first clip a play item reads
    /// past what is held of it.
    pub(crate) fn read_from_ranges(&mut self, ranges: &HeldRanges<'_>) -> Result<(), String> {
        let take = |path: &mut String, offset: &mut u64, length: u64| match ranges
            .held(path, *offset, length)
        {
            Some((_, held, at)) => {
                path.clone_from(&held.file);
                *offset = at;
                Ok(())
            }
            None => Err(path.clone()),
        };
        for item in &mut self.items {
            take(&mut item.clip_path, &mut item.offset, item.length)?;
            for part in &mut item.continued {
                take(&mut part.clip_path, &mut part.offset, part.length)?;
            }
        }
        Ok(())
    }

    /// The bytes every play item reads, summed.
    pub fn total_bytes(&self) -> u64 {
        self.items
            .iter()
            .fold(0u64, |sum, item| sum.saturating_add(item.bytes()))
    }

    /// Whether the title carries a Dolby Vision enhancement layer.
    pub fn has_dolby_vision(&self) -> bool {
        self.dolby_vision_layer.is_some()
    }

    /// The largest number of bytes one play item reads.
    pub fn largest_item_bytes(&self) -> u64 {
        self.items.iter().map(DiscItem::bytes).max().unwrap_or(0)
    }

    /// The bytes of the items not yet added to the title.
    pub fn unappended_bytes(&self) -> u64 {
        self.items
            .iter()
            .skip(self.next_item())
            .fold(0u64, |sum, item| sum.saturating_add(item.bytes()))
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
    /// The worker that holds the title's disc makes the title's file, in its
    /// own scratch, and says what it made.
    Title,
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
    /// The clip, relative to the disc folder (`BDMV/STREAM/00010.m2ts`,
    /// `VIDEO_TS/VTS_01_1.VOB`).
    pub clip_path: String,
    /// Where the range starts in the clip file.
    pub offset: u64,
    /// How many bytes the range holds.
    pub length: u64,
    /// The ranges read after this one, in order: a DVD item whose cells run
    /// on into the title set's next video object file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub continued: Vec<DiscPart>,
    /// The item's in-time and out-time on its clip's 45 kHz clock.
    pub in_45k: u32,
    pub out_45k: u32,
    /// The playlist's connection condition: `1` a cut, `5` and `6` seamless.
    pub connection: u8,
    /// Per output track, in output order: how the copy writes it. A title
    /// with a Dolby Vision enhancement layer has one more, last: the
    /// layer's copy, which is not an output track of its own.
    pub tracks: Vec<RemuxTrack>,
    /// A DVD item whose piece is kept: the stream ids of [`Self::tracks`]
    /// its video objects carry, as the copy pass found them. Its piece holds
    /// those streams, in output order, and no others. `None` for an item not
    /// copied yet and for every Blu-ray item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<Vec<u32>>,
}

impl DiscItem {
    /// The bytes the item's copy reads.
    pub fn bytes(&self) -> u64 {
        self.continued
            .iter()
            .fold(self.length, |sum, part| sum.saturating_add(part.length))
    }

    /// The clips the item reads, in order.
    pub fn clip_paths(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.clip_path.as_str())
            .chain(self.continued.iter().map(|part| part.clip_path.as_str()))
    }
}

/// A further byte range a play item reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscPart {
    /// The file, relative to the disc folder.
    pub clip_path: String,
    pub offset: u64,
    pub length: u64,
}

/// How a copy pass writes one stream of a play item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RemuxTrack {
    /// Copied as it is.
    Copy { stream_id: u32 },
    /// Blu-ray or DVD LPCM, written losslessly as FLAC.
    Lpcm { stream_id: u32 },
    /// HDMV TrueHD. Its packet id also carries an AC-3 core, which the copy
    /// writes as the next stream of the piece and the join leaves out.
    Truehd { stream_id: u32 },
}

impl RemuxTrack {
    /// The packet id the track is read from; for a DVD, the id ffmpeg's
    /// program stream reader gives the stream.
    pub fn stream_id(self) -> u32 {
        match self {
            Self::Copy { stream_id }
            | Self::Lpcm { stream_id }
            | Self::Truehd { stream_id, .. } => stream_id,
        }
    }
}

/// The video of a DVD title, as its IFO names it: what the copy tells ffmpeg
/// to read the program stream's video as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DvdVideoCodec {
    Mpeg1,
    Mpeg2,
}

impl DvdVideoCodec {
    /// The codec of a DVD title's video stream as the disc reader names it;
    /// `None` for any other.
    pub fn of(codec: &str) -> Option<Self> {
        match codec {
            "mpeg1video" => Some(Self::Mpeg1),
            "mpeg2video" => Some(Self::Mpeg2),
            _ => None,
        }
    }

    /// The Matroska codec id the copy writes the video with.
    pub fn matroska_codec_id(self) -> &'static str {
        match self {
            Self::Mpeg1 => "V_MPEG1",
            Self::Mpeg2 => "V_MPEG2",
        }
    }

    /// The disc's coding type byte for the video, as a Blu-ray names it.
    pub fn coding_type(self) -> u8 {
        match self {
            Self::Mpeg1 => 0x01,
            Self::Mpeg2 => 0x02,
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

/// The Matroska codec id a DVD copy writes for a stream ffmpeg's program
/// stream reader names `stream_id`, with whether it is DVD LPCM; `None` for
/// a stream the copy does not carry.
pub fn dvd_codec(stream_id: u32) -> Option<(DiscTrackKind, &'static str, bool)> {
    Some(match stream_id {
        0x1e0 => (DiscTrackKind::Video, "V_MPEG2", false),
        0x1c0..=0x1c7 => (DiscTrackKind::Audio, "A_MPEG/L2", false),
        0x80..=0x87 => (DiscTrackKind::Audio, "A_AC3", false),
        0x88..=0x8f => (DiscTrackKind::Audio, "A_DTS", false),
        0xa0..=0xa7 => (DiscTrackKind::Audio, "A_FLAC", true),
        0x20..=0x3f => (DiscTrackKind::Subtitle, "S_VOBSUB", false),
        _ => return None,
    })
}
