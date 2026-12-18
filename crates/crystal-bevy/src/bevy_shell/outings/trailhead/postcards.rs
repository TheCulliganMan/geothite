//! Small, individually drawn scenes on the grid. Coordinates are relative to
//! the centre of a 48 by 16 print. Only the selected print moves.
use crystal_core::northstar::weather::{Sky, Weather};
use crystal_core::state::GameState;

use super::super::canvas::{
    Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, mix, wave,
};
use super::super::{Destination, Visit, camp, northstar_frontier, nursery, scenery};

const FIR: [u8; 3] = [23, 83, 80];
const RUST: [u8; 3] = [160, 61, 51];

pub(super) fn paint(
    c: &mut Canvas,
    x: i32,
    y: i32,
    stop: Destination,
    state: &GameState,
    v: &Visit,
    t: i32,
) {
    use Destination::{Angling, Cabin, Camera, Camp, City, Forecast, Frontier, Nursery, Partners};
    let (top, low) = match stop {
        Camp => ([96, 61, 115], [255, 170, 90]),
        Partners => ([43, 90, 111], [94, 181, 152]),
        Angling => ([57, 110, 182], [133, 218, 219]),
        Camera => ([100, 64, 113], [233, 135, 112]),
        Cabin => ([52, 120, 158], [244, 192, 119]),
        Nursery => ([73, 94, 151], [168, 202, 170]),
        City => ([86, 61, 122], RED),
        Frontier => ([54, 55, 121], [170, 118, 174]),
        Forecast if v.sky.weather.wet() => (NAVY, [85, 114, 154]),
        Forecast => ([39, 117, 172], SKY),
    };
    for row in 0..16 {
        let color = mix(top, low, row, 13);
        c.rect(
            x - 24,
            y + row,
            48,
            1,
            if v.sky.night() {
                mix(color, NIGHT, 1, 2)
            } else {
                color
            },
        );
    }
    match stop {
        Camp | Cabin => {
            c.rect(
                x - 24,
                y + 13,
                48,
                3,
                if v.sky.depth > 0 { SKY } else { FIR },
            );
            for (dx, h) in [(-18, 12), (-13, 8), (17, 13), (12, 9)] {
                scenery::pine(c, x + dx, y + 15, h, NIGHT, FIR, v.sky.depth > 0);
            }
            if stop == Camp {
                for j in 0..12 {
                    c.rect(
                        x - 4 - j,
                        y + 3 + j,
                        j * 2 + 1,
                        1,
                        if j < 9 { GOLD } else { RED },
                    );
                    if j >= 3 {
                        c.rect(x - 4 - (j - 3) / 2, y + 3 + j, j - 2, 1, NIGHT);
                    }
                }
                c.line(x - 5, y + 2, x - 13, y + 14, PAPER);
                c.rect(x + 5, y + 14, 8, 1, NIGHT);
                c.oval(x + 9, y + 11, 3, 3, RED);
                c.oval(x + 9, y + 12, 1, 2, GOLD);
                c.line(x + 8, y + 11, x + 7 + wave(t, 14, 3), y + 6, GOLD);
                c.dot(x + 10, y + 6 - (t / 8) % 6, PAPER);
            } else {
                c.rect(x - 9, y + 6, 18, 9, RUST);
                c.rect(x + 5, y + 2, 3, 6, NIGHT);
                let smoke = (t / 12) % 4;
                c.rect(x + 8 + smoke, y + 1 - smoke / 2, 3, 1, PAPER);
                let roof = [MINT, RED, SKY][usize::from(state.northstar.cabin.plot)];
                for j in 0..7 {
                    c.rect(x - 2 * j, y + 1 + j, 4 * j + 1, 1, roof);
                }
                c.rect(x - 3, y + 8, 5, 7, NIGHT);
                c.rect(x + 4, y + 9, 3, 4, GOLD);
                c.rect(x - 7, y + 9, 3, 4, GOLD);
                c.dot(x, y + 12, PAPER);
            }
        }
        Partners => {
            c.oval(x - 4, y + 14, 14, 1, FIR);
            if let Some(mon) = camp::member(state, v.partner) {
                c.walker(v.art.partner(mon), x - 4, y + 16, 1, 0, t / 22);
            }
            let h = y + 5 - wave(t, 30, 2);
            for dx in [8, 12] {
                c.oval(x + dx, h, 2, 2, RED);
            }
            for j in 0..5 {
                c.rect(x + 6 + j, h + 1 + j, 9 - 2 * j, 1, RED);
            }
            c.rect(x + 7, h - 1, 2, 1, PAPER);
            c.star(x - 16, y + 6, 2, GOLD);
        }
        Angling => {
            let dip = wave(t, 32, 2);
            c.rect(x - 24, y + 10, 48, 6, SEA);
            c.line(x - 17, y + 15, x - 7, y + 1, NIGHT);
            c.line(x - 16, y + 15, x - 6, y + 1, GOLD);
            c.line(x - 6, y + 1, x + 6, y + 2, NIGHT);
            c.rect(x + 6, y + 2, 1, 6 + dip, WHITE);
            c.oval(x + 6, y + 8 + dip, 3, 4, RUST);
            c.oval(x + 6, y + 7 + dip, 3, 3, RED);
            c.rect(x + 3, y + 8 + dip, 7, 2, PAPER);
            let r = 7 + wave(t, 42, 5);
            for dx in [-r, r] {
                c.rect(x + 3 + dx, y + 12, 6, 1, MINT);
            }
            c.rect(x + 1, y + 14, 11, 1, SKY);
        }
        Camera => {
            c.frame(x - 11, y + 3, 22, 13, NIGHT, MINT);
            c.rect(x - 5, y, 10, 4, NIGHT);
            c.rect(x - 3, y + 1, 6, 2, SKY);
            c.rect(x - 9, y + 2, 4, 2, RED);
            c.oval(x, y + 9, 6, 6, PAPER);
            c.oval(x, y + 9, 5, 5, NIGHT);
            c.oval(x, y + 9, 3, 3, SEA);
            c.oval(x - 1, y + 8, 1, 1, WHITE);
            c.rect(x + 6, y + 5, 3, 2, GOLD);
            c.star(x + 15, y + 5, 1 + wave(t, 48, 3), WHITE);
        }
        Nursery => {
            for dx in [-14, 14] {
                c.oval(x + dx, y + 10, 3, 4, FIR);
                c.rect(x + dx, y + 6, 1, 8, MINT);
            }
            let dx = if nursery::waiting(state).is_some() {
                wave(t, 18, 2) - 1
            } else {
                0
            };
            c.oval(x + dx, y + 7, 6, 7, PAPER);
            c.oval(x - 2 + dx, y + 8, 2, 2, MINT);
            c.oval(x + 2 + dx, y + 4, 2, 2, SEA);
            for j in 0..5 {
                c.rect(
                    x - 11 + j,
                    y + 11 + j,
                    23 - 2 * j,
                    1,
                    if j % 2 == 0 { GOLD } else { RUST },
                );
            }
        }
        City => {
            for (dx, h) in [(-19, 9), (-12, 13), (-5, 8), (2, 16), (9, 12), (16, 6)] {
                c.rect(x + dx, y + 16 - h, 7, h, if dx < 0 { SEA } else { NAVY });
                for j in 0..h / 4 {
                    let on = (dx + j + t / 54).rem_euclid(4) != 0;
                    c.rect(
                        x + dx + 2,
                        y + 18 - h + 4 * j,
                        3,
                        2,
                        if on { GOLD } else { SKY },
                    );
                }
            }
            c.rect(x - 24, y + 13, 48, 3, NIGHT);
            c.rect(x - 19 + (t / 3) % 31, y + 12, 9, 3, PAPER);
        }
        Frontier => {
            c.oval(x - 6, y + 5, 5, 4, GOLD);
            c.oval(x + 6, y + 5, 5, 4, GOLD);
            for dx in [-6, 6] {
                c.oval(x + dx, y + 5, 4, 3, NAVY);
            }
            c.oval(x, y + 5, 6, 5, GOLD);
            c.rect(x - 6, y + 1, 13, 3, GOLD);
            c.rect(x - 1, y + 9, 3, 4, GOLD);
            c.rect(x - 6, y + 13, 13, 3, RED);
            c.star(x, y + 5, 3, PAPER);
            if northstar_frontier::available(state) {
                c.star(x - 15, y + 7, 1 + wave(t, 30, 2), WHITE);
            } else {
                c.oval(x + 14, y + 8, 3, 3, NIGHT);
                c.oval(x + 14, y + 8, 1, 2, SKY);
                c.rect(x + 10, y + 9, 9, 6, NIGHT);
                c.rect(x + 13, y + 10, 2, 3, GOLD);
            }
        }
        Forecast => weather(c, x, y, v.sky, t),
    }
}

