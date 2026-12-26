//! A DVD written from the titles a test describes: the navigation files
//! that say so, and title video files that hold each cell's first and last
//! navigation packs, a little video, and otherwise nothing.

use scryer_media_types::{DiscTitle, DvdCell};

use crate::media::disc_files::DVD_SECTOR;
use crate::media::disc_pieces::tests::set_files;

const SECTOR: usize = DVD_SECTOR as usize;

fn be16(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 2].copy_from_slice(&u16::try_from(value).unwrap().to_be_bytes());
}

fn be32(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&u32::try_from(value).unwrap().to_be_bytes());
}

/// `VIDEO_TS.IFO` listing `titles`, all of title set 1.
fn disc_navigation(titles: &[DiscTitle]) -> Vec<u8> {
    let mut vmg = vec![0; 2 * SECTOR];
    vmg[..12].copy_from_slice(b"DVDVIDEO-VMG");
    be32(&mut vmg, 0xc4, 1);
    let table = &mut vmg[SECTOR..];
    be16(table, 0, titles.len());
    be32(table, 4, 7 + 12 * titles.len());
    for (at, title) in titles.iter().enumerate() {
        let entry = &mut table[8 + 12 * at..20 + 12 * at];
        entry[1] = title.angle_count as u8;
        be16(entry, 2, title.chapters.len());
        entry[6] = 1;
        entry[7] = at as u8 + 1;
    }
    vmg
}

/// A cell's length as a DVD writes it, at 25 frames a second.
fn playback_time(seconds: f64) -> [u8; 4] {
    let bcd = |value: u32| (value / 10 * 16 + value % 10) as u8;
    let frames = (seconds * 25.0).round() as u32;
    let whole = frames / 25;
    [
        bcd(whole / 3600),
        bcd(whole / 60 % 60),
        bcd(whole % 60),
        0x40 | bcd(frames % 25),
    ]
}

/// The program chain of `title`: a program at each cell its chapters start.
fn program_chain(title: &DiscTitle) -> Vec<u8> {
    let count = title.segments.len();
    let cells_at = 236 + count.next_multiple_of(2);
    let positions_at = cells_at + 24 * count;
    let mut chain = vec![0; positions_at + 4 * count];
    chain[2] = count as u8;
    chain[3] = count as u8;
    // Two audio streams and a subtitle stream, and the subtitle's colours.
    be16(&mut chain, 12, 0x8000);
    be16(&mut chain, 14, 0x8100);
    be32(&mut chain, 28, 0x8000_0000);
    for (at, colour) in title.subpicture_palette.iter().enumerate() {
        be32(&mut chain, 0xa4 + 4 * at, *colour as usize);
    }
    be16(&mut chain, 230, 236);
    be16(&mut chain, 232, cells_at);
    be16(&mut chain, 234, positions_at);
    for (at, segment) in title.segments.iter().enumerate() {
        let cell = segment.dvd_cell.unwrap();
        chain[236 + at] = at as u8 + 1;
        let own = &mut chain[cells_at + 24 * at..];
        own[0] = u8::from(cell.seamless) << 3 | u8::from(cell.stc_discontinuity) << 1;
        own[4..8].copy_from_slice(&playback_time(segment.out_seconds));
        be32(own, 8, cell.first_sector as usize);
        be32(own, 16, cell.last_unit_sector as usize);
        be32(own, 20, cell.last_sector as usize);
        let position = &mut chain[positions_at + 4 * at..];
        be16(position, 0, usize::from(cell.vob_id));
        position[3] = cell.cell_id;
    }
    chain
}

