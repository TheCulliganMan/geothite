//! Native LCD projection of the same throw used by the hit test.

use super::super::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};
use super::{CROSSING, Game, Landing, Phase, REST, TARGET, TOUCHDOWN, booth};

const PLUM: Ink = [62, 32, 63];
const TEAL: Ink = [24, 101, 113];
const RED: Ink = [223, 53, 71];
const PEG_X: i32 = 80;
const PEG_Y: i32 = 76;
const PEG_HEIGHT: i32 = 19;

struct Hoop {
    x: i32,
    y: i32,
    ground: i32,
    tilt: i32,
}

impl Game {
    pub(in crate::bevy_shell) fn render(&self) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        booth::paint(&mut lcd.pixels);
        let hoop = self.hoop();
        shadow(&mut lcd, hoop.x, hoop.ground, 11);
        shadow(&mut lcd, PEG_X, PEG_Y + 1, 9);

        // Composite the far and near arcs separately so the post actually
        // passes through a caught ring. Misses behind the post stay behind.
        let behind = hoop.ground < PEG_Y && self.landing() != Landing::On;
        let first = Hoop {
            x: PEG_X,
            y: PEG_Y,
            ground: PEG_Y,
            tilt: 5,
        };
        if self.first_on {
            first.half(&mut lcd, false, false);
        }
        hoop.half(&mut lcd, false, self.first_on);
        if behind {
            hoop.half(&mut lcd, true, self.first_on);
        }
        peg(&mut lcd);
        if self.first_on {
            first.half(&mut lcd, true, false);
        }
        if !behind {
            hoop.half(&mut lcd, true, self.first_on);
        }
        match self.phase {
            Phase::Flight(frame) if frame >= TOUCHDOWN && self.landing() == Landing::On => {
                celebrate(&mut lcd, frame - TOUCHDOWN);
            }
            Phase::Rest if self.landing() == Landing::On => celebrate(&mut lcd, REST - TOUCHDOWN),
            Phase::Aim | Phase::Swing { .. } | Phase::Set => {
                // The bead and arrow show the line of aim before wind drift.
                let x = (PEG_X + 5 * i32::from(self.aim)) as usize;
                for i in 0..4 {
                    lcd.rect(x - i, 83 + i, 2 * i + 1, 1, NIGHT);
                }
                lcd.rect(x - 1, 87, 3, 4, NIGHT);
                lcd.rect(x, 85, 1, 5, CREAM);
                for dx in [-24, 24] {
                    let side = if dx < 0 { "<" } else { ">" };
                    label(&mut lcd, (hoop.x + dx - 2) as usize, 97, side, PLUM);
                }
            }
            _ => {}
        }
        if self.perfect() {
            ribbon(&mut lcd);
        }
        self.panel(&mut lcd);
        lcd.pixels()
    }

    fn hoop(&self) -> Hoop {
        let aim = 5 * i32::from(self.aim);
        let frame = match self.phase {
            Phase::Flight(frame) => frame,
            Phase::Rest => REST,
            _ => {
                return Hoop {
                    x: PEG_X + aim,
                    y: 99,
                    ground: 104,
                    tilt: 6,
                };
            }
        };
        let (x, z) = self.offset();
        let x = i32::from(x);
        let depth = i32::from(z) * 2 / 5;
        if frame < CROSSING {
            let t = f32::from(frame) / f32::from(CROSSING);
            let drift = (x - aim) as f32 * t * t;
            let ground = 104.0 + (PEG_Y + depth - 104) as f32 * t;
            let apex = 31.0 + f32::from(self.power) * 0.12;
            let height = 4.0 + (PEG_HEIGHT - 4) as f32 * t + 4.0 * apex * t * (1.0 - t);
            return Hoop {
                x: PEG_X + aim + drift.round() as i32,
                y: (ground - height).round() as i32,
                ground: ground.round() as i32,
                tilt: 5 + (1.5 * (t * 11.0).sin()).round() as i32,
            };
        }

        let on = self.landing() == Landing::On;
        let fall = i32::from(TOUCHDOWN - CROSSING);
        let elapsed = i32::from(frame - CROSSING);
        let bounce = (elapsed - fall).max(0);
        let height = if elapsed < fall {
            PEG_HEIGHT * (fall - elapsed) / fall
        } else if bounce <= 12 {
            // Smaller rebounds for a ring constrained by the post.
            bounce * (12 - bounce) / if on { 12 } else { 5 }
        } else {
            (bounce - 12) * (21 - bounce) / 10
        };
        let (dx, dy) = if on {
            let slide = (fall - elapsed).max(0);
            (
                x * slide / fall,
                depth * slide / fall - 3 * i32::from(self.first_on),
            )
        } else {
            // A glancing rim strike kicks the ring away from the peg.
            let kick = elapsed.min(9);
            let dx = if x.abs() >= i32::from(z).abs() {
                x.signum() * kick
            } else {
                0
            };
            (
                x + dx,
                depth
                    + if dx == 0 {
                        depth.signum() * kick / 2
                    } else {
                        0
                    },
            )
        };
        Hoop {
            x: PEG_X + dx,
            y: PEG_Y + dy - height,
            ground: PEG_Y + dy,
            tilt: if height > 2 { 4 } else { 5 },
        }
    }

    fn panel(&self, lcd: &mut Screen) {
        lcd.rect(0, 0, 160, 16, NIGHT);
        lcd.rect(0, 14, 160, 1, GOLD);
        label(lcd, 5, 4, &format!("RINGS {}/2", self.score()), GOLD);
        if self.phase == Phase::Rest {
            label(lcd, 69, 4, &format!("THROWS {}", self.throws), CREAM);
        } else {
            let wind = Self::direction(self.wind());
            label(lcd, 69, 4, &format!("WIND {wind}"), CREAM);
            let flag = if self.wind() < 0 { "<<" } else { ">>" };
            label(lcd, 145, 4, flag, MINT);
        }

        lcd.rect(0, 110, 160, 34, NIGHT);
        lcd.rect(0, 110, 160, 1, GOLD);
        if self.phase == Phase::Rest {
            center(
                lcd,
                117,
                self.feedback(),
                if self.landing() == Landing::On {
                    MINT
                } else {
                    GOLD
                },
            );
        } else {
            label(
                lcd,
                5,
                114,
                &format!("AIM {}", Self::direction(self.aim)),
                CREAM,
            );
            if !matches!(self.phase, Phase::Flight(_)) {
                label(lcd, 91, 114, "^v", MINT);
            }
            label(lcd, 108, 114, &format!("PWR {:3}%", self.power), GOLD);
            self.meter(lcd);
        }
        center(lcd, 134, self.prompt(), CREAM);
    }

    fn meter(&self, lcd: &mut Screen) {
        let at = |power: i16| 5 + power as usize * 3 / 2;
        let cursor = at(self.power);
        let target = at(TARGET);
        lcd.rect(5, 124, 150, 5, [65, 84, 116]);
        lcd.rect(5, 124, cursor - 5, 5, [250, 122, 77]);
        if let Some(range) = self.power_band() {
            let left = at(*range.start());
            let right = at(*range.end());
            lcd.rect(left, 124, right - left + 1, 5, MINT);
            for x in [left, right] {
                lcd.rect(x, 122, 1, 9, CREAM);
            }
            lcd.rect(target, 124, 1, 5, TEAL);
        } else {
            // No amount of power can rescue this line. Point toward the
            // adjustment while leaving the power setting under player control.
            lcd.rect(target, 122, 1, 9, GOLD);
            if !matches!(self.phase, Phase::Flight(_)) {
                let arrow = if self.offset().0 > 0 { "<" } else { ">" };
                for x in [target - 12, target + 8] {
                    lcd.rect(x - 1, 122, 7, 9, NIGHT);
                    label(lcd, x, 123, arrow, GOLD);
                }
            }
        }
        center(lcd, 114, &TARGET.to_string(), MINT);
        lcd.rect(cursor - 2, 122, 5, 9, NIGHT);
        lcd.rect(cursor - 1, 122, 3, 9, CREAM);
    }
}

