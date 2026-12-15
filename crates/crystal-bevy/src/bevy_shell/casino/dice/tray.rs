//! Velvet tray with two rigid, orthographically projected dice.

use std::f32::consts::TAU;

use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

use super::super::{center, label};
use super::{Game, Pick, THROW};

const BRASS: Ink = [191, 106, 53];
const WOOD: Ink = [95, 40, 58];
const VELVET: Ink = [46, 31, 80];
const STITCH: Ink = [139, 86, 160];
const PIP: Ink = [52, 21, 60];

impl Game {
    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        lcd.rect(0, 0, 160, 144, NIGHT);
        star(&mut lcd, 8, 7);
        label(&mut lcd, 17, 4, "LUCKY DICE", CREAM);
        // Reveal the updated balance with the sum, never ahead of the dice.
        let counter = match self.last {
            Some(roll) if self.frame < THROW => format!("STAKE {:4}", roll.stake),
            _ => format!("COINS {coins:04}"),
        };
        label(&mut lcd, 94, 4, &counter, GOLD);
        tray(&mut lcd);
        let faces = self.last.map_or([4, 3], |roll| roll.faces);
        for (i, face) in faces.into_iter().enumerate() {
            tumble(&mut lcd, face, self.frame, i == 1);
        }
        let landed = self.last.filter(|_| self.frame == THROW);
        if let Some(roll) = landed {
            let sum = roll.sum().to_string();
            let ink = if roll.paid == 0 { CREAM } else { GOLD };
            lcd.scaled_text(80 - sum.len() * 6, 43, &sum, ink, 2)
                .expect("two dice total at most twelve");
            if roll.paid > 0 {
                for (x, y) in [(24, 35), (65, 29), (96, 68), (136, 58)] {
                    star(&mut lcd, x, y);
                }
            }
        } else if self.last.is_none() {
            lcd.rect(73, 49, 15, 3, GOLD);
            lcd.rect(79, 43, 3, 15, GOLD);
        }
        for (index, pick) in Pick::ALL.into_iter().enumerate() {
            let x = 29 + 51 * index;
            let selected = pick == self.pick;
            let hit = landed.is_some_and(|roll| Pick::for_sum(roll.sum()) == pick);
            let (fill, ink) = if selected {
                (GOLD, NIGHT)
            } else {
                (VELVET, CREAM)
            };
            let edge = if hit { MINT } else { BRASS };
            lcd.rect(x - 25, 81, 49, 29, edge);
            lcd.rect(x - 24, 82, 47, 27, NIGHT);
            lcd.rect(x - 23, 83, 45, 25, fill);
            if selected {
                for row in 0..4 {
                    lcd.rect(x - 3 + row, 77 + row, 7 - 2 * row, 1, GOLD);
                }
            }
            let name = pick.name();
            label(&mut lcd, x - name.len() * 3, 86, name, ink);
            label(
                &mut lcd,
                x - 21,
                98,
                &format!("PAYS {}×", pick.multiplier()),
                ink,
            );
        }
        let (status, controls) = self.prompts(coins);
        center(&mut lcd, 118, &status, GOLD);
        center(&mut lcd, 133, &controls, MINT);
        lcd.pixels()
    }
}

fn star(lcd: &mut Screen, x: usize, y: usize) {
    lcd.rect(x - 4, y, 9, 1, GOLD);
    lcd.rect(x, y - 4, 1, 9, GOLD);
    lcd.rect(x - 1, y - 1, 3, 3, CREAM);
}

fn tray(lcd: &mut Screen) {
    lcd.rect(0, 14, 160, 100, WOOD);
    for y in 14usize..80 {
        let dy = (y - 14).min(79 - y);
        for x in 0usize..160 {
            let dx = x.min(159 - x);
            let edge = dx.min(dy).min((dx + dy).saturating_sub(12));
            let ink = match edge {
                0 if dx + dy < 12 => WOOD,
                0 | 4 => BRASS,
                1 => GOLD,
                2 => [168, 66, 59],
                3 => WOOD,
                5..=7 => VELVET,
                10 if (x + y) % 5 < 3 => STITCH,
                _ => {
                    let grain = (x * 13 + y * 27 + x * y) % 9;
                    let nap = (edge + grain) as u8;
                    [50 + nap, 25 + nap / 2, 84 + nap]
                }
            };
            lcd.rect(x, y, 1, 1, ink);
        }
    }
    for x in [14, 146] {
        for y in [30, 50, 65] {
            for dy in 0usize..7 {
                let width = 3 - dy.abs_diff(3);
                lcd.rect(x - width, y - 3 + dy, width * 2 + 1, 1, BRASS);
            }
            lcd.rect(x - 1, y - 1, 3, 3, GOLD);
        }
    }
    lcd.rect(0, 113, 160, 1, GOLD);
}

