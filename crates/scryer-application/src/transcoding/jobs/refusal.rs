//! Stable names for what refuses, fails, holds or pauses a transcode job.
//!
//! Each one travels beside the English sentence as `extensions.reason`, and
//! a job's stored reason is one of them, so a client can say the same thing
//! in its own language instead of showing or matching the sentence. A name
//! states the condition, never the wording, and is API once released.

/// What refuses, fails, holds or pauses a transcode job: one variant per
/// condition, each with its stable wire code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeJobReason {
    /// No transcode job has the given id.
    NotFound,
    /// No media file has the given id.
    MediaFileNotFound,
    /// No transcode profile has the given id.
    ProfileNotFound,
    /// The media file already has a transcode that has not ended.
    AlreadyQueued,
    /// The queue holds as many jobs that have not ended as it takes.
    QueueFull,
    /// The media file has not been analyzed, so its streams are not known.
    SourceNotAnalyzed,
    /// The media file's container is not one a transcode reads.
    SourceFormatUnsupported,
    /// The profile is a Remux profile, which applies to Blu-ray discs only, so
    /// a transcode of a media file would change nothing.
    NothingToChange,
    /// The media file has attachments, no track beside the video to carry them
    /// in the side stream, and a container whose header the join cannot read
    /// them from (only Matroska's); `guard` holds the pass builder's code.
    AttachmentsWithoutSideTrack,
    /// A pass ended with another number of attachments in its side stream than
    /// the source has; `expectedAttachments` and `foundAttachments` hold both.
    AttachmentsLost,
    /// The media file has a subtitle track the output cannot carry (TTML,
    /// teletext, or a codec Scryer does not know); `stream` and `codec` name it.
    SubtitleUnsupported,
    /// The profile asks for a setting a transcode cannot carry out yet; the
    /// `setting` fact names it.
    SettingUnsupported,
    /// The job is in a state the request cannot apply to.
    StateConflict,
    /// Passes kept failing; the `passEnd` fact holds the last pass's end code.
    PassFailed,
    /// The worker refused the pass before running it; the `passEnd` fact holds
    /// its end code and `guard` the worker's guard code when it sent one.
    PassRefused,
    /// The worker would not take the job.
    WorkerRefused,
    /// The source is larger or smaller than a worker takes.
    SourceSizeOutOfRange,
    /// The source file could not be read.
    SourceUnreadable,
    /// Every piece is in, but this build cannot join them into one file yet.
    AssemblyUnavailable,
    /// Joining the pieces into one file failed; the `joinReason` fact holds
    /// the join's own code when it gave one.
    AssemblyFailed,
    /// The joined file differs from its source: a track starts or ends apart
    /// from where it does in the source, a video track holds no frames, the
    /// file holds another number of tracks, a video segment the run made is
    /// missing from the join, or a copied track holds other bytes than the
    /// source served to its run. Nothing is placed and the source is untouched.
    /// `check` names the check (`tracks`, `start`, `end`, `packets`,
    /// `segments`, `content`), `stream` the source stream when one track
    /// differs, and `sourceValue` and `outputValue` the two values: milliseconds
    /// from each file's earliest track start, or a count (for `segments`, the
    /// first missing segment number and the segments joined). For `content`
    /// they are the milliseconds, in each file's own time, of the first packet
    /// of the source's packets that differ and of the output packet found in
    /// their place.
    OutputTrackMismatch,
    /// Scryer's transcode scratch has less free space than the job writes
    /// next; the job waits for room instead of failing. The `availableBytes`
    /// and `requiredBytes` facts hold the figures.
    WaitingForScratchSpace,
    /// An administrator paused the job.
    PausedByOperator,
    /// A blocked schedule window stopped the job.
    PausedBySchedule,
    /// The pause switch stopped the job.
    PausedByPauseSwitch,
    /// The source file's size changed after the job was queued; the
    /// `expectedSize` fact holds the size queued and `foundSize` the size found,
    /// when it was read.
    SourceChanged,
    /// A media-file event said the source was replaced, moved or deleted
    /// before the job finished reading it; the job was cancelled.
    SourceMoved,
    /// A recorded scratch path lies outside Scryer's transcode scratch folder,
    /// so it was not deleted.
    ScratchPathOutside,
    /// Waiting: transcoding is outside its allowed weekly windows.
    WaitingForSchedule,
    /// Waiting: transcoding is paused by the pause switch.
    WaitingForPauseSwitch,
    /// Waiting: no worker is connected and takes jobs.
    WaitingForWorker,
    /// Waiting: every worker that could run it is busy.
    WaitingForFreeWorker,
    /// Waiting: no connected worker can run the profile's encoder.
    WaitingForCapableWorker,
    /// Waiting: a connected worker can run the profile's encoder, but none of
    /// them lists 10-bit output for it.
    WaitingForTenBitEncoder,
    /// Waiting: the job keeps the source's Dolby Vision, and a connected worker
    /// can run the profile's encoder, but no worker's ffmpeg lists Dolby Vision
    /// coding for it.
    WaitingForDolbyVisionEncoder,
    /// Waiting: a connected worker can run the job, but none is known to read
    /// the pass fields it needs (a bit depth other than the source's, or
    /// attachments).
    WaitingForNewerWorker,
    /// Waiting: a connected worker can run the job, but its ffmpeg is below
    /// the fix level the job needs: Scryer's ffmpeg n9.1-scryer.4 or later,
    /// for a disc copy with LPCM audio, Dolby Vision from a dual-layer
    /// (profile 7) source, colour only the container states, or an odd-sized
    /// picture for x265 or x264. A stock ffmpeg runs the last two. A tone map
    /// to SDR needs an ffmpeg that lists the `zscale`, `tonemap` and
    /// `sidedata` filters.
    WaitingForFfmpegFix,
    /// Waiting: an earlier job is ahead of it in the queue.
    WaitingInQueue,
    /// Waiting: the job's worker disconnected and the job waits for it.
    WaitingForWorkerReturn,
    /// Waiting: the job's last run was lost to its host or connection, and the
    /// next one starts at `retryAt`. `lostRuns` holds the runs lost in a row
    /// without new finished segments.
    WaitingAfterLostRun,
    /// The job's runs were lost to their host or connection too many times in
    /// a row without new finished segments. `lostRuns` holds how many, and
    /// `passEnd` the last loss's own code when it gave one.
    RunsKeptBeingLost,
    /// A running job's worker was away longer than Scryer waits for it, so the
    /// job went back to the queue for another worker. The `awaySeconds` fact
    /// holds how long Scryer waited.
    WorkerAwayTooLong,
    /// The joined output is not smaller than its source, so it was kept out of
    /// the library. The `expectedSize` fact holds the source's size and
    /// `foundSize` the output's.
    NotWorthEncoding,
    /// The joined output failed verification before placement; the
    /// `importReason` fact holds the import check's own code when it gave one.
    OutputRejected,
    /// The verified output could not be placed in the library; the original
    /// was left as it was.
    PlacementFailed,
    /// Waiting: placing the verified output failed because the library's
    /// volume is short of space. The joined file is kept and placement is
    /// tried again when the volume has room or at `retryAt`. `availableBytes`
    /// holds the volume's free bytes when they were read, `requiredBytes` the
    /// joined file's size, `placementCause` the failure's own code when it gave
    /// one, and `placementAttempts` the attempts so far.
    PlacementWaitingForSpace,
    /// Waiting: placing the verified output failed for a reason that may pass
    /// (the library's share or the store failed for now, or the quality
    /// profile holds no keep or delete choice). The joined file is kept and
    /// placement is tried again at `retryAt`. `placementCause` holds the
    /// failure's own code when it gave one, and `placementAttempts` the
    /// attempts so far.
    PlacementWaiting,
    /// The path the transcode would be placed at holds another file; nothing
    /// was overwritten and the original was left as it was.
    DestinationTaken,
    /// The quality profile names the transcode profile but holds no readable
    /// keep or delete choice; the original was left as it was.
    OriginalNotChosen,
    /// The episode job's file is no longer linked to any episode, so its
    /// transcode was not placed; the original was left as it was.
    EpisodeUnlinked,
    /// Scryer stopped without shutting down while it ran part of the job
    /// itself too many times, so that part may be what stops it; the job is not
    /// started again. The `phase` fact names the part and `scryerDeaths` how
    /// many times.
    DiedWithScryer,
    /// A part of the job Scryer runs itself panicked; the `phase` fact names
    /// the part. The job is not started again.
    RunPanicked,
    /// Scryer's own ffmpeg was ended by a signal or crashed instead of exiting;
    /// the `signal` fact holds the signal on Unix, and `exitCode` the crash
    /// status on Windows. The job is not started again.
    FfmpegCrashed,
    /// A disc job's piece did not join the film's file cleanly at its seam, or
    /// its length did not match its play item. The `discItem` fact names the
    /// item and `joinReason` the join's own code. The job is not run again.
    DiscSeamCheckFailed,
    /// A disc job's piece did not hold the tracks the plan names, in its order
    /// and with its codecs. The `discItem` fact names the item and `discTrack`
    /// the first track that differs. The job is not run again.
    DiscTrackMismatch,
    /// A clip of a disc job's disc changed size, or went, after the job was
    /// queued; the import is held again. `expectedSize` and `foundSize` hold
    /// the sizes when one was read.
    DiscSourceChanged,
    /// Appending a disc job's piece to the film's file failed for a reason other
    /// than its seam or its tracks. The `discItem` fact names the item and
    /// `joinReason` the join's own code.
    DiscAppendFailed,
    /// A disc job's Dolby Vision could not be carried into the film's file:
    /// the join could not merge a piece's two layers into one track (the
    /// `discItem` fact names the item and `joinReason` the join's own code), or
    /// the profile now converts the audio while it copies the video, a rewrite
    /// that may drop the enhancement layer's configuration. Nothing is written
    /// without it; the job is not run again.
    DiscDolbyVisionNotCarried,
    /// The source has Dolby Vision that an encode cannot carry: a profile or
    /// base layer other than an HDR10, HLG or SDR compatible one (profile 7 or
    /// 8 HEVC), or one whose colour tags do not say which, or profile 5 for an
    /// AV1 encode or with colour tags other than IPT or unspecified. The
    /// `doviProfile`
    /// and `doviCompatibilityId` facts hold what the source's record says.
    /// The profile can drop Dolby Vision on purpose with "Keep HDR, drop Dolby
    /// Vision".
    DolbyVisionSourceUnsupported,
    /// The source has Dolby Vision and the profile keeps it, but a profile
    /// setting rules out every encoder that writes it: only software encoders
    /// carry it, at 10 bits (SVT-AV1 or libaom for AV1, x265 for HEVC). The
    /// `setting` fact names the setting.
    DolbyVisionSettingUnsupported,
    /// The job was to carry the source's Dolby Vision, and the joined output
    /// has none, or another profile than the one expected; it was kept out of
    /// the library. `expectedDoviProfile` holds the profile expected and
    /// `doviProfile` the one found, when there is one.
    DolbyVisionLost,
    /// The profile writes SDR and the source is Dolby Vision profile 5, whose
    /// picture has no HDR10 base a tone map can convert. `setting` names
    /// `video.hdr`; `doviProfile` and `doviCompatibilityId` hold what the
    /// source's record says.
    TonemapDolbyVisionIpt,
    /// The profile writes SDR and the source is HDR, but its analysis says
    /// neither its transfer (PQ or HLG) nor a Dolby Vision base layer that
    /// does, so there is nothing to tone map from. `setting` names
    /// `video.hdr`, with the Dolby Vision facts when the source has a record.
    TonemapSourceUnknown,
    /// A retry was asked of a job whose subject is not a media file, such as a
    /// held disc import's copy; the import queues its copy again itself.
    RetryUnsupportedSubject,
    /// The pieces a job held were made with another pass, another ffmpeg or
    /// another source than its next run's, so they were dropped and the run
    /// started from the beginning. Kept on the job beside the run it names.
    ResumeSettingsChanged,
    /// The source video is interlaced, and an encode does not deinterlace yet,
    /// so it would keep the combing. The job is not started; copying the video
    /// is unaffected. `stream` names the video and `fieldOrder` gives its
    /// order. When the analysis read the pictures, `pictures` and
    /// `interlacedPictures` say how many it read and how many were interlaced:
    /// at least as many as were progressive.
    SourceInterlaced,
    /// The analysis did not read the source video's pictures and its sequence
    /// header allows interlacing, so it cannot tell whether the pictures are
    /// interlaced, and an encode is not started. `stream` names the video and
    /// `codec` its codec; analyzing the file again settles it.
    SourceScanUnknown,
    /// x265 would not start the encode: the source's Dolby Vision becomes
    /// profile 8.1, which x265 writes only with the HDR10 mastering display,
    /// and the source's first frame carries none. `exitCode` holds ffmpeg's
    /// exit status. Every run of the same source stops the same way, so the
    /// job is not run again. The profile can drop Dolby Vision on purpose with
    /// "Keep HDR, drop Dolby Vision", or encode AV1.
    DolbyVisionNeedsMasteringDisplay,
    /// The packets of the source audio stream an Opus track is made from give
    /// no place a decoder can start, so after a stop that track alone is made
    /// again from the source's start.
    ResumeOpusNoGrid,
    /// The source names no Cues, so where its demuxer lands on a seek is not
    /// known, and an Opus track made from it is made again from the source's
    /// start after a stop.
    ResumeOpusNoCues,
    /// Near where a run goes on, the packets of the source audio stream an
    /// Opus track is made from lie on no one phase within reach, so that
    /// track alone is made again from the source's start in that run.
    ResumeOpusPhaseBreak,
    /// An Expert profile's video arguments name no encoder, or one a transcode
    /// does not run: only the AV1, HEVC and H.264 encoders Scryer routes. `field`
    /// names the arguments and `encoder` the name they give, when they give one.
    ExpertEncoderUnknown,
    /// An Expert profile's video encode of a source whose length the analysis
    /// did not give: the output's bound is taken from it.
    ExpertDurationUnknown,
    /// An Expert profile's encode whose output mediaprobe does not read as
    /// AV1, HEVC or H.264 video in Matroska; the original is left as it was.
    ExpertOutputFormat,
    /// The job was cancelled because the instance turned its facet off. It
    /// carries the settings area's code, the same one the facet guard
    /// refuses with.
    FacetDisabled,
}

