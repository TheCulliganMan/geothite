//! Route 4's two formal basins share the elevated native plaza. The source
//! painter reused water glyphs in nonwalkable ornamental border blocks; an
//! ordinary sea-level recess pulls them into artificial canyons. Fit only
//! those authenticated map cells after all native terrace and bank shaping.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, append_quad, ice_ground, new_bark,
};
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::VisualWorldFrame;

const MAP: &str = "MnR04C00R00";
/// Temporary CPU-only ownership label on the sculpture's actual vertices.
/// Cleared before final shader/vertex publication.
pub(super) const SCULPTURE: [f32; 2] = [42971., 13517.];

fn point(frame: &VisualWorldFrame, t: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
}
/// Exact *raw* block and water-glyph mask from MnR04's native 28x18
/// layout. The producer can lend a donor's block identifier (or Johto
/// standing-water geometry) while preserving this real native coordinate.
/// This prevents donor remapping from silently discarding a whole basin.
fn raw_basin(p: IVec2) -> Option<(usize, u16)> {
    let (x, z) = (p.x.div_euclid(4), p.y.div_euclid(4));
    if !(12..=16).contains(&x) {
        return None;
    }
    let block = match z {
        3 => {
            if x == 12 {
                0x08
            } else if x == 16 {
                0x09
            } else {
                0x44
            }
        }
        4..=7 | 11..=12 => {
            if x == 12 {
                0x41
            } else if x == 16 {
                0x42
            } else {
                0x07
            }
        }
        8 => {
            if x == 12 || x == 16 {
                0x40
            } else {
                0x46
            }
        }
        10 => {
            if x == 12 || x == 16 {
                0x43
            } else {
                0x47
            }
        }
        13 => {
            if x == 12 {
                0x0c
            } else if x == 16 {
                0x0d
            } else {
                0x45
            }
        }
        _ => return None,
    };
    let mask: u16 = match block {
        0x07 => 0xffff,
        0x08 => 0xeec0,
        0x09 => 0x7730,
        0x0c => 0x0cee,
        0x0d => 0x0377,
        0x41 => 0xeeee,
        0x42 => 0x7777,
        0x44 => 0xfff0,
        0x45 => 0x0fff,
        0x46 => 0x00ff,
        0x47 => 0xff00,
        _ => 0,
    };
    let ordinal = p.y.rem_euclid(4) * 4 + p.x.rem_euclid(4);
    (mask & (1u16 << ordinal) != 0).then_some((usize::from(z >= 10), block))
}

fn basin(frame: &VisualWorldFrame, t: &VisualTile) -> Option<usize> {
    let s = &t.source;
    if frame.scenery_map_at(t.column, t.row) != MAP || s.tile_index != 0x14 {
        return None;
    }
    let (basin, raw) = raw_basin(point(frame, t))?;
    let native = matches!(s.tileset_id.as_ref(), "park" | "mn_river_park")
        && (s.metatile_id == raw
            || (s.tileset_id.as_ref() == "park" && crate::cave_water::standing_water_source(s)));
    // WATER_21 receives an actual standing-water donor or a live native
    // seasonal identity. Block numbers in these aliases are not raw layout.
    let projected = raw == 7
        && ((s.tileset_id.as_ref() == "johto" && s.metatile_id == 0x35)
            || matches!(
                s.tileset_id.as_ref(),
                "mn_live_water" | "mn_live_ice" | "mn_live_ice_hole"
            ));
    (native || projected).then_some(basin)
}

pub(super) fn plaza_level(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    mesh: &TerrainMeshData,
) -> Option<f32> {
    let gather = |wide: bool| {
        let mut heights = cells
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let p = point(frame, t);
                let strip = (44..72).contains(&p.x) && (36..40).contains(&p.y);
                let near = wide
                    && (44..72).contains(&p.x)
                    && (12..56).contains(&p.y)
                    && raw_basin(p).is_none();
                (frame.scenery_map_at(t.column, t.row) == MAP
                    && (strip || near)
                    && matches!(t.source.tileset_id.as_ref(), "park" | "mn_river_park")
                    && matches!(t.source.tile_index, 0 | 6 | 0x16)
                    && (strip || t.source.metatile_id == 1))
                    .then(|| mesh.footing_heights.get(i).copied())
                    .flatten()
                    .filter(|h| h.is_finite())
            })
            .collect::<Vec<_>>();
        heights.sort_by(f32::total_cmp);
        (!heights.is_empty()).then(|| heights[heights.len() / 2])
    };
    gather(false).or_else(|| gather(true))
}

