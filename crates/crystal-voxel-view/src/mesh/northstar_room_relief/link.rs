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
            // Solid, chamfered architectural cap; no pasted raster border.
            k.block([0.5, 15.5, h, h + 0.14, 0.5, 15.5], STEEL);
        }
        // A complete group is assembled below; clipping retains art at its
        // own feet, never a half object protruding into the opposite aisle.
        _ => {}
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
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [3, 4, 5, 5, 3],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'J' => [1, 1, 1, 5, 2],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'Q' => [2, 5, 5, 7, 3],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'X' => [5, 5, 2, 5, 5],
        b'Y' => [5, 5, 2, 2, 2],
        b'Z' => [7, 1, 2, 4, 7],
        b'-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    }
}
fn raised_label(k: &mut Kit<'_>, text: &str) {
    let height = 0.78;
    let slots = (text.len() * 4 - 1) as f32;
    let pitch = (height * k.scale[1] / k.scale[0]).min(13.9 / slots);
    // The lobby sign is located immediately above the first staffed portion
    // of the long network counter. Pod rooms use a centered physical sign.
    let left = if plans()[k.plot.plan].style == "link-lobby" {
        1.0
    } else { 8. - slots * pitch / 2. };

    for (i, c) in text.bytes().enumerate() {
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for column in 0..3 {
                if bits & (4 >> column) == 0 {
                    continue;
                }
                let x = left + (4 * i + column) as f32 * pitch;
                let y = 22.65 - (row + 1) as f32 * height;
                k.block([x, x + pitch, y, y + height, 15.90, 16.0], CREAM);
            }
        }
    }
}
fn rear(k: &mut Kit<'_>, p: &[&Plot]) {
    k.block([0., 16., 0., 1.2, 12.5, 16.], DARK);
    k.block([0., 16., 1.2, 23., 13., 15.6], CASE);
    k.block([0., 16., 23., 24.5, 12.6, 16.], STEEL);
    let _ = p;
    // Deep architectural service wall and inset panel reveals, not an
    // enlarged source tile texture. Source-derived mode colors remain.
    for (a, b) in [(0.45, 3.65), (4.05, 7.85), (8.15, 11.95), (12.35, 15.55)] {
        k.block([a, b, 6.0, 17.7, 15.65, 15.85], DARK);
        k.block([a + 0.13, b - 0.13, 6.4, 17.3, 15.85, 15.94], STEEL);
        k.block([a + 0.3, b - 0.3, 7.5, 16.2, 15.95, 15.97], CASE);
        k.block([a + 0.45, b - 0.45, 15.2, 16.0, 15.98, 16.0], SCREEN);
    }
    k.block([0.5, 15.5, 18.4, 23.20, 15.55, 15.85], DARK);
    k.block(
        [0.7, 15.3, 22.85, 23.14, 15.95, 16.0],
        accent(&plans()[k.plot.plan].style),
    );
    let label = match plans()[k.plot.plan].style.as_str() {
        "link-trade" => "TRADE ROOM",
        "link-time" => "TIME CAPSULE",
        "link-battle" => "BATTLE ARENA",
        _ => "NETWORK DESK",
    };
    raised_label(k, label);
    k.block([0.1, 15.9, 3.8, 4.5, 15.5, 16.], STEEL);
    // Concealed light bead below display: a purposeful visual edge, not a
    // glowing floating prop. All signs retain their real lettering.
    k.block(
        [0.15, 15.85, 4.5, 4.85, 15.51, 16.],
        accent(&plans()[k.plot.plan].style),
    );
}
fn sofa(k: &mut Kit<'_>) {
    signature::sofa(k);
}
fn cabinet(k: &mut Kit<'_>, p: &[&Plot], h: f32) {
    k.block([0.3, 15.7, 0.1, 1.25, 1., 15.], DARK);
    k.block([0.3, 15.7, 1.25, h - 1.2, 1.2, 14.9], CASE);
    k.block([0., 16., h - 1.2, h, 0.7, 15.5], CREAM);
    let _ = p;
    let door = [0.37, 0.49, 0.54];
    for x in [0.8, 6.0, 11.15] {
        let right = (x + 4.05_f32).min(15.15_f32);
        k.block([x, right, 1.85, h - 1.6, 14.91, 15.10], DARK);
        k.block([x + 0.23, right - 0.23, 2.1, h - 1.85, 15.1, 15.23], door);
        k.block(
            [x + 0.48, right - 0.48, 2.5, 3.15, 15.24, 15.40],
            accent(&plans()[k.plot.plan].style),
        );
        let handle = (x + right) / 2.;
        k.block(
            [handle - 0.56, handle + 0.56, h - 2.6, h - 2.3, 15.23, 15.48],
            CREAM,
        );
    }
}
fn table(k: &mut Kit<'_>) {
    // Thick enamel top with real inset metal pedestal pair and foot rail.
    k.block([0.65, 15.35, 5.2, 5.75, 1.05, 14.95], DARK);
    k.block([0.95, 15.05, 5.75, 6.45, 1.35, 14.65], CREAM);
    for x in [3.15, 12.85] {
        k.block([x - 0.55, x + 0.55, 0.75, 5.2, 6.0, 10.0], STEEL);
        k.block([x - 1.8, x + 1.8, 0.12, 0.75, 3.5, 12.5], CASE);
    }
    k.block([3.0, 13.0, 1.7, 2.15, 7.65, 8.35], DARK);
}
fn console(k: &mut Kit<'_>, _p: &[&Plot], mode: &str) {
    signature::link_console(k, mode);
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
            b'g' if region == [18, 2, 4, 1] => signature::service(&mut k, true),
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
