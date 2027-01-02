//! Straight and premultiplied alpha, converted in place on packed RGBA8.

/// Multiply each RGBA pixel's colour by its alpha, in place.
pub fn premultiply(out: &mut [u8]) {
    for pixel in out.as_chunks_mut::<4>().0.iter_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

/// Divide each premultiplied RGBA pixel's colour by its alpha, in place.
pub fn demultiply(out: &mut [u8]) {
    for pixel in out.as_chunks_mut::<4>().0.iter_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            // Fully transparent colour has no value to recover: zero.
            *channel = (u32::from(*channel) * 255 + alpha / 2)
                .checked_div(alpha)
                .map_or(0, |value| value.min(255)) as u8;
        }
    }
}
