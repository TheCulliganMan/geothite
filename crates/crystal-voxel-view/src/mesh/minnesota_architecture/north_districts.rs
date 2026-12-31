//! Northern public buildings are placed from the original source cells
//! before generic object matching can mask a wall or door.
use bevy::math::IVec2;
use crystal_render_api::northern_districts::{Kind, LOTS, Lot};

use super::*;

mod duluth;
mod facades;
mod heritage;
mod institutions;
mod lift_bridge;
mod soudan;

#[derive(Clone, Copy)]
struct Plot {
    lot: Lot,
    left: usize,
    top: usize,
}

impl Plot {
    fn indices(self, stride: usize) -> impl Iterator<Item = usize> {
        (self.top..self.top + self.lot.depth * 2).flat_map(move |row| {
            let start = row * stride + self.left;
            start..start + self.lot.width * 2
        })
    }

    fn intact(
        self,
        origin: IVec2,
        frame: &VisualWorldFrame,
        cells: &[&VisualTile],
        grid: &GridGeometry,
    ) -> bool {
        let lot = self.lot;
        self.left + lot.width * 2 <= grid.width
            && self.top + lot.depth * 2 <= grid.height
            && self.indices(grid.width).all(|index| {
                let x = index % grid.width - self.left;
                let y = index / grid.width - self.top;
                let tile = cells[index];
                let source = &tile.source;
                source.tileset_id.as_ref() == lot.bank
                    && usize::from(source.subtile_column) == x % 4
                    && usize::from(source.subtile_row) == y % 4
                    && lot.source(x, y) == Some((source.metatile_id, source.tile_index))
                    && frame.scenery_map_at(tile.column, tile.row) == lot.owner
                    && frame.scenery_grid_origin_at(tile.column, tile.row) == origin
            })
    }
}

fn districts(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    mut place: impl FnMut(Plot),
) {
    let mut region = |map: &str, origin: IVec2| {
        for &lot in LOTS.iter().filter(|lot| lot.owner == map) {
            let start = IVec2::from_array(lot.origin()) - origin;
            if start.x < 0 || start.y < 0 {
                continue;
            }
            let plot = Plot { lot, left: start.x as usize, top: start.y as usize };
            if plot.intact(origin, frame, cells, grid) && facades::ready(lot.kind) {
                place(plot);
            }
        }
    };
    if frame.source_regions.is_empty() {
        region(&frame.map_id, frame.grid_origin);
    } else {
        for src in frame.source_regions.iter() {
            region(&src.map_id, frame.grid_origin - src.origin);
        }
    }
}

