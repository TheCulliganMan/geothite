//! Hillside Hostel. The outer two squares are a solid border. Set the
//! cutaway walls against the actual walkable hall, with a break at the stair.
use super::{
    Edge, GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame,
    append_section, architecture_box as block,
};
use crate::scenery_finish::ATLAS_PAINT_UV;

type Paint = [f32; 3];
const TIMBER: Paint = [0.155, 0.061, 0.036];
const CEDAR: Paint = [0.45, 0.187, 0.078];
const BIRCH: Paint = [0.77, 0.438, 0.191];
const TEAL: Paint = [0.026, 0.151, 0.168];
const GREEN: Paint = [0.066, 0.302, 0.278];
const IVORY: Paint = [0.93, 0.805, 0.567];
const BRASS: Paint = [0.94, 0.531, 0.112];
const RED: Paint = [0.59, 0.067, 0.054];

fn wall(span: f32) -> SurfaceMeshData {
    let mut out = SurfaceMeshData::default();
    block(&mut out, [0., span, 0., 31., -2.7, -0.5], IVORY);
    block(&mut out, [0., span, 0., 11., -0.5, 0.], TEAL);
    for i in 0..(span / 8.) as usize {
        let x = i as f32 * 8.;
        block(&mut out, [x + 0.4, x + 7.6, 1., 10., 0., 0.22], GREEN);
    }
    for (base, top, c) in [
        (0., 1.3, TIMBER),
        (10., 11.2, CEDAR),
        (29., 31., CEDAR),
        (31., 32., TIMBER),
    ] {
        block(&mut out, [0., span, base, top, -3., 0.7], c);
    }
    block(&mut out, [0., span, 11.2, 11.6, -0.5, 0.64], BIRCH);
    for i in 0..(span / 48.) as usize {
        let x = i as f32 * 48.;
        block(&mut out, [x, x + 2., 0., 31., -0.4, 0.88], CEDAR);
    }
    out
}

fn lake(out: &mut SurfaceMeshData, x: f32) {
    let mut piece = |a, b, h, k, z, color| {
        block(out, [x + a, x + b, h, k, z, z + 0.19], color);
    };
    piece(0., 32., 11.6, 29., 0.93, TIMBER);
    piece(1., 31., 13., 28., 1.14, [0.24, 0.71, 0.92]);
    piece(1., 31., 13., 20., 1.38, [0.044, 0.309, 0.51]);
    for (a, b, y) in [
        (3., 11., 25.),
        (6., 9., 26.),
        (22., 29., 23.),
        (25., 28., 24.),
        (4., 13., 16.),
        (8., 11., 17.),
        (19., 24., 14.),
        (21., 29., 18.),
    ] {
        piece(a, b, y, y + 0.85, 1.6, [0.82, 0.96, 1.]);
    }
    for (a, b, h) in [
        (1., 5., 22.),
        (5., 9., 21.),
        (9., 13., 20.),
        (21., 27., 20.),
        (27., 31., 21.),
    ] {
        piece(a, b, 19., h, 1.82, TEAL);
    }
    for a in [1., 15.5, 30.] {
        piece(a, a + 1., 12., 28.5, 2.08, IVORY);
    }
    piece(1., 31., 21.2, 22., 2.28, IVORY);
    block(out, [x - 0.6, x + 32.6, 11.6, 12.9, 0., 3.], BIRCH);
    block(out, [x - 0.6, x + 32.6, 28., 29.1, 0., 2.9], CEDAR);
}

fn sconce(out: &mut SurfaceMeshData, x: f32) {
    block(out, [x - 2.2, x + 2.2, 16., 25., 0., 1.], TIMBER);
    block(out, [x - 1.7, x + 1.7, 17., 24., 1., 3.3], [1., 0.78, 0.34]);
    for h in [16.7, 23.3] {
        block(out, [x - 2., x + 2., h, h + 0.7, 1., 3.7], BRASS);
    }
}

fn rear(west: bool) -> SurfaceMeshData {
    let mut out = wall(if west { 176. } else { 128. });
    if west {
        lake(&mut out, 33.);
        lake(&mut out, 95.);
        // Built-in chimney above the stone hearth and a long mantel.
        block(
            &mut out,
            [131., 157., 0., 29., -0.3, 1.1],
            [0.16, 0.23, 0.27],
        );
        for i in 0..6 {
            let y = 14. + i as f32 * 2.5;
            let seam = if i % 2 == 0 { 141. } else { 149. };
            for (a, b) in [(131., seam - 0.18), (seam + 0.18, 157.)] {
                block(&mut out, [a, b, y, y + 2.26, 1., 1.5], [0.28, 0.355, 0.39]);
            }
        }
        block(&mut out, [128., 160., 14.6, 16.1, 0., 6.8], CEDAR);
        block(&mut out, [128., 160., 16.1, 16.55, 0., 7.], BIRCH);
        sconce(&mut out, 18.);
    } else {
        lake(&mut out, 4.);
        lake(&mut out, 82.);
        sconce(&mut out, 73.);
        // A small key rail over the check-in desk.
        block(&mut out, [39., 64., 14., 25., 0., 1.], TIMBER);
        block(&mut out, [40., 63., 15., 24., 1., 1.45], CEDAR);
        for i in [0, 1, 3, 4] {
            let x = 42. + i as f32 * 4.7;
            block(&mut out, [x, x + 0.6, 17., 22., 1.5, 2.2], BRASS);
            block(&mut out, [x - 0.5, x + 1.1, 17., 19.5, 2.2, 2.6], RED);
        }
    }
    out
}

