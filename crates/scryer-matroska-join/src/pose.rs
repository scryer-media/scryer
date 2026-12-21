//! The display turn of the joined video track.
//!
//! A pass keeps the stored picture (`-noautorotate`) and ffmpeg 9.0 and
//! later carry the source's display matrix to the segments as a Matroska
//! Projection; 8.1 drops it from an encoded stream. The job states the
//! planned turn, so the joined track carries it either way: a segment
//! entry with the same pose is kept byte for byte, one with none gets the
//! Projection FFmpeg's muxer would have written, and one with another pose
//! fails the join.
//!
//! The layout follows `mkv_write_video_projection` in FFmpeg's
//! `libavformat/matroskaenc.c`, which for a display matrix calls
//! `mkv_handle_rotation`: no ProjectionType (rectangular is the default),
//! no ProjectionPoseYaw unless the matrix flips, and ProjectionPoseRoll as
//! an 8-byte float of `atan2(m[3], m[4])` in degrees, counter-clockwise and
//! in (-180, 180]. Projection is the last child of Video.

use crate::ebml::{self, id};

/// Degrees within which two turns are the same (FFmpeg derives the roll
/// from a 16.16 fixed-point matrix).
const SAME_TURN_DEGREES: f64 = 0.01;

/// `turn` as FFmpeg writes it: in (-180, 180].
pub(crate) fn roll_of(turn: f64) -> f64 {
    let r = turn.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// Whether two turns are the same, modulo 360.
pub fn same_turn(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d) <= SAME_TURN_DEGREES
}

/// What a video entry's Projection states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pose {
    /// No Projection, or one that states nothing.
    None,
    /// A rectangular projection turned by this roll.
    Roll(f64),
    /// A flip, a spherical projection, or anything else.
    Other,
}

/// The pose a Video element's payload states.
pub(crate) fn pose_of(video: &[u8]) -> Result<Pose, ()> {
    let Some(p) = ebml::child(video, id::PROJECTION)? else {
        return Ok(Pose::None);
    };
    let (mut kind, mut yaw, mut pitch, mut roll, mut private) = (0, 0.0, 0.0, 0.0, false);
    for c in ebml::children(p) {
        let (cid, data) = c?;
        match cid {
            id::PROJECTION_TYPE => kind = ebml::parse_uint(data).ok_or(())?,
            id::PROJECTION_PRIVATE => private = true,
            id::PROJECTION_POSE_YAW => yaw = ebml::parse_float(data).ok_or(())?,
            id::PROJECTION_POSE_PITCH => pitch = ebml::parse_float(data).ok_or(())?,
            id::PROJECTION_POSE_ROLL => roll = ebml::parse_float(data).ok_or(())?,
            _ => {}
        }
    }
    Ok(match (kind, private, yaw, pitch, roll) {
        (0, false, 0.0, 0.0, 0.0) => Pose::None,
        (0, false, 0.0, 0.0, r) if r.is_finite() => Pose::Roll(r),
        _ => Pose::Other,
    })
}

/// The Video payload with the Projection FFmpeg writes for `turn`
/// appended. Only for a payload whose pose is [`Pose::None`]; an empty
/// Projection already there is replaced.
pub(crate) fn with_turn(video: &[u8], turn: f64) -> Vec<u8> {
    let mut out = Vec::with_capacity(video.len() + 14);
    for (cid, data) in ebml::children(video).flatten() {
        if cid != id::PROJECTION {
            ebml::put_elem(&mut out, cid, data);
        }
    }
    let mut p = vec![];
    ebml::put_float(&mut p, id::PROJECTION_POSE_ROLL, roll_of(turn));
    ebml::put_elem(&mut out, id::PROJECTION, &p);
    out
}

/// The video entry's children with the planned turn: kept as they are
/// when the entry states the same turn, given FFmpeg's Projection when it
/// states none, and `None` when it states another pose.
pub(crate) fn turned_children(
    children: &[(u32, Vec<u8>)],
    turn: f64,
) -> Option<Vec<(u32, Vec<u8>)>> {
    let Some(at) = children.iter().position(|(cid, _)| *cid == id::VIDEO) else {
        let mut out = children.to_vec();
        out.push((id::VIDEO, with_turn(&[], turn)));
        return Some(out);
    };
    match pose_of(&children[at].1).ok()? {
        Pose::Roll(r) if same_turn(turn, r) => Some(children.to_vec()),
        Pose::None => {
            let mut out = children.to_vec();
            out[at].1 = with_turn(&children[at].1, turn);
            Some(out)
        }
        _ => None,
    }
}

/// The children with any Projection taken out of Video: what two segments
/// of one encode share whatever pose each ffmpeg wrote.
pub(crate) fn without_pose(children: &[(u32, Vec<u8>)]) -> Vec<(u32, Vec<u8>)> {
    children
        .iter()
        .map(|(cid, p)| {
            if *cid != id::VIDEO {
                return (*cid, p.clone());
            }
            let mut out = vec![];
            for (c, d) in ebml::children(p).flatten() {
                if c != id::PROJECTION {
                    ebml::put_elem(&mut out, c, d);
                }
            }
            (*cid, out)
        })
        .collect()
}

