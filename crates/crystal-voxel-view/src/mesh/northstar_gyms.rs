//! Relief for complete Northstar Gym drawings. One 16px motif owns its entire
//! silhouette. Gates, signals and trial lights use the current map's atlas UVs.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Direction, GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

mod airworks;
mod fixture;
mod galleries;
mod harbor;
mod landscape;
mod substation;
mod northern_venues;
 pub(super) use northern_venues::{shell as northern_venue_shell,floor as northern_venue_floor};

type Drawing = (&'static str, [u8; 4]);

struct Course {
    map: &'static str,
    bank: &'static str,
    first_block: u16,
    blocks: &'static [[Drawing; 4]],
}

include!(concat!(env!("OUT_DIR"), "/gym_drawings.rs"));

// Heights in source pixels. Recess the sky between the Airworks decks so
// that both crossings and all moving actors can retain a shared ground plane.
// Lift pads, lane markings, open gates and unknown art stay on that plane.
fn relief(name: &str) -> f32 {
    match name {
        // Varel stands directly behind the Care crest on the court rail.
        "care" => 5.,
        "sun" | "moon" | "star" => 18.,
        "prairie" | "current" | "capitol" | "wind" | "pine" | "harbor" => 21.,
        "glass" | "window" | "library" | "pennant" | "archive_arch" => 24.,
        "spire" => 26.,
        "breaker" | "fan" | "gear" | "coil" => 15.,
        "post" | "geode" | "lamp" | "lake_post" => 14.,
        "spruce" | "shore" | "bluff" | "birch" => 17.,
        "lake" => 22.,
        "canoe" | "crag" | "frost" | "grille" | "bush" | "cut" | "archive_door" => 10.,
        "control" | "logs" | "barrier" => 7.,
        "trim" | "bench" | "book" | "rail" | "beam" | "arc" => 5.,
        "vent" | "cable" => 3.,
        // Strata below a jump lip must not rise above the jumper's feet.
        "strata" => 2.,
        "cloudbank00" | "cloudbank01" | "cloudbank10" | "cloudbank11" => -14.,
        _ => 0.,
    }
}

fn placed_motif(name: &str, row: i32) -> &str {
    // Only the upper course on the back wall has room for a bluff. The
    // same artwork elsewhere includes the floor under a one-way jump.
    if name == "strata" && row == 0 {
        "bluff"
    } else {
        name
    }
}

// Brainerd retained its original beach bank. These are the solid quadrants
// of the cedar rack and forest, including the two states of Sivren's crest.
// The swimmers' buoys and all three deep-water pockets stay in the water pass.
fn lakeside(block: u16, quadrant: usize) -> Option<Drawing> {
    Some(match (block, quadrant) {
        (0x36, 0) => ("lake", [192, 193, 194, 195]),
        (0x37, 0) => ("lake", [196, 197, 198, 199]),
        (0x00 | 0x10..=0x12 | 0x20 | 0x36 | 0x37, 0 | 1) => ("shore", [0, 1, 2, 3]),
        // Isolated shoreline spruces use the same short crown as the two
        // on either side of the dock. Their neighbors are water or sand.
        (0x16 | 0x1f, 1) | (0x21 | 0x28, 0) | (0x27, 3) | (0x33, 2) | (0x35, 3) => {
            ("shore", [0, 1, 4, 5])
        }
        (0x10, 2) | (0x12, 3) | (0x00 | 0x20, 2 | 3) => ("shore", [2, 3, 4, 5]),
        (0x10, 3) => ("canoe", [2, 166, 4, 172]),
        (0x11 | 0x36 | 0x37, 2) => ("canoe", [167, 168, 173, 174]),
        (0x11 | 0x36 | 0x37, 3) => ("canoe", [169, 170, 175, 176]),
        (0x12, 2) => ("canoe", [171, 3, 177, 5]),
        (0x33, 3) | (0x35, 2) => ("lake_post", [178, 179, 180, 181]),
        _ => return None,
    })
}

fn mural(map: &str, block: u16, slot: usize) -> Option<[u8; 4]> {
    INTERIOR_PANELS
        .iter()
        .find_map(|&(room, id, quadrant, ids)| {
            (map == room && block == id && slot == quadrant).then_some(ids)
        })
}

fn drawing(
    course: &Course,
    cells: &[&VisualTile],
    claimed: &[bool],
    indices: [usize; 4],
) -> Option<&'static str> {
    let first = &cells[indices[0]].source;
    if first.tileset_id.as_ref() != course.bank
        || !matches!(first.subtile_column, 0 | 2)
        || !matches!(first.subtile_row, 0 | 2)
    {
        return None;
    }
    let slot = usize::from(first.subtile_row + first.subtile_column / 2);
    let id = first.metatile_id;
    let (name, glyphs) = if course.map == "MnBrainerdGym" && id < course.first_block {
        lakeside(id, slot)?
    } else {
        let block = id.checked_sub(course.first_block)?;
        course.blocks.get(usize::from(block))?[slot]
    };
    let actual = indices.map(|i| cells[i].source.tile_index);
    for (part, i) in indices.into_iter().enumerate() {
        let source = &cells[i].source;
        if claimed[i]
            || source.tileset_id != first.tileset_id
            || source.metatile_id != first.metatile_id
            || source.subtile_column != first.subtile_column + (part % 2) as u8
            || source.subtile_row != first.subtile_row + (part / 2) as u8
        {
            return None;
        }
    }
    if actual == glyphs.map(u16::from) {
        return Some(name);
    }
    if actual != mural(course.map, id, slot)?.map(u16::from) {
        return None;
    }
    // Several murals change the silhouette as well as the surface. Only
    // apply those forms to the corresponding complete replacement drawing.
    Some(match (course.map, id, slot) {
        ("MnBrainerdGym", 0, _) | ("MnBemidjiGym", 2 | 6 | 8, 0 | 2) => "birch",
        ("MnStPaulGym", 7, 0 | 1) => "archive_arch",
        ("MnStPaulGym", 7, 2 | 3) => "archive_door",
        ("MnMankatoGym", 12, 2) => "geode",
        ("MnRochesterGym", 0x27 | 0x28, 0) => "glass",
        _ => name,
    })
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some(course) = COURSES
        .iter()
        .find(|course| course.map == frame.map_id.as_ref())
    else {
        return;
    };
    let Some(size) = frame.source_map_size_core_tiles else {
        return;
    };
    substation::append(mesh, frame, course, cells, grid, claimed);
    airworks::append(mesh, frame, course, cells, grid, claimed);
    harbor::append(mesh, frame, course, cells, grid, claimed);
    let mut heights = vec![0.; cells.len()];
    let mut placements = Vec::new();
    for (i, tile) in cells.iter().enumerate() {
        let x = tile.column as usize;
        let y = tile.row as usize;
        if x + 1 >= grid.width || y + 1 >= grid.height {
            continue;
        }
        // An interior halo can repeat a complete, valid wall drawing.
        // Only own cells inside the map, even on a cropped camera grid.
        let col = frame.grid_origin.x + x as i32;
        let row = frame.grid_origin.y + y as i32;
        if col < 0
            || row < 0
            || col as u32 >= size.x * 2
            || row as u32 >= size.y * 2
            || col % 4 != i32::from(tile.source.subtile_column)
            || row % 4 != i32::from(tile.source.subtile_row)
        {
            continue;
        }
        let parts = [i, i + 1, i + grid.width, i + grid.width + 1];
        let Some(name) = drawing(course, cells, claimed, parts) else {
            continue;
        };
        let name = placed_motif(name, row);
        let height = relief(name);
        if height == 0.
            || parts
                .iter()
                .any(|&part| mesh.authored_cells[part].is_some())
        {
            continue;
        }
        for part in parts {
            claimed[part] = true;
            mesh.authored_cells[part] = Some("northstar/gym");
        }
        if height <= 3. {
            for part in parts {
                heights[part] = height * grid.tile_height / SOURCE_TILE_HEIGHT;
            }
            placements.push(i);
        } else {
            let at = [col / 2, row / 2];
            let mut stage = fixture::Fixture::new(mesh, grid, i, at);
            if course.map == "MnMinneapolisGym"
                && size.x == 18
                && size.y == 22
                && row == 0
                && name == "beam"
            {
                stage.picture([0., 16.], [0., 0.], [0., 16.]);
                substation::rear_wall(&mut stage);
            } else if course.map == "MnMinneapolisGym"
                && size.x == 18
                && size.y == 22
                && matches!(name, "breaker" | "control")
            {
                stage.substation_switch(name);
            } else if course.map == "MnStCloudGym"
                && size.x == 22
                && size.y == 18
                && matches!(name, "beam" | "rail" | "barrier")
            {
                stage.airworks_truss(
                    name == "beam" && matches!(tile.source.metatile_id, 0x09 | 0x0a),
                    name == "barrier",
                );
            } else if course.map == "MnStCloudGym"
                && size.x == 22
                && size.y == 18
                && row == 0
                && matches!(name, "window" | "glass")
            {
                stage.airworks_porthole();
            } else if course.map == "MnDuluthGym"
                && size.x == 18
                && size.y == 20
                && matches!(name, "beam" | "barrier")
            {
                stage.harbor_rail(name == "barrier");
            } else {
                stage.furnish(name, course.map, height);
            }
        }
    }
    for i in placements {
        draw(mesh, grid, &heights, i);
    }
}

