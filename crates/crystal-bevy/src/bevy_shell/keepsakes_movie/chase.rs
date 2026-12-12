//! Track the three starters as they clear a fallen birch on the Winona trail.

use image::{Rgba, RgbaImage};

use super::super::keepsakes_lake::{Ink, PINE, bar, put};
use super::super::{keepsakes_runners, keepsakes_sunset, northstar_shore};

const CREAM: Ink = Rgba([255, 239, 181, 255]);
const GOLD: Ink = Rgba([255, 198, 82, 255]);
const RUSSET: Ink = Rgba([189, 82, 49, 255]);
const BARK: Ink = Rgba([90, 49, 66, 255]);
const SHADE: Ink = Rgba([24, 33, 57, 255]);
const LEAF: Ink = Rgba([33, 82, 74, 255]);

/// Track the party continuously through the cut to ice. The trunk and the
/// path use the same camera position as each planted paw.
fn tracking(t: i32) -> (i32, i32) {
    let pan = if t < 80 { t * t / 160 } else { t - 40 };
    let lead = if t < 80 {
        2 * t - pan - 21
    } else {
        124 - ((130 - t).max(0).pow(2) + 50) / 100
    };
    (pan, lead)
}

pub(super) fn draw(out: &mut RgbaImage, age: u32, runners: Option<&keepsakes_runners::Runners>) {
    use keepsakes_runners::{Runner, Step};
    let t = age as i32;
    let (pan, lead) = tracking(t);
    keepsakes_sunset::draw(out, pan as u32);
    if runners.is_some() {
        northstar_shore::river(out);
    }
    flock(out, t);
    let log = 252 - pan;
    birch(out, log);
    for (runner, gap) in [
        (Runner::Kindlit, 0),
        (Runner::Birchit, 44),
        (Runner::Pouchid, 88),
    ] {
        let x = lead - gap;
        let distance = x - log;
        scatter(out, log - 24, distance + 24, false);
        scatter(out, log + 24, distance - 24, true);
        Step::at(runner, distance).draw_on(out, x, runners);
    }
    reeds(out, pan * 2);
    canopy(out, pan * 2);
}

fn flock(out: &mut RgbaImage, t: i32) {
    for (i, (dx, dy)) in [(0, 0), (13, -6), (22, 3), (37, 7), (50, 10)]
        .into_iter()
        .enumerate()
    {
        let x = 190 + dx - t * 2 / 3;
        let y = 36 + dy - t / 19;
        let phase = (t as usize / 5 + 3 * i) % 8;
        let wing = [-4, -3, -1, 1, 3, 2, 0, -2][phase];
        bar(out, x - 2, y, 5, PINE);
        bar(out, x - 4, y - 1, 3, PINE);
        bar(out, x - 1, y + 1, 2, PINE);
        for d in 1..=4 {
            put(out, x + d, y + wing * d / 4, PINE);
            put(out, x - d, y + wing * d / 4, PINE);
        }
    }
}

fn birch(out: &mut RgbaImage, x: i32) {
    bar(out, x - 13, 121, 23, BARK);
    for j in 0..9 {
        let dx = x - 2 - j;
        bar(out, dx - 2, 117 - j, 6, BARK);
        bar(out, dx, 117 - j, 3, CREAM);
    }
    for j in 0..5 {
        bar(out, x - 7 + j / 2, 112 - j, 3, BARK);
        put(out, x - 6 + j / 2, 112 - j, GOLD);
    }
    // Peeling paper bark with dark horizontal scars and a ring of heartwood.
    for (row, strip) in [
        "...##############",
        ".##wwwwwwwwwwwwhw#",
        "#wwwwbwwwwwwwwbbb##",
        "#wwwwbwwwbwwwbgggh#",
        "#hhhhwwwwbwwwbgbgh#",
        "#bhhhhhhhbhhhbgggh#",
        ".#bbbbbbbbbbbbbbb#",
        "..###############",
    ]
    .iter()
    .enumerate()
    {
        for (column, mark) in strip.bytes().enumerate() {
            let ink = match mark {
                b'#' => SHADE,
                b'w' => CREAM,
                b'h' => Rgba([214, 148, 107, 255]),
                b'b' => BARK,
                b'g' => GOLD,
                _ => continue,
            };
            put(out, x - 9 + column as i32, 113 + row as i32, ink);
        }
    }
}

