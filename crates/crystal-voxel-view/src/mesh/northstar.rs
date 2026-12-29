//! Fold the actual station, lodge and field-lab artwork over a timber shell.
//! The two roof pitches share a ridge. Native lettering, clocks, dormers and
//! doors remain on the approach side. One draw range owns each whole house.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::VisualTile;

use super::minnesota_architecture::{depots, dwellings};
use super::{
    BuildingPlacement, GridGeometry, SurfaceMeshData, TerrainMeshData, modeled_interiors,
    rigid_buildings,
};
use crate::profile::CellShape;

const CEDAR: [f32; 3] = [0.29, 0.14, 0.075];
const TRIM: [f32; 3] = [0.53, 0.31, 0.15];
const RISE: f32 = 2.32;

fn wall_height(height: usize) -> f32 {
    if height == 12 { 5.42 } else { 4.16 }
}

fn roof_and_front(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: BuildingPlacement,
    paint: &mut SurfaceMeshData,
) -> [f32; 3] {
    let (west, _, north, _) = g.bounds(p.column, p.row);
    let (_, east, _, south) = g.bounds(p.column + p.width - 1, p.row + p.height - 1);
    let unit = g.tile_height;
    let wall = wall_height(p.height) * unit;
    let eave = wall + 0.16 * unit;
    let peak = eave + RISE * unit;
    let ridge = (north + south) / 2.;
    let front = south - 0.55 * unit;
    let inset = g.tile_width * 0.24;
    let surface = &mut mesh.solid;
    modeled_interiors::architecture_box(
        surface,
        [
            west + inset,
            east - inset,
            0.,
            wall,
            north + unit * 0.55,
            front - unit * 0.03,
        ],
        CEDAR,
    );
    modeled_interiors::architecture_box(surface, [west, east, wall, eave, north, south], TRIM);
    // Side panels close both gables. The narrow flat strip is covered by
    // the ridge cap, avoiding a zero-area triangle at the apex.
    for (x, normal) in [(west, -1.), (east, 1.)] {
        let mut panel = [
            [x, eave, north],
            [x, peak - 0.05 * unit, ridge - 0.12 * unit],
            [x, peak - 0.05 * unit, ridge + 0.12 * unit],
            [x, eave, south],
        ];
        if normal < 0. {
            panel.reverse();
        }
        super::append_solid_quad(surface, panel, [normal, 0., 0.], [0.36, 0.22, 0.12, 1.]);
    }
    modeled_interiors::architecture_box(
        surface,
        [
            west,
            east,
            peak - 0.08 * unit,
            peak + 0.04 * unit,
            ridge - 0.14 * unit,
            ridge + 0.14 * unit,
        ],
        CEDAR,
    );
    for x in [west + inset, east - inset] {
        for z in [north + 0.55 * unit, front] {
            modeled_interiors::architecture_box(
                surface,
                [
                    x - 0.12 * unit,
                    x + 0.12 * unit,
                    0.,
                    wall,
                    z - 0.12 * unit,
                    z + 0.12 * unit,
                ],
                TRIM,
            );
        }
    }
    let pitch = Vec3::new(0., south - ridge, peak - eave).normalize();
    // The atlas is the already-composited map. A contiguous 12x4 source
    // rectangle needs a single textured quad, independent of pixel density.
    let u0 = p.column as f32 / g.width as f32;
    let u1 = (p.column + p.width) as f32 / g.width as f32;
    let v0 = p.row as f32 / g.height as f32;
    let fold = (p.row + p.roof_rows) as f32 / g.height as f32;
    let v1 = (p.row + p.height) as f32 / g.height as f32;
    super::append_quad(
        paint,
        [
            [east, eave, south],
            [east, peak, ridge],
            [west, peak, ridge],
            [west, eave, south],
        ],
        pitch.to_array(),
        [[u1, fold], [u1, v0], [u0, v0], [u0, fold]],
        super::TEXTURED_SHADE,
    );
    // The north pitch uses an undecorated shingle course of the same roof.
    let course = (p.row + 1) as f32 / g.height as f32;
    super::append_quad(
        paint,
        [
            [east, peak, ridge],
            [east, eave, north],
            [west, eave, north],
            [west, peak, ridge],
        ],
        [0., pitch.y, -pitch.z],
        [[u1, v0], [u1, course], [u0, course], [u0, v0]],
        [0.85, 0.85, 0.85, 1.],
    );
    super::append_quad(
        paint,
        [
            [east - inset, 0., front],
            [east - inset, wall, front],
            [west + inset, wall, front],
            [west + inset, 0., front],
        ],
        Vec3::Z.to_array(),
        [[u1, v1], [u1, fold], [u0, fold], [u0, v1]],
        super::TEXTURED_SHADE,
    );
    [(west + east) * 0.5, peak, ridge]
}

