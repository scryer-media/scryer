use super::super::pass_spec::tests::pass;
use super::super::plan::{PlannedEncoder, PlannedSourceFormat, PlannedTrack, TranscodePass};
use super::*;

/// A pass with two copied tracks and an Opus track.
fn copy_copy_opus() -> TranscodePass {
    let mut pass = pass(PlannedEncoder::SvtAv1);
    pass.source_format = PlannedSourceFormat::Matroska;
    pass.tracks = vec![
        PlannedTrack::copy(1),
        PlannedTrack::copy(2),
        PlannedTrack::Opus {
            stream: 3,
            channels: 2,
            bits_per_second: 128_000,
            added: false,
            default: None,
        },
    ];
    pass
}

fn cut(run: u32, ends: Vec<Option<TrackMark>>, first_ts: i64) -> CutSide {
    CutSide {
        run,
        starts: vec![None; ends.len()],
        ends,
        first_ts: Some(first_ts),
    }
}

fn video(segments: u32, first_ts: i64, last_ts: i64) -> Option<HeldVideo> {
    Some(HeldVideo {
        segments,
        first_ts,
        last_ts,
    })
}

#[test]
fn nothing_held_starts_from_the_start() {
    let point = resume_point(&copy_copy_opus(), None, &[]);
    assert_eq!(point.resume, None);
    assert_eq!(point.starts, vec![None; 3]);
}

#[test]
fn a_track_that_starts_over_reads_the_source_from_its_start() {
    let pass = copy_copy_opus();
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 300_000 }),
            Some(TrackMark::From { ts: 290_000 }),
            Some(TrackMark::KeyAt { ts: 300_000 }),
        ],
        0,
    )];
    let point = resume_point(&pass, video(2, 0, 300_299), &cuts);
    assert_eq!(
        point.starts,
        vec![
            Some(TrackMark::KeyAt { ts: 300_000 }),
            Some(TrackMark::From { ts: 290_000 }),
            None
        ],
        "the Opus track is made again from its start"
    );
    let resume = point.resume.expect("held pieces make a resume");
    assert_eq!(resume.seek_cs, 0);
    assert_eq!(resume.first_segment, 2);
    assert_eq!(resume.trim_us, Some(300_299 * 1_000 + 501));
}

#[test]
fn the_seek_lands_before_the_earliest_place_counted_from_the_source_start() {
    let mut pass = copy_copy_opus();
    pass.tracks.pop();
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 302_000 }),
            Some(TrackMark::From { ts: 296_500 }),
        ],
        1_000,
    )];
    let point = resume_point(&pass, video(2, 1_042, 301_383), &cuts);
    let resume = point.resume.expect("resume");
    // The earliest is the sparse track at 296.5 s; less 1 s, less the
    // source's start at 1 s.
    assert_eq!(resume.seek_cs, 29_450);
    assert_eq!(resume.first_segment, 2);
}

#[test]
fn an_mpegts_source_seeks_further_back() {
    let mut pass = copy_copy_opus();
    pass.tracks.pop();
    pass.source_format = PlannedSourceFormat::Mpegts;
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 302_000 }),
            Some(TrackMark::KeyAt { ts: 301_000 }),
        ],
        0,
    )];
    let point = resume_point(&pass, video(2, 0, 400_000), &cuts);
    assert_eq!(point.resume.expect("resume").seek_cs, 29_600);
}

#[test]
fn a_later_cut_side_moves_only_the_tracks_it_holds() {
    let mut pass = copy_copy_opus();
    pass.tracks.pop();
    let cuts = [
        cut(
            1,
            vec![
                Some(TrackMark::KeyAt { ts: 150_000 }),
                Some(TrackMark::From { ts: 140_000 }),
            ],
            0,
        ),
        cut(
            2,
            vec![Some(TrackMark::KeyAt { ts: 300_000 }), None],
            149_000,
        ),
    ];
    let point = resume_point(&pass, video(2, 0, 300_100), &cuts);
    assert_eq!(
        point.starts,
        vec![
            Some(TrackMark::KeyAt { ts: 300_000 }),
            Some(TrackMark::From { ts: 140_000 })
        ]
    );
    assert_eq!(point.resume.expect("resume").seek_cs, 13_900);
}

#[test]
fn an_encoded_video_with_no_segment_held_reads_from_the_start() {
    let mut pass = copy_copy_opus();
    pass.tracks.pop();
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 100_000 }),
            Some(TrackMark::KeyAt { ts: 100_000 }),
        ],
        0,
    )];
    let point = resume_point(&pass, None, &cuts);
    let resume = point.resume.expect("the side tracks still go on");
    assert_eq!(resume.seek_cs, 0);
    assert_eq!(resume.first_segment, 0);
    assert_eq!(resume.trim_us, None);
}

#[test]
fn a_pass_without_video_seeks_by_its_copied_tracks_alone() {
    let mut pass = copy_copy_opus();
    pass.tracks.pop();
    pass.video = None;
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 100_000 }),
            Some(TrackMark::KeyAt { ts: 90_000 }),
        ],
        0,
    )];
    let resume = resume_point(&pass, None, &cuts).resume.expect("resume");
    assert_eq!(resume.seek_cs, 8_900);
    assert_eq!(resume.first_segment, 0);
    assert_eq!(resume.trim_us, None);
}
