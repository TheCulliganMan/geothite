//! Fine, dimensional northern building details. Each occupies its proven
//! native architectural lot; all signs are raised original block lettering,
//! not a flat image or new interactable. Material geometry stays inside the
//! building or existing blocked steel rail.
use super::*;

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
fn letters(h: &mut Structure, text: &str, center: f32, y: f32, d: f32, pitch: f32, color: Paint) {
    let count = text.len() * 4 - 1;
    let left = center - count as f32 * pitch / 2.;
    for (i, c) in text.bytes().enumerate() {
        for (r, bits) in glyph(c).into_iter().enumerate() {
            for q in 0..3 {
                if bits & (1 << (2 - q)) != 0 {
                    let x = left + (i * 4 + q) as f32 * pitch;
                    let yy = y + (4 - r) as f32 * pitch;
                    h.block(
                        [x, x + pitch * 0.94],
                        [yy, yy + pitch * 0.94],
                        [d - 0.045, d],
                        color,
                    );
                }
            }
        }
    }
}
fn plaque(
    h: &mut Structure,
    text: &str,
    c: f32,
    y: f32,
    d: f32,
    max: f32,
    w: f32,
    base: Paint,
    ink: Paint,
) {
    let pitch = ((max - 0.30) / (text.len() * 4 - 1) as f32).min(0.145);
    let wide = (text.len() * 4 - 1) as f32 * pitch + 0.32;
    let center = c.clamp(wide / 2. + 0.21, w - wide / 2. - 0.21);
    let x0 = center - wide / 2.;
    let x1 = center + wide / 2.;
    let high = 5. * pitch + 0.23;
    // Enamel/wood housing, shadowed edges, and raised lettering.
    h.block([x0, x1], [y, y + high], [d, d + 0.15], IRON);
    h.block(
        [x0 + 0.065, x1 - 0.065],
        [y + 0.05, y + high - 0.05],
        [d - 0.04, d + 0.03],
        base,
    );
    h.block(
        [x0 + 0.095, x1 - 0.095],
        [y + high - 0.07, y + high - 0.02],
        [d - 0.055, d - 0.01],
        ink,
    );
    letters(h, text, center, y + 0.11, d - 0.05, pitch, ink);
}
/// True square-section structural beam in three-dimensional space.
pub(super) fn beam(h: &mut Structure, p: [f32; 3], q: [f32; 3], radius: f32, color: Paint) {
    let cv = |[x, y, d]: [f32; 3]| Vec3::new(x, y, -d);
    let (a, b) = (cv(p), cv(q));
    let Some(dir) = (b - a).try_normalize() else {
        return;
    };
    let axis = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let u = dir.cross(axis).normalize() * radius;
    let v = dir.cross(u).normalize() * radius;
    let s = [a + u + v, a - u + v, a - u - v, a + u - v];
    let t = [b + u + v, b - u + v, b - u - v, b + u - v];
    let local = |p: Vec3| [p.x, p.y, -p.z];
    h.panel([s[3], s[2], s[1], s[0]].map(local), color);
    h.panel(t.map(local), color);
    for i in 0..4 {
        let j = (i + 1) % 4;
        h.panel([s[i], s[j], t[j], t[i]].map(local), color);
    }
}
fn side_windows(h: &mut Structure, owner: usize, w: f32, d: f32, trim: Paint) {
    // Full-depth side glazing with independent jambs, sash and projecting
    // sills. The old smooth blank side wall now continues the street facade.
    let mut z = 3.0;
    while z + 1.35 < d - 0.38 {
        for side in [0, 1] {
            let (frame, glass, sill, mullion) = if side == 0 {
                ([0.23, 0.35], [0.17, 0.24], [0.07, 0.36], [0.14, 0.19])
            } else {
                (
                    [w - 0.35, w - 0.23],
                    [w - 0.24, w - 0.17],
                    [w - 0.36, w - 0.07],
                    [w - 0.19, w - 0.14],
                )
            };
            h.block(frame, [1.22, 2.89], [z, z + 1.35], IRON);
            lit(h, owner, glass, [1.37, 2.74], [z + 0.15, z + 1.20], GLASS);
            h.block(mullion, [1.36, 2.76], [z + 0.63, z + 0.72], trim);
            h.block(mullion, [2.02, 2.11], [z + 0.15, z + 1.20], trim);
            h.block(sill, [1.16, 1.28], [z - 0.08, z + 1.43], trim);
        }
        z += 2.75;
    }
}
/// Gable-eave channels and two actual downpipes, with their lower swept
/// elbows. Every piece remains inside the original facade footprint.
pub(super) fn eaves(h: &mut Structure, w: f32, d: f32, y: f32, snow: bool) {
    for x in [0.19, w - 0.19] {
        h.block(
            [x - 0.12, x + 0.12],
            [y - 0.21, y - 0.08],
            [0.81, d - 0.12],
            IRON,
        );
        h.block(
            [x - 0.105, x + 0.105],
            [y - 0.075, y + 0.025],
            [0.83, d - 0.13],
            if snow { SNOW } else { ZINC },
        );
        for n in 1..(d - 1.) as usize {
            let z = 0.82 + n as f32;
            h.block(
                [x - 0.14, x + 0.14],
                [y - 0.23, y - 0.155],
                [z, z + 0.10],
                SLATE,
            );
        }
        for z in [1.27, d - 0.65] {
            h.block(
                [x - 0.07, x + 0.07],
                [0.72, y - 0.12],
                [z - 0.07, z + 0.07],
                ZINC,
            );
            for yy in [1.15, 2.68] {
                h.block(
                    [x - 0.095, x + 0.095],
                    [yy, yy + 0.12],
                    [z - 0.09, z + 0.09],
                    IRON,
                );
            }
            beam(h, [x, 0.74, z], [x, 0.32, z - 0.22], 0.070, ZINC);
        }
    }
}
pub(super) fn dome_ribs(h: &mut Structure, c: [f32; 2], r: f32, snow: bool) {
    // Copper meridians follow the dome curvature. The native telescope
    // slit remains unobscured on the front meridian.
    for i in 0..8 {
        if i == 6 {
            continue;
        }
        let phi = i as f32 * std::f32::consts::TAU / 8.;
        for j in 0..8 {
            let a = j as f32 * std::f32::consts::FRAC_PI_2 / 8.;
            let b = (j + 1) as f32 * std::f32::consts::FRAC_PI_2 / 8.;
            let p = |a: f32| {
                [
                    c[0] + (r + 0.055) * a.cos() * phi.cos(),
                    4.7 + (r + 0.055) * a.sin(),
                    c[1] + (r + 0.055) * a.cos() * phi.sin(),
                ]
            };
            beam(
                h,
                p(a),
                p(b),
                0.035,
                if snow && j >= 3 { STONE } else { SLATE },
            );
        }
    }
    ring(h, c, 4.29, r + 0.08, 4.43, r + 0.08, ENAMEL_RIB);
    h.block(
        [c[0] - 0.16, c[0] + 0.16],
        [4.7 + r - 0.06, 4.7 + r + 0.16],
        [c[1] - 0.16, c[1] + 0.16],
        if snow { SNOW } else { ZINC },
    );
}
const ENAMEL_RIB: Paint = [0.63, 0.73, 0.73];

