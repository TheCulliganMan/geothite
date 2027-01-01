use super::{GOLD, HONEY, IRON, JADE, Kit, LILAC, NAVY, PAPER, Plan, RED, SKY};
use crystal_render_api::rochester_homes::{HOMES, Household};

pub(in super::super) fn carpet(k: &mut Kit<'_>, p: &Plan) {
    let Some(home) = HOMES.iter().find(|h| h.map == p.map) else {
        return;
    };
    let [x, z, w, h] = home.carpet.map(|n| n as f32);
    // The arrival row is kept by the warp mesh. Leave a board-width gap
    // above that row so it cannot take a notch out of the lower binding.
    let z = z.min((p.height - 2) as f32 * 16. - h - 1.);
    let (x0, z0) = (16. * k.plot.x as f32, 16. * k.plot.z as f32);
    if x0 + 16. < x - 3. || x0 > x + w + 3. || z0 + 16. < z || z0 > z + h {
        return;
    }
    let (field, binding) = match home.household {
        Household::Clerk => (JADE, PAPER),
        Household::Patient => ([0.24, 0.135, 0.38], LILAC),
        Household::Bike => (NAVY, GOLD),
        Household::Camera => ([0.43, 0.036, 0.071], HONEY),
        Household::Tea => ([0.58, 0.114, 0.044], PAPER),
    };
    let first = k.mesh.solid.positions.len();
    let mut stitch = |[a, b, c, d]: [f32; 4], layer: u8, color| {
        let (l, r, n, s) = (
            (a - x0).max(0.),
            (b - x0).min(16.),
            (c - z0).max(0.),
            (d - z0).min(16.),
        );
        if l >= r || n >= s {
            return;
        }
        let y = 0.22 + f32::from(layer) * 0.027;
        k.face([[l, y, n], [l, y, s], [r, y, s], [r, y, n]], color);
    };
    for (j, c) in [IRON, field, binding, field, IRON, field]
        .into_iter()
        .enumerate()
    {
        let a = j as f32;
        stitch([x + a, x + w - a, z + a, z + h - a], j as u8, c);
    }
    for j in (2..h as i32 - 1).step_by(3) {
        let top = z + j as f32;
        for i in [x - 2.5, x + w] {
            stitch([i, i + 2.5, top, top + 1.4], 0, PAPER);
        }
    }
    let (cx, cz) = (x + w / 2., z + h / 2.);
    for sign in [-1., 1.] {
        for side in [-1., 1.] {
            let a = cx + sign * (w / 2. - 7.);
            let b = cz + side * (h / 2. - 7.);
            stitch([a - 2.8, a + 2.8, b - 0.6, b + 0.6], 6, binding);
            stitch([a - 0.6, a + 0.6, b - 2.8, b + 2.8], 6, binding);
            for i in 0..4 {
                let dx = sign * (9. + 3. * i as f32);
                let dz = side * (14. - 3. * i as f32);
                stitch(
                    [cx + dx - 1., cx + dx + 1., cz + dz - 1., cz + dz + 1.],
                    6,
                    binding,
                );
            }
        }
    }
    for j in -13_i32..=13 {
        let r = (13 - j.abs()) as f32 + 0.5;
        let a = cz + j as f32;
        stitch([cx - r, cx + r, a, a + 1.], 6, binding);
        stitch([cx - r + 1., cx + r - 1., a, a + 1.], 7, IRON);
    }
    let mut patch = |dx: f32, dz: f32, r: f32, c, layer| {
        for i in -(r as i32)..=r as i32 {
            let t = (r * (r + 0.5) - (i * i) as f32).sqrt();
            let b = cz + dz + i as f32;
            stitch([cx + dx - t, cx + dx + t, b, b + 1.], layer, c);
        }
    };
    match home.household {
        Household::Clerk => {
            for (a, b, r) in [(-3., -2., 3.5), (3., -2., 3.5), (0., 1., 4.), (0., 4., 1.5)] {
                patch(a, b, r, RED, 8);
            }
            patch(-3., -3., 1., PAPER, 9);
        }
        Household::Patient => {
            for (a, b) in [(-5., -2.), (-2., -5.), (2., -5.), (5., -2.)] {
                patch(a, b, 1.4, PAPER, 8);
            }
            patch(0., 2.5, 3.5, PAPER, 8);
        }
        Household::Bike | Household::Camera => {
            patch(0., 0., 7., PAPER, 8);
            patch(0., 0., 5.6, field, 9);
            patch(0., 0., 3.8, IRON, 10);
            if home.household == Household::Camera {
                patch(-1.8, -1.8, 1.5, SKY, 11);
            } else {
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    for j in 0..6 {
                        let r = j as f32;
                        patch(r * a.cos(), r * a.sin(), 0.45, PAPER, 11);
                    }
                }
            }
        }
        Household::Tea => {
            for (a, b) in [(0., -4.), (4., -1.), (-4., -1.), (3., 3.), (-3., 3.)] {
                patch(a, b, 2.3, PAPER, 8);
            }
            patch(0., 0., 2., GOLD, 9);
        }
    }
    k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
