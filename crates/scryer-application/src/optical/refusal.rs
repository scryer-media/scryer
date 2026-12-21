//! Stable reasons for optical import refusals.
use scryer_transcode_link::messages::PassEnd;

/// Optical imports are disabled.
pub const DISABLED: &str = "OPTICAL_DISABLED";
/// No connected worker offers this drive.
pub const DRIVE_NOT_FOUND: &str = "OPTICAL_DRIVE_NOT_FOUND";
/// Another job holds this drive.
pub const DRIVE_BUSY: &str = "OPTICAL_DRIVE_BUSY";
/// The worker cannot access the device nodes.
pub const DRIVE_PERMISSION_DENIED: &str = "OPTICAL_DRIVE_PERMISSION_DENIED";
/// The generation or fingerprint changed.
pub const DISC_CHANGED: &str = "OPTICAL_DISC_CHANGED";
/// The drive no longer contains the disc.
pub const DISC_REMOVED: &str = "OPTICAL_DISC_REMOVED";
/// The worker could not read the navigation files.
pub const DISC_UNREADABLE: &str = "OPTICAL_DISC_UNREADABLE";
/// The disc is not a supported format.
pub const DISC_FORMAT_UNSUPPORTED: &str = "OPTICAL_DISC_FORMAT_UNSUPPORTED";
/// The navigation frame exceeds a size or count limit.
pub const NAVIGATION_TOO_LARGE: &str = "OPTICAL_NAVIGATION_TOO_LARGE";
/// The requested reader is unavailable.
pub const READER_UNAVAILABLE: &str = "OPTICAL_READER_UNAVAILABLE";
/// The reader reported missing keys.
pub const READER_KEYS_MISSING: &str = "OPTICAL_READER_KEYS_MISSING";
/// The selected reader needs registration.
pub const READER_REGISTRATION_REQUIRED: &str = "OPTICAL_READER_REGISTRATION_REQUIRED";
/// The reader could not open the disc.
pub const READER_CANNOT_OPEN: &str = "OPTICAL_READER_CANNOT_OPEN";
/// The reader ended with a failure.
pub const READER_FAILED: &str = "OPTICAL_READER_FAILED";
/// The drive could not read part of the disc: a scratch, dirt or a drive
/// fault. Another reader is not tried; the read may be started again,
/// after cleaning the disc.
pub const DRIVE_READ_ERROR: &str = "OPTICAL_DRIVE_READ_ERROR";
/// The reader found that what it read does not match the disc's own
/// hashes. The read may be started again.
pub const READ_HASH_MISMATCH: &str = "OPTICAL_READ_HASH_MISMATCH";
/// The drive refused the reader the disc's volume id, and no other
/// reader was left to try. The read may be started again.
pub const READER_AUTH_REFUSED: &str = "OPTICAL_READER_AUTH_REFUSED";
/// The worker lacks scratch space for this disc.
pub const WORKER_SCRATCH_INSUFFICIENT: &str = "OPTICAL_WORKER_SCRATCH_INSUFFICIENT";
/// The core lacks scratch space for this import.
pub const SCRATCH_INSUFFICIENT: &str = "OPTICAL_SCRATCH_INSUFFICIENT";
/// The drive worker disconnected before the operation finished.
pub const WORKER_DISCONNECTED: &str = "OPTICAL_WORKER_DISCONNECTED";
/// The drive's worker stayed connected but did not finish reading the
/// navigation files in time.
pub const NAVIGATION_TIMED_OUT: &str = "OPTICAL_NAVIGATION_TIMED_OUT";
/// One or more required files are missing.
pub const READ_INCOMPLETE: &str = "OPTICAL_READ_INCOMPLETE";
/// An uploaded file failed verification.
pub const UPLOAD_VERIFICATION_FAILED: &str = "OPTICAL_UPLOAD_VERIFICATION_FAILED";
/// The selected titles no longer match the disc.
pub const SELECTION_STALE: &str = "OPTICAL_SELECTION_STALE";
/// The stored selection exceeds its size limit.
pub const SELECTION_TOO_LARGE: &str = "OPTICAL_SELECTION_TOO_LARGE";
/// The retained copy has expired.
pub const COPY_EXPIRED: &str = "OPTICAL_COPY_EXPIRED";
/// No worker can render this preview.
pub const PREVIEW_UNAVAILABLE: &str = "OPTICAL_PREVIEW_UNAVAILABLE";
/// The requested preview exceeds its bounds.
pub const PREVIEW_LIMIT: &str = "OPTICAL_PREVIEW_LIMIT";
/// A device or executable path setting exceeds its bounds or contains invalid characters.
pub const SETTING_INVALID: &str = "OPTICAL_SETTING_INVALID";
/// No open optical import has this id.
pub const IMPORT_NOT_FOUND: &str = "OPTICAL_IMPORT_NOT_FOUND";
/// The import is not inspected yet, or its read cannot start now.
pub const IMPORT_NOT_READY: &str = "OPTICAL_IMPORT_NOT_READY";
/// Scryer reads no disc on this worker: an administrator turned it off.
pub const WORKER_DISABLED: &str = "OPTICAL_WORKER_DISABLED";
/// The import completed, expired or was cancelled; it cannot be cancelled
/// or changed, and nothing more is drawn or previewed in its folder.
pub const IMPORT_ENDED: &str = "OPTICAL_IMPORT_ENDED";
/// A page cursor that no listing gave.
pub const CURSOR_INVALID: &str = "OPTICAL_CURSOR_INVALID";
/// The worker could not open the drive's tray, for a reason it did not
/// name with an optical code.
pub const EJECT_FAILED: &str = "OPTICAL_EJECT_FAILED";
/// A key file larger than Scryer keeps.
pub const KEY_FILE_TOO_LARGE: &str = "OPTICAL_KEY_FILE_TOO_LARGE";
/// A key file with no bytes.
pub const KEY_FILE_EMPTY: &str = "OPTICAL_KEY_FILE_EMPTY";
/// Scryer already keeps as many key files as it may.
pub const KEY_FILE_LIMIT: &str = "OPTICAL_KEY_FILE_LIMIT";
/// No key file has this id.
pub const KEY_FILE_NOT_FOUND: &str = "OPTICAL_KEY_FILE_NOT_FOUND";
/// A key file name that is not a plain file name.
pub const KEY_FILE_NAME_INVALID: &str = "OPTICAL_KEY_FILE_NAME_INVALID";
/// Another key file is being uploaded; try again once it has finished.
pub const KEY_FILE_UPLOAD_BUSY: &str = "OPTICAL_KEY_FILE_UPLOAD_BUSY";
/// A chosen title already runs or was placed: the selection stays as it
/// is.
pub const SELECTION_LOCKED: &str = "OPTICAL_SELECTION_LOCKED";
/// A selection names no title, a title twice, more titles or episodes than
/// one import places, or a title the disc does not have.
pub const SELECTION_INVALID: &str = "OPTICAL_SELECTION_INVALID";
/// A chosen title of a series disc names no episode.
pub const EPISODES_REQUIRED: &str = "OPTICAL_EPISODES_REQUIRED";
/// An episode is assigned to two chosen titles of the disc.
pub const EPISODE_CHOSEN_TWICE: &str = "OPTICAL_EPISODE_CHOSEN_TWICE";
/// An assigned episode is not one of the library title's.
pub const EPISODE_NOT_IN_TITLE: &str = "OPTICAL_EPISODE_NOT_IN_TITLE";
/// One chosen title's episodes are in different seasons.
pub const EPISODE_SEASONS_MIXED: &str = "OPTICAL_EPISODE_SEASONS_MIXED";
/// A chosen title plays two or more other chosen titles one after another.
pub const TITLE_PLAY_ALL: &str = "OPTICAL_TITLE_PLAY_ALL";
/// Two chosen titles play the same clips.
pub const TITLE_DUPLICATE: &str = "OPTICAL_TITLE_DUPLICATE";
/// A chosen title is one whose contents the disc reader could not
/// describe, so Scryer cannot copy it.
pub const TITLE_UNSUPPORTED: &str = "OPTICAL_TITLE_UNSUPPORTED";
/// The title, or every title, has not ended without a file: nothing to try
/// again.
pub const TITLE_NOT_RETRYABLE: &str = "OPTICAL_TITLE_NOT_RETRYABLE";
/// The library title was deleted before the disc title was placed.
pub const TITLE_DELETED: &str = "OPTICAL_TITLE_DELETED";
/// The optical import was cancelled before the disc title was placed.
pub const IMPORT_CANCELLED: &str = "OPTICAL_IMPORT_CANCELLED";
/// The quality profile copies no disc title: it has no transcode policy.
pub const NO_TRANSCODE_POLICY: &str = "OPTICAL_NO_TRANSCODE_POLICY";
/// The reader cannot read this disc: MakeMKV reads no DVD.
pub const READER_UNSUITED: &str = "OPTICAL_READER_UNSUITED";
/// The import's menu has no picture of that page, button and state.
pub const MENU_PICTURE_NOT_FOUND: &str = "OPTICAL_MENU_PICTURE_NOT_FOUND";
/// The import has no preview of that number, or it has not arrived.
pub const PREVIEW_NOT_FOUND: &str = "OPTICAL_PREVIEW_NOT_FOUND";
/// The preview was not done by its deadline.
pub const PREVIEW_TIMED_OUT: &str = "OPTICAL_PREVIEW_TIMED_OUT";
/// The menu was not drawn by its deadline.
pub const MENU_TIMED_OUT: &str = "OPTICAL_MENU_TIMED_OUT";
/// A preview file ticket Scryer does not hold, or one for another file.
pub const PREVIEW_TICKET_INVALID: &str = "OPTICAL_PREVIEW_TICKET_INVALID";
/// A preview file ticket that lapsed: ask for a new one.
pub const PREVIEW_TICKET_EXPIRED: &str = "OPTICAL_PREVIEW_TICKET_EXPIRED";

