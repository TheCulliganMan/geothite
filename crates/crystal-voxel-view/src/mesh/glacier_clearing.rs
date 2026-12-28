//! The maintained woodland verge along the Glacier Line.

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame, glacier_line};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};

pub(super) struct ClearingCell {
    index: usize,
    global: [i32; 2],
    local: [i32; 2],
    paint: [[f32;4];4],
    winter: bool,
}

// Cache only the sunlit strip. Every ground vertex uses its global 8px
// coordinates, keeping both the lighting and plant positions continuous.
const SHADE_DISTANCE: f32 = 5.;
static TRACK_DISTANCE: LazyLock<HashMap<[i32; 2], f32>> = LazyLock::new(|| {
    let mut distance = HashMap::new();
    for &[x, y, _] in glacier_line::path() {
        let (u, v) = (x * 4., y * 4.);
        for j in (v - SHADE_DISTANCE).ceil() as i32..=(v + SHADE_DISTANCE).floor() as i32 {
            for i in (u - SHADE_DISTANCE).ceil() as i32..=(u + SHADE_DISTANCE).floor() as i32 {
                let dx = u - i as f32;
                let dz = v - j as f32;
                let d = (dx * dx + dz * dz).sqrt();
                if d < SHADE_DISTANCE {
                    let nearest = distance.entry([i, j]).or_insert(SHADE_DISTANCE);
                    *nearest = nearest.min(d);
                }
            }
        }
    }
    distance
});

// Reserve before resolving live profiles, complete trees and detached groves.
// Every visible part of a block gets the same decision, including partial
// crowns at a chunk boundary and repeated trees in the outer scenery halo.
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<ClearingCell> {
    let mut clearing = Vec::new();
    if glacier_line::map_origin(&frame.map_id).is_none()
        && !frame
            .source_regions
            .iter()
            .any(|r| glacier_line::map_origin(&r.map_id).is_some())
    {
        return clearing;
    }
    for (index, tile) in cells.iter().enumerate() {
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let source = &tile.source;
        if !glacier_line::forest(owner, &source.tileset_id, source.metatile_id) {
            continue;
        }
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        let local = [origin.x + tile.column as i32, origin.y + tile.row as i32];
        if glacier_line::clears_trees(owner, &source.tileset_id, source.metatile_id, local)
            && let Some([x, y]) = glacier_line::map_origin(owner)
        {
            reserved[index] = true;
            clearing.push(ClearingCell {
                index,
                global: [x * 4 + local[0], y * 4 + local[1]],
                local,
                paint: [[0,0],[0,1],[1,1],[1,0]].map(|[dx,dz]| {
                    super::new_bark::regional_lawn_vertex(owner,frame.snow_ground,
                        [(local[0]+dx) as f32,(local[1]+dz) as f32])
                }),
                winter: crate::minnesota::frame_snow_cover(frame,owner,[local[0] as f32+0.5,local[1] as f32+0.5])>=0.5,
            });
        }
    }
    clearing
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    clearing: &[ClearingCell],
    claimed: &mut [bool],
) {
    for &ClearingCell {
        index,
        global: [x, y],
        local: [lx,lz],
        paint,
        winter,
    } in clearing
    {
        claimed[index] = true;
        mesh.authored_cells[index] = Some("northstar/glacier-verge");
        mesh.footing_heights[index] = 0.;
        let (w, e, n, s) = grid.bounds(index % grid.width, index / grid.width);
        let seed = (x as u32).wrapping_mul(0x85ebca6b) ^ (y as u32).wrapping_mul(0xc2b2ae35);
        let distances = [[x, y], [x, y + 1], [x + 1, y + 1], [x + 1, y]].map(|point| {
            TRACK_DISTANCE
                .get(&point)
                .copied()
                .unwrap_or(SHADE_DISTANCE)
        });
        append_quad_colors(
            &mut mesh.solid,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
            [0., 1., 0.],
            [[0,0],[0,1],[1,1],[1,0]].map(|[dx,dz]|[66000.+(lx+dx) as f32,-90000.+(lz+dz) as f32]),
            std::array::from_fn(|i|verge_vertex(paint[i],distances[i],winter)),
        );

        // Leave the ballast and sloping shoulders bare. Short, irregular
        // clumps distinguish the blocked verge from the adjoining paths.
        if seed % 5 >= 3 || distances.iter().any(|&distance| distance < 3.) {
            continue;
        }
        let unit = grid.tile_width.min(grid.tile_height);
        let offset = |bits: u32| (bits % 11) as f32 * 0.03 - 0.15;
        let root = Vec3::new(
            (w + e) * 0.5 + unit * offset(seed >> 16),
            0.,
            (n + s) * 0.5 + unit * offset(seed >> 8),
        );
        sedge(&mut mesh.solid, root, unit, seed,winter);
    }
}

