// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) The Weaver authors. Part of Weaver: https://github.com/scryer-media/weaver
// Adapted for Scryer on 2026-12-03 from Weaver's
// `server/crates/weaver-server-disk/src/operations/disk/host_share.rs`: the
// path is matched as it is spelled, with no call to the disk.

//! Whether a path lies on a share whose free-space answer is known to be
//! another disk's.
//!
//! Docker Desktop on macOS shares a handful of the Mac's top folders with its
//! virtual machine and binds every mounted folder out of one of them. Under
//! its VirtioFS file sharing a free-space question about any such folder is
//! answered for the disk holding the shared top folder, which is the Mac's
//! main disk, whatever disk the folder itself lies on. Nothing inside the
//! container reads the real figure, so the share is told apart by its mount
//! record and the operator is told.
//!
//! The path is matched against the mount table as it is spelled: no `stat`,
//! no symlink resolution, no call to the share itself.

use std::path::Path;

use super::CapacityCaveat;

/// The filesystem Docker Desktop lays over a VirtioFS share to present the
/// Mac's files as the container's user. Its other file sharing kinds mount
/// under other names, and answer for the folder's own disk.
#[cfg(any(test, target_os = "linux"))]
const DOCKER_DESKTOP_VIRTIOFS: &str = "fakeowner";

/// The caveat on a capacity figure read at `path`. `None` on a platform with
/// no such share, and when the mount table cannot be read.
pub(super) fn caveat(path: &Path) -> Option<CapacityCaveat> {
    #[cfg(target_os = "linux")]
    {
        let mounts = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
        caveat_in(&mounts, path)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        None
    }
}

/// The caveat of the mount `path` lies on, from the text of
/// `/proc/self/mountinfo`: the mount with the longest mount point holding
/// the path, and the last of those, as a later mount covers an earlier one.
#[cfg(any(test, target_os = "linux"))]
fn caveat_in(mounts: &str, path: &Path) -> Option<CapacityCaveat> {
    let mut best: Option<(usize, &str)> = None;
    for line in mounts.lines() {
        // `id parent major:minor root mount-point options... - type source
        // options`.
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let (Some(point), Some(kind)) = (left.split(' ').nth(4), right.split(' ').next()) else {
            continue;
        };
        let point = unescaped(point);
        if !path.starts_with(&point) {
            continue;
        }
        if best.is_none_or(|(length, _)| point.len() >= length) {
            best = Some((point.len(), kind));
        }
    }
    let (_, kind) = best?;
    (kind == DOCKER_DESKTOP_VIRTIOFS).then_some(CapacityCaveat::DockerDesktopFileShare)
}

