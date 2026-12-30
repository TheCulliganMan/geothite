//! The five Glacier Line approaches and the disused Iron Range siding.
//! Coordinates are local to the owner, even when seen from a connecting road.

use bevy::math::IVec2;
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame, glacier_line};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData};

#[path = "glacier_viaduct.rs"]
mod viaduct;
pub(crate) use viaduct::origin as rail_origin;

// In earlier packs a station can exist without any track behind it. Check
// the same source drawings as the deck before showing cars at a platform.
pub(crate) fn has_track(frame: &VisualWorldFrame, p: IVec2, point: [f32; 3]) -> bool {
    if p.min_element() < 0 || p.cmpge(frame.grid_size.as_ivec2()).any() {
        return false;
    }
    if !viaduct::platform(point) {
        return viaduct::overhead(frame, p, point);
    }
    let (x, y) = (p.x as u32, p.y as u32);
    let owner = frame.scenery_map_at(x, y);
    let local = frame.scenery_grid_origin_at(x, y) + p;
    let here = |tile: &&VisualTile| tile.column == x && tile.row == y;
    let index = y as usize * frame.grid_size.x as usize + x as usize;
    frame
        .tiles
        .get(index)
        .filter(here)
        .or_else(|| frame.tiles.iter().find(here))
        .is_some_and(|tile| track_cell(owner, local, &tile.source))
}

