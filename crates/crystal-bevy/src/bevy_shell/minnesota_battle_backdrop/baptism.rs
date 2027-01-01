//! Baptism River from Ryan's porch. The falls are framed in the narrow
//! strip between the HP panel and the far portrait. The plinths use the
//! normal foot anchors, including in a paired match.
mod porch;

use crystal_runtime::RuntimeShellSnapshot;

use super::{Ink, Scene, WIDTH};
use crate::bevy_shell::{RuntimeBattleKind, northstar_battle_motion::Impact};

pub(super) const HOUSE: &str = "MnRyansHouse";
pub(super) const FINAL: &str = "MN_RYAN_FINAL";
const STONE: Ink = 0x20203e;
const RIVER: Ink = 0x134062;
const SPRAY: Ink = 0xd1fff2;
const ICE: Ink = 0x61ebda;
const GOLD: Ink = 0xffc069;

pub(super) fn venue(snapshot: &RuntimeShellSnapshot) -> bool {
    snapshot.overworld.map_name == HOUSE
        || snapshot.battle.as_ref().is_some_and(
            |b| matches!(&b.kind,RuntimeBattleKind::Trainer{trainer_id,..} if trainer_id==FINAL),
        )
}

pub(super) fn paint(s: &mut Scene, doubles: bool) {
    sky(s);
    gorge(s);
    plunge_pool(s);
    chute(s, 43, 28, 8, 44, -1);
    chute(s, 60, 25, 11, 45, -1);
    chute(s, 73, 19, 19, 46, 1);
    chute(s, 95, 25, 5, 44, 1);
    mist(s);
    porch::draw(s, doubles);
}

fn sky(s: &mut Scene) {
    s.band(0, 32, 0x14183e);
    for y in 0..32 {
        s.wash(y, 0, WIDTH, 0x934c94, y * 3 / 4);
    }
    let t = s.1;
    // Two curtains, a broad green fold with a violet hem, and a slower
    // blue sheet behind it. The fingers stretch independently of the crest.
    for x in s.columns() {
        let a = Scene::orbit(x / 6 + t / 5, 6).1;
        let b = Scene::orbit(x / 3 - t / 3, 4).1;
        let y = 13 + a + b;
        for j in 0..9 {
            s.wash(9 - a / 2 - j, x, 1, 0x4878e1, 18 - j * 2);
        }
        let len = 10 + Scene::orbit(x + t / 4, 4).1 + (11 * x).rem_euclid(5);
        for j in 0..len {
            let tone = if j < 3 { 0x68ffd8 } else { 0x24bdc8 };
            s.wash(y - j, x, 1, tone, (len - j) * 24 / len);
        }
        s.wash(y + 1, x, 1, 0xc298e7, 13);
        s.wash(y + 2, x, 1, 0x985ae1, 6);
    }
    for i in 0..33 {
        let x = (i * 67 + 19) % WIDTH;
        let y = (i * 11 + 7) % 20;
        let bright = (t + i * 29) % 57;
        if bright < 8 {
            s.glint(x, y, 1, 0x94f5e9);
        } else {
            s.span(x, y, 1, 0x91b3e1);
        }
    }
    // The North Star sits directly over the head of the biggest drop.
    let glow = Scene::orbit(t / 2, 2).0;
    for row in -7_i32..=7 {
        let r = (49 - row * row).isqrt();
        s.wash(8 + row, 86 - r, 2 * r + 1, 0xffe287, 6 + glow);
    }
    s.glint(86, 8, 3, 0xffeec2);
    s.post(86, 3, 1, 11, 0xffefbc);
    s.glint(86, 8, 1, 0xfffff6);
    // A short occasional meteor crosses the upper opening and extinguishes.
    let f = t % 150;
    if (8..28).contains(&f) {
        let x = 119 - 2 * f;
        let y = f / 2;
        for i in 0..6 {
            s.wash(y - i / 2, x + 2 * i, 2, SPRAY, (6 - i) * (28 - f).min(5));
        }
    }
}

fn gorge(s: &mut Scene) {
    for x in s.columns() {
        let y = 16 + Scene::orbit(x / 4, 4).0 + (x - 82).abs().min(20) / 7;
        s.post(x, y, 1, 44 - y, 0x354073);
    }
    for i in 0..37 {
        let x = i * 43 % 165;
        let h = 5 + (19 * i + 3) % 11;
        s.pine(x, 28, h, 0x1e3559);
    }
    // Basalt shelves are cut through the rock rather than floating in
    // front of the river. Individual faces catch the light off the falls.
    for x in s.columns() {
        let shelf = match x {
            ..=14 => 22,
            15..=26 => 27,
            27..=35 => 19,
            36..=55 => 27,
            56..=62 => 24,
            63..=69 => 23,
            70..=74 => 20,
            75..=90 => 19,
            91..=96 => 22,
            97..=109 => 24,
            110..=122 => 20,
            123..=130 => 25,
            _ => 20,
        };
        let cap = shelf + (x / 4).rem_euclid(2);
        let shade = match (x * 7 / 23).rem_euclid(4) {
            0 => 0x40395d,
            1 => 0x2a2b52,
            2 => 0x34497a,
            _ => STONE,
        };
        s.post(x, cap, 1, 45 - cap, shade);
        s.post(x, cap, 1, 2, 0x3c7a86);
        if x % 7 == 0 {
            s.post(x, cap + 3, 1, 11, STONE);
        }
        if x.rem_euclid(11) < 4 {
            s.span(x, cap, 1, 0x74a998);
        }
        if x.rem_euclid(6) == 3 {
            s.span(x, cap + 4, 1, 0x71739a);
        }
    }
    for (x, y, h) in [
        (7, 27, 17),
        (16, 30, 15),
        (27, 24, 20),
        (33, 23, 16),
        (40, 29, 17),
        (52, 29, 11),
        (57, 26, 15),
        (69, 24, 9),
        (98, 26, 14),
        (106, 26, 22),
        (113, 23, 19),
        (127, 27, 11),
        (141, 24, 19),
        (150, 31, 21),
    ] {
        s.pine(x - 1, y, h, 0x217074);
        s.pine(x, y, h, 0x112944);
        s.post(x, y - 4, 1, 7, STONE);
    }
    for (x, y, w) in [
        (9, 38, 21),
        (29, 34, 13),
        (36, 39, 18),
        (54, 35, 8),
        (66, 31, 11),
        (91, 34, 10),
        (99, 38, 18),
        (115, 31, 28),
        (128, 40, 32),
    ] {
        for i in 0..45 - y {
            s.span(
                x - i / 3,
                y + i,
                w + i / 2,
                if i == 0 { 0x416688 } else { STONE },
            );
        }
        s.span(x + 1, y, w / 2, 0x75a7a9);
        s.span(x + 2, y + 2, w - 5, 0x494564);
    }
}

