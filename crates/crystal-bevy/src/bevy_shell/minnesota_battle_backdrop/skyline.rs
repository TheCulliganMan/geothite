//! City silhouettes framing the exposed strip along the far bank.
use super::{Scene, WIDTH};

const STEEL: u32 = 0x37455d;
const SUN: u32 = 0xffe9a7;
const COPPER: u32 = 0xb14a39;
const SHADE: u32 = 0x744048;

pub(super) fn capitol(s: &mut Scene) {
    // Terraced river bluff and flanking office buildings.
    for (x, w, h) in [(4, 14, 8), (19, 18, 16), (118, 16, 18), (134, 12, 11)] {
        s.post(x, 40 - h, w, h, STEEL);
        s.post(x + 1, 40 - h, w - 5, h, 0x738791);
        for y in (41 - h..39).step_by(4) {
            for u in (x + 2..x + w - 2).step_by(4) {
                s.span(u, y, 2, 0xffd7a4);
            }
        }
    }
    // The dome rises over the steps, with a golden quadriga above the portico.
    s.oval(74, 26, 14, 16, 0xa68989);
    s.oval(72, 26, 12, 16, 0xf9dcae);
    for dx in [-8, -4, 3, 8] {
        for j in 0..13 {
            s.span(74 + dx * (j + 5) / 18, 12 + j, 1, 0xbba0a0);
        }
    }
    s.post(71, 5, 7, 8, STEEL);
    s.post(72, 5, 4, 8, SUN);
    s.post(74, 1, 1, 5, STEEL);
    s.band(39, 5, 0x42615f);
    s.band(43, 1, 0xa48d74);
    for x in (1..WIDTH).step_by(5) {
        s.oval(x, 39, 4, 2 + x % 3, 0x396554);
        s.oval(x - 1, 38, 3, 1 + x % 3, 0x698857);
    }
    s.post(33, 28, 92, 12, 0x986f68);
    for x in (34..122).step_by(5) {
        s.post(x, 29, 3, 10, 0xffebcc);
        s.post(x, 29, 1, 10, 0xc88b68);
    }
    for i in 0..8 {
        s.span(
            74 - 3 * i,
            21 + i,
            i * 6 + 1,
            if i == 7 { SHADE } else { 0xefd4a8 },
        );
    }
    for u in [68, 72, 76, 80] {
        s.oval(u, 27, 2, 1, 0xf69d3f);
        s.span(u + 1, 25, 2, SUN);
    }
    for i in 0..4 {
        s.span(
            55 - i * 2,
            39 + i,
            40 + i * 4,
            if i % 2 == 0 { 0xf3ceaa } else { 0x9d766d },
        );
    }
}

pub(super) fn bluff(s: &mut Scene) {
    for x in 0..WIDTH {
        let base = 20 + (x - 64).abs() / 3;
        let top = base.min(32 + (x % 19) / 5);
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
    for x in (0..WIDTH).step_by(4) {
        s.pine(x, 42, 5 + x % 8, 0x204f50);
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
