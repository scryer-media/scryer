//! EXIF orientation applied to decoded pixels.

#[cfg(feature = "codecs")]
use super::ImageResult;
use super::Rgba8;

/// Source pixels per side of a square visited at a time by the transposing
/// orientations, so their scattered writes stay in cache.
const TILE: usize = 32;

/// Turns `picture` upright for EXIF `orientation` (1 to 8); any other value
/// leaves it as it is. Orientations 5 to 8 swap width and height. The
/// mirrored and turned-over orientations (2 to 4) rearrange the picture's
/// own buffer in place.
pub fn orient(mut picture: Rgba8, orientation: u16) -> Rgba8 {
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

/// The size of a stored `(width, height)` picture once EXIF `orientation`
/// turns it upright: orientations 5 to 8 swap the sides.
pub fn upright_size((width, height): (u32, u32), orientation: u16) -> (u32, u32) {
    if (5..=8).contains(&orientation) {
        (height, width)
    } else {
        (width, height)
    }
}

/// Upright rows gathered at a time for orientations 5 to 8: each pass over
/// the stored rows then reads a short run of each, and the buffer stays
/// small (`ROW_BLOCK` upright rows).
const ROW_BLOCK: usize = 16;

/// The rows of a `width` by `height` picture of packed `bytes`-byte pixels
/// as EXIF `orientation` turns it upright, top first, each handed to
/// `push` without making an upright copy of the picture: orientations 1 to
/// 4 pass or mirror the stored rows, 5 to 8 gather each upright row from a
/// stored column, [`ROW_BLOCK`] rows at a time. Any other orientation is
/// treated as 1. Stops at the first error `push` returns.
pub fn for_each_upright_row<E>(
    data: &[u8],
    (width, height): (usize, usize),
    bytes: usize,
    orientation: u16,
    mut push: impl FnMut(&[u8]) -> Result<(), E>,
) -> Result<(), E> {
    let stride = width * bytes;
    let stored = |y: usize| &data[y * stride..][..stride];
    let mirrored = |row: &[u8], out: &mut [u8]| {
        for (out, pixel) in out
            .chunks_exact_mut(bytes)
            .zip(row.chunks_exact(bytes).rev())
        {
            out.copy_from_slice(pixel);
        }
    };
    match orientation {
        2..=4 => {
            let mut row = vec![0u8; if orientation == 4 { 0 } else { stride }];
            for i in 0..height {
                let y = if orientation == 2 { i } else { height - 1 - i };
                if orientation == 4 {
                    push(stored(y))?;
                } else {
                    mirrored(stored(y), &mut row);
                    push(&row)?;
                }
            }
            Ok(())
        }
        5..=8 => {
            // Upright row `y` is stored column `sx`; its pixel `x` is
            // stored row `sy`.
            let flip_x = matches!(orientation, 6 | 7);
            let flip_y = matches!(orientation, 7 | 8);
            let row_len = height * bytes;
            let mut block = vec![0u8; ROW_BLOCK.min(width) * row_len];
            for y0 in (0..width).step_by(ROW_BLOCK) {
                let rows = ROW_BLOCK.min(width - y0);
                let column = |k: usize| {
                    let y = y0 + k;
                    if flip_y { width - 1 - y } else { y }
                };
                for sy in 0..height {
                    let src = stored(sy);
                    let x = if flip_x { height - 1 - sy } else { sy };
                    for k in 0..rows {
                        let sx = column(k);
                        block[k * row_len + x * bytes..][..bytes]
                            .copy_from_slice(&src[sx * bytes..][..bytes]);
                    }
                }
                for row in block.chunks_exact(row_len).take(rows) {
                    push(row)?;
                }
            }
            Ok(())
        }
        _ => (0..height).try_for_each(|y| push(stored(y))),
    }
}

/// What `start` makes for the upright size, given every upright row by
/// `push`, top first, as `decode` hands over the rows of the `stored` picture
/// of packed `bytes`-byte pixels.
///
/// Upright rows are the stored rows, mirrored for orientation 2: each goes
/// straight on, and no whole source exists. Orientations 3 to 8 need the last
/// stored row first, so those are held as they come, without an upright copy;
/// `start` is called after that decode, so what it makes is never beside the
/// decoder.
#[cfg(feature = "codecs")]
pub(crate) fn feed_upright_rows<T>(
    stored: (u32, u32),
    bytes: usize,
    orientation: u16,
    decode: impl FnOnce(&mut dyn FnMut(&[u8]) -> ImageResult<()>) -> ImageResult<()>,
    start: impl FnOnce((u32, u32)) -> ImageResult<T>,
    push: impl Fn(&mut T, &[u8]) -> ImageResult<()>,
) -> ImageResult<T> {
    let upright = upright_size(stored, orientation);
    if (3..=8).contains(&orientation) {
        let stored = (stored.0 as usize, stored.1 as usize);
        let mut pixels = Vec::with_capacity(stored.0 * stored.1 * bytes);
        decode(&mut |row| {
            pixels.extend_from_slice(row);
            Ok(())
        })?;
        let mut made = start(upright)?;
        for_each_upright_row(&pixels, stored, bytes, orientation, |row| {
            push(&mut made, row)
        })?;
        return Ok(made);
    }
    let mut made = start(upright)?;
    let mut mirrored = Vec::new();
    decode(&mut |row| {
        if orientation != 2 {
            return push(&mut made, row);
        }
        mirrored.clear();
        for pixel in row.chunks_exact(bytes).rev() {
            mirrored.extend_from_slice(pixel);
        }
        push(&mut made, &mirrored)
    })?;
    Ok(made)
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
                #[allow(clippy::needless_range_loop)]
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
