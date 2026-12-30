pub(super) fn round_corners(pixels: &mut [u8], width: usize, height: usize, radius: f32) {
    if width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(pixels.len()) {
        return;
    }
    let extent = (radius.ceil() as usize).min(width.min(height) / 2);
    for y in 0..extent {
        for x in 0..extent {
            let dx = radius - x as f32 - 0.5;
            let dy = radius - y as f32 - 0.5;
            let coverage = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
            if coverage >= 1. {
                continue;
            }
            for row in [y, height - 1 - y] {
                for col in [x, width - 1 - x] {
                    let alpha = &mut pixels[(row * width + col) * 4 + 3];
                    *alpha = (*alpha as f32 * coverage).round() as u8;
                }
            }
        }
    }
}
