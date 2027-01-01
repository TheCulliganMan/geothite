//! City silhouettes framing the exposed strip along the far bank.
use super::{Scene, WIDTH};

const STEEL: u32 = 0x37455d;
const SUN: u32 = 0xffe9a7;
const COPPER: u32 = 0xb14a39;
const SHADE: u32 = 0x744048;

pub(super) fn downtown(s: &mut Scene, paul: bool) {
    // Distant blocks follow the bend of the Mississippi. Leave a sky gap
    // above the dome and a separate cluster behind the stone arches.
    for x in s.repeats(9) {
        let roof = 22 + (x * 7).rem_euclid(14);
        s.post(x, roof, 8, 40 - roof, 0x8099ae);
        s.post(x + 1, roof, 5, 40 - roof, 0xacc3ca);
        for y in (roof + 2..38).step_by(4) {
            s.span(x + 2, y, 4, 0xcee1d5);
        }
    }
    let towers = if paul {
        [(4, 21, 14), (20, 12, 11), (31, 19, 9), (97, 22, 15), (120, 14, 12), (134, 18, 10)]
    } else {
        [(8, 19, 13), (25, 11, 12), (40, 23, 9), (58, 4, 14), (89, 12, 11), (112, 6, 12)]
    };
    for (x, roof, w) in towers {
        let wall = if paul { 0x885b62 } else { 0x405a80 };
        let face = if paul { 0xc3876e } else { 0x6492a8 };
        s.post(x, roof, w, 36 - roof, wall);
        s.post(x + 1, roof, w - 5, 36 - roof, face);
        s.span(x, roof, w, 0xffdfac);
        for y in (roof + 2..35).step_by(3) {
            for dx in (2..w - 1).step_by(3) {
                let lit = (dx + x * 3 + y * 7) % 5 < 2;
                s.span(x + dx, y, 2, if lit { SUN } else { STEEL });
            }
        }
        if roof < 15 {
            s.post(x + 2, roof - 2, w - 4, 2, wall);
            s.post(x + 3, roof - 4, 1, 4, STEEL);
        }
    }
    if !paul {
        // A stepped glass crown and a gold pointed roof above the mill district.
        for y in 0..10 {
            let w = y * 6 / 10;
            s.span(94 - w, 3 + y, 2 * w + 1, 0xa87563);
            s.span(94 - w, 3 + y, w + 1, SUN);
        }
        for x in s.repeats(7) {
            s.oval(x, 34, 6, 3 + x.rem_euclid(4), 0x39646a);
            s.oval(x + 1, 32, 4, 2, 0x7aa076);
        }
    }
}

pub(super) fn city_room(s: &mut Scene, name: &str) -> bool {
    let paul = name.starts_with("MnStPaul");
    if !paul && !name.starts_with("MnMinneapolis") {
        return false;
    }
    s.sky(super::TimeOfDay::Morning);
    if paul {
        capitol(s);
    } else {
        downtown(s, false);
    }
    let sill = if paul { 49 } else { 37 };
    for x in s.repeats(47) {
        s.post(x, 0, 5, sill, STEEL);
        s.post(x + 1, 0, 1, sill, COPPER);
    }
    s.band(0, 3, STEEL);
    s.band(sill, 4, STEEL);
    s.band(sill + 1, 1, SUN);
    s.boards(sill + 4, if paul { 0xbd855d } else { 0x917269 }, 0xd8a97c, SHADE);
    s.interior_light(sill + 4, STEEL, SUN);
    true
}