fn floor(surface: &mut SurfaceMeshData, x0: f32, x1: f32, z0: f32, z1: f32) {
    // Stagger long oak boards. Stop short of the door to keep the exit visible.
    let span = x1 - x0;
    block(surface, [x0, x1, 0.02, 0.12, z0, z1], CEDAR);
    for row in 0..16 {
        let z = z0 + row as f32 * 8.;
        for n in 0..=7 {
            let a = n as f32 * 48. - ((row * 17) % 48) as f32;
            let left = a.max(0.);
            let right = (a + 47.76).min(span);
            if left >= right {
                continue;
            }
            let tone = 0.87 + ((n * 7 + row * 3) % 5) as f32 * 0.025;
            block(
                surface,
                [x0 + left, x0 + right, 0.12, 0.23, z, z + 7.72],
                [0.68 * tone, 0.355 * tone, 0.162 * tone],
            );
            if right - left > 26. {
                let u = x0 + left + 3. + ((n * 13 + row * 7) % 12) as f32;
                let v = z + 1. + ((n * 3 + row) % 5) as f32;
                block(
                    surface,
                    [u, u + 9., 0.23, 0.25, v, v + 0.31],
                    [0.76 * tone, 0.419 * tone, 0.199 * tone],
                );
            }
        }
    }
    // Double woven edges and stepped diamonds on the wool runners.
    for (x, z, w, d) in [
        (64., 65., 80., 35.),
        (234., 86., 48., 64.),
        (127., 144., 34., 16.),
    ] {
        let mut strip = |a, b, c, e, h, color| {
            block(surface, [x + a, x + b, 0.24, h, z + c, z + e], color);
        };
        strip(0., w, 0., d, 0.28, TEAL);
        strip(1.4, w - 1.4, 1.4, d - 1.4, 0.32, IVORY);
        strip(2., w - 2., 2., d - 2., 0.36, GREEN);
        strip(4., w - 4., 4., d - 4., 0.40, TEAL);
        if d > 24. {
            for side in [-1., 1.] {
                let a = w / 2. + side * w * 0.30;
                for i in -3_i32..=3 {
                    let half = (4 - i.abs()) as f32;
                    let row = d / 2. + i as f32;
                    strip(a - half, a + half, row, row + 1., 0.45, GREEN);
                }
                for i in 0..6 {
                    let x = 7. + (w - 14.) * i as f32 / 5.;
                    let z = d / 2. + side * (d / 2. - 6.);
                    strip(x - 1.2, x + 1.2, z, z + 0.8, 0.45, IVORY);
                }
            }
        }
        for i in -4_i32..=4 {
            let half = (5 - i.abs()) as f32 * 1.7;
            let row = d / 2. + i as f32 * 1.25;
            strip(
                w / 2. - half,
                w / 2. + half,
                row - 0.625,
                row + 0.625,
                0.44,
                BRASS,
            );
            if half > 3.5 {
                strip(
                    w / 2. - half + 3.5,
                    w / 2. + half - 3.5,
                    row - 0.625,
                    row + 0.625,
                    0.48,
                    RED,
                );
            }
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> bool {
    if frame.map_id.as_ref() != "MnDuluthHillsideHostel1F"
        || frame.source_map_size_core_tiles.map(|s| s.to_array()) != Some([24, 12])
        || !frame.boundary_warps.iter().any(|w| w.x == 13 && w.y == 2)
        || !cells
            .iter()
            .any(|t| t.source.tileset_id.as_ref() == "mn_home_players_house_duluthhillsidehostel1f")
    {
        return false;
    }
    let x = g.origin_x - frame.grid_origin.x as f32 * g.tile_width;
    let z = g.origin_z - frame.grid_origin.y as f32 * g.tile_height;
    let (sx, sz) = (g.tile_width / 8., g.tile_height / 8.);
    let start = mesh.solid.positions.len();
    floor(&mut mesh.solid, 32., 352., 32., 160.);
    for p in &mut mesh.solid.positions[start..] {
        *p = [x + p[0] * sx, p[1] * sz, z + p[2] * sz];
    }
    let empty = SurfaceMeshData::default();
    let mut return_wall = |mut panel: SurfaceMeshData, edge: Edge, at, a, b| {
        let (length, depth_scale) = match edge {
            Edge::North | Edge::South => ((b - a) / sx, sz),
            Edge::East | Edge::West => ((b - a) / sz, sx),
        };
        for [_, y, depth] in &mut panel.positions {
            *y *= sz;
            *depth *= depth_scale;
        }
        append_section(mesh, &panel, &empty, [0., length, -3., 0.], edge, at, a, b);
    };
    return_wall(
        rear(true),
        Edge::North,
        z + 32. * sz,
        x + 32. * sx,
        x + 208. * sx,
    );
    return_wall(
        rear(false),
        Edge::North,
        z + 32. * sz,
        x + 224. * sx,
        x + 352. * sx,
    );
    for (edge, u) in [(Edge::West, 32.), (Edge::East, 352.)] {
        return_wall(wall(128.), edge, x + u * sx, z + 32. * sz, z + 160. * sz);
    }
    for (a, b) in [(32., 128.), (160., 352.)] {
        return_wall(
            wall(b - a),
            Edge::South,
            z + 160. * sz,
            x + a * sx,
            x + b * sx,
        );
    }
    mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}
