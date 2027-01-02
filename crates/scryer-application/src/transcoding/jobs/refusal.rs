//! Stable names for what refuses, fails, holds or pauses a transcode job.
//!
//! Each one travels beside the English sentence as `extensions.reason`, and
//! a job's stored reason is one of them, so a client can say the same thing
//! in its own language instead of showing or matching the sentence. A name
//! states the condition, never the wording, and is API once released.

crate::reason_codes! {
    /// What refuses, fails, holds or pauses a transcode job.
    pub enum JobReason {
        /// No transcode job has the given id.
        NotFound => "TRANSCODE_JOB_NOT_FOUND",
        /// No media file has the given id.
        MediaFileNotFound => "TRANSCODE_JOB_MEDIA_FILE_NOT_FOUND",
        /// No transcode profile has the given id.
        ProfileNotFound => "TRANSCODE_JOB_PROFILE_NOT_FOUND",
        /// The media file already has a transcode that has not ended.
        AlreadyQueued => "TRANSCODE_JOB_ALREADY_QUEUED",
        /// The queue holds as many jobs that have not ended as it takes.
        QueueFull => "TRANSCODE_JOB_QUEUE_FULL",
        /// The media file has not been analyzed, so its streams are not known.
        SourceNotAnalyzed => "TRANSCODE_JOB_SOURCE_NOT_ANALYZED",
        /// The media file's analysis was from an older revision, and analyzing
        /// it again gave no complete analysis: it is damaged, ends early or has
        /// no video.
        SourceAnalysisFailed => "TRANSCODE_JOB_SOURCE_ANALYSIS_FAILED",
        /// Waiting: its source cannot be read; `sourceCause` says why when the
        /// job was tried, and it is tried again by `retryAt`.
        WaitingForSource => "TRANSCODE_JOB_WAITING_FOR_SOURCE",
        /// Waiting: Scryer failed to make its plan; it tries again by `retryAt`.
        WaitingToPlan => "TRANSCODE_JOB_WAITING_TO_PLAN",
        /// The media file's container is not one a transcode reads.
        SourceFormatUnsupported => "TRANSCODE_JOB_SOURCE_FORMAT_UNSUPPORTED",
        /// The profile is a Remux profile, which applies to Blu-ray and DVD discs only, so
        /// a transcode of a media file would change nothing.
        NothingToChange => "TRANSCODE_JOB_NOTHING_TO_CHANGE",
        /// The media file has attachments, no track beside the video to carry them
        /// in the side stream, and a container whose header the join cannot read
        /// them from (only Matroska's); `guard` holds the pass builder's code.
        AttachmentsWithoutSideTrack => "TRANSCODE_JOB_ATTACHMENTS_WITHOUT_SIDE_TRACK",
        /// A pass ended with another number of attachments in its side stream than
        /// the source has; `expectedAttachments` and `foundAttachments` hold both.
        AttachmentsLost => "TRANSCODE_JOB_ATTACHMENTS_LOST",
        /// The media file has a subtitle track the output cannot carry (TTML,
        /// teletext, or a codec Scryer does not know); `stream` and `codec` name it.
        SubtitleUnsupported => "TRANSCODE_JOB_SUBTITLE_UNSUPPORTED",
        /// The profile asks for a setting a transcode cannot carry out yet; the
        /// `setting` fact names it.
        SettingUnsupported => "TRANSCODE_JOB_SETTING_UNSUPPORTED",
        /// The job is in a state the request cannot apply to.
        StateConflict => "TRANSCODE_JOB_STATE_CONFLICT",
        /// Passes kept failing; the `passEnd` fact holds the last pass's end code.
        PassFailed => "TRANSCODE_JOB_PASS_FAILED",
        /// The worker refused the pass before running it; the `passEnd` fact holds
        /// its end code and `guard` the worker's guard code when it sent one.
        PassRefused => "TRANSCODE_JOB_PASS_REFUSED",
        /// The worker would not take the job.
        WorkerRefused => "TRANSCODE_JOB_WORKER_REFUSED",
        /// The source is larger or smaller than a worker takes.
        SourceSizeOutOfRange => "TRANSCODE_JOB_SOURCE_SIZE_OUT_OF_RANGE",
        /// The source file could not be read; `sourceCause` says why when it is
        /// known.
        SourceUnreadable => "TRANSCODE_JOB_SOURCE_UNREADABLE",
        /// Every piece is in, but this build cannot join them into one file yet.
        AssemblyUnavailable => "TRANSCODE_JOB_ASSEMBLY_UNAVAILABLE",
        /// Joining the pieces into one file failed; the `joinReason` fact holds
        /// the join's own code when it gave one.
        AssemblyFailed => "TRANSCODE_JOB_ASSEMBLY_FAILED",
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
        OutputTrackMismatch => "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH",
        /// Scryer's transcode scratch has less free space than the job writes
        /// next; the job waits for room instead of failing. The `availableBytes`
        /// and `requiredBytes` facts hold the figures.
        WaitingForScratchSpace => "TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE",
        /// An administrator paused the job.
        PausedByOperator => "TRANSCODE_JOB_PAUSED_BY_OPERATOR",
        /// A blocked schedule window stopped the job.
        PausedBySchedule => "TRANSCODE_JOB_PAUSED_BY_SCHEDULE",
        /// The pause switch stopped the job.
        PausedByPauseSwitch => "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH",
        /// The source file's size changed after the job was queued; the
        /// `expectedSize` fact holds the size queued and `foundSize` the size found,
        /// when it was read.
        SourceChanged => "TRANSCODE_JOB_SOURCE_CHANGED",
        /// A media-file event said the source was replaced, moved or deleted
        /// before the job finished reading it; the job was cancelled.
        SourceMoved => "TRANSCODE_JOB_SOURCE_MOVED",
        /// A recorded scratch path lies outside Scryer's transcode scratch folder,
        /// so it was not deleted.
        ScratchPathOutside => "TRANSCODE_JOB_SCRATCH_PATH_OUTSIDE",
        /// Waiting: transcoding is outside its allowed weekly windows.
        WaitingForSchedule => "TRANSCODE_JOB_WAITING_FOR_SCHEDULE",
        /// Waiting: transcoding is paused by the pause switch.
        WaitingForPauseSwitch => "TRANSCODE_JOB_WAITING_FOR_PAUSE_SWITCH",
        /// Waiting: no worker is connected and takes jobs.
        WaitingForWorker => "TRANSCODE_JOB_WAITING_FOR_WORKER",
        /// Waiting: every worker that could run it is busy.
        WaitingForFreeWorker => "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
        /// Waiting: no connected worker can run the profile's encoder.
        WaitingForCapableWorker => "TRANSCODE_JOB_WAITING_FOR_CAPABLE_WORKER",
        /// Waiting: a connected worker can run the profile's encoder, but none of
        /// them lists 10-bit output for it.
        WaitingForTenBitEncoder => "TRANSCODE_JOB_WAITING_FOR_TEN_BIT_ENCODER",
        /// Waiting: the job keeps the source's Dolby Vision, and a connected worker
        /// can run the profile's encoder, but no worker's ffmpeg lists Dolby Vision
        /// coding for it.
        WaitingForDolbyVisionEncoder => "TRANSCODE_JOB_WAITING_FOR_DOLBY_VISION_ENCODER",
        /// Waiting: a connected worker can run the job, but none is known to read
        /// the pass fields it needs (a bit depth other than the source's, or
        /// attachments).
        WaitingForNewerWorker => "TRANSCODE_JOB_WAITING_FOR_NEWER_WORKER",
        /// Waiting: a connected worker can run the job, but its ffmpeg is below
        /// the fix level the job needs: Scryer's ffmpeg n9.1-scryer.4 or later,
        /// for a disc copy with LPCM audio, Dolby Vision from a dual-layer
        /// (profile 7) source, colour only the container states, or an odd-sized
        /// picture for x265 or x264. A stock ffmpeg runs the last two. A tone map
        /// to SDR needs an ffmpeg that lists the `zscale`, `tonemap` and
        /// `sidedata` filters, and a source whose fields are treated one that
        /// lists the filters that sample and treat them (`idet`, `bwdif`,
        /// `fieldmatch`, `yadif`, `decimate` and the rest).
        WaitingForFfmpegFix => "TRANSCODE_JOB_WAITING_FOR_FFMPEG_FIX",
        /// Waiting: an earlier job is ahead of it in the queue.
        WaitingInQueue => "TRANSCODE_JOB_WAITING_IN_QUEUE",
        /// Waiting: the job's worker disconnected and the job waits for it.
        WaitingForWorkerReturn => "TRANSCODE_JOB_WAITING_FOR_WORKER_RETURN",
        /// Waiting: the job's last run was lost to its host or connection, and the
        /// next one starts at `retryAt`. `lostRuns` holds the runs lost in a row
        /// without new finished segments.
        WaitingAfterLostRun => "TRANSCODE_JOB_WAITING_AFTER_LOST_RUN",
        /// The job's runs were lost to their host or connection too many times in
        /// a row without new finished segments. `lostRuns` holds how many, and
        /// `passEnd` the last loss's own code when it gave one.
        RunsKeptBeingLost => "TRANSCODE_JOB_RUNS_KEPT_BEING_LOST",
        /// A running job's worker was away longer than Scryer waits for it, so the
        /// job went back to the queue for another worker. The `awaySeconds` fact
        /// holds how long Scryer waited.
        WorkerAwayTooLong => "TRANSCODE_JOB_WORKER_AWAY_TOO_LONG",
        /// The joined output is not smaller than its source, so it was kept out of
        /// the library. The `expectedSize` fact holds the source's size and
        /// `foundSize` the output's.
        NotWorthEncoding => "TRANSCODE_JOB_NOT_WORTH_ENCODING",
        /// The joined output failed verification before placement; the
        /// `importReason` fact holds the import check's own code when it gave one.
        OutputRejected => "TRANSCODE_JOB_OUTPUT_REJECTED",
        /// The verified output could not be placed in the library; the original
        /// was left as it was.
        PlacementFailed => "TRANSCODE_JOB_PLACEMENT_FAILED",
        /// Waiting: placing the verified output failed because the library's
        /// volume is short of space. The joined file is kept and placement is
        /// tried again when the volume has room or at `retryAt`. `availableBytes`
        /// holds the volume's free bytes when they were read, `requiredBytes` the
        /// joined file's size, `placementCause` the failure's own code when it gave
        /// one, and `placementAttempts` the attempts so far.
        PlacementWaitingForSpace => "TRANSCODE_JOB_PLACEMENT_WAITING_FOR_SPACE",
        /// Waiting: placing the verified output failed for a reason that may pass
        /// (the library's share or the store failed for now, or the quality
        /// profile holds no keep or delete choice). The joined file is kept and
        /// placement is tried again at `retryAt`. `placementCause` holds the
        /// failure's own code when it gave one, and `placementAttempts` the
        /// attempts so far.
        PlacementWaiting => "TRANSCODE_JOB_PLACEMENT_WAITING",
        /// The path the transcode would be placed at holds another file; nothing
        /// was overwritten and the original was left as it was.
        DestinationTaken => "TRANSCODE_JOB_DESTINATION_TAKEN",
        /// The quality profile names the transcode profile but holds no readable
        /// keep or delete choice; the original was left as it was.
        OriginalNotChosen => "TRANSCODE_JOB_ORIGINAL_NOT_CHOSEN",
        /// The episode job's file is no longer linked to any episode, so its
        /// transcode was not placed; the original was left as it was.
        EpisodeUnlinked => "TRANSCODE_JOB_EPISODE_UNLINKED",
        /// Scryer stopped without shutting down while it ran part of the job
        /// itself too many times, so that part may be what stops it; the job is not
        /// started again. The `phase` fact names the part and `scryerDeaths` how
        /// many times.
        DiedWithScryer => "TRANSCODE_JOB_DIED_WITH_SCRYER",
        /// A part of the job Scryer runs itself panicked; the `phase` fact names
        /// the part. The job is not started again.
        RunPanicked => "TRANSCODE_JOB_RUN_PANICKED",
        /// Scryer's own ffmpeg was ended by a signal or crashed instead of exiting;
        /// the `signal` fact holds the signal on Unix, and `exitCode` the crash
        /// status on Windows. The job is not started again.
        FfmpegCrashed => "TRANSCODE_JOB_FFMPEG_CRASHED",
        /// A disc job's piece did not join the film's file cleanly at its seam, or
        /// its length did not match its play item. The `discItem` fact names the
        /// item and `joinReason` the join's own code. The job is not run again.
        DiscSeamCheckFailed => "TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED",
        /// A disc job's piece did not hold the tracks the plan names, in its order
        /// and with its codecs. The `discItem` fact names the item and `discTrack`
        /// the first track that differs. The job is not run again.
        DiscTrackMismatch => "TRANSCODE_JOB_DISC_TRACK_MISMATCH",
        /// A clip of a disc job's disc changed size, or went, after the job was
        /// queued; the import is held again. `expectedSize` and `foundSize` hold
        /// the sizes when one was read.
        DiscSourceChanged => "TRANSCODE_JOB_DISC_SOURCE_CHANGED",
        /// Appending a disc job's piece to the film's file failed for a reason other
        /// than its seam or its tracks. The `discItem` fact names the item and
        /// `joinReason` the join's own code.
        DiscAppendFailed => "TRANSCODE_JOB_DISC_APPEND_FAILED",
        /// A disc job's Dolby Vision could not be carried into the film's file:
        /// the join could not merge a piece's two layers into one track (the
        /// `discItem` fact names the item and `joinReason` the join's own code), or
        /// the profile now converts the audio while it copies the video, a rewrite
        /// that may drop the enhancement layer's configuration. Nothing is written
        /// without it; the job is not run again.
        DiscDolbyVisionNotCarried => "TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED",
        /// A play item of a DVD title carries no video: its video objects hold no
        /// picture stream to copy. The `discItem` fact names the item. The job is
        /// not run again.
        DiscVideoNotCarried => "TRANSCODE_JOB_DISC_VIDEO_NOT_CARRIED",
        /// A DVD title's IFO names audio tracks, and no play item's video objects
        /// carry any of them, so the title would be written without sound. The job
        /// is not run again.
        DiscAudioNotCarried => "TRANSCODE_JOB_DISC_AUDIO_NOT_CARRIED",
        /// The source has Dolby Vision that an encode cannot carry: a profile or
        /// base layer other than an HDR10, HLG or SDR compatible one (profile 7 or
        /// 8 HEVC), or one whose colour tags do not say which, or profile 5 for an
        /// AV1 encode or with colour tags other than IPT or unspecified. The
        /// `doviProfile`
        /// and `doviCompatibilityId` facts hold what the source's record says.
        /// The profile can drop Dolby Vision on purpose with "Keep HDR, drop Dolby
        /// Vision".
        DolbyVisionSourceUnsupported => "TRANSCODE_JOB_DOLBY_VISION_SOURCE_UNSUPPORTED",
        /// The source has Dolby Vision and the profile keeps it, but a profile
        /// setting rules out every encoder that writes it: only software encoders
        /// carry it, at 10 bits (SVT-AV1 or libaom for AV1, x265 for HEVC). The
        /// `setting` fact names the setting.
        DolbyVisionSettingUnsupported => "TRANSCODE_JOB_DOLBY_VISION_SETTING_UNSUPPORTED",
        /// The job was to carry the source's Dolby Vision, and the joined output
        /// has none, or another profile than the one expected; it was kept out of
        /// the library. `expectedDoviProfile` holds the profile expected and
        /// `doviProfile` the one found, when there is one.
        DolbyVisionLost => "TRANSCODE_JOB_DOLBY_VISION_LOST",
        /// The profile writes SDR and the source is Dolby Vision profile 5, whose
        /// picture has no HDR10 base a tone map can convert. `setting` names
        /// `video.hdr`; `doviProfile` and `doviCompatibilityId` hold what the
        /// source's record says.
        TonemapDolbyVisionIpt => "TRANSCODE_JOB_TONEMAP_DOLBY_VISION_IPT",
        /// The profile writes SDR and the source is HDR, but its analysis says
        /// neither its transfer (PQ or HLG) nor a Dolby Vision base layer that
        /// does, so there is nothing to tone map from. `setting` names
        /// `video.hdr`, with the Dolby Vision facts when the source has a record.
        TonemapSourceUnknown => "TRANSCODE_JOB_TONEMAP_SOURCE_UNKNOWN",
        /// A retry was asked of a job whose subject is not a media file, such as a
        /// held disc import's copy; the import queues its copy again itself.
        RetryUnsupportedSubject => "TRANSCODE_JOB_RETRY_UNSUPPORTED_SUBJECT",
        /// The pieces a job held were made with another pass, another ffmpeg or
        /// another source than its next run's, so they were dropped and the run
        /// started from the beginning. Kept on the job beside the run it names.
        ResumeSettingsChanged => "TRANSCODE_JOB_RESUME_SETTINGS_CHANGED",
        /// The source video is interlaced, and the encode cannot treat its fields:
        /// an Expert profile's arguments stand in for every modelled setting, or
        /// the source has no duration to place the samples by. It would keep the
        /// combing, so the job is not started; copying the video is unaffected.
        /// Any other encode samples the pictures and deinterlaces or inverse
        /// telecines them instead. `stream` names the video and `fieldOrder` gives its
        /// order. When the analysis read the pictures, `pictures` and
        /// `interlacedPictures` say how many it read and how many were interlaced:
        /// at least as many as were progressive.
        SourceInterlaced => "TRANSCODE_JOB_SOURCE_INTERLACED",
        /// The analysis did not read the source video's pictures and its sequence
        /// header allows interlacing, so it cannot tell whether the pictures are
        /// interlaced, and an encode is not started. `stream` names the video and
        /// `codec` its codec; analyzing the file again settles it.
        SourceScanUnknown => "TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN",
        /// x265 would not start the encode: the source's Dolby Vision becomes
        /// profile 8.1, which x265 writes only with the HDR10 mastering display,
        /// and the source's first frame carries none. `exitCode` holds ffmpeg's
        /// exit status. Every run of the same source stops the same way, so the
        /// job is not run again. The profile can drop Dolby Vision on purpose with
        /// "Keep HDR, drop Dolby Vision", or encode AV1.
        DolbyVisionNeedsMasteringDisplay => "TRANSCODE_JOB_DOLBY_VISION_NEEDS_MASTERING_DISPLAY",
        /// ffmpeg could not seek the source to where the pass starts. It would go
        /// on from wherever the source was, so what it wrote would start at the
        /// wrong time; the worker failed the pass instead. A pass of a job or an
        /// optical preview can end this way.
        InputSeekFailed => "TRANSCODE_JOB_INPUT_SEEK_FAILED",
        /// A preview's seek landed past the first time it was to show, twice (the
        /// second time with a wider lead-in), so the frames it would show are not
        /// the ones asked for; the worker failed the pass instead.
        InputSeekLandedLate => "TRANSCODE_JOB_INPUT_SEEK_LANDED_LATE",
        /// The packets of the source audio stream an Opus track is made from give
        /// no place a decoder can start, so after a stop that track alone is made
        /// again from the source's start.
        ResumeOpusNoGrid => "TRANSCODE_JOB_RESUME_OPUS_NO_GRID",
        /// The source names no Cues, so where its demuxer lands on a seek is not
        /// known, and an Opus track made from it is made again from the source's
        /// start after a stop.
        ResumeOpusNoCues => "TRANSCODE_JOB_RESUME_OPUS_NO_CUES",
        /// Near where a run goes on, the packets of the source audio stream an
        /// Opus track is made from lie on no one phase within reach, so that
        /// track alone is made again from the source's start in that run.
        ResumeOpusPhaseBreak => "TRANSCODE_JOB_RESUME_OPUS_PHASE_BREAK",
        /// An Expert profile's video arguments name no encoder, or one a transcode
        /// does not run: only the AV1, HEVC and H.264 encoders Scryer routes. `field`
        /// names the arguments and `encoder` the name they give, when they give one.
        ExpertEncoderUnknown => "TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN",
        /// An Expert profile's video encode of a source whose length the analysis
        /// did not give: the output's bound is taken from it.
        ExpertDurationUnknown => "TRANSCODE_JOB_EXPERT_DURATION_UNKNOWN",
        /// An Expert profile's encode whose output mediaprobe does not read as
        /// AV1, HEVC or H.264 video in Matroska; the original is left as it was.
        ExpertOutputFormat => "TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT",
        /// Waiting: a disc read's disc left its drive, or another took its
        /// place, and the read waits for its own disc to be put back.
        WaitingForDisc => "TRANSCODE_JOB_WAITING_FOR_DISC",
        /// Waiting: a disc read's last attempt failed, and the next one starts
        /// after a short wait.
        WaitingToReadAgain => "TRANSCODE_JOB_WAITING_TO_READ_AGAIN",
        /// Waiting: only the worker that holds the title's disc can copy the
        /// title, and it is not connected or does not offer the copy.
        WaitingForDiscCopyWorker => "TRANSCODE_JOB_WAITING_FOR_DISC_COPY_WORKER",
        /// Waiting: the worker that holds the title's disc has no room in its
        /// scratch for the title's file, which it makes to encode the title.
        /// `availableBytes` and `requiredBytes` give the sizes when known.
        WaitingForWorkerScratch => "TRANSCODE_JOB_WAITING_FOR_WORKER_SCRATCH",
        /// The title's file, made again by its worker, is not the one the
        /// pieces Scryer already has were encoded from.
        DiscTitleChanged => "TRANSCODE_JOB_DISC_TITLE_CHANGED",
        /// The worker that read the title's disc holds no copy of it any more.
        DiscCopyGone => "TRANSCODE_JOB_DISC_COPY_GONE",
        /// The worker's copy of the title's disc is not as it was read.
        DiscCopyDamaged => "TRANSCODE_JOB_DISC_COPY_DAMAGED",
    }
}

