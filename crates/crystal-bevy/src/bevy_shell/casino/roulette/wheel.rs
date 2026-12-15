//! The rotating pocket ring, ball track and bet layout.

use std::f32::consts::TAU;

use super::{Bet, Game, POCKETS, SPIN};
use crate::bevy_shell::casino::label;
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, Screen};

const RED: Ink = [190, 38, 62];
const BLACK: Ink = [28, 23, 41];
const BRONZE: Ink = [150, 76, 43];
const FELT: Ink = [15, 78, 74];
const DEEP: Ink = [14, 54, 57];
const WHITE: Ink = [255, 255, 251];
const STEP: f32 = TAU / POCKETS.len() as f32;
const X: usize = 48;
const Y: usize = 58;

fn color(n: u8) -> Ink {
    if n == 0 {
        [11, 128, 95]
    } else if Bet::Red.covers(n) {
        RED
    } else {
        BLACK
    }
}

fn polar(a: f32, r: f32) -> (usize, usize) {
    (
        (X as f32 + a.sin() * r).round() as usize,
        (Y as f32 - a.cos() * r).round() as usize,
    )
}

fn disc(lcd: &mut Screen, x: usize, y: usize, r: usize, ink: Ink) {
    for dy in 0..=r {
        let w = (r * r - dy * dy).isqrt();
        lcd.rect(x - w, y - dy, w * 2 + 1, 1, ink);
        lcd.rect(x - w, y + dy, w * 2 + 1, 1, ink);
    }
}

fn rotor(lcd: &mut Screen, angle: f32) {
    for v in -43i32..=43 {
        for u in -43i32..=43 {
            let d = u * u + v * v;
            let bright = u + v < 0;
            let ink = match d {
                0..=174 => [114, 42, 46],
                175..=219 => {
                    if bright {
                        GOLD
                    } else {
                        BRONZE
                    }
                }
                220..=305 => [68, 27, 43],
                306..=1190 => {
                    let sector = ((u as f32).atan2(-v as f32) - angle) / STEP;
                    let pocket = sector.round();
                    if (sector - pocket).abs() > 0.462 {
                        if bright { GOLD } else { BRONZE }
                    } else {
                        color(POCKETS[(pocket as i32).rem_euclid(POCKETS.len() as i32) as usize])
                    }
                }
                1191..=1270 => GOLD,
                1271..=1479 => [62, 29, 39],
                1480..=1580 => {
                    if bright {
                        CREAM
                    } else {
                        BRONZE
                    }
                }
                1581..=1740 => {
                    if bright {
                        [230, 152, 70]
                    } else {
                        [137, 62, 39]
                    }
                }
                1741..=1820 => {
                    if bright {
                        GOLD
                    } else {
                        BRONZE
                    }
                }
                1821..=1849 => BLACK,
                _ => continue,
            };
            lcd.rect((X as i32 + u) as usize, (Y as i32 + v) as usize, 1, 1, ink);
        }
    }
    for (i, number) in POCKETS.iter().enumerate() {
        let theta = angle + STEP * i as f32;
        let (x, y) = polar(theta, 28.0);
        // Compress only the leading 1 so both digits stay inside the wedge.
        let left = if *number >= 10 {
            lcd.rect(x - 4, y - 3, 1, 7, CREAM);
            lcd.rect(x - 5, y - 2, 1, 1, CREAM);
            x - 1
        } else {
            x - 2
        };
        label(lcd, left, y - 3, &(number % 10).to_string(), CREAM);
        let (x, y) = polar(theta, 40.0);
        disc(lcd, x, y, 1, CREAM);
    }
    for i in 0..4 {
        let theta = angle + TAU * i as f32 / 4.;
        for r in 5..=12 {
            let (x, y) = polar(theta, r as f32);
            lcd.rect(x - 1, y - 1, 3, 3, BRONZE);
            lcd.rect(x, y - 1, 1, 2, GOLD);
        }
        let (x, y) = polar(theta, 11.);
        disc(lcd, x, y, 2, GOLD);
        lcd.rect(x - 1, y - 1, 2, 1, CREAM);
    }
    disc(lcd, X, Y + 1, 7, BLACK);
    disc(lcd, X, Y, 6, GOLD);
    disc(lcd, X, Y, 4, BRONZE);
    disc(lcd, X, Y - 1, 3, RED);
    lcd.rect(X - 2, Y - 3, 2, 2, WHITE);
}

fn layout(lcd: &mut Screen, game: &Game) {
    lcd.rect(96, 20, 60, 77, BRONZE);
    lcd.rect(97, 21, 58, 75, GOLD);
    lcd.rect(98, 22, 56, 73, DEEP);
    for n in 0u8..=12 {
        let (x, y, w) = if n == 0 {
            (99, 23, 54)
        } else {
            let i = usize::from(n - 1);
            (99 + i % 3 * 18, 23 + 14 * (i / 3 + 1), 18)
        };
        let covered = game.bet.covers(n);
        let landed = game
            .spin
            .as_ref()
            .is_some_and(|s| s.frame == SPIN && POCKETS[s.pocket] == n);
        let highlight = if landed { MINT } else { GOLD };
        if covered || landed {
            lcd.rect(x, y, w, 14, highlight);
        }
        let border = if covered || landed { 2 } else { 1 };
        lcd.rect(
            x + border,
            y + border,
            w - 2 * border,
            14 - 2 * border,
            color(n),
        );
        let text = n.to_string();
        label(
            lcd,
            x + w / 2 + 1 - 3 * text.len(),
            y + 4,
            &text,
            if landed { MINT } else { CREAM },
        );
    }
}

// The ball moves against the rotor before losing height and bouncing between
// the dividers. Both stop at twelve o'clock on exactly the drawn pocket.
fn position(game: &Game) -> (f32, f32, f32) {
    let Some(spin) = &game.spin else {
        return (0., 0., 37.);
    };
    let t = spin.frame as f32 / SPIN as f32;
    let travel = t * (2. - t);
    let wheel = travel * (2. * TAU - spin.pocket as f32 * STEP);
    let drop = ((t - 0.68) / 0.32).clamp(0., 1.);
    let bounce = (drop * TAU * 1.6).sin().abs() * (1. - drop);
    (wheel, -3. * TAU * travel, 37. - 17. * drop + 5. * bounce)
}

pub(super) fn paint(lcd: &mut Screen, game: &Game) {
    lcd.rect(0, 13, 160, 91, BRONZE);
    lcd.rect(0, 14, 160, 89, FELT);
    for y in 14..103 {
        for x in (y % 5..160).step_by(5) {
            lcd.rect(x, y, 1, 1, [18, 88, 78]);
        }
    }
    disc(lcd, X + 1, Y + 1, 43, DEEP);
    let (angle, ball, r) = position(game);
    rotor(lcd, angle);
    let (x, y) = polar(ball, r);
    disc(lcd, x + 1, y + 1, 3, BLACK);
    disc(lcd, x, y, 3, [164, 184, 193]);
    disc(lcd, x, y - 1, 2, WHITE);
    layout(lcd, game);
}
