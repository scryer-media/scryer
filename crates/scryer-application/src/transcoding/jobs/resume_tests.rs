use super::super::pass_spec::tests::pass;
use super::super::plan::{
    PassOpus, PlannedEncoder, PlannedSourceFormat, PlannedTrack, TranscodePass,
};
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

/// A pass that repeats film's rate reads from far enough before its trim for
/// the worker, counted from the picture's first frame: the usual margin
/// does, and a picture that starts late moves the seek earlier.
#[test]
fn a_film_rate_pass_seeks_far_enough_before_its_trim() {
    use super::super::plan::{FieldTreatment, FoundFields, PlannedFields};
    use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
    for (first_frame_us, seek_cs) in [(0, 30_038), (1_500_000, 29_986)] {
        let mut pass = copy_copy_opus();
        pass.tracks.clear();
        pass.opus.clear();
        pass.video.as_mut().expect("encoded").fields = Some(PlannedFields {
            found: Some(FoundFields {
                class: FieldsOutcome::SoftTelecine,
                treatment: FieldTreatment::FilmRate { first_frame_us },
                film_rate: Some(FilmRateOutcome::Applied),
            }),
            ..PlannedFields::sampled(1_331_500_000)
        });
        let point = resume_point(&pass, video(2, 0, 301_383), &[]);
        let resume = point.resume.expect("resume");
        assert_eq!(resume.seek_cs, seek_cs);
        assert!(
            resume.trim_us.expect("trimmed")
                >= first_frame_us
                    + u64::from(resume.seek_cs) * 10_000
                    + scryer_transcode_command::FILM_RATE_REACH_US
        );
    }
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

/// The pass with its Opus track on a 44.1 kHz grid whose first sample is
/// half a second into the source.
fn with_grid(mut pass: TranscodePass) -> TranscodePass {
    pass.opus.insert(
        2,
        PassOpus {
            grid: OpusGrid {
                sample_rate: 44_100,
                spacing: 1_152,
                key_offset: 0,
                frame: 1_152,
                first_sample: 22_050,
            },
            trim_samples: None,
            preroll_packets: 0,
        },
    );
    pass
}

#[test]
fn a_measured_opus_track_restarts_a_second_before_where_its_kept_part_ends() {
    let pass = with_grid(copy_copy_opus());
    // Packet 15 000 of the track starts at 22 050 + 15 000 * 882 samples:
    // 300.5 s.
    let cuts = [cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 300_000 }),
            Some(TrackMark::From { ts: 299_900 }),
            Some(TrackMark::KeyAt { ts: 300_500 }),
        ],
        0,
    )];
    let point = resume_point(&pass, video(2, 0, 300_299), &cuts);
    assert_eq!(point.starts[2], Some(TrackMark::KeyAt { ts: 300_500 }));
    let opus = point.opus[&2];
    assert_eq!(opus.trim_samples, Some(22_050 + 14_950 * 882));
    assert_eq!(opus.preroll_packets, 50);
    // The restart is at 299.5 s, the earliest place a track needs.
    assert_eq!(point.resume.expect("resumes").seek_cs, 29_850);
}

#[test]
fn a_measured_opus_track_with_nothing_kept_starts_from_its_first_sample() {
    let pass = with_grid(copy_copy_opus());
    let cuts = [cut(
        1,
        vec![Some(TrackMark::KeyAt { ts: 300_000 }), None, None],
        0,
    )];
    let point = resume_point(&pass, video(2, 0, 300_299), &cuts);
    assert_eq!(point.starts[2], None);
    assert_eq!(point.opus[&2].trim_samples, None);
    assert_eq!(point.opus[&2].preroll_packets, 0);
    assert_eq!(point.resume.expect("resumes").seek_cs, 0);
}

#[test]
fn a_first_run_is_given_the_grid_alone() {
    let pass = with_grid(copy_copy_opus());
    let point = resume_point(&pass, None, &[]);
    assert_eq!(point.resume, None);
    assert_eq!(point.opus[&2].grid, pass.opus[&2].grid);
    assert_eq!(point.opus[&2].trim_samples, None);
}

/// Answers each phase asked with the next answer given, and keeps the asks.
struct Phases {
    answers: std::sync::Mutex<Vec<Result<i64, PhaseMiss>>>,
    asked: std::sync::Mutex<Vec<PhaseAsk>>,
}

