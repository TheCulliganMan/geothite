//! Open bracing for the long river bridge and timber rails over the ditch.
//! Every course is anchored at a verified deck edge, including the chunk seam.
use crate::mesh::{SurfaceMeshData, modeled_exteriors::bridge_craft_block};
use bevy::prelude::{IVec2, Quat, Vec3};

/// Two panels make each sloping member of a Warren truss. Splitting at
/// cell boundaries lets a cropped bridge keep both cut ends closed.
fn diagonal(mesh: &mut SurfaceMeshData, center: Vec3, run: f32, rise: f32, u: f32) {
    let start = mesh.positions.len();
    let half = 0.5 * run.hypot(rise) + 0.005 * u;
    let t = 0.054 * u;
    bridge_craft_block(
        mesh,
        [-half, half, -t, t, -t, t],
        0.013 * u,
        [0.53, 0.125, 0.052],
        0.,
        u,
    );
    let turn = Quat::from_rotation_z(rise.atan2(run));
    for i in start..mesh.positions.len() {
        mesh.positions[i] = (center + turn * Vec3::from(mesh.positions[i])).to_array();
        mesh.normals[i] = (turn * Vec3::from(mesh.normals[i])).to_array();
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    bounds: [f32; 4],
    deck: IVec2,
    river: bool,
    snow: bool,
) {
    let [w, e, n, s] = bounds;
    let u = (e - w).min(s - n);
    let z = if deck.y == 0 { n - 0.14 * u } else { s + 0.14 * u };
    let span = if river { 32 } else { 8 };
    let start = mesh.positions.len();
    let steel = [0.105, 0.145, 0.163];
    let iron = [0.39, 0.066, 0.031];
    let post = if river { iron } else { [0.29, 0.145, 0.06] };
    let top = if river { 1.12 } else { 0.86 };
    let finish = if river { 0. } else { 3. };
    let beam = |out: &mut SurfaceMeshData, [a, b, lo, hi, r]: [f32; 5], color, kind| {
        bridge_craft_block(
            out,
            [w + a * (e - w), w + b * (e - w), lo * u, hi * u, z - r * u, z + r * u],
            0.022 * u,
            color,
            kind,
            u,
        );
    };
    beam(mesh, [0., 1., -0.35, 0.06, 0.19], [0.19, 0.097, 0.039], 3.);
    beam(mesh, [0., 1., 0.06, 0.17, 0.14], post, finish);
    beam(mesh, [0., 1., top - 0.12, top, 0.12], post, finish);
    if river {
        let panel = deck.x.rem_euclid(4);
        let slope = if panel < 2 { 0.45 } else { -0.45 };
        let y = if matches!(panel, 0 | 3) { 0.36 } else { 0.81 };
        let center = Vec3::new((w + e) * 0.5, y * u, z);
        diagonal(mesh, center, e - w, slope * u, u);
    } else {
        beam(mesh, [0., 1., 0.38, 0.47, 0.082], [0.49, 0.28, 0.114], 3.);
    }
    if deck.x % 4 == 0 || deck.x == span - 1 {
        let end = deck.x == 0 || deck.x == span - 1;
        let x = if deck.x == 0 { 0.18 } else if end { 0.82 } else { 0. };
        let r = if end { 0.15 } else { 0.105 };
        let support = [x - r, x + r, -0.84, top + 0.065, r];
        beam(mesh, support, post, finish);
        let collar = [x - r - 0.04, x + r + 0.04, -0.40, 0.095, r + 0.035];
        beam(mesh, collar, steel, 0.);
        let cap = [x - r - 0.034, x + r + 0.034, top + 0.04, top + 0.135, r + 0.034];
        beam(mesh, cap, if river { steel } else { [0.103, 0.245, 0.194] }, 0.);
        if end {
            let band = [x - r - 0.014, x + r + 0.014, top - 0.17, top - 0.09, r + 0.014];
            beam(mesh, band, [0.82, 0.46, 0.12], 0.);
        }
    }
    if snow {
        for i in start..mesh.positions.len() {
            if mesh.normals[i][1] > 0.75 && mesh.positions[i][1] >= (top - 0.03) * u {
                mesh.colors[i] = [0.76, 0.84, 0.89, 1.];
            }
        }
    }
}