impl JobReason {
    /// Why the job of a title ends whose worker lost its copy of the disc.
    pub const fn of_lost_copy(lost: crate::optical::refusal::CopyLost) -> Self {
        match lost {
            crate::optical::refusal::CopyLost::Gone => Self::DiscCopyGone,
            crate::optical::refusal::CopyLost::Damaged => Self::DiscCopyDamaged,
        }
    }

    /// What happened to the worker's copy, for a job that ended by it.
    pub fn lost_copy(self) -> Option<crate::optical::refusal::CopyLost> {
        crate::optical::refusal::CopyLost::ALL
            .into_iter()
            .find(|lost| Self::of_lost_copy(*lost) == self)
    }
}

/// The job's reason for a fault an executor's ffmpeg log named (one of
/// [`scryer_transcode_command::faults`]), when Scryer knows it. A fault a
/// newer worker names and Scryer does not know is `None`: the pass keeps
/// its own end code.
pub fn for_ffmpeg_fault(fault: &str) -> Option<JobReason> {
    use scryer_transcode_command::faults;
    match fault {
        faults::DOLBY_VISION_NEEDS_MASTERING_DISPLAY => {
            Some(JobReason::DolbyVisionNeedsMasteringDisplay)
        }
        faults::INPUT_SEEK_FAILED => Some(JobReason::InputSeekFailed),
        faults::INPUT_SEEK_LANDED_LATE => Some(JobReason::InputSeekLandedLate),
        _ => None,
    }
}

