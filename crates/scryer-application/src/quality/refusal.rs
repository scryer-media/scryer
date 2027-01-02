//! Refusals of quality and file score requests.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a quality or file score refusal can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum QualityReason {
        /// Score refresh user no longer exists.
        ScoreRefreshUserNoLongerExists => "QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS",
        /// Media file was not found.
        MediaFileNotFound => "QUALITY_MEDIA_FILE_NOT_FOUND",
        /// Media title was not found.
        MediaTitleNotFound => "QUALITY_MEDIA_TITLE_NOT_FOUND",
        /// File score evaluation failed; previous evaluation retained.
        FileScoreEvaluationFailed => "QUALITY_FILE_SCORE_EVALUATION_FAILED",
        /// File scoring inputs changed; refresh again.
        FileScoringInputsChanged => "QUALITY_FILE_SCORING_INPUTS_CHANGED",
        /// Select between 1 and 1000 files, seasons, or titles.
        SelectBetween11000FilesSeasonsTitles => "QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES",
        /// Selected file was not found.
        FileNotFound => "QUALITY_FILE_NOT_FOUND",
        /// Selected season was not found.
        SeasonNotFound => "QUALITY_SEASON_NOT_FOUND",
        /// Selected title was not found.
        TitleNotFound => "QUALITY_TITLE_NOT_FOUND",
        /// Score refresh queue is full.
        ScoreRefreshQueueFull => "QUALITY_SCORE_REFRESH_QUEUE_FULL",
        /// Score refresh belongs to another user.
        ScoreRefreshBelongsAnotherUser => "QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER",
    }
}
