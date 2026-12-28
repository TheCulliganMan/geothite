//! Glacier Line halls: authentic source floors and overhead rear-platform
//! canopy. No floor is raised, no new post is placed in an access lane, and
//! the existing train body/door/rail model continues to own its source.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad};
use crate::profile::CellShape;
use crystal_render_api::{
    VisualTile, VisualWorldFrame,
    station_hall::{self, Station},
};
fn rgb(c: [u8; 3]) -> [f32; 3] {
    c.map(|x| x as f32 / 255.)
}
fn face(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], y: f32, c: [u8; 3]) {
    let c = rgb(c);
    append_solid_quad(
        out,
        [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
        [0., 1., 0.],
        [c[0], c[1], c[2], 1.],
    );
}
pub(super) fn append_floor_cell(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    let Some(s) = Station::named(&frame.map_id) else {
        return false;
    };
    let source = &t.source;
    if source.tileset_id.as_ref() != "train_station"
        || t.priority
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let Some(f) = station_hall::floor(
        s,
        source.metatile_id,
        source.subtile_column,
        source.subtile_row,
        Some(source.tile_index),
    ) else {
        return false;
    };
    let [x, z] =
        (frame.grid_origin + bevy::math::IVec2::new(t.column as i32, t.row as i32)).to_array();
    let [sx, sz] = s.size();
    if !(0..sx).contains(&x) || !(0..sz).contains(&z) || !station_hall::floor_allowed_at(s, [x, z])
    {
        return false;
    }
    let (w, e, n, ss) = g.bounds(index % g.width, index / g.width);
    let pal = s.palette(f);
    // Four actual disjoint stone bands in each native source cell. Every
    // surface sits at source datum zero; seams never create traversal bumps.
    for j in 0..4 {
        for i in 0..4 {
            let b = [
                w + (e - w) * i as f32 / 4.,
                w + (e - w) * (i + 1) as f32 / 4.,
                n + (ss - n) * j as f32 / 4.,
                n + (ss - n) * (j + 1) as f32 / 4.,
            ];
            let c = pal[station_hall::ink(s, f, x * 8 + i * 2, z * 8 + j * 2)];
            face(&mut mesh.solid, b, 0., c);
        }
    }
    if mesh.authored_cells.len() == g.width * g.height {
        mesh.authored_cells[index] = Some("northstar/station-hall-floor");
    }
    true
}
fn model_box(out: &mut SurfaceMeshData, b: [f32; 6], c: [u8; 3]) {
    let [w, e, y, h, n, s] = b;
    let c = rgb(c);
    for (p, normal, k) in [
        (
            [[w, h, n], [w, h, s], [e, h, s], [e, h, n]],
            [0., 1., 0.],
            1.,
        ),
        (
            [[w, y, s], [e, y, s], [e, h, s], [w, h, s]],
            [0., 0., 1.],
            0.86,
        ),
        (
            [[e, y, n], [w, y, n], [w, h, n], [e, h, n]],
            [0., 0., -1.],
            0.72,
        ),
        (
            [[w, y, n], [w, y, s], [w, h, s], [w, h, n]],
            [-1., 0., 0.],
            0.77,
        ),
        (
            [[e, y, s], [e, y, n], [e, h, n], [e, h, s]],
            [1., 0., 0.],
            0.88,
        ),
    ] {
        append_solid_quad(out, p, normal, [c[0] * k, c[1] * k, c[2] * k, 1.]);
    }
}
fn rear(s: Station) -> &'static [u16] {
    match s {
        Station::Winona => &[0x6d, 0x6e, 0x68, 0x5d, 0x4a, 0x55, 0x4a, 0x49, 0x4a, 0x49],
        Station::StCloud => &[0x52, 0x47, 0x53, 0x54, 0x4a, 0x55, 0x4a, 0x49, 0x4a, 0x49],
        Station::Staples => &[0x67, 0x47, 0x68, 0x5d, 0x4b, 0x49, 0x4a, 0x49, 0x4a],
        Station::DetroitLakes => &[
            0x46, 0x47, 0x48, 0x49, 0x4a, 0x49, 0x4b, 0x49, 0x4a, 0x49, 0x4a, 0x49,
        ],
        Station::UnionDepot => &[
            0x5a, 0x49, 0x5b, 0x5c, 0x5b, 0x5d, 0x4a, 0x49, 0x4b, 0x49, 0x4a, 0x49, 0x4a, 0x49,
            0x4a, 0x49,
        ],
    }
}
fn sign(out: &mut SurfaceMeshData, s: Station, w: f32, e: f32, z: f32, u: f32) {
    let name = s.name().as_bytes();
    let pitch = u * 0.105;
    let width = (name.len() * 4 - 1) as f32 * pitch;
    let c = (w + e) * 0.5;
    let x = c - width * 0.5;
    let y = u * 4.1;
    model_box(
        out,
        [
            x - u * 0.18,
            x + width + u * 0.18,
            y - u * 0.12,
            y + u * 0.68,
            z - u * 0.09,
            z,
        ],
        s.accent(),
    );
    for (i, ch) in name.iter().enumerate() {
        for (r, bits) in station_hall::letter(*ch).iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) == 0 {
                    continue;
                }
                let a = x + (i * 4 + col) as f32 * pitch;
                let v = y + (4 - r) as f32 * pitch;
                model_box(
                    out,
                    [a, a + pitch * 0.80, v, v + pitch * 0.80, z, z + u * 0.012],
                    [247, 231, 191],
                );
            }
        }
    }
}
pub(super) fn append_canopy(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let Some(s) = Station::named(&frame.map_id) else {
        return;
    };
    let origin = frame.grid_origin;
    let Ok(row) = usize::try_from(-origin.y) else {
        return;
    };
    if row + 4 > g.height {
        return;
    }
    let u = g.tile_height;
    let accent = s.accent();
    let metal = match s {
        Station::Winona => [98, 63, 47],
        Station::StCloud => [99, 107, 118],
        Station::Staples => [139, 107, 58],
        Station::DetroitLakes => [46, 103, 100],
        Station::UnionDepot => [98, 86, 58],
    };
    let mut full = true;
    for (bx, &block) in rear(s).iter().enumerate() {
        let Ok(col) = usize::try_from(bx as i32 * 4 - origin.x) else {
            full = false;
            continue;
        };
        if col + 4 > g.width {
            full = false;
            continue;
        }
        if !(0..4).all(|r| {
            (0..4).all(|c| {
                let q = &cells[(row + r) * g.width + col + c].source;
                q.tileset_id.as_ref() == "train_station"
                    && q.metatile_id == block
                    && q.subtile_row == r as u8
                    && q.subtile_column == c as u8
                    && station_hall::rear_glyph(block, c as u8, r as u8) == Some(q.tile_index)
            })
        }) {
            full = false;
            continue;
        }
        let (w, _, n, _) = g.bounds(col, row);
        let (_, e, _, _) = g.bounds(col + 3, row);
        // Brackets are anchored to the north wall, never a passenger floor.
        // An articulated shallow cantilever ends four source rows before the train.
        for x in [w + u * 0.22, e - u * 0.22] {
            model_box(
                &mut mesh.solid,
                [
                    x - u * 0.075,
                    x + u * 0.075,
                    u * 2.7,
                    u * 4.65,
                    n + u * 0.35,
                    n + u * 0.55,
                ],
                metal,
            );
            model_box(
                &mut mesh.solid,
                [
                    x - u * 0.075,
                    x + u * 0.075,
                    u * 4.44,
                    u * 4.60,
                    n + u * 0.44,
                    n + u * 3.40,
                ],
                metal,
            );
        }
        model_box(
            &mut mesh.solid,
            [w, e, u * 4.55, u * 4.70, n + u * 0.34, n + u * 3.44],
            accent,
        );
        model_box(
            &mut mesh.solid,
            [w, e, u * 4.22, u * 4.46, n + u * 3.32, n + u * 3.48],
            metal,
        );
        for k in 0..3 {
            let x = w + (k as f32 + 0.5) * (e - w) / 3.;
            model_box(
                &mut mesh.solid,
                [
                    x - u * 0.06,
                    x + u * 0.06,
                    u * 4.69,
                    u * 4.74,
                    n + u * 0.40,
                    n + u * 3.40,
                ],
                [195, 177, 131],
            );
        }
        // Flush, lit canopy strips occupy the beam rather than floor space.
        let light = mesh.solid.positions.len();
        model_box(
            &mut mesh.solid,
            [
                w + u * 1.18,
                e - u * 1.18,
                u * 4.19,
                u * 4.25,
                n + u * 2.77,
                n + u * 3.06,
            ],
            [242, 222, 169],
        );
        let end = mesh.solid.positions.len();
        crate::city_lights::mark_window(&mut mesh.solid, light..end, light, false);
    }
    if full {
        let col = usize::try_from(-origin.x).unwrap_or(0);
        let (w, _, n, _) = g.bounds(col, row);
        let (_, e, _, _) = g.bounds(col + s.size()[0] as usize - 1, row);
        sign(&mut mesh.solid, s, w, e, n + u * 3.54, u);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{frame, source_with_tile};
    use super::*;
    #[test]
    fn exact_rear_wall_canopy_and_real_floor_leave_boarding_plane_untouched() {
        let ids = rear(Station::Winona);
        let mut sources = vec![];
        for r in 0..4 {
            for (i, &b) in ids.iter().enumerate() {
                let _ = i;
                for c in 0..4 {
                    let mut q =
                        source_with_tile(b, c, r, station_hall::rear_glyph(b, c, r).unwrap());
                    q.tileset_id = "train_station".into();
                    sources.push(q);
                }
            }
        }
        let mut f = frame(40, 4, sources);
        f.map_id = "MnWinonaStation".into();
        f.grid_origin = bevy::math::IVec2::ZERO;
        let g = GridGeometry {
            width: 40,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData::default();
        let cells = f.tiles.iter().collect::<Vec<_>>();
        append_canopy(&mut mesh, &f, &cells, &g);
        assert!(mesh.solid.positions.len() > 1000);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] >= 21. && p[2] >= 0. && p[2] < 32.)
        );
        let mut bad = f.clone();
        bad.tiles[0].source.tile_index = 0;
        let mut without = TerrainMeshData::default();
        let cells = bad.tiles.iter().collect::<Vec<_>>();
        append_canopy(&mut without, &bad, &cells, &g);
        assert!(without.solid.positions.len() < mesh.solid.positions.len());
        let mut src = source_with_tile(0x04, 0, 0, 50);
        src.tileset_id = "train_station".into();
        let mut mini = frame(1, 1, vec![src]);
        mini.map_id = "MnWinonaStation".into();
        mini.grid_origin = bevy::math::IVec2::new(4, 12);
        let gg = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut floor = TerrainMeshData::default();
        assert!(append_floor_cell(
            &mut floor,
            &mini,
            &mini.tiles[0],
            &gg,
            0,
            CellShape::Flat
        ));
        assert!(floor.solid.positions.iter().all(|p| p[1] == 0.));
    }
}