crate::reason_codes! {
    /// A fact of a transcode job refusal: its code is the name of the GraphQL
    /// error extension that carries it.
    pub enum TranscodeJobFact {
        /// The profile setting a transcode cannot carry out yet.
        Setting => "setting",
        /// The end code of the pass a job failed or was refused on.
        PassEnd => "passEnd",
        /// ffmpeg's exit status in the pass a job failed on, when it exited with one.
        ExitCode => "exitCode",
        /// The worker's guard code for a refused pass.
        Guard => "guard",
        /// The ffmpeg filter a refused pass needed that the worker's ffmpeg lacks.
        Filter => "filter",
        /// How many runs a job may start before it fails.
        MaxRuns => "maxRuns",
        /// The most jobs the queue holds.
        MaxOpenJobs => "maxOpenJobs",
        /// The job's state when a request did not fit it.
        State => "state",
        /// The join's own reason code for a failed assembly.
        JoinReason => "joinReason",
        /// Which check of the joined file failed.
        Check => "check",
        /// The source's value the joined file was checked against.
        SourceValue => "sourceValue",
        /// The joined file's value.
        OutputValue => "outputValue",
        /// The source's size, in bytes, when the job was queued.
        ExpectedSize => "expectedSize",
        /// The source's size, in bytes, as found when it was read.
        FoundSize => "foundSize",
        /// How many attachments the source has.
        ExpectedAttachments => "expectedAttachments",
        /// How many attachments a pass's side stream held, when it was read.
        FoundAttachments => "foundAttachments",
        /// The stream a worker's guard named: its container id when the pass named
        /// it by id, else its index.
        GuardStream => "guardStream",
        /// The source stream a refusal is about, by its index among the source's
        /// streams.
        Stream => "stream",
        /// The codec of the stream a refusal is about, by mediaprobe's name.
        Codec => "codec",
        /// A file's container, by mediaprobe's name.
        Container => "container",
        /// The source video's field order, as the analysis gives it:
        /// `interlaced`, `top_first` or `bottom_first`.
        FieldOrder => "fieldOrder",
        /// How many of the source video's pictures the analysis read.
        Pictures => "pictures",
        /// How many of the pictures read were interlaced.
        InterlacedPictures => "interlacedPictures",
        /// The source video's width and height, for a setting its size rules out.
        Width => "width",
        /// See [`WIDTH_FACT`].
        Height => "height",
        /// Free bytes on the transcode scratch's volume when it was read.
        AvailableBytes => "availableBytes",
        /// Free bytes the job needs there: in scratch, what it writes next and the
        /// floor kept; in the library, the joined file's size.
        RequiredBytes => "requiredBytes",
        /// The code of the failure a waiting placement tries again after.
        PlacementCause => "placementCause",
        /// When a waiting placement is tried again at the latest, RFC 3339 in UTC.
        RetryAt => "retryAt",
        /// How many times a waiting placement has been tried.
        PlacementAttempts => "placementAttempts",
        /// The code of what kept a source from being read.
        SourceCause => "sourceCause",
        /// How many times a queued job's plan could not be made.
        SourceAttempts => "sourceAttempts",
        /// Whether the library folder of a source that could not be read is there:
        /// a [`SourceFolder`] code.
        SourceFolder => "sourceFolder",
        /// When a job whose source stays unreadable in a folder that is there ends
        /// at the earliest, RFC 3339 in UTC.
        SourceGiveUpAt => "sourceGiveUpAt",
        /// With [`JobReason::DestinationTaken`]: the library path another file holds.
        Destination => "destination",
        /// The import check's code for a rejected output.
        ImportReason => "importReason",
        /// The media file a placed transcode became.
        PlacedMediaFile => "placedMediaFile",
        /// What happened to the original once its transcode was placed: an
        /// [`OriginalOutcome`].
        Original => "original",
        /// The part of a job Scryer runs itself that panicked or was running when
        /// Scryer stopped: an [`InProcessPhase`].
        Phase => "phase",
        /// The times Scryer stopped without shutting down while it ran the part of
        /// the job the `phase` fact names.
        Deaths => "scryerDeaths",
        /// The job's runs lost to their host or connection in a row without new
        /// finished segments.
        LostRuns => "lostRuns",
        /// How long, in seconds, Scryer waited for a job's worker to come back.
        AwaySeconds => "awaySeconds",
        /// The signal that ended ffmpeg, by its name without `SIG`: one of
        /// [`CRASH_SIGNALS`].
        Signal => "signal",
        /// The play item of a disc job a refusal is about, by its position in the
        /// title's playlist from 0.
        DiscItem => "discItem",
        /// The track of a disc job's piece a refusal is about, by its position in
        /// the piece from 0.
        DiscTrack => "discTrack",
        /// The clip of a disc job a refusal is about, by its path in the disc
        /// folder (`BDMV/STREAM/00010.m2ts`).
        DiscClip => "discClip",
        /// A Dolby Vision profile number, as a record states it.
        DoviProfile => "doviProfile",
        /// The Dolby Vision profile a job's output was to have.
        ExpectedDoviProfile => "expectedDoviProfile",
        /// A Dolby Vision record's base-layer signal compatibility id.
        DoviCompatibility => "doviCompatibilityId",
        /// The profile field a refusal is about, by its path in the profile input.
        Field => "field",
        /// An ffmpeg encoder name.
        Encoder => "encoder",
        /// One argument of an Expert profile's arguments, as written.
        Argument => "argument",
        /// The spelling an Expert option must be written in, beside the
        /// [`ARGUMENT_FACT`] that used another.
        Accepted => "accepted",
    }
}

