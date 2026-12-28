//! Precisely source-owned historic public lots. Bemidji's unique winter
//! art does not match the general facade recognizer; Itasca's two
//! original gatehouse entries face east/west rather than the camera.
use super::*;
use crate::{interior_models::Model, model_storage::include_model};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Site {
    map: &'static str,
    bank: &'static str,
    origin: [i32; 2],
    span: [usize; 2],
    door: [i32; 2],
    kind: u8,
}
const SITES: &[Site] = &[
    Site {
        map: "MnBemidji",
        bank: "mn_winter_bemidji",
        origin: [8, 32],
        span: [4, 6],
        door: [9, 37],
        kind: 0,
    },
    Site {
        map: "MnLakeItasca",
        bank: "mn_headwaters",
        origin: [44, 22],
        span: [4, 4],
        door: [43, 24],
        kind: 1,
    },
    Site {
        map: "MnR14C00R00",
        bank: "mn_itasca_thaw",
        origin: [0, 40],
        span: [4, 4],
        door: [4, 42],
        kind: 2,
    },
];
fn metatile(site: Site, x: usize, y: usize) -> u16 {
    if site.kind == 0 {
        [[0x9d, 0x9e], [0x9f, 0xa0], [0xa1, 0xa2]][y / 4][x / 4]
    } else {
        [[0x08, 0x09], [0x10, 0x11]][y / 4][x / 4]
    }
}
fn plot(
    site: Site,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<[usize; 4]> {
    let tile = cells.iter().find(|t| {
        frame.scenery_map_at(t.column, t.row) == site.map && {
            let o = frame.scenery_grid_origin_at(t.column, t.row);
            [o.x + t.column as i32, o.y + t.row as i32] == site.origin.map(|v| v * 2)
        }
    })?;
    let (l, t) = (tile.column as usize, tile.row as usize);
    let [w, d] = site.span.map(|v| v * 2);
    if l + w > g.width || t + d > g.height {
        return None;
    }
    (0..d)
        .all(|y| {
            (0..w).all(|x| {
                let t = cells[(t + y) * g.width + l + x];
                let s = &t.source;
                frame.scenery_map_at(t.column, t.row) == site.map
                    && (s.tileset_id.as_ref() == site.bank
                        || match site.kind {
                            0 => s.tileset_id.as_ref() == "johto_modern",
                            _ => s.tileset_id.as_ref() == "johto",
                        })
                    && s.metatile_id == metatile(site, x, y)
                    && s.subtile_column as usize == x % 4
                    && s.subtile_row as usize == y % 4
            })
        })
        .then_some([l, t, w, d])
}
fn asset(site: Site, snow: bool) -> &'static Model {
    static HOUSE: OnceLock<Model> = OnceLock::new();
    static HOUSE_SNOW: OnceLock<Model> = OnceLock::new();
    static GATE: OnceLock<Model> = OnceLock::new();
    static GATE_SNOW: OnceLock<Model> = OnceLock::new();
    match (site.kind == 0, snow) {
        (true, false) => HOUSE.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/bemidji_heritage_house.mesh.json"
            ))
            .expect("original Bemidji Heritage House")
        }),
        (true, true) => HOUSE_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/bemidji_heritage_house_snow.mesh.json"
            ))
            .expect("original snowy Bemidji Heritage House")
        }),
        (false, false) => GATE.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/itasca_gatehouse.mesh.json"
            ))
            .expect("original Itasca Gatehouse")
        }),
        (false, true) => GATE_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/itasca_gatehouse_snow.mesh.json"
            ))
            .expect("original snowy Itasca Gatehouse")
        }),
    }
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    for &site in SITES {
        let Some([l, t, w, d]) = plot(site, frame, cells, g) else {
            continue;
        };
        if (0..d).any(|y| (0..w).any(|x| reserved[(t + y) * g.width + l + x])) {
            continue;
        }
        for y in t..t + d {
            reserved[y * g.width + l..y * g.width + l + w].fill(true);
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for &site in SITES {
        let Some([l, t, w, d]) = plot(site, frame, cells, g) else {
            continue;
        };
        if (0..d).any(|y| {
            (0..w).any(|x| {
                let i = (t + y) * g.width + l + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        }) {
            continue;
        }
        let (west, _, north, _) = g.bounds(l, t);
        let (_, east, _, south) = g.bounds(l + w - 1, t + d - 1);
        let snow =
            crate::minnesota::frame_snow_cover(frame, site.map, site.door.map(|v| v as f32 * 2.))
                >= 0.5;
        // Permanent opaque foundation closes any gaps under the sculpted
        // building, within the same old blocked course (never the warp).
        for y in 0..d {
            for x in 0..w {
                claimed[(t + y) * g.width + l + x] = true;
                let (a, b, n, z) = g.bounds(l + x, t + y);
                super::super::super::append_solid_quad(
                    &mut mesh.solid,
                    [[a, 0., n], [a, 0., z], [b, 0., z], [b, 0., n]],
                    Vec3::Y.to_array(),
                    if snow {[0.78,0.86,0.91,1.]}else{[0.35,0.36,0.32,1.]},
                );
            }
        }
        let start = mesh.solid.positions.len();
        let first_index = mesh.solid.indices.len();
        if site.kind == 0 {
            asset(site, snow).append_fitted(
                &mut mesh.solid,
                [
                    west + 0.05 * g.tile_width,
                    east - 0.05 * g.tile_width,
                    north + 0.05 * g.tile_height,
                    south - 0.05 * g.tile_height,
                ],
                0.,
                9.0 * g.tile_height,
            );
        } else {
            // Fit in temporary local east/north axes and rotate the exact
            // side-facing facade. The west-side normal transform is proper
            // rotation; east mirrors the x-offset door, requiring winding.
            let (width, depth) = (east - west, south - north);
            asset(site, snow).append_fitted(
                &mut mesh.solid,
                [
                    0.05 * g.tile_height,
                    depth - 0.05 * g.tile_height,
                    0.05 * g.tile_width,
                    width - 0.05 * g.tile_width,
                ],
                0.,
                6.3 * g.tile_height,
            );
            for p in &mut mesh.solid.positions[start..] {
                let [x, y, z] = *p;
                *p = [
                    if site.kind == 1 { east - z } else { west + z },
                    y,
                    north + x,
                ];
            }
            for n in &mut mesh.solid.normals[start..] {
                let [x, y, z] = *n;
                *n = [if site.kind == 1 { -z } else { z }, y, x];
            }
            if site.kind == 2 {
                for tri in mesh.solid.indices[first_index..].chunks_exact_mut(3) {
                    tri.swap(1, 2);
                }
            }
        }
        let range = start..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.depth_coverage_solid_ranges.push(range.clone());
        // Native original door coordinate, including side gates adjacent
        // to the building footprint, anchors the existing reveal.
        let dx = (site.door[0] - site.origin[0]) as f32 * 2. + 1.;
        let dy = (site.door[1] - site.origin[1]) as f32 * 2. + 1.;
        mesh.rigid_buildings
            .push(crate::mesh::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new(west + dx * g.tile_width, north + dy * g.tile_height),
            });
        crate::mesh::mark_authored_rect(mesh, g, [l, t, w, d], "northstar/heritage-headwaters");
    }
}
#[cfg(test)]
#[test]
fn heritage_and_side_gate_exact_source_plot_and_climate_geometry() {
    use crate::mesh::tests as fixture;
    for &site in SITES {
        let [w, d] = site.span.map(|n| n * 2);
        let mut sources = vec![];
        for y in 0..d {
            for x in 0..w {
                let mut s = fixture::source_with_tile(
                    metatile(site, x, y),
                    (x % 4) as u8,
                    (y % 4) as u8,
                    6,
                );
                s.tileset_id = site.bank.into();
                sources.push(s);
            }
        }
        let mut f = fixture::frame(w as u32, d as u32, sources);
        f.map_id = site.map.into();
        f.grid_origin = bevy::prelude::IVec2::new(site.origin[0] * 2, site.origin[1] * 2);
        let g = GridGeometry {
            width: w,
            height: d,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; w * d],
                snow_ground: Some(snow),
                ..Default::default()
            };
            let mut claimed = vec![false; w * d];
            let mut reserved = vec![false; w * d];
            reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
            assert!(reserved.iter().all(|&b| b));
            append(
                &mut mesh,
                &f,
                &f.tiles.iter().collect::<Vec<_>>(),
                &g,
                &mut claimed,
            );
            assert!(claimed.iter().all(|&b| b));
            assert_eq!(mesh.rigid_buildings.len(), 1);
            assert!(mesh.solid.indices.len() > 20_000);
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite()))
            );
        }
        f.tiles[1].source.metatile_id = 0x05;
        let mut reserved = vec![false; w * d];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
        assert!(!reserved.contains(&true));
    }
}
