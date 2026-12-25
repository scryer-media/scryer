use crate::mutation::subtitle::*;
use async_graphql::ID;
use scryer_application::SubtitleSearchStatus as AppSubtitleSearchStatus;

impl From<AppSubtitleSearchStatus> for SubtitleSearchStatus {
    fn from(status: AppSubtitleSearchStatus) -> Self {
        match status {
            AppSubtitleSearchStatus::Ready => Self::Ready,
            AppSubtitleSearchStatus::NoProviders => Self::NoProviders,
            AppSubtitleSearchStatus::ProviderUnavailable => Self::ProviderUnavailable,
            AppSubtitleSearchStatus::Disabled => Self::Disabled,
        }
    }
}

pub(crate) fn from_subtitle_match(
    result: scryer_application::subtitles::SubtitleMatch,
) -> SubtitleSearchResult {
    SubtitleSearchResult {
        provider: result.provider,
        provider_file_id: result.provider_file_id,
        language: result.language,
        release_info: result.release_info,
        score: result.score,
        score_percent: result.score_percent,
        hearing_impaired: result.hearing_impaired,
        forced: result.forced,
        ai_translated: result.ai_translated,
        machine_translated: result.machine_translated,
        uploader: result.uploader,
        download_count: result.download_count,
        hash_matched: result.hash_matched,
        provider_config_id: result.provider_config_id.map(ID),
    }
}
