use super::*;
use DiscoveryRankComponentKind as Kind;
use DiscoveryRankComponentSource as Source;

fn component(kind: Kind, source: Option<Source>, value: f64) -> DiscoveryRankComponent {
    DiscoveryRankComponent {
        kind,
        source,
        value,
    }
}

#[test]
fn a_blob_round_trips_every_kind_and_source() {
    let mut components = Kind::ALL
        .into_iter()
        .enumerate()
        .map(|(index, kind)| component(kind, None, index as f64 * 0.5))
        .collect::<Vec<_>>();
    components.extend(
        Source::ALL
            .into_iter()
            .map(|source| component(Kind::Assertion, Some(source), 0.25)),
    );
    let blob = encode_rank_blob(&components)
        .expect("encodes")
        .expect("has components");
    assert_eq!(blob[0], RANK_BLOB_FORMAT_PACKED);
    assert_eq!(blob.len(), 1 + 1 + components.len() * 6);
    assert_eq!(decode_rank_blob(&blob).expect("decodes"), components);
}

#[test]
fn the_packed_layout_is_kind_source_and_little_endian_f32() {
    let blob = encode_rank_blob(&[
        component(Kind::RelatedEdge, None, 0.5),
        component(Kind::Assertion, Some(Source::Trakt), 2.0),
    ])
    .expect("encodes")
    .expect("has components");
    assert_eq!(
        blob,
        [
            1, // format
            2, // count
            2, 0, 0x00, 0x00, 0x00, 0x3f, // RELATED_EDGE, no source, 0.5
            18, 8, 0x00, 0x00, 0x00, 0x40, // ASSERTION, TRAKT, 2.0
        ]
    );
}

#[test]
fn stored_codes_this_release_does_not_know_read_as_unknown_and_other() {
    let blob = [1, 1, 200, 99, 0x00, 0x00, 0x80, 0x3f];
    assert_eq!(
        decode_rank_blob(&blob).expect("decodes"),
        [component(Kind::Unknown, Some(Source::Other), 1.0)]
    );
}

#[test]
fn values_keep_f32_precision() {
    let blob = encode_rank_blob(&[
        component(Kind::RelatedSemantic, None, 0.123_456_789),
        component(Kind::MalStatisticsTotal, None, 4_000_000.0),
        component(Kind::ChartHeat, None, 16_777_216.0),
    ])
    .expect("encodes")
    .expect("has components");
    let read = decode_rank_blob(&blob).expect("decodes");
    assert!((read[0].value - 0.123_456_789).abs() < 1e-8);
    assert_eq!(read[1].value, 4_000_000.0);
    assert_eq!(read[2].value, 16_777_216.0);
}

#[test]
fn nothing_to_store_gives_no_blob() {
    assert_eq!(encode_rank_blob(&[]).expect("encodes"), None);
    assert_eq!(
        encode_rank_blob(&[
            component(Kind::RelatedEdge, None, f64::NAN),
            component(Kind::BaseRank, None, f64::MAX),
        ])
        .expect("encodes"),
        None
    );
}

#[test]
fn a_list_past_the_count_byte_keeps_the_first_255() {
    let components = (0..300)
        .map(|index| component(Kind::Assertion, Some(Source::Tmdb), f64::from(index)))
        .collect::<Vec<_>>();
    let blob = encode_rank_blob(&components)
        .expect("encodes")
        .expect("has components");
    let read = decode_rank_blob(&blob).expect("decodes");
    assert_eq!(read.len(), MAX_COMPONENTS);
    assert_eq!(read[..], components[..MAX_COMPONENTS]);
}

#[test]
fn a_long_repetitive_list_is_stored_as_zstd_and_reads_back() {
    let components = (0..100)
        .map(|_| component(Kind::Assertion, Some(Source::Tmdb), 0.5))
        .collect::<Vec<_>>();
    let blob = encode_rank_blob(&components)
        .expect("encodes")
        .expect("has components");
    assert_eq!(blob[0], RANK_BLOB_FORMAT_ZSTD);
    assert!(blob.len() < 1 + 1 + components.len() * 6);
    assert_eq!(decode_rank_blob(&blob).expect("decodes"), components);
}

