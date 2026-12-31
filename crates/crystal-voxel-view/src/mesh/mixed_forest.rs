//! Exact same d4 source compositions normalized by producer; all 16
//! subtiles and phases must be present before occupying the native stand.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame, append_quad,
    append_top, new_bark,
};
use crate::foliage::GroveFamily;
use crate::profile::CellShape;
use bevy::prelude::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Understory {
    None,
    Sedge,
    RedMushrooms,
    GoldMushrooms,
}
fn art(block: u16) -> Option<[u16; 16]> {
    Some(match block {
        0xe6 => [
            254, 252, 254, 253, 251, 250, 251, 250, 251, 250, 251, 250, 249, 248, 243, 242,
        ],
        0xe7 => [
            254, 253, 254, 252, 251, 250, 251, 250, 251, 250, 247, 246, 249, 248, 245, 244,
        ],
        0xe8 => [
            254, 252, 254, 253, 251, 250, 251, 250, 251, 250, 251, 250, 243, 242, 249, 248,
        ],
        0xe9 => [
            254, 252, 254, 253, 251, 250, 251, 250, 247, 246, 247, 246, 245, 244, 245, 244,
        ],
        0xea => [
            254, 253, 254, 252, 251, 250, 251, 250, 247, 246, 251, 250, 245, 244, 249, 248,
        ],
        0xeb => [
            254, 253, 254, 252, 251, 250, 251, 250, 251, 250, 241, 240, 249, 248, 245, 244,
        ],
        0xec => [
            254, 252, 254, 253, 251, 250, 251, 250, 247, 246, 251, 250, 245, 244, 249, 248,
        ],
        0xed => [
            254, 253, 254, 252, 251, 250, 251, 250, 251, 250, 251, 250, 243, 242, 249, 248,
        ],
        0xee => [
            254, 252, 254, 253, 251, 250, 251, 250, 241, 240, 251, 250, 245, 244, 249, 248,
        ],
        0xef => [
            254, 253, 254, 252, 251, 250, 251, 250, 247, 246, 247, 246, 245, 244, 245, 244,
        ],
        0xf0 => [
            254, 253, 254, 252, 251, 250, 251, 250, 251, 250, 251, 250, 249, 248, 243, 242,
        ],
        0xf1 => [
            254, 253, 254, 252, 251, 250, 251, 250, 241, 240, 251, 250, 245, 244, 249, 248,
        ],
        0xf2 => [
            254, 252, 254, 253, 251, 250, 251, 250, 251, 250, 247, 246, 249, 248, 245, 244,
        ],
        0xf3 => [
            254, 252, 254, 253, 251, 250, 251, 250, 251, 250, 241, 240, 249, 248, 245, 244,
        ],
        _ => return None,
    })
}
fn understory(a: &[u16; 16], half: usize) -> Understory {
    match (a[8 + half * 2], a[12 + half * 2]) {
        (247, 245) => Understory::RedMushrooms,
        (241, 245) => Understory::GoldMushrooms,
        (_, 243) => Understory::Sedge,
        _ => Understory::None,
    }
}
/// Claim only a complete native plot; partial halo crops keep the source.
fn complete(cells: &[&VisualTile], g: &GridGeometry, x: usize, z: usize) -> Option<[u16; 16]> {
    if x + 4 > g.width || z + 4 > g.height {
        return None;
    }
    let first = &cells[z * g.width + x].source;
    if first.tileset_id.as_ref() != "johto" || first.subtile_column != 0 || first.subtile_row != 0 {
        return None;
    }
    let a = art(first.metatile_id)?;
    (0..16)
        .all(|i| {
            let t = cells[(z + i / 4) * g.width + x + i % 4];
            let s = &t.source;
            s.tileset_id == first.tileset_id
                && s.metatile_id == first.metatile_id
                && usize::from(s.subtile_column) == i % 4
                && usize::from(s.subtile_row) == i / 4
                && s.tile_index == a[i]
        })
        .then_some(a)
}
fn quad(mesh: &mut SurfaceMeshData, p: [Vec3; 4], color: [f32; 4]) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    if n.length_squared() > 0.1 {
        append_quad(
            mesh,
            p.map(|v| v.to_array()),
            n.to_array(),
            [[0.; 2]; 4],
            color,
        );
    }
}
fn triangle(mesh: &mut SurfaceMeshData, p: [Vec3; 3], c: [f32; 4]) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    if n.length_squared() < 0.1 {
        return;
    }
    let first = mesh.positions.len() as u32;
    for v in p {
        mesh.positions.push(v.to_array());
        mesh.normals.push(n.to_array());
        mesh.colors.push(c);
        mesh.uvs.push([0.; 2]);
    }
    mesh.indices.extend([first, first + 1, first + 2]);
}
/// Compact native mushroom geometry, with a narrow stem and layered
/// curved cap rather than a square billboard or decorative boulder.
fn mushroom(mesh: &mut SurfaceMeshData, root: Vec3, u: f32, size: f32, gold: bool, winter: bool) {
    let v = u * size;
    let color = if gold {
        [0.68, 0.39, 0.075, 1.]
    } else {
        [0.43, 0.058, 0.055, 1.]
    };
    let stem = if gold {
        [0.46, 0.23, 0.055, 1.]
    } else {
        [0.60, 0.40, 0.22, 1.]
    };
    let shadow = if gold {
        [0.39, 0.19, 0.037, 1.]
    } else {
        [0.21, 0.032, 0.033, 1.]
    };
    let light = if winter {
        [0.80, 0.82, 0.79, 1.]
    } else if gold {
        [0.87, 0.66, 0.23, 1.]
    } else {
        [0.75, 0.23, 0.15, 1.]
    };
    let rings = [
        (0.0, 0.055),
        (0.27, 0.044),
        (0.27, 0.23),
        (0.39, 0.28),
        (0.49, 0.19),
        (0.53, 0.015),
    ];
    let ring = |i: usize, (h, r): (f32, f32)| {
        let a = i as f32 * std::f32::consts::TAU / 10.;
        root + Vec3::new(a.cos() * r, h, a.sin() * r) * v
    };
    for i in 0..10 {
        let j = (i + 1) % 10;
        for band in 0..rings.len() - 1 {
            let c = match band {
                0 => stem,
                1 => shadow,
                2 => color,
                3 => {
                    if i == 2 || i == 7 {
                        light
                    } else {
                        color
                    }
                }
                _ => light,
            };
            quad(
                mesh,
                [
                    ring(i, rings[band]),
                    ring(i, rings[band + 1]),
                    ring(j, rings[band + 1]),
                    ring(j, rings[band]),
                ],
                c,
            );
        }
        // Closed, very small cap crown.
        let a = ring(i, rings[5]);
        let b = ring(j, rings[5]);
        let top = root + Vec3::Y * (v * 0.535);
        triangle(mesh, [a, top, b], light);
        triangle(mesh, [ring(j, rings[0]), root, ring(i, rings[0])], stem);
    }
}
fn sedge(mesh: &mut TerrainMeshData, root: Vec3, scale: Vec3, yaw: f32, winter: bool, tile: f32) {
    if (root.x / tile).hypot(root.z / tile) < 11.0 {
        crate::understory::append_native_sedge(&mut mesh.animated_solid, root, scale, yaw, winter);
        return;
    }
    // Distant plants keep the exact rooted silhouette with three tiny
    // modeled blades, not the full animated near mesh in every halo cell.
    let ink = if winter {
        [0.51, 0.56, 0.49, 1.]
    } else {
        [0.31, 0.39, 0.105, 1.]
    };
    for i in 0..3 {
        let a = yaw + i as f32 * 2.0943951;
        let d = Vec3::new(a.cos(), 0., a.sin()) * scale.x;
        let side = Vec3::new(-a.sin(), 0., a.cos()) * scale.x * 0.16;
        let mid = root + d * 0.43 + Vec3::Y * scale.y * 0.62;
        let tip = root + d * 0.90 + Vec3::Y * scale.y;
        quad(
            &mut mesh.solid,
            [root - side, mid - side, mid + side, root + side],
            ink,
        );
        triangle(&mut mesh.solid, [mid - side, tip, mid + side], ink);
    }
}

