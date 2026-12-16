//! Reading what an ffmpeg can do from its listings, with the worker link's
//! own reader ([`scryer_transcode_link::listings`]).

use scryer_transcode_link::checkin::FfmpegSource as LinkFfmpegSource;
use scryer_transcode_link::listings::{self, LISTINGS, Listings, Output, Query};

use crate::transcoding::workers::capabilities::{
    WorkerCapabilities, WorkerFfmpegCapabilities, WorkerFfmpegListing,
};
use crate::transcoding::workers::capabilities_from_link::ffmpeg_capabilities;

/// How many listing commands a probe runs at once.
pub const LISTING_CONCURRENCY: usize = 4;
/// The longest version line kept, in characters.
pub const MAX_VERSION_LINE_CHARS: usize = 512;
/// What one listing command printed and how it exited.
pub(crate) struct ListingRun {
    pub(crate) success: bool,
    /// At most [`listings::MAX_LISTING`]` + 1` bytes.
    pub(crate) stdout: Vec<u8>,
}

impl ListingRun {
    pub(crate) fn output(&self) -> Output<'_> {
        Output {
            success: self.success,
            stdout: &self.stdout,
        }
    }
}

/// What the listings printed, run in [`LISTINGS`]' order, read with the
/// worker link's reader. The encoder help is read separately
/// ([`read_encoder_help`]), once the encoders are known.
pub(crate) fn read_listings(runs: &[Option<ListingRun>]) -> Listings {
    let mut read = Listings {
        encoders: Err(listings::Unavailable::NotRun),
        decoders: Err(listings::Unavailable::NotRun),
        hwaccels: Err(listings::Unavailable::NotRun),
        demuxers: Err(listings::Unavailable::NotRun),
        muxers: Err(listings::Unavailable::NotRun),
        filters: Err(listings::Unavailable::NotRun),
        bitstream_filters: Err(listings::Unavailable::NotRun),
        protocols: Err(listings::Unavailable::NotRun),
        build_configuration: Err(listings::Unavailable::NotRun),
        encoder_help: Vec::new(),
    };
    for (query, run) in LISTINGS.iter().zip(runs) {
        let out = run.as_ref().map(ListingRun::output);
        match query {
            Query::Encoders => read.encoders = listings::read_encoders(out),
            Query::Decoders => read.decoders = listings::read_decoders(out),
            Query::Hwaccels => read.hwaccels = listings::read_hwaccels(out),
            Query::Demuxers => read.demuxers = listings::read_demuxers(out),
            Query::Muxers => read.muxers = listings::read_muxers(out),
            Query::Filters => read.filters = listings::read_filters(out),
            Query::BitstreamFilters => {
                read.bitstream_filters = listings::read_bitstream_filters(out);
            }
            Query::Protocols => read.protocols = listings::read_protocols(out),
            Query::BuildConf => {
                read.build_configuration = listings::read_build_configuration(out);
            }
            Query::Version | Query::EncoderHelp(..) => {}
        }
    }
    read
}

/// What each encoder help query printed, read in the queries' order.
pub(crate) fn read_encoder_help(
    queries: &[Query],
    runs: &[Option<ListingRun>],
) -> Vec<listings::Read<Option<scryer_transcode_link::checkin::VideoEncoderDetail>>> {
    queries
        .iter()
        .zip(runs)
        .map(|(query, run)| {
            listings::read_encoder_help(*query, run.as_ref().map(ListingRun::output))
        })
        .collect()
}

/// What an ffmpeg can do, from its version and what its listings say.
pub(crate) fn capabilities_of(
    source: LinkFfmpegSource,
    version: &listings::Version,
    read: Listings,
) -> WorkerCapabilities {
    let assembled = listings::assemble(source, version, read);
    WorkerCapabilities {
        ffmpeg: ffmpeg_capabilities(&assembled.ffmpeg.capabilities),
        hwaccels: if assembled.ffmpeg.found {
            assembled.hwaccels
        } else {
            Vec::new()
        },
        ..WorkerCapabilities::default()
    }
}

/// The first line of `ffmpeg -version`, without control characters and cut
/// to [`MAX_VERSION_LINE_CHARS`].
pub(crate) fn version_line(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line: String = line
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_VERSION_LINE_CHARS)
        .collect();
    (!line.is_empty()).then_some(line)
}

/// The capabilities `ffmpeg -version` alone can tell: none of the listings.
/// They are all named as unavailable, so nothing (no encoder in particular)
/// is offered from this probe.
pub(crate) fn version_only_capabilities() -> WorkerCapabilities {
    WorkerCapabilities {
        ffmpeg: WorkerFfmpegCapabilities {
            unavailable: vec![
                WorkerFfmpegListing::Decoders,
                WorkerFfmpegListing::Encoders,
                WorkerFfmpegListing::EncoderHelp,
                WorkerFfmpegListing::Hwaccels,
                WorkerFfmpegListing::Demuxers,
                WorkerFfmpegListing::Muxers,
                WorkerFfmpegListing::Filters,
                WorkerFfmpegListing::BitstreamFilters,
                WorkerFfmpegListing::Protocols,
                WorkerFfmpegListing::BuildConf,
            ],
            ..WorkerFfmpegCapabilities::default()
        },
        ..WorkerCapabilities::default()
    }
}
