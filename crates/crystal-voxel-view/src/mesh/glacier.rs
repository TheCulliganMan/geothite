//! The two Voyageurs chambers expose different depths of one ice sheet.
//! Follow the existing mineral coordinates so pressure bands meet across
//! the outer enclosure, the scored pillars and the cutaway walls.
use bevy::math::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, cave_cliff, new_bark,
};

struct Glacier {
    deep: Vec3,
    vein: Vec3,
    frost: Vec3,
    // Roof blocks immediately behind the bends and landings, in metatiles.
    crests: &'static [(i32, i32)],
}

fn chamber(map: &str) -> Option<Glacier> {
    match map {
        "MnSuperiorIceCave1F" => Some(Glacier {
            deep: Vec3::new(0.060, 0.19, 0.25),
            vein: Vec3::new(0.26, 1.10, 1.32),
            frost: Vec3::new(0.80, 1.00, 1.20),
            crests: &[(3, 0), (5, 0), (9, 0), (11, 0), (7, 2), (2, 5), (10, 5)],
        }),
        "MnSuperiorIceCaveB1F" => Some(Glacier {
            deep: Vec3::new(0.035, 0.090, 0.30),
            vein: Vec3::new(0.12, 0.88, 1.38),
            frost: Vec3::new(0.62, 0.96, 1.36),
            crests: &[(2, 0), (4, 0), (7, 0), (11, 1), (6, 4), (9, 5), (11, 6)],
        }),
        "MnVoyageursIce1F" => Some(Glacier {
            deep: Vec3::new(0.078, 0.093, 0.37),
            vein: Vec3::new(0.27, 0.92, 1.32),
            frost: Vec3::new(0.88, 0.76, 1.36),
            crests: &[(3, 0), (5, 2), (7, 5), (9, 6), (13, 5), (15, 2), (18, 1)],
        }),
        "MnVoyageursIceB1F" => Some(Glacier {
            deep: Vec3::new(0.024, 0.052, 0.23),
            vein: Vec3::new(0.12, 1.32, 0.83),
            frost: Vec3::new(0.56, 0.84, 1.34),
            crests: &[(1, 0), (4, 0), (6, 2), (9, 2), (11, 2), (12, 6), (14, 6)],
        }),
        _ => None,
    }
}

fn pressure_bands(out: &mut SurfaceMeshData, ice: &Glacier, g: &GridGeometry) {
    for (i, &[u, v]) in out.uvs.iter().enumerate() {
        if u < 90000. {
            continue;
        }
        let kind = (v / 100000.).round() as i32;
        if !matches!(kind, 3 | 7..=9) {
            continue;
        }
        let x = (u - 100000.) / g.tile_width;
        let z = (v - kind as f32 * 100000.) / g.tile_height;
        let y = out.positions[i][1] / g.tile_height;
        let color = &mut out.colors[i];
        let base = Vec3::new(color[0], color[1], color[2]);
        let tint = if kind == 8 {
            // A deep channel under the sliding surface catching light at
            // its upturned lip. Leave the fine fracture lines intact.
            let fold = (x * 0.24 + z * 0.39).sin();
            let channel = (x * 0.56 + z * 0.35 + fold * 1.2).sin();
            let rim = (1. - (channel - 0.26).abs() * 3.4).max(0.);
            let shade = (0.14 - channel * 0.23).max(0.);
            base.lerp(ice.deep, shade) + ice.vein * (0.18 * rim * rim)
        } else {
            // Compressed layers fold up the face and flatten into the cap.
            // Both edges of a dark bed have a different thickness and hue.
            let wave = (x * 0.32 + z * 0.23).sin() * 0.53 + (x * 0.64 - z * 0.48).sin() * 0.21;
            let h = y - wave;
            let band = |center: f32, width: f32| (1. - (h - center).abs() / width).max(0.);
            let blue = band(1.33, 0.98) + band(3.03, 0.69) + band(4.74, 0.75);
            let aurora = band(2.08, 0.38) + band(3.83, 0.71) * 0.46;
            let seam = band(2.58, 0.22) + band(4.32, 0.29) + band(5.34, 0.34);
            let cap = (y - 4.8).clamp(0., 1.);
            let light = 0.72 + 0.28 * (x * 0.48 - z * 0.31).sin();
            base.lerp(ice.deep, blue * 0.47)
                + ice.vein * (0.50 * aurora * light)
                + ice.frost * (0.19 * seam + 0.12 * cap * light)
        };
        color[..3].copy_from_slice(&tint.to_array());
    }
}