fn remove_sampled_water(surface: &mut SurfaceMeshData, slots: &[Option<usize>], g: &GridGeometry) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let center = ids
            .map(|i| Vec3::from_array(surface.positions[i]))
            .into_iter()
            .sum::<Vec3>()
            / 3.;
        let sample = new_bark::sampled_cell(&ids.map(|i| surface.uvs[i]), g)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        // Imported atlas copies outside the actual basin are not its water.
        let match_local = sample.is_some_and(|i| {
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            center.x >= w - g.tile_width
                && center.x <= e + g.tile_width
                && center.z >= n - g.tile_height
                && center.z <= s + g.tile_height
        });
        if !match_local {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}
fn remove_old_ice(
    surface: &mut SurfaceMeshData,
    slots: &[Option<usize>],
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let p = ids.map(|i| Vec3::from_array(surface.positions[i]));
        let center = (p[0] + p[1] + p[2]) / 3.;
        let owner = new_bark::cell_at(g, center.x, center.z)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        let lake_ice = ids.iter().all(|&i| {
            let uv = surface.uvs[i];
            uv[0] > 90000. && (uv[1] / 100000.).round() == 11.
        });
        let hole = owner.is_some_and(|i| cells[i].source.tileset_id.as_ref() == "mn_live_ice_hole")
            && ids.iter().all(|&i| surface.normals[i][1] > 0.80);
        let keep_sculpture = ids.iter().any(|&i| surface.uvs[i] == SCULPTURE);
        if owner.is_none() || keep_sculpture || !(lake_ice || hole) {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}

fn fit_sculpture(mesh: &mut TerrainMeshData, target: Option<f32>, unit: f32) {
    let bottom = mesh
        .solid
        .positions
        .iter()
        .zip(&mesh.solid.uvs)
        .filter(|(_, uv)| **uv == SCULPTURE)
        .map(|(p, _)| p[1])
        .fold(f32::INFINITY, f32::min);
    if !bottom.is_finite() {
        return;
    }
    let lift = target.map_or(0., |y| y - bottom - 0.025 * unit);
    for (p, uv) in mesh.solid.positions.iter_mut().zip(&mut mesh.solid.uvs) {
        if *uv == SCULPTURE {
            p[1] += lift;
            *uv = [0.; 2];
        }
    }
}

/// Formal basin water is a material-owned native surface, never an atlas
/// donor. UVs contain the exact source-space coordinate on all four corners.
const FORMAL_UV: [f32; 2] = [54000., -54000.];
fn append_formal_pool(mesh: &mut SurfaceMeshData, bounds: [f32; 4], level: f32, point: IVec2) {
    let [w, e, n, s] = bounds;
    let x = FORMAL_UV[0] + point.x as f32;
    let z = FORMAL_UV[1] + point.y as f32;
    append_quad(
        mesh,
        [[w, level, n], [w, level, s], [e, level, s], [e, level, n]],
        [0., 1., 0.],
        [[x, z], [x, z + 1.], [x + 1., z + 1.], [x + 1., z]],
        [0.055, 0.23, 0.25, 1.],
    );
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let unit = g.tile_width.min(g.tile_height);
    if cells.len() != g.width * g.height
        || !cells
            .iter()
            .any(|t| frame.scenery_map_at(t.column, t.row) == MAP)
    {
        fit_sculpture(mesh, None, unit);
        return;
    }
    let trace = std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some();
    let slots = cells.iter().map(|t| basin(frame, t)).collect::<Vec<_>>();
    if !slots.iter().any(Option::is_some) {
        if trace && frame.map_id.as_ref() == MAP {
            eprintln!(
                "northstar park basin no eligible raw water glyphs; origin={:?} grid={:?}",
                frame.grid_origin, frame.grid_size
            );
        }
        fit_sculpture(mesh, None, unit);
        return;
    }
    // The verified raw row 9 boardwalk is entirely FLOOR; its nominal source
    // datum is zero when a retained terrain slice omits that middle strip.
    // Prefer the actual fitted support of any visible boardwalk/near plaza.
    let sampled_plaza = plaza_level(frame, cells, mesh);
    let plaza = sampled_plaza.unwrap_or(0.0);
    let mut frozen = [false; 2];
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        if matches!(
            cells[i].source.tileset_id.as_ref(),
            "mn_live_ice" | "mn_live_ice_hole"
        ) {
            frozen[b] = true;
        }
    }
    if trace {
        eprintln!(
            "northstar park basin source: counts=({},{}) frozen={frozen:?} plaza={sampled_plaza:?} nominal={plaza} origin={:?}",
            slots.iter().filter(|s| **s == Some(0)).count(),
            slots.iter().filter(|s| **s == Some(1)).count(),
            frame.grid_origin
        );
    }
    let level = plaza - unit * 0.12;
    remove_sampled_water(&mut mesh.textured, &slots, g);
    remove_sampled_water(&mut mesh.animated_textured, &slots, g);
    remove_old_ice(&mut mesh.solid, &slots, cells, g);
    remove_old_ice(&mut mesh.animated_solid, &slots, cells, g);
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        if frozen[b] {
            let points = [[w, level, n], [w, level, s], [e, level, s], [e, level, n]];
            let t = cells[i];
            let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
            if t.source.tileset_id.as_ref() == "mn_live_ice_hole" {
                ice_ground::append_lake_hole(
                    &mut mesh.solid,
                    points,
                    g,
                    origin,
                    [t.source.subtile_column % 2, t.source.subtile_row % 2],
                );
            } else {
                ice_ground::append_lake(&mut mesh.solid, points, g, origin);
            }
        } else {
            append_formal_pool(&mut mesh.solid, [w, e, n, s], level, point(frame, cells[i]));
        }
        // Real swimmer/ice actor support follows the new visual sheet only
        // on native basin core cells. The authored blocked trim is unchanged.
        if raw_basin(point(frame, cells[i])).is_some_and(|(_, raw)| raw == 7) {
            if let Some(height) = mesh.footing_heights.get_mut(i) {
                *height = level;
            }
        }
        // Narrow, low dressed limestone lip inside each exact wet-to-dry
        // contact. No overhang onto the public path or existing outer coping.
        for (dx, dz, bounds) in [
            (-1, 0, [w, w + unit * 0.075, n, s]),
            (1, 0, [e - unit * 0.075, e, n, s]),
            (0, -1, [w, e, n, n + unit * 0.075]),
            (0, 1, [w, e, s - unit * 0.075, s]),
        ] {
            let (x, z) = ((i % g.width) as isize + dx, (i / g.width) as isize + dz);
            if x < 0 || z < 0 || x >= g.width as isize || z >= g.height as isize {
                continue;
            }
            if slots[z as usize * g.width + x as usize].is_some() {
                continue;
            }
            let [a, b, c, d] = bounds;
            super::modeled_interiors::architecture_box(
                &mut mesh.solid,
                [a, b, level - unit * 0.04, level + unit * 0.027, c, d],
                [0.58, 0.53, 0.44],
            );
        }
    }
    fit_sculpture(
        mesh,
        slots.iter().any(|v| *v == Some(1)).then_some(level),
        unit,
    );
    if std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some() {
        eprintln!(
            "northstar shallow formal park basins: {} cells level={level} plaza={plaza} unit={unit}",
            slots.iter().filter(|v| v.is_some()).count()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn formal_pool_optics_contour_covers_exact_native_wet_dry_boundary_without_internal_edges() {
        use std::collections::BTreeSet;
        // Read the actual WESL contour, rather than maintaining a second,
        // independently guessed copy of the basin in this test. Each pair
        // is a source-cell corner. Expand its axis-aligned segments into
        // unit edges and compare against the raw wet-cell mask.
        let shader = include_str!("../voxel_surface.wesl");
        let edge = |a: (i32, i32), b: (i32, i32)| if a < b { (a,b) } else { (b,a) };
        for (basin, label) in [(0, "FORMAL_NORTH_BOUNDARY"), (1, "FORMAL_SOUTH_BOUNDARY")] {
            let rows = shader.split_once(&format!("const {label}:")).unwrap().1
                .split_once("= array<vec2<f32>,12>(").unwrap().1
                .split_once(");").unwrap().0;
            let points = rows.split("vec2<f32>(").skip(1).map(|part| {
                let pair = part.split_once(')').unwrap().0.split_once(',').unwrap();
                let x = pair.0.trim().parse::<f32>().unwrap();
                let z = pair.1.trim().parse::<f32>().unwrap();
                assert_eq!(x.fract(),0.);
                assert_eq!(z.fract(),0.);
                (x as i32,z as i32)
            }).collect::<Vec<_>>();
            assert_eq!(points.len(),12);
            let mut contour = BTreeSet::new();
            for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)) {
                assert!(a!=b && (a.0==b.0 || a.1==b.1));
                let step=((b.0-a.0).signum(),(b.1-a.1).signum());
                let mut q=a;
                while q!=b {
                    let next=(q.0+step.0,q.1+step.1);
                    assert!(contour.insert(edge(q,next)),"duplicate contour segment");
                    q=next;
                }
            }
            let wet=|x,z| raw_basin(IVec2::new(x,z)).is_some_and(|(owner,_)|owner==basin);
            let mut actual=BTreeSet::new();
            for z in 12..56 {
                for x in 48..68 {
                    if !wet(x,z) {continue;}
                    for ((nx,nz),a,b) in [
                        ((x,z-1),(x,z),(x+1,z)),
                        ((x+1,z),(x+1,z),(x+1,z+1)),
                        ((x,z+1),(x+1,z+1),(x,z+1)),
                        ((x-1,z),(x,z+1),(x,z)),
                    ] {
                        if !wet(nx,nz) {actual.insert(edge(a,b));}
                    }
                }
            }
            assert_eq!(contour,actual,"shader must see precisely the real wet/dry contour");
            // The signed-free distance to a true finite boundary is
            // continuous at both former artificial x52/x64 seams.
            let distance=|x:f32,z:f32| points.iter().zip(points.iter().cycle().skip(1))
                .map(|(&(ax,az),&(bx,bz))| {
                    let a=bevy::prelude::Vec2::new(ax as f32,az as f32);
                    let b=bevy::prelude::Vec2::new(bx as f32,bz as f32);
                    let segment=b-a;
                    let delta=bevy::prelude::Vec2::new(x,z)-a;
                    (delta-segment*(delta.dot(segment)/segment.length_squared()).clamp(0.,1.)).length()
                }).fold(f32::INFINITY,f32::min);
            let z=if basin==0 {22.} else {48.};
            for x in [52.,64.] {
                assert!((distance(x-0.01,z)-distance(x+0.01,z)).abs()<0.021);
                assert!(distance(x,z)>2.9,"former internal seam is not shoreline");
            }
        }
    }

    #[test]
    fn cropped_native_park_keeps_actual_static_or_projected_water_without_plaza_samples() {
        use bevy::prelude::{Handle, UVec2, Vec2};
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            grid_origin: IVec2::new(52, 16),
            grid_size: UVec2::new(2, 2),
            tile_size: Vec2::splat(8.),
            tiles: (0..4)
                .map(|i| VisualTile {
                    column: i % 2,
                    row: i / 2,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: 0x35,
                        subtile_column: (i % 2) as u8,
                        subtile_row: (i / 2) as u8,
                        tile_index: 0x14,
                    },
                })
                .collect(),
            ..Default::default()
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![-16.; 4],
            ..Default::default()
        };
        finish(&mut mesh, &frame, &cells, &g);
        assert!(mesh.textured.indices.is_empty());
        assert_eq!(
            mesh.solid
                .uvs
                .iter()
                .filter(|uv| uv[0] >= FORMAL_UV[0]
                    && uv[1] >= FORMAL_UV[1]
                    && uv[1] < FORMAL_UV[1] + 100.)
                .count(),
            16
        );
        assert_eq!(mesh.animated_textured.indices.len(), 0);
        assert!(
            mesh.footing_heights
                .iter()
                .all(|y| (*y + 0.96).abs() < 0.00001)
        );
        assert!(
            mesh.solid
                .positions
                .iter()
                .zip(&mesh.solid.uvs)
                .filter(|(_, uv)| uv[0] >= FORMAL_UV[0]
                    && uv[1] >= FORMAL_UV[1]
                    && uv[1] < FORMAL_UV[1] + 100.)
                .all(|(p, _)| (p[1] + 0.96).abs() < 0.00001)
        );
        assert_eq!(mesh.solid.uvs[0], [54052., -53984.]);
        assert_eq!(mesh.solid.uvs[2], mesh.solid.uvs[0].map(|v| v + 1.));
        // Exact dry hoop course does not acquire water even if an unrelated
        // projected source happened to reuse the same glyph.
        let mut t = frame.tiles[0].clone();
        t.column = 0;
        t.row = 18;
        assert_eq!(basin(&frame, &t), None);
    }

    #[test]
    fn exact_park_basin_source_only_authorizes_native_water_glyphs_in_two_footprints() {
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            ..Default::default()
        };
        let mut t = super::super::tests::frame(
            1,
            1,
            vec![super::super::tests::source_with_tile(7, 0, 0, 0x14)],
        )
        .tiles
        .remove(0);
        t.source = VisualTileSource {
            tileset_id: "park".into(),
            metatile_id: 0x41,
            subtile_column: 1,
            subtile_row: 0,
            tile_index: 0x14,
        };
        t.column = 49;
        t.row = 24;
        assert_eq!(basin(&frame, &t), Some(0));
        t.row = 45;
        assert_eq!(basin(&frame, &t), Some(1));
        t.source.tile_index = 0x15;
        assert_eq!(basin(&frame, &t), None);
        t.source.tile_index = 0x14;
        t.column = 47;
        assert_eq!(basin(&frame, &t), None);
    }
}
