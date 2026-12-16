//! World-space transients over the fixed snowfield, stream and city streets.
//! All positions are in the current map. The caller clips at the scroll halo.

use super::super::{CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y};
use super::landscape::variation;

pub(super) fn active(map: &str, night: bool) -> bool {
    matches!(map, "MnRainyRiverIcefields" | "MnLakeItasca")
        || !coves(map).is_empty()
        || night && !lanes(map).is_empty()
}

pub(super) fn paint(
    map: &str,
    origin: [i32; 2],
    night: bool,
    tick: usize,
    mut put: impl FnMut(i32, i32, u32, u8),
) {
    for &(x, y, radius) in coves(map) {
        let [cx, cy] = [x * 16, y * 16];
        if cx + radius >= origin[0]
            && cy + radius >= origin[1]
            && cx - radius < origin[0] + i32::from(CLASSIC_SCROLL_TILES_X) * 8
            && cy - radius < origin[1] + i32::from(CLASSIC_SCROLL_TILES_Y) * 8
        {
            cove(cx, cy, radius, night, tick, &mut put);
        }
    }
    match map {
        "MnRainyRiverIcefields" => spindrift(origin, tick, &mut put),
        "MnLakeItasca" => shallows(night, tick, &mut put),
        _ if night => {
            for &(x, y, end) in lanes(map) {
                headlights(x * 16, y * 16 + 8, end * 16, tick, &mut put);
            }
        }
        _ => {}
    }
}

// Sheltered reaches on open water. All radii stop before the adjacent
// shoreline art, buoys, and signs. Paddlers can travel through the pads.
fn coves(map: &str) -> &'static [(i32, i32, i32)] {
    match map {
        "MnBoundaryWaters" => &[(9, 15, 40)],
        "MnBoundarySafariC00R00" => &[(12, 24, 57), (49, 10, 15)],
        "MnBoundarySafariC00R01" => &[(24, 20, 51), (19, 44, 33)],
        "MnBoundarySafariC00R02" => &[(37, 11, 15)],
        "MnBoundarySafariC01R00" => &[(45, 16, 54), (8, 34, 29)],
        "MnBoundarySafariC01R01" => &[(28, 15, 31), (48, 14, 50)],
        "MnBoundarySafariC01R02" => &[(29, 10, 30)],
        _ => &[],
    }
}

fn cove(
    x: i32,
    y: i32,
    radius: i32,
    night: bool,
    tick: usize,
    put: &mut impl FnMut(i32, i32, u32, u8),
) {
    let [pool, glitter, leaf, dark] = if night {
        [0x0c5367, 0x8ab8d0, 0x428f87, 0x173654]
    } else {
        [0x28b79d, 0xc3f9de, 0x8abc5a, 0x28736e]
    };
    let seed = variation(x, y);
    // Broken turquoise bars reveal deeper blue water between the reflections.
    for i in 0..radius {
        let v = i - radius / 2;
        let half = (radius * radius - v * v * 4).isqrt();
        let roll = (tick + seed + i as usize * 3) % 24;
        let start = (variation(i, x) % 7) as i32 - half;
        for u in start..half {
            let fade = (half - u.abs()).clamp(0, 26) * 3;
            let shimmer = (u + i / 2 + roll as i32 / 3).rem_euclid(23);
            if i % 5 == 0 && shimmer < 6 {
                put(x + u, y + v, glitter, (fade * 2) as u8);
            } else {
                put(x + u, y + v, pool, fade as u8);
            }
        }
    }
    for i in 0..radius / 7 {
        let s = variation(x + i, y);
        let r = radius / 2;
        let u = x - r + s as i32 % (2 * r);
        let v = y + (s / 7) as i32 % r - r / 2 + i32::from((tick + s) % 24 >= 13);
        for dy in -2i32..=2 {
            for dx in -3i32..=3 {
                if dx * dx + 2 * dy * dy > 10 || dy == 0 && dx > 0 {
                    continue;
                }
                put(u + dx, v + dy + 1, dark, 231);
                put(u + dx, v + dy, if dy < 0 { leaf } else { dark }, 235);
            }
        }
        if i % 3 == 0 {
            for dx in -1i32..=1 {
                put(
                    u + dx,
                    v - 2 - dx.abs(),
                    if night { 0xc7abc6 } else { 0xffefdd },
                    245,
                );
            }
            put(u, v - 2, 0xffba78, 230);
        }
    }
}

