//! Industrial fixtures are drawn as source-complete machine footprints. The
//! old one-model-per-16px quarter produced four separate cuboids in every
//! server, gauge and belt intersection. Use the actual 32px authored machine
//! as one cabinet/tubework/roller, and keep every live shutter and ladder.
use super::*;

const FRAME: Paint = [0.14, 0.23, 0.28];
const IRON: Paint = [0.30, 0.42, 0.48];
const EDGE: Paint = [0.52, 0.65, 0.68];
const DARK: Paint = [0.045, 0.095, 0.13];
const SIGNAL: Paint = [0.16, 0.66, 0.69];
const COPPER: Paint = [0.61, 0.27, 0.14];
const SAFETY: Paint = [0.80, 0.53, 0.20];

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if role != b'l' {
        return false;
    }
    k.top(0.015);
    true
}
fn drawer(k: &mut Kit<'_>, pp: &[&Plot], h: f32) {
    k.block([0.55, 15.45, 0., 1.5, 0.65, 15.35], DARK);
    k.block([0.6, 15.4, 1.5, h - 0.8, 0.8, 15.1], FRAME);
    k.block([0.2, 15.8, h - 0.8, h, 0.4, 15.5], EDGE);
    link::wall_picture(k, pp, 1.7, h - 1.0, 15.102);
    for y in [4.5, 8.4, 12.3] {
        if y + 0.5 < h {
            k.block([0.65, 15.35, y, y + 0.36, 15.105, 15.4], IRON);
        }
    }
    for x in [0.3, 15.2] {
        k.block([x, x + 0.45, 1.45, h - 0.8, 15.04, 15.5], EDGE);
    }
}
fn switchboard(k: &mut Kit<'_>, pp: &[&Plot], tall: bool) {
    let h = if tall { 19. } else { 10.7 };
    drawer(k, pp, h);
    for x in [1.2, 13.8] {
        k.block([x, x + 0.65, 2.2, h - 1.2, 15.4, 15.8], DARK);
    }
    for y in [3.2, 6.0, 8.8] {
        if y < h - 1.5 {
            k.block([13.95, 14.32, y, y + 0.35, 15.8, 15.9], SIGNAL);
        }
    }
    if !tall {
        k.block([1.2, 14.8, h, h + 0.7, 1.6, 12.6], FRAME);
        k.block([2., 13.6, h + 0.7, h + 0.9, 2.1, 10.4], IRON);
    }
}
fn orient(k: &mut Kit<'_>, v: bool, b: [f32; 6], paint: Paint) {
    let [x, e, y, h, z, s] = b;
    k.block(if v { [z, s, y, h, x, e] } else { b }, paint);
}
fn tube(
    k: &mut Kit<'_>,
    vertical: bool,
    side: f32,
    h: f32,
    rad: f32,
    paint: Paint,
    lo: f32,
    hi: f32,
) {
    let pos = |axis: f32, a: f32| {
        let z = side + rad * a.cos();
        let y = h + rad * a.sin();
        if vertical { [z, y, axis] } else { [axis, y, z] }
    };
    for j in 0..10 {
        let a = std::f32::consts::TAU * j as f32 / 10.;
        let b = std::f32::consts::TAU * (j + 1) as f32 / 10.;
        let mut v = [pos(lo, a), pos(hi, a), pos(hi, b), pos(lo, b)];
        if vertical {
            v.swap(1, 3);
        }
        k.face(v, paint);
    }
}
fn pipe(k: &mut Kit<'_>, vertical: bool) {
    for (side, paint) in [(4.75, COPPER), (11.25, IRON)] {
        orient(
            k,
            vertical,
            [0., 16., 0., 1.1, side - 2.3, side + 2.3],
            DARK,
        );
        tube(k, vertical, side, 3.3, 2.2, paint, 0., 16.);
        for t in [3.1, 12.0] {
            tube(k, vertical, side, 3.3, 2.53, EDGE, t, t + 0.7);
        }
        orient(
            k,
            vertical,
            [6.9, 9.1, 1.0, 2.3, side - 2.6, side + 2.6],
            FRAME,
        );
    }
}
fn roller(k: &mut Kit<'_>, vertical: bool) {
    for z in [0.45, 13.95] {
        orient(k, vertical, [0., 16., 0., 1.5, z, z + 1.6], DARK);
        orient(k, vertical, [0., 16., 3.9, 5.3, z, z + 1.6], EDGE);
    }
    orient(k, vertical, [0., 16., 1.5, 3.2, 1.9, 14.1], FRAME);
    for x in [1.1, 3.8, 6.5, 9.2, 11.9, 14.6] {
        tube(k, !vertical, x, 3.55, 0.70, IRON, 2.0, 13.95);
    }
}
fn turbine(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0., 1.0, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 1., 3.3, 0.8, 15.2], FRAME);
    k.ring(
        [8., 8.],
        &[
            (7.1, 3.3, IRON),
            (7.1, 4.7, EDGE),
            (6.05, 5.25, DARK),
            (5.45, 4.4, DARK),
        ],
    );
    // Real low impeller seated inside an octagonal shroud, not an extra
    // tile of sideways-painted copy. Five pitched blades join one spindle.
    for j in 0..5 {
        let a = std::f32::consts::TAU * j as f32 / 5.;
        let point = |r: f32, d: f32, y: f32| [8. + r * (a + d).cos(), y, 8. + r * (a + d).sin()];
        k.face(
            [
                point(1.4, 0., 4.5),
                point(5.3, 0.1, 4.7),
                point(5.3, 0.52, 5.0),
                point(1.5, 0.72, 4.7),
            ],
            SAFETY,
        );
    }
    k.ring(
        [8., 8.],
        &[
            (1.55, 4.0, DARK),
            (1.7, 4.75, EDGE),
            (1.0, 5.9, IRON),
            (0., 6.05, IRON),
        ],
    );
}
fn vertical_run(p: &Plan, x: usize, z: usize, block: u16) -> bool {
    let same = |dx: isize, dz: isize| {
        x.checked_add_signed(dx)
            .zip(z.checked_add_signed(dz))
            .and_then(|(x, z)| p.cell(x, z))
            .is_some_and(|(b, r)| b == block && r == b'l')
    };
    (same(0, -2) || same(0, 2)) && !(same(-2, 0) || same(2, 0))
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !matches!(
        p.map.as_str(),
        "MnIceOperations" | "MnIceRecords" | "MnIceMaintenance" | "MnIceTransfer"
    ) {
        return;
    }
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            let Some((block, b'l')) = p.cell(x, z) else {
                continue;
            };
            let Some(pp) = link::group(mesh, g, plots, b'l', [x, z, 2, 2]) else {
                continue;
            };
            let s = mesh.solid.positions.len();
            let t = mesh.textured.positions.len();
            let mut k = link::model(mesh, g, &pp, finish(&p.style));
            let vertical = vertical_run(p, x, z, block);
            match (p.map.as_str(), block) {
                ("MnIceMaintenance", 0x5c) => pipe(&mut k, vertical),
                ("MnIceMaintenance", 0x16) => turbine(&mut k),
                ("MnIceMaintenance", 0x47)
                    if [(10, 12), (20, 12), (8, 16), (18, 16)].contains(&(x, z)) =>
                {
                    turbine(&mut k)
                }
                ("MnIceTransfer", 0x5e) => roller(&mut k, vertical),
                ("MnIceOperations", 0x5b)
                    if [(12, 6), (16, 6), (24, 8), (4, 8), (16, 12), (16, 18)]
                        .contains(&(x, z)) =>
                {
                    signature::switchgear(&mut k)
                }
                ("MnIceOperations", 0x5b) => switchboard(&mut k, &pp, true),
                ("MnIceRecords", 0x5d) => drawer(&mut k, &pp, 14.5),
                _ => switchboard(&mut k, &pp, false),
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
}