pub(super) fn capitol(s: &mut Scene) {
    // Below the opponent's plate (y = 2..31) and left of the front sprite.
    // Leave a strip of bright haze around the lantern and the dome.
    const CENTER: i32 = 66;
    for y in 23..40 {
        s.wash(y, 0, WIDTH, 0xccd4da, (y - 23) * 3);
    }
    s.band(40, 13, 0xbdccd0);
    downtown(s, true);
    for (x, w, roof) in [
        (0, 10, 32),
        (11, 6, 36),
        (16, 8, 29),
        (24, 6, 34),
        (31, 9, 38),
        (39, 5, 41),
        (86, 8, 40),
        (95, 9, 34),
        (104, 5, 37),
        (110, 8, 29),
        (119, 11, 36),
        (130, 7, 31),
        (138, 10, 39),
        (148, 12, 34),
    ] {
        s.post(x, roof, w, 52 - roof, 0x91a8b6);
        s.post(x + 1, roof, w - 3, 52 - roof, 0xacbfca);
        s.span(x + 2, roof - 1, w - 4, 0x91a8b6);
    }
    // The river bluff falls away on either side of the level terrace.
    for x in s.columns() {
        let d = (x - CENTER).abs();
        let rim = 47 + ((d - 14).max(0) / 3).min(9);
        let trees = 47 + Scene::orbit(x / 2, 2).1 + Scene::orbit(x / 5, 3).0;
        s.post(x, trees, 1, 57 - trees, 0x789999);
        s.post(x, rim, 1, 58 - rim, 0x4c8180);
        s.post(x, rim, 1, 2 + (57 - rim) / 2, 0x82af77);
        s.span(x, rim, 1, 0xc1cb89);
    }
    statehouse(s, CENTER);
    for (row, width) in [(47, 15), (48, 11), (49, 9)] {
        s.span(
            CENTER - width / 2,
            row,
            width,
            if row % 2 == 0 { 0x889895 } else { 0xc7c3a1 },
        );
    }

    // Leave a sweep of open lawn between the two banks of trees.
    for (x, y, r) in [
        (27, 49, 5),
        (34, 50, 4),
        (39, 52, 3),
        (43, 50, 3),
        (47, 49, 2),
        (85, 49, 2),
        (89, 51, 3),
        (94, 49, 4),
        (98, 50, 4),
    ] {
        s.oval(x, y, r + 1, r, 0x4c7376);
        s.oval(x + 1, y - 1, r, r - 1, 0x709384);
    }
    for x in s.repeats(4) {
        let h = 2 + (x / 4 * 3).rem_euclid(4) + ((x - CENTER).abs() / 10).min(5);
        s.oval(x, 56, 4, h / 2, 0x416778);
        s.pine(x + 2, 58, h, 0x386073);
    }
    s.band(58, 1, 0x426278);
    for (x, width) in [
        (8, 11),
        (25, 6),
        (40, 14),
        (56, 5),
        (68, 9),
        (82, 6),
        (112, 9),
        (143, 12),
    ] {
        s.span(x, 59, width, 0x83abb0);
    }
}

