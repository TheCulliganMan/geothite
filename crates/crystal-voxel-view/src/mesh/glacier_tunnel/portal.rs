//! Dressed stone at the four bends of the Glacier Line. The track datum
//! and the inside of the arch are common to all four entrances.

use super::{COPING, DECK, GRANITE, PI, SHADE, SurfaceMeshData, Vec3, block, face};
use crate::city_lights;

const SPRING: f32 = DECK + 2.7;
const MORTAR: [f32; 3] = [0.15, 0.154, 0.16];
const LIMESTONE: [f32; 3] = [0.84, 0.74, 0.56];

fn panel([w, e, lo, hi]: [f32; 4], z: f32) -> [Vec3; 4] {
    [(w, lo), (e, lo), (e, hi), (w, hi)].map(|(x, y)| Vec3::new(x, DECK + y, z))
}

// Four sloping edge cuts catch the light separately. The continuous wall
// behind the joints closes the back of every stone, including the wedges.
fn ashlar(out: &mut SurfaceMeshData, base: [Vec3; 4], depth: f32, ink: [f32; 3]) {
    let center = (base[0] + base[1] + base[2] + base[3]) * 0.25;
    let front = base.map(|p| p.lerp(center, 0.11).with_z(depth));
    face(out, front, ink, 1.);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let light = (base[j].x - base[i].x) / base[j].distance(base[i]);
        face(
            out,
            [base[i], base[j], front[j], front[i]],
            ink,
            0.67 - 0.43 * light,
        );
    }
}

fn arch(out: &mut SurfaceMeshData) {
    // Keep the original nine chords on a two-cell radius right through
    // the lining. Only the outer edges project beyond the jambs.
    let ring = |n: i32, radius: f32, z| {
        let (s, c) = (n as f32 * PI / 9.).sin_cos();
        Vec3::new(radius * c, SPRING + radius * s, z)
    };
    for i in 0..9 {
        let [a, b] = [i, i + 1].map(|n| ring(n, 2., 0.04));
        let [c, d] = [i, i + 1].map(|n| ring(n, 2.7, 0.04));
        face(out, [a, b, b.with_z(-2.4), a.with_z(-2.4)], SHADE, 1.);
        let cap = |p: Vec3| p.with_y(DECK + 5.44);
        face(out, [c, cap(c), cap(d), d], GRANITE, 0.74);
        let (z, ink) = match i {
            4 => (0.6, [1., 0.49, 0.072]),
            1 | 3 | 5 | 7 => (0.32, COPING),
            _ => (0.36, LIMESTONE),
        };
        ashlar(out, [a, c, d, b], z, ink);
    }
    // Dark bronze lozenge and gilt center on the projecting keystone.
    for (radius, z, ink) in [(0.24, 0.61, SHADE), (0.13, 0.62, [1., 0.89, 0.46])] {
        let cut = [Vec3::X, Vec3::Y, Vec3::NEG_X, Vec3::NEG_Y]
            .map(|axis| Vec3::new(0., DECK + 5.01, z) + axis * radius);
        face(out, cut, ink, 1.);
    }
}

fn lantern(out: &mut SurfaceMeshData, x: f32) {
    let lamp = |width, lo, hi, depth| [x - width, x + width, DECK + lo, DECK + hi, 0.24, depth];
    block(out, lamp(0.34, 2.77, 3.71, 0.54), SHADE);
    block(out, lamp(0.43, 3.63, 3.76, 0.69), [0.105, 0.082, 0.056]);
    let first = out.positions.len();
    block(out, lamp(0.224, 2.91, 3.56, 0.61), [1., 0.66, 0.13]);
    city_lights::mark_window(out, first..out.positions.len(), first, false);
}