/// The profile setting a transcode cannot carry out yet.
pub const SETTING_FACT: &str = TranscodeJobFact::Setting.code();
/// The end code of the pass a job failed or was refused on.
pub const PASS_END_FACT: &str = TranscodeJobFact::PassEnd.code();
/// ffmpeg's exit status in the pass a job failed on, when it exited with one.
pub const EXIT_CODE_FACT: &str = TranscodeJobFact::ExitCode.code();
/// The worker's guard code for a refused pass.
pub const GUARD_FACT: &str = TranscodeJobFact::Guard.code();
/// The ffmpeg filter a refused pass needed that the worker's ffmpeg lacks.
pub const FILTER_FACT: &str = TranscodeJobFact::Filter.code();
/// How many runs a job may start before it fails.
pub const MAX_RUNS_FACT: &str = TranscodeJobFact::MaxRuns.code();
/// The most jobs the queue holds.
pub const MAX_OPEN_JOBS_FACT: &str = TranscodeJobFact::MaxOpenJobs.code();
/// The job's state when a request did not fit it.
pub const STATE_FACT: &str = TranscodeJobFact::State.code();
/// The join's own reason code for a failed assembly.
pub const JOIN_REASON_FACT: &str = TranscodeJobFact::JoinReason.code();
/// Which check of the joined file failed.
pub const CHECK_FACT: &str = TranscodeJobFact::Check.code();
/// The source's value the joined file was checked against.
pub const SOURCE_VALUE_FACT: &str = TranscodeJobFact::SourceValue.code();
/// The joined file's value.
pub const OUTPUT_VALUE_FACT: &str = TranscodeJobFact::OutputValue.code();
/// The source's size, in bytes, when the job was queued.
pub const EXPECTED_SIZE_FACT: &str = TranscodeJobFact::ExpectedSize.code();
/// The source's size, in bytes, as found when it was read.
pub const FOUND_SIZE_FACT: &str = TranscodeJobFact::FoundSize.code();
/// How many attachments the source has.
pub const EXPECTED_ATTACHMENTS_FACT: &str = TranscodeJobFact::ExpectedAttachments.code();
/// How many attachments a pass's side stream held, when it was read.
pub const FOUND_ATTACHMENTS_FACT: &str = TranscodeJobFact::FoundAttachments.code();