fn label(lcd: &mut Screen, x: usize, y: usize, text: &str, ink: Ink) {
    lcd.text(x, y, text, ink)
        .expect("ring toss label fits the LCD");
}

fn center(lcd: &mut Screen, y: usize, text: &str, ink: Ink) {
    label(lcd, 80 - text.len() * 3, y, text, ink);
}

fn dot(lcd: &mut Screen, x: i32, y: i32, ink: Ink) {
    if (0..160).contains(&x) && (16..110).contains(&y) {
        lcd.rect(x as usize, y as usize, 1, 1, ink);
    }
}

fn shadow(lcd: &mut Screen, x: i32, y: i32, radius: i32) {
    for u in -radius..=radius {
        for v in -3..=3 {
            if u * u + 12 * v * v <= radius * radius && (u + v) % 2 == 0 {
                dot(lcd, x + u, y + v, [124, 55, 63]);
            }
        }
    }
}

impl Hoop {
    fn half(&self, lcd: &mut Screen, near: bool, second: bool) {
        let (dark, light) = if second {
            (TEAL, [70, 244, 231])
        } else {
            ([218, 86, 25], [255, 208, 38])
        };
        // Grow both sides of the rim by whole pixels. Scaling a circular
        // stroke vertically would erase its outline as the ring tilts.
        let inside = |x: i32, y: i32, width: i32, height: i32| {
            (x * height).pow(2) + (y * width).pow(2) <= (width * height).pow(2)
        };
        for dx in -15..=15 {
            for dy in 0..=self.tilt + 2 {
                if inside(dx, dy, 9, self.tilt - 3) || !inside(dx, dy, 15, self.tilt + 2) {
                    continue;
                }
                let ink = if !inside(dx, dy, 14, self.tilt + 1) || inside(dx, dy, 10, self.tilt - 2)
                {
                    PLUM
                } else if near == inside(dx, dy, 12, self.tilt - 1) {
                    if (-11..=-5).contains(&dx) || dx == 7 {
                        CREAM
                    } else {
                        light
                    }
                } else {
                    dark
                };
                let y = self.y + if near { dy } else { -dy };
                dot(lcd, self.x + dx, y, ink);
            }
        }
    }
}