/// All 4x4 original WALL cells are retained; the two actual pines and
/// mushroom/sedge clusters occupy separate native halves. The ground is
/// actual compatible local lawn when visible, otherwise the source forest
/// duff/snow color in the same world-anchored meadow material.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    claimed: &mut [bool],
    buildings: &[bool],
    mut deferred: Option<&mut Vec<new_bark::GroveRecipe>>,
) {
    let mut donor = std::collections::HashMap::<&str, usize>::new();
    for (idx, (t, shape)) in cells.iter().zip(shapes).enumerate() {
        let v = &t.source;
        if !t.priority
            && matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
            && match v.tileset_id.as_ref() {
                "johto" | "johto_modern" => v.tile_index == 5,
                "kanto" => v.tile_index == 0x2c,
                "park" => v.tile_index == 1,
                _ => false,
            }
        {
            donor
                .entry(frame.scenery_map_at(t.column, t.row))
                .or_insert(idx);
        }
    }
    for z in 0..g.height.saturating_sub(3) {
        for x in 0..g.width.saturating_sub(3) {
            let Some(a) = complete(cells, g, x, z) else {
                continue;
            };
            let map = frame.scenery_map_at(x as u32, z as u32);
            if !crate::minnesota::outdoors(map) {
                continue;
            }
            if (0..16).any(|i| {
                let q = (z + i / 4) * g.width + x + i % 4;
                claimed[q]
                    || buildings[q]
                    || mesh.authored_cells[q].is_some()
                    || frame.scenery_map_at((x + i % 4) as u32, (z + i / 4) as u32) != map
            }) {
                continue;
            }
            let origin = frame.scenery_grid_origin_at(x as u32, z as u32);
            let xy = [origin.x + x as i32, origin.y + z as i32];
            let winter = crate::minnesota::frame_snow_cover(
                frame,
                map,
                [xy[0] as f32 + 2., xy[1] as f32 + 2.],
            ) >= 0.5;
            let ground = donor.get(map).copied();
            for i in 0..16 {
                let (dx, dz) = (i % 4, i / 4);
                let idx = (z + dz) * g.width + x + dx;
                let (w, e, n, s) = g.bounds(x + dx, z + dz);
                if let Some(sample) = ground {
                    append_top(
                        &mut mesh.textured,
                        [w, e, n, s],
                        0.,
                        g.uv(sample % g.width, sample / g.width),
                    );
                } else {
                    let color = if winter {
                        [0.68, 0.75, 0.79, 1.]
                    } else {
                        [0.073, 0.17, 0.085, 1.]
                    };
                    let gx = xy[0] as f32 + dx as f32;
                    let gz = xy[1] as f32 + dz as f32;
                    let uv = |u: f32, v: f32| [66000. + u, -90000. + v];
                    append_quad(
                        &mut mesh.solid,
                        [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                        [0., 1., 0.],
                        [
                            uv(gx, gz),
                            uv(gx, gz + 1.),
                            uv(gx + 1., gz + 1.),
                            uv(gx + 1., gz),
                        ],
                        color,
                    );
                }
                claimed[idx] = true;
                mesh.authored_cells[idx] = Some("northstar/mixed-forest-stand");
            }
            let (w, _, n, _) = g.bounds(x, z);
            let u = g.tile_width;
            let v = g.tile_height;
            for half in 0..2 {
                let plant = understory(&a, half);
                let depth = match plant {
                    Understory::None => 4,
                    Understory::Sedge => 3,
                    _ => 2,
                };
                let wx = w + half as f32 * 2. * u;
                let south = n + depth as f32 * v;
                let coordinates = [xy[0] + half as i32 * 2, xy[1]];
                let family = if winter {
                    GroveFamily::WinterPine
                } else {
                    GroveFamily::JohtoPine
                };
                let lake=super::lake_native_canopies::mixed(map,coordinates,cells[z*g.width+x].source.metatile_id,winter);
                let recipe = new_bark::GroveRecipe {
                    family: if let Some((family,_))=lake {family} else if map=="MnR02C00R00" {
                        let clear=crate::foliage::Tree::orchard([coordinates[0],coordinates[1]+depth as i32-2]);
                        GroveFamily::Minnesota{tree:if winter{clear.winter_form()}else{clear},kanto:false}
                    } else {
                        family.regional_ground(map, coordinates, mesh.snow_ground)
                    }
                    .at_stage(mesh.canopy_stage),
                    bounds: [wx, wx + 2. * u, south - 2. * v, south],
                    base_height: 0.,
                    tile_height: v*if let Some((_,scale))=lake {scale}else if map=="MnR02C00R00"{0.79}else{1.},
                    coordinates,
                    neighbors: [false; 4],
                    understory_bounds: crate::minnesota::outdoors(map).then(|| {
                        crate::understory::Plot::isolated([wx, wx + 2. * u, south - 2. * v, south])
                    }),
                    coverage_fade: true,
                };
                if let Some(sink) = deferred.as_deref_mut() {
                    sink.push(recipe);
                } else {
                    recipe.append(mesh);
                }
                match plant {
                    Understory::None => {}
                    Understory::Sedge => {
                        for j in 0..3 {
                            let root = Vec3::new(
                                wx + (0.38 + j as f32 * 0.62) * u,
                                0.,
                                n + (3.45 + 0.10 * (j % 2) as f32) * v,
                            );
                            sedge(
                                mesh,
                                root,
                                Vec3::new(u * 0.29, v * 0.43, v * 0.29),
                                j as f32 * 1.8,
                                winter,
                                u.min(v),
                            );
                        }
                    }
                    Understory::RedMushrooms | Understory::GoldMushrooms => {
                        let gold = plant == Understory::GoldMushrooms;
                        mushroom(
                            &mut mesh.solid,
                            Vec3::new(wx + 0.61 * u, 0., n + 2.96 * v),
                            u.min(v),
                            1.12,
                            gold,
                            winter,
                        );
                        mushroom(
                            &mut mesh.solid,
                            Vec3::new(wx + 1.33 * u, 0., n + 3.32 * v),
                            u.min(v),
                            0.78,
                            gold,
                            winter,
                        );
                        sedge(
                            mesh,
                            Vec3::new(wx + 0.92 * u, 0., n + 3.71 * v),
                            Vec3::new(u * 0.23, v * 0.34, u * 0.23),
                            1.7,
                            winter,
                            u.min(v),
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_mixed_forest_stands_keep_two_pines_and_real_decorations_without_footing_change() {
        use crate::mesh::tests::{frame, source_with_tile};
        let a = art(0xe9).unwrap();
        assert_eq!(understory(&a, 0), Understory::RedMushrooms);
        assert_eq!(understory(&a, 1), Understory::RedMushrooms);
        assert_eq!(
            understory(&art(0xeb).unwrap(), 1),
            Understory::GoldMushrooms
        );
        assert_eq!(understory(&art(0xe6).unwrap(), 1), Understory::Sedge);
        let mut f = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    let mut s = source_with_tile(0xe9, (i % 4) as u8, (i / 4) as u8, a[i]);
                    s.tileset_id = "johto".into();
                    s
                })
                .collect(),
        );
        f.map_id = "MnR01C00R00".into();
        let cells = f.tiles.iter().collect::<Vec<_>>();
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
            footing_heights: vec![0.31; 16],
            ..Default::default()
        };
        let mut claimed = vec![false; 16];
        let mut trees = vec![];
        append(
            &mut mesh,
            &f,
            &cells,
            &[CellShape::Flat; 16],
            &g,
            &mut claimed,
            &[false; 16],
            Some(&mut trees),
        );
        assert!(claimed.iter().all(|v| *v));
        assert_eq!(trees.len(), 2);
        assert_eq!(mesh.footing_heights, vec![0.31; 16]);
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 1.));
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[0] >= 0. && p[0] <= 32. && p[2] >= 0. && p[2] <= 32.)
        );
        let mut wrong = f.clone();
        wrong.tiles[8].source.tile_index = 0;
        assert!(complete(&wrong.tiles.iter().collect::<Vec<_>>(), &g, 0, 0).is_none());
    }
}