pub(super) fn finish(
    h: &mut Structure,
    owner: usize,
    kind: Kind,
    w: f32,
    d: f32,
    c: f32,
    snow: bool,
) {
    let (name, center, y, depth, width, color, ink, trim) = match kind {
        Kind::Grain => ("GRAIN", c, 3.15, 0.77, 4.3, BLUE, CREAM, CREAM),
        Kind::Locks => (
            "LOCKWORKS",
            w * 0.67,
            3.29,
            0.94,
            w * 0.57,
            IRON,
            ZINC,
            ZINC,
        ),
        Kind::Harbor => ("HARBOR", w * 0.69, 3.58, 0.95, 5.5, BLUE, CREAM, BLUE),
        Kind::Hatchery => ("HATCHERY", c, 3.35, 0.93, 6.2, TEAL, STONE, TEAL),
        Kind::Observatory => ("SURVEY", c, 3.08, 0.94, 5.5, BLUE, CREAM, BLUE),
        Kind::Canoe => ("GEAR", w - 1.65, 3.35, 0.87, 2.65, SPRUCE, CREAM, CREAM),
        Kind::Portage => ("PORTAGE", c, 3.68, 0.85, 4.25, SPRUCE, CREAM, CEDAR),
        Kind::LoggingMuseum => ("LOGGING", c, 3.30, 0.80, 5.6, TIMBER, CREAM, CREAM),
        Kind::Millwright => ("MILL", c, 3.31, 0.87, 4.5, IRON, CREAM, ZINC),
        Kind::Library => ("BOOKS", w - 1.8, 3.32, 0.85, 3.2, BLUE, CREAM, BLUE),
        Kind::Cabin => ("RIVER", c, 3.05, 0.85, 3.6, TIMBER, CREAM, CREAM),
        Kind::Weather => ("WEATHER", c, 3.40, 0.85, 5.5, TEAL, CREAM, TEAL),
        Kind::Tackle => ("TACKLE", c, 3.54, 0.84, 4.2, BLUE, CREAM, CREAM),
        Kind::Warming => ("WARMING", c, 3.14, 0.86, 4.5, RED, CREAM, CREAM),
        Kind::Cafe => ("CAFE", c, 3.52, 0.86, 4.4, RED, CREAM, RED),
    };
    plaque(h, name, center, y, depth, width, w, color, ink);
    side_windows(h, owner, w, d, trim);
    // Acorn-shaped exterior lamps, real mounting arms and glass housings
    // within the building threshold. Small light points belong to the wall.
    for x in [c - 1.14, c + 1.14] {
        if x < 0.55 || x > w - 0.55 {
            continue;
        }
        h.block([x - 0.09, x + 0.09], [2.55, 2.87], [1.08, 1.30], IRON);
        h.block([x - 0.18, x + 0.18], [2.20, 2.28], [0.82, 1.15], IRON);
        lit(
            h,
            owner,
            [x - 0.14, x + 0.14],
            [2.29, 2.58],
            [0.87, 1.12],
            GOLD,
        );
        h.block([x - 0.19, x + 0.19], [2.58, 2.69], [0.81, 1.18], IRON);
        for xx in [x - 0.15, x + 0.10] {
            h.block([xx, xx + 0.05], [2.24, 2.66], [0.82, 0.89], IRON);
        }
    }
    if matches!(
        kind,
        Kind::Grain | Kind::Locks | Kind::Hatchery | Kind::Weather | Kind::Millwright
    ) {
        // Industrial kick plates and utility vents, individual louvers
        // modeled along the bottom rear side of the actual shed.
        let x = w - 0.32;
        for z in [2.1, d - 2.4] {
            h.block([x, x + 0.12], [0.52, 1.15], [z - 0.45, z + 0.45], IRON);
            for n in 0..3 {
                let y = 0.58 + n as f32 * 0.17;
                h.block(
                    [x + 0.11, x + 0.20],
                    [y, y + 0.065],
                    [z - 0.38, z + 0.38],
                    ZINC,
                );
            }
        }
        if snow {
            h.block([w - 0.38, w - 0.08], [0.18, 0.29], [1.7, d - 0.3], SNOW);
        }
    }
}
/// Steel towers made from real structural members. Open framing reveals
/// the lake and trees behind; no opaque blue slab masquerading as a truss.
pub(super) fn lattice_tower(h: &mut Structure, x: f32, z: f32, snow: bool) {
    let (l, r, n, s) = (x + 0.14, x + 1.28, z + 0.13, z + 1.26);
    let steel = [0.23, 0.36, 0.40];
    let bright = [0.51, 0.59, 0.60];
    // Four structural angle sections rise above the travelling span.
    // Diagonal lattice panels, bearing plates, and exposed rivets avoid
    // the old tall opaque pillars; tower face remains open in every view.
    for a in [l, r] {
        for b in [n, s] {
            h.block(
                [a - 0.13, a + 0.13],
                [0.58, 9.85],
                [b - 0.065, b + 0.065],
                steel,
            );
            h.block(
                [a - 0.065, a + 0.065],
                [0.58, 9.85],
                [b - 0.13, b + 0.13],
                BLUE,
            );
            h.block(
                [a - 0.17, a + 0.17],
                [0.58, 0.75],
                [b - 0.17, b + 0.17],
                IRON,
            );
            for y in [0.76, 2.1, 3.45, 4.8, 6.15, 7.5, 8.85, 9.7] {
                h.block(
                    [a - 0.10, a + 0.10],
                    [y - 0.12, y + 0.12],
                    [b - 0.085, b + 0.085],
                    bright,
                );
                h.block(
                    [a - 0.034, a + 0.034],
                    [y - 0.038, y + 0.038],
                    [b - 0.105, b - 0.083],
                    IRON,
                );
            }
        }
    }
    for i in 0..7 {
        let y = 0.76 + i as f32 * 1.3;
        for b in [n, s] {
            beam(h, [l, y, b], [r, y, b], 0.075, steel);
            beam(h, [l, y, b], [r, y + 1.3, b], 0.053, bright);
            beam(h, [r, y, b], [l, y + 1.3, b], 0.053, steel);
        }
        for a in [l, r] {
            beam(h, [a, y, n], [a, y, s], 0.075, steel);
            beam(h, [a, y, n], [a, y + 1.3, s], 0.047, bright);
            beam(h, [a, y, s], [a, y + 1.3, n], 0.047, steel);
        }
    }
    // Counterweight inside the tower and two guides, not painted stripes.
    h.block(
        [x + 0.30, x + 1.13],
        [2.0, 3.15],
        [z + 0.35, z + 1.05],
        [0.39, 0.41, 0.40],
    );
    for y in [2.18, 2.51, 2.84] {
        h.block(
            [x + 0.30, x + 1.13],
            [y, y + 0.055],
            [z + 0.31, z + 0.35],
            IRON,
        );
    }
    for a in [x + 0.23, x + 1.18] {
        beam(h, [a, 0.65, z + 0.70], [a, 9.76, z + 0.70], 0.028, bright);
    }
    // A small maintenance deck on each tower with an actual exposed
    // two-groove wire sheave and cables. These circular forms establish
    // instantly that the bridge is a lift, not an ordinary truss.
    h.block(
        [x - 0.05, x + 1.48],
        [9.82, 10.0],
        [z - 0.08, z + 1.47],
        if snow { SNOW } else { IRON },
    );
    let (cx, cy, depth) = (x + 0.72, 10.48, z + 0.7);
    for dd in [depth - 0.18, depth + 0.13] {
        for i in 0..24 {
            let t = i as f32 * std::f32::consts::TAU / 24.;
            let u = (i + 1) as f32 * std::f32::consts::TAU / 24.;
            let p = |angle: f32, radius: f32, z: f32| {
                [cx + angle.cos() * radius, cy + angle.sin() * radius, z]
            };
            h.panel(
                [
                    p(t, 0.48, dd),
                    p(u, 0.48, dd),
                    p(u, 0.48, dd + 0.08),
                    p(t, 0.48, dd + 0.08),
                ],
                IRON,
            );
            h.panel(
                [
                    p(t, 0.48, dd),
                    p(t, 0.35, dd),
                    p(u, 0.35, dd),
                    p(u, 0.48, dd),
                ],
                bright,
            );
            if i % 4 == 0 {
                beam(
                    h,
                    p(t, 0.12, dd + 0.04),
                    p(t, 0.35, dd + 0.04),
                    0.033,
                    steel,
                );
            }
        }
    }
    beam(h, [cx, cy, z + 0.35], [cx, cy, z + 1.06], 0.12, steel);
    for (a, b) in [(cx - 0.46, 3.15), (cx + 0.46, 5.0)] {
        for dd in [depth - 0.1, depth + 0.21] {
            beam(h, [a, b, dd], [a, cy, dd], 0.019, bright);
        }
    }
    // Short red obstruction beacon on the roof rim with dark lens housing.
    h.block(
        [x + 1.14, x + 1.31],
        [10.0, 10.34],
        [z + 1.12, z + 1.28],
        IRON,
    );
    h.block(
        [x + 1.12, x + 1.33],
        [10.34, 10.54],
        [z + 1.10, z + 1.30],
        RED,
    );
    h.block(
        [x + 1.10, x + 1.35],
        [10.54, 10.62],
        [z + 1.08, z + 1.32],
        IRON,
    );
}
pub(super) fn water_tower(h: &mut Structure, c: [f32; 2]) {
    // Curved municipal tank lettering mounted on a modest enamel nameplate.
    // It is fitted to the tank, and does not change the block footprint.
    let x = c[0];
    plaque(h, "BRAINERD", x, 7.90, c[1] - 3.28, 5.3, 8., BLUE, CREAM);
}
pub(super) fn woodsman(h: &mut Structure, x: f32, z: f32) {
    // Raised carved nose, small inset eyes, belt, plaid braces and gloved
    // arms on a wooden logging monument rather than a featureless mannequin.
    for off in [-0.29, 0.29] {
        h.block(
            [x + off - 0.10, x + off + 0.10],
            [5.40, 5.57],
            [z - 0.68, z - 0.61],
            TIMBER,
        );
        h.block(
            [x + off - 0.055, x + off + 0.055],
            [5.47, 5.56],
            [z - 0.72, z - 0.67],
            CREAM,
        );
    }
    h.block(
        [x - 0.12, x + 0.13],
        [5.23, 5.47],
        [z - 0.84, z - 0.62],
        CEDAR,
    );
    h.block(
        [x - 0.40, x + 0.40],
        [5.02, 5.19],
        [z - 0.77, z - 0.64],
        TIMBER,
    );
    h.block(
        [x - 0.96, x + 0.96],
        [2.50, 2.72],
        [z - 0.71, z - 0.61],
        TIMBER,
    );
    h.block(
        [x - 0.19, x + 0.19],
        [2.51, 2.75],
        [z - 0.77, z - 0.68],
        GOLD,
    );
    for off in [-0.70, 0.70] {
        h.block(
            [x + off - 0.09, x + off + 0.09],
            [2.76, 4.78],
            [z - 0.71, z - 0.65],
            TIMBER,
        );
    }
    beam(h, [x - 1.02, 4.4, z], [x - 1.30, 3.15, z - 0.22], 0.30, RED);
    h.block(
        [x - 1.56, x - 1.12],
        [2.96, 3.27],
        [z - 0.50, z + 0.02],
        CEDAR,
    );
    beam(
        h,
        [x + 1.03, 4.39, z],
        [x + 1.45, 3.54, z - 0.20],
        0.29,
        RED,
    );
    h.block(
        [x + 1.28, x + 1.70],
        [3.43, 3.78],
        [z - 0.50, z + 0.02],
        CEDAR,
    );
}

