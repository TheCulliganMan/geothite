use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

/// Board runs on Shiner Lake and the prairie river, including the crossing
/// that spans the source-map seam. Exclude the animated water half.
fn deck_position(map: &str, p: IVec2, block: u16, glyph: u16) -> Option<IVec2> {
    let (bx, bz) = (p.x.div_euclid(4), p.y.div_euclid(4));
    if map == "MnR15C00R00" && bz == 7 && (68..79).contains(&p.x) {
        let board = crystal_core::northstar::shiner::dock(block)?;
        let i = p.y.rem_euclid(4) * 4 + p.x.rem_euclid(4);
        return (block == 0x8b + (bx - 17) as u16 && glyph == u16::from(board[i as usize]))
            .then_some(p - IVec2::new(68, 28));
    }
    let (first, row, ox, oz, carry) = match map {
        // Actual d4 native trainer Lyle stands on the optional pier, not
        // the longer crossing. C7/C8 share the board glyphs but have
        // WATER + ordinary FLOOR quadrants, rather than bridge permissions.
        "MnR16C00R00" if (6..=9).contains(&bx) && (7..=8).contains(&bz) => {
            (0xc7, bz - 7, 24, 30, 0)
        }
        "MnR16C00R00" if (5..=12).contains(&bx) && (11..=12).contains(&bz) => {
            (0xca, bz - 11, 20, 46, 0)
        }
        "MnR16C00R00" if bx == 31 && (14..=15).contains(&bz) => (0xca, bz - 14, 124, 58, 0),
        "MnR16C01R00" if bx == 0 && (14..=15).contains(&bz) => (0xca, bz - 14, 0, 58, 4),
        _ => return None,
    };
    if block != first + row as u16 {
        return None;
    }
    let x = p.x.rem_euclid(4);
    let y = p.y.rem_euclid(4);
    let expected = match (row, y) {
        (0, 2) => 215,
        (0, 3) => 211 + x as u16,
        (1, 0) => 219 + (x % 2) as u16,
        (1, 1) => 217,
        _ => return None,
    };
    (glyph == expected).then_some(IVec2::new(p.x - ox + carry, p.y - oz))
}