/// The stream a worker's guard named: its container id when the pass named
/// it by id, else its index.
pub const GUARD_STREAM_FACT: &str = TranscodeJobFact::GuardStream.code();
/// The source stream a refusal is about, by its index among the source's
/// streams.
pub const STREAM_FACT: &str = TranscodeJobFact::Stream.code();
/// The codec of the stream a refusal is about, by mediaprobe's name.
pub const CODEC_FACT: &str = TranscodeJobFact::Codec.code();
/// A file's container, by mediaprobe's name.
pub const CONTAINER_FACT: &str = TranscodeJobFact::Container.code();
/// The source video's field order, as the analysis gives it:
/// `interlaced`, `top_first` or `bottom_first`.
pub const FIELD_ORDER_FACT: &str = TranscodeJobFact::FieldOrder.code();
/// How many of the source video's pictures the analysis read.
pub const PICTURES_FACT: &str = TranscodeJobFact::Pictures.code();
/// How many of the pictures read were interlaced.
pub const INTERLACED_PICTURES_FACT: &str = TranscodeJobFact::InterlacedPictures.code();
/// The source video's width and height, for a setting its size rules out.
pub const WIDTH_FACT: &str = TranscodeJobFact::Width.code();
/// See [`WIDTH_FACT`].
pub const HEIGHT_FACT: &str = TranscodeJobFact::Height.code();
/// Free bytes on the transcode scratch's volume when it was read.
pub const AVAILABLE_BYTES_FACT: &str = TranscodeJobFact::AvailableBytes.code();
/// Free bytes the job needs there: in scratch, what it writes next and the
/// floor kept; in the library, the joined file's size.
pub const REQUIRED_BYTES_FACT: &str = TranscodeJobFact::RequiredBytes.code();
/// The code of the failure a waiting placement tries again after.
pub const PLACEMENT_CAUSE_FACT: &str = TranscodeJobFact::PlacementCause.code();
/// When a waiting placement is tried again at the latest, RFC 3339 in UTC.
pub const RETRY_AT_FACT: &str = TranscodeJobFact::RetryAt.code();
/// How many times a waiting placement has been tried.
pub const PLACEMENT_ATTEMPTS_FACT: &str = TranscodeJobFact::PlacementAttempts.code();
/// The code of what kept a source from being read.
pub const SOURCE_CAUSE_FACT: &str = TranscodeJobFact::SourceCause.code();
/// How many times a queued job's plan could not be made.
pub const SOURCE_ATTEMPTS_FACT: &str = TranscodeJobFact::SourceAttempts.code();
/// Whether the library folder of a source that could not be read is there:
/// a [`SourceFolder`] code.
pub const SOURCE_FOLDER_FACT: &str = TranscodeJobFact::SourceFolder.code();
/// When a job whose source stays unreadable in a folder that is there ends
/// at the earliest, RFC 3339 in UTC.
pub const SOURCE_GIVE_UP_AT_FACT: &str = TranscodeJobFact::SourceGiveUpAt.code();

