//! North Bell's actual four deck plans, each registered in
//! timber_interiors/ore_ship.rs. A whole named apparatus owns its exact
//! blocked source footprint, never the adjoining gangway, ladder or aisle.
use super::*;
use super::super::{append_quad_colors, SurfaceMeshData};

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
// A true circular/elliptic marine bezel with a recessed glass disk.
// The normalized x radius compensates the wide authored group scale;
// all faces remain inside the original blocked front shell.
fn porthole(k: &mut Kit<'_>, x: f32, y: f32, rx: f32, ry: f32) {
    let paint = [0.12, 0.24, 0.30];
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 24.;
        let v = |r: f32, t: f32, z: f32| [x + rx * r * t.cos(), y + ry * r * t.sin(), z];
        k.face(
            [
                v(0.84, a, 15.67),
                v(1., a, 15.82),
                v(1., b, 15.82),
                v(0.84, b, 15.67),
            ],
            LIGHT,
        );
        k.face(
            [
                v(1., a, 15.64),
                v(1., b, 15.64),
                v(1., b, 15.82),
                v(1., a, 15.82),
            ],
            DARK,
        );
        k.face(
            [
                [x, y, 15.66],
                v(0.84, a, 15.66),
                v(0.84, b, 15.66),
                [x, y, 15.66],
            ],
            if i < 12 { GLASS } else { paint },
        );
    }
    // Small metal through-bolts at the four cardinal angles.
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        let x = x + rx * 0.93 * a.cos();
        let y = y + ry * 0.93 * a.sin();
        k.block(
            [x - 0.034, x + 0.034, y - 0.23, y + 0.23, 15.79, 15.89],
            DARK,
        );
    }
    k.face(
        [
            [x - rx * 0.48, y - ry * 0.22, 15.67],
            [x - rx * 0.23, y - ry * 0.22, 15.67],
            [x + rx * 0.31, y + ry * 0.54, 15.67],
            [x + rx * 0.06, y + ry * 0.54, 15.67],
        ],
        [0.51, 0.67, 0.67],
    );
}
fn lifebuoy(k: &mut Kit<'_>, x: f32, y: f32, rx: f32, ry: f32) {
    // Alternating cream/red canvas over a closed ring rather than a
    // pixel ornament painted on the cabin side. Six contact brackets
    // and a dark mounting ring make the attachment credible.
    for i in 0..32 {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 32.;
        let p = |r: f32, t: f32, z: f32| [x + rx * r * t.cos(), y + ry * r * t.sin(), z];
        let ink = if (i / 4) % 2 == 0 {
            [0.79, 0.17, 0.065]
        } else {
            CREAM
        };
        k.face(
            [
                p(0.60, a, 15.68),
                p(0.98, a, 15.84),
                p(0.98, b, 15.84),
                p(0.60, b, 15.68),
            ],
            ink,
        );
        k.face(
            [
                p(0.98, a, 15.68),
                p(0.98, b, 15.68),
                p(0.98, b, 15.84),
                p(0.98, a, 15.84),
            ],
            ink.map(|v| v * 0.65),
        );
    }
}
fn sill(k: &mut Kit<'_>, door: f32, width: f32, kind: u8) {
    let high = if kind == 3 { 32. } else { 25. };
    let (lo, hi) = (door - width * 0.5, door + width * 0.5);
    // The approved North Bell drawing has an ivory passenger cabin, blue
    // green cargo trunk and matching deckhouse. No generic red warehouses.
    let wall = match kind {
        2 => [0.76, 0.77, 0.67],
        3 => [0.43, 0.57, 0.54],
        _ => [0.16, 0.49, 0.42],
    };
    let roof = match kind {
        2 => RED_TRIM,
        3 => STEEL,
        _ => RED_TRIM,
    };
    k.block([0.1, 15.9, 0., 1.1, 0.1, 15.9], DARK);
    k.block([0.25, 15.75, 1.1, high - 2.5, 0.3, 1.3], wall);
    for x in [0.25, 15.0] {
        k.block([x, x + 0.75, 1.1, high - 2.5, 1.3, 15.6], wall);
        k.block([x, x + 0.76, 1.1, 3.2, 1.3, 15.61], RED);
        k.block([x, x + 0.76, high - 3.15, high - 2.5, 1.3, 15.61], LIGHT);
    }
    for (a, b) in [(0.95, lo), (hi, 15.0)] {
        k.block([a, b, 1.1, high - 2.5, 14.1, 15.4], wall);
        k.block([a, b, 1.1, 3.35, 15.4, 15.56], RED);
        k.block([a, b, 3.35, 3.75, 15.4, 15.57], RED_TRIM);
        k.block([a, b, high - 4., high - 3.35, 15.4, 15.58], LIGHT);
        // Marine vertical panel joints, not obvious chunky boxes.
        for i in 1..4 {
            let x = a + (b - a) * i as f32 / 4.;
            k.block(
                [x - 0.026, x + 0.026, 3.75, high - 4., 15.4, 15.43],
                wall.map(|v| v * 0.72),
            );
        }
        if kind == 2 {
            let count = if b <= lo { 2 } else { 1 };
            for i in 0..count {
                let x = a + (b - a) * (i as f32 + 0.5) / count as f32;
                porthole(k, x, high * 0.67, 0.55, 3.6);
            }
            if b <= lo {
                // Native galley label: compact dark plate and fork/knife.
                let x = b - 0.8;
                k.block([x - 0.36, x + 0.36, 5.7, 12.75, 15.44, 15.61], DARK);
                k.block([x - 0.21, x - 0.16, 6.6, 11.4, 15.62, 15.75], CREAM);
                for t in [-0.28, -0.19, -0.10] {
                    k.block([x + t, x + t + 0.035, 10.8, 12., 15.63, 15.74], CREAM);
                }
                k.block([x + 0.09, x + 0.20, 6.6, 11.6, 15.62, 15.74], CREAM);
            } else {
                lifebuoy(k, (a + b) / 2., high * 0.30, 0.56, 3.3);
            }
        } else if kind == 4 {
            // Actual green cargo trunk uses a narrow ventilated intake.
            let x = (a + b) * 0.5;
            if b - a > 2. {
                k.block([x - 0.67, x + 0.67, 5.5, high - 5., 15.4, 15.61], DARK);
                for y in 0..7 {
                    let h = 6.1 + y as f32 * 1.65;
                    k.block([x - 0.54, x + 0.54, h, h + 0.38, 15.58, 15.78], LIGHT);
                }
            }
        } else if b - a > 2.2 {
            // Wider forward pilothouse retains square navigation windows,
            // with gasket and smaller clear reflected panes.
            for i in 0..2 {
                let x = a + 0.3 + (b - a - 0.6) * i as f32 / 2.;
                let e = x + (b - a - 0.6) / 2. - 0.12;
                k.block([x, e, high * 0.48, high * 0.78, 15.4, 15.61], DARK);
                k.block(
                    [x + 0.08, e - 0.08, high * 0.50, high * 0.76, 15.61, 15.68],
                    GLASS,
                );
                k.face(
                    [
                        [x + 0.11, high * 0.52, 15.69],
                        [x + 0.19, high * 0.52, 15.69],
                        [e - 0.18, high * 0.73, 15.69],
                        [e - 0.26, high * 0.73, 15.69],
                    ],
                    [0.46, 0.64, 0.65],
                );
            }
        }
    }
    // The actual companionway lands outside this group. Preserve precisely
    // the former clear doorway interval; model its visible weather jambs,
    // threshold and matching hood, without spanning the opening below16.2.
    for x in [lo - 0.25, hi] {
        k.block([x, x + 0.25, 1.1, 16.5, 14., 15.85], LIGHT);
        k.block([x + 0.06, x + 0.18, 1.4, 15.8, 15.6, 15.89], BRASS);
    }
    k.block([lo - 0.25, hi + 0.25, 16.2, high - 2.5, 14.1, 15.6], wall);
    k.block([lo - 0.45, hi + 0.45, 16.2, 17., 14., 15.85], CREAM);
    k.block([lo - 0.45, hi + 0.45, 17., 17.38, 13.6, 15.95], RED_TRIM);
    // Radiused steel roof lips and raised standing seams, no thin front
    // ornament hanging into the walkable gangway.
    k.block([0., 16., high - 2.5, high - 1.4, 0., 16.], DARK);
    k.block([0.25, 15.75, high - 1.4, high, 0.25, 15.75], roof);
    k.block([0.6, 15.4, high, high + 0.5, 0.7, 15.3], roof);
    for z in [3., 7.8, 12.5] {
        k.block([0.75, 15.25, high + 0.5, high + 0.64, z, z + 0.12], DARK);
    }
    // Metal corner gutters and weather-worn ventilator assembly. These
    // volumes rise only on the solid cabin roof, never on a deck walkway.
    for x in [0.52, 15.23] {
        k.block([x, x + 0.24, high - 1.35, high + 0.28, 0.6, 15.4], LIGHT);
    }
    for x in [2.75, 13.15] {
        k.ring(
            [x, 4.6],
            &[
                (0.31, high + 0.5, STEEL),
                (0.30, high + 2.2, LIGHT),
                (0.42, high + 2.46, DARK),
                (0.22, high + 2.46, RUBBER),
                (0., high + 2.21, DARK),
            ],
        );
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
    // A real Great Lakes ore hatch, with its heavy gasket coaming,
    // stiffened cover, lock dogs and the actual 01 / 02 stencil.
    k.block([0.25, 15.75, 0., 1.8, 0.3, 15.7], DARK);
    k.block([0.6, 15.4, 1.8, 3.8, 0.7, 15.3], RED);
    k.block([0.8, 15.2, 3.8, 4.3, 0.9, 15.1], RED_TRIM);
    for x in [1.1, 14.25] {
        k.block([x, x + 0.65, 1.2, 4.9, 0.6, 15.4], LIGHT);
    }
    for z in [1.0, 14.6] {
        k.block([1.1, 14.9, 4.3, 4.91, z, z + 0.34], STEEL);
    }
    for i in 0..7 {
        let x = 1.9 + i as f32 * 2.;
        // Long pressed-steel rib, bevel faces read in ordinary light.
        k.face(
            [
                [x - 0.14, 4.3, 1.35],
                [x - 0.14, 4.3, 14.6],
                [x - 0.04, 4.67, 14.6],
                [x - 0.04, 4.67, 1.35],
            ],
            RED,
        );
        k.block([x - 0.04, x + 0.11, 4.3, 4.67, 1.35, 14.6], RED_TRIM);
        k.face(
            [
                [x + 0.11, 4.67, 1.35],
                [x + 0.11, 4.67, 14.6],
                [x + 0.22, 4.3, 14.6],
                [x + 0.22, 4.3, 1.35],
            ],
            RED,
        );
    }
    for x in [2.5, 5.15, 10.85, 13.5] {
        for z in [0.67, 14.60] {
            k.block([x - 0.24, x + 0.24, 3.0, 4.6, z, z + 0.60], BRASS);
            k.block([x - 0.12, x + 0.12, 4.6, 4.91, z + 0.10, z + 0.5], DARK);
        }
    }
    // Welded square number plate, native physical marking, not a
    // stretched pixel image. Hatch x10 is 01; x20 is 02 in the approved drawing.
    // A welded backing lip bridges the high cover ribs. Actual brass
    // corners, bevel cap and raised ivory registration numbers sit above it.
    k.block([6.18,9.82,4.66,4.98,6.30,10.15],RED);
    k.block([6.38,9.62,4.98,5.13,6.5,9.95],BRASS);
    k.block([6.52,9.48,5.13,5.26,6.64,9.81],DARK);
    for x in [6.47,9.42] {
        for z in [6.56,9.78] {
            k.block([x,x+0.11,5.13,5.33,z,z+0.1],LIGHT);
        }
    }
    let line = |k: &mut Kit<'_>, x: f32, z: f32, w: f32, h: f32| {
        k.block([x, x + w, 5.26, 5.39, z, z + h], CREAM)
    };
    line(k, 6.82, 6.96, 0.17, 2.44);
    line(k, 7.67, 6.96, 0.17, 2.44);
    line(k, 6.82, 6.96, 1.02, 0.26);
    line(k, 6.82, 9.14, 1.02, 0.26);
    if k.plot.x == 10 {
        line(k, 8.62, 6.97, 0.17, 2.43);
        line(k, 8.28, 7.08, 0.41, 0.26);
        line(k, 8.27, 9.14, 0.87, 0.26);
    } else {
        line(k, 8.23, 6.96, 1.02, 0.26);
        line(k, 9.08, 7.12, 0.17, 1.17);
        line(k, 8.23, 8.05, 1.02, 0.26);
        line(k, 8.23, 8.22, 0.17, 1.17);
        line(k, 8.23, 9.14, 1.02, 0.26);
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
    let hi = if portholes {27.} else {32.};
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
            k.block([x + 0.12, e - 0.12, lo + 0.8, hi - 1.1, 2.0, 2.15], [0.15,0.39,0.57]);
            k.block(
                [x + 0.12, e - 0.12, lo + 0.8, lo + 5.0, 2.15, 2.23],
                [0.31, 0.46, 0.53],
            );
            k.block([x + 0.02, x + 0.12, lo, hi, 2.0, 2.65], LIGHT);
            // Native wheelhouse windows show the actual lift bridge and
            // Lake Superior horizon. Layer the distant view within the
            // glazing rather than blank flat teal or enlarged LCD pixels.
            k.block([x+0.12,e-0.12,17.8,hi-1.1,2.15,2.20],[0.63,0.85,0.84]);
            let ridge=[(x+0.12,17.7),(x+0.55,18.2),(x+1.12,17.9),(x+1.8,18.5),(e-0.12,18.1)];
            for a in ridge.windows(2) {
                let (p,h)=a[0];let (q,j)=a[1];
                k.face([[p,15.8,2.24],[q,15.8,2.24],[q,j,2.24],[p,h,2.24]],[0.16,0.40,0.57]);
            }
            for j in 0..5 {
                let xx=x+0.25+((j*17+i*11)%13) as f32*0.13;
                let y=9.8+j as f32*1.23;
                k.block([xx,(xx+0.22).min(e-0.16),y,y+0.075,2.24,2.26],[0.55,0.79,0.88]);
            }
            if i==2||i==3 {
                let left=5.65;let right=10.35;
                let ca=x.max(left);let cb=e.min(right);
                if ca<cb {
                    k.block([ca,cb,16.1,16.58,2.27,2.42],DARK);
                    k.block([ca,cb,21.7,22.1,2.27,2.42],DARK);
                    for n in 0..4{
                        let a=ca+(cb-ca)*n as f32/4.;
                        let b=ca+(cb-ca)*(n+1) as f32/4.;
                        k.face([[a,16.6,2.44],[a+0.035,16.6,2.44],[b,21.7,2.44],[b-0.035,21.7,2.44]],DARK);
                        k.face([[a,21.7,2.44],[a+0.035,21.7,2.44],[b,16.6,2.44],[b-0.035,16.6,2.44]],DARK);
                    }
                    let tower=if i==2{left}else{right-0.12};
                    k.block([tower,tower+0.12,15.2,24.2,2.27,2.48],DARK);
                }
            }
            k.face([[x+0.33,hi-1.7,2.49],[x+0.43,hi-1.7,2.49],
                [e-0.55,lo+3.,2.49],[e-0.65,lo+3.,2.49]],[0.52,0.72,0.73]);
        }
    }
    k.block([0., 16., hi - 0.6, hi + 0.7, 0.3, 3.0], LIGHT);
    if !portholes {
        // A raised bridge canopy header and teak lower sill are present
        // in the six-pane native wheelhouse. No roof over native walk tiles.
        k.block([0.,16.,hi+0.7,hi+3.0,0.25,3.3],OAK);
        k.block([0.,16.,hi+2.8,hi+3.25,0.2,3.6],BRASS);
        k.block([0.,16.,lo-1.3,lo-0.4,0.35,3.5],OAK);
        for i in 0..12{
            let x=0.65+i as f32*1.34;
            k.block([x,x+0.08,lo-0.95,lo-0.65,3.5,3.6],BRASS);
        }
    }
    k.block([0., 16., lo - 0.4, lo + 0.35, 0.3, 3.5], BRASS);
}
// Native chart: blue Superior shoreline, dark dotted northeast bearing,
// small cross bearings and ruled legend. Model only this paper face within
// the exact chart-table rectangle; no invented signage or raised floor.
fn bridge_chart(k:&mut Kit<'_>, h:f32) {
    let y=h+0.79;
    let deep=[0.095,0.28,0.49];
    let shoal=[0.24,0.54,0.65];
    let ink=[0.105,0.115,0.105];
    let marks=[(2.6,8.5),(3.8,6.3),(4.6,7.1),(5.25,5.6),
        (6.6,7.7),(7.1,5.0),(8.5,4.3),(8.9,2.1)];
    // Connected, nonoverlapping quads avoid a concave fan and retain the
    // same recognizable jagged original coastline at camera distance.
    for pair in marks.windows(2) {
        let [(z0,x0),(z1,x1)]=[pair[0],pair[1]];
        let corner=if x1<=2.1 {[x0,y,z0]}else{[x1,y,z1]};
        k.face([[2.1,y,z0],[2.1,y,z1],corner,[x0,y,z0]],deep);
        let p0=x0+0.20;let p1=x1+0.20;
        k.face([[x0,y,z0],[x1,y,z1],[p1,y,z1],[p0,y,z0]],shoal);
    }
    // Sounding stripes across the water and the source paper frame.
    for i in 0..4 {
        let z=3.25+i as f32*1.12;
        k.block([2.35,3.75,y,y+0.025,z,z+0.12],[0.51,0.76,0.80]);
    }
    let line_y=y+0.018;
    for (a,b,z) in [(1.55,14.45,2.24),(1.55,14.45,12.24)] {
        k.block([a,b,line_y,line_y+0.018,z,z+0.09],BRASS);
    }
    for x in [1.55,14.36] {
        k.block([x,x+0.09,line_y,line_y+0.018,2.24,12.33],BRASS);
    }
    // Eight separate dark charted bearing dots. Their diagonal path and
    // terminal arrow remain readable, rather than a single pale scratch.
    for i in 0..8 {
        let x=5.9+i as f32*0.74;
        let z=9.6-i as f32*0.66;
        k.block([x-0.19,x+0.19,y,y+0.05,z-0.19,z+0.19],ink);
    }
    let tip=[11.95,y+0.035,4.12];
    let left=[10.84,y+0.035,4.43];
    let heel=[11.30,y+0.035,4.76];
    let right=[11.64,y+0.035,5.17];
    k.face([tip,left,heel,tip],ink);
    k.face([tip,heel,right,tip],ink);
    for (x,z) in [(11.6,3.40),(12.80,3.40)] {
        k.block([x-0.48,x+0.48,y,y+0.035,z-0.10,z+0.10],ink);
        k.block([x-0.10,x+0.10,y,y+0.035,z-0.48,z+0.48],ink);
    }
    for i in 0..3 {
        let z=10.25+i as f32*0.36;
        k.block([5.8,12.8-i as f32*0.75,y,y+0.035,z,z+0.14],BRASS);
    }
}
fn desk(k: &mut Kit<'_>, kind: u8) {
    let h = if kind == 8 { 11.5 } else { 9. };
    k.block([0.5, 15.5, 0., 1.0, 0.6, 15.4], DARK);
    for x in [0.7, 14.0] {
        k.block([x, x + 1.3, 1., h - 1., 0.7, 15.3], OAK);
    }
    k.block([0.7, 15.3, h - 1., h, 0.6, 15.4], OAK);
    // Dark teak edged instrument cabinets, not open pale office desks.
    let teak=[0.26,0.13,0.070];
    k.block([0.4,15.6,h,h+0.5,0.4,15.6],teak);
    k.block([0.55,15.45,h+0.01,h+0.21,15.48,15.67],BRASS);
    k.block([1.0,15.0,h+0.5,h+0.55,1.0,15.0],OAK);
    k.block([0.9,15.1,1.0,h-0.9,13.0,14.4],teak);
    for (a,b) in [(1.4,7.65),(8.35,14.6)]{
        k.block([a,b,1.6,h-1.25,14.4,14.67],DARK);
        k.block([a+0.18,b-0.18,1.9,h-1.55,14.67,14.87],OAK);
        k.block([a+0.45,b-0.45,2.3,h-1.95,14.87,15.03],teak);
        let x=(a+b)*0.5;
        k.block([x-0.9,x+0.9,h-3.2,h-2.7,15.03,15.24],BRASS);
        k.block([x-0.6,x+0.6,h-3.08,h-2.82,15.24,15.35],CREAM);
    }
    if kind == 8 {
        // Joined helm and radar cabinet: actual wheel at x4/5 and radar x6/7.
        k.block([0.9, 7.3, 1., h - 1., 1., 8.4], OAK);
        k.block([8.0, 15.3, 1., h - 1., 1., 15.3], STEEL);
        // Sloped marine instrument case: just the authentic right half
        // of the helm console, with a bevel facing the player and
        // exposed panel rather than an upright anonymous blue box.
        let panel_bottom=h+0.55;
        let panel_top=h+11.35;
        let panel_z=|y:f32|14.75-(y-panel_bottom)*5.6/(panel_top-panel_bottom);
        k.block([8.0,15.1,panel_bottom,panel_top,1.4,9.15],DARK);
        for x in [8.0,15.1] {
            let mut side=[[x,panel_bottom,9.15],[x,panel_bottom,14.75],[x,panel_top,9.15],[x,panel_top,9.15]]; if x>8.0{side.swap(0,1);} k.face(side,STEEL);
        }
        let pane=|x:f32,y:f32,d:f32|[x,y,panel_z(y)+d];
        k.face([pane(8.0,panel_bottom,0.),pane(15.1,panel_bottom,0.),pane(15.1,panel_top,0.),pane(8.0,panel_top,0.)],STEEL);
        k.face([pane(8.22,panel_bottom+0.25,0.03),pane(14.88,panel_bottom+0.25,0.03),pane(14.88,panel_top-0.25,0.03),pane(8.22,panel_top-0.25,0.03)],DARK);
        k.face([pane(8.35,panel_bottom+0.42,0.05),pane(14.75,panel_bottom+0.42,0.05),pane(14.75,panel_top-0.42,0.05),pane(8.35,panel_top-0.42,0.05)],STEEL);
        // True wheel with a closed circular section, cast bronze hub and
        // solid hardwood spokes/handles. Its lower rim is above the desk.
        // Width compensates the four-plot group scale to remain circular.
        let cy=h+13.0;
        let radius=9.6;
        // Compute dimensions separately from k so the immutable closure does
        // not borrow its mesh while the joined geometry is being appended.
        let sx=k.scale[0];let sy=k.scale[1];let sz=k.scale[2];
        let pt=|i:usize,j:usize|{
            let a=i as f32*std::f32::consts::TAU/40.;
            let b=j as f32*std::f32::consts::TAU/8.;
            let r=radius+0.82*b.cos();
            [4.2+r*sy/sx*a.cos(),cy+r*a.sin(),12.35+0.82*b.sin()*sy/sz]
        };
        k.block([3.54,4.86,h+0.5,cy+1.12,9.1,11.38],STEEL);
        k.block([3.56,4.84,h+0.7,cy-1.05,11.38,11.65],OAK);
        for i in 0..40 {
            for j in 0..8 {
                k.face([pt(i,j),pt(i+1,j),pt(i+1,j+1),pt(i,j+1)],
                    if j==1||j==2 {BRASS} else if j==3||j==4 {[0.48,0.23,0.085]} else {OAK});
            }
        }
        for i in 0..8 {
            let a=std::f32::consts::TAU*i as f32/8.;
            let q=|r:f32|[4.2+r*sy/sx*a.cos(),cy+r*a.sin(),12.35];
            let start=Vec3::from_array(k.point(q(1.25)));
            let end=Vec3::from_array(k.point(q(radius)));
            super::super::modeled_dungeons::cave_hatch::beam(&mut k.mesh.solid,start,end,0.92*sy,0.9*sy,[0.49,0.25,0.087,1.]);
            let a=Vec3::from_array(k.point(q(radius+0.35)));
            let b=Vec3::from_array(k.point(q(radius+2.1)));
            super::super::modeled_dungeons::cave_hatch::beam(&mut k.mesh.solid,a,b,1.03*sy,1.05*sy,[0.43,0.20,0.066,1.]);
        }
        for i in 0..24 {
            let angle=|j:usize|j as f32*std::f32::consts::TAU/24.;
            let center=[4.2,cy,13.15];
            let v=|j,r,z|[4.2+r*sy/sx*angle(j).cos(),cy+r*angle(j).sin(),z];
            k.face([v(i,1.75,11.65),v(i+1,1.75,11.65),v(i+1,1.75,13.15),v(i,1.75,13.15)],OAK);
            k.face([center,v(i,1.75,13.15),v(i+1,1.75,13.15),center],BRASS);
        }
        // Larger slanted PPI and bearing grid. The display is built
        // onto the actual housing plane, with raised gasket and bezel.
        let x=10.45;let y=h+6.0;
        let r=4.45;
        for i in 0..40 {
            let angle=|j:usize|j as f32*std::f32::consts::TAU/40.;
            let p=|v:f32,j:usize,d:f32|pane(x+r*sy/sx*v*angle(j).cos(),y+r*v*angle(j).sin(),d);
            k.face([p(0.88,i,0.07),p(1.04,i,0.07),p(1.04,i+1,0.07),p(0.88,i+1,0.07)],DARK);
            k.face([p(0.85,i,0.15),p(1.,i,0.15),p(1.,i+1,0.15),p(0.85,i+1,0.15)],BRASS);
            k.face([pane(x,y,0.12),p(0.85,i,0.12),p(0.85,i+1,0.12),pane(x,y,0.12)],[0.025,0.16,0.10]);
            for ring in [0.30,0.57,0.77] {
                k.face([p(ring-0.014,i,0.16),p(ring+0.014,i,0.16),p(ring+0.014,i+1,0.16),p(ring-0.014,i+1,0.16)],[0.18,0.45,0.28]);
            }
            if i%5==0 {
                k.face([p(0.72,i,0.18),p(0.82,i,0.18),p(0.82,i+1,0.18),p(0.72,i+1,0.18)],STEEL);
            }
        }
        for d in [0.,std::f32::consts::FRAC_PI_2] {
            let a=|v:f32,w:f32|pane(x+(r*v*d.cos()-w*d.sin())*sy/sx,y+r*v*d.sin()+w*d.cos(),0.19);
            k.face([a(-0.80,-0.06),a(0.80,-0.06),a(0.80,0.06),a(-0.80,0.06)],[0.18,0.45,0.28]);
        }
        k.face([pane(x,y,0.19),pane(x+0.035,y-0.12,0.19),pane(x+0.80,y+2.9,0.19),pane(x+0.73,y+2.95,0.19)],[0.55,0.88,0.44]);
        for (a,b) in [(-0.40,1.7),(0.4,-1.25),(0.63,0.85)] {
            k.face([pane(x+a-0.035,y+b-0.10,0.2),pane(x+a+0.035,y+b-0.10,0.2),pane(x+a+0.035,y+b+0.10,0.2),pane(x+a-0.035,y+b+0.10,0.2)],[0.56,0.83,0.45]);
        }
        // Original ivory dial on the same right-hand slanted console.
        let c=[13.5,h+7.6];let dial_r=2.85;
        let dial=|i:usize,r:f32,d:f32|{
            let a=i as f32*std::f32::consts::TAU/32.;
            pane(c[0]+dial_r*sy/sx*r*a.cos(),c[1]+dial_r*r*a.sin(),d)
        };
        for i in 0..32{
            k.face([dial(i,0.86,0.16),dial(i,1.,0.16),dial(i+1,1.,0.16),dial(i+1,0.86,0.16)],BRASS);
            k.face([pane(c[0],c[1],0.12),dial(i,0.86,0.12),dial(i+1,0.86,0.12),pane(c[0],c[1],0.12)],CREAM);
            if i%4==0{k.face([dial(i,0.65,0.18),dial(i,0.82,0.18),dial(i+1,0.82,0.18),dial(i+1,0.65,0.18)],DARK);}
        }
        k.face([pane(c[0]-0.033,c[1],0.19),pane(c[0]+0.033,c[1],0.19),dial(5,0.65,0.19),dial(5,0.60,0.19)],RED);
        for x in [12.8,13.9]{
            // Raised knob bodies follow the face rather than floating.
            let y=h+2.35;let z=panel_z(y);
            k.block([x-0.27,x+0.27,y-0.65,y+0.65,z-0.06,z+0.32],DARK);
            k.block([x-0.30,x+0.30,y-0.54,y+0.54,z+0.26,z+0.47],BRASS);
        }    } else if kind == 9 {
        // Original paper chart resting on the chart table, not a full-table
        // enlarged tile; the map's texture appears only in the chart itself.
        k.block([1.2, 14.8, h + 0.55, h + 0.75, 2., 12.5], CREAM);
        // An original, fine physical chart preserves the native blue
        // coastline and dotted navigation route without magnifying pixels.
        bridge_chart(k,h);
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
        // Left radio unit: low slanted communications rack, vented
        // speaker grille and individual volume/tuning controls. A
        // physical instrument surface replaces the flat grey box.
        let y0=h+0.55;let y1=h+7.55;
        let fz=|y:f32|12.9-(y-y0)*5.0/(y1-y0);
        let face=|x:f32,y:f32,d:f32|[x,y,fz(y)+d];
        k.block([1.8,14.2,y0,y1,2.,7.9],STEEL);
        for x in [1.8,14.2]{
            let mut side=[[x,y0,7.9],[x,y0,12.9],[x,y1,7.9],[x,y1,7.9]]; if x>1.8{side.swap(0,1);} k.face(side,STEEL);
        }
        k.face([face(1.8,y0,0.),face(14.2,y0,0.),face(14.2,y1,0.),face(1.8,y1,0.)],DARK);
        k.face([face(2.15,y0+0.22,0.03),face(13.85,y0+0.22,0.03),face(13.85,y1-0.25,0.03),face(2.15,y1-0.25,0.03)],STEEL);
        k.face([face(2.80,h+3.0,0.07),face(8.8,h+3.0,0.07),face(8.8,h+6.6,0.07),face(2.8,h+6.6,0.07)],DARK);
        k.face([face(3.0,h+3.22,0.09),face(8.6,h+3.22,0.09),face(8.6,h+6.38,0.09),face(3.0,h+6.38,0.09)],GLASS);
        for i in 0..9 {
            let x=3.15+i as f32*0.56;
            let y=h+3.48+(i%3) as f32*0.24;
            k.face([face(x,y,0.11),face(x+0.13,y,0.11),face(x+0.13,h+5.75,0.11),face(x,h+5.75,0.11)],CREAM);
            k.face([face(x,h+3.65,0.12),face(x+0.32,h+3.65,0.12),face(x+0.32,h+3.80,0.12),face(x,h+3.80,0.12)],BRASS);
        }
        k.face([face(3.1,h+4.65,0.13),face(8.4,h+4.65,0.13),face(8.4,h+4.82,0.13),face(3.1,h+4.82,0.13)],RED_TRIM);
        for i in 0..6{
            let y=h+3.25+i as f32*0.51;
            k.face([face(9.45,y,0.07),face(13.18,y,0.07),face(13.18,y+0.22,0.07),face(9.45,y+0.22,0.07)],DARK);
        }
        for x in [4.,7.,10.5,12.4]{
            let y=h+1.55;let z=fz(y);
            k.block([x-0.41,x+0.41,y-0.36,y+0.39,z-0.12,z+0.26],DARK);
            k.block([x-0.30,x+0.30,y-0.28,y+0.28,z+0.20,z+0.46],BRASS);
            k.block([x-0.07,x+0.07,y,y+0.3,z+0.46,z+0.53],CREAM);
        }
        // Original short antenna on rear housing.
        k.block([12.6,13.0,y1,y1+3.35,3.,3.5],LIGHT);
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
        2 => sill(k, 9., 2.0, 2),
        3 => sill(k, 6.67, 2.67, 3),
        4 => sill(k, 10., 4., 4),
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
            // The old complete-width painted red slab read as a floating
            // dock. Retain the authentic blocked edge as a low steel flange;
            // the source-guarded exterior shell contributes the real hull,
            // narrow red bulwark and stanchions at its actual outer boundary.
            // The inset backing also keeps a coherent fallback under a
            // changed or partially clipped native source.
            k.block([0.1, 15.9, -7.8, -0.05, 0.1, 15.9], DARK);
            k.block([0., 16., 0.04, 0.12, 0., 16.], STEEL);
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
            if plans()[k.plot.plan].map=="MnDuluthOreBridge" {
                let left=k.plot.x==0;
                let (a,b)=if left {(0.15,4.5)} else {(11.5,15.85)};
                let (inner0,inner1)=if left {(4.5,4.7)}else{(11.3,11.5)};
                k.block([a,b,0.,1.15,0.1,15.9],DARK);
                k.block([a,b,1.15,6.7,0.2,15.8],OAK);
                k.block([a,b,6.7,7.3,0.15,15.85],BRASS);
                k.block([inner0,inner1,1.65,6.25,1.15,14.85],RED_TRIM);
                for z in [1.7,14.3] {k.block([inner0,inner1,2.3,2.75,z-0.25,z+0.25],BRASS);}
                let at=k.plot.z;
                if (left&&at==4)||(!left&&at==3) {
                    let xx=if left {inner1+0.56}else{inner0-0.56};
                    let r=if left {4.2}else{3.05};
                    let cy=if left{5.65}else{5.0};
                    // Curved physical safety ring, red and ivory segments
                    // from the 2D left lifebuoy, instead of the tiny flat disc.
                    let p=|i:usize,j:usize|{
                        let a=i as f32*std::f32::consts::TAU/40.;
                        let b=j as f32*std::f32::consts::TAU/8.;
                        let tube=if left{0.78}else{0.53};
                        let rr=r+tube*b.cos();
                        [xx+tube*b.sin(),cy+rr*a.sin(),8.+rr*a.cos()]
                    };
                    for i in 0..40{
                        for j in 0..8{
                            let mut face=[p(i,j),p(i+1,j),p(i+1,j+1),p(i,j+1)];
                            if left{face.reverse();}
                            k.face(face,if left{if i/5%2==0{RED_TRIM}else{CREAM}}else{LIGHT});
                        }
                    }
                    let (a,b)=if left{(inner1,xx)}else{(xx,inner0)};
                    k.block([a,b,cy-0.17,cy+0.17,7.7,8.3],DARK);
                }
            } else {
                k.block([0.,16.,0.,5.1,0.4,15.6],STEEL);
                k.block([0.,16.,5.1,5.65,0.2,15.8],LIGHT);
            }
        }
        _ => {}
    }
}
// The weather deck is native steel plating, not forty adjacent copies of
// the old 16px pixel stamp. Only complete known walkable source quarters may
// exchange their visual top. The authoritative footing and all routes/warps
// remain untouched, including the three real companionway landings.
fn native_deck_glyph(block:u16,x:usize,z:usize)->Option<u16> {
    if x>=4||z>=4 {return None;}
    Some(match block {
        0x0f=>1,
        0x25=>[76,77,1,1,92,93,1,1,1,1,1,1,1,1,1,1][z*4+x],
        0x0b=>[1,1,1,1,1,1,1,1,4,4,4,4,20,20,20,20][z*4+x],
        _=>return None,
    })
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum DeckPart { Plate, Ladder, Gangplank, Exit }
fn deck_part(block:u16,x:usize,z:usize)->Option<DeckPart> {
    match (block,x,z) {
        (0x0b,4|5,12)=>Some(DeckPart::Gangplank),
        (0x0b,4|5,13)=>Some(DeckPart::Exit),
        (0x25,6|18|28,6)=>Some(DeckPart::Ladder),
        (0x25|0x0f,_,_)=>Some(DeckPart::Plate),
        _=>None,
    }
}
fn deck_geometry(out:&mut SurfaceMeshData,part:DeckPart,x:usize,z:usize,base:[f32;2],scale:[f32;3]) {
    let [ox,oz]=base;
    let [sx,sy,sz]=scale;
    let mut b=|[a,d,l,h,n,s]:[f32;6],c:Paint|{
        architecture_box(out,[ox+a*sx,ox+d*sx,l*sy,h*sy,oz+n*sz,oz+s*sz],c);
    };
    const PLATE:Paint=[0.28,0.39,0.43];
    const JOINT:Paint=[0.11,0.20,0.23];
    const WELD:Paint=[0.37,0.48,0.50];
    const TREAD:Paint=[0.30,0.35,0.34];
    if matches!(part,DeckPart::Gangplank|DeckPart::Exit) {
        // Physical wood planks on a recessed marine-steel gangway chassis.
        // The shoulder rail only occupies the authored outside ends x4/x5;
        // the entire central walking/warp strip still has its old datum.
        b([0.,16.,-1.15,0.,0.,16.],STEEL);
        b([0.35,15.65,-0.13,0.015,0.25,15.75],OAK);
        for i in 0..5 {
            let n=i as f32*3.15+0.15;
            b([0.50,15.50,0.015,0.045,n,n+2.92],
                if (i+z)%3==0 {[0.48,0.29,0.15]}else{[0.39,0.24,0.12]});
            b([0.50,15.50,-0.03,0.03,n+2.92,n+3.04],DARK);
        }
        let edge=if x==4 {0.35}else{14.95};
        let inner=if x==4 {0.95}else{14.35};
        b([edge,edge+0.52,if part==DeckPart::Exit {-4.5}else{-1.8},0.24,0.,16.],DARK);
        b([edge,edge+0.58,0.24,0.55,0.,16.],BRASS);
        for row in [1.0,14.8] {
            b([edge+0.05,edge+0.46,0.55,5.45,row,row+0.38],LIGHT);
            b([inner,inner+0.4,0.05,0.35,row-0.18,row+0.59],DARK);
        }
        b([edge+0.03,edge+0.5,5.36,5.68,0.,16.],CREAM);
        b([edge+0.09,edge+0.43,2.90,3.13,0.,16.],LIGHT);
        if part==DeckPart::Exit {
            // Contrasting safety nosing on the actual yellow downward warp
            // cue: short flush treads, never a raised invisible obstacle.
            for n in [3.0,8.0,13.0] {
                b([1.,15.,0.045,0.11,n,n+0.48],BRASS);
                b([1.6,14.4,0.11,0.15,n+0.08,n+0.37],CREAM);
            }
        }
        return;
    }
    b([0.,16.,-0.19,0.,0.,16.],PLATE);
    // Alternating wide steel skin courses with sparse real weld beads,
    // not per-cell solid checker islands. Joints meet at the same datum.
    if z%2==0 {b([0.,16.,0.,0.025,0.04,0.16],JOINT);b([0.,16.,0.025,0.04,0.18,0.26],WELD);}
    let weld=(x+z.div_euclid(2)*2)%4==0;
    if weld {b([0.06,0.17,0.,0.025,0.,16.],JOINT);b([0.19,0.29,0.025,0.04,0.,16.],WELD);}
    if weld && z%2==0 {
        for [rx,rz] in [[0.75,0.75],[0.75,15.2]] {
            b([rx-0.14,rx+0.14,0.035,0.11,rz-0.14,rz+0.14],STEEL);
        }
    }
    for i in 0..3 {
        let n=2.2+i as f32*5.0;
        b([1.05,14.95,0.,0.009,n,n+0.025],WELD);
    }
    if part==DeckPart::Ladder {
        // Native cabin steps occupy this one real stair quarter only.
        // The lowest tread and the landing meet the authoritative deck plane.
        b([1.1,14.9,-0.13,0.045,0.4,15.6],DARK);
        for i in 0..5 {
            let n=i as f32*2.8+0.7;
            b([1.7,14.3,0.045,0.115,n,n+2.42],TREAD);
            b([1.7,14.3,0.115,0.17,n+2.35,n+2.62],LIGHT);
        }
        for a in [0.55,14.6] {
            b([a,a+0.65,0.,4.15,1.1,1.55],LIGHT);
            b([a,a+0.65,0.,4.15,14.2,14.65],LIGHT);
            b([a,a+0.65,4.02,4.31,0.8,15.0],CREAM);
        }
        return;
    }
    // Exact weather-deck promenade stencil positions from ore_ship::DECK
    // rows 8/9. Fine cream paint stays flush; every directional arrow is a
    // vector wedge rather than a magnified jagged LCD symbol.
    if z==8 || z==9 {
        let (n,s)=if z==8 {(0.8,1.2)}else{(14.8,15.2)};
        b([2.,14.,0.02,0.055,n,s],CREAM);
    }
    let arrow=z==9 && matches!(x,11|12|14|20|21|23|24);
    if arrow {b([5.2,12.7,0.025,0.06,7.55,8.45],CREAM);}
    if z==11 && matches!(x,11|12|21|22) {
        // Flush deck access/drain strips, actual marked positions only.
        b([2.4,13.6,0.015,0.08,4.45,11.55],JOINT);
        for i in 0..4 {
            let n=5.0+i as f32*1.7;
            b([3.0,13.0,0.08,0.12,n,n+0.27],LIGHT);
        }
    }
    drop(b);
    if arrow {
        let vertices=[[3.0,0.061,8.0],[7.0,0.061,10.85],[7.0,0.061,5.15],[3.0,0.061,8.0]]
            .map(|[a,y,z]|[ox+a*sx,y*sy,oz+z*sz]);
        append_solid_quad(out,vertices,[0.,1.,0.],[CREAM[0],CREAM[1],CREAM[2],1.]);
    }
}
pub(in crate::mesh) fn append_deck_floor_cell(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,index:usize)->bool {
    if frame.map_id.as_ref()!="MnDuluthOreDeck" || frame.source_map_size_core_tiles.map(|s|s.to_array())!=Some([36,14]) {return false;}
    let (c,r)=(index%g.width,index/g.width);
    let (cx,rz)=(frame.grid_origin.x+c as i32,frame.grid_origin.y+r as i32);
    if !(0..72).contains(&cx)||!(0..28).contains(&rz) {return false;}
    let (x,z)=(cx as usize/2,rz as usize/2);
    let plan=plans().iter().find(|p|p.map=="MnDuluthOreDeck").expect("native ship deck plan");
    let Some((block,b'.'))=plan.cell(x,z) else{return false;};
    let Some(part)=deck_part(block,x,z) else{return false;};
    let (dx,dz)=(cx as usize%2,rz as usize%2);
    if c<dx||r<dz {return false;}
    let (a,b)=(c-dx,r-dz);
    if a+1>=g.width||b+1>=g.height {return false;}
    if (0..4).any(|j|{
        let i=(b+j/2)*g.width+a+j%2;
        if mesh.authored_cells.get(i).is_some_and(Option::is_some) {return true;}
        let s=&cells[i].source;
        let (u,v)=(2*(x%2)+j%2,2*(z%2)+j/2);
        s.tileset_id.as_ref()!="house" || s.metatile_id!=block ||
            usize::from(s.subtile_column)!=u||usize::from(s.subtile_row)!=v||
            native_deck_glyph(block,u,v)!=Some(s.tile_index)
    }){return false;}
    if dx==0&&dz==0 {
        let (w,_,n,_)=g.bounds(a,b);
        deck_geometry(&mut mesh.solid,part,x,z,[w,n],[g.tile_width/8.,g.tile_height/8.,g.tile_height/8.]);
    }
    true
}

// A source-authenticated blocked lake around the North Bell is a visual
// sea surface, never a walkable deck extension. Keep its datum just above
// the finite source's old blue lake cards and far below all native footing.
fn superior_apron(surface:&mut SurfaceMeshData, origin:[f32;2], tile:[f32;2]) {
    let [tx,tz]=tile;
    let rect=|a:f32,b:f32,c:f32,d:f32,y:f32|[
        [origin[0]+a*tx,y,origin[1]+c*tz],
        [origin[0]+a*tx,y,origin[1]+d*tz],
        [origin[0]+b*tx,y,origin[1]+d*tz],
        [origin[0]+b*tx,y,origin[1]+c*tz],
    ];
    let paint=|x:f32,z:f32|{
        let d=((x-36.).abs()/126.).max((z-14.).abs()/126.).min(1.);
        let far=d*d;
        let ripple=((x*0.16+z*0.12).sin()+(z*0.23-x*0.07).sin())*0.014;
        [0.055+far*0.25+ripple,0.23+far*0.29+ripple,0.32+far*0.27+ripple,1.]
    };
    let h=-7.58*tz/8.;
    // Finite apron matches the live view halo; distant vertices fade into the
    // cool sky. World coordinates make the gradient stable while walking.
    for z in (-112..140).step_by(7) {
        for x in (-112..184).step_by(7) {
            let (a,c)=(x as f32,z as f32);
            let (b,d)=(a+7.,c+7.);
            append_quad_colors(surface,rect(a,b,c,d,h),[0.,1.,0.],[[0.,0.];4],
                [paint(a,c),paint(a,d),paint(b,d),paint(b,c)]);
        }
    }
    // Narrow, much subtler Superior wind lines, not a repeated 8px water
    // texture. They can run under the hull without overlapping the deck.
    for rz in -44_i32..58 {
        for rx in -40_i32..65 {
            let seed=(rx.wrapping_mul(73856093)^rz.wrapping_mul(19349663)) as u32;
            if seed%5!=0 {continue;}
            let x=rx as f32*2.7+(seed%13) as f32*0.1;
            let z=rz as f32*2.5+((seed>>8)%9) as f32*0.085;
            let edge=((x-36.).abs().max((z-14.).abs())/122.).min(1.);
            let color=paint(x,z);
            let hi=0.035*(1.-edge);
            append_solid_quad(surface,rect(x,x+0.55+(seed%7) as f32*0.15,z,z+0.035,h+0.025*tz/8.),
                [0.,1.,0.],[color[0]+hi,color[1]+hi*1.5,color[2]+hi*1.6,1.]);
        }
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
    // A complete role-t plot has the signed native source identity; do not
    // infer an ocean on any other ship room or damaged/source-fallback map.
    if p.map=="MnDuluthOreDeck" && p.width==36 && p.height==14
        && let Some(water)=plots.iter().find(|v| v.role==b't' && own(mesh,v))
    {
        let (x,_,z,_)=g.bounds(water.column,water.row);
        superior_apron(&mut mesh.solid,[x-2.*water.x as f32*g.tile_width,z-2.*water.z as f32*g.tile_height],
            [g.tile_width,g.tile_height]);
    }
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

#[cfg(test)]
#[test]
fn native_north_bell_bridge_wheel_and_chart_have_physical_depth(){
    let plan=plans().iter().position(|p|p.map=="MnDuluthOreBridge").unwrap();
    let g=GridGeometry{width:8,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let plots=(0..8).map(|i|Plot{x:4+i%4,z:2+i/4,column:(i%4)*2,row:(i/4)*2,role:b'o',plan}).collect::<Vec<_>>();
    let refs=plots.iter().collect::<Vec<_>>();
    let mut helm=TerrainMeshData::default();
    desk(&mut kit(&mut helm,&g,&refs),8);
    let wheel=helm.solid.positions.iter().filter(|p|p[0]>3.&&p[0]<31.&&p[1]>12.&&p[2]>22.).collect::<Vec<_>>();
    assert!(wheel.len()>1000,"actual closed wheel rim and tubular spokes");
    let min=wheel.iter().map(|p|p[2]).fold(f32::INFINITY,f32::min);
    let max=wheel.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max);
    assert!(max-min>1.2,"wheel needs closed geometric depth, not flat stamp");
    assert!(wheel.iter().any(|p|p[1]>35.0));
    let width=wheel.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max)-wheel.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min);
    assert!(width>22.0,"source helm wheel must span most of its 32-unit half-console");
    let radar=helm.solid.positions.iter().filter(|p|p[0]>32.&&p[0]<60.&&p[1]>13.&&p[2]>18.).collect::<Vec<_>>();
    assert!(radar.len()>600,"sloped PPI and controls have physical surface/ring geometry");
    assert!(helm.solid.positions.iter().all(|p|p[0]>=0.&&p[0]<=64.&&p[2]>=0.&&p[2]<=32.));
    let chart_plots=(0..4).map(|i|Plot{x:8+i%2,z:4+i/2,column:(i%2)*2,row:(i/2)*2,role:b'c',plan}).collect::<Vec<_>>();
    let chart_refs=chart_plots.iter().collect::<Vec<_>>();
    let mut chart=TerrainMeshData::default();
    desk(&mut kit(&mut chart,&g,&chart_refs),9);
    assert!(chart.textured.positions.is_empty(),"physical fine chart rather than enlarged atlas pixels");
    assert!(chart.solid.positions.iter().any(|p|p[1]>9.5));
    for color in [[0.095,0.28,0.49,1.],[0.24,0.54,0.65,1.],[0.105,0.115,0.105,1.]] {
        let points=chart.solid.positions.iter().zip(&chart.solid.colors)
            .filter(|(_,c)| **c==color).map(|(p,_)|p).collect::<Vec<_>>();
        assert!(points.len()>=24,"native blue shore/detail and chart bearings");
        assert!(points.iter().all(|p|p[0]>=2.4 && p[0]<=29.8 && p[1]>=9.76 && p[1]<=9.90
            && p[2]>=4. && p[2]<=25.));
    }
}
#[cfg(test)]
#[test]
fn north_bell_deckhouse_weather_openings_and_numbered_hatches_match_exact_source() {
    let plan = plans()
        .iter()
        .position(|p| p.map == "MnDuluthOreDeck")
        .unwrap();
    let g = GridGeometry {
        width: 2,
        height: 2,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    for (kind, x, lo, hi, want) in [
        (2, 2, 8., 10., [0.76, 0.77, 0.67]),
        (3, 26, 5.335, 8.005, [0.43, 0.57, 0.54]),
        (4, 16, 8., 12., [0.16, 0.49, 0.42]),
    ] {
        let mut mesh = TerrainMeshData::default();
        let mut k = Kit {
            mesh: &mut mesh,
            grid: &g,
            plot: Plot {
                column: 0,
                row: 0,
                x,
                z: 2,
                role: b'a',
                plan,
            },
            p: finish("north-bell"),
            origin: [0., 0.],
            scale: [1.; 3],
        };
        model(&mut k, kind);
        assert!(mesh.solid.colors.iter().any(|c| c[..3] == want));
        for p in &mesh.solid.positions {
            assert!((0.0..=16.).contains(&p[0]) && (0.0..=16.).contains(&p[2]));
            // The existing native companionway is still a completely
            // unobstructed opening in the front shell below its header.
            assert!(
                p[0] <= lo + 0.001
                    || p[0] >= hi - 0.001
                    || p[1] >= 16.2
                    || p[1] <= 1.1
                    || p[2] < 14.
            );
        }
    }
    let mut digits = Vec::new();
    for x in [10, 20] {
        let mut mesh = TerrainMeshData::default();
        let mut k = Kit {
            mesh: &mut mesh,
            grid: &g,
            plot: Plot {
                column: 0,
                row: 0,
                x,
                z: 4,
                role: b'h',
                plan,
            },
            p: finish("north-bell"),
            origin: [0., 0.],
            scale: [1.; 3],
        };
        model(&mut k, 5);
        let ink: Vec<_> = mesh
            .solid
            .positions
            .iter()
            .zip(&mesh.solid.colors)
            .filter(|(p, c)| p[1] >= 4.86 && c[..3] == CREAM)
            .map(|(p, _)| *p)
            .collect();
        assert!(
            !ink.is_empty()
                && ink
                    .iter()
                    .all(|p| (6.8..=9.26).contains(&p[0]) && (6.9..=9.41).contains(&p[2]))
        );
        digits.push(ink);
    }
    assert_ne!(
        digits[0], digits[1],
        "actual hatch 01 and 02 cannot reuse a blank or one stencil"
    );
}

#[cfg(test)]
#[test]
fn superior_ship_apron_has_only_visual_water_depth_and_a_stable_soft_horizon() {
    let mut s=SurfaceMeshData::default();
    superior_apron(&mut s,[64.,32.],[8.,8.]);
    assert!(s.positions.len()>6000);
    assert_eq!(s.positions.len(),s.colors.len());
    assert!(s.cutaway_ranges.is_empty());
    assert!(s.positions.iter().all(|p|p[1] < -7.5 && p[1]>-7.6));
    assert!(s.positions.iter().any(|p|p[0] < -800.));
    assert!(s.positions.iter().any(|p|p[2]>1000.));
    assert!(s.colors.iter().all(|c|c[0]<c[1] && c[1]<c[2] && c[3]==1.));
}

#[cfg(test)]
#[test]
fn native_ship_weather_deck_materials_never_claim_an_anchor_or_change_the_ladder_path() {
    assert_eq!(native_deck_glyph(0x25,0,1),Some(92));
    assert_eq!(native_deck_glyph(0x0b,2,3),Some(20));
    assert!(native_deck_glyph(0x07,0,0).is_none());
    let p=plans().iter().find(|p|p.map=="MnDuluthOreDeck").unwrap();
    for (x,z,part) in [(4,12,DeckPart::Gangplank),(5,13,DeckPart::Exit),(6,6,DeckPart::Ladder),(18,6,DeckPart::Ladder),(28,6,DeckPart::Ladder),(11,9,DeckPart::Plate)] {
        let (block,role)=p.cell(x,z).unwrap();
        assert_eq!(role,b'.');
        assert!(deck_part(block,x,z)==Some(part));
        let mut out=SurfaceMeshData::default();
        deck_geometry(&mut out,part,x,z,[0.,0.],[1.;3]);
        assert!(!out.positions.is_empty());
        assert!(out.positions.iter().all(|p| (0.0..=16.).contains(&p[0]) && (0.0..=16.).contains(&p[2])));
        assert!(out.positions.iter().filter(|p|p[1]>0.2).all(|p|p[0]<2.0||p[0]>14.0));
        assert!(out.positions.iter().any(|p|p[1]==0.));
    }
}

#[cfg(test)]
#[test]
fn bridge_safety_rings_and_console_are_source_specific_bounded_physical_relief() {
    let plan=plans().iter().position(|p|p.map=="MnDuluthOreBridge").unwrap();
    let g=GridGeometry{width:2,height:2,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let p=&plans()[plan];
    for (x,z) in [(0,4),(11,3)]{
        assert_eq!(p.cell(x,z).unwrap().1,b'u');
        let plot=Plot{x,z,column:0,row:0,role:b'u',plan};
        let mut mesh=TerrainMeshData::default();
        course(&mut kit(&mut mesh,&g,&[&plot]),b'u',false);
        let ring:Vec<_>=mesh.solid.positions.iter().filter(|p|p[1]>7.5).collect();
        assert!(ring.len()>100);
        assert!(ring.iter().all(|p|(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])));
        assert!(ring.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max)-
                ring.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min)>0.8);
    }
    let pane=(0..24).map(|i|Plot{x:i%12,z:i/12,column:0,row:0,role:b'v',plan}).collect::<Vec<_>>();
    assert!(pane.iter().all(|q|p.cell(q.x,q.z).unwrap().1==b'v'));
    let mut mesh=TerrainMeshData::default();
    let mut k=Kit{mesh:&mut mesh,grid:&g,plot:pane[0],p:finish("north-bell"),origin:[0.,0.],scale:[12.,1.,2.]};
    wheelhouse_glass(&mut k,false);
    assert!(mesh.solid.positions.iter().any(|p|p[1]>35.));
}