fn statehouse(s: &mut Scene, x: i32) {
    const MARBLE: u32 = 0xf1e1bd;
    const STONE: u32 = 0xbab3a9;
    const SLATE: u32 = 0x576982;
    const GOLD: u32 = 0xf8cf89;

    // Lantern, ribbed marble cupola and the narrow drum beneath it.
    s.post(x - 1, 13, 3, 7, SLATE);
    s.post(x, 12, 1, 7, GOLD);
    s.glint(x, 12, 1, SUN);
    for y in 0_i32..12 {
        let r = (144 - (11 - y) * (11 - y)).isqrt();
        s.span(x - r, 19 + y, 2 * r + 1, SLATE);
        s.span(x - r + 2, 19 + y, r * 2 - 2, STONE);
        s.span(x, 19 + y, r, MARBLE);
        for dx in [-2, -1, 1, 2] {
            s.span(x + dx * r / 3, 19 + y, 1, if dx < 0 { SLATE } else { GOLD });
        }
    }
    s.post(x - 11, 31, 23, 9, SLATE);
    for dx in (-10..11).step_by(3) {
        s.post(x + dx, 31, 2, 8, MARBLE);
    }
    s.span(x - 13, 30, 27, MARBLE);
    s.span(x - 13, 32, 27, GOLD);
    s.span(x - 13, 39, 27, MARBLE);
    s.post(x - 12, 40, 25, 3, SLATE);
    s.span(x - 11, 41, 23, MARBLE);

    // Recessed wings and projecting end pavilions flank the central portico.
    for left in [x - 18, x + 6] {
        s.post(left, 43, 13, 4, STONE);
        s.span(left, 42, 13, SLATE);
        s.span(left, 43, 13, MARBLE);
        for dx in [1, 4, 7, 10] {
            s.post(left + dx, 44, 1, 2, SLATE);
        }
    }
    for center in [x - 16, x + 16] {
        s.span(center - 1, 41, 3, SLATE);
        s.post(center - 2, 43, 5, 4, MARBLE);
        s.post(center - 1, 44, 3, 3, SLATE);
        s.post(center, 44, 1, 2, GOLD);
    }
    s.post(x - 6, 43, 13, 4, SLATE);
    s.span(x - 2, 42, 5, STONE);
    s.span(x - 5, 43, 11, MARBLE);
    s.span(x - 1, 42, 3, GOLD);
    for dx in [-5, -3, -1, 1, 3, 5] {
        s.post(x + dx, 44, 1, 3, MARBLE);
    }
    s.span(x, 45, 1, GOLD);
}

pub(super) fn bluff(s: &mut Scene) {
    for x in s.columns() {
        let base = 20 + (x - 64).abs() / 3;
        let top = base.min(32 + x.rem_euclid(19) / 5);
        s.post(x, top, 1, 39 - top, 0x467569);
        s.span(x, top, 1, 0x84a65f);
        for y in top + 3..38 {
            if (34..86).contains(&x) {
                s.span(
                    x,
                    y,
                    1,
                    [0xaa6550, 0xbe7756, 0xde9f67, 0x904f4b][((y + x / 10) / 3 % 4) as usize],
                );
            }
        }
    }
    for y in 9..29 {
        let w = 4 + y / 8;
        s.span(64 - w, y, w * 2, 0x754955);
        s.span(64 - w, y, w + 2, 0xc37451);
        s.span(64 - w, y, 2, 0xffca7a);
        if y % 5 == 0 {
            s.span(59, y, 6, 0x90473e);
        }
    }
    for x in s.repeats(4) {
        s.pine(x, 42, 5 + x.rem_euclid(8), 0x204f50);
    }
    s.span(38, 44, 38, 0xc9dfad);
}

pub(super) fn harbor(s: &mut Scene) {
    for x in [24, 81] {
        s.post(x, 11, 10, 32, STEEL);
        s.post(x + 2, 12, 6, 28, 0x88a5a9);
        for y in 0..27 {
            let t = (y % 12 - 6_i32).abs();
            s.span(x + 1 + t, y + 13, 2, STEEL);
            s.span(x + 7 - t, y + 13, 1, SUN);
        }
        s.post(x - 1, 10, 12, 3, STEEL);
        s.span(x, 10, 9, 0xd2ece0);
        s.span(x + 3, 9, 3, 0xffbb50);
        s.post(x - 2, 40, 14, 4, 0x514355);
    }
    for y in [14, 30] {
        s.span(32, y, 52, STEEL);
        s.span(32, y + 5, 52, STEEL);
        for x in 32..84 {
            s.span(x, y + (x % 10 - 5_i32).abs(), 1, STEEL);
        }
    }
    s.post(52, 27, 11, 8, COPPER);
    for x in [53, 56, 59] {
        s.post(x, 28, 2, 4, SUN);
    }
    // A laker with an aft stack and high forward wheelhouse.
    let u = 38;
    s.post(u + 2, 36, 7, 6, STEEL);
    s.post(u + 3, 36, 5, 4, SUN);
    s.post(u + 28, 38, 8, 4, SUN);
    s.post(u + 30, 35, 3, 4, COPPER);
    s.span(u, 41, 38, STEEL);
    for i in 0..3 {
        s.span(u + i, 42 + i, 38 - 2 * i, COPPER);
    }
    s.span(u + 3 + s.drift(3), 46, 29, 0xffda92);
}