/// With [`JobReason::DestinationTaken`]: the library path another file holds.
pub const DESTINATION_FACT: &str = TranscodeJobFact::Destination.code();
/// The import check's code for a rejected output.
pub const IMPORT_REASON_FACT: &str = TranscodeJobFact::ImportReason.code();
/// The media file a placed transcode became.
pub const PLACED_MEDIA_FILE_FACT: &str = TranscodeJobFact::PlacedMediaFile.code();
/// What happened to the original once its transcode was placed: an
/// [`OriginalOutcome`].
pub const ORIGINAL_FACT: &str = TranscodeJobFact::Original.code();

crate::reason_codes! {
    /// What became of the original of a placed transcode, as
    /// [`ORIGINAL_FACT`] gives it.
    pub enum OriginalOutcome {
        /// The original stays next to its transcode.
        Kept => "KEPT",
        /// The original was removed the way a replaced file is, through the
        /// recycle bin when it is on.
        Removed => "REMOVED",
        /// The original is a disc download, which the download cleanup
        /// removes when the removal settings and the seeding goal allow it.
        LeftToCleanup => "LEFT_TO_CLEANUP",
    }
}

/// The part of a job Scryer runs itself that panicked or was running when
/// Scryer stopped: an [`InProcessPhase`].
pub const PHASE_FACT: &str = TranscodeJobFact::Phase.code();
/// The times Scryer stopped without shutting down while it ran the part of
/// the job the `phase` fact names.
pub const DEATHS_FACT: &str = TranscodeJobFact::Deaths.code();
/// The job's runs lost to their host or connection in a row without new
/// finished segments.
pub const LOST_RUNS_FACT: &str = TranscodeJobFact::LostRuns.code();
/// How long, in seconds, Scryer waited for a job's worker to come back.
pub const AWAY_SECONDS_FACT: &str = TranscodeJobFact::AwaySeconds.code();

crate::reason_codes! {
    /// A part of a job Scryer runs itself, as [`PHASE_FACT`] gives it.
    pub enum InProcessPhase {
        /// The join of the job's pieces.
        Join => "JOIN",
        /// The verification and placement of the joined file.
        Placement => "PLACEMENT",
    }
}

/// The signal that ended ffmpeg, by its name without `SIG`: one of
/// [`CRASH_SIGNALS`].
pub const SIGNAL_FACT: &str = TranscodeJobFact::Signal.code();
/// The signals that mean ffmpeg crashed, as opposed to being stopped: a
/// fault, an abort or a trap. A job whose ffmpeg one of these ends fails
/// with [`JobReason::FfmpegCrashed`]; any other signal is an ordinary failed pass.
pub const CRASH_SIGNALS: &[&str] = &["SEGV", "ILL", "ABRT", "BUS", "FPE", "SYS", "TRAP"];

/// The play item of a disc job a refusal is about, by its position in the
/// title's playlist from 0.
pub const DISC_ITEM_FACT: &str = TranscodeJobFact::DiscItem.code();
/// The track of a disc job's piece a refusal is about, by its position in
/// the piece from 0.
pub const DISC_TRACK_FACT: &str = TranscodeJobFact::DiscTrack.code();
/// The clip of a disc job a refusal is about, by its path in the disc
/// folder (`BDMV/STREAM/00010.m2ts`).
pub const DISC_CLIP_FACT: &str = TranscodeJobFact::DiscClip.code();
/// A Dolby Vision profile number, as a record states it.
pub const DOVI_PROFILE_FACT: &str = TranscodeJobFact::DoviProfile.code();
/// The Dolby Vision profile a job's output was to have.
pub const EXPECTED_DOVI_PROFILE_FACT: &str = TranscodeJobFact::ExpectedDoviProfile.code();
/// A Dolby Vision record's base-layer signal compatibility id.
pub const DOVI_COMPATIBILITY_FACT: &str = TranscodeJobFact::DoviCompatibility.code();