// Only the actual verge owner's continuous vertex pigment is altered.
// The small ballast tint tracks distance from the original physical rail;
// no per-cell brightness hash, no pure summer green in winter.
fn verge_vertex(base:[f32;4],distance:f32,winter:bool)->[f32;4] {
    let edge=((SHADE_DISTANCE-distance)/SHADE_DISTANCE).clamp(0.,1.);
    let amount=edge*edge*if winter {0.065}else{0.11};
    let grit=if winter {[0.50,0.53,0.56]}else{[0.28,0.255,0.18]};
    std::array::from_fn(|i| if i==3 {1.}else{base[i]*(1.-amount)+grit[i]*amount})
}
fn sedge(mesh: &mut SurfaceMeshData, root: Vec3, unit:f32, seed:u32,winter:bool) {
    let dark = if winter {[0.23,0.25,0.21,1.]}else{[0.053, 0.139, 0.05, 1.]};
    let leaf = if winter {[0.36,0.34,0.26,1.]}else{[0.19, 0.32, 0.072, 1.]};
    let straw = if winter {[0.63,0.66,0.64,1.]}else{[0.68, 0.65, 0.235, 1.]};
    let unit=if winter {unit*0.65}else{unit};
    for i in 0..5 {
        let angle = (seed % 31) as f32 + i as f32 * std::f32::consts::TAU / 5.;
        let (sin, cos) = angle.sin_cos();
        let axis = Vec3::new(cos, 0., sin);
        let span = unit * (axis * 0.29 + Vec3::Y * (0.16 + 0.023 * i as f32));
        let width = Vec3::Y.cross(axis) * (unit * 0.08);
        let mid = root + span * 0.53;
        append_quad_colors(
            mesh,
            [root, mid - width, root + span, mid + width].map(|p| p.to_array()),
            span.cross(width).normalize().to_array(),
            [[0.; 2]; 4],
            [dark, leaf, straw, leaf],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, UVec2};
    use crystal_render_api::VisualSourceRegion;

    use super::{GridGeometry, TerrainMeshData, append, reserve};
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::mesh::{
        DeferredGroves, TerrainImageSamples, TileImageSample, build_terrain_mesh_internal,
    };

    #[test]
    fn detroit_and_route_fifteen_share_a_level_clearing_across_the_seam() {
        let sources = (0..32)
            .map(|i| {
                let mut s = source_with_tile(5, i % 4, i / 8, 0x1e);
                if i % 8 >= 4 {
                    s.tileset_id = "kanto".into();
                    s.metatile_id = 0x0f;
                }
                s
            })
            .collect();
        let mut view = frame(8, 4, sources);
        view.map_id = "MnDetroitLakes".into();
        view.grid_origin = IVec2::new(92, 4);
        view.source_regions = vec![
            VisualSourceRegion {
                map_id: view.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::new(96, 64),
            },
            VisualSourceRegion {
                map_id: "MnR15C00R00".into(),
                origin: IVec2::new(96, -12),
                size: UVec2::new(40, 80),
            },
        ]
        .into();
        let grid = GridGeometry {
            width: 8,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let render = |view: &crystal_render_api::VisualWorldFrame| {
            let mut reserved = [false; 32];
            let plots = reserve(view, &view.tiles.iter().collect::<Vec<_>>(), &mut reserved);
            assert_eq!(reserved, [true; 32]);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 32],
                footing_heights: vec![0.; 32],
                ..Default::default()
            };
            let mut claimed = [false; 32];
            append(&mut mesh, &grid, &plots, &mut claimed);
            assert_eq!(claimed, reserved);
            assert_eq!(
                mesh.solid
                    .positions
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|quad| quad.iter().all(|p| p[1] == 0.))
                    .count(),
                32
            );
            assert!(mesh.solid.positions.iter().any(|p| p[1] > 0.));
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| (0.0..=2.1).contains(&p[1]))
            );
            mesh.solid
        };
        let before = render(&view);
        // A live seasonal change uses the same exact source ownership, but
        // snowy verge pigment comes from the same native lawn as its neighbors.
        view.snow_ground=Some(true);
        let winter=render(&view);
        assert_eq!(winter.positions.len(),before.positions.len());
        assert!(winter.positions.chunks_exact(4).zip(winter.colors.chunks_exact(4))
            .filter(|(p,_)|p.iter().all(|v|v[1]==0.))
            .all(|(_,c)|c.iter().all(|v|v[0]>0.45 && v[2]>0.5)));
        let mut reserved=[false;32];
        let cells=view.tiles.iter().collect::<Vec<_>>();
        let plots=reserve(&view,&cells,&mut reserved);
        let a=plots.iter().find(|p|p.index==4).unwrap();
        let b=plots.iter().find(|p|p.index==5).unwrap();
        assert_eq!(a.paint[3],b.paint[0],"same native vertex has one pigment");
        view.snow_ground=None;
        view.map_id = "MnR15C00R00".into();
        let mut regions = view.source_regions.to_vec();
        let offset = regions[1].origin;
        view.grid_origin -= offset;
        for region in &mut regions {
            region.origin -= offset;
        }
        regions.reverse();
        view.source_regions = regions.into();
        assert_eq!(before, render(&view));
    }

    #[test]
    fn a_cleared_block_never_enqueues_detached_crowns() {
        // Both pine drawings are complete, with a real backing lawn sample.
        let mut view = frame(
            5,
            4,
            (0..20)
                .map(|i| {
                    let (x, y) = (i % 5, i / 5);
                    if x == 4 {
                        return source_with_tile(1, 0, y, 5);
                    }
                    let glyph = [0x1e, 0x2e, 0x2e, 0x3e][usize::from(y)] + u16::from(x % 2);
                    source_with_tile(5, x, y, glyph)
                })
                .collect(),
        );
        view.map_id = "MnDetroitLakes".into();
        let mut samples = TerrainImageSamples::default();
        for tile in &view.tiles {
            samples.pixels.insert(
                tile.texture.id(),
                TileImageSample::Rgba([56, 145, 67, 255].repeat(64)),
            );
        }
        let profiles = crate::live_profiles::Document::default();
        for (row, count) in [(4, 0), (16, 2)] {
            view.grid_origin = IVec2::new(88, row);
            let mut groves = DeferredGroves::default();
            let mesh = build_terrain_mesh_internal(
                &view,
                Some(&samples),
                true,
                Some(&profiles),
                None,
                Some(&mut groves),
            )
            .expect("complete grove fixture should mesh");
            assert_eq!(groves.recipes.len(), count);
            for (i, label) in mesh.authored_cells.iter().enumerate() {
                assert_eq!(
                    *label == Some("northstar/glacier-verge"),
                    row == 4 && i % 5 < 4
                );
            }
        }
    }
}


#[cfg(test)]
#[test]
fn regional_verge_has_continuous_snow_material_and_preserves_away_from_rail() {
    let map="MnR15C00R00";
    let local=[20.,12.];
    let green=super::new_bark::regional_lawn_vertex(map,Some(false),local);
    let snow=super::new_bark::regional_lawn_vertex(map,Some(true),local);
    let clear=verge_vertex(green,1.,false);
    let frozen=verge_vertex(snow,1.,true);
    assert!(clear[1]>clear[0] && clear[1]>clear[2]);
    assert!(frozen[0]>0.45 && frozen[2]>0.5);
    assert!((frozen[1]-frozen[0]).abs()<0.15);
    assert_eq!(verge_vertex(snow,SHADE_DISTANCE,true),snow);
    assert_eq!(verge_vertex(green,SHADE_DISTANCE,false),green);
}
