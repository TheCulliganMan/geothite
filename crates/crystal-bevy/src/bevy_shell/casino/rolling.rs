//! The ball is lit from the upper left of the cabinet. Only the seam and
//! hemisphere colors rotate, so the reflection stays on the curved shell.

use std::f32::consts::TAU;

use super::Screen;

/// Draw a seven-pixel ball centered at (x, y). One clockwise turn is 256
/// steps, starting with the red hemisphere above a horizontal seam.
pub(super) fn paint(lcd: &mut Screen, x: usize, y: usize, angle: u8) {
    let (sin, cos) = (f32::from(angle) * (TAU / 256.)).sin_cos();
    for dy in -3i16..=3 {
        for dx in -3i16..=3 {
            let radius_squared = dx * dx + dy * dy;
            if radius_squared > 10 {
                continue;
            }
            let Some(px) = x.checked_add_signed(dx as isize).filter(|&x| x < 160) else {
                continue;
            };
            let Some(py) = y.checked_add_signed(dy as isize).filter(|&y| y < 144) else {
                continue;
            };
            let seam = f32::from(dy) * cos - f32::from(dx) * sin;
            let light = dx + dy;
            let color = if radius_squared == 0 {
                [255; 3]
            } else if radius_squared == 1 || radius_squared > 5 || seam.abs() <= 0.55 {
                [23, 17, 49]
            } else if (dx, dy) == (-1, -2) {
                [255, 255, 241]
            } else if seam < 0. {
                match light {
                    ..=-2 => [255, 133, 102],
                    -1..=0 => [250, 42, 64],
                    _ => [182, 21, 58],
                }
            } else {
                match light {
                    ..=0 => [255, 255, 241],
                    1..=2 => [180, 229, 253],
                    _ => [99, 138, 196],
                }
            };
            lcd.rect(px, py, 1, 1, color);
        }
    }
}
