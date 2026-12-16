//! Reads a source again when its stored analysis predates the picture scan
//! and the plan needs it, so an older analysis that took a progressive film
//! for interlaced from its sequence header alone does not hold the job.

use crate::{AppResult, AppUseCase, MediaAnalysisOutcome, TitleMediaFile};

impl AppUseCase {
    /// Analyzes `file` again, once, and stores the result through the
    /// analysis path the library refresh uses. The file as it now stands
    /// comes back, or `None` when the read gives no valid analysis, the file
    /// changed meanwhile, or it is a disc, whose analysis the refresh owns.
    pub(super) async fn read_pictures_again(
        &self,
        file: &TitleMediaFile,
    ) -> AppResult<Option<TitleMediaFile>> {
        let library = &self.services.library;
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let MediaAnalysisOutcome::Valid(analysis) =
            library.media_analyzer.analyze_file(path).await?
        else {
            return Ok(None);
        };
        if analysis.details.disc.is_some()
            || !library
                .media_files
                .update_media_file_analysis_if_unchanged(file, *analysis)
                .await?
        {
            return Ok(None);
        }
        library.media_files.get_media_file_by_id(&file.id).await
    }
}