/// Pavement and shoreline replacement compact the textured mesh. Keep the
/// facade paintings out of those passes so their ranges and reveal links
/// are still exact when terraces lift the whole building at its doorway.
#[derive(Default)]
pub(super) struct Paintings {
    pub(super) surface: SurfaceMeshData,
    buildings: Vec<(usize, rigid_buildings::Building)>,
}

impl Paintings {
    pub(super) fn link_reveal(
        &mut self,
        mesh: &mut TerrainMeshData,
        solid: usize,
        paint: usize,
        doorway: Vec2,
    ) {
        let structure = solid..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(structure.clone());
        mesh.depth_coverage_solid_ranges.push(structure.clone());
        mesh.rigid_buildings.push(rigid_buildings::Building {
            vertices: structure,
            doorway,
        });
        // An empty paint range points exactly at the next building's
        // first vertex. Linking it would make that facade fade with us.
        if paint == self.surface.positions.len() {
            return;
        }
        self.buildings.push((
            solid,
            rigid_buildings::Building {
                vertices: paint..self.surface.positions.len(),
                doorway,
            },
        ));
    }

    pub(super) fn finish(self, mesh: &mut TerrainMeshData) {
        let base = mesh.textured.positions.len();
        for (solid, mut building) in self.buildings {
            let range = &mut building.vertices;
            range.start += base;
            range.end += base;
            mesh.cutaway_links.push((solid, range.start));
            mesh.textured.cutaway_ranges.push(range.clone());
            mesh.depth_coverage_textured_ranges.push(range.clone());
            mesh.rigid_paint.push(building);
        }
        mesh.textured.positions.extend(self.surface.positions);
        mesh.textured.normals.extend(self.surface.normals);
        mesh.textured.colors.extend(self.surface.colors);
        mesh.textured.uvs.extend(self.surface.uvs);
        mesh.textured
            .indices
            .extend(self.surface.indices.into_iter().map(|i| i + base as u32));
    }
}

/// Location in the owning map, which may be across a connection.
pub(super) struct Landmark<'a> {
    pub(super) owner: &'a str,
    pub(super) origin: [i32; 2],
    pub(super) placement: BuildingPlacement,
}