fn weather(c: &mut Canvas, x: i32, y: i32, sky: Sky, t: i32) {
    if sky.night() {
        c.oval(x - 7, y + 6, 6, 6, PAPER);
        c.oval(x - 5, y + 4, 4, 4, NAVY);
    } else {
        c.star(x - 7, y + 7, 7, RED);
        c.oval(x - 7, y + 7, 5, 5, GOLD);
    }
    let drift = wave(t, 60, 4);
    if sky.weather == Weather::Aurora {
        for i in 0..32 {
            let h = wave(i + drift, 12, 6);
            c.rect(x - 11 + i, y + h, 1, 4, MINT);
        }
    } else if sky.weather == Weather::Mist || sky.weather == Weather::Wind {
        for j in 0..3 {
            c.rect(x - 4 + drift + j * 3, y + 6 + j * 3, 14, 1, WHITE);
        }
    } else {
        let storm = sky.weather.wet();
        let cloud = if storm { NAVY } else { WHITE };
        c.oval(x + drift + 3, y + 8, 9, 3, cloud);
        c.oval(x + drift + 5, y + 5, 5, 4, cloud);
        if storm || sky.weather.snowing() {
            for i in 0..4 {
                let h = y + 11 + (t / 7 + 2 * i) % 4;
                c.rect(x - 3 + i * 4, h, if storm { 1 } else { 2 }, 2, PAPER);
            }
        }
    }
}
