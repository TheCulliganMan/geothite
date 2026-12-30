//! The steel walking strips on the native Duluth lift and masonry courses
//! under the adjoining districts. All pieces share the original floor plane.

use super::{Color, SurfaceMeshData};
use crate::mesh::append_solid_quad;

/// Select materials by the street they belong to. Keep the compass and
/// other public inlays in their existing, unbroken field of bluestone.
pub(super) fn stone([x, z]: [i32; 2]) -> Option<(Color, bool)> {
    let block = (x.div_euclid(4), z.div_euclid(4));
    Some(match block {
        // Lincoln Park. Rust-colored pavers meet the large mill thresholds.
        (1..=14, 12..=31) => ([0.474, 0.272, 0.196], true),
        // The lookout, reading hall and hostel share a sunlit crest.
        (2..=58, 2..=10) => ([0.592, 0.501, 0.403], false),
        // Seawall paths carry a close, blue-green running bond.
        (48..=59, 11..=31) | (15..=45, 27..=32) => ([0.276, 0.406, 0.411], true),
        // Pale sandstone on the spit, darker freight yards by the slips.
        (39..=61, 33..=44) => ([0.641, 0.516, 0.363], false),
        (2..=14, 32..=42) => ([0.359, 0.336, 0.325], true),
        _ => return None,
    })
}

struct Plate<'a> {
    mesh: &'a mut SurfaceMeshData,
    bounds: [f32; 4],
    level: f32,
    frost: f32,
}

impl Plate<'_> {
    fn panel(&mut self, x: [f32; 2], z: [f32; 2], color: Color) {
        let [west, east, north, south] = self.bounds;
        let [w, e] = x.map(|t| west + (east - west) * t);
        let [n, s] = z.map(|t| north + (south - north) * t);
        let [r, g, b] = super::mix(color, [0.78, 0.85, 0.91], self.frost);
        let y = self.level;
        append_solid_quad(
            self.mesh,
            [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
            [0., 1., 0.],
            [r, g, b, 1.],
        );
    }
}

/// Fit the four traversable subtile rows between the lattice foundations.
/// The raised shoulders at the sides of the span remain separate models.
pub(super) fn deck(
    mesh: &mut SurfaceMeshData,
    bounds: [f32; 4],
    level: f32,
    [x, z]: [i32; 2],
    frost: f32,
) -> bool {
    if !(128..144).contains(&x) || !(102..106).contains(&z) {
        return false;
    }
    const SEAM: Color = [0.052, 0.082, 0.11];
    const STEEL: Color = [0.252, 0.331, 0.38];
    const EDGE: Color = [0.511, 0.56, 0.554];
    const BRASS: Color = [0.901, 0.531, 0.087];
    let mut plate = Plate { mesh, bounds, level, frost };
    let north = z < 104;
    let row = |a: f32, b: f32| if north { [a, b] } else { [1. - b, 1. - a] };
    // Outer walk with a brass rubbing strip, then the drains. The slot
    // bottoms and the steel between them partition the cell exactly.
    if z == 102 || z == 105 {
        plate.panel([0., 1.], row(0., 0.12), STEEL);
        plate.panel([0., 1.], row(0.12, 0.195), BRASS);
        plate.panel([0., 1.], row(0.195, 0.24), SEAM);
        for i in 0..4 {
            let at = i as f32 * 0.25;
            plate.panel([at, at + 0.108], row(0.24, 0.53), SEAM);
            plate.panel([at + 0.108, at + 0.25], row(0.24, 0.53), STEEL);
        }
        plate.panel([0., 1.], row(0.53, 0.607), EDGE);
        plate.panel([0., 1.], row(0.607, 0.642), SEAM);
        plate.panel([0., 0.041], row(0.642, 1.), SEAM);
        plate.panel([0.041, 1.], row(0.642, 1.), STEEL);
    } else {
        // Heavier joints on each bank and narrow, alternating tread plates.
        for i in 0..2 {
            let a = i as f32 * 0.5;
            let expansion = (x == 128 && i == 0) || (x == 143 && i == 1);
            let joint = a + if expansion { 0.105 } else { 0.029 };
            let paint = if (x + i) % 2 == 0 {
                [0.342, 0.426, 0.467]
            } else {
                [0.299, 0.373, 0.425]
            };
            plate.panel([a, joint], row(0., 1.), SEAM);
            plate.panel([joint, joint + 0.037], row(0., 1.), if expansion { BRASS } else { EDGE });
            plate.panel([joint + 0.037, a + 0.5], row(0., 0.962), paint);
            plate.panel([joint + 0.037, a + 0.5], row(0.962, 1.), STEEL);
        }
    }
    true
}