/// `VTS_01_0.IFO`: a chapter at each cell of every title.
fn set_navigation(titles: &[DiscTitle]) -> Vec<u8> {
    let mut vts = vec![0; SECTOR];
    vts[..12].copy_from_slice(b"DVDVIDEO-VTS");
    // MPEG-2 at 4:3; Dolby Digital in English and Japanese, two channels
    // each; one English subtitle stream.
    vts[0x200] = 0x40;
    vts[0x203] = 2;
    vts[0x204..0x20c].copy_from_slice(&[4, 1, b'e', b'n', 0, 1, 0, 0]);
    vts[0x20c..0x214].copy_from_slice(&[4, 1, b'j', b'a', 0, 1, 0, 0]);
    vts[0x255] = 1;
    vts[0x256..0x25c].copy_from_slice(&[1, 0, b'e', b'n', 0, 0]);

    let mut chapters = vec![0; 8 + 4 * titles.len()];
    be16(&mut chapters, 0, titles.len());
    for (at, title) in titles.iter().enumerate() {
        let start = chapters.len();
        be32(&mut chapters, 8 + 4 * at, start);
        for program in 1..=title.segments.len() {
            chapters.extend((at as u16 + 1).to_be_bytes());
            chapters.extend((program as u16).to_be_bytes());
        }
    }
    let last = chapters.len() - 1;
    be32(&mut chapters, 4, last);

    let mut chains = vec![0; 8 + 8 * titles.len()];
    be16(&mut chains, 0, titles.len());
    for (at, title) in titles.iter().enumerate() {
        let start = chains.len();
        be32(&mut chains, 12 + 8 * at, start);
        chains.extend(program_chain(title));
    }
    let last = chains.len() - 1;
    be32(&mut chains, 4, last);

    for (pointer, table) in [(0xc8, chapters), (0xcc, chains)] {
        let sector = vts.len() / SECTOR;
        be32(&mut vts, pointer, sector);
        vts.extend(table);
        vts.resize(vts.len().next_multiple_of(SECTOR), 0);
    }
    vts
}

/// A video object unit's first sector: its navigation pack for `sector`,
/// presenting from `start` to `end` (90 kHz), and the opening of an MPEG-2
/// picture.
fn unit(sector: u32, start: u32, end: u32) -> Vec<u8> {
    let mut pack = vec![0, 0, 1, 0xba, 0x44, 0, 4, 0, 4, 1, 1, 1, 1, 0];
    pack.extend([0, 0, 1, 0xbb, 0, 6, 0x80, 0, 1, 4, 0xe1, 0xff]);
    let mut control = vec![0; 0x3d4];
    control[1..5].copy_from_slice(&sector.to_be_bytes());
    control[13..17].copy_from_slice(&start.to_be_bytes());
    control[17..21].copy_from_slice(&end.to_be_bytes());
    pack.extend([0, 0, 1, 0xbf]);
    pack.extend((control.len() as u16).to_be_bytes());
    pack.extend(control);
    let mut video = vec![0x80, 0x80, 5, 0x21, 0, 1, 0, 1];
    video.extend([
        0, 0, 1, 0xb3, 0x2d, 0x01, 0xe0, 0x34, 0xff, 0xff, 0xe0, 0x18, 0, 0, 1, 0xb5, 0x14, 0x8a,
        0, 1, 0, 0,
    ]);
    pack.extend([0, 0, 1, 0xe0]);
    pack.extend((video.len() as u16).to_be_bytes());
    pack.extend(video);
    pack.resize(SECTOR, 0xff);
    pack
}

/// The files of a DVD of these titles of title set 1, by their paths in the
/// disc, in path order. Title N of the disc is the Nth.
pub(crate) fn dvd_files(titles: &[DiscTitle]) -> Vec<(&'static str, Vec<u8>)> {
    let sectors = |file: &str| {
        let listed = set_files();
        let (_, length) = listed.iter().find(|(name, _)| name == file).unwrap();
        usize::try_from(*length).unwrap()
    };
    let mut video = [
        ("VIDEO_TS/VTS_01_1.VOB", vec![0; sectors("VTS_01_1.VOB")]),
        ("VIDEO_TS/VTS_01_2.VOB", vec![0; sectors("VTS_01_2.VOB")]),
        ("VIDEO_TS/VTS_01_3.VOB", vec![0; sectors("VTS_01_3.VOB")]),
    ];
    let mut write = |sector: u32, bytes: &[u8]| {
        let mut at = sector as usize * SECTOR;
        for (_, file) in &mut video {
            if at < file.len() {
                file[at..at + SECTOR].copy_from_slice(bytes);
                return;
            }
            at -= file.len();
        }
    };
    let cells = titles
        .iter()
        .flat_map(|title| &title.segments)
        .filter_map(|segment| segment.dvd_cell);
    for cell in cells {
        let DvdCell {
            first_sector,
            last_unit_sector,
            start_90k: Some(start),
            end_90k: Some(end),
            ..
        } = cell
        else {
            continue;
        };
        write(first_sector, &unit(first_sector, start, start + 3600));
        write(last_unit_sector, &unit(last_unit_sector, end - 3600, end));
    }
    let mut files = vec![
        ("VIDEO_TS/VIDEO_TS.IFO", disc_navigation(titles)),
        ("VIDEO_TS/VTS_01_0.IFO", set_navigation(titles)),
    ];
    files.extend(video);
    files
}