fn plunge_pool(s: &mut Scene) {
    s.band(43, 18, RIVER);
    for y in 43..61 {
        s.wash(y, 0, WIDTH, 0x12243c, (y - 43) * 2);
        let center = 82 + s.drift(y);
        let r = 14 + (y - 43) * 2;
        s.wash(y, center - r, 2 * r, 0x28ede0, 18 - (y - 43));
        s.wash(y, center - 4, 8, 0xeaffce, 12 - (y - 43) / 2);
    }
    for i in 0..57 {
        let x = (i * 61 + s.1 / 2) % 172 - 6;
        let y = 44 + (i * 13) % 16;
        let pulse = (i * 27 + s.1) % 25;
        s.wash(y, x, 2 + i % 7, SPRAY, (12 - pulse).abs());
    }
}

fn chute(s: &mut Scene, x: i32, top: i32, width: i32, foot: i32, lean: i32) {
    let t = s.1;
    let h = foot - top;
    for row in 0..h {
        let bend = lean * row * row / (h * 9);
        let spread = row * row / (h * 12);
        let left = x + bend - spread;
        let right = x + width + bend + spread;
        for u in left..right {
            // A highlight accelerates below the lip. Sample by inverse fall
            // time so fine streaks get longer as the water picks up speed.
            let age = ((row + 1) * 32).isqrt();
            let lane = u - bend - x;
            let stream = (lane * 17 + lane.div_euclid(3) * 5).rem_euclid(9);
            let streak = (age + stream * 3 - t * 2).rem_euclid(19);
            let ink = if row < 2 || streak < 2 && stream < 5 {
                SPRAY
            } else if stream < 2 || streak < 5 {
                ICE
            } else if stream < 6 {
                0x349ec0
            } else {
                0x2369a4
            };
            s.span(u, top + row, 1, ink);
        }
        s.span(left, top + row, 1, 0x4498c1);
        s.span(right - 1, top + row, 1, 0x78e5de);
    }
    s.span(x - 1, top - 1, width + 1, ICE);
    s.span(x, top - 2, width / 2, 0x54abca);
    let x = x + lean * (h / 9);
    for i in 0..=width / 3 {
        let u = x + i * 3;
        let r = 2 + (u + t / 3) % 3;
        s.oval(u, foot + 1, r + 2, 2, 0x40b8c5);
        s.oval(u, foot - 1, r, 2, 0x9ff7e6);
        s.span(u - r + 1, foot - 3, r + 1, SPRAY);
    }
}

fn mist(s: &mut Scene) {
    let t = s.1;
    for i in 0..29 {
        let age = (i * 13 + t) % 18;
        let x = 49 + i * 17 % 51 + (age - 9) / 3;
        let y = 46 - age * (17 - age) / (7 + i % 6);
        if age < 12 {
            s.span(x, y, 1, SPRAY);
        }
        if i % 3 == 0 {
            s.wash(46 - age / 4, x - age / 2, 5 + age, SPRAY, 12 - age / 2);
        }
    }
    for i in 0..8 {
        let age = (i * 17 + t) % 36;
        let x = 43 + i * 41 % 64 + s.drift(i);
        let y = 47 + age / 4;
        s.wash(y, x - age / 4, 3 + age / 2, SPRAY, 18 - age / 2);
    }
}

/// An impact sends its own move color down the falls into the brass inlay.
/// The hit is sampled from the move VM, so a miss cannot trigger a response.
pub(super) fn impact(s: &mut Scene, hit: Impact, target: (i32, i32)) {
    let age = i32::from(hit.age);
    let [_, mid, rim] = hit.element.colors();
    let strength = if hit.strong { 16 } else { 9 };
    let y = 19 + age * 3;
    for j in -4_i32..=4 {
        s.wash(y + j, 73 + (age / 4), 19, mid, strength - 2 * j.abs());
    }
    let r = age * 3;
    let base = if target.1 < 50 { 54 } else { 94 };
    for dx in -r..=r {
        let h = (r * r - dx * dx).isqrt() / 4;
        for row in [base - h, base + h] {
            s.wash(row, target.0 + dx, 1, rim, 24 - 2 * age);
        }
    }
}