impl TranscodeJobReason {
    /// Every reason, in the order the codes are listed.
    pub const ALL: [Self; 75] = [
        Self::NotFound,
        Self::MediaFileNotFound,
        Self::ProfileNotFound,
        Self::AlreadyQueued,
        Self::QueueFull,
        Self::SourceNotAnalyzed,
        Self::SourceFormatUnsupported,
        Self::NothingToChange,
        Self::AttachmentsWithoutSideTrack,
        Self::AttachmentsLost,
        Self::SubtitleUnsupported,
        Self::SettingUnsupported,
        Self::StateConflict,
        Self::PassFailed,
        Self::PassRefused,
        Self::WorkerRefused,
        Self::SourceSizeOutOfRange,
        Self::SourceUnreadable,
        Self::AssemblyUnavailable,
        Self::AssemblyFailed,
        Self::OutputTrackMismatch,
        Self::WaitingForScratchSpace,
        Self::PausedByOperator,
        Self::PausedBySchedule,
        Self::PausedByPauseSwitch,
        Self::SourceChanged,
        Self::SourceMoved,
        Self::ScratchPathOutside,
        Self::WaitingForSchedule,
        Self::WaitingForPauseSwitch,
        Self::WaitingForWorker,
        Self::WaitingForFreeWorker,
        Self::WaitingForCapableWorker,
        Self::WaitingForTenBitEncoder,
        Self::WaitingForDolbyVisionEncoder,
        Self::WaitingForNewerWorker,
        Self::WaitingForFfmpegFix,
        Self::WaitingInQueue,
        Self::WaitingForWorkerReturn,
        Self::WaitingAfterLostRun,
        Self::RunsKeptBeingLost,
        Self::WorkerAwayTooLong,
        Self::NotWorthEncoding,
        Self::OutputRejected,
        Self::PlacementFailed,
        Self::PlacementWaitingForSpace,
        Self::PlacementWaiting,
        Self::DestinationTaken,
        Self::OriginalNotChosen,
        Self::EpisodeUnlinked,
        Self::DiedWithScryer,
        Self::RunPanicked,
        Self::FfmpegCrashed,
        Self::DiscSeamCheckFailed,
        Self::DiscTrackMismatch,
        Self::DiscSourceChanged,
        Self::DiscAppendFailed,
        Self::DiscDolbyVisionNotCarried,
        Self::DolbyVisionSourceUnsupported,
        Self::DolbyVisionSettingUnsupported,
        Self::DolbyVisionLost,
        Self::TonemapDolbyVisionIpt,
        Self::TonemapSourceUnknown,
        Self::RetryUnsupportedSubject,
        Self::ResumeSettingsChanged,
        Self::SourceInterlaced,
        Self::SourceScanUnknown,
        Self::DolbyVisionNeedsMasteringDisplay,
        Self::ResumeOpusNoGrid,
        Self::ResumeOpusNoCues,
        Self::ResumeOpusPhaseBreak,
        Self::ExpertEncoderUnknown,
        Self::ExpertDurationUnknown,
        Self::ExpertOutputFormat,
        Self::FacetDisabled,
    ];

