//! North Bell's actual four deck plans, each registered in
//! timber_interiors/ore_ship.rs. A whole named apparatus owns its exact
//! blocked source footprint, never the adjoining gangway, ladder or aisle.
use super::*;

const STEEL: Paint = [0.22, 0.31, 0.34];
const DARK: Paint = [0.07, 0.13, 0.16];
const LIGHT: Paint = [0.53, 0.63, 0.63];
const RED: Paint = [0.42, 0.105, 0.064];
const RED_TRIM: Paint = [0.66, 0.25, 0.13];
const CREAM: Paint = [0.78, 0.76, 0.58];
const GLASS: Paint = [0.30, 0.57, 0.66];
const BRASS: Paint = [0.64, 0.45, 0.20];
const OAK: Paint = [0.39, 0.22, 0.12];
const RUBBER: Paint = [0.08, 0.11, 0.12];

#[derive(Clone, Copy)]
struct Group {
    xy: [usize; 2],
    size: [usize; 2],
    role: u8,
    kind: u8,
}
const fn grp(x: usize, z: usize, w: usize, h: usize, role: u8, kind: u8) -> Group {
    Group {
        xy: [x, z],
        size: [w, h],
        role,
        kind,
    }
}
const DECK: &[Group] = &[
    grp(3, 0, 3, 2, b'f', 0),
    grp(27, 0, 4, 2, b'm', 1),
    grp(2, 2, 8, 4, b'a', 2),
    grp(26, 2, 6, 4, b'p', 3),
    grp(16, 3, 4, 3, b'n', 4),
    grp(10, 4, 6, 4, b'h', 5),
    grp(20, 4, 6, 4, b'h', 5),
    grp(2, 10, 2, 2, b'w', 6),
    grp(30, 10, 2, 2, b'w', 6),
];
const BRIDGE: &[Group] = &[
    grp(0, 0, 12, 2, b'v', 7),
    grp(4, 2, 4, 2, b'o', 8),
    grp(8, 4, 2, 2, b'c', 9),
    grp(2, 6, 2, 2, b'r', 10),
];
const HOLD: &[Group] = &[
    grp(2, 0, 5, 6, b's', 11),
    grp(8, 0, 5, 6, b's', 12),
    grp(14, 0, 5, 6, b's', 13),
    grp(4, 8, 2, 2, b'q', 14),
    grp(14, 8, 2, 2, b'q', 14),
    grp(0, 0, 2, 6, b'k', 20),
    grp(7, 0, 1, 6, b'k', 20),
    grp(13, 0, 1, 6, b'k', 20),
    grp(19, 0, 1, 6, b'k', 20),
];
const MESS: &[Group] = &[
    grp(4, 0, 6, 2, b'v', 15),
    grp(0, 2, 4, 2, b'l', 16),
    grp(0, 4, 2, 4, b'i', 17),
    grp(4, 4, 4, 2, b'd', 18),
    grp(10, 2, 4, 4, b'b', 19),
    grp(10, 6, 2, 2, b'l', 16),
    grp(0, 0, 4, 2, b'k', 21),
    grp(10, 0, 4, 2, b'k', 21),
];
fn groups(p: &Plan) -> &'static [Group] {
    match p.map.as_str() {
        "MnDuluthOreDeck" => DECK,
        "MnDuluthOreBridge" => BRIDGE,
        "MnDuluthOreHold" => HOLD,
        "MnDuluthOreMess" => MESS,
        _ => &[],
    }
}
fn inside(g: Group, p: &Plot) -> bool {
    (g.xy[0]..g.xy[0] + g.size[0]).contains(&p.x) && (g.xy[1]..g.xy[1] + g.size[1]).contains(&p.z)
}
pub(super) fn prune_partial(
    p: &Plan,
    g: &GridGeometry,
    plots: &mut Vec<Plot>,
    reserved: &mut [bool],
) {
    for &model in groups(p) {
        if plots
            .iter()
            .filter(|v| inside(model, v) && v.role == model.role)
            .count()
            != model.size[0] * model.size[1]
        {
            plots.retain(|v| {
                if inside(model, v) {
                    for i in v.indices(g.width) {
                        reserved[i] = false;
                    }
                    false
                } else {
                    true
                }
            });
        }
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let p = &plans()[k.plot.plan];
    if groups(p).is_empty() {
        return false;
    }
    if role == b't' {
        // Actual painted lake squares are blocked by the ship source, not
        // house walls. Keep their native color/detail below the deck datum.
        k.top(-7.8);
    } else {
        // Only the blocked underlay; open deck, cabin and machine aisles
        // retain their native floor textures and foot support.
        k.block(
            [0., 16., -0.02, 0.04, 0., 16.],
            if matches!(p.style.as_str(), "north-bell-mess" | "north-bell-bridge") {
                OAK
            } else {
                STEEL
            },
        );
    }
    true
}
fn kit<'a>(mesh: &'a mut TerrainMeshData, g: &'a GridGeometry, pp: &[&Plot]) -> Kit<'a> {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 2;
    let z = pp.iter().map(|p| p.row).min().unwrap();
    let s = pp.iter().map(|p| p.row).max().unwrap() + 2;
    let (w, _, n, _) = g.bounds(x, z);
    let (_, e, _, s) = g.bounds(e - 1, s - 1);
    Kit {
        mesh,
        grid: g,
        plot: *pp[0],
        p: finish("north-bell"),
        origin: [w, n],
        scale: [(e - w) / 16., g.tile_height / 8., (s - n) / 16.],
    }
}
fn finish_range(k: &mut Kit<'_>, start: usize, tex: usize) {
    k.mesh
        .solid
        .cutaway_ranges
        .push(start..k.mesh.solid.positions.len());
    if tex != k.mesh.textured.positions.len() {
        k.mesh
            .textured
            .cutaway_ranges
            .push(tex..k.mesh.textured.positions.len());
    }
}
fn sill(k: &mut Kit<'_>, door: f32, width: f32, pilot: bool) {
    let high = if pilot { 32. } else { 25. };
    let (lo, hi) = (door - width * 0.5, door + width * 0.5);
    let wall = if pilot { CREAM } else { RED };
    let roof = if pilot { STEEL } else { RED_TRIM };
    // Complete shell with a real doorway aligned to the native companionway
    // outside this blocked footprint; no model touches the actual warp cell.
    k.block([0.1, 15.9, 0., 1.1, 0.1, 15.9], DARK);
    k.block([0.25, 15.75, 1.1, high - 2.5, 0.3, 1.3], wall);
    for x in [0.25, 15.0] {
        k.block([x, x + 0.75, 1.1, high - 2.5, 1.3, 15.6], wall);
    }
    for (a, b) in [(0.95, lo), (hi, 15.0)] {
        k.block([a, b, 1.1, high - 2.5, 14.1, 15.4], wall);
        let middle = (a + b) * 0.5;
        if b - a > 2.2 {
            k.block(
                [a + 0.4, b - 0.4, high * 0.46, high * 0.76, 15.4, 15.56],
                DARK,
            );
            for (x, y) in [(a + 0.65, middle - 0.18), (middle + 0.18, b - 0.65)] {
                k.block([x, y, high * 0.48, high * 0.73, 15.56, 15.71], GLASS);
            }
            k.block(
                [a + 0.3, b - 0.3, high * 0.43, high * 0.46, 15.4, 15.87],
                CREAM,
            );
        }
    }
    // A dark recessed companionway, with lintel and weather door jambs.
    // This is above the painted blocked wall, not a walk obstruction.
    for x in [lo - 0.25, hi] {
        k.block([x, x + 0.25, 1.1, 16.5, 14.0, 15.85], LIGHT);
    }
    k.block([lo - 0.25, hi + 0.25, 16.2, high - 2.5, 14.1, 15.6], wall);
    k.block([lo - 0.45, hi + 0.45, 16.2, 17., 14.0, 15.85], CREAM);
    // Smooth stepped roof cap, skylight and seam instead of pixel-front box.
    k.block([0., 16., high - 2.5, high - 1.4, 0., 16.], DARK);
    k.block([0.25, 15.75, high - 1.4, high, 0.25, 15.75], roof);
    k.block([0.6, 15.4, high, high + 0.5, 0.7, 15.3], roof);
    for z in [3.0, 7.8, 12.5] {
        k.block([0.75, 15.25, high + 0.5, high + 0.64, z, z + 0.12], DARK);
    }
}
fn funnel(k: &mut Kit<'_>, mast: bool) {
    k.block([0.3, 15.7, -0.2, 3.4, 0.3, 15.7], STEEL);
    if mast {
        k.ring(
            [8., 9.],
            &[
                (2.0, 3.4, DARK),
                (1.5, 4.0, STEEL),
                (0.55, 7., LIGHT),
                (0.48, 39., LIGHT),
                (0.22, 42., LIGHT),
                (0., 42., BRASS),
            ],
        );
        k.block([2.0, 14.0, 29.0, 29.6, 8.7, 9.3], LIGHT);
        for x in [2.8, 13.2] {
            k.ring(
                [x, 9.],
                &[
                    (0.34, 28.5, DARK),
                    (0.45, 29.8, BRASS),
                    (0.40, 31.0, CREAM),
                    (0., 31.2, CREAM),
                ],
            );
        }
    } else {
        k.ring(
            [8., 8.],
            &[
                (4.5, 3.4, DARK),
                (4.2, 5.0, RED),
                (3.9, 21.0, RED),
                (3.8, 22.5, CREAM),
                (4.1, 24.0, DARK),
                (4.4, 25.4, DARK),
                (3.25, 25.4, RUBBER),
                (3.1, 23.9, DARK),
                (0., 23.9, DARK),
            ],
        );
        k.ring([8., 8.], &[(4.0, 10.8, RED_TRIM), (4.0, 12.0, RED_TRIM)]);
    }
}
fn hatch(k: &mut Kit<'_>) {
    k.block([0.25, 15.75, 0., 1.8, 0.3, 15.7], DARK);
    k.block([0.6, 15.4, 1.8, 3.8, 0.7, 15.3], RED);
    k.block([0.8, 15.2, 3.8, 4.3, 0.9, 15.1], RED_TRIM);
    for z in [3.4, 7.8, 12.2] {
        k.block([1.0, 15.0, 4.3, 4.65, z, z + 0.30], DARK);
    }
    for x in [1.1, 14.25] {
        k.block([x, x + 0.65, 1.2, 4.9, 0.6, 15.4], LIGHT);
    }
    for x in [3.0, 8.0, 13.0] {
        for z in [1.0, 14.6] {
            k.block([x - 0.24, x + 0.24, 3.0, 4.7, z, z + 0.42], BRASS);
        }
    }
}
fn winch(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0., 1.3, 1., 15.], DARK);
    for x in [1.0, 13.7] {
        k.block([x, x + 1.2, 1.3, 7.2, 2.0, 14.], STEEL);
    }
    // A horizontally supported winding drum and its visible layered cable.
    for i in 0..20 {
        let a = std::f32::consts::TAU * i as f32 / 20.;
        let b = std::f32::consts::TAU * (i + 1) as f32 / 20.;
        let p = |x: f32, t: f32| [x, 5.0 + 2.7 * t.sin(), 8. + 3.6 * t.cos()];
        k.face([p(2.2, a), p(13.7, a), p(13.7, b), p(2.2, b)], RUBBER);
    }
    for x in [2.0, 13.5] {
        k.block([x, x + 0.35, 2.2, 7.9, 3.9, 12.1], LIGHT);
    }
    for x in [4.0, 6.1, 8.2, 10.3] {
        k.block([x, x + 0.12, 7.55, 7.9, 4.0, 12.0], LIGHT);
    }
}
fn wheelhouse_glass(k: &mut Kit<'_>, portholes: bool) {
    let lo = 5.;
    let hi = 27.;
    k.block([0., 16., 0., lo, 0.6, 3.0], STEEL);
    k.block([0., 16., lo, hi, 0.6, 2.0], DARK);
    if portholes {
        // Round glazed portholes with bronze bezels on the actual mess wall.
        for x in [2., 6., 10., 14.] {
            for i in 0..24 {
                let a = std::f32::consts::TAU * i as f32 / 24.;
                let b = std::f32::consts::TAU * (i + 1) as f32 / 24.;
                let pt =
                    |r: f32, t: f32, z: f32| [x + r * 0.78 * t.cos(), 16. + r * 5.8 * t.sin(), z];
                k.face(
                    [
                        [x, 16., 2.2],
                        pt(0.87, a, 2.2),
                        pt(0.87, b, 2.2),
                        [x, 16., 2.2],
                    ],
                    GLASS,
                );
                k.face(
                    [
                        pt(0.87, a, 2.24),
                        pt(1., a, 2.24),
                        pt(1., b, 2.24),
                        pt(0.87, b, 2.24),
                    ],
                    BRASS,
                );
            }
        }
    } else {
        for i in 0..6 {
            let x = i as f32 * 16.0 / 6.0;
            let e = (i + 1) as f32 * 16.0 / 6.0;
            k.block([x + 0.12, e - 0.12, lo + 0.8, hi - 1.1, 2.0, 2.15], GLASS);
            k.block(
                [x + 0.12, e - 0.12, lo + 0.8, lo + 5.0, 2.15, 2.23],
                [0.31, 0.46, 0.53],
            );
            k.block([x + 0.02, x + 0.12, lo, hi, 2.0, 2.65], LIGHT);
            // Subtle diagonal glass reflection strips, not opaque blue wall.
            k.face(
                [
                    [x + 0.3, hi - 1.7, 2.24],
                    [x + 0.53, hi - 1.7, 2.24],
                    [e - 0.5, lo + 2.0, 2.24],
                    [e - 0.73, lo + 2.0, 2.24],
                ],
                [0.51, 0.71, 0.73],
            );
        }
    }
    k.block([0., 16., hi - 0.6, hi + 0.7, 0.3, 3.0], LIGHT);
    k.block([0., 16., lo - 0.4, lo + 0.35, 0.3, 3.5], BRASS);
}
fn desk(k: &mut Kit<'_>, kind: u8) {
    let h = if kind == 8 { 11.5 } else { 9. };
    k.block([0.5, 15.5, 0., 1.0, 0.6, 15.4], DARK);
    for x in [0.7, 14.0] {
        k.block([x, x + 1.3, 1., h - 1., 0.7, 15.3], OAK);
    }
    k.block([0.7, 15.3, h - 1., h, 0.6, 15.4], OAK);
    k.block([0.4, 15.6, h, h + 0.5, 0.4, 15.6], BRASS);
    if kind == 8 {
        // Joined helm and radar cabinet: actual wheel at x4/5 and radar x6/7.
        k.block([0.9, 7.3, 1., h - 1., 1., 8.4], OAK);
        k.block([8.0, 15.3, 1., h - 1., 1., 15.3], STEEL);
        k.block([9., 14.3, h + 0.5, h + 7., 2.0, 9.0], DARK);
        k.block([9.5, 13.8, h + 1.3, h + 6.4, 9.0, 9.2], [0.14, 0.57, 0.42]);
        for x in [10.0, 11.2, 12.4] {
            k.block([x, x + 0.05, h + 1.5, h + 6.1, 9.2, 9.22], STEEL);
        }
        for y in [h + 2., h + 3.5, h + 5.] {
            k.block([9.7, 13.6, y, y + 0.06, 9.22, 9.24], LIGHT);
        }
        // Round six-spoked upright steering wheel with metal central hub.
        for i in 0..32 {
            let a = std::f32::consts::TAU * i as f32 / 32.;
            let b = std::f32::consts::TAU * (i + 1) as f32 / 32.;
            let pt =
                |r: f32, t: f32, z: f32| [4.2 + r * 1.70 * t.cos(), h + 4. + r * 4.8 * t.sin(), z];
            k.face(
                [
                    pt(0.81, a, 12.),
                    pt(1., a, 12.),
                    pt(1., b, 12.),
                    pt(0.81, b, 12.),
                ],
                BRASS,
            );
            k.face(
                [
                    pt(1., a, 11.2),
                    pt(1., b, 11.2),
                    pt(1., b, 12.),
                    pt(1., a, 12.),
                ],
                OAK,
            );
        }
        for i in 0..6 {
            let a = std::f32::consts::TAU * i as f32 / 6.;
            let b = a + 0.09;
            k.face(
                [
                    [4.2, h + 4., 12.02],
                    [4.2 + 1.45 * a.cos(), h + 4. + 4.1 * a.sin(), 12.02],
                    [4.2 + 1.45 * b.cos(), h + 4. + 4.1 * b.sin(), 12.02],
                    [4.2, h + 4., 12.02],
                ],
                OAK,
            );
        }
        k.block([3.84, 4.56, h + 3.4, h + 4.6, 11.15, 12.25], BRASS);
    } else if kind == 9 {
        // Original paper chart resting on the chart table, not a full-table
        // enlarged tile; the map's texture appears only in the chart itself.
        k.block([1.2, 14.8, h + 0.55, h + 0.75, 2., 12.5], CREAM);
        let (u0, _, v0, _) = k.grid.uv(k.plot.column, k.plot.row);
        let (_, u1, _, v1) = k.grid.uv(k.plot.column + 3, k.plot.row + 3);
        // Crop to the actual printed chart inside the blocked 2x2 drawing;
        // the heavy furniture frame is genuine timber, not miniature art.
        let a = k.point([2.0, h + 0.77, 2.6]);
        let b = k.point([14.0, h + 0.77, 11.8]);
        append_top(
            &mut k.mesh.textured,
            [a[0], b[0], a[2], b[2]],
            a[1],
            (
                u0 + (u1 - u0) * 0.15,
                u1 - (u1 - u0) * 0.15,
                v0 + (v1 - v0) * 0.16,
                v1 - (v1 - v0) * 0.16,
            ),
        );
        k.ring(
            [13., 13.7],
            &[
                (0., h + 0.6, DARK),
                (1.2, h + 0.7, BRASS),
                (1.0, h + 1.1, CREAM),
                (0., h + 1.1, CREAM),
            ],
        );
    } else {
        k.block([1.8, 14.2, h + 0.5, h + 5.2, 2., 10.1], STEEL);
        for x in [3., 6.2] {
            k.block([x, x + 2.1, h + 1., h + 3.3, 10.1, 10.28], DARK);
        }
        for x in [10., 11.8] {
            k.ring(
                [x, 11.],
                &[
                    (0., h + 0.5, DARK),
                    (0.6, h + 0.8, LIGHT),
                    (0.5, h + 1.1, BRASS),
                ],
            );
        }
        k.block([12.6, 13.0, h + 5.2, h + 10., 3., 3.5], LIGHT);
    }
}
fn signal(k: &mut Kit<'_>, kind: u8) {
    let color = match kind {
        11 => [0.90, 0.18, 0.09],
        12 => [0.94, 0.61, 0.12],
        _ => [0.17, 0.74, 0.44],
    };
    k.block([0.25, 15.75, 0., 1.4, 0.4, 15.6], DARK);
    // Two tall stringer rails and a real angled central hopper, set back
    // from the south-side reachable signal switch.
    for x in [0.5, 14.2] {
        k.block([x, x + 1.2, 1.4, 35., 0.6, 15.4], STEEL);
    }
    k.block([0.5, 15.4, 32., 35., 0.6, 15.4], LIGHT);
    k.block([1.5, 14.5, 28.6, 30.6, 1., 9.7], DARK);
    k.face(
        [
            [14.0, 30.6, 9.7],
            [2.0, 30.6, 9.7],
            [5.2, 17.8, 12.0],
            [10.8, 17.8, 12.0],
        ],
        STEEL,
    );
    k.face(
        [
            [10.8, 17.8, 12.0],
            [5.2, 17.8, 12.0],
            [6.1, 13.7, 13.5],
            [9.9, 13.7, 13.5],
        ],
        LIGHT,
    );
    k.block([6.1, 9.9, 3.0, 13.7, 11.0, 13.5], DARK);
    for y in [4., 7.2, 10.4, 13.6] {
        k.block([1.4, 14.6, y, y + 0.55, 2., 6.4], LIGHT);
    }
    // Front-facing signal in a round bezel with the actual hue, above a
    // readable reachable lever on the same native (4,5)/(10,5)/(16,5) bay.
    k.block([5.1, 10.9, 6.5, 20.4, 13.5, 15.4], STEEL);
    k.block([5.6, 10.4, 7.4, 12.1, 15.4, 15.58], DARK);
    for i in 0..28 {
        let a = std::f32::consts::TAU * i as f32 / 28.;
        let b = std::f32::consts::TAU * (i + 1) as f32 / 28.;
        let pt = |r: f32, t: f32, z: f32| [8. + r * 2.0 * t.cos(), 16.5 + r * 3.0 * t.sin(), z];
        k.face(
            [
                [8., 16.5, 15.7],
                pt(0.8, a, 15.7),
                pt(0.8, b, 15.7),
                [8., 16.5, 15.7],
            ],
            color,
        );
        k.face(
            [
                pt(0.8, a, 15.65),
                pt(1., a, 15.65),
                pt(1., b, 15.65),
                pt(0.8, b, 15.65),
            ],
            BRASS,
        );
    }
    k.block([7.7, 8.3, 8.1, 11.8, 15.58, 15.84], LIGHT);
    k.block([7.0, 9.0, 11.45, 11.85, 15.6, 15.94], color);
}
fn cart(k: &mut Kit<'_>) {
    for x in [1.2, 12.8] {
        for z in [3., 11.5] {
            k.block([x, x + 1.9, 0., 2.2, z, z + 1.9], DARK);
        }
    }
    k.block([0.4, 15.6, 2.2, 3.0, 0.8, 15.2], STEEL);
    for z in [0.8, 13.9] {
        k.block([0.4, 15.6, 3., 7.7, z, z + 1.2], RED);
    }
    for x in [0.4, 14.5] {
        k.block([x, x + 1.1, 3., 7.7, 1.8, 13.9], RED);
    }
    for x in [2.0, 6.0, 10.0] {
        for z in [3.0, 8.0] {
            k.block([x, x + 2.7, 3.0, 5.1, z, z + 3.3], [0.31, 0.25, 0.21]);
        }
    }
}
fn galley(k: &mut Kit<'_>, kind: u8) {
    let h = if kind == 17 { 10. } else { 11. };
    k.block([0.5, 15.5, 0., 1.1, 0.6, 15.4], DARK);
    k.block(
        [0.7, 15.3, 1.1, h - 0.8, 0.8, 15.2],
        if kind == 17 { STEEL } else { OAK },
    );
    k.block(
        [0.3, 15.7, h - 0.8, h, 0.3, 15.7],
        if kind == 17 { LIGHT } else { CREAM },
    );
    for x in [1.1, 8.1] {
        k.block([x, x + 6.8, 2., h - 1.4, 15.2, 15.42], DARK);
        k.block(
            [x + 0.3, x + 6.5, 2.4, h - 1.8, 15.42, 15.54],
            if kind == 17 { STEEL } else { OAK },
        );
        k.block([x + 2.7, x + 4.1, h - 3.1, h - 2.75, 15.54, 15.88], BRASS);
    }
    if kind == 17 {
        for x in [4., 12.] {
            for z in [4., 12.] {
                k.ring(
                    [x, z],
                    &[
                        (0., h, DARK),
                        (2.1, h + 0.1, DARK),
                        (2.0, h + 0.5, RUBBER),
                        (0., h + 0.5, RUBBER),
                    ],
                );
            }
        }
        k.ring(
            [4., 4.],
            &[
                (0., h + 0.55, DARK),
                (1.8, h + 0.7, STEEL),
                (1.8, h + 2.6, STEEL),
                (2.0, h + 2.9, LIGHT),
                (0., h + 2.9, LIGHT),
            ],
        );
    } else {
        for (i, x) in [2.5, 6.5, 10.5].into_iter().enumerate() {
            k.block(
                [x, x + 2.1, h, h + 3.0 + (i % 2) as f32, 3., 7.0],
                [0.42, 0.47, 0.32],
            );
            k.block([x + 0.1, x + 2.0, h + 2.5, h + 2.8, 7.0, 7.14], CREAM);
        }
    }
}
fn banquette(k: &mut Kit<'_>) {
    for x in [0.8, 12.8] {
        k.block([x, x + 2.3, 0., 3.8, 0.8, 15.2], DARK);
        k.block([x, x + 2.3, 3.8, 5.0, 0.8, 15.2], RED);
        k.block([x, x + 0.55, 5.0, 9.5, 0.8, 15.2], RED_TRIM);
    }
    for z in [2., 12.7] {
        k.block([5.0, 11.0, 0., 7.2, z, z + 1.15], DARK);
    }
    k.block([4.1, 11.9, 7.2, 8.2, 0.7, 15.3], OAK);
    for z in [4., 12.] {
        k.ring(
            [8., z],
            &[
                (0., 8.2, CREAM),
                (2.5, 8.25, CREAM),
                (2.5, 8.52, CREAM),
                (1.7, 8.52, BRASS),
                (0., 8.49, CREAM),
            ],
        );
    }
}
fn berths(k: &mut Kit<'_>) {
    for x in [0.5, 8.3, 14.8] {
        k.block([x, x + 0.7, 0., 24., 0.5, 15.5], DARK);
    }
    for y in [2.5, 13.5] {
        for x in [0.9, 8.7] {
            k.block([x, x + 6.5, y, y + 1.1, 0.6, 15.4], OAK);
            k.block([x + 0.15, x + 6.35, y + 1.1, y + 2.6, 0.85, 15.15], CREAM);
            k.block(
                [x + 0.22, x + 6.28, y + 2.6, y + 3.05, 4.3, 15.0],
                [0.24, 0.45, 0.42],
            );
            k.block([x + 0.6, x + 5.9, y + 2.6, y + 3.35, 1.2, 4.1], CREAM);
            k.block([x, x + 6.5, y + 1.2, y + 1.8, 14.8, 15.5], LIGHT);
        }
    }
    for y in [5., 8.5, 12., 15.5, 19.] {
        k.block([8.1, 9.4, y, y + 0.4, 15.1, 15.65], LIGHT);
    }
}
fn stringer(k: &mut Kit<'_>) {
    k.block([0.3, 15.7, 0.0, 1.2, 0.2, 15.8], DARK);
    k.block([0.7, 15.3, 1.2, 4.5, 0.4, 15.6], STEEL);
    // One continuous longitudinal support through all six authentic
    // blocked rows, not a separate port wall for every painted quadrant.
    k.block([5., 11., 4.5, 30.6, 0.4, 15.6], DARK);
    k.block([2.5, 13.5, 30.6, 32.7, 0.4, 15.6], LIGHT);
    for z in [1.0, 6.0, 11.0, 14.4] {
        k.block([2.3, 13.7, 1.2, 32.7, z, z + 0.65], STEEL);
        k.block([3.0, 13.0, 4.9, 5.6, z, z + 0.78], BRASS);
    }
}
fn rear_cabinet(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 29., 0.6, 2.8], OAK);
    k.block([0.5, 15.5, 12.5, 26.1, 2.8, 9.2], DARK);
    for i in 0..4 {
        let x = i as f32 * 3.65 + 0.85;
        k.block([x, x + 3.35, 13.0, 25.65, 9.2, 9.68], OAK);
        k.block([x + 0.28, x + 3.07, 13.5, 25.15, 9.68, 9.78], CREAM);
        k.block([x + 0.54, x + 2.82, 13.9, 24.8, 9.78, 9.92], OAK);
        k.block([x + 2.5, x + 2.8, 18.1, 19.5, 9.92, 10.12], BRASS);
    }
    k.block([0., 16., 26.1, 27., 2.8, 9.8], CREAM);
    k.block([0., 16., 28.6, 29.4, 0.3, 3.1], CREAM);
}
fn model(k: &mut Kit<'_>, kind: u8) {
    match kind {
        0 => funnel(k, false),
        1 => funnel(k, true),
        2 => sill(k, 9., 2.0, false),
        3 => sill(k, 6.67, 2.67, true),
        4 => sill(k, 10., 4., false),
        5 => hatch(k),
        6 => winch(k),
        7 => wheelhouse_glass(k, false),
        8..=10 => desk(k, kind),
        11..=13 => signal(k, kind),
        14 => cart(k),
        15 => wheelhouse_glass(k, true),
        16..=17 => galley(k, kind),
        18 => banquette(k),
        19 => berths(k),
        20 => stringer(k),
        21 => rear_cabinet(k),
        _ => {}
    }
}
fn course(k: &mut Kit<'_>, role: u8, deck: bool) {
    match role {
        b'z' if deck => {
            // Actual shell wraps down into water, not a high foreground wall.
            k.block([0., 16., -7.8, -4.4, 0., 16.], DARK);
            k.block([0.1, 15.9, -4.4, 0.5, 0.1, 15.9], RED);
            k.block([0., 16., 0.5, 1.2, 0., 16.], RED_TRIM);
        }
        b'g' if deck => {
            k.block([0., 16., -0.3, 2.0, 6.8, 9.2], RED);
            k.block([0., 16., 5.8, 6.3, 7.6, 8.4], LIGHT);
            for x in [0.5, 5.4, 10.3, 15.0] {
                k.block([x, x + 0.42, 2.0, 5.8, 7.7, 8.3], LIGHT);
            }
        }
        b'k' => {
            k.block(
                [0., 16., 0., 22.5, 0.4, 2.5],
                if deck { STEEL } else { DARK },
            );
            k.block([0., 16., 22.5, 23.5, 0.2, 2.8], LIGHT);
            for y in [3., 11.0, 19.0] {
                k.block([0., 16., y, y + 0.5, 2.5, 2.8], STEEL);
            }
        }
        b'u' => {
            k.block([0., 16., 0., 5.1, 0.4, 15.6], STEEL);
            k.block([0., 16., 5.1, 5.65, 0.2, 15.8], LIGHT);
        }
        _ => {}
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let p = &plans()[first.plan];
    let models = groups(p);
    if models.is_empty() {
        return;
    }
    let own = |m: &TerrainMeshData, v: &Plot| {
        v.indices(g.width)
            .iter()
            .all(|&i| m.authored_cells[i] == Some("northstar/room-relief"))
    };
    for &group in models {
        let pp: Vec<_> = plots
            .iter()
            .filter(|v| inside(group, v) && v.role == group.role && own(mesh, v))
            .collect();
        if pp.len() != group.size[0] * group.size[1] {
            continue;
        }
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        model(&mut k, group.kind);
        finish_range(&mut k, start, tex);
    }
    // Continuous rows of real hull, rear stringer or low side cutaway.
    // Source groups never consume a neighboring vacant or warp position.
    for z in 0..p.height {
        let mut x = 0;
        while x < p.width {
            let role = p.role(x, z);
            let in_model = |x: usize| {
                models.iter().any(|m| {
                    (m.xy[0]..m.xy[0] + m.size[0]).contains(&x)
                        && (m.xy[1]..m.xy[1] + m.size[1]).contains(&z)
                })
            };
            if in_model(x) {
                x += 1;
                continue;
            }
            if !matches!(role, b'z' | b'g' | b'k' | b'u') {
                x += 1;
                continue;
            }
            let start_x = x;
            while x < p.width
                && p.role(x, z) == role
                && !in_model(x)
                && plots.iter().any(|v| v.x == x && v.z == z && own(mesh, v))
            {
                x += 1;
            }
            if start_x == x {
                x += 1;
                continue;
            }
            let pp: Vec<_> = plots
                .iter()
                .filter(|v| {
                    (start_x..x).contains(&v.x) && v.z == z && v.role == role && own(mesh, v)
                })
                .collect();
            let start = mesh.solid.positions.len();
            let tex = mesh.textured.positions.len();
            let mut k = kit(mesh, g, &pp);
            course(&mut k, role, p.style == "north-bell-deck");
            finish_range(&mut k, start, tex);
        }
    }
}
#[cfg(test)]
#[test]
fn north_bell_four_native_footprints_preserve_every_companionway_and_aisle() {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    for (name, expected, warp_cells, actors) in [
        (
            "MnDuluthOreDeck",
            348,
            &[
                (4, 13),
                (5, 13),
                (4, 12),
                (6, 6),
                (6, 7),
                (18, 6),
                (18, 7),
                (28, 6),
                (28, 7),
            ][..],
            &[(7, 9), (25, 9)][..],
        ),
        (
            "MnDuluthOreBridge",
            52,
            &[(4, 9), (5, 9), (4, 8)][..],
            &[(5, 4), (9, 3)][..],
        ),
        (
            "MnDuluthOreHold",
            144,
            &[(8, 11), (9, 11), (8, 10)][..],
            &[(2, 7), (17, 7)][..],
        ),
        (
            "MnDuluthOreMess",
            74,
            &[(6, 9), (7, 9), (6, 8)][..],
            &[(4, 3), (9, 5)][..],
        ),
    ] {
        let p = plans().iter().find(|p| p.map == name).unwrap();
        let (w, h) = (p.width * 2, p.height * 2);
        let g = GridGeometry {
            width: w,
            height: h,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut cover = vec![false; p.width * p.height];
        for &group in groups(p) {
            for z in group.xy[1]..group.xy[1] + group.size[1] {
                for x in group.xy[0]..group.xy[0] + group.size[0] {
                    assert_eq!(p.role(x, z), group.role);
                    assert!(
                        !cover[z * p.width + x],
                        "overlapping source apparatus {name}"
                    );
                    cover[z * p.width + x] = true;
                }
            }
        }
        let mut tiles = (0..w * h)
            .map(|i| {
                let (x, z) = (i % w, i / w);
                VisualTile {
                    column: x as u32,
                    row: z as u32,
                    source: VisualTileSource {
                        tileset_id: p.bank.as_str().into(),
                        metatile_id: p.cell(x / 2, z / 2).unwrap().0,
                        subtile_column: (x % 4) as u8,
                        subtile_row: (z % 4) as u8,
                        tile_index: 0,
                    },
                    texture: Default::default(),
                    animation_frames: None,
                    priority: false,
                }
            })
            .collect::<Vec<_>>();
        let f = VisualWorldFrame {
            map_id: name.into(),
            source_map_size_core_tiles: Some(UVec2::new(p.width as u32, p.height as u32)),
            grid_origin: IVec2::ZERO,
            boundary_warps: warp_cells.iter().map(|&(x, z)| IVec2::new(x, z)).collect(),
            ..Default::default()
        };
        let mut reserved = vec![false; w * h];
        let plots = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
        assert_eq!(plots.len(), expected, "{name}");
        for &(x, z) in warp_cells.iter().chain(actors.iter()) {
            assert!(
                !plots.iter().any(|v| v.x == x as usize && v.z == z as usize),
                "{name}: live warp/actor"
            );
        }
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; w * h],
            footing_heights: vec![0.; w * h],
            ..Default::default()
        };
        let mut claimed = vec![false; w * h];
        super::append(&mut mesh, &g, &plots, &mut claimed);
        assert_eq!(claimed.iter().filter(|&&c| c).count(), expected * 4);
        assert!(mesh.footing_heights.iter().all(|&y| y == 0.));
        assert!(mesh.solid.cutaway_ranges.len() >= groups(p).len());
        // Every vertex is contained in its existing blocked source cell;
        // negative depth is allowed only visually, never as an altered foot.
        for pos in &mesh.solid.positions {
            assert!(pos.iter().all(|v| v.is_finite()));
            let x = pos[0] / 16.;
            let z = pos[2] / 16.;
            let owner = plots.iter().any(|v| {
                x + 0.0001 >= v.x as f32
                    && x <= v.x as f32 + 1.0001
                    && z + 0.0001 >= v.z as f32
                    && z <= v.z as f32 + 1.0001
            });
            assert!(
                owner,
                "{name}: geometry escaped native blocked surface {pos:?}"
            );
        }
        // Reject a partial machine/deck group, not a half-projected object.
        let group = groups(p)[0];
        let i = group.xy[1] * 2 * w + group.xy[0] * 2;
        tiles[i].source.metatile_id ^= 1;
        let mut reserved = vec![false; w * h];
        let changed = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
        assert_eq!(changed.len(), expected - group.size[0] * group.size[1]);
        assert!(!changed.iter().any(|v| inside(group, v)));
    }
}