fn pier(out: &mut SurfaceMeshData, side: f32) {
    let edge = |a: f32, b: f32| if side < 0. { (-b, -a) } else { (a, b) };
    let (w, e) = edge(2., 4.);
    block(out, [w, e, DECK - 0.1, DECK + 5.45, -4., 0.], MORTAR);
    // Recessed wall between the arch and the outer buttress.
    let (w, e) = edge(2.66, 3.22);
    face(out, panel([w, e, -0.1, 5.4], 0.02), GRANITE, 0.89);
    let (w, e) = edge(2., 2.7);
    for (row, ink) in [COPING, LIMESTONE, COPING, LIMESTONE, COPING]
        .into_iter()
        .enumerate()
    {
        let y = -0.1 + row as f32 * 0.56;
        ashlar(out, panel([w, e, y, y + 0.55], 0.), 0.34, ink);
    }
    // Large footing blocks continue down past the stringcourse to the
    // forest floor. Shorter stones above carry a pair of iron lanterns.
    let (w, e) = edge(3.08, 3.98);
    for (lo, hi, ink) in [
        (-DECK, -2.2, GRANITE),
        (-2.2, -0.58, [0.43, 0.37, 0.30]),
        (-0.14, 1.13, [0.50, 0.42, 0.33]),
        (1.13, 2.42, [0.42, 0.35, 0.29]),
        (2.69, 4.08, [0.55, 0.46, 0.36]),
        (4.08, 5.32, [0.45, 0.39, 0.31]),
    ] {
        ashlar(out, panel([w, e, lo, hi], 0.11), 0.31, ink);
    }
    let (w, e) = edge(2., 4.08);
    block(
        out,
        [w, e, DECK + 2.42, SPRING + 0.06, 0.03, 0.46],
        LIMESTONE,
    );
    lantern(out, 3.53 * side);
}

pub(super) fn masonry(out: &mut SurfaceMeshData) {
    block(out, [-4., 4., -0.75, DECK - 0.05, -4., 0.1], GRANITE);
    block(out, [-4.2, 4.2, DECK - 0.6, DECK - 0.15, -3., 0.42], COPING);
    block(
        out,
        [-4., 4., DECK - 0.1, DECK + 5.7, -6., -2.4],
        [0.009, 0.015, 0.023],
    );
    block(out, [-4., 4., DECK + 4.8, DECK + 5.7, -4., -0.02], GRANITE);
    for side in [-1., 1.] {
        pier(out, side);
    }
    arch(out);
    // A continuous shadow reveal under the overhanging stone cap.
    block(
        out,
        [-4.05, 4.05, DECK + 5.31, DECK + 5.54, -3., 0.32],
        SHADE,
    );
    block(
        out,
        [-4.21, 4.21, DECK + 5.5, DECK + 5.82, -4., 0.5],
        LIMESTONE,
    );
    for side in [-1., 1.] {
        let x = 3.53 * side;
        block(
            out,
            [x - 0.57, x + 0.57, DECK + 5.78, DECK + 6.03, -0.92, 0.42],
            COPING,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ENTRANCES, GridGeometry, IVec2, TerrainMeshData, append};
    use super::{DECK, SurfaceMeshData, Vec3, city_lights, masonry};

    #[test]
    fn portal_keeps_the_original_clearance_within_the_mesh_budget() {
        let mut out = SurfaceMeshData::default();
        masonry(&mut out);
        assert!(out.quad_count() <= 300);
        assert!(
            out.normals
                .iter()
                .all(|&n| Vec3::from_array(n).is_normalized())
        );
        for &[x, y, z] in &out.positions {
            if z > -2.4 && y >= DECK {
                let rise = (y - DECK - 2.7).max(0.);
                assert!(x.hypot(rise) >= 1.99, "obstructed bore at {x},{y},{z}");
            }
        }
    }

    #[test]
    fn portal_lanterns_point_outward_after_all_four_entrances_are_placed() {
        let mut mesh = TerrainMeshData::default();
        let start = IVec2::new(112, -48);
        let grid = GridGeometry {
            width: 120,
            height: 32,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: start.x as f32 * 8.,
            origin_z: start.y as f32 * 8.,
        };
        append(&mut mesh, start, &grid);
        let lights = city_lights::collect(&mesh.solid);
        assert_eq!(lights.len(), ENTRANCES.len() * 2);
        for (x, z, forward) in ENTRANCES {
            let center = Vec3::new(4. * x, DECK + 3.235, 4. * z);
            for offset in [-3.53, 3.53] {
                let glass = center + Vec3::Y.cross(forward) * offset + forward * 0.61;
                // The area-light collector biases the emitter half a world
                // unit away from the pane to avoid lighting the glass itself.
                let expected = glass * 8. + forward * 0.5;
                assert!(lights.iter().any(|light| {
                    light.direction.truncate() == forward
                        && light.position.truncate().distance(expected) < 0.001
                }));
            }
        }
    }
}