    /// The reason as clients and storage read it.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotFound => "TRANSCODE_JOB_NOT_FOUND",
            Self::MediaFileNotFound => "TRANSCODE_JOB_MEDIA_FILE_NOT_FOUND",
            Self::ProfileNotFound => "TRANSCODE_JOB_PROFILE_NOT_FOUND",
            Self::AlreadyQueued => "TRANSCODE_JOB_ALREADY_QUEUED",
            Self::QueueFull => "TRANSCODE_JOB_QUEUE_FULL",
            Self::SourceNotAnalyzed => "TRANSCODE_JOB_SOURCE_NOT_ANALYZED",
            Self::SourceFormatUnsupported => "TRANSCODE_JOB_SOURCE_FORMAT_UNSUPPORTED",
            Self::NothingToChange => "TRANSCODE_JOB_NOTHING_TO_CHANGE",
            Self::AttachmentsWithoutSideTrack => "TRANSCODE_JOB_ATTACHMENTS_WITHOUT_SIDE_TRACK",
            Self::AttachmentsLost => "TRANSCODE_JOB_ATTACHMENTS_LOST",
            Self::SubtitleUnsupported => "TRANSCODE_JOB_SUBTITLE_UNSUPPORTED",
            Self::SettingUnsupported => "TRANSCODE_JOB_SETTING_UNSUPPORTED",
            Self::StateConflict => "TRANSCODE_JOB_STATE_CONFLICT",
            Self::PassFailed => "TRANSCODE_JOB_PASS_FAILED",
            Self::PassRefused => "TRANSCODE_JOB_PASS_REFUSED",
            Self::WorkerRefused => "TRANSCODE_JOB_WORKER_REFUSED",
            Self::SourceSizeOutOfRange => "TRANSCODE_JOB_SOURCE_SIZE_OUT_OF_RANGE",
            Self::SourceUnreadable => "TRANSCODE_JOB_SOURCE_UNREADABLE",
            Self::AssemblyUnavailable => "TRANSCODE_JOB_ASSEMBLY_UNAVAILABLE",
            Self::AssemblyFailed => "TRANSCODE_JOB_ASSEMBLY_FAILED",
            Self::OutputTrackMismatch => "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH",
            Self::WaitingForScratchSpace => "TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE",
            Self::PausedByOperator => "TRANSCODE_JOB_PAUSED_BY_OPERATOR",
            Self::PausedBySchedule => "TRANSCODE_JOB_PAUSED_BY_SCHEDULE",
            Self::PausedByPauseSwitch => "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH",
            Self::SourceChanged => "TRANSCODE_JOB_SOURCE_CHANGED",
            Self::SourceMoved => "TRANSCODE_JOB_SOURCE_MOVED",
            Self::ScratchPathOutside => "TRANSCODE_JOB_SCRATCH_PATH_OUTSIDE",
            Self::WaitingForSchedule => "TRANSCODE_JOB_WAITING_FOR_SCHEDULE",
            Self::WaitingForPauseSwitch => "TRANSCODE_JOB_WAITING_FOR_PAUSE_SWITCH",
            Self::WaitingForWorker => "TRANSCODE_JOB_WAITING_FOR_WORKER",
            Self::WaitingForFreeWorker => "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
            Self::WaitingForCapableWorker => "TRANSCODE_JOB_WAITING_FOR_CAPABLE_WORKER",
            Self::WaitingForTenBitEncoder => "TRANSCODE_JOB_WAITING_FOR_TEN_BIT_ENCODER",
            Self::WaitingForDolbyVisionEncoder => "TRANSCODE_JOB_WAITING_FOR_DOLBY_VISION_ENCODER",
            Self::WaitingForNewerWorker => "TRANSCODE_JOB_WAITING_FOR_NEWER_WORKER",
            Self::WaitingForFfmpegFix => "TRANSCODE_JOB_WAITING_FOR_FFMPEG_FIX",
            Self::WaitingInQueue => "TRANSCODE_JOB_WAITING_IN_QUEUE",
            Self::WaitingForWorkerReturn => "TRANSCODE_JOB_WAITING_FOR_WORKER_RETURN",
            Self::WaitingAfterLostRun => "TRANSCODE_JOB_WAITING_AFTER_LOST_RUN",
            Self::RunsKeptBeingLost => "TRANSCODE_JOB_RUNS_KEPT_BEING_LOST",
            Self::WorkerAwayTooLong => "TRANSCODE_JOB_WORKER_AWAY_TOO_LONG",
            Self::NotWorthEncoding => "TRANSCODE_JOB_NOT_WORTH_ENCODING",
            Self::OutputRejected => "TRANSCODE_JOB_OUTPUT_REJECTED",
            Self::PlacementFailed => "TRANSCODE_JOB_PLACEMENT_FAILED",
            Self::PlacementWaitingForSpace => "TRANSCODE_JOB_PLACEMENT_WAITING_FOR_SPACE",
            Self::PlacementWaiting => "TRANSCODE_JOB_PLACEMENT_WAITING",
            Self::DestinationTaken => "TRANSCODE_JOB_DESTINATION_TAKEN",
            Self::OriginalNotChosen => "TRANSCODE_JOB_ORIGINAL_NOT_CHOSEN",
            Self::EpisodeUnlinked => "TRANSCODE_JOB_EPISODE_UNLINKED",
            Self::DiedWithScryer => "TRANSCODE_JOB_DIED_WITH_SCRYER",
            Self::RunPanicked => "TRANSCODE_JOB_RUN_PANICKED",
            Self::FfmpegCrashed => "TRANSCODE_JOB_FFMPEG_CRASHED",
            Self::DiscSeamCheckFailed => "TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED",
            Self::DiscTrackMismatch => "TRANSCODE_JOB_DISC_TRACK_MISMATCH",
            Self::DiscSourceChanged => "TRANSCODE_JOB_DISC_SOURCE_CHANGED",
            Self::DiscAppendFailed => "TRANSCODE_JOB_DISC_APPEND_FAILED",
            Self::DiscDolbyVisionNotCarried => "TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED",
            Self::DolbyVisionSourceUnsupported => "TRANSCODE_JOB_DOLBY_VISION_SOURCE_UNSUPPORTED",
            Self::DolbyVisionSettingUnsupported => "TRANSCODE_JOB_DOLBY_VISION_SETTING_UNSUPPORTED",
            Self::DolbyVisionLost => "TRANSCODE_JOB_DOLBY_VISION_LOST",
            Self::TonemapDolbyVisionIpt => "TRANSCODE_JOB_TONEMAP_DOLBY_VISION_IPT",
            Self::TonemapSourceUnknown => "TRANSCODE_JOB_TONEMAP_SOURCE_UNKNOWN",
            Self::RetryUnsupportedSubject => "TRANSCODE_JOB_RETRY_UNSUPPORTED_SUBJECT",
            Self::ResumeSettingsChanged => "TRANSCODE_JOB_RESUME_SETTINGS_CHANGED",
            Self::SourceInterlaced => "TRANSCODE_JOB_SOURCE_INTERLACED",
            Self::SourceScanUnknown => "TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN",
            Self::DolbyVisionNeedsMasteringDisplay => {
                "TRANSCODE_JOB_DOLBY_VISION_NEEDS_MASTERING_DISPLAY"
            }
            Self::ResumeOpusNoGrid => "TRANSCODE_JOB_RESUME_OPUS_NO_GRID",
            Self::ResumeOpusNoCues => "TRANSCODE_JOB_RESUME_OPUS_NO_CUES",
            Self::ResumeOpusPhaseBreak => "TRANSCODE_JOB_RESUME_OPUS_PHASE_BREAK",
            Self::ExpertEncoderUnknown => "TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN",
            Self::ExpertDurationUnknown => "TRANSCODE_JOB_EXPERT_DURATION_UNKNOWN",
            Self::ExpertOutputFormat => "TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT",
            Self::FacetDisabled => crate::error_reasons::settings::FACET_DISABLED,
        }
    }

    /// The reason a stored or sent code names; `None` for a code no
    /// transcode job reason has.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }

    /// The reason a refusal of this area carries; `None` for an error with
    /// no reason or another area's.
    pub fn of_error(error: &crate::AppError) -> Option<Self> {
        error.validation_reason().and_then(Self::from_code)
    }
}