// A tilted slab fractured into two bevels. Its lower ring is buried inside
// the solid cap. Carry the enclosing wall's UV and reveal policy to the tip.
fn slab(
    out: &mut SurfaceMeshData,
    ice: &Glacier,
    g: &GridGeometry,
    origin: IVec2,
    foot: Vec3,
    extent: Vec3,
    lean: f32,
) {
    let ring = [
        (1., 0.),
        (0.42, -1.),
        (-0.74, -0.72),
        (-1., 0.),
        (-0.44, 0.95),
        (0.68, 0.76),
    ];
    let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height);
    let lower = ring.map(|(x, z)| foot + scale * extent * Vec3::new(x, 0., z));
    let upper = ring.map(|(x, z)| {
        foot + scale
            * Vec3::new(
                x * extent.x * 0.73 + lean,
                extent.y + 0.43 * x - 0.32 * z,
                z * extent.z * 0.67 - 0.21,
            )
    });
    let mut quad = |points: [Vec3; 4], colors: [Vec3; 4]| {
        let [a, b, c, _] = points;
        append_quad_colors(
            out,
            points.map(|p| p.to_array()),
            (b - a).cross(c - a).normalize().to_array(),
            points.map(|p| cave_cliff::rock_uv(p, g, origin.to_array(), true)),
            colors.map(|c| c.extend(1.).to_array()),
        );
    };
    for (i, shade) in [0.72, 0.43, 0.85, 1.06, 0.67, 0.38].into_iter().enumerate() {
        let j = (i + 1) % 6;
        let base = ice.deep * shade;
        let edge = ice.vein.lerp(ice.frost, 0.43) * shade;
        quad(
            [lower[i], lower[j], upper[j], upper[i]],
            [base, base, edge, edge * 0.83],
        );
    }
    for indices in [[0, 1, 2, 3], [3, 4, 5, 0]] {
        quad(indices.map(|i| upper[i]), [ice.frost * 1.16; 4]);
    }
}

fn crests(mesh: &mut TerrainMeshData, ice: &Glacier, origin: IVec2, g: &GridGeometry) {
    for &(x, z) in ice.crests {
        let local = IVec2::new(4 * x, 4 * z) - origin;
        if local.min_element() < 0 || local.x + 4 > g.width as i32 || local.y + 4 >= g.height as i32
        {
            continue;
        }
        let first = local.y as usize * g.width + local.x as usize;
        let covered = |i| mesh.authored_cells[i] == Some("cave:exterior-rock");
        if !(0..16).all(|i| covered(first + i / 4 * g.width + i % 4))
            || (0..4).any(|i| covered(first + 4 * g.width + i))
        {
            continue;
        }
        let (west, _, north, _) = g.bounds(local.x as usize, local.y as usize);
        let seed = (x * 7 + z * 3).rem_euclid(11) as f32 / 11.;
        let start = mesh.solid.positions.len();
        for (dx, dz, width, height, lean) in [
            (1.03, 2.28, 0.77, 3.03 + seed, -0.37),
            (2.23, 1.59, 1.08, 4.42 - seed, 0.48),
            (2.84, 2.67, 0.59, 2.93, 0.62),
        ] {
            let foot = Vec3::new(
                west + dx * g.tile_width,
                4.1 * g.tile_height,
                north + dz * g.tile_height,
            );
            slab(
                &mut mesh.solid,
                ice,
                g,
                origin,
                foot,
                Vec3::new(width, height, 0.86),
                lean,
            );
        }
        mesh.solid
            .cutaway_ranges
            .push(start..mesh.solid.positions.len());
    }
}

