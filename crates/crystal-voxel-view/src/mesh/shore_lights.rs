//! Towers stand on the two surviving wall blocks. The rest of the old
//! picture is live lake or walking terrain, including the Route 11 seam.
use std::f32::consts::TAU;

use bevy::math::{IVec2, Quat, Vec2, Vec3, Vec4};
use crystal_render_api::{VisualTile, VisualWorldFrame, shore_lights::Light};

use super::housewares::{self, Suite};
use super::{CellCoverageKind, GridGeometry, SurfaceMeshData, TerrainMeshData, rigid_buildings};
use crate::scenery_finish;

#[derive(Clone, Copy)]
struct Plot {
    light: Light,
    left: usize,
    top: usize,
}

impl Plot {
    fn at(map: &str, origin: IVec2, width: usize, height: usize) -> Option<Self> {
        let light = Light::at(map)?;
        let point = IVec2::from_array(light.origin()) - origin;
        let left = usize::try_from(point.x).ok()?;
        let top = usize::try_from(point.y).ok()?;
        (left + 8 <= width && top + 4 <= height).then_some(Self { light, left, top })
    }

    fn indices(self, width: usize) -> impl Iterator<Item = usize> {
        (self.top..self.top + 4).flat_map(move |y| {
            let start = y * width + self.left;
            start..start + 8
        })
    }

    fn matches(self, t: &VisualTile) -> bool {
        let i = t.column as i32 - self.left as i32;
        let j = t.row as i32 - self.top as i32;
        let [x, y] = self.light.origin();
        let s = &t.source;
        s.subtile_column == (i % 4) as u8 && s.subtile_row == j as u8
            && self.light.matches(&s.tileset_id, x + i, y + j, s.metatile_id, s.tile_index)
    }

    fn kit(self) -> (Suite, &'static str, &'static str, f32, f32) {
        match self.light {
            Light::SplitRock => (Suite::Headland, "CliffPrisms", "CliffCarriage", 70.5, 0.423),
            Light::GrandMarais => (Suite::Pierhead, "PierPrisms", "PierCarriage", 57.51, 0.758),
        }
    }

    fn ready(self) -> bool {
        let (kit, lens, cage, _, _) = self.kit();
        kit.has("Tower") && kit.has("Winter") && Suite::Fresnel.has(lens) && Suite::Fresnel.has(cage)
    }
}

fn plots<'a>(
    frame: &'a VisualWorldFrame,
    mut cell: impl FnMut(usize) -> Option<&'a VisualTile> + 'a,
) -> impl Iterator<Item = Plot> + 'a {
    let width = frame.grid_size.x as usize;
    let height = frame.grid_size.y as usize;
    let home = std::iter::once((frame.map_id.as_ref(), frame.grid_origin));
    let connected = frame.source_regions.iter()
        .filter(|r| r.map_id != frame.map_id)
        .map(|r| (r.map_id.as_ref(), frame.grid_origin - r.origin));
    home.chain(connected).filter_map(move |(map, origin)| {
        let site = Plot::at(map, origin, width, height)?;
        let valid = site.indices(width).all(|i| cell(i).is_some_and(|t| {
            frame.scenery_map_at(t.column, t.row) == map
                && frame.scenery_grid_origin_at(t.column, t.row) == origin
                && site.matches(t)
        }));
        (valid && site.ready()).then_some(site)
    })
}

pub(super) fn reserve(
    frame: &VisualWorldFrame, cells: &[&VisualTile], grid: &GridGeometry, reserved: &mut [bool],
) {
    for site in plots(frame, |i| cells.get(i).copied()) {
        for index in site.indices(grid.width) {
            reserved[index] = true;
        }
    }
}

pub(super) fn coverage(
    map: &str, cells: &[&VisualTile], grid: &GridGeometry, coverage: &mut [CellCoverageKind],
) {
    let Some(site) = Plot::at(map, IVec2::ZERO, grid.width, grid.height) else { return };
    if site.indices(grid.width).all(|i| cells.get(i).is_some_and(|t| site.matches(t))) {
        for i in site.indices(grid.width) {
            coverage[i] = CellCoverageKind::Building;
        }
    }
}

