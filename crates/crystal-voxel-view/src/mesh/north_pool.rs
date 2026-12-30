//! The actual north formal pool is not a second ornamental pond. Effective
//! native movement gives the broad side wings to Surf and reserves two
//! small opposing dry piers. Legacy slope generation must not invent
//! retaining shelves over either. All cells are authenticated separately.
use std::sync::Arc;

use super::{
    GridGeometry, MAP, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame,
    append_formal_pool, point,
};
use crate::mesh::append_quad;
use crate::mesh::housewares::Suite;
use crate::mesh::modeled_exteriors::bridge_craft_block;
use crate::profile::CellShape;
use bevy::prelude::{IVec2, Quat, Vec3};
use crystal_render_api::VisualTerraceDatum;

pub(in crate::mesh) const OWNER: &str = "northstar/formal-north-pool";
// Same reserved neutral stone channel as the new pavers. Explicitly
// distinct from legacy untagged mineral slopes in the late residue pass.
pub(super) const FACADE_UV: [f32; 2] = [66000., -80000.];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Wet,
    Pier,
    Coping,
    Ornament,
}
impl Role {
    pub(super) fn water(self) -> bool {
        matches!(self, Self::Wet | Self::Ornament)
    }
}

// Effective d4 native map drawing and all-bank collision receipt. These are
// 8px subtiles, not inferred from visible colour or collision defaults.
pub(super) fn native(p: IVec2) -> Option<(u16, u16, Role)> {
    if !(48..68).contains(&p.x) || !(12..36).contains(&p.y) {
        return None;
    }
    let bx = p.x / 4;
    let bz = p.y / 4;
    let ord = (p.y % 4) * 4 + p.x % 4;
    let (block, glyphs) = match (bx, bz) {
        (12, 3) => (
            0x08,
            [
                0, 21, 21, 21, 21, 21, 20, 20, 21, 20, 20, 20, 21, 20, 20, 20,
            ],
        ),
        (16, 3) => (
            0x09,
            [
                21, 21, 21, 0, 20, 20, 21, 21, 20, 20, 20, 21, 20, 20, 20, 21,
            ],
        ),
        (13..=15, 3) => (
            0x44,
            [
                21, 21, 21, 21, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
            ],
        ),
        // d4 effective native source uses real block07 WATER_21 right
        // across both wings; the previous side-bank blocks 41/42 are
        // obsolete blocked terrain. Its two opposing piers now use actual
        // floor block01 (not blocked 41/42). Keep all 20×12 wet side
        // phases and both 4×4 piers authenticated, including the outer
        // x=48/67 boundary; otherwise generic terrain creates tall ramps.
        (12 | 16, 5) => (0x01, [0, 22, 0, 22, 6, 0, 6, 0, 0, 22, 0, 22, 6, 0, 6, 0]),
        (12..=16, 4..=7) => (0x07, [20; 16]),
        (12 | 16, 8) => (
            0x40,
            [35, 36, 35, 36, 51, 52, 51, 52, 0, 22, 0, 22, 6, 0, 6, 0],
        ),
        (13..=15, 8) => (
            0x46,
            [
                20, 20, 20, 20, 20, 20, 20, 20, 35, 36, 35, 36, 51, 52, 51, 52,
            ],
        ),
        _ => return None,
    };
    let side = bx == 12 || bx == 16;
    let role = match bz {
        3 => Role::Coping,
        4..=7 if side && bz == 5 => Role::Pier,
        4..=7 => Role::Wet,
        8 if side && p.y >= 34 => return None, // actual public FLOOR, not ornament
        8 => Role::Coping,
        _ => return None,
    };
    let glyph = glyphs[ord as usize];
    let role = if role == Role::Coping && glyph == 20 {
        Role::Ornament
    } else {
        role
    };
    Some((block, glyph, role))
}

pub(super) fn role(frame: &VisualWorldFrame, t: &VisualTile) -> Option<Role> {
    if frame.scenery_map_at(t.column, t.row) != MAP {
        return None;
    }
    let p = point(frame, t);
    let (block, glyph, role) = native(p)?;
    let s = &t.source;
    if s.subtile_column != p.x.rem_euclid(4) as u8 || s.subtile_row != p.y.rem_euclid(4) as u8 {
        return None;
    }
    let original = matches!(s.tileset_id.as_ref(), "park" | "mn_river_park")
        && s.metatile_id == block
        && s.tile_index == glyph;
    let supported_live = role == Role::Wet
        && ((matches!(
            s.tileset_id.as_ref(),
            "mn_live_water" | "mn_live_ice" | "mn_live_ice_hole"
        ) && s.metatile_id == block
            && s.tile_index == glyph)
            || (block == 7
                && s.tileset_id.as_ref() == "johto"
                && s.metatile_id == 0x35
                && s.tile_index == 0x14));
    (original || supported_live).then_some(role)
}

