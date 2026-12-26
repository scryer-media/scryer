//! What mediaprobe reads of a synthetic Blu-ray, and a DVD's menus, ahead of
//! the disc's read, authored byte by byte for tests.

/// The clip of the disc's menu, and of its episode.
pub const MENU_CLIP: &str = "BDMV/STREAM/00002.m2ts";
pub const EPISODE_CLIP: &str = "BDMV/STREAM/00010.m2ts";

/// The disc's files: its menu is movie object 0's, which plays playlist 2,
/// and its one title plays playlist 10.
pub fn menu_disc() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("BDMV/index.bdmv", index(&object_entry(0))),
        ("BDMV/MovieObject.bdmv", movie_objects(&[play(2), play(10)])),
        ("BDMV/PLAYLIST/00002.mpls", mpls("00002", 45_000)),
        ("BDMV/PLAYLIST/00010.mpls", mpls("00010", 45_000)),
        (MENU_CLIP, vec![0; 6144]),
        (EPISODE_CLIP, vec![0; 4 * 6144]),
    ]
}

/// The index of a disc whose menu is a Java program.
pub fn java_index() -> Vec<u8> {
    let mut entry = [0; 12];
    entry[0] = 0x80;
    entry[4] = 0xc0;
    entry[6..11].copy_from_slice(b"00000");
    index(&entry)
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

/// A playlist of one play item of `clip`, from `from` of its clock of 45 kHz
/// for nineteen seconds.
pub fn mpls(clip: &str, from: u32) -> Vec<u8> {
    let mut list = vec![0, 0, 0, 1, 0, 0];
    list.extend(32_u16.to_be_bytes());
    let mut item = vec![0; 32];
    item[..5].copy_from_slice(clip.as_bytes());
    item[5..9].copy_from_slice(b"M2TS");
    item[10] = 1;
    item[12..16].copy_from_slice(&from.to_be_bytes());
    item[16..20].copy_from_slice(&(from + 855_000).to_be_bytes());
    list.extend(item);
    sectioned(b"MPLS0200", &list)
}

/// Bytes of a DVD's sector.
const SECTOR: usize = 2048;

/// Give the DVD `files` of one title set a menu of its own, and the disc's.
pub fn add_dvd_menu(files: &mut Vec<(&'static str, Vec<u8>)>) {
    for (path, bytes) in files.iter_mut() {
        match *path {
            "VIDEO_TS/VIDEO_TS.IFO" => add_dvd_table(bytes, 0xc8, dvd_menus(0x82, 0)),
            "VIDEO_TS/VTS_01_0.IFO" => add_dvd_table(bytes, 0xd0, dvd_menus(0x83, 1)),
            _ => {}
        }
    }
    files.push(("VIDEO_TS/VIDEO_TS.VOB", vec![0; SECTOR]));
    files.push(("VIDEO_TS/VTS_01_0.VOB", vec![0; 2 * SECTOR]));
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