fn peg(lcd: &mut Screen) {
    lcd.rect(76, 57, 9, 20, PLUM);
    lcd.rect(77, 56, 7, 22, PLUM);
    lcd.rect(77, 58, 7, 18, RED);
    for y in [59, 66, 73] {
        for i in 0..7 {
            lcd.rect(77 + i, y - i / 2, 1, 3, CREAM);
        }
    }
    lcd.rect(82, 59, 2, 16, [158, 36, 64]);
    lcd.rect(77, 57, 7, 2, GOLD);
    lcd.rect(78, 57, 4, 1, CREAM);
}

fn celebrate(lcd: &mut Screen, time: u8) {
    let t = i32::from(time);
    for i in 0..26 {
        let x = PEG_X + (i * 13 % 23 - 11) * t / 4;
        let y = PEG_Y - (8 + i * 7 % 10) * t / 3 + t * t / 6;
        let ink = [MINT, RED, GOLD, CREAM][i as usize % 4];
        dot(lcd, x, y, ink);
        dot(lcd, x + i % 2, y + 1, ink);
    }
}

// Leave the stacked rings visible through the award. The folded tails and
// tiny rosettes sit on the empty near edge of the board.
fn ribbon(lcd: &mut Screen) {
    for row in 0..12 {
        let inset = 5_usize.abs_diff(row);
        let left = 36 - inset;
        lcd.rect(left, 93 + row, 160 - left * 2, 1, PLUM);
        if (1..11).contains(&row) {
            lcd.rect(left + 2, 93 + row, 156 - left * 2, 1, RED);
        }
    }
    lcd.rect(46, 89, 68, 15, PLUM);
    lcd.rect(47, 90, 66, 13, GOLD);
    lcd.rect(48, 91, 64, 1, CREAM);
    center(lcd, 93, "PERFECT!", PLUM);
    for x in [41, 119] {
        lcd.rect(x - 3, 98, 7, 1, GOLD);
        lcd.rect(x, 95, 1, 7, GOLD);
        lcd.rect(x - 1, 97, 3, 3, CREAM);
    }
}