/// The boardwalk and the two fishing stages are one level plaza. The
/// natural shoreline fit otherwise lowers the pier tips and the adjacent
/// lawn all the way to the distant lake. Leave actual wet plots alone.
pub(in crate::mesh) fn level_landings(
    regions: &[crate::mesh::TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let Some(datum) = datum else { return };
    let Some(park) = regions.iter().find(|region| {
        region.map == MAP && region.cells.len() == 112 * 72
    }) else { return };
    let origin = park.cells[0].0;
    let (base, size) = (datum.origin, datum.size);
    let index = |p: IVec2| {
        let q = p - base;
        (q.min_element() >= 0 && q.as_uvec2().cmplt(size).all())
            .then(|| q.y as usize * size.x as usize + q.x as usize)
    };
    let (anchor, source, dry) = &park.cells[37 * 112 + 57];
    if !*dry || *anchor != origin + IVec2::new(57, 37) || source.metatile_id != 1
        || !matches!(source.tileset_id.as_ref(), "park" | "mn_river_park")
    {
        return;
    }
    let Some(i) = index(*anchor) else { return };
    let height = datum.levels[i][0];
    let levels = Arc::make_mut(&mut Arc::make_mut(datum).levels);
    for z in 15..=32 {
        for x in 47..=68 {
            let (at, s, land) = &park.cells[z * 112 + x];
            let p = *at - origin;
            if !*land || p != IVec2::new(x as i32, z as i32) {
                continue;
            }
            if let Some((block, glyph, role)) = native(p)
                && (role != Role::Pier || s.metatile_id != block || s.tile_index != glyph)
            {
                continue;
            }
            if let Some(i) = index(*at) {
                levels[i] = [height; 4];
            }
        }
    }
}

// Deliberately alter visual shapes only, after source_shapes is retained.
// The host's native movement/collision and pre-existing support heights
// are not recalculated from our geometry.
pub(in crate::mesh) fn resolve_profiles(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &mut [CellShape],
) {
    for (t, s) in cells.iter().zip(shapes) {
        if role(frame, t).is_some() {
            *s = CellShape::Flat;
        }
    }
}

fn facade(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    level: f32,
    top: f32,
    edge: usize,
    ink: [f32; 4],
) {
    if top <= level {
        return;
    }
    let [w, e, n, s] = b;
    let (p, normal) = match edge {
        0 => (
            [[w, level, n], [w, top, n], [w, top, s], [w, level, s]],
            [-1., 0., 0.],
        ),
        1 => (
            [[e, level, s], [e, top, s], [e, top, n], [e, level, n]],
            [1., 0., 0.],
        ),
        2 => (
            [[e, level, n], [e, top, n], [w, top, n], [w, level, n]],
            [0., 0., -1.],
        ),
        _ => (
            [[w, level, s], [w, top, s], [e, top, s], [e, level, s]],
            [0., 0., 1.],
        ),
    };
    append_quad(mesh, [p[3], p[2], p[1], p[0]], normal, [FACADE_UV; 4], ink);
}
fn paver(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    p: IVec2,
    y: f32,
    winter: bool,
    g: &GridGeometry,
) {
    let start = mesh.positions.len();
    super::super::minnesota_route_art::park_ashlar(mesh, b, p, winter);
    for (v, uv) in mesh.positions[start..]
        .iter_mut()
        .zip(&mut mesh.uvs[start..])
    {
        v[1] += y;
        *uv = [
            66000. + p.x as f32 + (v[0] - b[0]) / g.tile_width,
            -80000. + p.y as f32 + (v[2] - b[2]) / g.tile_height,
        ];
    }
}

pub(super) fn render(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    plaza: f32,
    level: f32,
    frozen: bool,
) {
    let u = g.tile_width.min(g.tile_height);
    for (i, t) in cells.iter().enumerate() {
        if mesh.authored_cells.get(i).copied().flatten() != Some(OWNER) {
            continue;
        }
        let Some(kind) = role(frame, t) else {
            continue;
        };
        let p = point(frame, t);
        let b: [f32; 4] = g.bounds(i % g.width, i / g.width).into();
        let winter =
            crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
        if kind.water() {
            let [w, e, n, s] = b;
            if frozen {
                let points = [[w, level, n], [w, level, s], [e, level, s], [e, level, n]];
                let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
                if t.source.tileset_id.as_ref() == "mn_live_ice_hole" {
                    super::ice_ground::append_lake_hole(
                        &mut mesh.solid,
                        points,
                        g,
                        origin,
                        [t.source.subtile_column % 2, t.source.subtile_row % 2],
                    );
                } else {
                    super::ice_ground::append_lake(&mut mesh.solid, points, g, origin);
                }
            } else {
                append_formal_pool(&mut mesh.solid, b, level, p);
            }
            // Every actual block07 WATER_21 support follows the same
            // physical surface (including the restored two broad wings).
            // The FLOOR stages share the boardwalk's dry datum.
            if native(p).is_some_and(|(block, _, _)| block == 7) {
                mesh.footing_heights[i] = level;
            }
            // Source wing water reaches its genuine outer edge. Give that
            // exact edge a low stone vertical wall facing the basin; no
            // sloped fill or horizontal shelf can cover a Surf tile.
            if kind == Role::Wet {
                let ink = if winter {
                    [0.62, 0.71, 0.78, 1.]
                } else {
                    [0.44, 0.43, 0.36, 1.]
                };
                if p.x == 48 {
                    facade(
                        &mut mesh.solid,
                        [b[0], b[0], b[2], b[3]],
                        level,
                        plaza,
                        1,
                        ink,
                    );
                }
                if p.x == 67 {
                    facade(
                        &mut mesh.solid,
                        [b[1], b[1], b[2], b[3]],
                        level,
                        plaza,
                        0,
                        ink,
                    );
                }
            }
            continue;
        }
        let (top, ink) = if kind == Role::Pier {
            mesh.footing_heights[i] = plaza;
            let first = mesh.solid.positions.len();
            super::super::minnesota_route_art::park_board(&mut mesh.solid, b, p, winter);
            for v in &mut mesh.solid.positions[first..] {
                v[1] += plaza;
            }
            (plaza, [0.20, 0.117, 0.063, 1.])
        } else {
            let top = plaza + u * 0.035;
            paver(&mut mesh.solid, b, p, top, winter, g);
            let stone = if winter {
                [0.62, 0.71, 0.78, 1.]
            } else {
                [0.44, 0.43, 0.36, 1.]
            };
            (top, stone)
        };
        // Fit the fascia to the original edge of each dry plot.
        for (edge, offset) in [IVec2::NEG_X, IVec2::X, IVec2::NEG_Y, IVec2::Y]
            .into_iter()
            .enumerate()
        {
            match native(p + offset).map(|(_, _, role)| role) {
                Some(q) if q.water() => {
                    facade(&mut mesh.solid, b, level - u * 0.02, top, edge, ink);
                }
                // The stone curb stands a little proud of the deck.
                // Close the short dry side as well as the face in the pool.
                None | Some(Role::Pier) if kind == Role::Coping => {
                    facade(&mut mesh.solid, b, plaza, top, edge, ink);
                }
                _ => {}
            }
        }
    }
}

/// The small landing on each side of the north pool has the same cedar
/// piles and brass tackle as the lake piers. Leave the two middle rows
/// completely clear for fishing and getting onto the water.
pub(super) fn fittings(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    let unit = grid.tile_width.min(grid.tile_height);
    for (i, tile) in cells.iter().enumerate() {
        if mesh.authored_cells.get(i).copied().flatten() != Some(OWNER)
            || role(frame, tile) != Some(Role::Pier)
        {
            continue;
        }
        let p = point(frame, tile);
        let (east, north) = match (p.x, p.y) {
            (51 | 64, 20 | 23) => (p.x == 64, p.y == 20),
            _ => continue,
        };
        let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
        let x = if east { w + unit * 0.29 } else { e - unit * 0.29 };
        let z = if north { n + unit * 0.28 } else { s - unit * 0.28 };
        let y = mesh.footing_heights[i];
        let cold = crate::minnesota::frame_snow_cover(frame, MAP, p.as_vec2().to_array()) > 0.5;
        let mut seat = |r: f32, bottom: f32, top: f32, pigment| {
            let d = r * unit;
            bridge_craft_block(
                &mut mesh.solid,
                [x - d, x + d, y + bottom * unit, y + top * unit, z - d, z + d],
                unit * 0.026,
                pigment,
                0.,
                unit,
            );
        };
        seat(0.218, -0.043, 0.146, [0.215, 0.119, 0.065]);
        let cap = if cold { [0.789, 0.866, 0.93] } else { [0.1, 0.205, 0.19] };
        seat(0.245, 0.107, 0.177, cap);
        let turn = if north { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
        let name = if north == east { "Hitch" } else { "SeaGlass" };
        Suite::Keelson.attach(
            &mut mesh.solid,
            name,
            Vec3::new(x, y + 0.016 * unit, z),
            Vec3::splat(unit * 0.092),
            turn,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn north_pool_role_map_preserves_every_native_wet_cell_and_pier() {
        let mut count = [0; 4];
        for z in 12..36 {
            for x in 48..68 {
                if let Some((_, _, r)) = native(IVec2::new(x, z)) {
                    count[r as usize] += 1;
                }
            }
        }
        // 20x16 wet course minus two 4x4 FLOOR piers. The top 80 and
        // bottom 64 blocked details preserve their ornamental wet glyphs,
        // with 68 dry coping subtiles; 16 corners remain public FLOOR.
        assert_eq!(count, [288, 32, 68, 76]);
        for x in 48..68 {
            assert_eq!(native(IVec2::new(x, 16)), Some((7, 20, Role::Wet)));
            assert_eq!(native(IVec2::new(x, 31)), Some((7, 20, Role::Wet)));
        }
        for x in [48, 50, 64, 66] {
            for z in 20..24 {
                assert_eq!(native(IVec2::new(x, z)).unwrap().0, 1);
                assert_eq!(native(IVec2::new(x, z)).unwrap().2, Role::Pier);
            }
        }
        assert!(native(IVec2::new(48, 34)).is_none());
        assert!(native(IVec2::new(67, 35)).is_none());
    }
    #[test]
    fn north_pool_native_claims_and_render_keep_dry_support_and_real_wet_plane() {
        use crate::mesh::tests::{frame, source_with_tile};
        let origin = IVec2::new(48, 12);
        let mut f = frame(
            20,
            24,
            (0..480)
                .map(|i| {
                    let p = origin + IVec2::new(i % 20, i / 20);
                    let (block, glyph, _) = native(p).unwrap_or((0x40, 0, Role::Pier));
                    let mut s = source_with_tile(
                        block,
                        p.x.rem_euclid(4) as u8,
                        p.y.rem_euclid(4) as u8,
                        glyph,
                    );
                    s.tileset_id = "mn_river_park".into();
                    s
                })
                .collect(),
        );
        f.map_id = MAP.into();
        f.grid_origin = origin;
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 20,
            height: 24,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 480],
            footing_heights: vec![0.17; 480],
            ..Default::default()
        };
        let mut claims = vec![false; 480];
        let no = vec![false; 480];
        super::super::claim_cherry_landscape(&mut mesh, &f, &cells, &mut claims, &no, &no, &no);
        assert_eq!(claims.iter().filter(|&&v| v).count(), 464);
        let mut shapes = vec![CellShape::Water; 480];
        resolve_profiles(&f, &cells, &mut shapes);
        assert_eq!(
            shapes.iter().filter(|&&s| s == CellShape::Flat).count(),
            464
        );
        let mut changed = f.tiles[80].clone();
        changed.source.tile_index = 0x53;
        assert!(role(&f, &changed).is_none());
        // Old WALL wing/pier block IDs cannot accidentally claim the
        // modern native source, even if they share the same water glyph.
        let mut old_wing = f.tiles[81].clone();
        old_wing.source.metatile_id = 0x41;
        assert!(role(&f, &old_wing).is_none());
        let mut old_pier = f.tiles[160].clone();
        old_pier.source.metatile_id = 0x41;
        assert!(role(&f, &old_pier).is_none());
        render(&mut mesh, &f, &cells, &g, 0., -0.96, false);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] <= 0.281 && p[1] >= -1.121)
        );
        assert_eq!(
            mesh.footing_heights.iter().filter(|&&h| h == -0.96).count(),
            288
        );
        assert_eq!(
            mesh.footing_heights.iter().filter(|&&h| h == 0.17).count(),
            192
        );
        // Every authentic visible wet and ornamental-water tile has its
        // own flat native water sample, including former shelf glyphs.
        assert_eq!(
            mesh.solid
                .uvs
                .iter()
                .filter(|v| v[0] >= 54000. && v[0] < 55000.)
                .count(),
            4 * (288 + 76)
        );
    }
}