/// The code of [`TranscodeJobReason::NotFound`].
pub const NOT_FOUND: &str = TranscodeJobReason::NotFound.code();
/// The code of [`TranscodeJobReason::MediaFileNotFound`].
pub const MEDIA_FILE_NOT_FOUND: &str = TranscodeJobReason::MediaFileNotFound.code();
/// The code of [`TranscodeJobReason::ProfileNotFound`].
pub const PROFILE_NOT_FOUND: &str = TranscodeJobReason::ProfileNotFound.code();
/// The code of [`TranscodeJobReason::AlreadyQueued`].
pub const ALREADY_QUEUED: &str = TranscodeJobReason::AlreadyQueued.code();
/// The code of [`TranscodeJobReason::QueueFull`].
pub const QUEUE_FULL: &str = TranscodeJobReason::QueueFull.code();
/// The code of [`TranscodeJobReason::SourceNotAnalyzed`].
pub const SOURCE_NOT_ANALYZED: &str = TranscodeJobReason::SourceNotAnalyzed.code();
/// The code of [`TranscodeJobReason::SourceFormatUnsupported`].
pub const SOURCE_FORMAT_UNSUPPORTED: &str = TranscodeJobReason::SourceFormatUnsupported.code();
/// The code of [`TranscodeJobReason::NothingToChange`].
pub const NOTHING_TO_CHANGE: &str = TranscodeJobReason::NothingToChange.code();
/// The code of [`TranscodeJobReason::AttachmentsWithoutSideTrack`].
pub const ATTACHMENTS_WITHOUT_SIDE_TRACK: &str =
    TranscodeJobReason::AttachmentsWithoutSideTrack.code();
/// The code of [`TranscodeJobReason::AttachmentsLost`].
pub const ATTACHMENTS_LOST: &str = TranscodeJobReason::AttachmentsLost.code();
/// The code of [`TranscodeJobReason::SubtitleUnsupported`].
pub const SUBTITLE_UNSUPPORTED: &str = TranscodeJobReason::SubtitleUnsupported.code();
/// The code of [`TranscodeJobReason::SettingUnsupported`].
pub const SETTING_UNSUPPORTED: &str = TranscodeJobReason::SettingUnsupported.code();
/// The code of [`TranscodeJobReason::StateConflict`].
pub const STATE_CONFLICT: &str = TranscodeJobReason::StateConflict.code();
/// The code of [`TranscodeJobReason::PassFailed`].
pub const PASS_FAILED: &str = TranscodeJobReason::PassFailed.code();
/// The code of [`TranscodeJobReason::PassRefused`].
pub const PASS_REFUSED: &str = TranscodeJobReason::PassRefused.code();
/// The code of [`TranscodeJobReason::WorkerRefused`].
pub const WORKER_REFUSED: &str = TranscodeJobReason::WorkerRefused.code();
/// The code of [`TranscodeJobReason::SourceSizeOutOfRange`].
pub const SOURCE_SIZE_OUT_OF_RANGE: &str = TranscodeJobReason::SourceSizeOutOfRange.code();
/// The code of [`TranscodeJobReason::SourceUnreadable`].
pub const SOURCE_UNREADABLE: &str = TranscodeJobReason::SourceUnreadable.code();
/// The code of [`TranscodeJobReason::AssemblyUnavailable`].
pub const ASSEMBLY_UNAVAILABLE: &str = TranscodeJobReason::AssemblyUnavailable.code();
/// The code of [`TranscodeJobReason::AssemblyFailed`].
pub const ASSEMBLY_FAILED: &str = TranscodeJobReason::AssemblyFailed.code();
/// The code of [`TranscodeJobReason::OutputTrackMismatch`].
pub const OUTPUT_TRACK_MISMATCH: &str = TranscodeJobReason::OutputTrackMismatch.code();
/// The code of [`TranscodeJobReason::WaitingForScratchSpace`].
pub const WAITING_FOR_SCRATCH_SPACE: &str = TranscodeJobReason::WaitingForScratchSpace.code();
/// The code of [`TranscodeJobReason::PausedByOperator`].
pub const PAUSED_BY_OPERATOR: &str = TranscodeJobReason::PausedByOperator.code();
/// The code of [`TranscodeJobReason::PausedBySchedule`].
pub const PAUSED_BY_SCHEDULE: &str = TranscodeJobReason::PausedBySchedule.code();
/// The code of [`TranscodeJobReason::PausedByPauseSwitch`].
pub const PAUSED_BY_PAUSE_SWITCH: &str = TranscodeJobReason::PausedByPauseSwitch.code();
/// The code of [`TranscodeJobReason::SourceChanged`].
pub const SOURCE_CHANGED: &str = TranscodeJobReason::SourceChanged.code();
/// The code of [`TranscodeJobReason::SourceMoved`].
pub const SOURCE_MOVED: &str = TranscodeJobReason::SourceMoved.code();
/// The code of [`TranscodeJobReason::ScratchPathOutside`].
pub const SCRATCH_PATH_OUTSIDE: &str = TranscodeJobReason::ScratchPathOutside.code();
/// The code of [`TranscodeJobReason::WaitingForSchedule`].
pub const WAITING_FOR_SCHEDULE: &str = TranscodeJobReason::WaitingForSchedule.code();
/// The code of [`TranscodeJobReason::WaitingForPauseSwitch`].
pub const WAITING_FOR_PAUSE_SWITCH: &str = TranscodeJobReason::WaitingForPauseSwitch.code();
/// The code of [`TranscodeJobReason::WaitingForWorker`].
pub const WAITING_FOR_WORKER: &str = TranscodeJobReason::WaitingForWorker.code();
/// The code of [`TranscodeJobReason::WaitingForFreeWorker`].
pub const WAITING_FOR_FREE_WORKER: &str = TranscodeJobReason::WaitingForFreeWorker.code();
/// The code of [`TranscodeJobReason::WaitingForCapableWorker`].
pub const WAITING_FOR_CAPABLE_WORKER: &str = TranscodeJobReason::WaitingForCapableWorker.code();
/// The code of [`TranscodeJobReason::WaitingForTenBitEncoder`].
pub const WAITING_FOR_TEN_BIT_ENCODER: &str = TranscodeJobReason::WaitingForTenBitEncoder.code();
/// The code of [`TranscodeJobReason::WaitingForDolbyVisionEncoder`].
pub const WAITING_FOR_DOLBY_VISION_ENCODER: &str =
    TranscodeJobReason::WaitingForDolbyVisionEncoder.code();
