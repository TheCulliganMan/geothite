//! Snelling Avenue's Gate 5. The canopy spans the two trigger squares.
//! Only the flanking ticket offices reach the sidewalk.
use super::{
    AMBIENT, BEAM, BRASS, EAVE, GOLD, IVORY, Ink, Kind, LAKE, LIGHT, LINE, LIT, PINE, PORCH,
    SLATE, SNOW, Sprite, TRIM, WALL,
};
use crate::bevy_shell::northstar_journal::glyph;

const BLUE: Ink = 0x144777 | AMBIENT;
const GREEN: Ink = 0x0c694a | AMBIENT;

impl Sprite {
    pub(super) fn gate_letters(&mut self, x: i32, y: i32, word: &str, ink: Ink) {
        for (i, letter) in word.bytes().enumerate() {
            for (v, bits) in glyph(letter).into_iter().enumerate() {
                for u in 0..5 {
                    if bits & (16 >> u) != 0 {
                        self.dot(x + 6 * i as i32 + u, y + v as i32, ink);
                    }
                }
            }
        }
    }

    pub(super) fn fair_gate(&mut self) {
        let cream = if self.night { 0xffe6ab | AMBIENT } else { LIGHT };
        self.depth = WALL;
        if self.kind == Kind::FairDirectory {
            self.rect(0, 0, 32, 32, PINE[1]);
            self.greenery(8, 22, 4);
            self.greenery(24, 25, 4);
            self.rect(13, 8, 6, 24, LINE);
            self.rect(14, 8, 3, 23, IVORY[2]);
            self.rect(1, 1, 30, 21, LINE);
            self.rect(2, 2, 28, 19, cream);
            self.gate_letters(5, 4, "GATE", BLUE);
            self.gate_letters(14, 13, "5", GREEN);
            return;
        }
        if self.kind == Kind::FairReturn {
            // A continuous opening between the two gateposts. The matching
            // direction sign is on the wall beside the turn from the east.
            self.rect(32, 0, 32, 32, SLATE[2]);
            for y in (2..32).step_by(5) {
                self.courses(32, y, 32, &[SLATE[3], SLATE[1]]);
            }
            for x in [0, 64] {
                self.rect(x, 0, 32, 32, LINE);
                self.rect(x + 1, 1, 30, 30, PINE[1]);
                self.rect(x + 2, 4, 28, 12, cream);
                if x == 0 {
                    self.gate_letters(x + 5, 6, "GATE", BLUE);
                    self.gate_letters(x + 14, 20, "5", GOLD | LIT);
                } else {
                    self.gate_letters(x + 8, 6, "ST.", BLUE);
                    self.gate_letters(x + 5, 20, "PAUL", LIGHT | LIT);
                }
            }
            for x in [40, 56] {
                self.gate_letters(x - 2, 10, "v", LIGHT | LIT);
            }
            return;
        }

        for left in [32, 96] {
            let p = if left == 32 { LAKE } else { PINE };
            self.rect(left, 26, 32, 38, LINE);
            self.rect(left + 1, 28, 30, 35, IVORY[3]);
            self.rect(left + 3, 30, 26, 32, p[1]);
            for x in [left + 5, left + 17] {
                self.window(x, 37, 10, 14, false);
                self.courses(x, 51, 10, &[LINE, LIGHT, BRASS, BEAM]);
            }
            self.depth = TRIM;
            self.courses(left, 31, 32, &[LINE, p[4], p[2], p[1], LINE]);
            self.courses(left, 60, 32, &[p[0], p[3], p[1], LINE]);
            for x in [left + 1, left + 28] {
                self.courses(x, 35, 3, &[IVORY[4], IVORY[3], IVORY[2], BEAM]);
                self.courses(x, 55, 3, &[IVORY[4], IVORY[2], BEAM]);
            }
        }

        self.depth = EAVE;
        for i in 0..9 {
            let x = 10 + 16 * i;
            let p = if i % 2 == 0 { LAKE } else { PINE };
            self.rect(x - 1, 1, 2, 13, LINE);
            self.dot(x, 0, GOLD | LIT);
            for j in 0..11 {
                let top = 1 + (j / 4) % 2;
                self.rect(x + j, top, 1, 8, LINE);
                let cloth = if self.night { p[2] | AMBIENT } else { p[3] };
                self.rect(x + j, top + 1, 1, 6, if j < 4 { cloth } else { p[2] });
                self.dot(x + j, top + 1, p[4] | AMBIENT);
            }
        }
        self.rect(0, 11, 160, 21, LINE);
        self.rect(1, 12, 158, 15, cream);
        self.courses(1, 12, 158, &[SNOW, IVORY[3]]);
        self.courses(1, 27, 158, &[IVORY[2], BEAM, PINE[2], LINE]);
        for x in (4..158).step_by(6) {
            self.rect(x, 28, 2, 2, GOLD | LIT);
        }
        self.depth = PORCH;
        self.gate_letters(20, 17, "MINNESOTA", BLUE);
        self.gate_letters(80, 17, "STATE", GREEN);
        self.gate_letters(116, 17, "FAIR", BLUE);
        // Recessed lintel above the open two-square passage.
        for dx in -16i32..16 {
            let rise = (16 * 16 - dx * dx).isqrt() / 4;
            self.rect(80 + dx, 28, 1, 4, LINE);
            self.rect(80 + dx, 32 - rise, 1, rise, SLATE[2]);
            self.dot(80 + dx, 31 - rise, GOLD | LIT);
        }
        for x in [10, 149] {
            self.rect(x - 5, 14, 11, 12, BLUE);
            self.gate_letters(x - 2, 16, "5", LIGHT | LIT);
        }
    }
}
