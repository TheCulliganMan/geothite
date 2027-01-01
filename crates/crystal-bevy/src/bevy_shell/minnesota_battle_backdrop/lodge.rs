//! Cedar skyline outside Mothlight and the hearth beneath the guest loft.
use super::{Scene, soudan};

const NIGHT: u32 = 0x211f3e;
const FIR: u32 = 0x315065;
const BEAM: u32 = 0x492d40;
const CEDAR: u32 = 0x80434a;
const PINE: u32 = 0x31575b;
const BRASS: u32 = 0xd68248;
const HONEY: u32 = 0xffcf75;
const IVORY: u32 = 0xffefb2;

pub(super) fn interior(name: &str) -> bool {
    matches!(name, "MnMothlightLodge" | "MnMothlightLoft" | "MnSoudanDryHouse")
}

fn moth(s: &mut Scene, x: i32, y: i32) {
    for d in [-1, 1] {
        s.oval(x + d * 6, y - 2, 5, 4, NIGHT);
        s.oval(x + d * 6, y - 2, 4, 3, 0x88d5b6);
        s.oval(x + d * 4, y + 3, 3, 3, 0x539699);
        s.oval(x + d * 6, y - 2, 2, 2, FIR);
        s.span(x + d * 6, y - 3, 1, IVORY);
        s.ray((x + d * 5, y + 4), (x + d * 7, y + 9), 0x96d8ba);
        s.ray((x, y - 3), (x + d * 3, y - 6), HONEY);
    }
    s.post(x - 1, y - 3, 3, 9, NIGHT);
    s.post(x, y - 3, 1, 8, HONEY);
}

pub(super) fn approach(s: &mut Scene, snow: bool) {
    for x in s.repeats(8) {
        let height = 15 + (x * 7).rem_euclid(23);
        s.pine(x, 44, height, PINE);
        if snow {
            s.snow_on_pine(x, 44, height, 0xb8dcdf);
        }
    }
    s.post(41, 28, 60, 18, CEDAR);
    s.post(90, 9, 6, 23, BEAM);
    for y in 0..22 {
        let r = 2 + y * 3 / 2;
        s.span(71 - r, 8 + y, 2 * r + 1, NIGHT);
        s.span(73 - r, 8 + y, 2 * r - 3, if snow { IVORY } else { PINE });
    }
    for x in [45, 54, 82, 91] {
        s.post(x, 31, 6, 11, NIGHT);
        s.post(x + 1, 32, 4, 8, HONEY);
        s.span(x, 36, 6, BEAM);
    }
    s.post(64, 27, 15, 19, BEAM);
    s.post(67, 33, 9, 13, BRASS);
    s.span(37, 45, 68, NIGHT);
    moth(s, 71, 23);
}

pub(super) fn paint(s: &mut Scene, name: &str) -> bool {
    if !interior(name) {
        return false;
    }
    if name == "MnSoudanDryHouse" {
        soudan::dry_house(s);
        return true;
    }
    let loft = name == "MnMothlightLoft";
    s.band(0, 49, CEDAR);
    for y in (0..49).step_by(5) {
        s.band(y, 1, BEAM);
        s.band(y + 1, 1, 0xa75d46);
    }
    for x in s.repeats(40) {
        s.post(x - 3, 0, 7, 49, NIGHT);
        s.post(x - 2, 0, 4, 48, BEAM);
        s.post(x + 1, 0, 1, 47, BRASS);
        s.post(x + 7, 6, 27, 33, BEAM);
        s.post(x + 8, 7, 25, 31, HONEY);
        s.post(x + 9, 8, 23, 29, NIGHT);
        for y in 9..33 {
            s.wash(y, x + 10, 21, 0x7acbce, y - 9);
        }
        s.oval(x + 24, 15, 4, 4, IVORY);
        for dx in [13, 17, 23, 27] {
            s.pine(x + dx, 35, 10 + (x + dx).rem_euclid(10), FIR);
        }
        s.post(x + 20, 8, 1, 29, BEAM);
        s.span(x + 9, 21, 23, BEAM);
        s.span(x + 6, 39, 29, BRASS);
    }
    s.boards(49, 0x93504a, 0xc3754c, BEAM);
    for y in 51..144 {
        let r = 16 + (y - 51) / 2;
        s.span(71 - r, y, r * 2, 0x264653);
        s.span(73 - r, y, r * 2 - 4, 0x447775);
        for d in [-1, 1] {
            s.span(71 + (r - 4) * d, y, 2, if y % 7 < 4 { HONEY } else { CEDAR });
        }
    }
    s.post(49, 0, 45, 49, NIGHT);
    s.post(51, 0, 41, 47, if loft { FIR } else { 0x65404a });
    for row in 0..9 {
        for dx in 0..4 {
            let x = 51 + dx * 10 + row % 2 * 3;
            s.post(x, row * 5, 9, 4, if loft { PINE } else { 0x82504b });
        }
    }
    s.oval(71, 12, 15, 12, BRASS);
    s.oval(71, 12, 14, 11, NIGHT);
    moth(s, 71, 11);
    s.post(46, 24, 51, 4, BEAM);
    s.span(46, 24, 51, BRASS);
    s.post(56, 28, 31, 20, NIGHT);
    if loft {
        for i in 0..10 {
            s.post(57 + i * 3, 31 + i % 4, 2, 14 - i % 4, [BRASS, FIR, CEDAR, HONEY][i as usize % 4]);
        }
    } else {
        for dx in -9_i32..=9 {
            let h = 13 - dx.abs() + s.drift(dx * 2);
            s.post(71 + dx, 45 - h, 1, h, 0xe46438);
            s.post(71 + dx, 47 - h / 2, 1, h / 2, HONEY);
        }
        s.glow(71, 41, 20, 0xff8a30);
        for y in 49..78 {
            s.wash(y, 64 + s.drift(y), 15, HONEY, (78 - y) / 2);
        }
    }
    for x in s.repeats(40).filter(|x| *x != 80) {
        s.lantern(x, 26, BRASS, NIGHT);
        let (dx, dy) = Scene::orbit(s.1 + x, 8);
        let wing = 1 + (s.1 + x).rem_euclid(2);
        s.span(x + dx - wing, 24 + dy, wing * 2 + 1, IVORY);
        s.span(x + dx, 24 + dy, 1, BEAM);
    }
    s.interior_light(49, NIGHT, HONEY);
    true
}