/// The fact naming the disc titles a code is about.
pub const TITLE_IDS_FACT: &str = "titleIds";
/// The fact naming the episodes a code is about.
pub const EPISODE_IDS_FACT: &str = "episodeIds";

pub const ALL: &[&str] = &[
    DISABLED,
    DRIVE_NOT_FOUND,
    DRIVE_BUSY,
    DRIVE_PERMISSION_DENIED,
    DISC_CHANGED,
    DISC_REMOVED,
    DISC_UNREADABLE,
    DISC_FORMAT_UNSUPPORTED,
    NAVIGATION_TOO_LARGE,
    READER_UNAVAILABLE,
    READER_KEYS_MISSING,
    READER_REGISTRATION_REQUIRED,
    READER_CANNOT_OPEN,
    READER_FAILED,
    WORKER_SCRATCH_INSUFFICIENT,
    SCRATCH_INSUFFICIENT,
    WORKER_DISCONNECTED,
    NAVIGATION_TIMED_OUT,
    READ_INCOMPLETE,
    UPLOAD_VERIFICATION_FAILED,
    SELECTION_STALE,
    SELECTION_TOO_LARGE,
    COPY_EXPIRED,
    PREVIEW_UNAVAILABLE,
    PREVIEW_LIMIT,
    SETTING_INVALID,
    IMPORT_NOT_FOUND,
    IMPORT_NOT_READY,
    WORKER_DISABLED,
    IMPORT_ENDED,
    CURSOR_INVALID,
    EJECT_FAILED,
    KEY_FILE_TOO_LARGE,
    KEY_FILE_EMPTY,
    KEY_FILE_LIMIT,
    KEY_FILE_NOT_FOUND,
    KEY_FILE_NAME_INVALID,
    KEY_FILE_UPLOAD_BUSY,
    SELECTION_LOCKED,
    SELECTION_INVALID,
    EPISODES_REQUIRED,
    EPISODE_CHOSEN_TWICE,
    EPISODE_NOT_IN_TITLE,
    EPISODE_SEASONS_MIXED,
    TITLE_PLAY_ALL,
    TITLE_DUPLICATE,
    TITLE_UNSUPPORTED,
    TITLE_NOT_RETRYABLE,
    NO_TRANSCODE_POLICY,
    READER_UNSUITED,
    TITLE_DELETED,
    IMPORT_CANCELLED,
    DRIVE_READ_ERROR,
    READ_HASH_MISMATCH,
    READER_AUTH_REFUSED,
    MENU_PICTURE_NOT_FOUND,
    PREVIEW_NOT_FOUND,
    PREVIEW_TIMED_OUT,
    MENU_TIMED_OUT,
    PREVIEW_TICKET_INVALID,
    PREVIEW_TICKET_EXPIRED,
];

