//! The Midway's enamel title strips, coin windows and button legends.
use super::{Ink, Screen, label};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, MINT};

const CHARCOAL: Ink = [16, 14, 39];
const WHITE: Ink = [255, 255, 241];

#[derive(Clone, Copy)]
pub(super) enum Finish {
    Birch,
    Party,
    Harbor,
}

impl Finish {
    // Face, shaded edge, polished edge and backlight.
    fn palette(self) -> [Ink; 4] {
        match self {
            Self::Birch => [[19, 70, 77], [13, 40, 56], [54, 129, 124], GOLD],
            Self::Party => [[54, 84, 140], [26, 44, 94], [94, 170, 219], [125, 247, 234]],
            Self::Harbor => [[38, 61, 101], [23, 32, 63], [74, 116, 142], [255, 194, 96]],
        }
    }

    fn badge(self, lcd: &mut Screen) {
        let [light, body, shade] = match self {
            Self::Birch => [CREAM, GOLD, [211, 99, 43]],
            Self::Party => [WHITE, [249, 62, 72], [173, 36, 61]],
            Self::Harbor => [CREAM, [255, 203, 68], [200, 90, 37]],
        };
        let glyph = match self {
            Self::Birch => [
                "...###...", "..#wwo#..", "..#w.o#..", ".#######.", "#wwwwwoo#",
                "#wo##ooo#", "#oo##ooo#", "#oo##oss#", "#oosssss#", ".#######.",
            ],
            Self::Party => [
                "..#####..", ".#wwooo#.", "#wwoooss#", "#oo###ss#", "####w####",
                "#ww###ww#", "#wwwwwww#", ".#wwwww#.", "..#####..", ".........",
            ],
            Self::Harbor => [
                "...###...", "...#w#...", "..#wwo#..", ".#wwoos#.", ".#wooos#.",
                ".#wooos#.", "#wwwwwos#", "#oooooss#", ".#######.", "....o....",
            ],
        };
        for (dy, row) in glyph.iter().enumerate() {
            for (dx, slot) in row.bytes().enumerate() {
                let ink = match slot {
                    b'w' => light,
                    b'o' => body,
                    b's' => shade,
                    b'#' => CHARCOAL,
                    _ => continue,
                };
                lcd.rect(3 + dx, 2 + dy, 1, 1, ink);
            }
        }
    }

    pub(super) fn heading(self, lcd: &mut Screen, title: &str, coins: u16, stake: Option<u16>) {
        let [face, shade, edge, light] = self.palette();
        lcd.rect(0, 0, 160, 14, shade);
        lcd.rect(0, 1, 160, 6, face);
        lcd.rect(0, 0, 160, 1, edge);
        lcd.rect(0, 13, 160, 1, light);
        self.badge(lcd);
        label(lcd, 15, 4, title, CHARCOAL);
        label(lcd, 15, 3, title, WHITE);
        // A cutaway brass bezel gives the credit counter its own dark glass.
        for y in 1..13 {
            let x = 89 - y / 3;
            lcd.rect(x - 2, y, 1, 1, edge);
            lcd.rect(x, y, 159 - x, 1, CHARCOAL);
            lcd.rect(x, y, 1, 1, light);
        }
        let (caption, value) = match stake {
            Some(bet) => ("STAKE", format!("{bet:>4}")),
            None => ("COINS", format!("{coins:04}")),
        };
        label(lcd, 93, 3, caption, CREAM);
        label(lcd, 130, 3, &value, light);
    }

    pub(super) fn console(self, lcd: &mut Screen, top: usize, status: &str, controls: &str) {
        let [face, shade, edge, light] = self.palette();
        lcd.rect(0, top, 160, 144 - top, CHARCOAL);
        lcd.rect(0, top, 160, 1, light);
        lcd.rect(0, top + 1, 160, 1, edge);
        let baseline = (top + 124) / 2;
        let margin = 80 - status.chars().count() * 3;
        if margin >= 11 {
            for i in 0..(margin - 5) / 4 {
                let x = 3 + 4 * i;
                let h = 1 + i % 3;
                for x in [x, 158 - x] {
                    lcd.rect(x, baseline + 3 - h, 2, h * 2 + 1, edge);
                    lcd.rect(x, baseline + 3 - h, 1, 1, light);
                }
            }
        }
        legend(lcd, baseline, status, light);
        lcd.rect(0, 130, 160, 14, shade);
        lcd.rect(0, 130, 160, 1, edge);
        lcd.rect(0, 131, 160, 5, face);
        legend(lcd, 133, controls, WHITE);
    }
}

// Keep the original prompt and its spacing. Emboss only standalone buttons,
// including A/B at a skip prompt. Never color a letter inside a word.
pub(super) fn legend(lcd: &mut Screen, y: usize, text: &str, color: Ink) {
    let left = 80 - text.chars().count() * 3;
    label(lcd, left, y, text, color);
    let mut prev = ' ';
    let mut chars = text.chars().enumerate().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(c, 'A' | 'B')
            && matches!(prev, ' ' | '/')
            && chars.peek().is_none_or(|&(_, next)| matches!(next, ' ' | '/'))
        {
            let x = left + i * 6;
            let ink = if c == 'A' { MINT } else { [255, 144, 158] };
            lcd.rect(x - 1, y - 1, 7, 10, CHARCOAL);
            lcd.rect(x - 1, y - 1, 7, 9, ink);
            lcd.rect(x, y - 2, 5, 1, WHITE);
            label(lcd, x, y, if c == 'A' { "A" } else { "B" }, CHARCOAL);
        }
        prev = c;
    }
}