impl Phases {
    fn new(mut answers: Vec<Result<i64, PhaseMiss>>) -> Self {
        answers.reverse();
        Self {
            answers: std::sync::Mutex::new(answers),
            asked: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn asked(&self) -> Vec<PhaseAsk> {
        self.asked.lock().unwrap().clone()
    }
}

#[async_trait]
impl PhaseReader for Phases {
    async fn phase(&self, _source: PathBuf, _stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        self.asked.lock().unwrap().push(ask);
        self.answers.lock().unwrap().pop().expect("an answer")
    }
}

fn opus_cuts() -> Vec<CutSide> {
    vec![cut(
        1,
        vec![
            Some(TrackMark::KeyAt { ts: 300_000 }),
            Some(TrackMark::From { ts: 299_900 }),
            Some(TrackMark::KeyAt { ts: 300_500 }),
        ],
        0,
    )]
}

#[tokio::test]
async fn a_resumed_opus_decoder_takes_the_phase_read_near_the_seek() {
    let mut pass = with_grid(copy_copy_opus());
    let mut cuts = opus_cuts();
    let phases = Phases::new(vec![Ok(700)]);
    let (point, over) = place_opus_tracks(
        &phases,
        "/src.mkv",
        &mut pass,
        video(2, 0, 300_299),
        &mut cuts,
    )
    .await;
    assert!(over.is_empty());
    assert_eq!(point.opus[&2].grid.key_offset, 700);
    assert_eq!(point.resume.expect("resumes").seek_cs, 29_850);
    let asked = phases.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].seek_ms, 298_500);
    assert_eq!(asked[0].seam_ms, 300_500);
}

#[tokio::test]
async fn a_break_where_the_decoder_may_start_moves_the_seek_earlier() {
    let mut pass = with_grid(copy_copy_opus());
    let mut cuts = opus_cuts();
    let phases = Phases::new(vec![Err(PhaseMiss::SeekBefore(298_000)), Ok(300)]);
    let (point, over) = place_opus_tracks(
        &phases,
        "/src.mkv",
        &mut pass,
        video(2, 0, 300_299),
        &mut cuts,
    )
    .await;
    assert!(over.is_empty());
    assert_eq!(point.resume.expect("resumes").seek_cs, 29_799);
    assert_eq!(point.opus[&2].grid.key_offset, 300);
    assert_eq!(point.opus[&2].trim_samples, Some(22_050 + 14_950 * 882));
    assert_eq!(phases.asked()[1].seek_ms, 297_990);
}

#[tokio::test]
async fn an_opus_track_with_no_one_phase_starts_over_and_the_rest_resume() {
    let mut pass = with_grid(copy_copy_opus());
    let mut cuts = opus_cuts();
    let failure = PieceReadFailure {
        code: Some(super::super::refusal::JobReason::ResumeOpusNoCues.into()),
        detail: "no cues".to_string(),
    };
    let phases = Phases::new(vec![Err(PhaseMiss::StartOver(failure))]);
    let (point, over) = place_opus_tracks(
        &phases,
        "/src.mkv",
        &mut pass,
        video(2, 0, 300_299),
        &mut cuts,
    )
    .await;
    assert_eq!(over.len(), 1);
    assert_eq!(over[0].0, 2);
    assert!(!pass.opus.contains_key(&2));
    assert_eq!(cuts[0].ends[2], None);
    assert_eq!(point.starts[2], None);
    // A track made from the start reads the source from there.
    assert_eq!(point.resume.expect("resumes").seek_cs, 0);
    assert_eq!(phases.asked().len(), 1);
}

#[tokio::test]
async fn a_seek_moved_back_past_its_reach_starts_the_track_over() {
    let mut pass = with_grid(copy_copy_opus());
    let mut cuts = opus_cuts();
    let phases = Phases::new(vec![
        Err(PhaseMiss::SeekBefore(280_000)),
        Err(PhaseMiss::SeekBefore(260_000)),
    ]);
    let (point, over) = place_opus_tracks(
        &phases,
        "/src.mkv",
        &mut pass,
        video(2, 0, 300_299),
        &mut cuts,
    )
    .await;
    assert_eq!(over.len(), 1);
    assert_eq!(
        over[0].1.code.as_ref().map(|reason| reason.code()),
        Some(super::super::refusal::JobReason::ResumeOpusPhaseBreak.code())
    );
    assert!(!pass.opus.contains_key(&2));
    assert_eq!(point.resume.expect("resumes").seek_cs, 0);
}