/// The profile field a refusal is about, by its path in the profile input.
pub const FIELD_FACT: &str = TranscodeJobFact::Field.code();
/// An ffmpeg encoder name.
pub const ENCODER_FACT: &str = TranscodeJobFact::Encoder.code();
/// One argument of an Expert profile's arguments, as written.
pub const ARGUMENT_FACT: &str = TranscodeJobFact::Argument.code();
/// The spelling an Expert option must be written in, beside the
/// [`ARGUMENT_FACT`] that used another.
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
    SOURCE_CAUSE_FACT,
    SOURCE_ATTEMPTS_FACT,
    SOURCE_FOLDER_FACT,
    SOURCE_GIVE_UP_AT_FACT,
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

crate::reason_codes! {
    /// Why nothing new is transcoded for a title, whatever the job.
    pub enum FacetReason {
        /// The title's facet is turned off for the instance.
        Disabled => "SETTINGS_FACET_DISABLED",
    }
}

crate::reason_union! {
    /// Why a transcode job failed, was refused, is paused or waits: a reason
    /// of the jobs, or of the area the job met it in.
    pub enum TranscodeReason {
        /// The jobs' own.
        Job(JobReason),
        /// Of the SSH host its run was on.
        SshHost(crate::transcoding::ssh_hosts::refusal::SshHostReason),
        /// Of the worker's process on its SSH host.
        SshWorker(crate::transcoding::ssh_workers::refusal::SshWorkerReason),
        /// Of the disc read it is.
        Optical(crate::optical::refusal::OpticalReason),
        /// Of the machine it was given to.
        Worker(crate::transcoding::workers::refusal::WorkerReason),
        /// Of the profile it follows.
        Profile(crate::transcode_profiles::refusal::TranscodeProfileReason),
        /// Of the title's facet.
        Facet(FacetReason),
        /// Of whether transcoding may run here at all.
        Availability(crate::transcoding::availability::refusal::AvailabilityReason),
    }
}

/// What a queued job waits for before its plan is made from its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanWait {
    /// Its source cannot be read.
    ForSource,
    /// Scryer failed to make its plan.
    ToPlan,
}

impl PlanWait {
    pub const ALL: [Self; 2] = [Self::ForSource, Self::ToPlan];

    /// The wait as the job's reason.
    pub const fn reason(self) -> JobReason {
        match self {
            Self::ForSource => JobReason::WaitingForSource,
            Self::ToPlan => JobReason::WaitingToPlan,
        }
    }

    /// The wait `reason` names; `None` for any other reason.
    pub fn of(reason: TranscodeReason) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|wait| TranscodeReason::Job(wait.reason()) == reason)
    }
}

crate::reason_codes! {
    /// Whether the library folder of a source that could not be read is
    /// there: the value of [`SOURCE_FOLDER_FACT`].
    pub enum SourceFolder {
        /// It is gone, empty as an unmounted folder is, or does not answer.
        Away => "AWAY",
        /// It lists its entries.
        Present => "PRESENT",
    }
}

/// How a pass ended: the worker's own end, or the job's reason that stands in
/// for it when ffmpeg stopped for a fault every run of the source would hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassEndCode {
    Pass(scryer_transcode_link::messages::PassEnd),
    Fault(JobReason),
}

impl PassEndCode {
    /// The stable code, as it is stored and shown.
    pub fn code(self) -> &'static str {
        match self {
            Self::Pass(end) => end.code(),
            Self::Fault(reason) => reason.code(),
        }
    }

    /// The end a stored code names; `None` for one this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        scryer_transcode_link::messages::PassEnd::ALL
            .iter()
            .find(|end| end.code() == code)
            .map(|end| Self::Pass(*end))
            .or_else(|| JobReason::parse(code).map(Self::Fault))
    }
}

