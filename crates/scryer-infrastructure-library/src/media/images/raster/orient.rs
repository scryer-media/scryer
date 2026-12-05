//! EXIF orientation applied to decoded pixels.

use super::Rgba8;

/// Source pixels per side of a square visited at a time by the transposing
/// orientations, so their scattered writes stay in cache.
const TILE: usize = 32;

/// Turns `picture` upright for EXIF `orientation` (1 to 8); any other value
/// leaves it as it is. Orientations 5 to 8 swap width and height. The
/// mirrored and turned-over orientations (2 to 4) rearrange the picture's
/// own buffer in place.
pub(crate) fn orient(mut picture: Rgba8, orientation: u16) -> Rgba8 {
    let (w, h) = (picture.width as usize, picture.height as usize);
    let pixels = picture.data.as_chunks_mut::<4>().0;
    match orientation {
        2 => {
            pixels.chunks_exact_mut(w).for_each(<[_]>::reverse);
            picture
        }
        3 => {
            pixels.reverse();
            picture
        }
        4 => {
            for y in 0..h / 2 {
                let (top, bottom) = pixels.split_at_mut((h - 1 - y) * w);
                top[y * w..(y + 1) * w].swap_with_slice(&mut bottom[..w]);
            }
            picture
        }
        5..=8 => transpose(&picture, orientation),
        _ => picture,
    }
}

/// Orientations 5 to 8: the stored pixel at (`sx`, `sy`) lands at column
/// `sy` or `h - 1 - sy` and row `sx` or `w - 1 - sx` of the upright picture.
fn transpose(picture: &Rgba8, orientation: u16) -> Rgba8 {
    let (w, h) = (picture.width as usize, picture.height as usize);
    let src = picture.data.as_chunks::<4>().0;
    let mut data = vec![0u8; picture.data.len()];
    let out = data.as_chunks_mut::<4>().0;
    let flip_x = matches!(orientation, 6 | 7);
    let flip_y = matches!(orientation, 7 | 8);
    for sy0 in (0..h).step_by(TILE) {
        for sx0 in (0..w).step_by(TILE) {
            for sy in sy0..(sy0 + TILE).min(h) {
                let x = if flip_x { h - 1 - sy } else { sy };
                let row = &src[sy * w..][..w];
                for sx in sx0..(sx0 + TILE).min(w) {
                    let y = if flip_y { w - 1 - sx } else { sx };
                    out[y * h + x] = row[sx];
                }
            }
        }
    }
    Rgba8 {
        width: h as u32,
        height: w as u32,
        data,
        opaque: picture.opaque,
    }
}