fn append_district(mesh: &mut TerrainMeshData, grid: &GridGeometry, site: Plot) {
    let lot = site.lot;
    let door = lot.address;
    let snow = crate::minnesota::snow_at(
        mesh.snow_ground,
        lot.owner,
        [door[0] as f32 * 2., door[1] as f32 * 2.],
    ) >= 0.5;
    let (width, height) = (lot.width * 2, lot.depth * 2);
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (_, _, _, south) = grid.bounds(site.left + width - 1, site.top + height - 1);
    let [x, y] = lot.origin();
    let origin = [x - site.left as i32, y - site.top as i32];
    let material = match lot.kind {
        Kind::Press | Kind::Study | Kind::League | Kind::Minneapolis(_)
        | Kind::LoggingMuseum | Kind::Millwright | Kind::Library | Kind::Cabin
        | Kind::Weather | Kind::Tackle | Kind::Warming | Kind::Cafe => GroundMaterial::Pavers,
        _ => GroundMaterial::Path,
    };
    Foundation::new(lot.owner, origin, mesh.snow_ground, material)
        .lay(mesh, grid, [site.left, site.top, width, height]);
    let start = mesh.solid.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let (w, d) = (width as f32, height as f32);
    let c = (lot.offset * 2 + 1) as f32;
    match lot.kind {
        Kind::Soudan => soudan::append(&mut h, snow),
        Kind::Locks | Kind::Weather => {
            institutions::append(&mut h, lot.kind == Kind::Weather, snow, w, d);
        }
        Kind::LoggingMuseum => {
            super::visitor_center::sculpted_hall(&mut h, false, snow, w, d);
        }
        _ => facades::install(&mut h, lot.kind, snow),
    }
    if lot.kind == Kind::Weather {
        institutions::weather_motion(mesh, grid, west, south, w, d, snow);
    }
    let doorway = Vec2::new(west + c * grid.tile_width, south - grid.tile_height * 0.5);
    facades::stoves(mesh, grid, west, south, doorway, lot.kind, snow);
    if lot.kind == Kind::Library {
        facades::morning_reader(mesh, grid, west, south, doorway);
    }
    let end = mesh.solid.positions.len();
    let range = start..end;
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    mesh.coverage_fade_ranges.push(range.clone());
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway,
        });
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, width, height],
        "north-city-public",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests as fixture;
    fn render(frame: &VisualWorldFrame) -> (TerrainMeshData, Vec<bool>) {
        let grid = GridGeometry {
            width: frame.grid_size.x as usize,
            height: frame.grid_size.y as usize,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let count = frame.tiles.len();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; count],
            footing_heights: vec![0.; count],
            snow_ground: frame.snow_ground,
            ..Default::default()
        };
        let mut reserved = vec![false; count];
        let mut claimed = vec![false; count];
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        reserve_landmarks(frame, &cells, &grid, &mut reserved);
        append_landmarks(&mut mesh, frame, &cells, &grid, &mut claimed);
        assert_eq!(claimed, reserved);
        (mesh, claimed)
    }

    #[test]
    fn outfitter_stock_and_snow_fit_their_original_lots() {
        for kind in [Kind::Harbor, Kind::Portage] {
            assert!(facades::ready(kind));
            let grid = GridGeometry {
                width: 12,
                height: 8,
                origin_x: 0.,
                origin_z: -64.,
                tile_width: 8.,
                tile_height: 8.,
            };
            let mut clear = 0;
            for snow in [false, true] {
                let mut surface = SurfaceMeshData::default();
                let mut house = Structure { surface: &mut surface, grid: &grid, west: 0., south: 0. };
                facades::install(&mut house, kind, snow);
                assert!(surface.indices.len() > 20_000);
                assert!(surface.positions.len() > clear);
                clear = surface.positions.len();
                assert!(surface.positions.iter().all(|&[x, h, z]| {
                    (0.0..=96.).contains(&x) && (0.0..=75.).contains(&h) && (-64.0..=0.).contains(&z)
                }));
            }
        }
    }

    #[test]
    fn northern_public_buildings_own_exact_native_lot_and_three_dimensions() {
        for &lot in LOTS {
            let (width, depth) = (lot.width * 2, lot.depth * 2);
            let mut sources = Vec::new();
            for y in 0..depth {
                for x in 0..width {
                    let (id, glyph) = lot.source(x, y).expect("district cell");
                    let mut s = fixture::source_with_tile(id, (x % 4) as u8, (y % 4) as u8, glyph);
                    s.tileset_id = lot.bank.into();
                    sources.push(s);
                }
            }
            let mut frame = fixture::frame(width as u32, depth as u32, sources);
            frame.map_id = lot.owner.into();
            frame.grid_origin = IVec2::new(
                (lot.address[0] - lot.offset as i32) * 2,
                (lot.address[1] + 1 - lot.depth as i32) * 2,
            );
            let (mesh, claimed) = render(&frame);
            assert!(claimed.iter().all(|c| *c), "{}", lot.owner);
            assert_eq!(mesh.rigid_buildings.len(), 1, "{}", lot.owner);
            let range = mesh.rigid_buildings[0].vertices.clone();
            let points = &mesh.solid.positions[range.clone()];
            assert!(points.len() > 500, "{}", lot.owner);
            assert!(points.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(points.iter().any(|v| v[1] > 5.0 * 8.));
            if lot.owner=="MnMoorhead" {
                // Two lower bins remain distinct from one tall central
                // elevator. The receiving bay and conveyor stay in the
                // complete existing frontage, never the real walking court.
                assert!(points.iter().any(|p|p[1]>80.));
                assert!(points.iter().filter(|p|p[1]>80.).all(|p|(25. ..=72.).contains(&p[0])));
                assert!(points.iter().all(|p|p[0]>=-32. && p[0]<=128. && p[2]>=-32. && p[2]<=64.));
            }
            assert_eq!(
                mesh.rigid_buildings[0].doorway.x,
                -32. + (lot.offset as f32 * 2. + 1.) * 8.
            );
            assert!(
                mesh.authored_cells
                    .iter()
                    .all(|cell| *cell == Some("north-city-public"))
            );
            frame.grid_origin.x += 2;
            assert!(!render(&frame).1.contains(&true));
            frame.grid_origin.x -= 2;
            frame.tiles[width + 1].source.tile_index ^= 1;
            assert!(!render(&frame).1.contains(&true));
            frame.tiles[width + 1].source.tile_index ^= 1;
            frame.tiles[width + 1].source.subtile_row = 3;
            assert!(!render(&frame).1.contains(&true));
        }
    }
}

