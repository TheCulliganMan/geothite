//! The reviewed Duluth Hill Garden House has a source-authenticated larger
//! annex. It contains actual seedlings, broad benches and a sunny window.
//! Model precisely that new wing without replacing legacy rooms or opening
//! any geometry beyond the installed residential collision plan.
use super::*;
const WOOD: Paint = [0.43, 0.21, 0.10];
const EDGE: Paint = [0.73, 0.46, 0.21];
const DARK: Paint = [0.18, 0.085, 0.041];
pub(super) fn floor(k: &mut Kit<'_>, r: u8) -> bool {
    if plans()[k.plot.plan].style != "garden-house" {
        return false;
    }
    if matches!(r, b'e' | b'f') {
        let h = if r == b'e' { 5.5 } else { 2.5 };
        k.block([0., 16., 0., 1.1, 0., 16.], DARK);
        k.block([0., 16., 1.1, h - 0.7, 0., 16.], WOOD);
        k.block([0., 16., h - 0.7, h, 0., 16.], EDGE);
        k.top(h + 0.02);
    } else {
        k.top(0.02);
    }
    true
}
fn plant(k: &mut Kit<'_>, x: f32, z: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (1.15, 7.1, DARK),
            (1.45, 7.55, WOOD),
            (1.8, 9.7, EDGE),
            (1.6, 9.83, DARK),
            (0., 9.84, DARK),
        ],
    );
    k.block(
        [x - 0.11, x + 0.11, 9.7, 12.1, z - 0.11, z + 0.11],
        [0.21, 0.38, 0.12],
    );
    for (dx, dz, h) in [(-1.4, 0.6, 11.1), (1.2, -0.4, 11.8), (-0.6, -1.05, 12.0)] {
        k.face(
            [
                [x, 10.25, z],
                [x + dx, h, z + dz],
                [x + dx * 0.85, h + 0.25, z + dz * 0.85],
                [x, 10.8, z],
            ],
            [0.35, 0.59, 0.20],
        );
    }
    k.ring(
        [x, z],
        &[
            (0.22, 12.1, [0.27, 0.40, 0.17]),
            (0.88, 12.5, c),
            (0.65, 12.85, c),
            (0., 13.0, [0.89, 0.71, 0.30]),
        ],
    );
}
fn planter(k: &mut Kit<'_>, p: &[&Plot], wide: bool) {
    for x in [0.9, 14.0] {
        for z in [1.0, 14.0] {
            k.block([x, x + 0.8, 0., 1.35, z, z + 0.7], DARK);
        }
    }
    k.block([0.7, 15.3, 1.35, 6.3, 0.9, 15.1], WOOD);
    k.block([0.3, 15.7, 6.3, 7.1, 0.45, 15.55], EDGE);
    link::wall_picture(k, p, 1.55, 6.1, 15.102);
    for x in [1.0, 14.5] {
        k.block([x, x + 0.35, 1.35, 6.15, 15.15, 15.45], EDGE);
    }
    if wide {
        for (x, c) in [
            (2.2, [0.73, 0.24, 0.32]),
            (6.0, [0.53, 0.46, 0.85]),
            (9.8, [0.86, 0.48, 0.27]),
            (13.5, [0.80, 0.79, 0.42]),
        ] {
            plant(k, x, 5.8, c);
        }
    } else {
        plant(k, 4.1, 6.1, [0.68, 0.40, 0.79]);
        plant(k, 11.4, 6.2, [0.84, 0.61, 0.28]);
    }
}
fn rear(k: &mut Kit<'_>, p: &[&Plot]) {
    k.block([0., 16., 0., 1.8, 13.3, 16.], DARK);
    k.block([0., 16., 1.8, 21., 13.7, 16.], WOOD);
    k.block([0., 16., 21., 22.2, 13.1, 16.], EDGE);
    link::wall_picture(k, p, 1.9, 20.9, 16.002);
    k.block([0., 16., 6.0, 6.65, 15.7, 16.], EDGE);
}
fn window(k: &mut Kit<'_>, p: &[&Plot]) {
    k.block([0., 16., 0., 2.0, 1.2, 15.6], DARK);
    k.block([0.4, 15.6, 2., 18.2, 1.3, 3.3], WOOD);
    link::wall_picture(k, p, 5., 18., 3.302);
    for x in [0.5, 7.8, 14.8] {
        k.block([x, x + 0.6, 4.7, 18.5, 3.35, 3.95], EDGE);
    }
    k.block([0.2, 15.8, 4.2, 5.0, 2.9, 5.1], EDGE);
    k.block([0.2, 15.8, 18.2, 19.1, 1.2, 4.0], EDGE);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if p.style != "garden-house" {
        return;
    }
    for (r, region) in [
        (b'a', [10, 0, 8, 2]),
        (b'b', [10, 2, 4, 2]),
        (b'c', [14, 2, 2, 1]),
        (b'b', [16, 2, 1, 2]),
        (b'b', [12, 6, 2, 2]),
        (b'b', [14, 8, 2, 2]),
    ] {
        let Some(pp) = link::group(mesh, g, plots, r, region) else {
            continue;
        };
        let s = mesh.solid.positions.len();
        let t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        match r {
            b'a' => rear(&mut k, &pp),
            b'b' => planter(&mut k, &pp, region[2] >= 4),
            b'c' => window(&mut k, &pp),
            _ => {}
        }
        if k.mesh.solid.positions.len() > s {
            k.mesh
                .solid
                .cutaway_ranges
                .push(s..k.mesh.solid.positions.len());
        }
        if k.mesh.textured.positions.len() > t {
            k.mesh
                .textured
                .cutaway_ranges
                .push(t..k.mesh.textured.positions.len());
        }
    }
}
