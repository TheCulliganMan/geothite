use super::super::canvas::{
    Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, mix, wave,
};
use super::super::{Visit, scenery};
use super::districts::PLACES;
use crystal_core::northstar::weather::{Region, Sky};

const COLORS: [[u8; 3]; 8] = [
    [192, 69, 68],
    [61, 118, 94],
    [44, 106, 162],
    [188, 90, 56],
    [145, 78, 137],
    [77, 100, 169],
    [139, 69, 85],
    [30, 124, 134],
];

fn citizen(c: &mut Canvas, x: i32, y: i32, i: usize, t: i32) {
    let coat = COLORS[i % 8];
    let skin = [
        [238, 181, 127],
        [170, 98, 68],
        [255, 209, 166],
        [119, 71, 57],
    ][i % 4];
    let step = wave(t, 9, 2) - 1;
    c.oval(x, y, 5, 1, [60, 53, 74]);
    c.rect(x - 3, y - 3, 2, 3, NIGHT);
    c.rect(x + 1, y - 3, 2, 3, NIGHT);
    c.rect(x - 3 - step, y, 3, 1, NIGHT);
    c.rect(x + 1 + step, y, 3, 1, NIGHT);
    c.rect(x - 4, y - 9, 9, 7, NIGHT);
    c.rect(x - 3, y - 8, 7, 5, coat);
    c.rect(x - 2, y - 8, 1, 5, mix(coat, PAPER, 1, 2));
    c.rect(x - 4, y - 6 + step, 2, 2, skin);
    c.rect(x + 4, y - 6 - step, 2, 2, skin);
    c.rect(x - 3, y - 14, 7, 6, NIGHT);
    c.rect(x - 2, y - 13, 5, 5, skin);
    c.rect(x - 2, y - 11, 1, 2, NIGHT);
    c.rect(x + 1, y - 11, 1, 2, NIGHT);
    c.rect(x - 3, y - 15, 7, 3, coat);
    c.rect(x - 4, y - 13, 9, 1, if i % 2 == 0 { PAPER } else { GOLD });
    if i % 3 == 0 {
        c.oval(x, y - 16, 1, 1, PAPER);
    }
}

