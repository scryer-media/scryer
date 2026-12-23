//! A synthetic Blu-ray, and a DVD, whose menu mediaprobe can read, authored
//! byte by byte for tests: one menu page with one button that plays the
//! disc's episode.

/// The clip the menu is drawn from.
pub const MENU_CLIP: &str = "BDMV/STREAM/00002.m2ts";
/// The clip of the episode the button plays. The menu never opens it.
pub const EPISODE_CLIP: &str = "BDMV/STREAM/00010.m2ts";

/// The bytes a Blu-ray encrypts and MakeMKV decrypts at once.
const UNIT: usize = 6144;

/// The menu's files, its button at `x`: the index, the movie objects, the
/// menu's playlist and its clip.
pub fn menu_files(x: u16) -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("BDMV/index.bdmv", index(&object_entry(0))),
        ("BDMV/MovieObject.bdmv", movie_objects(&[play(2), play(10)])),
        ("BDMV/PLAYLIST/00002.mpls", mpls("00002")),
        (MENU_CLIP, menu_clip(x)),
    ]
}

/// [`menu_files`] and the episode, `episode_units` units long.
pub fn menu_disc(x: u16, episode_units: usize) -> Vec<(&'static str, Vec<u8>)> {
    let mut files = menu_files(x);
    files.push(("BDMV/PLAYLIST/00010.mpls", mpls("00010")));
    files.push((EPISODE_CLIP, clip(&[], episode_units)));
    files
}

/// The same disc with a menu that is a Java program.
pub fn java_files() -> Vec<(&'static str, Vec<u8>)> {
    let mut entry = [0; 12];
    entry[0] = 0x80;
    entry[4] = 0xc0;
    entry[6..11].copy_from_slice(b"00000");
    let mut files = menu_files(0);
    files[0].1 = index(&entry);
    files
}

fn object_entry(object: u16) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0] = 0x40;
    bytes[4] = 0x40;
    bytes[6..8].copy_from_slice(&object.to_be_bytes());
    bytes
}

/// No first play, `top_menu`, and one title that runs movie object 1.
fn index(top_menu: &[u8; 12]) -> Vec<u8> {
    let mut body = vec![0; 12];
    body.extend(top_menu);
    body.extend(1_u16.to_be_bytes());
    body.extend(object_entry(1));
    sectioned(b"INDX0200", &body)
}

/// A movie object that plays `playlist`.
fn play(playlist: u32) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0] = 1 << 5 | 2;
    bytes[1] = 1 << 7;
    bytes[4..8].copy_from_slice(&playlist.to_be_bytes());
    bytes
}

fn movie_objects(objects: &[[u8; 12]]) -> Vec<u8> {
    let mut body = vec![0, 0, 0, 0];
    body.extend((objects.len() as u16).to_be_bytes());
    for command in objects {
        body.extend([0, 0, 0, 1]);
        body.extend(command);
    }
    sectioned(b"MOBJ0200", &body)
}

fn sectioned(magic: &[u8; 8], body: &[u8]) -> Vec<u8> {
    let mut bytes = magic.to_vec();
    if magic.starts_with(b"INDX") || magic.starts_with(b"MPLS") {
        bytes.extend(40_u32.to_be_bytes());
    }
    bytes.resize(40, 0);
    bytes.extend((body.len() as u32).to_be_bytes());
    bytes.extend(body);
    bytes
}

/// A playlist of one play item of `clip`, one to twenty seconds in.
fn mpls(clip: &str) -> Vec<u8> {
    let mut list = vec![0, 0, 0, 1, 0, 0];
    list.extend(32_u16.to_be_bytes());
    let mut item = vec![0; 32];
    item[..5].copy_from_slice(clip.as_bytes());
    item[5..9].copy_from_slice(b"M2TS");
    item[10] = 1;
    item[12..16].copy_from_slice(&45_000_u32.to_be_bytes());
    item[16..20].copy_from_slice(&900_000_u32.to_be_bytes());
    list.extend(item);
    sectioned(b"MPLS0200", &list)
}

fn segment(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = vec![kind];
    bytes.extend((body.len() as u16).to_be_bytes());
    bytes.extend(body);
    bytes
}

/// The menu's clip, its one button at `x`.
pub fn menu_clip(x: u16) -> Vec<u8> {
    let mut button = Vec::new();
    button.extend([0, 1, 0, 0, 0]);
    button.extend(x.to_be_bytes());
    button.extend(200_u16.to_be_bytes());
    button.extend([0; 8]);
    // Its normal and selected pictures are object 1; it has no other.
    button.extend([0, 1, 0, 1, 0, 0xff]);
    button.extend([0, 1, 0, 1, 0, 0xff]);
    button.extend([0xff; 4]);
    button.extend(1_u16.to_be_bytes());
    button.extend(play(10));
    let mut pages = vec![0x80, 0, 0, 0, 1];
    pages.extend([0, 0]);
    pages.extend([0; 12]);
    pages.extend([0x10, 0, 0, 0, 0, 0, 1]);
    pages.extend([0, 0, 1]);
    pages.extend(button);
    let mut composition = Vec::new();
    composition.extend(1920_u16.to_be_bytes());
    composition.extend(1080_u16.to_be_bytes());
    composition.extend([0x10, 0, 0, 0x80, 0xc0]);
    composition.extend(&(pages.len() as u32).to_be_bytes()[1..]);
    composition.extend(pages);
    // Four by two pixels of colour 1.
    let picture = [0, 0, 16, 0, 4, 0, 2, 0, 0x84, 1, 0, 0, 0, 0x84, 1, 0, 0];
    let mut object = vec![0, 1, 0, 0xc0];
    object.extend(&(picture.len() as u32 - 3).to_be_bytes()[1..]);
    object.extend(&picture[3..]);
    clip(
        &[
            segment(0x18, &composition),
            segment(0x14, &[0, 0, 1, 235, 128, 128, 255]),
            segment(0x15, &object),
            segment(0x80, &[]),
        ],
        1,
    )
}

