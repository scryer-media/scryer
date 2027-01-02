//! Why the disc reader could not describe a disc title, typed.
//!
//! mediaprobe marks such a title [`ProbeStatus::Unsupported`] and says why in
//! a warning, whose code is a string constant. [`UnsupportedTitleCause`] is
//! the one conversion from it; nothing else compares these codes. What it
//! could not follow of a DVD title's navigation is a
//! [`DvdNavigationWarning`](crate::DvdNavigationWarning) instead.

use mediaprobe::{DiscTitle, ProbeStatus, warning};

/// Why the disc reader could not describe what a disc title plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnsupportedTitleCause {
    /// A part of the title holds on a still, or until something is chosen.
    HoldsOnStill,
    /// The disc lists other tracks for one of the title's clips than for
    /// another.
    ClipTracksDiffer,
    /// The disc's own description of one of the title's clips could not be
    /// used. mediaprobe gives one code for a description it does not
    /// recognise, a damaged one and one it could not read.
    ClipDescriptionUnusable,
    /// The streams found in the title's clips differ in format.
    ClipFormatsDiffer,
    /// One of the title's clips could not itself be described.
    ClipUnsupported,
    /// None that this version knows.
    Unknown,
}

impl UnsupportedTitleCause {
    /// Every cause mediaprobe reports with a code.
    const REPORTED: [(Self, &'static str); 5] = [
        (Self::HoldsOnStill, warning::BLURAY_STILL),
        (Self::ClipTracksDiffer, warning::CLIP_DECLARATION_CHANGE),
        (Self::ClipDescriptionUnusable, warning::DISC_INSPECTION),
        (Self::ClipFormatsDiffer, warning::SEGMENT_FORMAT_CHANGE),
        (Self::ClipUnsupported, warning::CLIP_ANALYSIS_INCOMPLETE),
    ];

    /// The cause `code` names; `None` for a warning that does not make a
    /// title unsupported, and for a code this version does not know.
    fn from_code(code: &str) -> Option<Self> {
        Self::REPORTED
            .into_iter()
            .find_map(|(cause, known)| (known == code).then_some(cause))
    }

    /// Why `title` is unsupported, each cause once, in the order reported:
    /// [`Self::Unknown`] alone when no warning names one, and nothing for a
    /// title that is not unsupported.
    pub fn of(title: &DiscTitle) -> Vec<Self> {
        if title.report.status != ProbeStatus::Unsupported {
            return Vec::new();
        }
        let mut causes = Vec::new();
        for found in &title.report.warnings {
            if let Some(cause) = Self::from_code(&found.code)
                && !causes.contains(&cause)
            {
                causes.push(cause);
            }
        }
        if causes.is_empty() {
            causes.push(Self::Unknown);
        }
        causes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mediaprobe::ProbeWarning;

    /// The disc reader's other codes: each may stand beside a cause, and
    /// none makes a title unsupported.
    const NOT_A_CAUSE: [&str; 10] = [
        warning::DISC_SELECTION_REVIEW,
        warning::DISC_EPISODE_MAPPING_REVIEW,
        warning::DISC_TITLE_NOT_SAMPLED,
        warning::DISC_HDR_SIGNALING_CONFLICT,
        warning::MISSING_CLIP_INFORMATION,
        warning::MISSING_CLIP,
        warning::CLIP_PROBE_FAILED,
        warning::CLIP_BUDGET,
        warning::CLIP_ENRICHMENT_BUDGET,
        warning::BLURAY_SUBPATHS,
    ];

    fn title(status: ProbeStatus, codes: &[&str]) -> DiscTitle {
        let mut title = DiscTitle::default();
        title.report.status = status;
        title.report.warnings = codes
            .iter()
            .map(|code| ProbeWarning {
                code: (*code).into(),
                ..Default::default()
            })
            .collect();
        title
    }

    /// mediaprobe's codes are string constants, so no `match` can be
    /// exhaustive over them. A disc code it adds fails here until it is
    /// given a cause or listed as none.
    #[test]
    fn every_disc_code_of_the_disc_reader_is_a_cause_or_known_to_be_none() {
        let prefixes = ["disc_", "clip_", "missing_clip", "segment_", "bluray_"];
        let codes: Vec<&str> = warning::ALL
            .iter()
            .copied()
            .filter(|code| prefixes.iter().any(|prefix| code.starts_with(prefix)))
            .collect();
        assert_eq!(
            codes.len(),
            UnsupportedTitleCause::REPORTED.len() + NOT_A_CAUSE.len()
        );
        for code in codes {
            assert_ne!(
                UnsupportedTitleCause::from_code(code).is_some(),
                NOT_A_CAUSE.contains(&code),
                "{code}"
            );
        }
    }

    #[test]
    fn an_unsupported_title_names_each_cause_once_in_order() {
        let of =
            |codes: &[&str]| UnsupportedTitleCause::of(&title(ProbeStatus::Unsupported, codes));
        for (cause, code) in UnsupportedTitleCause::REPORTED {
            assert_eq!(of(&[warning::BLURAY_SUBPATHS, code]), [cause], "{code}");
        }
        assert_eq!(
            of(&[
                warning::CLIP_DECLARATION_CHANGE,
                warning::BLURAY_STILL,
                warning::CLIP_DECLARATION_CHANGE,
            ]),
            [
                UnsupportedTitleCause::ClipTracksDiffer,
                UnsupportedTitleCause::HoldsOnStill,
            ]
        );
    }

    #[test]
    fn a_title_unsupported_for_nothing_known_says_so() {
        for codes in [&[][..], &["clip_something_later"], &NOT_A_CAUSE] {
            assert_eq!(
                UnsupportedTitleCause::of(&title(ProbeStatus::Unsupported, codes)),
                [UnsupportedTitleCause::Unknown]
            );
        }
        let readable = title(ProbeStatus::Incomplete, &[warning::DISC_INSPECTION]);
        assert!(UnsupportedTitleCause::of(&readable).is_empty());
    }
}
