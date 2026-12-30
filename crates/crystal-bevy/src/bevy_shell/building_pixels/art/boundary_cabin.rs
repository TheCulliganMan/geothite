//! Isle of Pines. The screen door sits between two banks of windows under
//! a simple front gable, as on Dorothy Molter's Point Cabin.

use super::{EAVE, ICE, LINE, PORCH, SNOW, Sprite, TRIM, WALL};

const SHADE: u32 = 0x392e32;
const TIMBER: u32 = 0x735344;
const SUN: u32 = 0xa47a54;
const SASH: u32 = 0xbfb99c;
const GLAZE: u32 = 0x25414a;

impl Sprite {
    pub(super) fn boundary_cabin(&mut self) {
        self.depth = WALL;
        self.rect(4, 20, 56, 26, LINE);
        for y in (21..44).step_by(4) {
            self.courses(5, y, 54, &[SUN, TIMBER, 0x594138, SHADE]);
            let offset = (y / 4) % 2;
            for x in [4 - offset, 56 + offset] {
                self.rect(x, y, 4, 4, LINE);
                self.courses(x + 1, y, 2, &[SUN, 0xc39361, TIMBER]);
            }
        }

        // The roof recedes behind the ridge. Darken the courses of logs
        // immediately under the projecting rake and sun-bleached fascia.
        self.depth = EAVE;
        for x in 0..64 {
            let distance = x.min(63 - x);
            let top = 15 - distance * 15 / 31;
            let foot = top + 8;
            if distance >= 4 {
                self.rect(x, foot, 1, 25 - foot, SHADE);
                for y in foot + 4..24 {
                    self.dot(x, y, [TIMBER, 0x594138, SHADE][(y % 3) as usize]);
                }
            }
            let moss = if x < 32 { 0x68816a } else { 0x3e6052 };
            self.rect(x, top, 1, 9, LINE);
            self.rect(x, top + 1, 1, 6, if self.snow { SNOW } else { moss });
            self.dot(x, top + 6, if self.snow { ICE } else { 0x253e3b });
            self.dot(x, top + 7, SASH);
            if !self.snow && distance % 7 < 3 {
                self.rect(x, top + 2 + distance % 3, 1, 2, 0x879569);
            }
        }

        self.depth = TRIM;
        for (left, count) in [(6, 2), (35, 3)] {
            let width = count * 5 + 2;
            self.rect(left - 1, 25, width + 2, 13, SHADE);
            self.rect(left, 26, width, 11, SASH);
            for i in 0..count {
                let x = left + 1 + 5 * i;
                self.rect(x, 27, 4, 9, GLAZE);
                self.rect(x, 28, 2, 2, 0x557674);
                self.rect(x, 31, 4, 1, 0x8d9987);
                self.dot(x + 2, 33, 0x557674);
            }
            self.rect(left - 1, 37, width + 2, 1, if self.snow { SNOW } else { SUN });
        }
        let door = self.door;
        self.rect(door - 6, 24, 13, 22, LINE);
        for x in [door - 5, door + 5] {
            self.rect(x, 26, 1, 19, SUN);
        }
        self.rect(door - 4, 27, 9, 9, 0x293337);
        self.rect(door - 4, 36, 9, 1, TIMBER);
        self.rect(door + 3, 37, 2, 2, 0xdfad60);
        self.courses(door - 7, 45, 15, &[SASH, TIMBER, LINE]);

        // A plain slab bench tucked below the larger window.
        self.depth = PORCH;
        for x in [35, 50] {
            self.rect(x, 42, 3, 4, LINE);
            self.rect(x, 42, 1, 3, TIMBER);
        }
        let seat = if self.snow { SNOW } else { 0xd49953 };
        self.courses(33, 39, 22, &[LINE, seat, TIMBER, LINE]);
    }
}
