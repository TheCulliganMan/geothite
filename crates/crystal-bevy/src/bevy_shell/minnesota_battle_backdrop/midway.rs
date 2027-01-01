//! Fairgrounds midway, grandstand and exhibit pavilions.
use super::{HEIGHT, Scene};

const NAVY: u32 = 0x393858;
const RED: u32 = 0xc84e53;
const CREAM: u32 = 0xffedba;
const GOLD: u32 = 0xffb84c;
const TEAL: u32 = 0x36878c;

pub(super) fn interior(name: &str) -> bool {
    matches!(name, "MnFairBarn" | "MnFairDairy" | "MnFairGrandstand" | "MnFairArtGallery")
        || (name.starts_with("MnStPaulFair") && name != "MnStPaulFair")
}

fn wheel(s: &mut Scene, cx: i32) {
    for x in [cx - 10, cx + 10] {
        s.ray((cx, 25), (x, 49), NAVY);
        s.ray((cx + 1, 25), (x + 1, 49), RED);
    }
    for i in 0..32 {
        let at = |angle, r| {
            let (x, y) = Scene::orbit(angle, r);
            (cx + x, 25 + y)
        };
        s.ray(at(i, 19), at(i + 1, 19), NAVY);
        s.ray(at(i, 17), at(i + 1, 17), RED);
        if i % 4 == 0 {
            s.ray((cx, 25), at(i, 18), NAVY);
        }
    }
    for i in 0..8 {
        let (dx, dy) = Scene::orbit(i * 4, 19);
        let (x, y) = (cx + dx, 25 + dy);
        s.post(x - 2, y - 1, 5, 5, NAVY);
        s.span(x - 2, y, 5, CREAM);
        s.post(x - 1, y + 1, 3, 2, [RED, TEAL, GOLD, 0x875291][i as usize % 4]);
        if (s.1 / 3 + i) % 4 == 0 {
            s.glint(x, y - 1, 1, CREAM);
        }
    }
    s.oval(cx, 25, 4, 4, NAVY);
    s.oval(cx, 25, 3, 3, GOLD);
    s.glint(cx, 25, 2, CREAM);
}

fn bunting(s: &mut Scene, top: i32) {
    for x in s.columns() {
        let d = x.rem_euclid(48) - 24;
        let y = top + 6 - d * d / 96;
        s.span(x, y, 1, NAVY);
        if x % 6 == 0 {
            let color = [RED, GOLD, TEAL, CREAM][x.div_euclid(6).rem_euclid(4) as usize];
            for r in 0..3 {
                s.span(x - r, y + 3 - r, 2 * r + 1, color);
            }
        }
    }
}

pub(super) fn grounds(s: &mut Scene, snowy: bool) {
    s.band(40, 7, 0x467269);
    for x in s.repeats(5) {
        s.pine(x, 47, 13 + (x * 7).rem_euclid(12), 0x538679);
    }
    for x in s.repeats(37) {
        let color = [TEAL, RED, 0x8d5997][x.div_euclid(37).rem_euclid(3) as usize];
        s.post(x + 16, 12, 1, 16, NAVY);
        s.ray((x + 17, 12), (x + 24, 14), color);
        s.span(x + 17, 14, 6, color);
        s.post(x, 33, 34, 15, NAVY);
        for y in 0..13 {
            for dx in -y..=y {
                let stripe = dx * 3 / (y + 1);
                s.span(x + 16 + dx, 20 + y, 1, if stripe % 2 == 0 { color } else { CREAM });
            }
        }
        for dx in (0..32).step_by(4) {
            let ink = if dx % 8 == 0 { color } else { CREAM };
            s.post(x + dx, 32, 4, 4, ink);
            s.span(x + dx + 1, 36, 2, ink);
            s.span(x + dx, 38, 1, GOLD);
        }
        s.post(x + 2, 43, 29, 5, color);
        s.span(x + 1, 42, 31, CREAM);
    }
    // Leave a clear patch of sky behind the spokes.
    for y in 6_i32..42 {
        let r = (361 - (25 - y) * (25 - y)).isqrt();
        s.wash(y, 70 - r, 2 * r + 1, 0xb8e3df, 21);
    }
    wheel(s, 70);
    bunting(s, 2);
    s.band(47, HEIGHT - 47, if snowy { 0xd3e2e8 } else { 0xdfb57c });
    for y in 47..HEIGHT {
        let width = 10 + (y - 47) * 2;
        s.span(73 - width, y, width * 2, if snowy { 0xb7cde0 } else { 0xf3d698 });
        s.span(72 - width, y, 2, CREAM);
        s.span(73 + width, y, 2, CREAM);
        if y % 4 == 0 {
            s.wash(y, 0, 160, NAVY, 3);
        }
        for x in s.repeats(58) {
            s.wash(y, x + y * 17 % 58, 4 + y % 8, NAVY, 5);
        }
    }
    s.reflect(47, false);
}

pub(super) fn paint(s: &mut Scene, name: &str) -> bool {
    if !interior(name) {
        return false;
    }
    let barn = name.contains("Barn");
    let stage = name.contains("Grandstand");
    let color = if barn { 0x934545 } else if stage { 0x673963 } else { TEAL };
    s.band(0, 45, color);
    for x in s.repeats(36) {
        s.post(x, 0, 5, 45, NAVY);
        s.post(x + 1, 0, 2, 45, GOLD);
        s.post(x + 9, 13, 23, 25, NAVY);
        s.post(x + 10, 14, 21, 22, CREAM);
        s.post(x + 12, 16, 17, 18, if stage { RED } else { 0x77a5bd });
        if barn {
            s.ray((x + 12, 16), (x + 28, 33), CREAM);
            s.ray((x + 28, 16), (x + 12, 33), CREAM);
        } else {
            for dx in [-2, 2] {
                s.post(x + 19 + dx, 24, 3, 9, RED);
            }
            s.oval(x + 20, 22, 6, 6, NAVY);
            s.oval(x + 20, 22, 5, 5, GOLD);
            s.glint(x + 20, 22, 3, CREAM);
        }
    }
    bunting(s, 3);
    s.boards(45, 0xb07958, 0xd7a479, 0x74485a);
    for x in [23, 119] {
        s.lantern(x, 15, GOLD, NAVY);
    }
    s.interior_light(45, NAVY, CREAM);
    true
}