// Use the headland model's own course heights and finishes. The same green
// paint appears on the oil store shutters and the entrance below the gallery.
fn headland_finish(surface: &mut SurfaceMeshData, unit: f32, deck: f32) {
    let green_paint = scenery_finish::material_uv(0.42, 0.0);
    let enamel = scenery_finish::material_uv(0.28, 0.36);
    for i in 0..surface.positions.len() {
        let height = surface.positions[i][1] / unit;
        let [r, g, b, a] = surface.colors[i];
        if height > deck + 16.0 && surface.uvs[i] == green_paint {
            // Keep the raised seams lighter than the iron panels. The
            // roof catches the sky independently of the brass finial.
            surface.colors[i] = [g * 0.16, g * 0.24, g * 0.33, a];
            surface.uvs[i] = enamel;
        } else if surface.uvs[i] == scenery_finish::ATLAS_PAINT_UV
            && (6.8..66.0).contains(&height)
            && r > g
            && g > b
            && g > 0.32 * r
        {
            // Cream corbels over pale buff brick. Preserve the variation
            // between bricks and leave the reds of the oil store alone.
            let wash = if height > 61.8 { 0.48 } else { 0.14 };
            surface.colors[i] = [r, g + (r - g) * wash, b + (r - b) * wash, a];
        }
    }
}

// The low store disappears when it would hide a visitor. Keep the
// staggered courses of its sill in the ground mesh through that cutaway.
fn store_sill(out: &mut SurfaceMeshData, bounds: [f32; 4]) {
    let [west, east, north, south] = bounds;
    let width = (east - west) / 8.;
    let step = (south - north) / 7.;
    let sandstone = [
        [0.49, 0.36, 0.25], [0.56, 0.42, 0.30], [0.41, 0.32, 0.25],
        [0.45, 0.34, 0.28], [0.53, 0.41, 0.33],
    ];
    for row in 0..7 {
        let z = north + row as f32 * step;
        let offset = if row % 2 == 0 { 0. } else { 0.5 };
        for i in 0..=8 {
            let x = west + (i as f32 - offset) * width;
            let w = x.max(west) + 0.023 * step;
            let e = (x + width).min(east) - 0.023 * step;
            if e > w {
                let shade = sandstone[(i * 3 + row * 4 + i * row) % sandstone.len()];
                super::modeled_interiors::architecture_box(out, [
                    w, e, 0., step * 0.032, z + step * 0.028, z + step * 0.972,
                ], shade);
            }
        }
    }
}