fn draw(mesh: &mut TerrainMeshData, grid: &GridGeometry, heights: &[f32], i: usize) {
    let x = i % grid.width;
    let y = i / grid.width;
    let (west, _, north, _) = grid.bounds(x, y);
    let (_, east, _, south) = grid.bounds(x + 1, y + 1);
    let (u0, _, v0, _) = grid.uv(x, y);
    let (_, u1, _, v1) = grid.uv(x + 1, y + 1);
    let uv = (u0, u1, v0, v1);
    let bounds = [west, east, north, south];
    let top = heights[i];
    super::append_top(&mut mesh.textured, bounds, top, uv);
    for direction in Direction::ALL {
        let (dx, dy) = direction.offset();
        let neighbor = x
            .checked_add_signed(2 * dx)
            .zip(y.checked_add_signed(2 * dy));
        let adjacent = neighbor
            .filter(|&(col, row)| col < grid.width && row < grid.height)
            .map_or(0., |(col, row)| heights[row * grid.width + col]);
        // The shaft supplies the underside of the platform up to the ground
        // plane. Rails or fans on that platform own only the part above it.
        let (bottom, top) = if top < 0. {
            if adjacent < 0. {
                continue;
            }
            (top, 0.)
        } else {
            (adjacent.max(0.), top)
        };
        if bottom >= top {
            continue;
        }
        // Wrap the actual trim at each edge. Limit the return to four
        // source pixels so a crest never repeats on the side of its plinth.
        let depth = ((top - bottom) / (2. * grid.tile_height)).min(0.25);
        let du = (u1 - u0) * depth;
        let dv = (v1 - v0) * depth;
        let (left, right, a, b, inset) = match direction {
            Direction::North => ([west, north], [east, north], [u0, v0], [u1, v0], [0., dv]),
            Direction::South => ([east, south], [west, south], [u1, v1], [u0, v1], [0., -dv]),
            Direction::West => ([west, south], [west, north], [u0, v1], [u0, v0], [du, 0.]),
            Direction::East => ([east, north], [east, south], [u1, v0], [u1, v1], [-du, 0.]),
        };
        let uvs = [
            [a[0] + inset[0], a[1] + inset[1]],
            a,
            b,
            [b[0] + inset[0], b[1] + inset[1]],
        ];
        let mut vertices = [
            [left[0], bottom, left[1]],
            [left[0], top, left[1]],
            [right[0], top, right[1]],
            [right[0], bottom, right[1]],
        ];
        if bottom < 0. {
            // The exposed ends of the catwalk have a steel fascia. The
            // cloud painting belongs below the deck, never up its sides.
            vertices.reverse();
            let dark = [0.035, 0.062, 0.13, 1.];
            let light = [0.28, 0.43, 0.64, 1.];
            super::append_quad_colors(
                &mut mesh.solid,
                vertices,
                [-(dx as f32), 0., -(dy as f32)],
                [[0.; 2]; 4],
                [dark, light, light, dark],
            );
            continue;
        }
        let shade = super::direction_shade(direction);
        let bright = [shade, shade, shade, 1.];
        let dark = [shade * 0.62, shade * 0.62, shade * 0.62, 1.];
        super::append_quad_colors(
            &mut mesh.textured,
            vertices,
            [dx as f32, 0., dy as f32],
            uvs,
            [dark, bright, bright, dark],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2, Vec3};
    use crystal_render_api::VisualTileSource;

    use super::{
        COURSES, GridGeometry, INTERIOR_PANELS, TerrainMeshData, VisualTile, VisualWorldFrame,
        append, lakeside, mural, placed_motif, relief,
    };

    #[test]
    fn courses_match_whole_motifs_and_leave_their_neighbors_alone() {
        assert_eq!(COURSES.len(), 8);
        for course in COURSES {
            let mut has_walls = false;
            for (block, quadrants) in course.blocks.iter().enumerate() {
                let mut frame = VisualWorldFrame {
                    map_id: course.map.into(),
                    source_map_size_core_tiles: Some(UVec2::splat(2)),
                    ..Default::default()
                };
                let grid = GridGeometry {
                    width: 4,
                    height: 4,
                    tile_width: 8.,
                    tile_height: 8.,
                    origin_x: -16.,
                    origin_z: -16.,
                };
                let mut cells: Vec<_> = (0_usize..16)
                    .map(|i| {
                        let (x, y) = (i % 4, i / 4);
                        let source = VisualTileSource {
                            tileset_id: course.bank.into(),
                            metatile_id: course.first_block + block as u16,
                            subtile_column: x as u8,
                            subtile_row: y as u8,
                            tile_index: u16::from(
                                quadrants[y / 2 * 2 + x / 2].1[y % 2 * 2 + x % 2],
                            ),
                        };
                        VisualTile {
                            column: x as u32,
                            row: y as u32,
                            source,
                            texture: Default::default(),
                            animation_frames: None,
                            priority: false,
                        }
                    })
                    .collect();
                let project = |frame: &VisualWorldFrame, cells: &[VisualTile]| {
                    let mut mesh = TerrainMeshData {
                        authored_cells: vec![None; 16],
                        footing_heights: vec![0.; 16],
                        ..Default::default()
                    };
                    let mut claimed = vec![false; 16];
                    let refs: Vec<_> = cells.iter().collect();
                    append(&mut mesh, frame, &refs, &grid, &mut claimed);
                    (mesh, claimed)
                };
                let (mesh, claimed) = project(&frame, &cells);
                assert_eq!(mesh.footing_heights, [0.; 16]);
                let tall = quadrants
                    .iter()
                    .enumerate()
                    .filter(|(q, (name, _))| relief(placed_motif(name, (*q / 2) as i32)) >= 8.)
                    .count();
                assert_eq!(mesh.textured.cutaway_ranges.len(), tall);
                assert_eq!(mesh.solid.cutaway_ranges.len(), tall);
                has_walls |= tall > 0;
                assert!(
                    mesh.textured
                        .uvs
                        .iter()
                        .flatten()
                        .all(|n| (0.0..=1.0).contains(n))
                );
                for surface in [&mesh.solid, &mesh.textured] {
                    for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                        let [p, q, r] =
                            [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                        let normal = Vec3::from_array(surface.normals[a as usize]);
                        assert!(
                            (q - p).cross(r - p).normalize().dot(normal) > 0.999,
                            "{} {block}",
                            course.map
                        );
                        assert!(p.x.abs() <= 16. && p.z.abs() <= 16.);
                    }
                }
                for (i, tile) in cells.iter().enumerate() {
                    let q = tile.row / 2 * 2 + tile.column / 2;
                    assert_eq!(claimed[i], relief(quadrants[q as usize].0) != 0.);
                }
                frame.grid_origin.x = -4;
                assert!(project(&frame, &cells).0.textured.positions.is_empty());
                frame.grid_origin.x = 0;
                for cell in &mut cells {
                    cell.source.tileset_id = course
                        .bank
                        .strip_suffix("_spotlight")
                        .unwrap_or("mn_gym_6_spotlight")
                        .into();
                }
                assert!(project(&frame, &cells).0.textured.positions.is_empty());
                for cell in &mut cells {
                    cell.source.tileset_id = course.bank.into();
                }
                for i in [5, 7, 13, 15] {
                    cells[i].source.tile_index = u16::MAX;
                }
                assert!(project(&frame, &cells).0.textured.positions.is_empty());
            }
            assert!(has_walls, "{}", course.map);
        }
    }

    #[test]
    fn replacement_panels_keep_their_footprint_and_ignore_incomplete_drawings() {
        for &(map, id, slot, ids) in INTERIOR_PANELS {
            let course = COURSES
                .iter()
                .find(|course| course.map == map)
                .expect("Gym course");
            // The beach only raises the registered wall quadrants. Shoreline
            // sand, water and markings are rendered by their native passes.
            let name = if id < course.first_block {
                lakeside(id, slot).map_or("sand", |(name, _)| name)
            } else {
                course.blocks[usize::from(id - course.first_block)][slot].0
            };
            let x = (slot % 2) as u8 * 2;
            let z = (slot / 2) as u8 * 2;
            let frame = VisualWorldFrame {
                map_id: map.into(),
                source_map_size_core_tiles: Some(UVec2::splat(8)),
                grid_origin: IVec2::new(4 + i32::from(x), 8 + i32::from(z)),
                ..Default::default()
            };
            let grid = GridGeometry {
                width: 2,
                height: 2,
                tile_width: 32.,
                tile_height: 32.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut cells: [VisualTile; 4] = std::array::from_fn(|i| VisualTile {
                column: (i % 2) as u32,
                row: (i / 2) as u32,
                source: VisualTileSource {
                    tileset_id: course.bank.into(),
                    metatile_id: id,
                    subtile_column: x + (i % 2) as u8,
                    subtile_row: z + (i / 2) as u8,
                    tile_index: u16::from(ids[i]),
                },
                texture: Default::default(),
                animation_frames: None,
                priority: false,
            });
            for visible in [relief(name) != 0., false] {
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 4],
                    footing_heights: vec![0.; 4],
                    ..Default::default()
                };
                let mut claimed = [false; 4];
                append(&mut mesh, &frame, &cells.each_ref(), &grid, &mut claimed);
                assert_eq!(claimed, [visible; 4], "{map}/{id}/{slot}");
                assert_eq!(mesh.footing_heights, [0.; 4]);
                for surface in [&mesh.textured, &mesh.solid] {
                    for &[x, y, z] in &surface.positions {
                        assert!(
                            (0.0..=64.).contains(&x) && (0.0..=64.).contains(&z) && y.is_finite(),
                            "{map}/{id}/{slot}"
                        );
                    }
                }
                cells[3].source.tile_index = u16::MAX;
            }
        }
    }

    #[test]
    fn trial_pairs_replace_one_quadrant_and_keep_identical_relief() {
        for course in COURSES {
            let (base, trials) = course.blocks.split_at(course.blocks.len() - 6);
            let mut next = if course.map == "MnBrainerdGym" {
                assert!(base.is_empty());
                assert_eq!(course.first_block, 0x3c);
                206
            } else {
                assert_eq!(course.first_block, 0);
                base.iter()
                    .flatten()
                    .flat_map(|(_, glyphs)| *glyphs)
                    .max()
                    .expect("base Gym drawings")
                    + 1
            };
            let pairs = trials.as_chunks::<2>().0;
            for ([dark, lit], emblem) in pairs.iter().zip(["sun", "moon", "star"]) {
                let mut changed = 0;
                for (a, b) in dark.iter().zip(lit) {
                    if a == b {
                        continue;
                    }
                    changed += 1;
                    for &(name, glyphs) in [a, b] {
                        assert_eq!(name, emblem);
                        assert_eq!(relief(name), 18.);
                        assert_eq!(glyphs, [next, next + 1, next + 2, next + 3]);
                        next += 4;
                    }
                }
                assert_eq!(changed, 1, "{}/{emblem}", course.map);
            }
        }
    }

    #[test]
    fn tidal_channel_lowers_only_the_deep_north_half() {
        for metatile_id in [0x42, 0x43] {
            for i in 0..16 {
                let source = VisualTileSource {
                    tileset_id: "mn_gym_6".into(),
                    metatile_id,
                    subtile_column: i % 4,
                    subtile_row: i / 4,
                    tile_index: 0,
                };
                assert_eq!(
                    crate::minnesota::fixtures::shape(&source),
                    (i < 8).then_some(crate::profile::CellShape::Water)
                );
            }
        }
    }

    #[test]
    #[ignore = "requires the Halls edition in CRYSTAL_HALLS_TARGET"]
    fn installed_gym_art_matches_every_variant_and_keeps_routes_flat() {
        let path = std::env::var_os("CRYSTAL_HALLS_TARGET").expect("Gym pack");
        let pack = crystal_assets::read_verified_compiled_game_pack(path).expect("verified pack");
        let identity = pack.runtime_modpack_id().expect("Gym pack identity");
        assert!(identity.split('+').any(|id| id == "northstar-halls-v1"));
        let lake = &pack.data().tilesets["mn_gym_6"];
        let variants = [
            (0x36, 0x11),
            (0x38, 0x1a),
            (0x3a, 0x1d),
            (0x3c, 0x20),
            (0x3e, 0x20),
            (0x40, 0x20),
        ];
        for (first, original) in variants {
            for id in [first, first + 1] {
                assert_eq!(
                    lake.collision[&format!("{id:02x}")],
                    lake.collision[&format!("{original:02x}")]
                );
                for i in 0..16 {
                    let shape = |metatile_id| {
                        crate::minnesota::fixtures::shape(&VisualTileSource {
                            tileset_id: "mn_gym_6".into(),
                            metatile_id,
                            subtile_column: i % 4,
                            subtile_row: i / 4,
                            tile_index: 0,
                        })
                    };
                    assert_eq!(shape(id), shape(original));
                }
            }
        }
        for course in COURSES {
            let room = &pack.data().maps[course.map];
            assert_eq!(room.attributes.tileset_name, course.bank);
            let bank = &pack.data().tilesets[course.bank];
            let file = format!("data/tilesets/{}_metatiles.bin", course.bank);
            let atlas = &pack.runtime_files()[&file];
            let count = course.blocks.len();
            let start = usize::from(course.first_block);
            let extra = match course.map {
                "MnBrainerdGym" => {
                    for key in ["42", "43"] {
                        assert_eq!(bank.collision[key], ["WATER", "WATER", "FLOOR", "FLOOR"]);
                    }
                    2
                }
                "MnDuluthGym" => {
                    assert_eq!(bank.collision["1b"], ["ICE", "FLOOR", "ICE", "FLOOR"]);
                    1
                }
                _ => 0,
            };
            let first_inlay = start + count + extra;
            assert_eq!(atlas.len(), bank.collision.len() * 16, "{file}");
            assert!(bank.collision.len() > first_inlay, "{file}");
            for id in first_inlay..bank.collision.len() {
                assert_eq!(bank.collision[&format!("{id:02x}")], ["FLOOR"; 4]);
                assert!(room.blocks.contains(&(id as u16)));
            }
            for id in 0..start {
                for q in 0..4 {
                    if let Some((_, glyphs)) = lakeside(id as u16, q) {
                        let i = id * 16 + q / 2 * 8 + q % 2 * 2;
                        assert_eq!(bank.collision[&format!("{id:02x}")][q], "WALL");
                        let expected = mural(course.map, id as u16, q).unwrap_or(glyphs);
                        assert_eq!(
                            expected,
                            [atlas[i], atlas[i + 1], atlas[i + 4], atlas[i + 5]]
                        );
                    }
                }
            }
            for (offset, block) in course.blocks[..count].iter().enumerate() {
                let id = start + offset;
                let permissions = &bank.collision[&format!("{id:02x}")];
                for (q, (name, glyphs)) in block.iter().enumerate() {
                    let i = id * 16 + q / 2 * 8 + q % 2 * 2;
                    let actual = [atlas[i], atlas[i + 1], atlas[i + 4], atlas[i + 5]];
                    let expected = mural(course.map, id as u16, q).unwrap_or(*glyphs);
                    assert_eq!(actual, expected, "{file}/{id}/{q}");
                    if relief(name) != 0. {
                        assert!(
                            matches!(
                                permissions[q].as_str(),
                                "WALL" | "BOOKSHELF" | "WINDOW" | "CUT_TREE" | "HEADBUTT_TREE"
                            ),
                            "route covered: {file}/{id}/{q}"
                        );
                    }
                }
            }
        }
    }
}