pub(super) fn append_landmark(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    landmark: Landmark<'_>,
    claimed: &mut [bool],
    paintings: &mut Paintings,
) -> bool {
    let Landmark {
        owner,
        origin: owner_origin,
        placement: p,
    } = landmark;
    let first = &cells[p.row * g.width + p.column].source;
    let label = match (owner, first.tileset_id.as_ref(), first.metatile_id) {
        ("MnWinona", "johto_glacier_rail", 0x8a)
        | ("MnStCloud", "mn_outdoor_modern_stairs_glacier_rail", 0x86)
        | ("MnDetroitLakes", "mn_detroit_lakes_glacier_rail", 0x8d)
        | ("MnStaplesRailJunction", "johto_modern", 0x82) => "northstar/glacier-station",
        ("MnWinona", "johto_glacier_rail", 0x8c) => "northstar/winona-home",
        ("MnWinona", "johto_glacier_rail", 0x92) => "northstar/field-station",
        ("MnR01C00R00", "mn_outdoor_johto_stairs", 0x8f | 0x93) => "northstar/riverside-cottage",
        // The Border Pines hut starts in the north chunk. Its doorway is
        // in the south chunk, on the same left-hand course as Gunflint's.
        ("MnR12C00R00" | "MnR17C00R00" | "MnRainyRiverIcefields", "forest", 0x1d)
            if p.width == 12
                && p.height == 12
                && cells[(p.row + 8) * g.width + p.column].source.metatile_id == 0x24 =>
        {
            "northstar/winter-hut"
        }
        _ => return false,
    };
    // The layout matcher recognizes complete block pairs. Also require
    // unmodified 4x4 phases before sampling the atlas as a single painting.
    for y in 0..p.height {
        for x in 0..p.width {
            let i = (p.row + y) * g.width + p.column + x;
            let tile = &cells[i].source;
            let origin = &cells[i - y % 4 * g.width - x % 4].source;
            if claimed[i]
                || tile.tileset_id != first.tileset_id
                || tile.metatile_id != origin.metatile_id
                || usize::from(tile.subtile_column) != x % 4
                || usize::from(tile.subtile_row) != y % 4
            {
                return false;
            }
        }
    }
    let ground = if label == "northstar/winter-hut" {
        cells.iter().position(|tile| {
            tile.source.tileset_id.as_ref() == "johto"
                && tile.source.metatile_id == 1
                && tile.source.tile_index == 5
        })
    } else {
        super::authored_ground_cell(cells, shapes, p.ground_tile_index)
            .or_else(|| super::common_flat_ground_outside(cells, shapes, g, p))
    };
    let Some(ground) = ground else {
        return false;
    };
    for y in p.row..p.row + p.height {
        for x in p.column..p.column + p.width {
            let i = y * g.width + x;
            claimed[i] = true;
            super::append_top(
                &mut mesh.textured,
                g.bounds(x, y).into(),
                0.,
                g.uv(ground % g.width, ground / g.width),
            );
        }
    }
    // The field lab's doorway sits in the centre bay. The matching native
    // and freestanding versions must share exactly the same threshold.
    let door = if label == "northstar/field-station" {
        5
    } else {
        3
    };
    let rect = [p.column, p.row, p.width, p.height];
    let solid = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let threshold = [
        (owner_origin[0] + (p.column + door) as i32).div_euclid(2),
        (owner_origin[1] + (p.row + p.height - 1) as i32).div_euclid(2),
    ];
    let skyline_snow = crate::minnesota::snow_at(
        mesh.snow_ground, owner, threshold.map(|v| v as f32 * 2. + 1.),
    ) >= 0.5;
    let (x, _, z, _) = g.bounds(p.column + door, p.row + p.height - 1);
    if dwellings::landmark(mesh, g, owner, threshold, p, Vec2::new(x, z), skyline_snow) {
        mesh.coverage_fade_ranges.push(solid..mesh.solid.positions.len());
        paintings.link_reveal(mesh, solid, paint, Vec2::new(x, z));
        super::atlas_houses::cabin_lawn(mesh, g, rect, skyline_snow);
        super::mark_authored_rect(mesh, g, rect, label);
        return true;
    }
    // The engraved station name is specific to Winona. Keep the other
    // stations' local lettering, signal boxes and rooftop machinery.
    if (label != "northstar/glacier-station" || owner == "MnWinona")
        && super::atlas_houses::append(mesh, g, paintings, label, rect, door)
    {
        return true;
    }
    let ridge = depots::station::append(
        &mut mesh.solid,
        &mut paintings.surface,
        g,
        p,
        (owner, threshold),
        wall_height(p.height),
        RISE,
    )
    .unwrap_or_else(|| roof_and_front(mesh, g, p, &mut paintings.surface));
    depots::dress(
        &mut mesh.solid,
        &mut paintings.surface,
        g,
        p,
        label,
        wall_height(p.height),
        RISE,
    );
    super::minnesota_skyline::append_weathered(&mut mesh.solid, owner, threshold, ridge, g.tile_height,skyline_snow);
    paintings.link_reveal(mesh, solid, paint, Vec2::new(x, z));
    if label == "northstar/glacier-station" {
        super::atlas_houses::plinth(mesh, g, rect, false);
    }
    super::mark_authored_rect(mesh, g, rect, label);
    true
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Vec2, Vec3};

    use super::{BuildingPlacement, GridGeometry, Paintings, TerrainMeshData, roof_and_front};

    #[test]
    fn an_unpainted_front_cannot_claim_its_neighbors_overlay() {
        let mut mesh = TerrainMeshData::default();
        let mut paintings = Paintings::default();
        mesh.solid.positions.resize(4, [0.; 3]);
        paintings.link_reveal(&mut mesh, 0, 0, Vec2::X);
        mesh.solid.positions.resize(8, [0.; 3]);
        paintings.surface.positions.resize(4, [0.; 3]);
        paintings.link_reveal(&mut mesh, 4, 0, Vec2::Y);
        paintings.finish(&mut mesh);
        assert_eq!(mesh.solid.cutaway_ranges, [0..4, 4..8]);
        assert_eq!(mesh.cutaway_links, [(4, 0)]);
        assert_eq!(mesh.rigid_paint[0].doorway, Vec2::Y);
    }

    #[test]
    fn finished_paintings_follow_their_own_building_after_pavement_replacement() {
        let mut mesh = TerrainMeshData::default();
        let mut paintings = Paintings::default();
        let grid = GridGeometry {
            width: 24,
            height: 12,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -96.,
            origin_z: -48.,
        };
        for column in [1, 13] {
            let placement = BuildingPlacement {
                column,
                row: 1,
                width: 8,
                height: 8,
                roof_rows: 4,
                ground_tile_index: 6,
            };
            let solid = mesh.solid.positions.len();
            let paint = paintings.surface.positions.len();
            roof_and_front(&mut mesh, &grid, placement, &mut paintings.surface);
            let (x, _, z, _) = grid.bounds(column + 3, 8);
            paintings.link_reveal(&mut mesh, solid, paint, Vec2::new(x, z));
        }
        // Only the final terrain size matters when the atlas indices are rebased.
        super::super::append_top(
            &mut mesh.textured,
            grid.bounds(0, 0).into(),
            0.,
            grid.uv(0, 0),
        );
        paintings.finish(&mut mesh);
        assert_eq!(mesh.textured.cutaway_ranges, [4..16, 16..28]);
        assert_eq!(
            mesh.depth_coverage_textured_ranges,
            mesh.textured.cutaway_ranges
        );
        assert_eq!(mesh.cutaway_links.len(), 2);
        for (i, &(solid, paint)) in mesh.cutaway_links.iter().enumerate() {
            assert_eq!(solid, mesh.rigid_buildings[i].vertices.start);
            assert_eq!(paint, mesh.rigid_paint[i].vertices.start);
            assert_eq!(mesh.rigid_paint[i].doorway, mesh.rigid_buildings[i].doorway);
            let indices = &mesh.textured.indices[6 + 18 * i..6 + 18 * (i + 1)];
            assert!(
                indices
                    .iter()
                    .all(|&j| mesh.rigid_paint[i].vertices.contains(&(j as usize)))
            );
        }
    }

    #[test]
    fn minnesota_landmarks_keep_one_rigid_painted_shell_and_outward_faces() {
        let grid = GridGeometry {
            width: 16,
            height: 12,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -64.,
            origin_z: -48.,
        };
        for (width, height) in [(8, 8), (12, 8), (12, 12)] {
            let mut mesh = TerrainMeshData::default();
            let p = BuildingPlacement {
                column: 2,
                row: 0,
                width,
                height,
                roof_rows: 4,
                ground_tile_index: 6,
            };
            let mut paintings = Paintings::default();
            roof_and_front(&mut mesh, &grid, p, &mut paintings.surface);
            paintings.link_reveal(&mut mesh, 0, 0, Vec2::new(-24., 16.));
            paintings.finish(&mut mesh);
            assert_eq!(mesh.rigid_paint[0].doorway, mesh.rigid_buildings[0].doorway);
            assert_eq!(mesh.cutaway_links, [(0, 0)]);
            assert_eq!(mesh.textured.positions.len(), 12);
            assert!(mesh.solid.positions.len() < 200);
            for surface in [&mesh.solid, &mesh.textured] {
                assert_eq!(surface.cutaway_ranges[0], 0..surface.positions.len());
                for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                    let [a, b, c] = [a, b, c].map(|index| index as usize);
                    let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i]));
                    let normal = Vec3::from_array(surface.normals[a]);
                    assert!((q - p).cross(r - p).normalize().dot(normal) > 0.999);
                }
                assert!(
                    surface
                        .uvs
                        .iter()
                        .flatten()
                        .all(|v| (0.0..=1.0).contains(v))
                );
            }
        }
    }
}