// An air pocket reads as a dark centre under a bright, asymmetric meniscus.
// Paint it flat, above the sub-pixel fracture lines and below the shoe.
fn bubble(out: &mut SurfaceMeshData, ice: &Glacier, center: Vec3, radius: f32) {
    const RIM: [(f32, f32); 8] = [
        (1., 0.),
        (0.73, -0.72),
        (0., -1.),
        (-0.72, -0.73),
        (-1., 0.),
        (-0.69, 0.71),
        (0., 1.),
        (0.74, 0.69),
    ];
    let base = out.positions.len() as u32;
    out.positions.push(center.to_array());
    out.colors
        .push((ice.deep * 0.78 + ice.vein * 0.15).extend(1.).to_array());
    for (i, (x, z)) in RIM.into_iter().enumerate() {
        out.positions
            .push((center + radius * Vec3::new(x, 0., z * 0.91)).to_array());
        let glint = (0.5 - 0.35 * (x + z)).clamp(0., 1.);
        let light = ice.vein * 0.47 + ice.frost * glint.powi(3);
        out.colors.push(light.extend(1.).to_array());
        let next = (i + 1) % RIM.len();
        out.indices
            .extend([base, base + 1 + i as u32, base + 1 + next as u32]);
    }
    out.normals.extend([[0., 1., 0.]; 9]);
    out.uvs.extend([[0.; 2]; 9]);
}