/// A successful pass has no refusal. A transport failure alone does not
/// imply that the contents failed digest verification.
pub fn pass_reason(end: PassEnd) -> Option<&'static str> {
    Some(match end {
        PassEnd::PassDone => return None,
        PassEnd::PassDiscRemoved => DISC_REMOVED,
        PassEnd::PassDiscChanged => DISC_CHANGED,
        PassEnd::PassDiscUnreadable => DISC_UNREADABLE,
        PassEnd::PassDiscTooLarge => NAVIGATION_TOO_LARGE,
        PassEnd::PassReaderKeysMissing => READER_KEYS_MISSING,
        PassEnd::PassReaderRegistrationRequired => READER_REGISTRATION_REQUIRED,
        PassEnd::PassReaderCannotOpen => READER_CANNOT_OPEN,
        PassEnd::PassReaderUnavailable => READER_UNAVAILABLE,
        PassEnd::PassReaderFailed => READER_FAILED,
        PassEnd::PassReaderReadError => DRIVE_READ_ERROR,
        PassEnd::PassReaderHashMismatch => READ_HASH_MISMATCH,
        PassEnd::PassNotHeld => WORKER_DISCONNECTED,
        PassEnd::PassScratchLow => WORKER_SCRATCH_INSUFFICIENT,
        _ => READ_INCOMPLETE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_stable_optical_reasons() {
        let mut seen = std::collections::HashSet::new();
        for code in ALL {
            assert!(code.starts_with("OPTICAL_") && seen.insert(*code));
            assert!(
                code.bytes()
                    .all(|c| c.is_ascii_uppercase() || c == b'_' || c.is_ascii_digit())
            );
        }
        assert_eq!(pass_reason(PassEnd::PassDone), None);
        assert_eq!(pass_reason(PassEnd::PassDiscChanged), Some(DISC_CHANGED));
        assert_eq!(pass_reason(PassEnd::PassDiscRemoved), Some(DISC_REMOVED));
        assert_eq!(
            pass_reason(PassEnd::PassReaderCannotOpen),
            Some(READER_CANNOT_OPEN)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderReadError),
            Some(DRIVE_READ_ERROR)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderHashMismatch),
            Some(READ_HASH_MISMATCH)
        );
    }
}
