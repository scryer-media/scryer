use crate::types::acquisition::*;

impl From<scryer_application::DiscAudioCodec> for ManualImportDiscAudioCodecValue {
    fn from(value: scryer_application::DiscAudioCodec) -> Self {
        use scryer_application::DiscAudioCodec as Codec;
        match value {
            Codec::Lpcm => Self::Lpcm,
            Codec::Ac3 => Self::Ac3,
            Codec::Dts => Self::Dts,
            Codec::TrueHd => Self::TrueHd,
            Codec::Eac3 => Self::Eac3,
            Codec::DtsHdHra => Self::DtsHdHra,
            Codec::DtsHdMa => Self::DtsHdMa,
            Codec::Other => Self::Other,
        }
    }
}

impl From<scryer_application::DiscAudioLayout> for ManualImportDiscAudioLayoutValue {
    fn from(value: scryer_application::DiscAudioLayout) -> Self {
        use scryer_application::DiscAudioLayout as Layout;
        match value {
            Layout::Mono => Self::Mono,
            Layout::Stereo => Self::Stereo,
            Layout::MultiChannel => Self::MultiChannel,
            Layout::StereoAndMultiChannel => Self::StereoAndMultiChannel,
        }
    }
}

impl From<scryer_domain::OpticalChapterRange> for OpticalChapterRangePayload {
    fn from(value: scryer_domain::OpticalChapterRange) -> Self {
        let chapter = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
        Self {
            first: chapter(value.first),
            last: chapter(value.last),
        }
    }
}

impl From<scryer_application::optical::OpticalTitleChapter> for OpticalTitleChapterPayload {
    fn from(value: scryer_application::optical::OpticalTitleChapter) -> Self {
        Self {
            number: i32::try_from(value.number).unwrap_or(i32::MAX),
            start: value.start_seconds,
            cut: value.cut.into(),
        }
    }
}

impl From<scryer_domain::OpticalPieceOrigin> for OpticalPieceOriginValue {
    fn from(value: scryer_domain::OpticalPieceOrigin) -> Self {
        use scryer_domain::OpticalPieceOrigin as Origin;
        match value {
            Origin::Menu => Self::Menu,
            Origin::Operator => Self::Operator,
        }
    }
}

impl From<scryer_domain::OpticalChapterCut> for OpticalChapterCutValue {
    fn from(value: scryer_domain::OpticalChapterCut) -> Self {
        use scryer_domain::OpticalChapterCut as Cut;
        match value {
            Cut::Clean => Self::Clean,
            Cut::InsideVideoObject => Self::InsideVideoObject,
            Cut::NotPossible => Self::NotPossible,
        }
    }
}

impl From<scryer_domain::OpticalSplitStatus> for OpticalSplitStatusValue {
    fn from(value: scryer_domain::OpticalSplitStatus) -> Self {
        use scryer_domain::OpticalSplitStatus as Status;
        match value {
            Status::Split => Self::Split,
            Status::NoMenu => Self::NoMenu,
            Status::MenuNotRead => Self::MenuNotRead,
            Status::NoChapterButtons => Self::NoChapterButtons,
            Status::StartsUnclear => Self::StartsUnclear,
            Status::SeparateTitles => Self::SeparateTitles,
            Status::NotSplittable => Self::NotSplittable,
        }
    }
}

impl From<scryer_application::DiscFolderTitles> for ManualImportDiscFolderPayload {
    fn from(value: scryer_application::DiscFolderTitles) -> Self {
        let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
        Self {
            hold_reason_code: value.hold_reason.map(|reason| reason.code().to_owned()),
            automatic_title_id: value.automatic_title_id,
            title_count: count(value.title_count),
            titles: value.titles.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<scryer_application::DiscFolderTitle> for ManualImportDiscFolderTitlePayload {
    fn from(title: scryer_application::DiscFolderTitle) -> Self {
        let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
        Self {
            id: title.id,
            duration_seconds: title.duration_seconds,
            chapter_count: count(title.chapter_count),
            clip_count: count(title.clip_count),
            angle_count: i32::try_from(title.angle_count).unwrap_or(i32::MAX),
            audio_tracks: title
                .audio
                .into_iter()
                .map(|track| ManualImportDiscAudioTrackPayload {
                    language: track.language,
                    codec: track.codec.into(),
                    channels: track.channels.map(i32::from),
                    layout: track.layout.map(Into::into),
                })
                .collect(),
            subtitle_tracks: title
                .subtitles
                .into_iter()
                .map(|track| ManualImportDiscSubtitleTrackPayload {
                    language: track.language,
                })
                .collect(),
            dolby_vision: title.dolby_vision,
            same_clips_as: title.same_clips_as,
            same_clips_copied_title_id: title.same_clips_copied_title_id,
            part_of: title.part_of.map(|part| ManualImportDiscTitlePartPayload {
                title_id: part.title_id,
                item: part
                    .item
                    .map(|item| i32::try_from(item).unwrap_or(i32::MAX)),
                chapters: part.chapters.map(Into::into),
            }),
            part_count: count(title.part_count),
            play_all: title.play_all,
            possible_play_all: title.possible_play_all,
            piece_origin: title.split.origin.map(Into::into),
            unused_chapters: title
                .split
                .unused_chapters
                .into_iter()
                .map(Into::into)
                .collect(),
            chapters: title.split.chapters.into_iter().map(Into::into).collect(),
            split_status: title.split.status.map(Into::into),
        }
    }
}
