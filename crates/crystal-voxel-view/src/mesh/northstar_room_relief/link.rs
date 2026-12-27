//! Native Link Club additions are usable architectural volume, not an image of
//! furniture on original lobby floor. All groups are inside the exact blocked
//! expansion coordinates. The original console platforms and Link warps remain
//! the older, authoritative models; no geometry touches their legacy envelope.
use super::*;

fn accent(style: &str) -> Paint {
    match style {
        "link-trade" => [0.66, 0.12, 0.13],
        "link-time" => [0.83, 0.51, 0.13],
        "link-battle" => [0.14, 0.35, 0.66],
        _ => [0.10, 0.47, 0.44],
    }
}
const CASE: Paint = [0.19, 0.28, 0.37];
const STEEL: Paint = [0.49, 0.65, 0.71];
const DARK: Paint = [0.07, 0.12, 0.19];
const CREAM: Paint = [0.81, 0.81, 0.68];
const SCREEN: Paint = [0.21, 0.75, 0.69];

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let p = &plans()[k.plot.plan];
    if !p.style.starts_with("link-") {
        return false;
    }
    match role {
        // The old dark border is a cutaway thin base/plinth, not six-foot
        // chunks of generic wall covering the front view.
        b'e' | b'f' => {
            let h = if role == b'f' { 2.4 } else { 5.8 };
            k.block([0., 16., 0., 0.8, 0., 16.], DARK);
            k.block([0., 16., 0.8, h - 0.8, 0., 16.], CASE);
            k.block([0., 16., h - 0.8, h, 0., 16.], STEEL);
            // Preserve the full laid mosaic pattern on the visible cap.
            k.top(h + 0.02);
        }
        // A complete group is assembled below; clipping retains art at its
        // own feet, never a half object protruding into the opposite aisle.
        _ => k.top(0.02),
    }
    true
}
pub(super) fn group<'a>(
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    plots: &'a [Plot],
    role: u8,
    [x, z, w, h]: [usize; 4],
) -> Option<Vec<&'a Plot>> {
    let members: Vec<_> = plots
        .iter()
        .filter(|p| {
            p.role == role
                && (x..x + w).contains(&p.x)
                && (z..z + h).contains(&p.z)
                && p.indices(g.width)
                    .iter()
                    .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
        })
        .collect();
    (members.len() == w * h).then_some(members)
}
pub(super) fn model<'a>(
    mesh: &'a mut TerrainMeshData,
    g: &'a GridGeometry,
    p: &[&Plot],
    f: Finish,
) -> Kit<'a> {
    let l = p.iter().map(|p| p.column).min().unwrap();
    let r = p.iter().map(|p| p.column).max().unwrap() + 1;
    let t = p.iter().map(|p| p.row).min().unwrap();
    let b = p.iter().map(|p| p.row).max().unwrap() + 1;
    let (x, _, z, _) = g.bounds(l, t);
    let (_, e, _, s) = g.bounds(r, b);
    Kit {
        mesh,
        grid: g,
        plot: *p[0],
        p: f,
        origin: [x, z],
        scale: [(e - x) / 16., g.tile_height / 8., (s - z) / 16.],
    }
}
pub(super) fn wall_picture(k: &mut Kit<'_>, p: &[&Plot], y0: f32, y1: f32, z: f32) {
    let l = p.iter().map(|p| p.column).min().unwrap();
    let r = p.iter().map(|p| p.column).max().unwrap() + 1;
    let t = p.iter().map(|p| p.row).min().unwrap();
    let b = p.iter().map(|p| p.row).max().unwrap() + 1;
    let (u0, _, v0, _) = k.grid.uv(l, t);
    let (_, u1, _, v1) = k.grid.uv(r, b);
    let points = [[0.05, y0, z], [15.95, y0, z], [15.95, y1, z], [0.05, y1, z]].map(|v| k.point(v));
    append_quad(
        &mut k.mesh.textured,
        points,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}
fn rear(k: &mut Kit<'_>, p: &[&Plot]) {
    k.block([0., 16., 0., 1.2, 12.5, 16.], DARK);
    k.block([0., 16., 1.2, 23., 13., 16.], CASE);
    k.block([0., 16., 23., 24.5, 12.6, 16.], STEEL);
    wall_picture(k, p, 5.5, 22.95, 16.002);
    k.block([0.1, 15.9, 3.8, 4.5, 15.5, 16.], STEEL);
    // Concealed light bead below display: a purposeful visual edge, not a
    // glowing floating prop. All signs retain their real lettering.
    k.block(
        [0.15, 15.85, 4.5, 4.85, 15.51, 16.],
        accent(&plans()[k.plot.plan].style),
    );
}
fn sofa(k: &mut Kit<'_>) {
    let blue = [0.13, 0.42, 0.43];
    let cushion = [0.28, 0.65, 0.60];
    k.block([0.7, 15.3, 0.1, 1.3, 1.6, 14.4], DARK);
    k.block([0.2, 15.8, 1.3, 4.4, 1., 15.], CASE);
    for i in 0..4 {
        let x = 0.9 + i as f32 * 3.55;
        k.block([x, x + 3.35, 4.4, 6.2, 5.0, 14.2], cushion);
        k.block([x, x + 3.35, 4.45, 11.1, 1.8, 5.0], blue);
        k.block([x + 0.15, x + 3.2, 10.3, 11.4, 1.5, 5.2], cushion);
    }
    for x in [0.1, 15.1] {
        k.block([x, x + 0.8, 4.5, 8.0, 2.0, 14.8], blue);
    }
}
fn cabinet(k: &mut Kit<'_>, p: &[&Plot], h: f32) {
    k.block([0.3, 15.7, 0.1, 1.25, 1., 15.], DARK);
    k.block([0.3, 15.7, 1.25, h - 1.2, 1.2, 14.9], CASE);
    k.block([0., 16., h - 1.2, h, 0.7, 15.5], CREAM);
    wall_picture(k, p, 1.4, h - 1.25, 14.902);
    for x in [0.5, 5.4, 10.5, 15.1] {
        k.block([x, x + 0.16, 1.35, h - 1.2, 14.93, 15.08], STEEL);
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [2., 13.] {
        for z in [2., 13.] {
            k.block([x, x + 1., 0.1, 4.5, z, z + 1.], CASE);
        }
    }
    k.block([0.7, 15.3, 4.5, 5.1, 0.7, 15.3], STEEL);
    k.block([0.9, 15.1, 5.1, 5.6, 0.9, 15.1], CREAM);
}
fn console(k: &mut Kit<'_>, p: &[&Plot], mode: &str) {
    let a = accent(mode);
    let h = if mode == "link-battle" { 18. } else { 14. };
    k.block([0.4, 15.6, 0., 1.5, 1.2, 15.2], DARK);
    k.block([0.6, 15.4, 1.5, 4.5, 1.4, 15.], CASE);
    k.block([0.5, 15.5, 4.5, 5.35, 1.0, 15.4], STEEL);
    k.block([0.6, 15.4, 5.35, h - 1., 2., 14.4], CASE);
    k.block([0.4, 15.6, h - 1., h, 1.7, 14.7], STEEL);
    wall_picture(k, p, 5.5, h - 1.1, 14.402);
    for x in [1.0, 14.6] {
        k.block([x, x + 0.3, 5.35, h - 0.8, 14.42, 14.75], a);
    }
    // The painted Trade Exchange has a real paired readout and conduit.
    // Time Archive has an original circular raised portal face. The battle
    // scoreboard is upright above its unchanged original fighter platform.
    if mode == "link-trade" {
        for x in [2.5, 13.5] {
            k.block([x - 0.65, x + 0.65, 4.8, 5.6, 14.5, 15.5], a);
        }
        k.block([5.0, 11.0, 3.2, 3.8, 14.9, 15.2], SCREEN);
    } else if mode == "link-time" {
        k.block([4.8, 11.2, 3.2, 3.8, 14.9, 15.2], a);
    } else {
        k.block([1.0, 15.0, 3.4, 4.2, 14.9, 15.2], a);
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !p.style.starts_with("link-") {
        return;
    }
    let areas: &[(u8, [usize; 4])] = match p.style.as_str() {
        "link-lobby" => &[
            (b'a', [16, 0, 10, 2]),
            (b'b', [4, 8, 4, 2]),
            (b'c', [18, 8, 4, 2]),
            (b'd', [4, 12, 2, 2]),
            (b'g', [18, 2, 4, 1]),
            (b'g', [24, 2, 2, 1]),
            (b'h', [16, 10, 2, 1]),
            (b'h', [22, 10, 2, 1]),
            (b'h', [20, 12, 2, 1]),
            (b'h', [2, 12, 2, 1]),
            (b'h', [8, 12, 2, 1]),
        ],
        "link-battle" => &[
            (b'a', [10, 0, 12, 2]),
            (b'i', [12, 2, 8, 2]),
            (b'j', [12, 10, 6, 1]),
        ],
        _ => &[
            (b'a', [10, 0, 12, 2]),
            (b'i', [12, 2, 8, 4]),
            (b'j', [12, 10, 6, 2]),
        ],
    };
    for &(role, region) in areas {
        let Some(pp) = group(mesh, g, plots, role, region) else {
            continue;
        };
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        let mut k = model(mesh, g, &pp, finish(&p.style));
        match role {
            b'a' => rear(&mut k, &pp),
            b'b' => sofa(&mut k),
            b'c' => cabinet(&mut k, &pp, 11.),
            b'd' => table(&mut k),
            b'g' => cabinet(&mut k, &pp, 8.4),
            b'h' => cabinet(&mut k, &pp, 6.7),
            b'i' => console(&mut k, &pp, &p.style),
            b'j' => cabinet(&mut k, &pp, 8.8),
            _ => {}
        }
        // All rear / seating / machine depth fades with the rest of the
        // cutaway when a live actor would be occluded. No gameplay support.
        if k.mesh.solid.positions.len() > first_s {
            k.mesh
                .solid
                .cutaway_ranges
                .push(first_s..k.mesh.solid.positions.len());
        }
        if k.mesh.textured.positions.len() > first_t {
            k.mesh
                .textured
                .cutaway_ranges
                .push(first_t..k.mesh.textured.positions.len());
        }
    }
}
