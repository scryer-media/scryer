//! Stored versions: one nonzero file number on one device is the only
//! "same file", and nothing they hold ever says two files or changed
//! content, outside the grouping of a hardlinked file's names. Every
//! spelling rows hold still reads.

use crate::{Sameness, StoredVersion};

use Sameness::{CannotTell, Same};

const FILE: &str = "64769:1234:5000:1700000000:120:1700000000:120";

/// (left, right, same file, same content)
const CASES: &[(&str, &str, Sameness, Sameness)] = &[
    // One file, read again.
    (FILE, FILE, Same, Same),
    // Its change time moved: a link elsewhere was removed.
    (
        FILE,
        "64769:1234:5000:1700000000:120:1700000999:5",
        Same,
        Same,
    ),
    // Its modification time or length moved under the same numbers: still
    // the file, and its content is the content check's to say.
    (
        FILE,
        "64769:1234:5000:1700000500:0:1700000500:0",
        Same,
        CannotTell,
    ),
    (
        FILE,
        "64769:1234:5001:1700000000:120:1700000000:120",
        Same,
        CannotTell,
    ),
    // Another number or another device never says another file.
    (
        FILE,
        "64769:9876:5000:1700000000:120:1700000000:120",
        CannotTell,
        CannotTell,
    ),
    (
        FILE,
        "64770:1234:5000:1700000000:120:1700000000:120",
        CannotTell,
        CannotTell,
    ),
    // A filesystem that numbers every file zero says nothing.
    (
        "64771:0:5000:1700000000:120:1700000000:120",
        "64771:0:5000:1700000000:120:1700000000:120",
        CannotTell,
        CannotTell,
    ),
    (
        FILE,
        "64769:0:5000:1700000000:120:1700000000:120",
        CannotTell,
        CannotTell,
    ),
    ("0:0", "0:0", CannotTell, CannotTell),
    // One symlink text is one link; another target says nothing.
    (
        "symlink:/srv/fixture-media/Fixture Show/a.mkv:Ok(SystemTime { tv_sec: 1, tv_nsec: 2 })",
        "symlink:/srv/fixture-media/Fixture Show/a.mkv:Ok(SystemTime { tv_sec: 1, tv_nsec: 2 })",
        Same,
        Same,
    ),
    (
        "symlink:/srv/fixture-media/Fixture Show/a.mkv:Ok(SystemTime { tv_sec: 1, tv_nsec: 2 })",
        "symlink:/srv/fixture-media/Fixture Show/b.mkv:Ok(SystemTime { tv_sec: 1, tv_nsec: 2 })",
        CannotTell,
        CannotTell,
    ),
    // A symlink whose target reads like a number is no file number.
    (
        "symlink:0:Ok(SystemTime { tv_sec: 1, tv_nsec: 2 })",
        "0:0",
        CannotTell,
        CannotTell,
    ),
    // The other platforms' spelling holds no file number.
    (
        "5000:windows_last_write_100ns_v1:133000000000000000",
        "5000:windows_last_write_100ns_v1:133000000000000000",
        CannotTell,
        CannotTell,
    ),
    (
        "5000:windows_last_write_100ns_v1:133000000000000000",
        "5000:windows_last_write_100ns_v1:133000000000000001",
        CannotTell,
        CannotTell,
    ),
    // Short and garbled text reads, and says nothing.
    ("", "", CannotTell, CannotTell),
    ("64769", "64769", CannotTell, CannotTell),
    ("64769:", "64769:", CannotTell, CannotTell),
    ("64769:1234", "64769:1234", Same, Same),
    (":::::", ":::::", CannotTell, CannotTell),
    ("not a version", "not a version", CannotTell, CannotTell),
    ("+1:+2", "+1:+2", CannotTell, CannotTell),
];

#[test]
fn stored_versions_say_the_same_file_only_by_a_nonzero_number() {
    for (left, right, file, content) in CASES {
        for (one, other) in [(left, right), (right, left)] {
            let (one, other) = (StoredVersion::new(one), StoredVersion::new(other));
            assert_eq!(one.same_file(other), *file, "{left:?} {right:?}");
            assert_eq!(one.same_content(other), *content, "{left:?} {right:?}");
        }
    }
}

#[test]
fn a_stored_version_keys_its_file_by_device_and_number() {
    for (text, key) in [
        (FILE, Some("64769:1234")),
        (
            "64771:0:5000:1700000000:120:1700000000:120",
            Some("64771:0"),
        ),
        (
            "5000:windows_last_write_100ns_v1:1",
            Some("5000:windows_last_write_100ns_v1"),
        ),
        ("0:0", Some("0:0")),
        ("64769:", Some("64769:")),
        ("symlink:/srv/fixture-media/Fixture Show/a.mkv:1", None),
        ("64769", None),
        ("", None),
    ] {
        assert_eq!(
            StoredVersion::new(text).file_key().as_deref(),
            key,
            "{text:?}"
        );
    }
}

/// A version read now against a recorded one: the same numbers at the same
/// length and time are unchanged, the same numbers with either moved were
/// written since, and numbers that moved or are missing say nothing. For a
/// link group, another nonzero number on the same device is another file;
/// a zero number or none says nothing.
#[test]
fn a_version_since_its_record_and_its_link_group() {
    use crate::{Sameness, Since, StoredVersion};
    let v = StoredVersion::new;
    let recorded = "1:42:10:5:0:5:0";
    let cases = [
        ("1:42:10:5:0:9:9", Since::Unchanged, Sameness::Same),
        ("1:42:11:5:0:5:0", Since::Written, Sameness::Same),
        ("1:42:10:6:0:5:0", Since::Written, Sameness::Same),
        ("1:43:10:5:0:5:0", Since::Unsaid, Sameness::Different),
        ("2:42:10:5:0:5:0", Since::Unsaid, Sameness::Different),
        ("1:0:10:5:0:5:0", Since::Unsaid, Sameness::CannotTell),
        ("10:mtime:5", Since::Unsaid, Sameness::CannotTell),
    ];
    for (now, since, group) in cases {
        assert_eq!(v(now).since(v(recorded)), since, "{now}");
        assert_eq!(v(now).link_group(v(recorded)), group, "{now}");
    }
    let link = "symlink:/store/a.mkv:5";
    let group =
        |left: &str, right: &str| StoredVersion::new(left).link_group(StoredVersion::new(right));
    assert_eq!(group(link, link), Sameness::Same);
    assert_eq!(group(link, "symlink:/store/b.mkv:5"), Sameness::Different);
    assert_eq!(group(link, recorded), Sameness::Different);
    assert_eq!(group(recorded, link), Sameness::Different);
    assert_eq!(group(link, "1:0:10:5:0:5:0"), Sameness::CannotTell);
    assert_eq!(
        group("1:0:10:5:0:5:0", "1:0:10:5:0:5:0"),
        Sameness::CannotTell
    );
}
