//! Whether a worker's ffmpeg runs a job correctly, by Scryer's ffmpeg fix
//! level. A worker that falls short is passed over, and when that is the
//! only reason no worker can run the job, the job waits for one that is new
//! enough instead of running to a wrong output.

use scryer_transcode_command::ForkLevel;

use super::super::plan::{FixNeeds, PlannedEncoder};
use crate::transcoding::workers::WorkerCheckIn;

/// Whether the worker's ffmpeg, encoding with `encoder`, runs a plan with
/// these needs correctly.
///
/// A disc copy that converts LPCM to FLAC, and Dolby Vision from a
/// dual-layer source, need Scryer's build at the level that fixed each; no
/// other build has the fix. Colour only the container carries needs
/// `setparams`, and an odd-sized x265 encode needs `crop`: Scryer's builds
/// below [`ForkLevel::CROP_AND_SETPARAMS`] have neither, while other builds
/// have both (the pass itself still refuses a build that lists filters and
/// lacks one).
pub(super) fn reached_by(
    needs: FixNeeds,
    encoder: Option<PlannedEncoder>,
    check_in: &WorkerCheckIn,
) -> bool {
    let ffmpeg = &check_in.ffmpeg;
    if needs.dolby_vision_dual_layer && !ffmpeg.reaches(ForkLevel::DOLBY_VISION_SINGLE_LAYER) {
        return false;
    }
    if needs.lpcm && !ffmpeg.reaches(ForkLevel::LPCM_TO_FLAC) {
        return false;
    }
    let crops = needs.odd_size && encoder == Some(PlannedEncoder::X265);
    let relabels = needs.container_colour && encoder.is_some();
    !(crops || relabels)
        || ffmpeg.fork_level.is_none()
        || ffmpeg.reaches(ForkLevel::CROP_AND_SETPARAMS)
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    fn on(level: Option<u32>) -> WorkerCheckIn {
        let mut check_in = WorkerCheckIn::default();
        check_in.ffmpeg.fork_level = level;
        check_in
    }

    #[test]
    fn lpcm_and_dual_layer_dolby_vision_need_fix_level_four_of_scryers_build() {
        let x265 = Some(PlannedEncoder::X265);
        for needs in [
            FixNeeds {
                lpcm: true,
                ..FixNeeds::default()
            },
            FixNeeds {
                dolby_vision_dual_layer: true,
                ..FixNeeds::default()
            },
        ] {
            for (level, reached) in [
                (None, false),
                (Some(3), false),
                (Some(4), true),
                (Some(5), true),
            ] {
                assert_eq!(
                    reached_by(needs, x265, &on(level)),
                    reached,
                    "{needs:?} {level:?}"
                );
            }
        }
        for level in [None, Some(1), Some(4)] {
            assert!(
                reached_by(FixNeeds::default(), x265, &on(level)),
                "{level:?}"
            );
        }
    }

    #[test]
    fn container_colour_and_an_odd_x265_picture_skip_scryers_builds_without_the_filters() {
        let colour = FixNeeds {
            container_colour: true,
            ..FixNeeds::default()
        };
        let odd = FixNeeds {
            odd_size: true,
            ..FixNeeds::default()
        };
        for encoder in [PlannedEncoder::X265, PlannedEncoder::SvtAv1] {
            for (level, reached) in [(None, true), (Some(3), false), (Some(4), true)] {
                assert_eq!(
                    reached_by(colour, Some(encoder), &on(level)),
                    reached,
                    "{encoder:?} {level:?}"
                );
            }
        }
        // Only libx265 needs the crop; a copy of the video needs neither.
        assert!(!reached_by(odd, Some(PlannedEncoder::X265), &on(Some(3))));
        assert!(reached_by(odd, Some(PlannedEncoder::SvtAv1), &on(Some(3))));
        assert!(reached_by(colour, None, &on(Some(3))));
        assert!(reached_by(odd, Some(PlannedEncoder::X265), &on(Some(4))));
    }
}