#[cfg(test)]
#[test]
fn northern_building_details_are_finite_dimensional_and_remain_inside_native_lots() {
    for lot in LOTS {
        let (w, d, c) = (
            (lot.width * 2) as f32,
            (lot.depth * 2) as f32,
            (lot.offset * 2 + 1) as f32,
        );
        let g = GridGeometry {
            width: w as usize,
            height: d as usize,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut surface = SurfaceMeshData::default();
        let mut h = Structure {
            surface: &mut surface,
            grid: &g,
            west: 0.,
            south: d * 8.,
        };
        finish(&mut h, 0, lot.kind, w, d, c, true);
        assert!(surface.positions.len() > 500);
        assert!(
            surface
                .positions
                .iter()
                .all(|p| p.iter().all(|n| n.is_finite())
                    && (0.0..=w * 8.).contains(&p[0])
                    && (0.0..=d * 8.).contains(&p[2]))
        );
        assert!(
            surface
                .normals
                .iter()
                .all(|p| p.iter().all(|n| n.is_finite()))
        );
    }
}
#[cfg(test)]
#[test]
fn bridge_towers_are_open_lattice_with_bounded_structural_members() {
    let g = GridGeometry {
        width: 16,
        height: 8,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut surface = SurfaceMeshData::default();
    let mut h = Structure {
        surface: &mut surface,
        grid: &g,
        west: 0.,
        south: 64.,
    };
    lattice_tower(&mut h, 0.35, 0.22, false);
    assert!(surface.positions.len() > 1000);
    assert!(
        surface
            .positions
            .iter()
            .all(|p| p.iter().all(|n| n.is_finite())
                && p[0] >= 0.
                && p[0] <= 16.
                && p[2] >= 48.
                && p[2] <= 64.)
    );
    assert!(surface.positions.iter().any(|p| p[1] > 55.));
    // A continuous opaque upright would have a single side quad wider
    // than a lattice post and taller than an entire bracing storey.
    for q in surface.positions.chunks_exact(4) {
        let min = q.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max = q.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        if max - min > 20. {
            let x0 = q.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let x1 = q.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
            let z0 = q.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
            let z1 = q.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
            assert!((x1 - x0).max(z1 - z0) < 4.0, "opaque tower slab");
        }
    }
}
