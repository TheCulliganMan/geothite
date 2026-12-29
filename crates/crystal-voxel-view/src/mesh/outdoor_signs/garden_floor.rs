//! One authentic Winona garden notice, on pale compacted sand rather than
//! a disconnected rectangle of brickwork. Only its complete native block
//! authorizes this change; the neighboring limestone path stays unchanged.
use super::*;
use crate::mesh::new_bark::{GroundMaterial, minnesota_landscape};

pub(super) fn complete(
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    claimed: &[bool],
) -> bool {
    p.column + 4 <= g.width
        && p.row + 4 <= g.height
        && (0..4).all(|r| {
            (0..4).all(|c| {
                let i = (p.row + r) * g.width + p.column + c;
                let t = cells[i];
                let s = &t.source;
                !claimed[i]
                    && ((c < 2 && r < 2)
                        || (!t.priority
                            && s.tileset_id.as_ref() == "johto"
                            && s.metatile_id == 0x45
                            && s.subtile_column as usize == c
                            && s.subtile_row as usize == r
                            && s.tile_index == 6
                            && matches!(
                                shape_for_source_on_map("MnWinona", s),
                                CellShape::Flat | CellShape::PlaneAt { height: 0. }
                            )))
            })
        })
}

fn color(x: f32, z: f32, snow: bool, lawn: [f32; 3]) -> [f32; 4] {
    let wave = (x * 5.1 + z * 2.7).sin() * 0.10;
    // The west and south sides meet the actual green plot, while the east
    // and north face authentic limestone path edges. No new curb/grid.
    let edge = (x.min(4. - z) + wave).clamp(0., 0.66) / 0.66;
    let t = edge * edge * (3. - 2. * edge);
    let grain = (x * 11.2 + z * 13.7).sin() * (x * 7.3 - z * 9.6).cos() * 0.021;
    let sand = if snow {
        [0.81, 0.86, 0.89]
    } else {
        [0.74, 0.65, 0.49]
    };
    let a = std::array::from_fn::<_, 3, _>(|i| lawn[i] * (1. - t) + (sand[i] + grain) * t);
    [a[0], a[1], a[2], 1.]
}

pub(super) fn cell(out: &mut SurfaceMeshData, b: [f32; 4], col: usize, row: usize, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let palette =
        minnesota_landscape::Palette::for_ground("MnWinona", Some(snow)).expect("Winona ground");
    let ink = |x: f32, z: f32| {
        let x = x + col as f32;
        let z = z + row as f32;
        color(
            x,
            z,
            snow,
            palette.pigment(GroundMaterial::Lawn, [24. + x, 20. + z], 0.),
        )
    };
    for row in 0..4 {
        for col in 0..4 {
            let x = col as f32 * 0.25;
            let z = row as f32 * 0.25;
            let p = [[x, z], [x, z + 0.25], [x + 0.25, z + 0.25], [x + 0.25, z]];
            append_quad_colors(
                out,
                p.map(|q| [w + q[0] * u, 0., n + q[1] * v]),
                [0., 1., 0.],
                [crate::scenery_finish::ATLAS_PAINT_UV; 4],
                p.map(|q| ink(q[0], q[1])),
            );
        }
    }
}

pub(super) fn append_remainder(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    claimed: &mut [bool],
) {
    for row in 0..4 {
        for col in 0..4 {
            if col < 2 && row < 2 {
                continue;
            }
            let i = (p.row + row) * g.width + p.column + col;
            cell(
                &mut mesh.solid,
                g.bounds(p.column + col, p.row + row).into(),
                col,
                row,
                p.snow,
            );
            claimed[i] = true;
            mesh.authored_cells[i] = Some("northstar/winona-garden-notice-sand");
        }
    }
}

#[cfg(test)]
#[test]
fn native_notice_has_pale_sand_and_organic_green_verges() {
    let lawn = [0.28, 0.53, 0.18];
    let snow = [0.84, 0.92, 0.95];
    let center = color(2., 2., false, lawn);
    let west = color(0., 2., false, lawn);
    let south = color(2., 4., false, lawn);
    assert!(center[0] > 0.70 && center[2] > 0.44);
    assert!(west[1] > west[0] && south[1] > south[0]);
    assert!(color(2., 2., true, snow)[2] > 0.82);
    let mut a = SurfaceMeshData::default();
    let mut b = SurfaceMeshData::default();
    cell(&mut a, [0., 8., 0., 8.], 1, 1, false);
    cell(&mut b, [0., 8., 0., 8.], 1, 1, true);
    assert_eq!(a.positions, b.positions);
    assert_ne!(a.colors, b.colors);
    assert_eq!(a.indices, b.indices);
    assert!(a.positions.iter().all(|p| p[1] == 0.));
}