// The store and the beacon share a foundation and a single model node.
// Give their triangles separate camera reveals. In particular, coming
// down the east side of the point should only obscure the low oil store.
fn headland_groups(
    mesh: &mut TerrainMeshData,
    model: &SurfaceMeshData,
    center: Vec3,
    unit: Vec3,
) {
    let mut remap = vec![None; model.positions.len()];
    for store in [false, true] {
        remap.fill(None);
        let out = &mut mesh.solid;
        let first = out.positions.len();
        for face in model.indices.chunks_exact(3) {
            // The octagonal tower ends at x=14 in the original drawing.
            // Include the flashing where the store roof meets the wall.
            let annex = face.iter().any(|&index| {
                let p = (Vec3::from_array(model.positions[index as usize]) - center) / unit;
                p.x > 14.5 && p.y < 32.
            });
            if annex != store {
                continue;
            }
            for &index in face {
                let i = index as usize;
                let vertex = remap[i].get_or_insert_with(|| {
                    let next = out.positions.len() as u32;
                    out.positions.push(model.positions[i]);
                    out.normals.push(model.normals[i]);
                    out.colors.push(model.colors[i]);
                    out.uvs.push(model.uvs[i]);
                    next
                });
                out.indices.push(*vertex);
            }
        }
        let range = first..out.positions.len();
        out.cutaway_ranges.push(range.clone());
        // Match the pier beacon's player-only reveal. The street-building
        // policy also tests passersby on the far side of the lens, which
        // can erase the whole tower while the player stands beside it.
        mesh.depth_coverage_solid_ranges.push(range);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    for site in plots(frame, |i| cells.get(i).copied()) {
        if site.indices(grid.width).any(|i| {
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        }) {
            continue;
        }
        let (x, _, z, _) = grid.bounds(site.left + 3, site.top + 2);
        let unit = housewares::unit(grid);
        let center = Vec3::new(x, 0., z);
        let [left, top] = site.light.origin();
        let owner = frame.scenery_map_at(site.left as u32, site.top as u32);
        let snow = crate::minnesota::frame_snow_cover(
            frame, owner, [(left + 3) as f32, (top + 3) as f32],
        ) >= 0.5;
        // Keep the foundations under the camera cutaway, including the part
        // of the wall that faces open water on the Grand Marais breakwater.
        let (w, _, n, _) = grid.bounds(site.left, site.top);
        let (_, e, _, s) = grid.bounds(site.left + 7, site.top + 3);
        let base = if snow { [0.77, 0.84, 0.88] } else { [0.37, 0.32, 0.29] };
        super::modeled_interiors::architecture_box(
            &mut mesh.solid, [w, e, -0.43 * grid.tile_height, 0., n, s], base,
        );
        if site.light == Light::SplitRock && !snow {
            store_sill(&mut mesh.solid, [w, e, n, s]);
        }
        let start = mesh.solid.positions.len();
        let (kit, lens, cage, deck, scale) = site.kit();
        let mut headland = SurfaceMeshData::default();
        let split = site.light == Light::SplitRock;
        let out = if split { &mut headland } else { &mut mesh.solid };
        kit.attach(out, "Tower", center, unit, Quat::IDENTITY);
        if split {
            headland_finish(out, unit.y, deck);
        }
        if snow {
            kit.attach(out, "Winter", center, unit, Quat::IDENTITY);
        }
        let pivot = center + Vec3::Y * unit.y * deck;
        for node in [lens, cage] {
            Suite::Fresnel.attach(out, node, pivot, unit * scale, Quat::IDENTITY);
        }
        if split {
            headland_groups(mesh, &headland, center, unit);
        } else {
            let pier = start..mesh.solid.positions.len();
            mesh.solid.cutaway_ranges.push(pier.clone());
            mesh.depth_coverage_solid_ranges.push(pier);
        }
        let tower = start..mesh.solid.positions.len();
        mesh.rigid_buildings.push(rigid_buildings::Building {
            vertices: tower,
            doorway: Vec2::new(x, z + grid.tile_height),
        });
        for i in site.indices(grid.width) {
            claimed[i] = true;
        }
        let label = match site.light {
            Light::SplitRock => "northstar/split-rock",
            Light::GrandMarais => "northstar/marais-light",
        };
        super::mark_authored_rect(mesh, grid, [site.left, site.top, 8, 4], label);
    }
}

/// The negative focal height selects the low, broad reflection on the lake.
/// Resolve the same native cells as the stationary mesh, even over a map join.
pub(super) fn signal(frame: &VisualWorldFrame, power: bool, still: bool) -> Vec4 {
    let width = frame.grid_size.x as usize;
    let cell = |i: usize| {
        let same = |t: &&VisualTile| t.column as usize == i % width && t.row as usize == i / width;
        frame.tiles.get(i).filter(same).or_else(|| frame.tiles.iter().find(same))
    };
    let Some(site) = plots(frame, cell).next() else { return Vec4::ZERO };
    if site.light == Light::GrandMarais && !power {
        return Vec4::ZERO;
    }
    let (_, _, _, deck, scale) = site.kit();
    let focal = site.light.focus();
    let pivot = Vec2::new((site.left + 3) as f32, (site.top + 2) as f32);
    let center = Vec2::new(frame.center.x, -frame.center.y)
        + (pivot - 0.5 * frame.grid_size.as_vec2()) * frame.tile_size;
    let speed = if still { 0. } else { TAU / site.light.period() };
    Vec4::new(center.x, center.y, speed, -(deck + focal * scale) * frame.tile_size.y / 8.)
}

#[cfg(test)]
mod tests {
    use bevy::math::UVec2;
    use crystal_render_api::VisualSourceRegion;

    use crate::mesh::tests as fixture;
    use super::*;

    fn foundation(light: Light) -> VisualWorldFrame {
        let (map, bank, blocks, drawings) = match light {
            Light::SplitRock => ("MnR11C00R02", "mn_north_shore", [0x1a, 0x11], [
                0x1a0707071a0707071a0737380102393au128,
                0x0707071c0726261c0707071c02020216,
            ]),
            Light::GrandMarais => ("MnGrandMarais", "mn_marais_shore", [0xb5, 0xb6], [
                0xa1a09f9e9a7f7e7db5785a59ae78564au128,
                0xab9d9c9b7c7b7a7957a0abaf49aba0ab,
            ]),
        };
        let mut sources = vec![fixture::source_with_tile(1, 0, 0, 6); 8 * 8];
        for y in 0..4 {
            for x in 0..8 {
                let glyph = drawings[x / 4].to_be_bytes()[y * 4 + x % 4];
                let mut s = fixture::source_with_tile(blocks[x / 4], (x % 4) as u8, y as u8, glyph.into());
                s.tileset_id = bank.into();
                sources[(y + 4) * 8 + x] = s;
            }
        }
        let mut frame = fixture::frame(8, 8, sources);
        frame.map_id = map.into();
        frame.grid_origin = IVec2::from_array(light.origin()) - IVec2::new(0, 4);
        frame
    }

    #[test]
    fn native_thresholds_leave_the_restored_shore_open() {
        let grid = GridGeometry {
            width: 8, height: 8, tile_width: 8., tile_height: 8., origin_x: -32., origin_z: -32.,
        };
        for light in [Light::GrandMarais, Light::SplitRock] {
            let mut frame = foundation(light);
            let mut mesh = TerrainMeshData::default();
            let mut claimed = [false; 64];
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            append(&mut mesh, &frame, &cells, &grid, &mut claimed);
            assert_eq!(mesh.rigid_buildings.len(), 1);
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(-8., 24.));
            assert!(claimed[..32].iter().all(|cell| !cell));
            assert!(claimed[32..].iter().all(|cell| *cell));
            assert!(mesh.solid.uvs.iter().any(|uv| uv[0] == 86_732.));
            assert!(mesh.solid.positions.iter().all(|&[x, _, z]| {
                (-32.01..=32.01).contains(&x) && (-0.01..=32.01).contains(&z)
            }));
            let socket = signal(&frame, true, false);
            assert_eq!(socket.z, TAU / light.period());
            assert_eq!(socket.w, signal(&frame, true, true).w);
            assert_eq!(signal(&frame, true, true).z, 0.);
            assert_eq!(signal(&frame, false, false).z > 0., light == Light::SplitRock);
            frame.tiles[63].source.tile_index ^= 1;
            assert_eq!(signal(&frame, true, false), Vec4::ZERO);
        }
    }

    #[test]
    fn split_rock_survives_the_camera_changing_owner() {
        let mut frame = foundation(Light::SplitRock);
        let before = signal(&frame, false, false);
        let delta = IVec2::new(0, 96);
        let size = UVec2::new(128, 96);
        frame.map_id = "MnR11C00R01".into();
        frame.grid_origin += delta;
        frame.source_regions = vec![
            VisualSourceRegion { map_id: frame.map_id.clone(), origin: IVec2::ZERO, size },
            VisualSourceRegion { map_id: "MnR11C00R02".into(), origin: delta, size },
        ].into();
        assert_ne!(before, Vec4::ZERO);
        assert_eq!(signal(&frame, false, false), before);
    }
}