#[test]
fn damaged_blobs_are_refused() {
    assert_eq!(decode_rank_blob(&[]), Err(RankBlobError::Empty));
    assert_eq!(decode_rank_blob(&[9, 0]), Err(RankBlobError::UnknownFormat(9)));
    assert_eq!(decode_rank_blob(&[1]), Err(RankBlobError::Truncated));
    assert_eq!(decode_rank_blob(&[1, 2, 2, 0, 0, 0, 0, 0]), Err(RankBlobError::Truncated));
    assert_eq!(
        decode_rank_blob(&[1, 0, 7]),
        Err(RankBlobError::TrailingBytes)
    );
    assert_eq!(
        decode_rank_blob(&[2, 0x28, 0xB5, 0x2F, 0xFD, 1, 2, 3]),
        Err(RankBlobError::Decompress)
    );
}

#[test]
fn an_unreadable_blob_of_every_kind_reads_as_no_components() {
    let stored = vec![component(Kind::Assertion, Some(Source::Trakt), 0.25)];
    assert_eq!(components_or_none("item-fixture", Ok(stored.clone())), stored);
    for error in [
        RankBlobError::Empty,
        RankBlobError::TooLarge,
        RankBlobError::UnknownFormat(9),
        RankBlobError::Decompress,
        RankBlobError::Truncated,
        RankBlobError::TrailingBytes,
        RankBlobError::Compress,
    ] {
        assert!(
            components_or_none("item-fixture", Err(error)).is_empty(),
            "{error:?} should read as no components"
        );
    }
}

#[test]
fn the_warning_throttle_lets_one_through_per_interval_and_counts_the_rest() {
    let throttle = WarningThrottle::new(std::time::Duration::from_secs(60));
    let start = std::time::Instant::now();
    assert_eq!(throttle.admit(start), Some(0));
    assert_eq!(throttle.admit(start + std::time::Duration::from_secs(1)), None);
    assert_eq!(throttle.admit(start + std::time::Duration::from_secs(59)), None);
    assert_eq!(
        throttle.admit(start + std::time::Duration::from_secs(61)),
        Some(2)
    );
    assert_eq!(throttle.admit(start + std::time::Duration::from_secs(62)), None);
}

#[test]
fn an_oversized_blob_is_refused_before_it_is_read() {
    let mut blob = vec![1_u8; MAX_BLOB_BYTES + 1];
    blob[0] = RANK_BLOB_FORMAT_ZSTD;
    assert_eq!(decode_rank_blob(&blob), Err(RankBlobError::TooLarge));
}

#[test]
fn a_frame_that_inflates_past_the_largest_body_is_refused() {
    let frame = compress_blob(&vec![0_u8; MAX_BODY_BYTES + 1], 3).expect("compresses");
    let mut blob = vec![RANK_BLOB_FORMAT_ZSTD];
    blob.extend_from_slice(&frame);
    assert!(blob.len() <= MAX_BLOB_BYTES);
    assert_eq!(decode_rank_blob(&blob), Err(RankBlobError::Decompress));
}

/// Deterministic pseudo-random numbers for the synthetic items.
struct Lcg(u64);

impl Lcg {
    fn next_unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next_unit() * bound as f64) as usize
    }
}

