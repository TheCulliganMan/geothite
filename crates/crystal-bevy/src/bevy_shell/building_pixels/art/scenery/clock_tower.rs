//! Rochester's brick clock tower overlooks the west turn of the garden walk.

use super::super::{
    BEAM, BRASS, BRICK, COPPER, EAVE, GOLD, IVORY, LIGHT, LINE, LIT, PORCH, STONE, Sprite, TRIM,
    WALL,
};

impl Sprite {
    pub(super) fn clock_tower(&mut self) {
        // Three setbacks echo the skyline on Rochester's arrival print.
        self.depth = WALL;
        for (x, y, width) in [(2, 46, 59), (8, 36, 47), (12, 12, 39)] {
            self.rect(x, y, width, 88 - y, LINE);
            self.rect(x + 1, y + 1, width - 2, 86 - y, BRICK[2]);
            for course in (y + 5..86).step_by(4) {
                self.rect(x + 1, course, width - 2, 1, BRICK[1]);
                for joint in (x + 2 + course % 8..x + width - 2).step_by(9) {
                    self.rect(joint, course - 3, 1, 3, BRICK[1]);
                    self.rect(joint + 1, course - 3, 2, 1, BRICK[3]);
                }
            }
            self.courses(x - 1, y, width + 2, &[LINE, COPPER[4], COPPER[2], LINE, STONE[4]]);
        }

        // The winding-room entrance occupies the two bays just left of the dial.
        self.depth = TRIM;
        for x in [3, 13, 35, 46, 56] {
            let top = if x == 13 || x == 46 { 17 } else { 53 };
            self.rect(x, top, 4, 85 - top, BEAM);
            self.rect(x, top, 3, 84 - top, STONE[2]);
            self.rect(x, top, 1, 84 - top, STONE[4]);
            self.courses(x - 1, 81, 6, &[LINE, STONE[4], STONE[2], BEAM]);
        }
        for x in [7, 39, 50] {
            self.window(x, 58, 6, 20, false);
            self.courses(x, 70, 6, &[BEAM, IVORY[3]]);
        }
        self.courses(1, 85, 61, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        self.courses(0, 90, 63, &[LINE, STONE[3], STONE[1], LINE]);

        self.depth = EAVE;
        self.courses(10, 49, 43, &[LINE, STONE[4], GOLD, BRASS, BEAM, LINE]);
        for x in (13..52).step_by(6) {
            self.rect(x, 54, 3, 2, BEAM);
            self.dot(x, 54, STONE[3]);
        }
        for (x, y, width) in [(11, 11, 41), (17, 6, 29), (24, 2, 15)] {
            self.courses(
                x,
                y,
                width,
                &[LINE, COPPER[4], COPPER[3], COPPER[2], COPPER[1], LINE],
            );
            for rib in (x + 2..x + width - 1).step_by(6) {
                self.rect(rib, y + 1, 1, 4, COPPER[1]);
                self.rect(rib + 1, y + 1, 1, 3, COPPER[4]);
            }
        }
        self.depth = PORCH;
        self.clock_face(31, 33);
        self.oak_door();
        self.courses(12, 66, 24, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        self.lantern(24, 56);
        for x in [4, 11, 44, 51, 58] {
            self.greenery(x, 95, if x == 11 || x == 51 { 2 } else { 1 });
        }
    }

    // The enamel dial carries the same four o'clock hands as the town print.
    fn clock_face(&mut self, x: i32, y: i32) {
        for dy in -15..=15 {
            for dx in -15..=15 {
                let ink = match dx * dx + dy * dy {
                    0..=131 => LIGHT | LIT,
                    132..=157 => IVORY[3] | LIT,
                    158..=180 => LINE,
                    181..=207 if dx + dy < 0 => GOLD,
                    181..=207 => BRASS,
                    208..=232 => LINE,
                    _ => continue,
                };
                self.dot(x + dx, y + dy, ink);
            }
        }
        for sign in [-1, 1] {
            self.rect(x - 1, y + sign * 10 - 1, 3, 3, LINE);
            self.rect(x + sign * 10 - 1, y - 1, 3, 3, LINE);
            for side in [-1, 1] {
                self.dot(x + sign * 9, y + side * 5, BEAM);
                self.dot(x + sign * 5, y + side * 9, BEAM);
            }
        }
        self.rect(x - 1, y - 8, 2, 10, LINE);
        for offset in 0..=1 {
            self.girder((x, y + offset), (x + 6, y + 3 + offset), LINE);
        }
        self.rect(x - 1, y - 1, 3, 3, BEAM);
        self.dot(x, y, GOLD);
    }
}