fn tumble(lcd: &mut Screen, face: u8, frame: usize, red: bool) {
    // The second die leaves the hand five frames later. Both follow three
    // ballistic arcs with successively shorter flights and less spin.
    let time = frame.saturating_sub(if red { 5 } else { 0 }).min(THROW - 5);
    let (start, duration, height) = match time {
        0..=26 => (0, 26, 10),
        27..=41 => (26, 15, 4),
        _ => (41, 8, 1),
    };
    let t = time - start;
    let lift = 4 * height * t * (duration - t) / (duration * duration);
    let gap = match time {
        0..=26 => 47 - 22 * time / 26,
        27..=41 => 25 + 10 * (time - 26) / 15,
        _ => 35 - 2 * (time - 41) / 8,
    };
    let x = if red { 80 + gap } else { 80 - gap };
    for dy in 0usize..9 {
        let width = 16 - dy.abs_diff(4).pow(2) / 2 - lift / 2;
        lcd.rect(x - width + 2, 62 + dy, width * 2 + 1, 1, VELVET);
    }
    let remaining = 1.0 - time as f32 / (THROW - 5) as f32;
    let side = if red { -1.0 } else { 1.0 };
    let spin = remaining * remaining * TAU * 1.25;
    let axes = orientation(
        0.24 + spin,
        side * (0.27 - spin),
        side * (0.12 + spin * 0.5),
    );
    // Pip values on the positive X, Y and Z faces. The opposite pairs
    // always add to seven, and each orientation is a rotation of [2, 3, 1].
    let values = [
        [2, 3, 1],
        [6, 3, 2],
        [2, 6, 3],
        [2, 1, 4],
        [1, 3, 5],
        [5, 3, 6],
    ];
    for (axis, value) in values[usize::from(face - 1)].into_iter().enumerate() {
        let normal = axes[axis];
        if normal[2].abs() < 0.001 {
            continue;
        }
        let sign = normal[2].signum();
        let value = if sign > 0.0 { value } else { 7 - value };
        let u = axes[(axis + 1) % 3];
        let v = axes[(axis + 2) % 3];
        let shade =
            (0.68 + normal[2].abs() * 0.32 - sign * (normal[0] + normal[1]) * 0.07).min(1.0);
        for dy in -24..=24 {
            for dx in -24..=24 {
                // Invert the projected face to keep pips attached at every tilt.
                let px = dx as f32 / 13.5 - sign * normal[0];
                let py = dy as f32 / 13.5 - sign * normal[1];
                let a = (px * v[1] - py * v[0]) / normal[2];
                let b = (py * u[0] - px * u[1]) / normal[2];
                let edge = a.abs().max(b.abs());
                if edge > 1.0 || a.abs() + b.abs() > 1.88 {
                    continue;
                }
                let ink = if edge > 0.91 {
                    PIP
                } else if edge > 0.80 && a + b < 0.0 {
                    if red {
                        [255, 140, 142]
                    } else {
                        [255, 255, 248]
                    }
                } else if pip(value, a, b) {
                    if red { CREAM } else { PIP }
                } else if red {
                    [243, 51, 73]
                } else {
                    CREAM
                };
                let ink = ink.map(|channel| (f32::from(channel) * shade) as u8);
                lcd.rect(
                    (x as i32 + dx) as usize,
                    (50 - lift as i32 + dy) as usize,
                    1,
                    1,
                    ink,
                );
            }
        }
    }
}

fn orientation(x: f32, y: f32, z: f32) -> [[f32; 3]; 3] {
    let (sx, cx) = x.sin_cos();
    let (sy, cy) = y.sin_cos();
    let (sz, cz) = z.sin_cos();
    [
        [cy * cz, cy * sz, -sy],
        [sx * sy * cz - cx * sz, sx * sy * sz + cx * cz, sx * cy],
        [cx * sy * cz + sx * sz, cx * sy * sz - sx * cz, cx * cy],
    ]
}

fn pip(face: u8, x: f32, y: f32) -> bool {
    let col = (x / 0.53).round();
    let row = (y / 0.53).round();
    if col.abs() > 1.0 || row.abs() > 1.0 {
        return false;
    }
    let present = if col == 0.0 && row == 0.0 {
        face % 2 == 1
    } else if face == 6 {
        col != 0.0
    } else {
        face >= 2 && col != 0.0 && row != 0.0 && (face >= 4 || col == row)
    };
    let radius = if face == 1 { 0.255 } else { 0.19 };
    present && (x - col * 0.53).powi(2) + (y - row * 0.53).powi(2) < radius * radius
}

#[test]
fn every_face_shows_its_own_point_value() {
    for face in 1..=6 {
        let mut pips = 0;
        for col in [-0.53, 0.0, 0.53] {
            for row in [-0.53, 0.0, 0.53] {
                pips += u8::from(pip(face, col, row));
            }
        }
        assert_eq!(pips, face);
    }
}