/// The code of [`TranscodeJobReason::WaitingForNewerWorker`].
pub const WAITING_FOR_NEWER_WORKER: &str = TranscodeJobReason::WaitingForNewerWorker.code();
/// The code of [`TranscodeJobReason::WaitingForFfmpegFix`].
pub const WAITING_FOR_FFMPEG_FIX: &str = TranscodeJobReason::WaitingForFfmpegFix.code();
/// The code of [`TranscodeJobReason::WaitingInQueue`].
pub const WAITING_IN_QUEUE: &str = TranscodeJobReason::WaitingInQueue.code();
/// The code of [`TranscodeJobReason::WaitingForWorkerReturn`].
pub const WAITING_FOR_WORKER_RETURN: &str = TranscodeJobReason::WaitingForWorkerReturn.code();
/// The code of [`TranscodeJobReason::WaitingAfterLostRun`].
pub const WAITING_AFTER_LOST_RUN: &str = TranscodeJobReason::WaitingAfterLostRun.code();
/// The code of [`TranscodeJobReason::RunsKeptBeingLost`].
pub const RUNS_KEPT_BEING_LOST: &str = TranscodeJobReason::RunsKeptBeingLost.code();
/// The code of [`TranscodeJobReason::WorkerAwayTooLong`].
pub const WORKER_AWAY_TOO_LONG: &str = TranscodeJobReason::WorkerAwayTooLong.code();
/// The code of [`TranscodeJobReason::NotWorthEncoding`].
pub const NOT_WORTH_ENCODING: &str = TranscodeJobReason::NotWorthEncoding.code();
/// The code of [`TranscodeJobReason::OutputRejected`].
pub const OUTPUT_REJECTED: &str = TranscodeJobReason::OutputRejected.code();
/// The code of [`TranscodeJobReason::PlacementFailed`].
pub const PLACEMENT_FAILED: &str = TranscodeJobReason::PlacementFailed.code();
/// The code of [`TranscodeJobReason::PlacementWaitingForSpace`].
pub const PLACEMENT_WAITING_FOR_SPACE: &str = TranscodeJobReason::PlacementWaitingForSpace.code();
/// The code of [`TranscodeJobReason::PlacementWaiting`].
pub const PLACEMENT_WAITING: &str = TranscodeJobReason::PlacementWaiting.code();
/// The code of [`TranscodeJobReason::DestinationTaken`].
pub const DESTINATION_TAKEN: &str = TranscodeJobReason::DestinationTaken.code();
/// The code of [`TranscodeJobReason::OriginalNotChosen`].
pub const ORIGINAL_NOT_CHOSEN: &str = TranscodeJobReason::OriginalNotChosen.code();
/// The code of [`TranscodeJobReason::EpisodeUnlinked`].
pub const EPISODE_UNLINKED: &str = TranscodeJobReason::EpisodeUnlinked.code();
/// The code of [`TranscodeJobReason::DiedWithScryer`].
pub const DIED_WITH_SCRYER: &str = TranscodeJobReason::DiedWithScryer.code();
/// The code of [`TranscodeJobReason::RunPanicked`].
pub const RUN_PANICKED: &str = TranscodeJobReason::RunPanicked.code();
/// The code of [`TranscodeJobReason::FfmpegCrashed`].
pub const FFMPEG_CRASHED: &str = TranscodeJobReason::FfmpegCrashed.code();
/// The code of [`TranscodeJobReason::DiscSeamCheckFailed`].
pub const DISC_SEAM_CHECK_FAILED: &str = TranscodeJobReason::DiscSeamCheckFailed.code();
/// The code of [`TranscodeJobReason::DiscTrackMismatch`].
pub const DISC_TRACK_MISMATCH: &str = TranscodeJobReason::DiscTrackMismatch.code();
/// The code of [`TranscodeJobReason::DiscSourceChanged`].
pub const DISC_SOURCE_CHANGED: &str = TranscodeJobReason::DiscSourceChanged.code();
/// The code of [`TranscodeJobReason::DiscAppendFailed`].
pub const DISC_APPEND_FAILED: &str = TranscodeJobReason::DiscAppendFailed.code();
/// The code of [`TranscodeJobReason::DiscDolbyVisionNotCarried`].
pub const DISC_DOLBY_VISION_NOT_CARRIED: &str =
    TranscodeJobReason::DiscDolbyVisionNotCarried.code();
/// The code of [`TranscodeJobReason::DolbyVisionSourceUnsupported`].
pub const DOLBY_VISION_SOURCE_UNSUPPORTED: &str =
    TranscodeJobReason::DolbyVisionSourceUnsupported.code();
/// The code of [`TranscodeJobReason::DolbyVisionSettingUnsupported`].
pub const DOLBY_VISION_SETTING_UNSUPPORTED: &str =
    TranscodeJobReason::DolbyVisionSettingUnsupported.code();
/// The code of [`TranscodeJobReason::DolbyVisionLost`].
pub const DOLBY_VISION_LOST: &str = TranscodeJobReason::DolbyVisionLost.code();
/// The code of [`TranscodeJobReason::TonemapDolbyVisionIpt`].
pub const TONEMAP_DOLBY_VISION_IPT: &str = TranscodeJobReason::TonemapDolbyVisionIpt.code();
/// The code of [`TranscodeJobReason::TonemapSourceUnknown`].
pub const TONEMAP_SOURCE_UNKNOWN: &str = TranscodeJobReason::TonemapSourceUnknown.code();
/// The code of [`TranscodeJobReason::RetryUnsupportedSubject`].
pub const RETRY_UNSUPPORTED_SUBJECT: &str = TranscodeJobReason::RetryUnsupportedSubject.code();

/// The code of [`TranscodeJobReason::ResumeSettingsChanged`].
pub const RESUME_SETTINGS_CHANGED: &str = TranscodeJobReason::ResumeSettingsChanged.code();

/// The code of [`TranscodeJobReason::SourceInterlaced`].
pub const SOURCE_INTERLACED: &str = TranscodeJobReason::SourceInterlaced.code();
/// The code of [`TranscodeJobReason::SourceScanUnknown`].
pub const SOURCE_SCAN_UNKNOWN: &str = TranscodeJobReason::SourceScanUnknown.code();
/// The code of [`TranscodeJobReason::DolbyVisionNeedsMasteringDisplay`].
pub const DOLBY_VISION_NEEDS_MASTERING_DISPLAY: &str =
    TranscodeJobReason::DolbyVisionNeedsMasteringDisplay.code();

/// The code of [`TranscodeJobReason::ResumeOpusNoGrid`].
pub const RESUME_OPUS_NO_GRID: &str = TranscodeJobReason::ResumeOpusNoGrid.code();

/// The code of [`TranscodeJobReason::ResumeOpusNoCues`].
pub const RESUME_OPUS_NO_CUES: &str = TranscodeJobReason::ResumeOpusNoCues.code();

/// The code of [`TranscodeJobReason::ResumeOpusPhaseBreak`].
pub const RESUME_OPUS_PHASE_BREAK: &str = TranscodeJobReason::ResumeOpusPhaseBreak.code();
/// The code of [`TranscodeJobReason::ExpertEncoderUnknown`].
pub const EXPERT_ENCODER_UNKNOWN: &str = TranscodeJobReason::ExpertEncoderUnknown.code();
/// The code of [`TranscodeJobReason::ExpertDurationUnknown`].
pub const EXPERT_DURATION_UNKNOWN: &str = TranscodeJobReason::ExpertDurationUnknown.code();
/// The code of [`TranscodeJobReason::ExpertOutputFormat`].
pub const EXPERT_OUTPUT_FORMAT: &str = TranscodeJobReason::ExpertOutputFormat.code();

/// Every reason owned by transcode jobs.
pub const ALL: &[&str] = &[
    NOT_FOUND,
    MEDIA_FILE_NOT_FOUND,
    PROFILE_NOT_FOUND,
    ALREADY_QUEUED,
    QUEUE_FULL,
    SOURCE_NOT_ANALYZED,
    SOURCE_FORMAT_UNSUPPORTED,
    NOTHING_TO_CHANGE,
    ATTACHMENTS_WITHOUT_SIDE_TRACK,
    ATTACHMENTS_LOST,
    SUBTITLE_UNSUPPORTED,
    SETTING_UNSUPPORTED,
    STATE_CONFLICT,
    PASS_FAILED,
    PASS_REFUSED,
    WORKER_REFUSED,
    SOURCE_SIZE_OUT_OF_RANGE,
    SOURCE_UNREADABLE,
    ASSEMBLY_UNAVAILABLE,
    ASSEMBLY_FAILED,
    OUTPUT_TRACK_MISMATCH,
    WAITING_FOR_SCRATCH_SPACE,
    PAUSED_BY_OPERATOR,
    PAUSED_BY_SCHEDULE,
    PAUSED_BY_PAUSE_SWITCH,
    SOURCE_CHANGED,
    SOURCE_MOVED,
    SCRATCH_PATH_OUTSIDE,
    WAITING_FOR_SCHEDULE,
    WAITING_FOR_PAUSE_SWITCH,
    WAITING_FOR_WORKER,
    WAITING_FOR_FREE_WORKER,
    WAITING_FOR_CAPABLE_WORKER,
    WAITING_FOR_TEN_BIT_ENCODER,
    WAITING_FOR_DOLBY_VISION_ENCODER,
    WAITING_FOR_NEWER_WORKER,
    WAITING_FOR_FFMPEG_FIX,
    WAITING_IN_QUEUE,
    WAITING_FOR_WORKER_RETURN,
    WAITING_AFTER_LOST_RUN,
    RUNS_KEPT_BEING_LOST,
    WORKER_AWAY_TOO_LONG,
    NOT_WORTH_ENCODING,
    OUTPUT_REJECTED,
    PLACEMENT_FAILED,
    PLACEMENT_WAITING_FOR_SPACE,
    PLACEMENT_WAITING,
    DESTINATION_TAKEN,
    ORIGINAL_NOT_CHOSEN,
    EPISODE_UNLINKED,
    DIED_WITH_SCRYER,
    RUN_PANICKED,
    FFMPEG_CRASHED,
    DISC_SEAM_CHECK_FAILED,
    DISC_TRACK_MISMATCH,
    DISC_SOURCE_CHANGED,
    DISC_APPEND_FAILED,
    DISC_DOLBY_VISION_NOT_CARRIED,
    DOLBY_VISION_SOURCE_UNSUPPORTED,
    DOLBY_VISION_SETTING_UNSUPPORTED,
    DOLBY_VISION_LOST,
    TONEMAP_DOLBY_VISION_IPT,
    TONEMAP_SOURCE_UNKNOWN,
    RETRY_UNSUPPORTED_SUBJECT,
    RESUME_SETTINGS_CHANGED,
    SOURCE_INTERLACED,
    SOURCE_SCAN_UNKNOWN,
    DOLBY_VISION_NEEDS_MASTERING_DISPLAY,
    RESUME_OPUS_NO_GRID,
    RESUME_OPUS_NO_CUES,
    RESUME_OPUS_PHASE_BREAK,
    EXPERT_ENCODER_UNKNOWN,
    EXPERT_DURATION_UNKNOWN,
    EXPERT_OUTPUT_FORMAT,
];