fn trapped_air(
    mesh: &mut TerrainMeshData,
    ice: &Glacier,
    origin: IVec2,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    for (i, tile) in cells.iter().enumerate() {
        if tile.source.tileset_id.as_ref() != "ice_path"
            || mesh.authored_cells[i].is_some()
            || new_bark::ice_path_ground_material(&tile.source)
                != Some(new_bark::GroundMaterial::Ice)
        {
            continue;
        }
        let (column, row) = (i % g.width, i / g.width);
        let x = (origin.x + column as i32) as f32;
        let z = (origin.y + row as i32) as f32;
        if new_bark::meadow_noise(x * 17., z * 13.) < 0.425 {
            continue;
        }
        let (west, _, north, _) = g.bounds(column, row);
        let seed = new_bark::meadow_noise(z + 23., x - 53.);
        let direction = if seed >= 0. { 1. } else { -1. };
        for (dx, dz, r) in [
            (-0.13, 0.12, 0.18),
            (0.18, -0.10, 0.105),
            (0.04, -0.29, 0.057),
            (0.29, 0.14, 0.066),
        ] {
            let center = Vec3::new(
                west + g.tile_width * (0.50 + dx * direction),
                g.tile_height * 0.002,
                north + g.tile_height * (0.50 + dz + 0.19 * seed),
            );
            bubble(
                &mut mesh.solid,
                ice,
                center,
                r * g.tile_height * (0.9 + 0.38 * seed),
            );
        }
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let Some(ice) = chamber(&frame.map_id) else {
        return;
    };
    pressure_bands(&mut mesh.solid, &ice, g);
    pressure_bands(&mut mesh.cave_enclosure, &ice, g);
    crests(mesh, &ice, frame.grid_origin, g);
    trapped_air(mesh, &ice, frame.grid_origin, cells, g);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;

    fn grid(width: usize, height: usize) -> GridGeometry {
        GridGeometry {
            width,
            height,
            origin_x: -16.,
            origin_z: -24.,
            tile_width: 8.,
            tile_height: 8.,
        }
    }

    #[test]
    fn pressure_layers_follow_mineral_coordinates_and_leave_dry_landings_alone() {
        let g = grid(4, 4);
        let original = [0.24, 0.37, 0.53, 1.];
        let ice = chamber("MnVoyageursIceB1F").expect("lower glacier");
        let mut out = SurfaceMeshData {
            uvs: vec![
                [100024., 300072.],
                [100024., 300072.],
                [100024., 500072.],
                [100024., 800072.],
                [0., 0.],
            ],
            positions: vec![[4., 16., 0.]; 5],
            colors: vec![original; 5],
            ..Default::default()
        };
        out.positions[1][0] += 8.;
        pressure_bands(&mut out, &ice, &g);
        assert_eq!(out.colors[0], out.colors[1]);
        assert_ne!(out.colors[0], original);
        assert_eq!(out.colors[2], original);
        assert_ne!(out.colors[3], original);
        assert_eq!(out.colors[4], original);
    }

    #[test]
    fn broken_crests_stay_inside_complete_roofs_and_share_wall_cutaway() {
        let g = grid(4, 5);
        for map in ["MnVoyageursIce1F", "MnVoyageursIceB1F"] {
            let ice = chamber(map).expect("glacier");
            let (x, z) = ice.crests[0];
            let origin = IVec2::new(x * 4, z * 4);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 20],
                ..Default::default()
            };
            mesh.authored_cells[..15].fill(Some("cave:exterior-rock"));
            crests(&mut mesh, &ice, origin, &g);
            assert!(mesh.solid.positions.is_empty());
            mesh.authored_cells[15] = Some("cave:exterior-rock");
            crests(&mut mesh, &ice, origin, &g);
            let out = &mesh.solid;
            assert_eq!(out.cutaway_ranges.len(), 1);
            assert_eq!(out.cutaway_ranges[0], 0..out.positions.len());
            assert!(out.positions.iter().any(|p| p[1] > 7. * g.tile_height));
            assert!(out.normals.iter().flatten().all(|v| v.is_finite()));
            for &[x, y, z] in &out.positions {
                assert!((-16.0..16.).contains(&x) && (-24.0..8.).contains(&z));
                assert!(y > 4. * g.tile_height);
            }
        }
    }

    #[test]
    fn trapped_air_requires_authenticated_sliding_tiles_and_keeps_support() {
        let g = grid(16, 16);
        let mut tile = VisualTile {
            column: 0,
            row: 0,
            animation_frames: None,
            priority: false,
            texture: Default::default(),
            source: VisualTileSource {
                tileset_id: "ice_path".into(),
                metatile_id: 0x1f,
                subtile_column: 0,
                subtile_row: 0,
                tile_index: 0xc6,
            },
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 256],
            footing_heights: vec![0.; 256],
            ..Default::default()
        };
        let mut frame = VisualWorldFrame {
            map_id: "IcePath1F".into(),
            ..Default::default()
        };
        finish(&mut mesh, &frame, &[&tile; 256], &g);
        assert!(mesh.solid.positions.is_empty());
        frame.map_id = "MnVoyageursIce1F".into();
        tile.source.tile_index = 0x19;
        finish(&mut mesh, &frame, &[&tile; 256], &g);
        assert!(mesh.solid.positions.is_empty());
        tile.source.tile_index = 0xc6;
        finish(&mut mesh, &frame, &[&tile; 256], &g);
        let out = &mesh.solid;
        assert!(!out.positions.is_empty());
        assert_eq!(out.positions.len(), out.colors.len());
        assert_eq!(out.positions.len(), out.normals.len());
        assert_eq!(out.positions.len(), out.uvs.len());
        assert_eq!(mesh.footing_heights, vec![0.; 256]);
        for triangle in out.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| Vec3::from_array(out.positions[i as usize]));
            assert!((b - a).cross(c - a).y > 0.);
            assert!(a.y > 0. && a.y < 0.02);
        }
    }
}