// The bridge deck remains the native four-subtile-wide east-west roadway.
// Only original collision WALL courses are replaced by dimensional steel.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Works {
    Span,
    Brake,
    Signal,
}

#[derive(Clone, Copy)]
struct Landmark {
    owner: &'static str,
    bank: &'static str,
    at: [i32; 2],
    span: [usize; 2],
    works: Works,
}
const LANDMARKS: &[Landmark] = &[
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [64, 50],
        span: [8, 4],
        works: Works::Span,
    },
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [62, 48],
        span: [2, 2],
        works: Works::Brake,
    },
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [72, 50],
        span: [2, 2],
        works: Works::Signal,
    },
];
fn landmark_id(l: Landmark, y: usize) -> u16 {
    match (l.works == Works::Span, y < 4) {
        (true, true) => 0x41,
        (true, false) => 0x49,
        (false, _) => 0x0a,
    }
}
fn landmark_source(l: Landmark, s: &VisualTileSource, x: usize, y: usize) -> bool {
    s.metatile_id == landmark_id(l, y)
        && (s.tileset_id.as_ref() == l.bank
            || matches!(s.tileset_id.as_ref(), "johto" | "johto_modern"))
        && s.subtile_column as usize == x % 4
        && s.subtile_row as usize == y % 4
}
fn landmark_plot(
    l: Landmark,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<[usize; 4]> {
    let tile = cells.iter().find(|tile| {
        frame.scenery_map_at(tile.column, tile.row) == l.owner && {
            let o = frame.scenery_grid_origin_at(tile.column, tile.row);
            [o.x + tile.column as i32, o.y + tile.row as i32] == l.at.map(|x| x * 2)
        }
    })?;
    let (left, top) = (tile.column as usize, tile.row as usize);
    let [width, height] = l.span.map(|x| x * 2);
    if left + width > g.width || top + height > g.height {
        return None;
    }
    (0..height)
        .all(|y| {
            (0..width).all(|x| {
                let t = cells[(top + y) * g.width + left + x];
                landmark_source(l, &t.source, x, y)
                    && frame.scenery_map_at(t.column, t.row) == l.owner
            })
        })
        .then_some([left, top, width, height])
        .filter(|_| lift_bridge::ready(l.works))
}
fn blocked(l: Landmark, y: usize, height: usize) -> bool {
    l.works != Works::Span || y < 2 || y >= height - 2
}
/// Reserve verified source lots before generic live-object lookup masks or
/// claims their cells. The central lift deck stays available to native terrain.
pub(in crate::mesh) fn reserve_landmarks(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    districts(frame, cells, g, |site| {
        if site.indices(g.width).all(|index| !reserved[index]) {
            for index in site.indices(g.width) {
                reserved[index] = true;
            }
        }
    });
    duluth::reserve(frame, cells, g, reserved);
    heritage::reserve(frame, cells, g, reserved);
    for &l in LANDMARKS {
        let Some([left, top, width, height]) = landmark_plot(l, frame, cells, g) else {
            continue;
        };
        if (0..height)
            .filter(|&y| blocked(l, y, height))
            .any(|y| (0..width).any(|x| reserved[(top + y) * g.width + left + x]))
        {
            continue;
        }
        for y in (0..height).filter(|&y| blocked(l, y, height)) {
            reserved[(top + y) * g.width + left..(top + y) * g.width + left + width].fill(true);
        }
    }
}
pub(in crate::mesh) fn append_landmarks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    districts(frame, cells, g, |site| {
        if site.indices(g.width).any(|index| {
            claimed[index] || mesh.authored_cells.get(index).is_some_and(Option::is_some)
        }) {
            return;
        }
        append_district(mesh, g, site);
        for index in site.indices(g.width) {
            claimed[index] = true;
        }
    });
    duluth::append(mesh, frame, cells, g, claimed);
    heritage::append(mesh, frame, cells, g, claimed);
    for &l in LANDMARKS {
        let Some([left, top, width, height]) = landmark_plot(l, frame, cells, g) else {
            continue;
        };
        let occupied = (0..height).filter(|&y| blocked(l, y, height)).any(|y| {
            (0..width).any(|x| {
                let i = (top + y) * g.width + left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        });
        if occupied {
            continue;
        }
        let (west, _, _, _) = g.bounds(left, top);
        let (_, _, _, south) = g.bounds(left + width - 1, top + height - 1);
        let snow =
            crate::minnesota::snow_at(mesh.snow_ground, l.owner, l.at.map(|x| 2. * x as f32))
                >= 0.5;
        let w = width as f32;
        let start = mesh.solid.positions.len();
        let mut h = Structure {
            surface: &mut mesh.solid,
            grid: g,
            west,
            south,
        };
        let bridge_parts = lift_bridge::append(&mut h, l.works, snow);
        let range = start..mesh.solid.positions.len();
        if l.works == Works::Span {
            mesh.solid
                .cutaway_ranges
                .extend(bridge_parts);
            // Only complete individual steel members/panel bays reveal.
            // The true source triangle-ray test can fade a near rod or bay
            // without dissolving the entire foreground or distant towers.
            // Do not use a body-depth aperture (it sliced steel and tower
            // feet); native deck, low rail and masonry stay wholly opaque.
        } else {
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.depth_coverage_solid_ranges.push(range.clone());
        }
        mesh.rigid_buildings
            .push(super::super::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new(west + w * g.tile_width / 2., south - g.tile_height / 2.),
            });
        for y in 0..height {
            if blocked(l, y, height) {
                for x in 0..width {
                    claimed[(top + y) * g.width + left + x] = true;
                }
                super::super::mark_authored_rect(
                    mesh,
                    g,
                    [left, top + y, width, 1],
                    "north-city-landmark",
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn northern_landmarks_exactly_keep_public_bridge_deck_walkable() {
    use crate::mesh::tests as fixture;
    for &l in LANDMARKS {
        let [w, d] = l.span.map(|x| x * 2);
        let mut sources = Vec::new();
        for y in 0..d {
            for x in 0..w {
                let mut s =
                    fixture::source_with_tile(landmark_id(l, y), (x % 4) as u8, (y % 4) as u8, 6);
                s.tileset_id = l.bank.into();
                sources.push(s);
            }
        }
        let mut f = fixture::frame(w as u32, d as u32, sources);
        f.map_id = l.owner.into();
        f.grid_origin = bevy::prelude::IVec2::new(l.at[0] * 2, l.at[1] * 2);
        let g = GridGeometry {
            width: w,
            height: d,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; w * d],
            ..Default::default()
        };
        let mut claimed = vec![false; w * d];
        let mut reserved = vec![false; w * d];
        reserve_landmarks(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
        for y in 0..d {
            let expect = blocked(l, y, d);
            assert!(reserved[y * w..(y + 1) * w].iter().all(|&v| v == expect));
        }
        append_landmarks(
            &mut mesh,
            &f,
            &f.tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
        );
        assert_eq!(mesh.rigid_buildings.len(), 1);
        if l.works == Works::Span {
            use bevy::prelude::Vec3;
            use crate::occluder_fade as fade;
            assert_eq!(mesh.solid.cutaway_ranges.len(), 40);
            assert!(mesh.depth_coverage_solid_ranges.is_empty());
            let (opaque, groups) = fade::prepare(mesh.solid.clone());
            assert_eq!(groups.len(), 40);
            assert!(!opaque.indices.is_empty());
            assert!(opaque.positions.iter().any(|p| p[1] == 0.));
            assert!(fade::prepared_reveal_policies(&groups).iter().all(|&(coverage, depth, _)| !coverage && !depth));
            // Central suspension rod: from the south-facing camera toward
            // the road's centre. Only this one real near rod is occluding;
            // rear truss, the four towers, both crossbars and all far bays
            // must remain independently opaque. No source ray hits a root,
            // deck or low rail because they are not reveal groups at all.
            let start = Vec3::new(64., 20., 80.);
            let end = Vec3::new(64., 20., 32.);
            let hit: Vec<_> = groups.iter().filter(|g| fade::prepared_source_blocks(g, start, end)).collect();
            assert_eq!(hit.len(), 1);
            let (low, high) = fade::prepared_bounds(std::slice::from_ref(hit[0])).unwrap();
            assert!(high.x - low.x < 1.0 && low.z > 56. && high.z < 64.);
        }
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|v| v.iter().all(|n| n.is_finite()))
        );
        for y in 0..d {
            let should_claim = blocked(l, y, d);
            assert!(
                claimed[y * w..(y + 1) * w]
                    .iter()
                    .all(|&v| v == should_claim)
            );
        }
    }
}