/// The job's reason for a fault an executor's ffmpeg log named (one of
/// [`scryer_transcode_command::faults`]), when Scryer knows it.
pub fn for_ffmpeg_fault(fault: &str) -> Option<TranscodeJobReason> {
    (fault == scryer_transcode_command::faults::DOLBY_VISION_NEEDS_MASTERING_DISPLAY)
        .then_some(TranscodeJobReason::DolbyVisionNeedsMasteringDisplay)
}

/// A refusal fact key: the name of the GraphQL error extension that carries one fact of a transcode job refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeJobFact {
    /// The profile setting a transcode cannot carry out yet.
    Setting,
    /// The end code of the pass a job failed or was refused on.
    PassEnd,
    /// ffmpeg's exit status in the pass a job failed on, when it exited with one.
    ExitCode,
    /// The worker's guard code for a refused pass.
    Guard,
    /// The ffmpeg filter a refused pass needed that the worker's ffmpeg lacks.
    Filter,
    /// How many runs a job may start before it fails.
    MaxRuns,
    /// The most jobs the queue holds.
    MaxOpenJobs,
    /// The job's state when a request did not fit it.
    State,
    /// The join's own reason code for a failed assembly.
    JoinReason,
    /// Which check of the joined file failed.
    Check,
    /// The source's value the joined file was checked against.
    SourceValue,
    /// The joined file's value.
    OutputValue,
    /// The source's size, in bytes, when the job was queued.
    ExpectedSize,
    /// The source's size, in bytes, as found when it was read.
    FoundSize,
    /// How many attachments the source has.
    ExpectedAttachments,
    /// How many attachments a pass's side stream held, when it was read.
    FoundAttachments,
    /// The source stream a refusal is about, by its index among the source's
    /// streams.
    Stream,
    /// The stream a worker's guard named: its container id when the pass named
    /// it by id, else its index.
    GuardStream,
    /// The codec of the stream a refusal is about, by mediaprobe's name.
    Codec,
    /// A file's container, by mediaprobe's name.
    Container,
    /// The source video's width and height, for a setting its size rules out.
    Width,
    /// See [`WIDTH_FACT`].
    Height,
    /// Free bytes on the transcode scratch's volume when it was read.
    AvailableBytes,
    /// Free bytes the job needs there: in scratch, what it writes next and the
    /// floor kept; in the library, the joined file's size.
    RequiredBytes,
    /// The code of the failure a waiting placement tries again after.
    PlacementCause,
    /// When a waiting placement is tried again at the latest, RFC 3339 in UTC.
    RetryAt,
    /// How many times a waiting placement has been tried.
    PlacementAttempts,
    ImportReason,
    /// The import check's code for a rejected output.
    /// With [`DESTINATION_TAKEN`]: the library path another file holds.
    Destination,
    /// The media file a placed transcode became.
    PlacedMediaFile,
    /// What happened to the original once its transcode was placed:
    /// a [`TranscodeOriginalOutcome`].
    Original,
    /// The part of a job Scryer runs itself that panicked or was running when
    /// Scryer stopped: a [`TranscodePhase`].
    Phase,
    /// The times Scryer stopped without shutting down while it ran the part of
    /// the job the `phase` fact names.
    Deaths,
    /// The job's runs lost to their host or connection in a row without new
    /// finished segments.
    LostRuns,
    /// How long, in seconds, Scryer waited for a job's worker to come back.
    AwaySeconds,
    /// The signal that ended ffmpeg, by its name without `SIG`: one of
    /// [`CRASH_SIGNALS`].
    Signal,
    /// The play item of a disc job a refusal is about, by its position in the
    /// title's playlist from 0.
    DiscItem,
    /// The track of a disc job's piece a refusal is about, by its position in
    /// the piece from 0.
    DiscTrack,
    /// The clip of a disc job a refusal is about, by its path in the disc
    /// folder (`BDMV/STREAM/00010.m2ts`).
    DiscClip,
    /// A Dolby Vision profile number, as a record states it.
    DoviProfile,
    /// The Dolby Vision profile a job's output was to have.
    ExpectedDoviProfile,
    /// A Dolby Vision record's base-layer signal compatibility id.
    DoviCompatibility,
    /// The source video's field order, as the analysis gives it:
    /// `interlaced`, `top_first` or `bottom_first`.
    FieldOrder,
    /// How many of the source video's pictures the analysis read.
    Pictures,
    /// How many of the pictures read were interlaced.
    InterlacedPictures,
    /// The profile field a refusal is about, by its path in the profile input.
    Field,
    /// An ffmpeg encoder name.
    Encoder,
    /// One argument of an Expert profile's arguments, as written.
    Argument,
    /// The spelling an Expert option must be written in, beside the
    /// [`ARGUMENT_FACT`] that used another.
    Accepted,
}

impl TranscodeJobFact {
    /// Every variant, in the order the codes are listed.
    pub const ALL: [Self; 49] = [
        Self::Setting,
        Self::PassEnd,
        Self::ExitCode,
        Self::Guard,
        Self::Filter,
        Self::MaxRuns,
        Self::MaxOpenJobs,
        Self::State,
        Self::JoinReason,
        Self::Check,
        Self::SourceValue,
        Self::OutputValue,
        Self::ExpectedSize,
        Self::FoundSize,
        Self::ExpectedAttachments,
        Self::FoundAttachments,
        Self::Stream,
        Self::GuardStream,
        Self::Codec,
        Self::Container,
        Self::Width,
        Self::Height,
        Self::AvailableBytes,
        Self::RequiredBytes,
        Self::PlacementCause,
        Self::RetryAt,
        Self::PlacementAttempts,
        Self::ImportReason,
        Self::Destination,
        Self::PlacedMediaFile,
        Self::Original,
        Self::Phase,
        Self::Deaths,
        Self::LostRuns,
        Self::AwaySeconds,
        Self::Signal,
        Self::DiscItem,
        Self::DiscTrack,
        Self::DiscClip,
        Self::DoviProfile,
        Self::ExpectedDoviProfile,
        Self::DoviCompatibility,
        Self::FieldOrder,
        Self::Pictures,
        Self::InterlacedPictures,
        Self::Field,
        Self::Encoder,
        Self::Argument,
        Self::Accepted,
    ];

    /// The stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Setting => "setting",
            Self::PassEnd => "passEnd",
            Self::ExitCode => "exitCode",
            Self::Guard => "guard",
            Self::Filter => "filter",
            Self::MaxRuns => "maxRuns",
            Self::MaxOpenJobs => "maxOpenJobs",
            Self::State => "state",
            Self::JoinReason => "joinReason",
            Self::Check => "check",
            Self::SourceValue => "sourceValue",
            Self::OutputValue => "outputValue",
            Self::ExpectedSize => "expectedSize",
            Self::FoundSize => "foundSize",
            Self::ExpectedAttachments => "expectedAttachments",
            Self::FoundAttachments => "foundAttachments",
            Self::Stream => "stream",
            Self::GuardStream => "guardStream",
            Self::Codec => "codec",
            Self::Container => "container",
            Self::Width => "width",
            Self::Height => "height",
            Self::AvailableBytes => "availableBytes",
            Self::RequiredBytes => "requiredBytes",
            Self::PlacementCause => "placementCause",
            Self::RetryAt => "retryAt",
            Self::PlacementAttempts => "placementAttempts",
            Self::ImportReason => "importReason",
            Self::Destination => "destination",
            Self::PlacedMediaFile => "placedMediaFile",
            Self::Original => "original",
            Self::Phase => "phase",
            Self::Deaths => "scryerDeaths",
            Self::LostRuns => "lostRuns",
            Self::AwaySeconds => "awaySeconds",
            Self::Signal => "signal",
            Self::DiscItem => "discItem",
            Self::DiscTrack => "discTrack",
            Self::DiscClip => "discClip",
            Self::DoviProfile => "doviProfile",
            Self::ExpectedDoviProfile => "expectedDoviProfile",
            Self::DoviCompatibility => "doviCompatibilityId",
            Self::FieldOrder => "fieldOrder",
            Self::Pictures => "pictures",
            Self::InterlacedPictures => "interlacedPictures",
            Self::Field => "field",
            Self::Encoder => "encoder",
            Self::Argument => "argument",
            Self::Accepted => "accepted",
        }
    }

    /// The variant a code names; `None` for a code this build does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|variant| variant.code() == code)
    }
}

