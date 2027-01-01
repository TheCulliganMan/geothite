//! Shopfronts, wall openings and the long directory in the Minneapolis store.
use super::{BRASS, DARK, IVORY, Kit, Paint, Plan, Plot, append_quad, finish, link, palette};
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::scenery_finish::ATLAS_PAINT_UV;

const AMBER: Paint = [1., 0.78, 0.33];
const WOOD: Paint = [0.31, 0.15, 0.077];
const GLASS: Paint = [0.09, 0.22, 0.29];

pub(super) fn wall(k: &mut Kit<'_>, level: usize) {
    let (body, trim) = palette(level);
    let (x, z) = (k.plot.x, k.plot.z);
    let start = k.mesh.solid.positions.len();
    match (x, z) {
        // The entire directory is on the second course. The rear course
        // supports it without leaving a second, partially buried picture.
        (16.., 0) => k.block([0., 16., -1., 29., 0., 16.], WOOD),
        (16.., 1) => directory(k, body, trim),
        (_, 0) => shopfront(k, body, trim),
        (_, 10..) => {
            k.block([0., 16., -1., 0.25, 0., 16.], WOOD);
            for a in [0., 4., 8., 12.] {
                k.block([0., 16., 0.25, 0.34, a + 0.08, a + 3.92], body);
            }
            if z == 11 {
                k.block([0., 16., 0.34, 1.7, 10., 16.], WOOD);
                k.block([0., 16., 1.7, 2.1, 10., 16.], BRASS);
            } else {
                k.block([0., 16., 0.34, 0.6, 0., 0.65], BRASS);
            }
        }
        _ => side(k, body, trim),
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
}

fn shopfront(k: &mut Kit<'_>, body: Paint, trim: Paint) {
    let x = k.plot.x;
    k.block([0., 16., -0.5, 31., 0., 12.7], body);
    k.block([0., 16., 0., 2.1, 12.7, 15.], WOOD);
    k.block([0., 16., 2.1, 2.65, 12.7, 15.], BRASS);
    k.block([0., 16., 8., 9.6, 12.7, 15.], trim);
    k.block([0., 16., 9.6, 10.2, 12.7, 15.6], BRASS);
    k.block([0., 16., 10.2, 28.5, 12.7, 13.3], DARK);
    // Keep joined skyline panels together, including their local palettes.
    k.front([0., 16., 11., 27., 13.45]);
    if matches!(x, 0 | 3 | 13) {
        k.block([0., 0.9, 2.65, 28., 13.5, 15.9], BRASS);
    }
    if matches!(x, 1 | 3 | 11 | 14) {
        k.block([15.1, 16., 2.65, 28., 13.5, 15.9], BRASS);
    }
    k.block([0., 16., 27., 28., 12.7, 15.], BRASS);
    k.block([0., 16., 28., 30.3, 12.7, 15.5], WOOD);
    k.block([0., 16., 30.3, 31.5, 0., 16.], trim);
}

fn directory(k: &mut Kit<'_>, body: Paint, trim: Paint) {
    let x = k.plot.x;
    k.block([0., 16., -1., 32., 0., 11.9], body);
    k.block([0., 16., 0., 2., 11.9, 14.], WOOD);
    k.block([0., 16., 2., 7., 11.9, 13.], trim);
    k.block([0., 16., 7., 7.65, 11.9, 14.], BRASS);
    k.block([0., 16., 31., 32.5, 0., 15.5], WOOD);
    if (18..26).contains(&x) && k.plot.row >= 2 {
        // Project the two actual 16px strips without gutters in the type.
        let (u0, _, v0, _) = k.grid.uv(k.plot.column, k.plot.row - 2);
        let (_, u1, _, v1) = k.grid.uv(k.plot.column + 1, k.plot.row + 1);
        let points = [
            [0., 8.5, 13.7],
            [16., 8.5, 13.7],
            [16., 30., 13.7],
            [0., 30., 13.7],
        ]
        .map(|point| k.point(point));
        append_quad(
            &mut k.mesh.textured,
            points,
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
        for y in [7.7, 30.] {
            k.block([0., 16., y, y + 0.8, 11.9, 14.5], BRASS);
        }
    } else {
        // Bookend the enamel directory with pairs of illuminated flutes.
        k.block([0., 16., 7.65, 31., 11.9, 12.35], WOOD);
        for a in [1., 5.5, 10.] {
            k.block([a, a + 3., 8., 30.8, 12.35, 13.6], body);
            k.block([a + 1., a + 2., 8., 30.8, 13.6, 14.], BRASS);
        }
        if x == 17 || x == 26 {
            k.block([4., 12., 12., 27., 14., 14.6], DARK);
            k.block([5., 11., 13., 26., 14.6, 15.], BRASS);
            k.block([6., 10., 14., 25., 15., 15.8], AMBER);
        }
    }
}

fn side(k: &mut Kit<'_>, body: Paint, trim: Paint) {
    let (x, z) = (k.plot.x, k.plot.z);
    k.block([0., 16., -1., 0.3, 0., 16.], WOOD);
    k.block([0., 16., 0.3, 0.46, 0.1, 15.9], body);
    if x != 0 && x != 27 {
        return;
    }
    let east = x == 27;
    let edge = |v: f32| if east { 16. - v } else { v };
    let mut panel = |a: f32, b: f32, low, high, left, right, paint| {
        let (l, r) = if east {
            (edge(b), edge(a))
        } else {
            (edge(a), edge(b))
        };
        k.block([l, r, low, high, left, right], paint);
    };
    panel(0., 3., 0., 28.5, 0., 16., trim);
    panel(0., 3.8, 28.5, 29.5, 0., 16., WOOD);
    panel(3., 3.7, 0.5, 10., 0., 16., WOOD);
    panel(3.7, 4., 1.65, 8.7, 1.1, 14.9, body);
    panel(3., 4.35, 10., 11., 0., 16., BRASS);
    panel(3., 3.45, 12., 27., 1.1, 14.9, body);
    if z % 2 == 0 {
        panel(3., 4.5, 0.5, 29., 0., 1.3, WOOD);
        panel(4.5, 4.8, 11., 28., 0.2, 1.1, BRASS);
    }
    if z == 3 || z == 7 {
        panel(3.45, 4.8, 14., 25., 4., 12., DARK);
        panel(4.8, 5.3, 15., 24., 5., 11., BRASS);
        panel(5.3, 6., 16., 23., 6., 10., AMBER);
    }
}

#[derive(Clone, Copy)]
enum Opening {
    Lift,
    Up,
    Down,
}

// Only the flanking wall plots supply geometry. The floor and native warp
// stay visible through the opening. Stairs continue beyond the rear edge.
pub(super) fn entrances(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    p: &Plan,
    level: usize,
) {
    use Opening::{Down, Lift, Up};
    let stairs: &[(usize, Opening)] = match level {
        0 => &[(2, Lift), (15, Up)],
        1 | 3 => &[(2, Lift), (12, Up), (15, Down)],
        2 => &[(2, Lift), (12, Down), (15, Up)],
        _ => &[(2, Lift), (12, Down)],
    };
    for &(x, kind) in stairs {
        let Some(left) = link::group(mesh, grid, plots, b'W', [x - 1, 0, 1, 1]) else {
            continue;
        };
        if link::group(mesh, grid, plots, b'W', [x + 1, 0, 1, 1]).is_none() || p.role(x, 0) != b'.'
        {
            continue;
        }
        let start = mesh.solid.positions.len();
        let mut k = link::model(mesh, grid, &left, finish(&p.style));
        k.origin[0] += k.scale[0] * 16.;
        portal(&mut k, kind);
        let solid = &mut k.mesh.solid;
        solid.uvs[start..].fill(ATLAS_PAINT_UV);
        solid.cutaway_ranges.push(start..solid.positions.len());
    }
}

fn portal(k: &mut Kit<'_>, kind: Opening) {
    for a in [-1.7, 16.] {
        k.block([a, a + 1.7, 0., 30., -0.5, 16.], WOOD);
        k.block([a + 0.33, a + 1.37, 0., 29., 16., 16.38], BRASS);
    }
    k.block([-1.8, 17.8, 24., 31., -1., 15.9], DARK);
    k.block([-2., 18., 31., 32.3, -1., 16.3], BRASS);
    k.block([-1.8, 17.8, 24., 24.66, 15.9, 16.4], BRASS);
    match kind {
        Opening::Lift => {
            k.block([0., 16., 0., 24., -3., -2.], DARK);
            for x in [0., 8.35] {
                k.block([x, x + 7.65, 0., 24., -2., -0.7], BRASS);
                k.block([x + 0.65, x + 7., 1., 23., -0.7, -0.5], WOOD);
                k.block([x + 1.1, x + 6.55, 2., 22., -0.5, -0.4], GLASS);
                for i in 0..3 {
                    let a = x + 1.7 + i as f32 * 1.8;
                    k.block([a, a + 0.58, 2., 22., -0.4, -0.21], BRASS);
                }
            }
            for i in 0..5 {
                let x = 2. + i as f32 * 2.55;
                k.block([x, x + 1.65, 26., 29., 15.9, 16.1], AMBER);
            }
        }
        Opening::Up | Opening::Down => {
            let up = matches!(kind, Opening::Up);
            k.block([0., 16., -8., 24., -15., -14.], DARK);
            for i in 0..6 {
                let z = -2.22 * (i + 1) as f32;
                let y = (i + 1) as f32 * if up { 1.6 } else { -1.15 };
                k.block([0., 16., -8., y, z, z + 2.22], GLASS);
                k.block([0., 16., y - 0.36, y, z + 1.83, z + 2.22], IVORY);
            }
            for i in 0..4 {
                let w = (i + 1) as f32;
                let y = if up { 29. - i as f32 } else { 25.6 + i as f32 };
                k.block([8. - w, 8. + w, y, y + 1., 15.9, 16.2], AMBER);
            }
        }
    }
}