/// The plain turn a track entry's Video states, if any.
pub(crate) fn turn_of(children: &[(u32, Vec<u8>)]) -> Option<f64> {
    let (_, video) = children.iter().find(|(cid, _)| *cid == id::VIDEO)?;
    match pose_of(video).ok()? {
        Pose::Roll(r) => Some(r),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn video(extra: &[u8]) -> Vec<u8> {
        let mut v = vec![];
        ebml::put_uint(&mut v, id::PIXEL_WIDTH, 96);
        ebml::put_uint(&mut v, id::PIXEL_HEIGHT, 48);
        v.extend_from_slice(extra);
        v
    }

    /// The Projection FFmpeg's muxer writes for `-display_rotation 90`,
    /// as read from a file it wrote.
    const FFMPEG_90: [u8; 14] = [
        0x76, 0x70, 0x8B, 0x76, 0x75, 0x88, 0x40, 0x56, 0x80, 0, 0, 0, 0, 0,
    ];

    #[test]
    fn the_projection_written_is_the_one_ffmpeg_writes() {
        assert_eq!(with_turn(&video(&[]), 90.0), video(&FFMPEG_90));
        // 270 and -90 are one turn; FFmpeg writes it as -90 and a half turn
        // as +180.
        for (turn, roll) in [
            (270.0, -90.0),
            (-90.0, -90.0),
            (180.0, 180.0),
            (-180.0, 180.0),
            (450.0, 90.0),
        ] {
            let mut p = vec![];
            ebml::put_float(&mut p, id::PROJECTION_POSE_ROLL, roll);
            let mut projection = vec![];
            ebml::put_elem(&mut projection, id::PROJECTION, &p);
            assert_eq!(with_turn(&video(&[]), turn), video(&projection), "{turn}");
        }
    }

    #[test]
    fn a_pose_reads_as_a_turn_only_when_it_is_a_plain_rectangular_roll() {
        assert_eq!(pose_of(&video(&[])), Ok(Pose::None));
        assert_eq!(pose_of(&video(&FFMPEG_90)), Ok(Pose::Roll(90.0)));
        let projection = |children: &[(u32, f64)], kind: Option<u64>| {
            let mut p = vec![];
            if let Some(kind) = kind {
                ebml::put_uint(&mut p, id::PROJECTION_TYPE, kind);
            }
            for (cid, v) in children {
                ebml::put_float(&mut p, *cid, *v);
            }
            let mut out = vec![];
            ebml::put_elem(&mut out, id::PROJECTION, &p);
            video(&out)
        };
        assert_eq!(pose_of(&projection(&[], None)), Ok(Pose::None));
        assert_eq!(
            pose_of(&projection(&[(id::PROJECTION_POSE_ROLL, -90.0)], Some(0))),
            Ok(Pose::Roll(-90.0))
        );
        // A horizontal flip (FFmpeg's yaw 180), a pitch and a spherical
        // projection are not a turn.
        assert_eq!(
            pose_of(&projection(
                &[
                    (id::PROJECTION_POSE_YAW, 180.0),
                    (id::PROJECTION_POSE_ROLL, 90.0)
                ],
                None
            )),
            Ok(Pose::Other)
        );
        assert_eq!(
            pose_of(&projection(&[(id::PROJECTION_POSE_PITCH, 10.0)], None)),
            Ok(Pose::Other)
        );
        assert_eq!(
            pose_of(&projection(&[(id::PROJECTION_POSE_ROLL, 90.0)], Some(1))),
            Ok(Pose::Other)
        );
    }

    #[test]
    fn turns_are_the_same_modulo_a_full_turn() {
        assert!(same_turn(180.0, -180.0));
        assert!(same_turn(270.0, -90.0));
        assert!(same_turn(90.0, 90.004));
        assert!(same_turn(-179.999, 180.0));
        assert!(!same_turn(90.0, -90.0));
        assert!(!same_turn(0.0, 90.0));
    }

    #[test]
    fn an_entry_keeps_the_same_turn_gains_a_missing_one_and_refuses_another() {
        let entry = |v: Vec<u8>| vec![(id::CODEC_ID, b"V_MPEGH/ISO/HEVC".to_vec()), (id::VIDEO, v)];
        let posed = entry(video(&FFMPEG_90));
        assert_eq!(turned_children(&posed, 90.0), Some(posed.clone()));
        assert_eq!(turned_children(&posed, -270.0), Some(posed.clone()));
        assert_eq!(
            turned_children(&entry(video(&[])), 90.0),
            Some(posed.clone())
        );
        assert_eq!(turned_children(&posed, -90.0), None);
        assert_eq!(turn_of(&posed), Some(90.0));
        assert_eq!(turn_of(&entry(video(&[]))), None);
        assert_eq!(without_pose(&posed), entry(video(&[])));
    }
}
