//! Ryan and Adena's timber cabin above the Baptism River on Route 11.

use super::{EAVE, ICE, Ink, LINE, LIT, PORCH, SNOW, Sprite, TRIM, WALL};

const BARK: Ink = 0x482f36;
const CEDAR: Ink = 0x825342;
const HONEY: Ink = 0xcc8150;
const SUN: Ink = 0xffc97d;
const SPRUCE: Ink = 0x20544e;
const SASH: Ink = 0x5aa77a;

impl Sprite {
    pub(super) fn sawtooth_cabin(&mut self) {
        self.depth = WALL;
        self.rect(3, 18, 58, 27, LINE);
        for y in (21..42).step_by(3) {
            self.courses(4, y, 56, &[CEDAR, 0x623d38, BARK]);
        }
        self.sawtooth_roof();
        self.depth = TRIM;
        for x in [3, 58] {
            self.rect(x, 22, 3, 21, BARK);
            self.rect(x, 22, 1, 19, HONEY);
        }
        self.sawtooth_windows(6, 2);
        self.sawtooth_windows(33, 5);
        self.sawtooth_porch();
    }

    fn sawtooth_roof(&mut self) {
        // Charcoal shingles recede behind the cross gable.
        self.depth = WALL;
        let course = if self.snow {
            [SNOW, SNOW, ICE]
        } else {
            [0x526070, 0x364052, LINE]
        };
        for row in 0..6 {
            let inset = 5 - row;
            let y = 3 + 3 * row;
            self.rect(inset, y, 64 - 2 * inset, 3, LINE);
            self.courses(inset + 1, y, 62 - 2 * inset, &course);
            if !self.snow {
                for x in (inset + 2 + row % 2 * 3..62 - inset).step_by(7) {
                    self.rect(x, y, 1, 2, 0x293043);
                }
            }
        }

        // A stack of split stone with a projecting cap on the east slope.
        self.depth = TRIM;
        self.rect(48, 1, 10, 15, LINE);
        for y in [3, 6, 9, 12] {
            self.courses(49, y, 8, &[0xdab397, 0x90777a]);
            self.rect(55, y, 2, 2, 0x66596b);
            self.rect(50 + y % 6, y, 1, 2, LINE);
        }
        let cap = if self.snow { SNOW } else { 0xdec7af };
        self.courses(47, 0, 12, &[LINE, cap, LINE]);

        // The projecting rake steps two pixels across for every pixel up.
        self.depth = EAVE;
        let roof = if self.snow {
            [SNOW, ICE]
        } else {
            [0x647785, 0x293043]
        };
        for x in 0i32..64 {
            let top = (x.max(63 - x) - 32) / 2;
            let trim = if x < 32 { SUN } else { HONEY };
            if (4..60).contains(&x) {
                let board = [BARK, 0x65423b, CEDAR, 0x65423b][x as usize % 4];
                self.rect(x, top + 6, 1, 14 - top, board);
            }
            self.courses(x, top, 1, &[LINE, roof[0], roof[1], trim, CEDAR, LINE]);
        }
        self.courses(2, 20, 60, &[HONEY, CEDAR, LINE]);

        // The round amber window reads as a sunset behind two overlapping
        // ridges cut into the timber trim. Keep the lower valley off center.
        let glass = if self.night { LIT | 0xffbb55 } else { 0xffdf87 };
        for (i, width) in [4, 6, 8, 8, 8, 8, 6, 4].into_iter().enumerate() {
            self.rect(31 - width / 2, 7 + i as i32, width + 2, 1, LINE);
        }
        for (i, width) in [4, 6, 6, 6, 6, 4].into_iter().enumerate() {
            self.rect(32 - width / 2, 8 + i as i32, width, 1, glass);
        }
        for x in 13i32..51 {
            let high = (x - 25).abs().min((x - 38).abs() + 1);
            let low = (x - 19).abs().min((x - 35).abs()).min((x - 45).abs());
            let back = (12 + high * 2 / 3).min(19);
            let front = (16 + low / 2).min(19);
            self.rect(x, back, 1, 20 - back, 0x395772);
            self.dot(x, back, 0x92c6c8);
            self.rect(x, front, 1, 20 - front, 0x173844);
            self.dot(x, front, SASH);
        }
    }

    fn sawtooth_windows(&mut self, left: i32, panes: i32) {
        let width = 5 * panes;
        self.rect(left - 1, 23, width + 2, 14, LINE);
        self.rect(left, 24, width, 12, SPRUCE);
        for pane in 0..panes {
            let x = left + 5 * pane;
            self.rect(x, 24, 1, 12, SASH);
            if self.night {
                self.rect(x + 1, 25, 4, 10, LIT | 0xe78442);
                self.rect(x + 1, 26, 3, 7, LIT | 0xffcf70);
            } else {
                // Birch light on the upper panes, dark conifers below.
                self.rect(x + 1, 25, 4, 10, 0x244656);
                self.rect(x + 1, 25, 4, 5, 0x418894);
                self.rect(x + 1, 26, 2, 2, 0x97d9cd);
                self.rect(x + 1, 30, 4, 2 + pane % 3, 0x34747d);
                self.dot(x + 2, 30, 0x97d9cd);
            }
            self.rect(x + 1, 28, 4, 1, SPRUCE);
        }
        self.rect(left, 35, width, 1, SASH);
    }

    fn sawtooth_porch(&mut self) {
        let door = self.door;
        self.rect(door - 7, 23, 15, 21, LINE);
        self.rect(door - 5, 25, 11, 18, 0xb44e31);
        self.rect(door - 4, 26, 9, 9, BARK);
        let glass = if self.night { LIT | 0xffda79 } else { 0xffae50 };
        for x in [door - 3, door + 1] {
            self.rect(x, 27, 3, 3, glass);
            self.rect(x, 31, 3, 3, glass);
            self.rect(x, 36, 3, 6, 0x883b32);
        }
        self.rect(door + 4, 35, 2, 2, SUN);
        self.rect(door - 7, 23, 1, 20, HONEY);
        self.rect(door + 7, 23, 1, 20, CEDAR);

        self.depth = PORCH;
        self.courses(1, 43, 62, &[HONEY, CEDAR, HONEY, BARK, LINE]);
        let cap = if self.snow { SNOW } else { SUN };
        for (left, right) in [(2, door - 9), (door + 9, 61)] {
            for x in (left..right).step_by(4) {
                self.rect(x, 39, 2, 5, BARK);
                self.rect(x, 39, 1, 5, HONEY);
            }
            self.courses(left, 37, right - left + 1, &[cap, CEDAR, BARK]);
            for x in [left, right] {
                self.rect(x - 1, 36, 3, 9, BARK);
                self.rect(x, 36, 1, 8, HONEY);
                self.rect(x - 1, 36, 3, 1, cap);
            }
        }
        self.courses(door - 6, 43, 13, &[SUN, CEDAR]);
        self.courses(door - 7, 45, 15, &[HONEY, SUN, CEDAR]);
    }
}
