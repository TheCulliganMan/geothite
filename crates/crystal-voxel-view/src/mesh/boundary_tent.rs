// Open-front cutaway of the four-by-four backpacking tent.
use std::f32::consts::PI;

use bevy::math::Vec3;
use crystal_core::northstar::boundary_tents::BOUNDARY_TENTS;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::minnesota_route_art::ellipsoid;
use super::modeled_interiors::architecture_box;
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad};

const WEBBING: [f32; 3] = [0.026, 0.042, 0.047];
const HEM: [f32; 3] = [0.42, 0.064, 0.012];

pub(super) fn build(
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    cells: &[&VisualTile],
) -> Option<TerrainMeshData> {
    if !BOUNDARY_TENTS.iter().any(|tent| tent.name == frame.map_id.as_ref()) {
        return None;
    }
    // Match the complete pitch even when the view includes padded cells.
    let west = usize::try_from(-frame.grid_origin.x).ok()?;
    let north = usize::try_from(-frame.grid_origin.y).ok()?;
    if west + 8 > g.width || north + 8 > g.height {
        return None;
    }
    let mut room = TerrainMeshData {
        footing_heights: vec![0.; cells.len()],
        authored_cells: vec![None; cells.len()],
        ..Default::default()
    };
    for z in 0..8 {
        for x in 0..8 {
            let i = (north + z) * g.width + west + x;
            let block = match (x / 4, z / 4) {
                (_, 0) => 0x09,
                (0, _) => 0x21,
                _ => 0x22,
            };
            let source = &cells[i].source;
            if source.tileset_id.as_ref() != "traditional_house" || source.metatile_id != block {
                return None;
            }
            room.authored_cells[i] = Some("northstar/boundary-tent");
        }
    }

    let mesh = &mut room.solid;
    groundsheet(mesh);
    fly(mesh);
    sleeping_bag(mesh);
    dry_bag(mesh);

    // Model in walking steps, then fit the native two-cell stride.
    let (x, _, z, _) = g.bounds(west, north);
    let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) * 2.;
    for p in &mut mesh.positions {
        *p = (Vec3::from_array(*p) * scale + Vec3::new(x, 0., z)).to_array();
    }
    Some(room)
}

fn panel(mesh: &mut SurfaceMeshData, corners: [[f32; 3]; 4], [r, g, b]: [f32; 3]) {
    let [a, b1, c, _] = corners.map(Vec3::from_array);
    let normal = (b1 - a).cross(c - a).normalize();
    append_solid_quad(mesh, corners, normal.to_array(), [r, g, b, 1.]);
}

fn groundsheet(mesh: &mut SurfaceMeshData) {
    architecture_box(mesh, [0., 4., -0.12, 0., 0., 4.], [0.104, 0.132, 0.158]);
    for x in [0., 3.91] {
        architecture_box(mesh, [x, x + 0.09, 0., 0.27, 1., 4.], HEM);
        architecture_box(mesh, [x, x + 0.09, 0.27, 0.32, 1., 4.], WEBBING);
    }
    architecture_box(mesh, [1., 3., 0., 0.016, 3., 4.], WEBBING);
    architecture_box(mesh, [1.06, 2.94, 0.016, 0.024, 3.06, 4.], HEM);
    for s in [-1., 1.] {
        let y = 0.029;
        let mut corners = [
            [2., y, 3.56],
            [2., y, 3.73],
            [2. + s * 0.45, y, 3.38],
            [2. + s * 0.45, y, 3.21],
        ];
        if s < 0. {
            corners.reverse();
        }
        panel(mesh, corners, [1., 0.73, 0.32]);
    }
}

fn fly(mesh: &mut SurfaceMeshData) {
    // Bow the rear pole toward the living space. The forward hoop is
    // cut away above the walking floor so the player stays in sight.
    let arch = |i: usize, z: f32, r: f32| {
        let (s, c) = (PI * i as f32 / 24.).sin_cos();
        [2. - 2. * c * r, 0.48 + 1.62 * s * r, z]
    };
    architecture_box(mesh, [0., 4., 0., 0.48, 0.15, 1.76], HEM);
    for i in 0..24 {
        let a = arch(i, 0.2, 1.);
        let b = arch(i + 1, 0.2, 1.);
        let c = arch(i + 1, 1.78, 1.);
        let d = arch(i, 1.78, 1.);
        let ochre = if i % 4 == 0 {
            [0.73, 0.151, 0.02]
        } else {
            [0.95, 0.26, 0.027]
        };
        let left = arch(i, 1.46, 1.);
        let right = arch(i + 1, 1.46, 1.);
        append_solid_quad(
            mesh,
            [[left[0], 0.48, 1.46], [right[0], 0.48, 1.46], right, left],
            [0., 0., 1.],
            [ochre[0], ochre[1], ochre[2], 1.],
        );
        panel(mesh, [a, d, c, b], ochre);
        panel(mesh, [d, arch(i, 1.78, 0.96), arch(i + 1, 1.78, 0.96), c], WEBBING);
    }
    // The bound screen sits just inside the bowed rear pole.
    architecture_box(mesh, [1.05, 2.95, 0.68, 1.74, 1.46, 1.51], WEBBING);
    let thread = [0.114, 0.183, 0.176];
    for i in 0..10 {
        let x = 1.19 + i as f32 * 0.18;
        architecture_box(mesh, [x, x + 0.014, 0.78, 1.64, 1.51, 1.52], thread);
    }
    for i in 0..5 {
        let y = 0.84 + i as f32 * 0.18;
        architecture_box(mesh, [1.14, 2.86, y, y + 0.014, 1.52, 1.53], thread);
    }
}

fn dry_bag(mesh: &mut SurfaceMeshData) {
    let cloth = [0.67, 0.12, 0.028, 1.];
    ellipsoid(mesh, Vec3::new(3.49, 0.31, 2.39), Vec3::new(0.33, 0.34, 0.43), cloth, 10);
    for z in [2.13, 2.56] {
        architecture_box(mesh, [3.23, 3.75, 0.49, 0.65, z, z + 0.08], WEBBING);
    }
}

fn sleeping_bag(mesh: &mut SurfaceMeshData) {
    let x = 0.56;
    let cloth = [0.028, 0.235, 0.249];
    architecture_box(mesh, [x - 0.41, x + 0.41, 0., 0.07, 2.05, 3.96], WEBBING);
    ellipsoid(
        mesh,
        Vec3::new(x, 0.16, 2.36),
        Vec3::new(0.37, 0.145, 0.25),
        [0.82, 0.68, 0.43, 1.],
        10,
    );
    for i in 0..6 {
        let t = i as f32 / 5.;
        let [r, g, b] = cloth.map(|c| c * (1.1 - t * 0.26));
        ellipsoid(
            mesh,
            Vec3::new(x, 0.15, 2.66 + 1.11 * t),
            Vec3::new(0.426 - t * 0.088, 0.152, 0.192),
            [r, g, b, 1.],
            10,
        );
    }
}