/// A mount point as it is on disk: the kernel writes a space, a tab, a line
/// feed and a backslash as a backslash and three octal digits.
#[cfg(any(test, target_os = "linux"))]
fn unescaped(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let octal = bytes
            .get(at + 1..at + 4)
            .filter(|_| bytes[at] == b'\\')
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        match octal {
            Some(byte) => {
                out.push(byte);
                at += 4;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    // Lossy on purpose: the field is valid UTF-8 and the kernel escapes only
    // a space, a tab, a line feed and a backslash, so every unescaped byte is
    // ASCII and nothing is replaced. Only an escape the kernel never writes,
    // a non-ASCII octal byte, could be.
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mounts of a container on Docker Desktop for Mac with VirtioFS
    /// file sharing: two folders bound from the Mac, a named volume, and the
    /// container's own root.
    const DOCKER_DESKTOP: &str = "\
1570 1211 0:153 / / rw,relatime master:400 - overlay overlay rw,lowerdir=/l,upperdir=/u,workdir=/w
1571 1570 0:156 / /proc rw,nosuid,nodev,noexec,relatime - proc proc rw
1580 1570 0:48 /Users/user/scryer /config rw,relatime - fakeowner /run/host_mark/Users rw,fakeowner
1581 1570 0:49 /Media\\040Disk/movies /movies rw,relatime - fakeowner /run/host_mark/Volumes rw,fakeowner
1582 1570 254:1 /docker/volumes/data/_data /data rw,relatime master:9 - ext4 /dev/vda1 rw,discard
1583 1570 0:49 /Media\\040Disk/My\\040Shows /media/My\\040Shows rw,relatime - fakeowner /run/host_mark/Volumes rw,fakeowner
";

    const SHARE: Option<CapacityCaveat> = Some(CapacityCaveat::DockerDesktopFileShare);

    #[test]
    fn a_folder_docker_desktop_shares_carries_the_caveat() {
        for path in ["/config", "/movies", "/movies/a/b", "/media/My Shows/a"] {
            assert_eq!(caveat_in(DOCKER_DESKTOP, Path::new(path)), SHARE, "{path}");
        }
    }

    #[test]
    fn a_volume_of_the_machine_itself_carries_none() {
        for path in ["/data", "/data/a", "/", "/var/lib", "/configured", "/media"] {
            assert_eq!(caveat_in(DOCKER_DESKTOP, Path::new(path)), None, "{path}");
        }
    }

    /// Docker Desktop's other file sharing kinds, and the shares of other
    /// runtimes, answer for the folder's own disk and are left alone.
    #[test]
    fn a_share_of_another_kind_carries_none() {
        const OTHERS: &str = "\
20 1 0:20 / / rw - overlay overlay rw
21 20 0:40 /Users/user /grpc rw,relatime - fuse.grpcfuse grpcfuse rw,user_id=0,group_id=0
22 20 0:41 / /podman rw,relatime - virtiofs a2a0ee2c717462feb1de2f5afd59de5fd2d8 rw
23 20 0:42 / /vmm rw,relatime - virtiofs host rw,ignore_atime,no_xattr
24 20 0:43 / /nas rw,relatime - nfs4 nas:/pool rw,vers=4.2
";
        for path in ["/grpc", "/podman/a", "/vmm", "/nas/movies"] {
            assert_eq!(caveat_in(OTHERS, Path::new(path)), None, "{path}");
        }
    }

    /// A mount laid over a share covers it: the last mount at a point is the
    /// one a path there lies on.
    #[test]
    fn the_last_mount_at_a_point_is_the_one_read() {
        const COVERED: &str = "\
30 1 0:20 / / rw - overlay overlay rw
31 30 0:48 /a /config rw - fakeowner /run/host_mark/Users rw
32 31 254:1 /b /config rw - ext4 /dev/vda1 rw
";
        assert_eq!(caveat_in(COVERED, Path::new("/config/db")), None);
        const UNDER: &str = "\
30 1 0:20 / / rw - overlay overlay rw
32 30 254:1 /b /config rw - ext4 /dev/vda1 rw
31 32 0:48 /a /config/media rw - fakeowner /run/host_mark/Users rw
";
        assert_eq!(caveat_in(UNDER, Path::new("/config/media/x")), SHARE);
        assert_eq!(caveat_in(UNDER, Path::new("/config/db")), None);
    }

    #[test]
    fn text_that_is_not_a_mount_record_carries_none() {
        assert_eq!(caveat_in("", Path::new("/config")), None);
        assert_eq!(
            caveat_in("garbage\n1 2 3\n - \n", Path::new("/config")),
            None
        );
    }

    #[test]
    fn a_mount_point_is_read_as_it_is_on_disk() {
        assert_eq!(unescaped("/media/My\\040Shows"), "/media/My Shows");
        assert_eq!(unescaped("/a\\134b"), "/a\\b");
        assert_eq!(unescaped("/plain"), "/plain");
        assert_eq!(unescaped("/odd\\04"), "/odd\\04");
        assert_eq!(unescaped("/odd\\9zz"), "/odd\\9zz");
    }
}