/// The code of [`TranscodeJobFact::Setting`].
pub const SETTING_FACT: &str = TranscodeJobFact::Setting.code();
/// The code of [`TranscodeJobFact::PassEnd`].
pub const PASS_END_FACT: &str = TranscodeJobFact::PassEnd.code();
/// The code of [`TranscodeJobFact::ExitCode`].
pub const EXIT_CODE_FACT: &str = TranscodeJobFact::ExitCode.code();
/// The code of [`TranscodeJobFact::Guard`].
pub const GUARD_FACT: &str = TranscodeJobFact::Guard.code();
/// The code of [`TranscodeJobFact::Filter`].
pub const FILTER_FACT: &str = TranscodeJobFact::Filter.code();
/// The code of [`TranscodeJobFact::MaxRuns`].
pub const MAX_RUNS_FACT: &str = TranscodeJobFact::MaxRuns.code();
/// The code of [`TranscodeJobFact::MaxOpenJobs`].
pub const MAX_OPEN_JOBS_FACT: &str = TranscodeJobFact::MaxOpenJobs.code();
/// The code of [`TranscodeJobFact::State`].
pub const STATE_FACT: &str = TranscodeJobFact::State.code();
/// The code of [`TranscodeJobFact::JoinReason`].
pub const JOIN_REASON_FACT: &str = TranscodeJobFact::JoinReason.code();
/// The code of [`TranscodeJobFact::Check`].
pub const CHECK_FACT: &str = TranscodeJobFact::Check.code();
/// The code of [`TranscodeJobFact::SourceValue`].
pub const SOURCE_VALUE_FACT: &str = TranscodeJobFact::SourceValue.code();
/// The code of [`TranscodeJobFact::OutputValue`].
pub const OUTPUT_VALUE_FACT: &str = TranscodeJobFact::OutputValue.code();
/// The code of [`TranscodeJobFact::ExpectedSize`].
pub const EXPECTED_SIZE_FACT: &str = TranscodeJobFact::ExpectedSize.code();
/// The code of [`TranscodeJobFact::FoundSize`].
pub const FOUND_SIZE_FACT: &str = TranscodeJobFact::FoundSize.code();
/// The code of [`TranscodeJobFact::ExpectedAttachments`].
pub const EXPECTED_ATTACHMENTS_FACT: &str = TranscodeJobFact::ExpectedAttachments.code();
/// The code of [`TranscodeJobFact::FoundAttachments`].
pub const FOUND_ATTACHMENTS_FACT: &str = TranscodeJobFact::FoundAttachments.code();

/// The code of [`TranscodeJobFact::GuardStream`].
pub const GUARD_STREAM_FACT: &str = TranscodeJobFact::GuardStream.code();
/// The code of [`TranscodeJobFact::Stream`].
pub const STREAM_FACT: &str = TranscodeJobFact::Stream.code();
/// The code of [`TranscodeJobFact::Codec`].
pub const CODEC_FACT: &str = TranscodeJobFact::Codec.code();
/// The code of [`TranscodeJobFact::Container`].
pub const CONTAINER_FACT: &str = TranscodeJobFact::Container.code();
/// The code of [`TranscodeJobFact::FieldOrder`].
pub const FIELD_ORDER_FACT: &str = TranscodeJobFact::FieldOrder.code();
/// The code of [`TranscodeJobFact::Pictures`].
pub const PICTURES_FACT: &str = TranscodeJobFact::Pictures.code();
/// The code of [`TranscodeJobFact::InterlacedPictures`].
pub const INTERLACED_PICTURES_FACT: &str = TranscodeJobFact::InterlacedPictures.code();
/// The code of [`TranscodeJobFact::Width`].
pub const WIDTH_FACT: &str = TranscodeJobFact::Width.code();
/// The code of [`TranscodeJobFact::Height`].
pub const HEIGHT_FACT: &str = TranscodeJobFact::Height.code();
/// The code of [`TranscodeJobFact::AvailableBytes`].
pub const AVAILABLE_BYTES_FACT: &str = TranscodeJobFact::AvailableBytes.code();
/// The code of [`TranscodeJobFact::RequiredBytes`].
pub const REQUIRED_BYTES_FACT: &str = TranscodeJobFact::RequiredBytes.code();
/// The code of [`TranscodeJobFact::PlacementCause`].
pub const PLACEMENT_CAUSE_FACT: &str = TranscodeJobFact::PlacementCause.code();
/// The code of [`TranscodeJobFact::RetryAt`].
pub const RETRY_AT_FACT: &str = TranscodeJobFact::RetryAt.code();
/// The code of [`TranscodeJobFact::PlacementAttempts`].
pub const PLACEMENT_ATTEMPTS_FACT: &str = TranscodeJobFact::PlacementAttempts.code();

/// The code of [`TranscodeJobFact::Destination`].
pub const DESTINATION_FACT: &str = TranscodeJobFact::Destination.code();
/// The code of [`TranscodeJobFact::ImportReason`].
pub const IMPORT_REASON_FACT: &str = TranscodeJobFact::ImportReason.code();
/// The code of [`TranscodeJobFact::PlacedMediaFile`].
pub const PLACED_MEDIA_FILE_FACT: &str = TranscodeJobFact::PlacedMediaFile.code();
/// The code of [`TranscodeJobFact::Original`].
pub const ORIGINAL_FACT: &str = TranscodeJobFact::Original.code();
/// What happened to the original once its transcode was placed, as the
/// [`ORIGINAL_FACT`] states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeOriginalOutcome {
    /// The original stays next to its transcode.
    Kept,
    /// The original was removed the way a replaced file is, through the
    /// recycle bin when it is on.
    Removed,
    /// The original is a disc download, which the download cleanup removes
    /// when the removal settings and the seeding goal allow it.
    LeftToCleanup,
}

impl TranscodeOriginalOutcome {
    /// Every variant, in the order the codes are listed.
    pub const ALL: [Self; 3] = [Self::Kept, Self::Removed, Self::LeftToCleanup];

    /// The stable wire value.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Kept => "KEPT",
            Self::Removed => "REMOVED",
            Self::LeftToCleanup => "LEFT_TO_CLEANUP",
        }
    }

    /// The variant a value names; `None` for a value this build does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|variant| variant.code() == code)
    }
}

/// The code of [`TranscodeJobFact::Phase`].
pub const PHASE_FACT: &str = TranscodeJobFact::Phase.code();
/// The code of [`TranscodeJobFact::Deaths`].
pub const DEATHS_FACT: &str = TranscodeJobFact::Deaths.code();
/// The code of [`TranscodeJobFact::LostRuns`].
pub const LOST_RUNS_FACT: &str = TranscodeJobFact::LostRuns.code();
/// The code of [`TranscodeJobFact::AwaySeconds`].
pub const AWAY_SECONDS_FACT: &str = TranscodeJobFact::AwaySeconds.code();
/// The part of a job Scryer runs itself, as the [`PHASE_FACT`] and the
/// job's stored death counts name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodePhase {
    /// The join of the job's pieces.
    Join,
    /// The verification and placement of the joined file.
    Placement,
}

impl TranscodePhase {
    /// Every variant, in the order the codes are listed.
    pub const ALL: [Self; 2] = [Self::Join, Self::Placement];

