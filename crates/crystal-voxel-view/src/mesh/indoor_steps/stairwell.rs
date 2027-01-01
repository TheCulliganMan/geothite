//! North-facing timber stairs. The warp is the level foot of the stairs.
//! The flight and the upper landing run back into the wall thickness and
//! the space beyond the playable room, never out into the approach aisle.
use super::{GridGeometry, TerrainMeshData, architecture_box};
use crate::mesh::housewares;
use crate::scenery_finish::ATLAS_PAINT_UV;

const WALNUT: [f32; 3] = [0.15, 0.055, 0.033];
const OAK: [f32; 3] = [0.45, 0.19, 0.075];
const MAPLE: [f32; 3] = [0.82, 0.46, 0.19];
const GOLD: [f32; 3] = [0.97, 0.64, 0.20];
const PLASTER: [f32; 3] = [0.74, 0.57, 0.38];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    west: f32,
    north: f32,
    wall: f32,
) {
    let unit = housewares::unit(grid);
    let first = mesh.solid.positions.len();
    let mut block = |[a, b, h, k, c, d]: [f32; 6], paint| {
        architecture_box(
            &mut mesh.solid,
            [
                west + unit.x * a,
                west + unit.x * b,
                unit.y * h,
                unit.y * k,
                north + unit.z * c,
                north + unit.z * d,
            ],
            paint,
        );
    };
    // A full tread clears the centre of the warp. Twelve low risers reach
    // the floor above. The landing turns west, behind the kitchen or hall.
    const RUN: f32 = 2.4;
    const RISE: f32 = 1.75;
    const FOOT: f32 = 7.;
    const TOP: f32 = FOOT - RUN * 12.;
    const HEIGHT: f32 = RISE * 12.;
    const BACK: f32 = TOP - 12.;
    block([0., 16., 0., 0.24, FOOT, 16.], OAK);
    block([0., 16., 0.24, 0.31, 14.9, 16.], MAPLE);
    for i in 0..12 {
        let z = FOOT - i as f32 * RUN;
        let h = (i + 1) as f32 * RISE;
        let light = 1. - i as f32 * 0.041;
        block([0., 16., 0., h - 0.44, z - RUN, z], OAK.map(|v| v * light));
        block(
            [0., 16., h - 0.44, h, z - RUN, z + 0.17],
            MAPLE.map(|v| v * light),
        );
    }
    block([-14., 16., 0., HEIGHT, BACK, TOP], OAK);
    for i in 0..4 {
        let start = BACK + i as f32 * 3.;
        block(
            [-14., 16., HEIGHT, HEIGHT + 0.08, start, start + 2.9],
            MAPLE.map(|v| v * 0.55),
        );
    }

    // The casing is open at the top, like the other cutaway room walls.
    // Keep the west return clear above the head of the stairs.
    for (lo, hi, start) in [(-1.9, 0., TOP), (16., 17.9, BACK)] {
        block([lo, hi, 0., 31., start, 16.], PLASTER);
        block([lo, hi, 31., 32., start, 16.], WALNUT);
        block([lo - 0.18, hi + 0.18, 0., 31., 15.7, 16.7], WALNUT);
        block([lo + 0.5, hi - 0.5, 0., 30., 16.7, 16.96], OAK);
        block([lo - 0.2, hi + 0.2, 29.7, 30.5, 16.7, 17.1], MAPLE);
    }
    block([-14., 17.9, 0., 31., BACK - 2., BACK], PLASTER);
    block([-14., 17.9, 31., 32., BACK - 2., BACK], WALNUT);
    block([-14., 16., HEIGHT, HEIGHT + 1.2, BACK, BACK + 0.4], WALNUT);
    block([-14., -1.9, 0., 31., TOP, TOP + 1.9], PLASTER);
    block([-14., -1.9, 31., 32., TOP, TOP + 1.9], WALNUT);
    block([-14., -1.9, 0., 31., TOP + 1.9, wall - 3.], OAK);
    block([-14., -1.9, 31., 32., TOP + 1.9, wall - 3.], WALNUT);
    // Warm rectangular light at the landing, with a turned brass foot.
    block([5.4, 10.6, 23.2, 29.5, BACK, BACK + 0.5], WALNUT);
    block(
        [6., 10., 24., 28.9, BACK + 0.5, BACK + 1.2],
        [1., 0.81, 0.42],
    );
    block([5.6, 10.4, 23.8, 24.4, BACK + 0.6, BACK + 1.45], GOLD);
    // One continuous handrail, with brackets at either end. The clear
    // width between the rail and the opposite wall is over 14 pixels.
    for z in [FOOT, TOP + 1.] {
        let y = 8. + (FOOT - z) * RISE / RUN;
        block([14.8, 16., y - 1.3, y, z - 0.46, z + 0.46], GOLD);
    }
    let rail = mesh.solid.positions.len();
    architecture_box(
        &mut mesh.solid,
        [14.35, 15.6, 8., 9., TOP, FOOT + 1.],
        WALNUT,
    );
    for [x, y, z] in &mut mesh.solid.positions[rail..] {
        *x = west + *x * unit.x;
        *y = (*y + (FOOT - *z) * RISE / RUN) * unit.y;
        *z = north + *z * unit.z;
    }
    for normal in &mut mesh.solid.normals[rail..] {
        if normal[1] != 0. {
            let scale = normal[1] / RUN.hypot(RISE);
            *normal = [0., RUN * scale, RISE * scale];
        }
    }
    mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
}