/// A clip of whole units, at least `units`: sixteen null packets, each
/// segment in a PES packet of its own, then null packets.
fn clip(segments: &[Vec<u8>], units: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut put = |pid: u16, start: bool, continuity: u8, payload: &[u8]| {
        let mut packet = [0xff_u8; 192];
        packet[..4].fill(0);
        packet[4] = 0x47;
        packet[5] = u8::from(start) << 6 | (pid >> 8) as u8;
        packet[6] = pid as u8;
        let stuffing = 184 - payload.len();
        packet[7] = if stuffing == 0 { 0x10 } else { 0x30 } | continuity;
        if stuffing > 0 {
            packet[8] = (stuffing - 1) as u8;
        }
        if stuffing > 1 {
            packet[9] = 0;
        }
        packet[8 + stuffing..].copy_from_slice(payload);
        bytes.extend(packet);
    };
    for continuity in 0..16 {
        put(0x1fff, false, continuity, &[0xff; 184]);
    }
    let mut continuity = 0;
    for (n, segment) in segments.iter().enumerate() {
        let pts = 180_000 + n as u32;
        let mut pes = vec![0, 0, 1, 0xbd];
        pes.extend(((8 + segment.len()) as u16).to_be_bytes());
        pes.extend([0x80, 0x80, 5]);
        pes.extend([
            0x21,
            (pts >> 22) as u8,
            (pts >> 14 & 0xfe) as u8 | 1,
            (pts >> 7) as u8,
            (pts << 1 & 0xfe) as u8 | 1,
        ]);
        pes.extend(segment);
        for (part, chunk) in pes.chunks(184).enumerate() {
            put(0x1400, part == 0, continuity, chunk);
            continuity = (continuity + 1) & 0x0f;
        }
    }
    let null = |n: usize| {
        let mut packet = [0xff_u8; 192];
        packet[..8].copy_from_slice(&[0, 0, 0, 0, 0x47, 0x1f, 0xff, 0x10 | (n % 16) as u8]);
        packet
    };
    let mut n = 0;
    while bytes.len() < units.max(1) * UNIT || !bytes.len().is_multiple_of(UNIT) {
        bytes.extend(null(n));
        n += 1;
    }
    bytes
}

/// The menu file of [`dvd_menu_disc`] its one page is in.
pub const DVD_MENU: &str = "VIDEO_TS/VTS_01_0.VOB";

/// Bytes of a DVD's sector and pack.
const SECTOR: usize = 2048;

/// A synthetic DVD of one title, `episode` sectors long: its title set's
/// menu is one page with one button, at `x`, that plays the title's first
/// chapter; the disc's own menu file shows nothing to choose from.
pub fn dvd_menu_disc(x: u16, episode: usize) -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "VIDEO_TS/VIDEO_TS.IFO",
            dvd_information(b"DVDVIDEO-VMG", 0xc8, 0x82, 0),
        ),
        ("VIDEO_TS/VIDEO_TS.VOB", dvd_navigation(&[])),
        (
            "VIDEO_TS/VTS_01_0.IFO",
            dvd_information(b"DVDVIDEO-VTS", 0xd0, 0x83, 1),
        ),
        (DVD_MENU, dvd_menu(x)),
        ("VIDEO_TS/VTS_01_1.VOB", vec![0x5a; episode * SECTOR]),
    ]
}