pub(super) fn marais(s: &mut Scene) {
    // Low breakwater and two wind-filled sails below the ridgeline.
    for x in 0..51 {
        s.post(x, 38 + x % 3, 1, 5, STEEL);
    }
    for (x, y, h) in [(58, 46, 16), (81, 42, 25)] {
        s.post(x, y - h, 1, h, STEEL);
        for i in 1..h - 3 {
            let w = i / 2;
            s.span(x - w - 1, y - h + i, w, SUN);
            s.span(
                x + 2,
                y - h + i,
                w * 2 / 3,
                if i % 8 < 3 { COPPER } else { 0xfffbee },
            );
        }
        for j in 0..3 {
            s.span(
                x - h / 2 + j,
                y - 2 + j,
                h - 2 * j,
                if j == 1 { COPPER } else { STEEL },
            );
        }
        s.span(x - h / 2 + s.drift(y), y + 2, h, 0xdde8be);
    }
}

pub(super) fn mill(s: &mut Scene) {
    s.post(0, 39, 109, 4, STEEL);
    for x in (0..110).step_by(10) {
        s.post(x, 40, 3, 6, SHADE);
        s.span(x, 40, 3, SUN);
    }
    for (x, h) in [(28, 20), (44, 31), (51, 24)] {
        s.post(x, 39 - h, 5, h, SHADE);
        s.post(x, 39 - h, 2, h, COPPER);
        s.post(x - 1, 39 - h, 7, 2, STEEL);
        s.post(x, 43 - h, 5, 3, SUN);
    }
    for x in [21, 40, 59, 78] {
        s.post(x, 26, 19, 16, COPPER);
        for i in 0..8 {
            s.span(x + i, 26 - i, 19 - i, SHADE);
            s.span(x + i, 25 - i, 1, SUN);
        }
        for u in [2, 7, 12] {
            s.post(x + u, 29, 4, 11, STEEL);
            s.post(x + u, 30, 3, 5, SUN);
            s.span(x + u, 32, 3, SHADE);
        }
        s.span(x, 40, 19, SHADE);
        s.span(x + 2 + s.drift(x), 44, 8, 0xffce8b);
    }
}

pub(super) fn tower(s: &mut Scene) {
    s.oval(66, 41, 52, 5, 0x305753);
    s.oval(66, 40, 48, 4, 0x6b8e54);
    for x in [32, 44, 86, 96] {
        s.post(x, 34, 10, 7, 0xf5d686);
        s.post(x + 5, 36, 3, 5, STEEL);
        for h in 0..5 {
            s.span(x + h - 1, 34 - h, 12 - h * 2, COPPER);
        }
    }
    for x in [57, 67, 77] {
        s.post(x, 26, 5, 16, STEEL);
        s.post(x, 28, 3, 14, 0xe2c393);
    }
    s.post(55, 15, 29, 14, 0xa87565);
    s.post(56, 15, 21, 12, 0xe2c393);
    for y in 0..10 {
        let w = 2 + y * 3 / 2;
        s.span(69 - w, 6 + y, 2 * w + 1, 0x255f74);
        s.span(69 - w, 6 + y, w, 0x42b3a3);
    }
    s.oval(68, 22, 5, 5, STEEL);
    s.oval(68, 22, 4, 4, SUN);
    s.post(68, 19, 1, 4, STEEL);
    s.span(68, 22, 3, STEEL);
    for x in (21..90).step_by(5) {
        s.pine(x, 44, 4 + x % 6, 0x2f6558);
    }
}