// One or two long runs of open paving per city. The pools come from off
// screen and dissipate before the end of each stretch of road.
fn lanes(map: &str) -> &'static [(i32, i32, i32)] {
    match map {
        "MnStPaul" => &[(5, 42, 53), (68, 65, 9)],
        "MnMinneapolis" => &[(78, 37, 51), (53, 19, 77)],
        "MnRochester" => &[(1, 18, 39)],
        "MnMankato" => &[(43, 17, 24)],
        _ => &[],
    }
}

fn headlights(from: i32, y: i32, to: i32, tick: usize, put: &mut impl FnMut(i32, i32, u32, u8)) {
    let d = (to - from).abs();
    let dir = (to - from).signum();
    let seed = variation(from, y);
    let step = ((tick + seed / 4) % (116 + seed % 71)) as i32 * 11;
    if step >= d {
        return;
    }
    let fade = step.min(d - step).min(54);
    for t in 0..45 {
        let x = from + (step + t) * dir;
        if step + t > d {
            break;
        }
        let spread = 2 + t / 8;
        for dy in -spread..=spread {
            let falloff = (spread + 1 - dy.abs()) * (45 - t) * fade;
            let a = (falloff / (17 * (spread + 1))) as u8;
            for side in [-5, 5] {
                put(x, y + side + dy, 0xffe6a1, a);
                if t <= 2 && dy.abs() <= 1 {
                    put(x, y + side + dy, 0xfffce1, (fade * 4) as u8);
                }
            }
        }
    }
}

fn spindrift(origin: [i32; 2], tick: usize, put: &mut impl FnMut(i32, i32, u32, u8)) {
    let [left, top] = origin;
    let right = left + i32::from(CLASSIC_SCROLL_TILES_X) * 8;
    let bottom = top + i32::from(CLASSIC_SCROLL_TILES_Y) * 8;
    // Wind fronts separate individual snow ribbons into loose, drifting knots.
    for row in (top - 8).div_euclid(40)..=bottom.div_euclid(40) {
        for col in (left - 25).div_euclid(89)..=right.div_euclid(89) {
            let seed = variation(col, row);
            let age = ((tick + seed) % 48) as i32;
            let fade = age.min(47 - age).min(12);
            let x = col * 89 + age * 2;
            let y = row * 40 + (seed / 3 % 26) as i32 + age / 8;
            for (dx, dy, len) in [(0, 0, 13), (-5, 3, 6), (7, 4, 3), (16, 6, 2), (-6, 9, 1)] {
                for i in 0..len {
                    let px = x + dx + i;
                    let py = y + dy + (age + i) / 12 % 2;
                    if (0..64 * 16).contains(&px) && (0..48 * 16).contains(&py) {
                        put(px, py + 1, 0x98cfea, (fade * 3) as u8);
                        put(px, py, 0xf5ffff, (fade * (7 + i * 9 / len)) as u8);
                    }
                }
            }
        }
    }
}

fn shallows(night: bool, tick: usize, put: &mut impl FnMut(i32, i32, u32, u8)) {
    let foam = if night { 0xb4ccfb } else { 0xfbffec };
    let water = if night { 0x3b85bd } else { 0x50dfd9 };
    // The narrow southbound channel is two squares wide. Leave the measuring
    // post and the dry tops of the stepping stones above the current.
    for (top, height) in [(22 * 16, 46), (27 * 16, 9 * 16)] {
        for n in 0..height / 7 {
            let seed = variation(n, top);
            let phase = (tick % height as usize) as i32;
            let dy = (seed as i32 + phase * 2).rem_euclid(height);
            let x = 22 * 16 + 5 + (seed % 17) as i32;
            let y = top + dy;
            for i in 0..4 + (seed % 5) as i32 {
                let v = y + (i - 3).abs() / 3;
                put(x + i, v, water, 154);
                if (2..5).contains(&i) {
                    put(x + i, v + 1, foam, 177);
                }
            }
        }
    }
}