// Dust, gravel and a tumbling leaf originate at each paw strike. Follow
// the trail after the runner has passed so the plume can drift behind it.
fn scatter(out: &mut RgbaImage, x: i32, age: i32, landing: bool) {
    if !(0..32).contains(&age) {
        return;
    }
    for (i, (speed, peak, duration)) in [(3, 5, 19), (6, 9, 26), (1, 4, 12), (5, 3, 15)]
        .into_iter()
        .enumerate()
    {
        if age >= duration {
            continue;
        }
        let px = x - 5 - age * speed / 8;
        let y = 120 - 4 * peak * age * (duration - age) / (duration * duration);
        let r = (duration - age) / 8;
        bar(
            out,
            px - r,
            y,
            2 * r + 1,
            if i.is_multiple_of(2) { CREAM } else { GOLD },
        );
        if r > 0 {
            bar(out, px - r + 1, y - 1, r, CREAM);
        }
    }
    if landing {
        let px = x - 7 - age / 2;
        let y = 120 - age * (32 - age) / 15;
        let tilt = [1, 0, -1, -1, 0, 1][age as usize / 4 % 6];
        bar(out, px - 1, y, 4, RUSSET);
        bar(out, px - 2, y - tilt, 3, GOLD);
        put(out, px + 2, y + tilt, BARK);
        put(out, px + 3, y + tilt * 2, BARK);
    }
}

// Near-bank cattails pass at twice the speed of the trail. Leave the
// runners' heads clear even when a stem briefly crosses their footsteps.
fn reeds(out: &mut RgbaImage, scroll: i32) {
    for (world, height, lean) in [
        (49, 29, -1),
        (59, 19, 1),
        (218, 21, -1),
        (352, 24, 1),
        (361, 18, -1),
        (531, 29, -1),
        (552, 20, 1),
        (713, 30, -1),
        (726, 26, 1),
    ] {
        let x = world - scroll;
        if !(-16..176).contains(&x) {
            continue;
        }
        for i in 0..height {
            let stem = x + lean * i / 6;
            let y = 143 - i;
            if (height - 10..height - 1).contains(&i) {
                bar(out, stem - 1, y, 4, SHADE);
                bar(out, stem, y, 2, BARK);
                if i >= height - 4 {
                    put(out, stem + 1, y, RUSSET);
                }
            } else {
                bar(out, stem, y, 2, SHADE);
            }
            for side in [-1, 1] {
                if i < 16 + side * 3 {
                    let blade = x + side * (i * i / 26);
                    bar(out, blade - 1, y, 4 - i / 6, SHADE);
                    if i < 14 {
                        put(out, blade, y, LEAF);
                    }
                }
            }
        }
    }
}

// Two gaps in the overhead foliage open onto the bluffs. Keep the central
// jumps in clear sky and reserve the long bottom edge for the birds.
fn canopy(out: &mut RgbaImage, scroll: i32) {
    const PLUM: Ink = Rgba([74, 41, 74, 255]);
    const WINE: Ink = Rgba([140, 57, 82, 255]);
    const COPPER: Ink = Rgba([206, 74, 66, 255]);
    for x in [58 - scroll, 659 - scroll] {
        if !(-60..220).contains(&x) {
            continue;
        }
        for i in -40..42 {
            let y = (i + 40) / 7;
            for j in 0..=(42 - i) / 14 {
                put(out, x + i, y + j, PLUM);
            }
        }
        // Offset leaf groups catch a sliver of light underneath each bough.
        for (offset, y, count) in [(-36, 3, 5), (-15, 1, 6), (5, 5, 5), (23, 8, 3), (40, 10, 3)] {
            let cx = x + offset;
            for i in 0..count {
                let px = cx + (i % 3 - 1) * 7;
                let py = y - (i / 3) * 6 + [0, 2, -1][i as usize % 3];
                for (row, radius) in [3, 5, 5, 4, 3, 1].into_iter().enumerate() {
                    let ink = match row {
                        0..=2 => PLUM,
                        3..=4 => WINE,
                        _ => COPPER,
                    };
                    bar(
                        out,
                        px - radius + row as i32 / 2,
                        py + row as i32,
                        radius * 2,
                        ink,
                    );
                }
            }
        }
    }
}