fn top(mesh: &mut SurfaceMeshData, b: [f32; 4], y: f32, c: [f32; 4], uv: [[f32; 2]; 4]) {
    let [w, e, n, s] = b;
    append_quad_colors(
        mesh,
        [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
        [0., 1., 0.],
        uv,
        [c; 4],
    );
}

/// Three slender timber courses per native 8px square. Staggered joints
/// and continuous grain run perpendicular to travel. Entire walking
/// surface is exactly at the original datum; seams are real dark wood
/// not holes. Bounds are confined to the authenticated deck.
pub(super) fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let wood = if snow {
        [0.69, 0.76, 0.79, 1.]
    } else {
        [0.52, 0.36, 0.19, 1.]
    };
    let seam = if snow {
        [0.47, 0.52, 0.54, 1.]
    } else {
        [0.20, 0.135, 0.08, 1.]
    };
    let strip = |mesh: &mut SurfaceMeshData, b: [f32; 4], c: [f32; 4], course: i32| {
        if b[0] >= b[1] {
            return;
        }
        let [a, d, lo, hi] = b;
        let uv = |x: f32, z: f32| {
            [
                course.rem_euclid(14) as f32 + (x - w) / u,
                crate::scenery_finish::TOWN_TIMBER_BASE + (p.y as f32 + (z - n) / v) * 2.1,
            ]
        };
        top(mesh, b, 0., c, [uv(a, lo), uv(a, hi), uv(d, hi), uv(d, lo)]);
    };
    // Each board is about one-third subtile wide, not a floor-sized
    // orange square. Continuous joints are based on authenticated global x.
    for i in 0..3 {
        let a = w + u * i as f32 / 3.;
        let d = w + u * (i + 1) as f32 / 3.;
        let course = p.x * 3 + i;
        let t = 0.90 + 0.014 * course.wrapping_mul(37).rem_euclid(13) as f32;
        let c = [wood[0] * t, wood[1] * t, wood[2] * t, 1.];
        let joint = u * 0.012;
        strip(mesh, [a, a + joint, n, s], seam, course);
        strip(mesh, [a + joint, d - joint, n, s], c, course);
        strip(mesh, [d - joint, d, n, s], seam, course);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let map = frame.scenery_map_at(t.column, t.row);
    let shiner = map == "MnR15C00R00";
    let bank = if shiner { "mn_shiner_narrows" } else { "mn_prairie_headwaters" };
    if t.source.tileset_id.as_ref() != bank {
        return false;
    }
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    let src = &t.source;
    if src.subtile_column != p.x.rem_euclid(4) as u8 || src.subtile_row != p.y.rem_euclid(4) as u8 {
        return false;
    }
    let Some(deck) = deck_position(map, p, src.metatile_id, src.tile_index) else {
        return false;
    };
    let winter = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        deck,
        winter,
    );
    mesh.authored_cells[index] = Some(if shiner {
        "northstar/shiner-fishing-pier"
    } else if matches!(src.metatile_id, 0xc7 | 0xc8) {
        "northstar/prairie-fishing-pier"
    } else {
        "northstar/prairie-timber-deck"
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prairie_native_blooms_have_exact_floor_phases_and_volume() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut sources = Vec::new();
        for z in 0..4 {
            for x in 0..4 {
                let flower = matches!((x, z), (1, 1) | (3, 1) | (0, 2) | (2, 2));
                let mut s = source_with_tile(4, x, z, if flower { 3 } else { 5 });
                s.tileset_id = "mn_prairie_headwaters".into();
                assert_eq!(crate::flower::flower_shape(&s).is_some(), flower);
                sources.push(s);
            }
        }
        let mut f = frame(4, 4, sources);
        f.map_id = "MnR16C00R00".into();
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut model = SurfaceMeshData::default();
        assert!(super::super::minnesota_gardens::animated_flower(
            &mut model,
            &f,
            &f.tiles[5],
            &g,
            0.
        ));
        assert!(model.positions.iter().any(|p| p[1] > 0.25));
        assert!(
            model
                .positions
                .iter()
                .all(|p| p[0] >= 8. && p[0] <= 16. && p[2] >= 8. && p[2] <= 16.)
        );
        assert!(model.uvs.iter().all(|uv| uv[0] == 86000.));
        assert!(!super::super::minnesota_gardens::animated_flower(
            &mut model,
            &f,
            &f.tiles[0],
            &g,
            0.
        ));
    }
    #[test]
    fn witnessed_lyle_pier_uses_c7_c8_and_excludes_every_wet_cell() {
        let mut found = 0;
        for z in 28..36 {
            for x in 24..40 {
                let row = (z - 28) / 4;
                let sub = z % 4;
                let glyph = match (row, sub) {
                    (0, 2) => 215,
                    (0, 3) => 211 + x % 4,
                    (1, 0) => 219 + x % 2,
                    (1, 1) => 217,
                    _ => 20,
                };
                let got = deck_position(
                    "MnR16C00R00",
                    IVec2::new(x, z),
                    0xc7 + row as u16,
                    glyph as u16,
                );
                assert_eq!(got.is_some(), (30..34).contains(&z));
                found += usize::from(got.is_some());
            }
        }
        assert_eq!(found, 64);
        assert_eq!(
            deck_position("MnR16C00R00", IVec2::new(24, 32), 0xc8, 219),
            Some(IVec2::new(0, 2))
        );
        assert!(deck_position("MnR16C00R00", IVec2::new(24, 32), 0xcb, 219).is_none());
    }
    #[test]
    fn prairie_bridge_preserves_native_deck_and_water_halves_across_seam() {
        for x in 20..52 {
            for z in 44..52 {
                let row = (z - 44) / 4;
                let sub = z % 4;
                let glyph = match (row, sub) {
                    (0, 2) => 215,
                    (0, 3) => 211 + x % 4,
                    (1, 0) => 219 + x % 2,
                    (1, 1) => 217,
                    _ => 20,
                };
                let got = deck_position(
                    "MnR16C00R00",
                    IVec2::new(x, z),
                    0xca + row as u16,
                    glyph as u16,
                );
                assert_eq!(got.is_some(), (46..50).contains(&z));
            }
        }
        assert_eq!(
            deck_position("MnR16C00R00", IVec2::new(127, 58), 0xca, 215),
            Some(IVec2::new(3, 0))
        );
        assert_eq!(
            deck_position("MnR16C01R00", IVec2::new(0, 58), 0xca, 215),
            Some(IVec2::new(4, 0))
        );
        assert!(deck_position("MnR16C00R00", IVec2::new(20, 46), 0xca, 211).is_none());
        assert!(deck_position("MnR16C00R00", IVec2::new(16, 46), 0xca, 215).is_none());
        for snow in [false, true] {
            let mut mesh = SurfaceMeshData::default();
            cell(&mut mesh, [0., 8., 0., 8.], IVec2::new(3, 1), snow);
            assert!(mesh.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] == 0.
                && p[2] >= 0.
                && p[2] <= 8.));
            let mut area = 0.;
            for face in mesh.indices.chunks_exact(3) {
                let a = bevy::prelude::Vec3::from_array(mesh.positions[face[0] as usize]);
                let b = bevy::prelude::Vec3::from_array(mesh.positions[face[1] as usize]);
                let c = bevy::prelude::Vec3::from_array(mesh.positions[face[2] as usize]);
                area += (b - a).cross(c - a).length() * 0.5;
            }
            assert!((area - 64.).abs() < 0.001);
        }
    }
}
