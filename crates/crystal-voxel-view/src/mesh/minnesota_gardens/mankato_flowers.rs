//! Mankato flower plots remaining after the valley streets are installed.
//! Four dormant flower phases in every complete all-FLOOR plot.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use crate::mesh::{SurfaceMeshData, append_quad_colors};

/// A low brass socket in the planks. This stays fixed while the stems sway.
pub(super) fn planter(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, winter: bool) {
    let soil = if winter { [0.68, 0.77, 0.84, 1.] } else { [0.097, 0.043, 0.023, 1.] };
    let lip = if winter { [0.87, 0.90, 0.92, 1.] } else { [0.86, 0.53, 0.17, 1.] };
    let edge = [0.26, 0.132, 0.046, 1.];
    let at = |step: i32, radius: f32, y: f32| {
        let (s, c) = (TAU * step as f32 / 16.).sin_cos();
        (root + Vec3::new(c * radius, y, s * radius) * unit).to_array()
    };
    for i in 0..8 {
        let a = 2 * i;
        let b = a + 2;
        append_quad_colors(
            mesh,
            [at(a, 0., 0.009), at(b, 0.31, 0.009), at(a + 1, 0.31, 0.009), at(a, 0.31, 0.009)],
            Vec3::Y.to_array(),
            [[0.; 2]; 4],
            [soil; 4],
        );
        for j in [a, a + 1] {
            for (r, y, c, outer, top, tint) in [
                (0.31, 0.009, edge, 0.34, 0.026, lip),
                (0.34, 0.026, lip, 0.38, 0.019, lip),
                (0.38, 0.019, edge, 0.401, 0., edge),
            ] {
                append_quad_colors(
                    mesh,
                    [at(j, r, y), at(j + 1, r, y), at(j + 1, outer, top), at(j, outer, top)],
                    Vec3::Y.to_array(),
                    [[0.; 2]; 4],
                    [c, c, tint, tint],
                );
            }
        }
    }
}

pub(super) fn native_bed(
    map: &str,
    bank: &str,
    block: u16,
    glyph: u16,
    p: [i32; 2],
    phase: [u8; 2],
) -> bool {
    if map != "MnMankato"
        || bank != "johto"
        || block != 4
        || glyph != 3
        || !matches!(phase, [1, 1] | [3, 1] | [0, 2] | [2, 2])
        || p.map(|v| v.rem_euclid(4) as u8) != phase
    {
        return false;
    }
    let [x, y] = p.map(|v| v.div_euclid(4));
    match y {
        3 => x == 16,
        4 => matches!(x, 3 | 7),
        5 => x == 9,
        7 => matches!(x, 4 | 10 | 14 | 18),
        10 => x == 20,
        12 => x == 14,
        13 => x == 6,
        14 => x == 13,
        15 => matches!(x, 2 | 6 | 7 | 16 | 19),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_valley_bed_keeps_four_flower_roots() {
        let mut count = 0;
        for y in -4i32..76 {
            for x in -4i32..100 {
                let p = [x, y];
                let phase = p.map(|v| v.rem_euclid(4) as u8);
                if native_bed("MnMankato", "johto", 4, 3, p, phase) {
                    count += 1;
                    assert!(!native_bed("MnR02C00R00", "johto", 4, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 4, 5, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 1, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto_modern", 4, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 4, 3, p, [0, 0]));
                }
            }
        }
        assert_eq!(count, 17 * 4);
    }
}