// Terrain fitting and the train must recognize the same projection.
// A plain track drawing can resolve to its Modern donor even when the
// end stop alongside it retains the extended regional sheet.
pub(in crate::mesh) fn track_cell(owner: &str, local: IVec2, source: &VisualTileSource) -> bool {
    let Some(kind) = track(owner, local.x.div_euclid(4), local.y.div_euclid(4)) else {
        return false;
    };
    drawing(owner, kind, source).is_some_and(|art| {
        art.get(usize::from(source.subtile_row)) == Some(&source.tile_index)
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    West,
    East,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Track {
    Plain,
    Crossing,
    Buffer(End),
}

// Positions are 32px metatiles. Match both the live extended sheet and the
// original Modern drawing recovered by the host's regional art resolver.
fn track(map: &str, x: i32, y: i32) -> Option<Track> {
    use End::{East, West};
    use Track::{Buffer, Crossing, Plain};
    Some(match (map, x, y) {
        ("MnWinona", 0..=11, 0)
        | ("MnDetroitLakes", 0..=9, 0)
        | ("MnStPaul", 0..=8, 0)
        | ("MnStCloud", 16..=23, 0)
        | ("MnStaplesRailJunction", 0..=15, 1)
        | ("MnR09C01R00", 12..=17 | 19..=22, 15) => Plain,
        ("MnWinona", 12, 0)
        | ("MnDetroitLakes", 10, 0)
        | ("MnStPaul", 9, 0)
        | ("MnR09C01R00", 23, 15) => Buffer(East),
        ("MnStCloud", 15, 0) | ("MnR09C01R00", 11, 15) => Buffer(West),
        ("MnR09C01R00", 18, 15) => Crossing,
        _ => return None,
    })
}

fn drawing(map: &str, track: Track, s: &VisualTileSource) -> Option<[u16; 4]> {
    let edge = match track {
        Track::Buffer(End::West) => s.subtile_column == 0,
        Track::Buffer(End::East) => s.subtile_column == 3,
        _ => false,
    };
    let buffer = matches!(track, Track::Buffer(_)) && map != "MnR09C01R00";
    let crossing = track == Track::Crossing;
    let modern = [0x36, if crossing { 0x06 } else { 0x46 }, 0x36, 0x06];
    let sheet = s.tileset_id.as_ref();
    let id = s.metatile_id;
    if sheet == "johto_modern" && !buffer && id == 0x7e + u16::from(crossing) {
        return Some(modern);
    }
    match (map, sheet) {
        ("MnWinona", "johto_glacier_rail") if id == 0x80 + u16::from(buffer) => {}
        ("MnDetroitLakes", "mn_detroit_lakes_glacier_rail") if id == 0x89 + u16::from(buffer) => {}
        ("MnStPaul", "kanto_glacier_rail") if id == 0x83 + u16::from(buffer) => {
            return Some(if edge {
                [0x84, 0x85, 0x86, 0x83]
            } else {
                [0x80, 0x81, 0x82, 0x83]
            });
        }
        ("MnStCloud", "mn_outdoor_modern_stairs_glacier_rail")
            if id == if buffer { 0x81 } else { 0x7e } =>
        {
            return Some(if edge {
                [0x80, 0x82, 0x83, 0x06]
            } else {
                modern
            });
        }
        ("MnR09C01R00", "mn_winter_iron_range") if id == 0x83 + u16::from(crossing) => {
            return Some([0x35, if crossing { 0x06 } else { 0x48 }, 0x35, 0x06]);
        }
        _ => return None,
    }
    Some(if edge {
        [0xc1, 0xc2, 0xc3, 0xc0]
    } else {
        [0x9d, 0x9e, 0x9f, 0xc0]
    })
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    for (i, first) in cells.iter().enumerate() {
        let source = &first.source;
        if source.subtile_column != 0
            || source.subtile_row != 0
            || !matches!(source.metatile_id, 0x7e..=0x81 | 0x83..=0x84 | 0x89..=0x8a)
        {
            continue;
        }
        let (col, row) = (i % g.width, i / g.width);
        if col + 4 > g.width || row + 4 > g.height {
            continue;
        }
        let owner = frame.scenery_map_at(col as u32, row as u32);
        let origin = frame.scenery_grid_origin_at(col as u32, row as u32);
        let local = origin + IVec2::new(col as i32, row as i32);
        if local.x % 4 != 0 || local.y % 4 != 0 {
            continue;
        }
        let Some(kind) = track(owner, local.x / 4, local.y / 4) else {
            continue;
        };
        let block = (0..16).map(|k| (i + (k / 4) * g.width + k % 4, k % 4, k / 4));
        if block.clone().any(|(index, x, y)| {
            let s = &cells[index].source;
            claimed[index]
                || reserved[index]
                || mesh.authored_cells[index].is_some()
                || s.tileset_id != source.tileset_id
                || s.metatile_id != source.metatile_id
                || usize::from(s.subtile_column) != x
                || usize::from(s.subtile_row) != y
                || frame.scenery_map_at((col + x) as u32, (row + y) as u32) != owner
                || drawing(owner, kind, s).is_none_or(|glyphs| glyphs[y] != s.tile_index)
        }) {
            continue;
        }
        let siding = owner == "MnR09C01R00";
        let snow=crate::minnesota::frame_snow_cover(frame,owner,[local.x as f32,local.y as f32])>=0.5;
        let (w, _, n, _) = g.bounds(col, row);
        let (_, e, _, s) = g.bounds(col + 3, row + 2);
        // Render the dead industrial spur independently. The passenger track
        // is one swept surface shared with the intervening open country.
        if !siding {
            super::append_solid_quad(
                &mut mesh.solid,
                [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                [0., 1., 0.],
                if snow {[0.73,0.82,0.87,1.]} else {[0.24,0.28,0.31,1.]},
            );
        } else {
            for x in 0..4 {
                let (west, east, _, _) = g.bounds(col + x, row);
                let seed = (local.x as u32 + x as u32).wrapping_mul(0x85ebca6b)
                    ^ (local.y as u32).wrapping_mul(0xc2b2ae35);
                super::column(
                    &mut mesh.solid,
                    [west, east, n, s],
                    kind == Track::Crossing,
                    seed,
                    [0.32, 0.26, 0.21],snow,
                );
            }
        }
        for (index, _, y) in block {
            if y < 3 {
                claimed[index] = true;
                mesh.authored_cells[index] = Some(if siding {
                    "northstar/ore-siding"
                } else {
                    "northstar/glacier-rail"
                });
            }
        }
        // The old pixel buffers on the three intermediate approaches are
        // source fingerprints only. The two terminals face outwards.
        let stop = match (owner, local.x, kind) {
            ("MnDetroitLakes", 0, _) => Some((End::West, glacier_line::station_height(0))),
            ("MnWinona" | "MnR09C01R00", _, Track::Buffer(end)) => Some((end, 0.)),
            _ => None,
        };
        if let Some((end, height)) = stop {
            finish(&mut mesh.solid, [w, e, n, s], end, siding, height * 4.);
        }
    }
    viaduct::append(mesh, frame, g);
}

fn finish(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], end: End, siding: bool, deck: f32) {
    let u = (s - n) / 3.;
    let x = |distance: f32| match end {
        End::West => w + distance * (e - w) / 4.,
        End::East => e - distance * (e - w) / 4.,
    };
    let mut piece = |[a, b, y, h, z, t]: [f32; 6], color| {
        super::block(
            out,
            [
                x(a).min(x(b)),
                x(a).max(x(b)),
                (y + deck) * u,
                (h + deck) * u,
                n + z * u,
                n + t * u,
            ],
            color,
        )
    };
    let iron = [0.065, 0.115, 0.14];
    let brass = [0.96, 0.55, 0.12];
    let timber = [0.36, 0.15, 0.078];
    for z in [0.5, 2.5] {
        piece([0.1, 1.45, 0.14, 0.29, z - 0.17, z + 0.17], iron);
        piece([0.3, 0.65, 0.29, 1.23, z - 0.16, z + 0.16], iron);
        piece([0.65, 0.94, 0.29, 0.67, z - 0.11, z + 0.11], iron);
    }
    piece([0.6, 0.94, 0.69, 1.17, 0.08, 2.92], timber);
    for z in [0.5, 2.5] {
        piece([0.94, 1.12, 0.79, 1.08, z - 0.19, z + 0.19], iron);
    }
    if !siding {
        piece([0.29, 0.95, 1.17, 1.29, 0.08, 2.92], brass);
        piece([0.43, 0.78, 1.29, 1.93, 1.21, 1.79], iron);
        piece([0.38, 0.83, 1.49, 1.8, 1.29, 1.71], [1.35, 0.057, 0.024]);
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::UVec2;
    use crystal_render_api::VisualSourceRegion;

    use super::*;

    fn tiles(sheet: &str, id: u16, rows: [u16; 4]) -> Vec<VisualTile> {
        (0..16)
            .map(|i| VisualTile {
                column: i % 4,
                row: i / 4,
                source: VisualTileSource {
                    tileset_id: sheet.into(),
                    metatile_id: id,
                    subtile_column: (i % 4) as u8,
                    subtile_row: (i / 4) as u8,
                    tile_index: rows[(i / 4) as usize],
                },
                texture: Default::default(),
                priority: false,
                animation_frames: None,
            })
            .collect()
    }

    fn render(
        frame: &VisualWorldFrame,
        tiles: &[VisualTile],
        reserved: &[bool],
    ) -> TerrainMeshData {
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            footing_heights: vec![0.; 16],
            ..Default::default()
        };
        let mut claimed = [false; 16];
        super::super::append(
            &mut mesh,
            frame,
            &tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
            reserved,
        );
        assert_eq!(mesh.footing_heights, [0.; 16]);
        assert_eq!(claimed[12..], [false; 4]);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|&[x, y, z]| (0.0..=32.).contains(&x)
                    && (0.0..=24.).contains(&z)
                    && y.is_finite())
        );
        mesh
    }

    #[test]
    fn platform_rails_join_beneath_the_train_without_claiming_the_door() {
        let view = VisualWorldFrame {
            map_id: "MnStaplesStation".into(),
            grid_origin: IVec2::new(4, 8),
            ..Default::default()
        };
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let block = tiles("train_station", 0x14, [0x1f, 0x31, 0x11, 0x11]);
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        mesh.authored_cells[6] = Some("train:stationary-body");
        let mut claimed = [false; 16];
        claimed[6] = true;
        let mut reserved = [false; 16];
        reserved[3] = true;
        super::super::append_platform_track(
            &mut mesh,
            &view,
            &block.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
            &reserved,
        );
        assert_eq!(mesh.authored_cells[6], Some("train:stationary-body"));
        assert_eq!(claimed[8..12], [true, true, false, false]);
        for x in [0., 8., 16., 24.] {
            for z in [8., 24.] {
                assert!(
                    mesh.solid.positions.iter().any(|p| p[0] == x
                        && (p[1] - 1.12).abs() < 0.001
                        && (p[2] - z).abs() < 0.53)
                );
            }
        }
        assert!(mesh.solid.positions.iter().all(|p| p[0] <= 24.));
    }

    #[test]
    fn the_same_grade_survives_a_connected_map_handoff() {
        let track = tiles("johto_modern", 0x7e, [0x36, 0x46, 0x36, 6]);
        let mut view = VisualWorldFrame {
            map_id: "MnWinona".into(),
            ..Default::default()
        };
        let grade = render(&view, &track, &[false; 16]);
        assert!(grade.solid.positions.iter().any(|p| p[1] > 1.12));
        assert_eq!(
            grade,
            render(
                &view,
                &tiles("johto_glacier_rail", 0x80, [0x9d, 0x9e, 0x9f, 0xc0]),
                &[false; 16]
            )
        );
        view.map_id = "MnR01C00R00".into();
        view.grid_origin = IVec2::new(128, 12);
        assert!(
            render(&view, &track, &[false; 16])
                .solid
                .positions
                .is_empty()
        );
        view.source_regions = vec![
            VisualSourceRegion {
                map_id: view.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::splat(128),
            },
            VisualSourceRegion {
                map_id: "MnWinona".into(),
                origin: view.grid_origin,
                size: UVec2::new(64, 56),
            },
        ]
        .into();
        assert_eq!(grade, render(&view, &track, &[false; 16]));
    }

    #[test]
    fn detroit_buffer_and_signal_stand_on_the_elevated_rails() {
        let view = VisualWorldFrame {
            map_id: "MnDetroitLakes".into(),
            ..Default::default()
        };
        let block = tiles(
            "mn_detroit_lakes_glacier_rail",
            0x89,
            [0x9d, 0x9e, 0x9f, 0xc0],
        );
        let mesh = render(&view, &block, &[false; 16]);
        let deck = 32. * glacier_line::station_height(0);
        let on_rail = |point: &[f32; 3]| (point[1] - deck - 1.12).abs() < 0.001;
        let colored = mesh.solid.positions.iter().zip(&mesh.solid.colors);
        assert!(colored.clone().any(|(p, c)| c[0] > 1. && p[1] > deck + 12.));
        for z in [4., 20.] {
            // Each shoe touches a running rail and straddles it by 1.36 px.
            for edge in [z - 1.36, z + 1.36] {
                assert!(
                    mesh.solid
                        .positions
                        .iter()
                        .any(|p| (p[0] - 0.8).abs() < 0.001
                            && on_rail(p)
                            && (p[2] - edge).abs() < 0.001)
                );
            }
        }
        let mut reserved = [false; 16];
        reserved[8] = true;
        assert!(render(&view, &block, &reserved).solid.positions.is_empty());
    }

    #[test]
    fn siding_crossing_stays_flush_and_custom_art_wins_the_whole_block() {
        let view = VisualWorldFrame {
            map_id: "MnR09C01R00".into(),
            grid_origin: IVec2::new(72, 60),
            ..Default::default()
        };
        let mut track = tiles("mn_winter_iron_range", 0x84, [0x35, 6, 0x35, 6]);
        let mesh = render(&view, &track, &[false; 16]);
        assert!(mesh.authored_cells[..12].iter().all(Option::is_some));
        assert!(mesh.solid.positions.iter().all(|p| p[1] <= 1.12));
        let mut reserved = [false; 16];
        reserved[7] = true;
        assert!(render(&view, &track, &reserved).solid.positions.is_empty());
        track[13].source.tile_index = 0;
        assert!(
            render(&view, &track, &[false; 16])
                .solid
                .positions
                .is_empty()
        );
    }

    #[test]
    #[ignore = "requires a local Minnesota CRYSTAL_INTERIOR_PACK"]
    fn every_compiled_approach_has_two_continuous_rails() {
        let path = std::env::var("CRYSTAL_INTERIOR_PACK").expect("Minnesota pack");
        let loaded =
            crystal_assets::read_loaded_verified_compiled_game_pack(path).expect("verified pack");
        let pack = loaded.pack();
        for (owner, start, end, y) in [
            ("MnDetroitLakes", 0, 10, 0),
            ("MnStaplesRailJunction", 0, 15, 1),
            ("MnStCloud", 15, 23, 0),
            ("MnStPaul", 0, 9, 0),
            ("MnWinona", 0, 12, 0),
            ("MnR09C01R00", 11, 23, 15),
        ] {
            let map = &pack.data().maps[owner];
            let sheet = &map.attributes.tileset_name;
            let layout = &pack.runtime_files()[&format!("data/tilesets/{sheet}_metatiles.bin")];
            for x in start..=end {
                let id = map.blocks[y * usize::from(map.attributes.width) + x];
                let mut block = tiles(sheet, id, [0; 4]);
                for (i, tile) in block.iter_mut().enumerate() {
                    tile.source.tile_index = layout[usize::from(id) * 16 + i].into();
                }
                let view = VisualWorldFrame {
                    map_id: owner.into(),
                    grid_origin: IVec2::new(x as i32 * 4, y as i32 * 4),
                    ..Default::default()
                };
                let mesh = render(&view, &block, &[false; 16]);
                for edge in [0., 32.] {
                    let mut height = 1.12;
                    if owner != "MnR09C01R00" {
                        let [west, north] = glacier_line::map_origin(owner).expect("station city");
                        let endpoint = [
                            west as f32 + x as f32 + edge / 32.,
                            north as f32 + y as f32 + 0.375,
                        ];
                        height += 32.
                            * glacier_line::path()
                                .iter()
                                .find(|p| p[..2] == endpoint)
                                .expect("rail joint")[2];
                    }
                    for z in [4., 20.] {
                        assert!(
                            mesh.solid.positions.iter().any(|p| p[0] == edge
                                && (p[1] - height).abs() < 0.001
                                && (p[2] - z).abs() < 0.53),
                            "rail gap in {owner} at block ({x},{y}), x={edge}, z={z}"
                        );
                    }
                }
            }
        }
    }
}