/// A synthetic item shaped like what each SMG rail sends: related-title
/// candidates (13 to 15 components), library-context hits (5 to 9) and
/// public chart entries (5).
fn synthetic_item(rng: &mut Lcg) -> Vec<DiscoveryRankComponent> {
    let sources = [
        Source::Tmdb,
        Source::Tvdb,
        Source::Mal,
        Source::Anilist,
        Source::Anidb,
        Source::Trakt,
    ];
    match rng.below(3) {
        0 => {
            let mut item = vec![
                component(Kind::RelatedScore, None, rng.next_unit() * 3.0),
                component(Kind::TasteNarrative, None, rng.next_unit()),
                component(Kind::TasteExperience, None, rng.next_unit()),
                component(Kind::TasteGrade, None, (rng.below(5) + 1) as f64),
                component(Kind::TasteTierWeight, None, 0.5 + rng.next_unit()),
                component(Kind::RelatedEdge, None, rng.next_unit()),
                component(Kind::RelatedStructural, None, rng.next_unit()),
                component(Kind::RelatedTaste, None, rng.next_unit()),
                component(Kind::RelatedOverlap, None, rng.next_unit()),
                component(Kind::RelatedSemantic, None, rng.next_unit()),
                component(Kind::RelatedPopularity, None, rng.next_unit()),
                component(Kind::RelatedEvidence, None, rng.next_unit()),
                component(Kind::DiversifySlot, None, (rng.below(40) + 1) as f64),
            ];
            for _ in 0..rng.below(3) {
                item.push(component(Kind::DiversifyObjective, None, rng.next_unit()));
            }
            item
        }
        1 => {
            let mut item = vec![
                component(Kind::BaseRank, Some(Source::Target), rng.next_unit() * 2.0),
                component(Kind::ChartHeat, Some(Source::Target), rng.next_unit() * 500.0),
            ];
            for _ in 0..(rng.below(4) + 1) {
                let source = sources[rng.below(sources.len())];
                item.push(component(Kind::Assertion, Some(source), rng.next_unit()));
                if source == Source::Trakt {
                    item.push(component(
                        Kind::PopularityDiscount,
                        Some(Source::Trakt),
                        rng.next_unit(),
                    ));
                }
            }
            item.push(component(
                Kind::CollectionMemberRank,
                Some(Source::TmdbCollection),
                rng.next_unit(),
            ));
            while item.len() < 5 {
                item.push(component(Kind::Assertion, Some(Source::Tmdb), rng.next_unit()));
            }
            item
        }
        _ => vec![
            component(Kind::ChartHeat, None, rng.next_unit() * 900.0),
            component(Kind::MalStatisticsTotal, None, (rng.below(3_000_000)) as f64),
            component(Kind::MalStatisticsPlanToWatch, None, (rng.below(400_000)) as f64),
            component(Kind::MalStatisticsDroppedPenalty, None, rng.next_unit()),
            component(Kind::MatchConfidence, None, 0.8 + rng.next_unit() * 0.2),
        ],
    }
}

/// Bytes per item for the three candidate storage forms, over held-out
/// synthetic items. Run with
/// `cargo nextest run -p scryer-infrastructure-metadata rank_blob_sizes --run-ignored only --no-capture`.
#[test]
#[ignore = "measurement, prints sizes"]
fn rank_blob_sizes() {
    let mut rng = Lcg(0x5eed_0001);
    let training = (0..4_000)
        .map(|_| encode_rank_body(&synthetic_item(&mut rng)))
        .collect::<Vec<_>>();
    let held_out = (0..4_000)
        .map(|_| synthetic_item(&mut rng))
        .collect::<Vec<_>>();
    let dictionary = zstd::dict::from_samples(&training, 2048).expect("dictionary trains");
    let mut dictionary_compressor =
        zstd::bulk::Compressor::with_dictionary(ZSTD_LEVEL, &dictionary).expect("compressor");
    dictionary_compressor
        .include_checksum(true)
        .expect("checksum flag");

    let (mut components, mut raw, mut plain_zstd, mut dictionary_zstd) = (0, 0, 0, 0);
    for item in &held_out {
        let body = encode_rank_body(item);
        components += item.len();
        raw += 1 + body.len();
        plain_zstd += 1 + compress_blob(&body, ZSTD_LEVEL).expect("compresses").len();
        dictionary_zstd += 1 + dictionary_compressor.compress(&body).expect("compresses").len();
    }
    let items = held_out.len() as f64;
    println!(
        "items={} components/item={:.2} dictionary={}B packed={:.2}B/item zstd={:.2}B/item zstd+dictionary={:.2}B/item",
        held_out.len(),
        components as f64 / items,
        dictionary.len(),
        raw as f64 / items,
        plain_zstd as f64 / items,
        dictionary_zstd as f64 / items,
    );
}