/// Give the DVD `files` of one title set a menu like [`dvd_menu_disc`]'s, of
/// `buttons`: where each is and the chapter of title 1 it plays.
pub fn add_dvd_menu(files: &mut Vec<(&'static str, Vec<u8>)>, buttons: &[(u16, u8)]) {
    for (path, bytes) in files.iter_mut() {
        match *path {
            "VIDEO_TS/VIDEO_TS.IFO" => add_dvd_table(bytes, 0xc8, dvd_menus(0x82, 0)),
            "VIDEO_TS/VTS_01_0.IFO" => add_dvd_table(bytes, 0xd0, dvd_menus(0x83, 1)),
            _ => {}
        }
    }
    files.push(("VIDEO_TS/VIDEO_TS.VOB", dvd_navigation(&[])));
    files.push((DVD_MENU, dvd_menu_of(buttons)));
}

/// The bytes of [`DVD_MENU`]: the page's navigation pack and its picture's.
pub fn dvd_menu(x: u16) -> Vec<u8> {
    dvd_menu_of(&[(x, 1)])
}

/// [`dvd_menu`] with `buttons`: where each is and the chapter it plays.
pub fn dvd_menu_of(buttons: &[(u16, u8)]) -> Vec<u8> {
    // Two lines of 40 pixels of one colour, then the control sequence that
    // shows them at the page's top left.
    let unit = [
        0, 30, 0, 8, 0x0a, 0x30, 0x0a, 0x30, 0, 0, 0, 8, 0x03, 0x32, 0x10, 0x04, 0xff, 0xf0, 0x05,
        0, 0, 39, 0, 0, 1, 0x06, 0, 4, 0, 6, 0x01, 0xff,
    ];
    let mut picture = vec![0x80, 0, 0, 0x20];
    picture.extend((unit.len() as u16).to_be_bytes());
    picture.extend(&unit[2..]);
    let mut bytes = dvd_navigation(buttons);
    bytes.extend(dvd_pack(&[(0xbd, picture)]));
    bytes
}

/// A pack: its header, then each packet with its stream id, padded.
fn dvd_pack(packets: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut sector = vec![0, 0, 1, 0xba, 0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xc3, 0xf8];
    for (id, payload) in packets {
        sector.extend([0, 0, 1, *id]);
        sector.extend((payload.len() as u16).to_be_bytes());
        sector.extend(payload);
    }
    sector.resize(SECTOR, 0xff);
    sector
}

/// A navigation pack, with a highlight of each of `buttons`: where it is and
/// the chapter of title 1 it plays.
fn dvd_navigation(buttons: &[(u16, u8)]) -> Vec<u8> {
    let mut packet = vec![0; 980];
    let pci = &mut packet[1..];
    if !buttons.is_empty() {
        (pci[0x61], pci[0x6e], pci[0x71]) = (1, 0x10, buttons.len() as u8);
        pci[0x76..0x7e].copy_from_slice(&[0x32, 0x10, 0xfe, 0xdc, 0x76, 0x54, 0xba, 0x98]);
    }
    for ((x, chapter), button) in buttons.iter().zip(pci[0x8e..].as_chunks_mut::<18>().0) {
        let (right, bottom) = (x + 3, 1_u16);
        button[..6].copy_from_slice(&[
            1 << 6 | (x >> 4) as u8,
            ((x & 0xf) as u8) << 4 | (right >> 8) as u8,
            right as u8,
            0,
            (bottom >> 8) as u8,
            bottom as u8,
        ]);
        // JumpVTS_PTT: title 1 of the set, the chapter.
        button[10..18].copy_from_slice(&[0x30, 5, 0, *chapter, 0, 1, 0, 0]);
    }
    dvd_pack(&[(0xbb, vec![0; 18]), (0xbf, packet)])
}

/// An information file: its header sector, the disc's title table when it
/// is the video manager's, and at `pointer` a table of one menu, `entry`,
/// from the file's first sector to its `last`.
fn dvd_information(signature: &[u8; 12], pointer: usize, entry: u8, last: u32) -> Vec<u8> {
    let mut bytes = vec![0; SECTOR];
    bytes[..12].copy_from_slice(signature);
    if signature == b"DVDVIDEO-VMG" {
        // One title: title 1 of set 1.
        let titles = vec![0, 1, 0, 0, 0, 0, 0, 19, 0, 1, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0];
        add_dvd_table(&mut bytes, 0xc4, titles);
    }
    add_dvd_table(&mut bytes, pointer, dvd_menus(entry, last));
    bytes
}

/// Append `table` to an information file in sectors of its own, which
/// `pointer` in its header then names.
fn add_dvd_table(bytes: &mut Vec<u8>, pointer: usize, mut table: Vec<u8>) {
    let sector = (bytes.len() / SECTOR) as u32;
    bytes[pointer..pointer + 4].copy_from_slice(&sector.to_be_bytes());
    table.resize(table.len().next_multiple_of(SECTOR), 0);
    bytes.extend(table);
}

/// A table of one menu, `entry`, from the menu file's first sector to its
/// `last`.
fn dvd_menus(entry: u8, last: u32) -> Vec<u8> {
    let mut chain = vec![0; 260];
    chain[3] = 1;
    chain[232..234].copy_from_slice(&236_u16.to_be_bytes());
    chain[256..260].copy_from_slice(&last.to_be_bytes());
    let mut unit = vec![0, 1, 0, 0, 0, 0, 0, 0, entry, 0, 0, 0, 0, 0, 0, 16];
    unit.extend(&chain);
    let end = unit.len() as u32 - 1;
    unit[4..8].copy_from_slice(&end.to_be_bytes());
    let mut menus = vec![0, 1, 0, 0, 0, 0, 0, 0, b'e', b'n', 0, 0, 0, 0, 0, 16];
    menus.extend(unit);
    let end = menus.len() as u32 - 1;
    menus[4..8].copy_from_slice(&end.to_be_bytes());
    menus
}