    /// The stable wire and stored value.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Join => "JOIN",
            Self::Placement => "PLACEMENT",
        }
    }

    /// The variant a value names; `None` for a value this build does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|variant| variant.code() == code)
    }
}
/// The code of [`TranscodeJobFact::Signal`].
pub const SIGNAL_FACT: &str = TranscodeJobFact::Signal.code();
/// The signals that mean ffmpeg crashed, as opposed to being stopped: a
/// fault, an abort or a trap. A job whose ffmpeg one of these ends fails
/// with [`FFMPEG_CRASHED`]; any other signal is an ordinary failed pass.
pub const CRASH_SIGNALS: &[&str] = &["SEGV", "ILL", "ABRT", "BUS", "FPE", "SYS", "TRAP"];

/// The code of [`TranscodeJobFact::DiscItem`].
pub const DISC_ITEM_FACT: &str = TranscodeJobFact::DiscItem.code();
/// The code of [`TranscodeJobFact::DiscTrack`].
pub const DISC_TRACK_FACT: &str = TranscodeJobFact::DiscTrack.code();
/// The code of [`TranscodeJobFact::DiscClip`].
pub const DISC_CLIP_FACT: &str = TranscodeJobFact::DiscClip.code();
/// The code of [`TranscodeJobFact::DoviProfile`].
pub const DOVI_PROFILE_FACT: &str = TranscodeJobFact::DoviProfile.code();
/// The code of [`TranscodeJobFact::ExpectedDoviProfile`].
pub const EXPECTED_DOVI_PROFILE_FACT: &str = TranscodeJobFact::ExpectedDoviProfile.code();
/// The code of [`TranscodeJobFact::DoviCompatibility`].
pub const DOVI_COMPATIBILITY_FACT: &str = TranscodeJobFact::DoviCompatibility.code();

/// The code of [`TranscodeJobFact::Field`].
pub const FIELD_FACT: &str = TranscodeJobFact::Field.code();
/// The code of [`TranscodeJobFact::Encoder`].
pub const ENCODER_FACT: &str = TranscodeJobFact::Encoder.code();
/// The code of [`TranscodeJobFact::Argument`].
pub const ARGUMENT_FACT: &str = TranscodeJobFact::Argument.code();
/// The code of [`TranscodeJobFact::Accepted`].
pub const ACCEPTED_FACT: &str = TranscodeJobFact::Accepted.code();

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[
    SETTING_FACT,
    PASS_END_FACT,
    EXIT_CODE_FACT,
    GUARD_FACT,
    FILTER_FACT,
    MAX_RUNS_FACT,
    MAX_OPEN_JOBS_FACT,
    STATE_FACT,
    JOIN_REASON_FACT,
    CHECK_FACT,
    SOURCE_VALUE_FACT,
    OUTPUT_VALUE_FACT,
    EXPECTED_SIZE_FACT,
    FOUND_SIZE_FACT,
    EXPECTED_ATTACHMENTS_FACT,
    FOUND_ATTACHMENTS_FACT,
    STREAM_FACT,
    GUARD_STREAM_FACT,
    CODEC_FACT,
    CONTAINER_FACT,
    WIDTH_FACT,
    HEIGHT_FACT,
    AVAILABLE_BYTES_FACT,
    REQUIRED_BYTES_FACT,
    PLACEMENT_CAUSE_FACT,
    RETRY_AT_FACT,
    PLACEMENT_ATTEMPTS_FACT,
    IMPORT_REASON_FACT,
    DESTINATION_FACT,
    PLACED_MEDIA_FILE_FACT,
    ORIGINAL_FACT,
    PHASE_FACT,
    DEATHS_FACT,
    LOST_RUNS_FACT,
    AWAY_SECONDS_FACT,
    SIGNAL_FACT,
    DISC_ITEM_FACT,
    DISC_TRACK_FACT,
    DISC_CLIP_FACT,
    DOVI_PROFILE_FACT,
    EXPECTED_DOVI_PROFILE_FACT,
    DOVI_COMPATIBILITY_FACT,
    FIELD_ORDER_FACT,
    PICTURES_FACT,
    INTERLACED_PICTURES_FACT,
    FIELD_FACT,
    ENCODER_FACT,
    ARGUMENT_FACT,
    ACCEPTED_FACT,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_has_one_listed_code_that_reads_back() {
        let codes = TranscodeJobReason::ALL
            .into_iter()
            .filter(|reason| *reason != TranscodeJobReason::FacetDisabled)
            .map(TranscodeJobReason::code)
            .collect::<Vec<_>>();
        assert_eq!(
            codes.iter().collect::<BTreeSet<_>>(),
            ALL.iter().collect::<BTreeSet<_>>()
        );
        assert_eq!(codes.len(), ALL.len());
        assert!(!ALL.contains(&TranscodeJobReason::FacetDisabled.code()));
        for reason in TranscodeJobReason::ALL {
            assert_eq!(TranscodeJobReason::from_code(reason.code()), Some(reason));
        }
        assert_eq!(
            TranscodeJobReason::from_code("TRANSCODE_JOB_SYNTHETIC"),
            None
        );
    }

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            TranscodeJobReason::NotFound.code(),
            "TRANSCODE_JOB_NOT_FOUND"
        );
        assert_eq!(
            TranscodeJobReason::WaitingForScratchSpace.code(),
            "TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE"
        );
        assert_eq!(
            TranscodeJobReason::DolbyVisionNeedsMasteringDisplay.code(),
            "TRANSCODE_JOB_DOLBY_VISION_NEEDS_MASTERING_DISPLAY"
        );
        assert_eq!(
            TranscodeJobReason::FacetDisabled.code(),
            "SETTINGS_FACET_DISABLED"
        );
    }

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_JOB_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }

    /// Released fact keys and values are kept byte for byte.
    #[test]
    fn fact_keys_and_values_keep_their_wire_spelling() {
        let keys = TranscodeJobFact::ALL.map(TranscodeJobFact::code);
        assert_eq!(
            keys,
            [
                "setting",
                "passEnd",
                "exitCode",
                "guard",
                "filter",
                "maxRuns",
                "maxOpenJobs",
                "state",
                "joinReason",
                "check",
                "sourceValue",
                "outputValue",
                "expectedSize",
                "foundSize",
                "expectedAttachments",
                "foundAttachments",
                "stream",
                "guardStream",
                "codec",
                "container",
                "width",
                "height",
                "availableBytes",
                "requiredBytes",
                "placementCause",
                "retryAt",
                "placementAttempts",
                "importReason",
                "destination",
                "placedMediaFile",
                "original",
                "phase",
                "scryerDeaths",
                "lostRuns",
                "awaySeconds",
                "signal",
                "discItem",
                "discTrack",
                "discClip",
                "doviProfile",
                "expectedDoviProfile",
                "doviCompatibilityId",
                "fieldOrder",
                "pictures",
                "interlacedPictures",
                "field",
                "encoder",
                "argument",
                "accepted",
            ]
        );
        assert_eq!(keys, *ALL_FACTS);
        for fact in TranscodeJobFact::ALL {
            assert_eq!(TranscodeJobFact::from_code(fact.code()), Some(fact));
        }
        assert_eq!(TranscodeJobFact::from_code("syntheticFact"), None);
        assert_eq!(
            TranscodeOriginalOutcome::ALL.map(TranscodeOriginalOutcome::code),
            ["KEPT", "REMOVED", "LEFT_TO_CLEANUP"]
        );
        for outcome in TranscodeOriginalOutcome::ALL {
            assert_eq!(
                TranscodeOriginalOutcome::from_code(outcome.code()),
                Some(outcome)
            );
        }
        assert_eq!(TranscodeOriginalOutcome::from_code("SYNTHETIC"), None);
        assert_eq!(
            TranscodePhase::ALL.map(TranscodePhase::code),
            ["JOIN", "PLACEMENT"]
        );
        for phase in TranscodePhase::ALL {
            assert_eq!(TranscodePhase::from_code(phase.code()), Some(phase));
        }
        assert_eq!(TranscodePhase::from_code("SYNTHETIC"), None);
    }

    /// A wait is sent as the code it always was.
    #[test]
    fn a_wait_keeps_its_code() {
        use super::super::TranscodeWait;
        assert_eq!(
            TranscodeWait::DisabledByEnvironment.code(),
            "TRANSCODE_DISABLED_BY_ENVIRONMENT"
        );
        for reason in TranscodeJobReason::ALL {
            assert_eq!(TranscodeWait::Job(reason).code(), reason.code());
        }
        assert_eq!(
            TranscodeWait::Job(TranscodeJobReason::WaitingForFreeWorker).code(),
            "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER"
        );
    }
}