pub(super) fn panorama(
    c: &mut Canvas,
    v: &Visit,
    sky: Sky,
    i: usize,
    door: usize,
    shift: usize,
    show: bool,
) {
    let t = v.time();
    scenery::shore(c, sky, t);
    let night = sky.night();
    let masonry = if night { [58, 53, 80] } else { [154, 102, 87] };
    let window = if night { GOLD } else { [117, 174, 189] };
    let ornate = matches!(sky.region, Region::Cities | Region::Range);
    for j in 0..4 {
        let x = 40 * j + 1;
        let y = 44 - ((i as i32 + 3 * j) % 4) * 3;
        let paint = COLORS[(i + j as usize) % 8];
        let roof = mix(paint, NIGHT, 1, 3);
        let wall = mix(paint, if night { NAVY } else { PAPER }, 2, 3);
        c.rect(x, y, 38, 75 - y, NIGHT);
        c.rect(x + 2, y, 34, 74 - y, wall);
        if ornate || (i + j as usize) % 3 == 0 {
            c.rect(x - 1, y - 3, 40, 5, NIGHT);
            c.rect(x, y - 2, 38, 2, paint);
            for k in 0..5 {
                c.rect(x + 3 + k * 7, y - 6, 4, 4, roof);
            }
        } else {
            c.rect(x + 7, y - 7, 4, 7, masonry);
            for r in 0..10 {
                c.rect(
                    x + 18 - r * 2,
                    y - 9 + r,
                    4 * r + 2,
                    1,
                    if r % 3 == 0 { roof } else { paint },
                );
            }
            c.rect(x - 1, y, 40, 2, NIGHT);
            c.rect(x, y, 38, 1, if sky.depth > 0 { PAPER } else { GOLD });
        }
        for k in 0..2 {
            let xx = x + 5 + 18 * k;
            c.rect(xx - 1, y + 3, 11, 10, masonry);
            c.rect(xx, y + 4, 9, 7, NIGHT);
            for w in 0..2 {
                c.rect(
                    xx + 1 + w * 4,
                    y + 5,
                    3,
                    5,
                    if night && (j + k + shift as i32) % 2 == 0 {
                        NAVY
                    } else {
                        window
                    },
                );
            }
            c.rect(xx - 1, y + 12, 11, 1, PAPER);
        }
        c.rect(x + 4, 57, 30, 17, NIGHT);
        if shift != 0 || j == 0 {
            for k in 0..3 {
                c.rect(
                    x + 6 + 10 * k,
                    59,
                    7,
                    9,
                    if j == 0 && shift == 5 { SEA } else { window },
                );
                c.rect(x + 6 + 10 * k, 60, 2, 4, if night { PAPER } else { SKY });
            }
            c.rect(x + 15, 61, 9, 13, roof);
            c.rect(x + 17, 63, 5, 4, window);
            c.dot(x + 22, 69, GOLD);
        } else {
            for k in 0..6 {
                c.rect(x + 5, 60 + k * 2, 28, 1, SEA);
            }
        }
        for k in 0..8 {
            let color = if k % 2 == 0 { paint } else { PAPER };
            c.rect(x - 1 + 5 * k, 53, 5, 6, color);
            c.oval(x + 1 + 5 * k, 59, 2, 1, color);
        }
        c.rect(x + 3, 52, 31, 1, NIGHT);
    }
    c.rect(
        0,
        74,
        160,
        22,
        if night { [58, 61, 90] } else { [171, 139, 117] },
    );
    for y in 0..4 {
        c.rect(0, 74 + y * 6, 160, 1, masonry);
        for x in 0..14 {
            c.rect(x * 13 + (y % 2) * 6, 74 + y * 6, 1, 6, masonry);
        }
    }
    for x in (0..160).step_by(2) {
        let y = 17 + wave(x, 40, 7);
        c.rect(x, y, 2, 1, NIGHT);
        if x % 8 == 0 {
            let lamp = if (x / 8 + t / 22) % 3 == 0 {
                GOLD
            } else if x % 16 == 0 {
                MINT
            } else {
                RED
            };
            c.oval(x, y + 3, 2, 2, NIGHT);
            c.oval(x, y + 3, 1, 2, if night || show { lamp } else { PAPER });
        }
    }
    for x in [0, 40, 80, 120, 159] {
        c.rect(x, 57, 2, 21, NIGHT);
        c.oval(x + 1, 55, 3, 4, NIGHT);
        c.rect(x, 53, 3, 5, if night { GOLD } else { PAPER });
        if night {
            c.oval(x + 1, 55, 1, 1, WHITE);
        }
    }
    let host = [16, 56, 20, 96, 135, 57][shift];
    let hx = host + wave(t, 43, 6) - 3;
    citizen(c, hx, 80, i, t / 3);
    let mon = PLACES[i].partner;
    c.walker(v.art.get(mon, false), hx + 13, 82, 1, 2, t / 10);
    for j in 0..[1, 3, 4, 3, 5, 2][shift] {
        let time = t + 31 * j;
        let x = wave(time / 2 + 24 * j, 160, 176) - 8;
        citizen(c, x, 86 + (j % 3) * 3, i + j as usize + 2, time);
    }
    scenery::air(c, sky, t);
    let x = 20 + 40 * door as i32;
    let y = 39 - wave(t, 19, 2);
    c.frame(x - 7, y - 8, 15, 12, GOLD, NIGHT);
    c.star(x, y - 3, 3, GOLD);
    for j in 0..5 {
        c.rect(x - 4 + j, y + 4 + j, 9 - 2 * j, 1, GOLD);
    }
}

pub(super) fn plate(c: &mut Canvas, i: usize) {
    c.oval(80, 84, 27, 9, NIGHT);
    c.oval(80, 82, 26, 9, SKY);
    c.oval(80, 81, 24, 8, PAPER);
    for j in 0..4 {
        let x = 65 + 10 * j;
        let y = 80 + (i as i32 + 3 * j) % 4;
        c.oval(x, y, 5, 4, [150, 65, 42]);
        c.oval(x, y - 2, 5, 3, GOLD);
        c.rect(x - 3, y - 3, 3, 1, PAPER);
        c.oval(
            x + 1,
            y - 3,
            2,
            1,
            if i % 3 == 0 { RED } else { [89, 152, 89] },
        );
    }
}