impl std::fmt::Display for PassEndCode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl crate::reason_codes::ReasonCode for PassEndCode {
    fn code(self) -> &'static str {
        Self::code(self)
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

crate::reason_codes! {
    /// Why a join of a transcode's or a disc title's pieces failed: the reasons
    /// of the join library, which names them by their codes alone.
    pub enum JoinReason {
        /// Reading an input failed below the container level.
        InputUnreadable => "TRANSCODE_JOIN_INPUT_UNREADABLE",
        /// Writing the output failed.
        OutputUnwritable => "TRANSCODE_JOIN_OUTPUT_UNWRITABLE",
        /// An input does not start with an EBML header for a Matroska or WebM document.
        NotMatroska => "TRANSCODE_JOIN_NOT_MATROSKA",
        /// An input holds an element that cannot be parsed or overruns its parent.
        Malformed => "TRANSCODE_JOIN_MALFORMED",
        /// An input ends inside an element, or before a packet the job needs.
        Truncated => "TRANSCODE_JOIN_TRUNCATED",
        /// An element is larger than the join's limit for its kind.
        ElementTooLarge => "TRANSCODE_JOIN_ELEMENT_TOO_LARGE",
        /// The job has more inputs or tracks than the join's limits allow, or none.
        JobOutOfBounds => "TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS",
        /// Inputs do not share one timestamp scale.
        TimestampScaleMismatch => "TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH",
        /// A packet timestamp cannot be represented in the output.
        TimestampOutOfRange => "TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE",
        /// A block names a track its input's header does not declare.
        UnknownTrack => "TRANSCODE_JOIN_UNKNOWN_TRACK",
        /// A video segment does not hold exactly one video track.
        SegmentNotVideoOnly => "TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY",
        /// A video segment's track differs from the first segment's.
        SegmentTrackMismatch => "TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH",
        /// A video segment's track states another display turn than the job's.
        SegmentTurnMismatch => "TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH",
        /// A video segment holds no packets.
        SegmentEmpty => "TRANSCODE_JOIN_SEGMENT_EMPTY",
        /// A video segment's first packet is not a key frame.
        SegmentNotKeyStart => "TRANSCODE_JOIN_SEGMENT_NOT_KEY_START",
        /// A video segment repeats or precedes a timestamp already joined.
        SegmentOverlap => "TRANSCODE_JOIN_SEGMENT_OVERLAP",
        /// A video segment starts later than one frame after the previous one ends.
        SegmentGap => "TRANSCODE_JOIN_SEGMENT_GAP",
        /// A video segment holds more packets than the join's limit.
        SegmentTooLong => "TRANSCODE_JOIN_SEGMENT_TOO_LONG",
        /// A side piece's track layout differs from the first piece's.
        SideLayoutMismatch => "TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH",
        /// A side piece's ledger does not name each of its tracks exactly once.
        LedgerMismatch => "TRANSCODE_JOIN_LEDGER_MISMATCH",
        /// A side piece's first kept packet is not the one the ledger names.
        SideResumeMismatch => "TRANSCODE_JOIN_SIDE_RESUME_MISMATCH",
        /// A side piece resumes a track on a packet that is not a key packet.
        SideResumeNotKey => "TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY",
        /// A side piece's first kept packet is not after the previous piece's last.
        SideOverlap => "TRANSCODE_JOIN_SIDE_OVERLAP",
        /// A side piece ends before the packets its ledger says to keep.
        SidePieceShort => "TRANSCODE_JOIN_SIDE_PIECE_SHORT",
        /// The metadata input holds no attachments before its first cluster,
        /// where the job expects them.
        MetadataAttachmentsMissing => "TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING",
        /// An append plan is empty, out of bounds or contradicts itself.
        AppendPlanInvalid => "TRANSCODE_JOIN_APPEND_PLAN_INVALID",
        /// A play item's piece lacks a mapped track or carries a different stream for it.
        AppendTrackMismatch => "TRANSCODE_JOIN_APPEND_TRACK_MISMATCH",
        /// A track's gap or overlap at a seam between two play items is past its tolerance.
        AppendSeamCheckFailed => "TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED",
        /// A video track ends further than one frame from the title's duration,
        /// or an audio track stops further short of it than the tolerance.
        AppendDurationMismatch => "TRANSCODE_JOIN_APPEND_DURATION_MISMATCH",
        /// A video or audio track has no frame in a play item, or frames
        /// missing between two it kept.
        AppendFramesMissing => "TRANSCODE_JOIN_APPEND_FRAMES_MISSING",
        /// An audio track's timestamps go backwards on the appended timeline.
        AppendNotMonotonic => "TRANSCODE_JOIN_APPEND_NOT_MONOTONIC",
        /// The progress record belongs to another plan or cannot be read as one.
        AppendRecordMismatch => "TRANSCODE_JOIN_APPEND_RECORD_MISMATCH",
        /// Reading or writing the progress record failed.
        AppendRecordIo => "TRANSCODE_JOIN_APPEND_RECORD_IO",
        /// The output is shorter than the progress record says was appended.
        AppendOutputShort => "TRANSCODE_JOIN_APPEND_OUTPUT_SHORT",
        /// The append was finished before every play item was appended.
        AppendIncomplete => "TRANSCODE_JOIN_APPEND_INCOMPLETE",
        /// A Dolby Vision base layer and enhancement layer do not pair one to
        /// one inside an item's kept window, or a layer's track is missing or
        /// changes between items.
        AppendDvLayerMismatch => "TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH",
        /// A Dolby Vision layer's NAL units, configuration or access unit
        /// cannot be merged as read.
        AppendDvLayerMalformed => "TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED",
    }
}

/// A join's reason, or the code of one this build does not know, such as a
/// newer worker's.
pub type StoredJoinReason = crate::reason_codes::StoredReason<JoinReason>;

crate::reason_union! {
    /// Why a held piece, or the source's packets near a resume point, could
    /// not be read for where to go on.
    pub enum PieceReason {
        /// The join library could not read it.
        Join(JoinReason),
        /// It gives no place to resume.
        Job(JobReason),
    }
}

/// A job's reason as its row keeps it.
pub type StoredTranscodeReason = crate::reason_codes::StoredReason<TranscodeReason>;

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in JobReason::ALL {
            let code = reason.code();
            assert!(code.starts_with("TRANSCODE_JOB_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{code}"
            );
            assert!(unique.insert(code), "{code} is listed twice");
            assert_eq!(JobReason::parse(code), Some(*reason));
        }
        assert_eq!(JobReason::parse("TRANSCODE_JOB_FROM_A_NEWER_BUILD"), None);
    }

    #[test]
    fn a_facet_turned_off_is_named_by_the_settings_own_code() {
        assert_eq!(
            FacetReason::Disabled.code(),
            crate::SettingsReason::FacetDisabled.code()
        );
    }

    #[test]
    fn a_job_reason_of_any_area_reads_back_as_itself() {
        let mut seen = BTreeSet::new();
        let areas = [
            JobReason::CODES,
            crate::transcoding::ssh_hosts::refusal::SshHostReason::CODES,
            crate::transcoding::ssh_workers::refusal::SshWorkerReason::CODES,
            crate::optical::refusal::OpticalReason::CODES,
            crate::transcoding::workers::refusal::WorkerReason::CODES,
            crate::transcode_profiles::refusal::TranscodeProfileReason::CODES,
            FacetReason::CODES,
            crate::transcoding::availability::refusal::AvailabilityReason::CODES,
        ];
        for code in areas.into_iter().flatten() {
            assert!(seen.insert(*code), "{code} belongs to two areas");
            let read = TranscodeReason::parse(code).map(TranscodeReason::code);
            assert_eq!(read, Some(*code));
        }
    }

    #[test]
    fn every_pass_end_reads_back_as_itself() {
        for end in scryer_transcode_link::messages::PassEnd::ALL {
            let code = PassEndCode::Pass(*end);
            assert_eq!(PassEndCode::parse(code.code()), Some(code));
        }
        let fault = PassEndCode::Fault(JobReason::FfmpegCrashed);
        assert_eq!(PassEndCode::parse(fault.code()), Some(fault));
        assert_eq!(PassEndCode::parse("PASS_OF_A_NEWER_BUILD"), None);
    }

    #[test]
    fn plan_waits_come_back_from_their_reasons() {
        for wait in PlanWait::ALL {
            assert_eq!(PlanWait::of(wait.reason().into()), Some(wait));
        }
        for reason in [JobReason::SourceAnalysisFailed, JobReason::SourceUnreadable] {
            assert_eq!(PlanWait::of(reason.into()), None);
        }
        for folder in SourceFolder::ALL {
            assert_eq!(SourceFolder::parse(folder.code()), Some(*folder));
        }
        assert_eq!(SourceFolder::parse("SOMETHING_NEWER"), None);
        // Released names.
        assert_eq!(
            PlanWait::ForSource.reason().code(),
            "TRANSCODE_JOB_WAITING_FOR_SOURCE"
        );
        assert_eq!(
            PlanWait::ToPlan.reason().code(),
            "TRANSCODE_JOB_WAITING_TO_PLAN"
        );
        assert_eq!(
            JobReason::SourceAnalysisFailed.code(),
            "TRANSCODE_JOB_SOURCE_ANALYSIS_FAILED"
        );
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
}
