//! Fittings on the raised tops in the Echoes rooms. Each prop needs a
//! complete source surface. The original art remains the tabletop and
//! continues to own the support height, interaction and collision.

use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::modeled_interiors::architecture_box as block;
use crate::mesh::{GridGeometry, SurfaceMeshData, append_solid_quad};
use crate::profile::CellShape;

type Paint = [f32; 3];

const WALNUT: Paint = [0.137, 0.036, 0.017];
const OAK: Paint = [0.49, 0.203, 0.067];
const HONEY: Paint = [0.78, 0.411, 0.133];
const BRASS: Paint = [0.95, 0.57, 0.125];
const ENAMEL: Paint = [0.029, 0.22, 0.226];
const CREAM: Paint = [0.984, 0.818, 0.557];
const BLUE: Paint = [0.045, 0.114, 0.24];
const BERRY: Paint = [0.47, 0.033, 0.042];

pub(super) fn append(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    authored_cells: &[Option<&'static str>],
    grid: &GridGeometry,
) {
    // Origins and sizes are in the source drawing's 8px cells. A room
    // outside this list never incurs a grid walk.
    let (sheet, x, y, width, depth, level) = match frame.map_id.as_ref() {
        "MnWinonaHome1F" => ("mn_echo_kitchen", 10, 6, 4, 4, 6.),
        "MnR01Farmhouse" => ("mn_echo_farm", 10, 10, 4, 4, 6.),
        "MnWinonaHome2F" => ("mn_echo_loft", 8, 8, 4, 2, 7.5),
        "MnBoundaryWatersSurveyShelter" => ("mn_echo_shelter", 4, 18, 4, 2, 7.5),
        "MnBrainerdRangerStation" => ("mn_echo_ranger", 4, 18, 4, 2, 7.5),
        "MnDuluthHarborWorkshop" => ("mn_echo_harbor", 24, 14, 4, 2, 7.5),
        "MnGrandRapidsSurveyDepot" => ("mn_echo_depot", 12, 10, 4, 2, 7.5),
        _ => return,
    };
    if grid.width * grid.height != cells.len() || cells.len() != shapes.len() || cells.len() != authored_cells.len() {
        return;
    }
    let place = |out: &mut SurfaceMeshData, x: i32, y: i32, w: usize, d: usize, h: f32| {
        let (Ok(c), Ok(r)) = (
            usize::try_from(x - frame.grid_origin.x),
            usize::try_from(y - frame.grid_origin.y),
        ) else {
            return;
        };
        if c + w > grid.width || r + d > grid.height {
            return;
        }
        for j in 0..d {
            for i in 0..w {
                let k = (r + j) * grid.width + c + i;
                let s = &cells[k].source;
                // A complete source-authenticated room relief owns its physical prop.
                // Do not double-stack the legacy generic fitting on top of it.
                if authored_cells[k] == Some("northstar/room-relief")
                    || s.tileset_id.as_ref() != sheet
                    || usize::from(s.subtile_column) != (x as usize + i) % 4
                    || usize::from(s.subtile_row) != (y as usize + j) % 4
                    || !matches!(shapes[k], CellShape::RaisedTop { height, .. } if height == h)
                {
                    return;
                }
            }
        }
        let start = out.positions.len();
        if d == 2 {
            study(out);
        } else if w == 2 {
            island(out, cells[r * grid.width + c].source.metatile_id == 0x43);
        } else {
            dining(out, sheet == "mn_echo_farm");
        }
        let (left, _, north, _) = grid.bounds(c, r);
        for [x, y, z] in &mut out.positions[start..] {
            *x = left + *x * grid.tile_width / 8.;
            *y *= grid.tile_height / 8.;
            *z = north + *z * grid.tile_height / 8.;
        }
    };
    place(out, x, y, width, depth, level);
    if sheet == "mn_echo_kitchen" {
        place(out, 6, 4, 2, 4, 7.5);
    }
}

// A short turned profile produces the rolled rims, hollow interiors and
// tapered bodies. Points run from the outside foot over the rim to the
// centre. Shared rings keep the quads planar and seams closed.
fn pottery(out: &mut SurfaceMeshData, [x, z]: [f32; 2], profile: &[(f32, f32, Paint)]) {
    const DIAGONAL: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const RING: [[f32; 2]; 8] = [
        [1., 0.],
        [DIAGONAL, DIAGONAL],
        [0., 1.],
        [-DIAGONAL, DIAGONAL],
        [-1., 0.],
        [-DIAGONAL, -DIAGONAL],
        [0., -1.],
        [DIAGONAL, -DIAGONAL],
    ];
    for pair in profile.windows(2) {
        let (r, h, paint) = pair[0];
        let (s, k, _) = pair[1];
        let [red, green, blue] = paint;
        for i in 0..8 {
            let a = RING[i];
            let b = RING[(i + 1) % 8];
            let p =
                |d: [f32; 2], radius: f32, y| Vec3::new(x + d[0] * radius, y, z + d[1] * radius);
            let q = [p(a, r, h), p(a, s, k), p(b, s, k), p(b, r, h)];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
            let q = if s == 0. { [q[0], q[1], q[3], q[0]] } else { q };
            append_solid_quad(
                out,
                q.map(|p| p.to_array()),
                n.to_array(),
                [red, green, blue, 1.],
            );
        }
    }
}

fn mug(out: &mut SurfaceMeshData, x: f32, z: f32, y: f32, color: Paint) {
    pottery(
        out,
        [x, z],
        &[
            (1.25, y, color),
            (1.74, y + 2.92, CREAM),
            (1.41, y + 2.92, CREAM),
            (1.39, y + 2.51, WALNUT),
            (0., y + 2.51, WALNUT),
        ],
    );
    for h in [y + 0.68, y + 2.24] {
        block(
            out,
            [x + 1.2, x + 2.66, h, h + 0.48, z - 0.34, z + 0.34],
            color,
        );
    }
    block(
        out,
        [x + 2.38, x + 2.95, y + 0.74, y + 2.61, z - 0.32, z + 0.32],
        color,
    );
}

// Trim projects less than a pixel past the original vertical faces. Leave
// the cap uncovered so all four quarters of a gingham print remain visible.
fn case(out: &mut SurfaceMeshData, w: f32, d: f32, h: f32, edge: Paint) {
    block(
        out,
        [-0.12, w + 0.12, 0.07, h - 0.44, -0.12, d + 0.12],
        WALNUT,
    );
    block(
        out,
        [-0.37, w + 0.37, h - 1.12, h - 0.04, -0.37, d + 0.37],
        edge,
    );
    block(
        out,
        [-0.24, w + 0.24, h - 1.55, h - 1.06, -0.24, d + 0.24],
        HONEY,
    );
    for x in [0., w - 1.67] {
        for z in [0., d - 1.67] {
            block(
                out,
                [x - 0.43, x + 2.1, 0., h - 1.48, z - 0.43, z + 2.1],
                OAK,
            );
        }
    }
    for z in [-0.32, d - 0.08] {
        for x in [2.5, w * 0.5 + 0.39] {
            block(
                out,
                [x, x + w * 0.5 - 2.89, 0.91, h - 1.89, z, z + 0.40],
                OAK,
            );
        }
    }
    for x in [-0.32, w - 0.08] {
        block(out, [x, x + 0.40, 0.91, h - 1.89, 2.61, d - 2.61], OAK);
    }
}

fn dining(out: &mut SurfaceMeshData, farm: bool) {
    case(out, 32., 32., 6., BERRY);
    for i in 0..8 {
        let x = i as f32 * 4.;
        block(
            out,
            [x + 0.05, x + 3.95, 4.04, 5.78, 32.23, 32.62],
            if i % 2 == 0 { CREAM } else { BERRY },
        );
    }
    for (x, z) in [(8., 8.), (24., 24.)] {
        let x = if farm { 32. - x } else { x };
        // Rounded loaves on the two boards and matching soup bowls.
        pottery(
            out,
            [x, z],
            &[
                (3.66, 6., OAK),
                (3.86, 6.7, HONEY),
                (3.04, 8.33, [0.96, 0.60, 0.23]),
                (1.92, 8.71, HONEY),
                (0., 8.82, HONEY),
            ],
        );
        let at = 32. - x;
        pottery(
            out,
            [at, z],
            &[
                (2.01, 6., ENAMEL),
                (3.91, 7.84, CREAM),
                (3.57, 7.91, CREAM),
                (3.17, 7.29, [0.82, 0.199, 0.031]),
                (0., 7.29, HONEY),
            ],
        );
        for (a, b) in [(-1.11, 0.45), (0.25, -1.16), (0.83, 0.75)] {
            block(
                out,
                [at + a, at + a + 0.93, 7.26, 7.59, z + b, z + b + 0.78],
                CREAM,
            );
        }
    }
    mug(out, 14.9, 5., 6., BERRY);
    mug(out, 14.9, 27., 6., ENAMEL);
}

fn island(out: &mut SurfaceMeshData, plain: bool) {
    case(out, 16., 32., 7.5, ENAMEL);
    for x in [-0.49, 15.93] {
        for z in [3., 16.48] {
            block(out, [x, x + 0.56, 1.08, 5.32, z, z + 12.52], ENAMEL);
            block(
                out,
                [x - 0.18, x + 0.74, 3.82, 4.54, z + 4.5, z + 8.14],
                BRASS,
            );
        }
    }
    // The updated stove has its own lidded pot. Older counters instead
    // carry the copper kettle and its bent pouring spout.
    if plain {
        pottery(
            out,
            [7., 8.],
            &[
                (3.46, 7.5, WALNUT),
                (4.21, 8.25, OAK),
                (4.46, 10.71, HONEY),
                (3.13, 12.42, BRASS),
                (2.43, 12.91, ENAMEL),
                (0., 13., BRASS),
            ],
        );
        block(out, [5.95, 8.05, 12.91, 13.98, 7., 9.], WALNUT);
        for x in [2.6, 10.55] {
            block(out, [x, x + 0.85, 10.32, 15.56, 7.5, 8.5], BLUE);
        }
        block(out, [2.6, 11.4, 15.49, 16.44, 7.38, 8.62], BLUE);
        block(out, [10.83, 13.34, 9.56, 11.04, 7.27, 8.73], OAK);
        block(out, [12.36, 13.57, 10.97, 12.4, 7.27, 8.73], HONEY);
    }
    block(out, [1.82, 14.18, 7.5, 8.07, 18.3, 27.5], WALNUT);
    block(out, [2.08, 13.92, 8.07, 8.28, 18.55, 27.25], HONEY);
    mug(out, 5., 22., 8.28, ENAMEL);
    mug(out, 10.28, 23.8, 8.28, BERRY);
}

fn study(out: &mut SurfaceMeshData) {
    case(out, 32., 16., 7.5, ENAMEL);
    for x in [8., 23.] {
        block(out, [x - 1.68, x + 1.68, 3.47, 4.2, 16.13, 16.78], BRASS);
    }
    // Set books along the rear edge of the sketch pad. The writing area
    // stays open. Pencil shafts sit inside the cup's rim.
    for (i, color) in [BERRY, BLUE, ENAMEL].into_iter().enumerate() {
        let y = 7.5 + i as f32 * 1.38;
        let x = 1.35 + (i % 2) as f32;
        block(out, [x, x + 9., y, y + 1.38, 1.1, 6.35], color);
        block(
            out,
            [x + 0.93, x + 8.65, y + 0.25, y + 1.13, 6.15, 6.52],
            CREAM,
        );
    }
    pottery(
        out,
        [27., 4.3],
        &[
            (1.66, 7.5, ENAMEL),
            (2.18, 11.5, BRASS),
            (1.7, 11.5, BLUE),
            (0., 11.12, BLUE),
        ],
    );
    for (x, z, h, color) in [
        (26.28, 4., 16., BERRY),
        (27.37, 3.83, 15., HONEY),
        (27., 5.04, 14.31, CREAM),
    ] {
        block(
            out,
            [x - 0.31, x + 0.31, 11.05, h, z - 0.31, z + 0.31],
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{SurfaceMeshData, Vec3, dining, island, study};

    #[test]
    fn tableware_and_stationery_are_grounded_and_have_finite_normalized_faces() {
        for (width, depth, top) in [(32., 32., 6.), (16., 32., 7.5), (32., 16., 7.5)] {
            let mut out = SurfaceMeshData::default();
            match (width, depth) {
                (32., 32.) => dining(&mut out, false),
                (16., 32.) => island(&mut out, true),
                _ => study(&mut out),
            }
            assert!(out.positions.len() < 4 * 420);
            assert!(out.positions.iter().any(|p| p[1] == 0.));
            assert!(out.positions.iter().any(|p| p[1] > top + 2.5));
            for p in &out.positions {
                // Only shallow edge mouldings sit outside the drawing.
                let inset = if p[1] > top { 0. } else { 0.8 };
                assert!((-inset..=width + inset).contains(&p[0]));
                assert!((-inset..=depth + inset).contains(&p[2]));
                assert!(p[1] >= 0.);
            }
            assert!(
                out.normals
                    .iter()
                    .all(|n| Vec3::from_array(*n).is_normalized())
            );
        }
    }
}
