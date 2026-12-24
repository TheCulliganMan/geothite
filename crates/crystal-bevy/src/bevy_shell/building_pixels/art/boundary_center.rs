//! The Boundary Waters visitor center at the north end of the Ely road.

use super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, LAKE, LIGHT, LINE, LIT, PINE, PORCH, SLATE,
    SNOW, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn boundary_center(&mut self) {
        self.wall = CEDAR;
        self.roof = [0x142b43, 0x214c59, 0x286968, 0x3e8e84, 0x8acab3];
        self.boundary_wings();
        self.depth = EAVE;
        self.slope(6, 57);
        self.chimney(153);
        // Low shed dormers keep the long roofline below the main lodge crest.
        for x in [15, 143] {
            self.rect(x - 2, 22, 39, 22, self.roof[0]);
            self.rect(x, 23, 34, 19, CEDAR[2]);
            for dx in [2, 13, 24] {
                self.window(x + dx, 26, 9, 12, false);
            }
            self.courses(x - 3, 21, 40, &[LINE, self.roof[3], self.roof[1], LINE]);
            if self.snow {
                self.drift(x - 2, 20, 38);
            }
        }
        self.boundary_porch();
        self.boundary_crest();
    }

    fn boundary_wings(&mut self) {
        self.depth = WALL;
        self.rect(3, 55, 186, 68, LINE);
        for y in (58..105).step_by(5) {
            self.courses(
                5,
                y,
                182,
                &[CEDAR[1], CEDAR[3], CEDAR[2], CEDAR[2], CEDAR[1]],
            );
        }
        for y in (105..121).step_by(4) {
            for x in (6..179).step_by(12) {
                let inset = if y % 8 == 1 { 0 } else { 5 };
                let stone = if (x + y) % 5 < 2 { STONE[1] } else { SLATE[1] };
                self.courses(x + inset, y, 11, &[STONE[2], stone, stone]);
            }
        }
        self.depth = TRIM;
        for x in [6, 57, 128, 179] {
            self.rect(x, 58, 7, 48, BEAM);
            self.rect(x + 1, 59, 4, 44, CEDAR[2]);
            self.rect(x + 1, 59, 1, 44, CEDAR[4]);
        }
        for x in [15, 140] {
            self.rect(x - 2, 61, 41, 30, CEDAR[0]);
            for dx in [0, 19] {
                self.window(x + dx, 64, 18, 22, false);
            }
            self.courses(x - 2, 89, 41, &[CEDAR[4], CEDAR[2], BEAM]);
        }
        self.depth = PORCH;
        for x in [9, 182] {
            self.spruce(x, 123);
        }
        // The west display case shows a portage between two lakes.
        self.rect(20, 94, 36, 22, LINE);
        self.rect(22, 96, 32, 18, CEDAR[3]);
        self.rect(23, 97, 30, 16, LIGHT);
        self.motif(
            24,
            98,
            &[
                "  ###=    ++           ...  ",
                "  .###   +++      +   ....+ ",
                "   .##===         +++  ...  ",
                "  #====##     oo  +++       ",
                " .###=##=  oo      .#=      ",
                "  .#==#=          .##=    + ",
                "    ==#   ++   oo  .##==++  ",
                " +   .   +++        .##=    ",
                " +++     +++    oo  .##===  ",
                "          +        .===##=  ",
                "    +  ..        .======    ",
                "    +  ...    +    .#=      ",
                "            +++       +++   ",
            ],
            [BERRY[2], PINE[1], LAKE[3], COPPER[4], PINE[3]],
        );
        // Hulls stored upside down on the east rack.
        for x in [141, 165] {
            self.rect(x, 95, 4, 26, LINE);
            self.rect(x + 1, 96, 2, 24, CEDAR[3]);
        }
        for (y, p) in [(96, BERRY), (106, COPPER)] {
            for dx in -20i32..20 {
                let bow = (dx.abs() - 11).max(0).pow(2) / 12;
                let x = 155 + dx;
                self.rect(x, y + bow, 1, 8 - bow, LINE);
                if bow < 5 {
                    self.rect(x, y + bow + 1, 1, 6 - bow, p[2]);
                    self.dot(x, y + bow + 1, p[4]);
                }
            }
            self.courses(136, y + 7, 38, &[LINE, CEDAR[3], BEAM]);
        }
    }

    fn boundary_porch(&mut self) {
        self.depth = TRIM;
        self.rect(59, 73, 74, 52, LINE);
        self.rect(63, 80, 66, 43, CEDAR[0]);
        let glass = if self.night {
            [BRASS | LIT, GOLD | LIT, LIGHT | LIT, SNOW | LIT]
        } else {
            [COPPER[1], COPPER[2], COPPER[3], ICE]
        };
        for x in [79, 88, 97, 106] {
            self.rect(x, 85, 7, 5, glass[0]);
            self.rect(x + 1, 86, 5, 3, glass[2]);
            self.rect(x + 2, 86, 3, 2, glass[3]);
        }
        // Each 16px leaf sits on its own DOOR cell. The runner ends flush
        // with the plot so the road is clear even beside the stone piers.
        for x in [self.door - 16, self.door] {
            self.rect(x, 91, 16, 33, LINE);
            self.rect(x + 1, 92, 14, 31, CEDAR[3]);
            self.rect(x + 2, 93, 12, 29, BEAM);
            if self.night {
                self.fixtures.pane(x + 3, 94, 10, 24);
            }
            self.depth = WALL;
            for dx in 0..10 {
                let y = 103 - dx;
                self.rect(x + 3 + dx, 94, 1, 24, glass[1]);
                self.rect(x + 3 + dx, 94, 1, y - 93, glass[2]);
                self.rect(x + 3 + dx, y, 1, 2, glass[3]);
                self.rect(x + 3 + dx, y + 5, 1, 1, glass[2]);
            }
            self.depth = TRIM;
            self.courses(x + 2, 101, 12, &[LINE, CEDAR[3]]);
            self.courses(x + 2, 118, 12, &[LINE, GOLD, BRASS, CEDAR[1]]);
            let handle = if x < self.door { x + 11 } else { x + 4 };
            self.rect(handle - 1, 108, 3, 8, LINE);
            self.rect(handle, 109, 1, 6, GOLD);
            self.dot(handle, 109, LIGHT);
        }
        self.depth = PORCH;
        for (x, lamp) in [(61, 73), (121, 118)] {
            self.rect(x, 79, 10, 36, LINE);
            self.rect(x + 1, 80, 8, 33, CEDAR[1]);
            self.rect(x + 2, 81, 5, 31, CEDAR[2]);
            self.rect(x + 2, 82, 2, 30, CEDAR[3]);
            self.courses(x - 2, 85, 14, &[LINE, CEDAR[3], BEAM, LINE]);
            self.rect(x - 2, 111, 14, 14, LINE);
            for y in [112, 116, 120] {
                self.courses(x - 1, y, 12, &[STONE[3], STONE[2], STONE[1]]);
            }
            self.lantern(lamp, 92);
        }
        self.stoop(16);
    }

    fn boundary_crest(&mut self) {
        let c = self.door;
        self.depth = EAVE;
        // A broad clipped ridge, with its cedar fascia above the porch.
        for dx in -43i32..43 {
            let d = dx.max(-1 - dx);
            let y = 3 + (d - 9).max(0) * 2 / 3;
            let board = match dx.rem_euclid(6) {
                0 => LINE,
                1 => CEDAR[2],
                _ => CEDAR[1],
            };
            self.rect(c + dx, y, 1, 82 - y, if d < 40 { board } else { LINE });
            let cap = if self.snow { SNOW } else { self.roof[4] };
            self.courses(
                c + dx,
                y,
                1,
                &[LINE, cap, cap, self.roof[3], self.roof[1], LINE],
            );
            self.courses(c + dx, y + 6, 1, &[CEDAR[4], CEDAR[2], BEAM, LINE]);
        }
        self.courses(
            54,
            79,
            84,
            &[LINE, CEDAR[4], CEDAR[2], CEDAR[1], LINE, LINE],
        );
        // Two maple paddles cross behind the raised enamel lake medallion.
        self.depth = PORCH;
        for dir in [-1, 1] {
            for dx in -34i32..=34 {
                let x = c + dir * dx;
                let y = 53 - dx * 3 / 5;
                let blade = (5 - (dx - 29).abs() / 2).clamp(1, 5);
                self.rect(x, y - blade - 1, 1, 2 * blade + 3, LINE);
                self.rect(x, y - blade, 1, 2 * blade + 1, BRASS);
                self.rect(x, y - blade, 1, blade, GOLD);
                self.dot(x, y - blade, LIGHT);
            }
        }
        for y in -24i32..=24 {
            for x in -24i32..=24 {
                let radius = x * x + y * y;
                let ink = match radius {
                    577.. => continue,
                    485.. => LINE,
                    401.. => GOLD,
                    362.. => PINE[0],
                    _ if y > 6 => COPPER[2],
                    _ if (x - 7).pow(2) + (y + 6).pow(2) < 37 => LIGHT,
                    _ if y < -7 => BERRY[3],
                    _ if y < 0 => BRASS,
                    _ => GOLD,
                };
                self.dot(c + x, 50 + y, ink);
            }
        }
        for (dx, height) in [(-12, 13), (-6, 23), (1, 15), (13, 11)] {
            for i in 0..height {
                let branch = (i + 2) / 4 - i32::from(i % 5 == 0);
                let span = branch.max(0);
                self.rect(c + dx - span, 56 - height + i, 2 * span + 1, 1, PINE[0]);
            }
        }
        self.rect(c - 17, 55, 35, 2, PINE[0]);
        for (dx, y, width) in [(-15, 59, 8), (2, 58, 11), (-6, 61, 9), (4, 63, 6)] {
            self.rect(c + dx, y, width, 1, ICE);
        }
        // The hull hangs low enough to be visible on the approach from Ely.
        for dx in -32i32..32 {
            let bend = (dx.max(-1 - dx) - 15).max(0).pow(2);
            let gunwale = 66 - bend / 32;
            let keel = 77 - bend / 14;
            let x = c + dx;
            self.rect(x, gunwale, 1, keel - gunwale + 1, LINE);
            if keel - gunwale > 3 {
                self.rect(x, gunwale + 1, 1, keel - gunwale - 1, BERRY[1]);
                self.courses(x, gunwale + 1, 1, &[LIGHT, BRASS]);
                self.rect(x, gunwale + 3, 1, keel - gunwale - 4, BERRY[2]);
                self.dot(x, gunwale + 3, BERRY[3]);
            }
        }
    }
}
