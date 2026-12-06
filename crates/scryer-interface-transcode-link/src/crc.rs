//! CRC64-NVMe over a stream, for checking a finished upload read back from
//! scratch in bounded chunks. The link crate's own [`crc64`] takes one
//! slice; this gives the same value fed piece by piece.
//!
//! [`crc64`]: scryer_transcode_link::crc64

/// The reflected CRC64-NVMe polynomial.
const POLY: u64 = 0x9a6c_9329_ac4b_c9b5;

const fn tables() -> [[u64; 256]; 8] {
    let mut tables = [[0u64; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u64;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ POLY
            } else {
                crc >> 1
            };
            bit += 1;
        }
        tables[0][i] = crc;
        i += 1;
    }
    let mut k = 1;
    while k < 8 {
        let mut i = 0;
        while i < 256 {
            let previous = tables[k - 1][i];
            tables[k][i] = (previous >> 8) ^ tables[0][(previous & 0xff) as usize];
            i += 1;
        }
        k += 1;
    }
    tables
}

static TABLES: [[u64; 256]; 8] = tables();

/// A CRC64-NVMe being computed.
#[derive(Clone, Copy, Debug)]
pub struct Crc64 {
    state: u64,
}

impl Default for Crc64 {
    fn default() -> Self {
        Self { state: !0 }
    }
}

impl Crc64 {
    pub fn update(&mut self, data: &[u8]) {
        let t = &TABLES;
        let mut crc = self.state;
        let mut chunks = data.chunks_exact(8);
        for chunk in &mut chunks {
            let mut word = [0u8; 8];
            word.copy_from_slice(chunk);
            crc ^= u64::from_le_bytes(word);
            crc = t[7][(crc & 0xff) as usize]
                ^ t[6][((crc >> 8) & 0xff) as usize]
                ^ t[5][((crc >> 16) & 0xff) as usize]
                ^ t[4][((crc >> 24) & 0xff) as usize]
                ^ t[3][((crc >> 32) & 0xff) as usize]
                ^ t[2][((crc >> 40) & 0xff) as usize]
                ^ t[1][((crc >> 48) & 0xff) as usize]
                ^ t[0][(crc >> 56) as usize];
        }
        for byte in chunks.remainder() {
            crc = t[0][((crc ^ u64::from(*byte)) & 0xff) as usize] ^ (crc >> 8);
        }
        self.state = crc;
    }

    pub fn finish(self) -> u64 {
        !self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(data: &[u8]) -> u64 {
        let mut crc = Crc64::default();
        crc.update(data);
        crc.finish()
    }

    #[test]
    fn it_is_the_links_crc64_nvme_however_the_bytes_are_fed() {
        assert_eq!(of(b"123456789"), 0xae8b_1486_0a79_9888);
        assert_eq!(of(b""), scryer_transcode_link::crc64(b""));
        // A fixed pseudo-random pattern, fed whole and in uneven pieces.
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let data: Vec<u8> = (0..100_003)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            })
            .collect();
        let whole = scryer_transcode_link::crc64(&data);
        assert_eq!(of(&data), whole);
        let mut pieces = Crc64::default();
        for piece in data.chunks(4093) {
            pieces.update(piece);
        }
        assert_eq!(pieces.finish(), whole);
    }
}
