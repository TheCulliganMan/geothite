//! Bemidji's lakeside winter tableau. A carved woodsman and a loaded
//! runner sled share one snow-capped plinth, well behind the road.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PORCH, SLATE, SNOW,
    Sprite, TRIM, WALL,
};

// Two-pixel chisel cuts give the face a different scale from a walking sprite.
const CARVING: &[&str] = &[
    "        ooooooo       ",
    "      oorrrRRRRo      ",
    "     orrrRrRRRRRo     ",
    "    orrRrRrRRRRRo     ",
    "    oRRRRRRRRRRRRo    ",
    "   orrrrrrrrrRRRRRo   ",
    "   oooooooooooooooo   ",
    "    obbbbbsbbbbboo    ",
    "    obsssssbbssbo     ",
    "    ossoossssooso     ",
    "    ossoossssooso     ",
    "   obssss###ssssbo    ",
    "   obss##sss##ssbo    ",
    "    obbb#####bbbo     ",
    "    obbbb+++bbbbo     ",
    "     obbbboobbbo      ",
    "      obbbbbbbo       ",
    "       oobbboo        ",
    "         ooo          ",
];

impl Sprite {
    pub(super) fn logging_exhibit(&mut self) {
        self.depth = WALL;
        self.courses(2, 80, 124, &[LINE, SNOW, SNOW, ICE, SLATE[2], SLATE[1], LINE]);
        self.courses(0, 87, 128, &[LINE, SLATE[4], SLATE[2], SLATE[2], SLATE[1], LINE]);
        for x in (5..123).step_by(12) {
            self.rect(x, 88, 1, 3, SLATE[1]);
        }
        self.depth = TRIM;
        self.carved_woodsman();
        self.depth = EAVE;
        // Iron runners turn up towards the lake. Three log courses taper
        // to the top, with bark extending back from each end grain.
        for y in [69, 77] {
            self.courses(13, y, 62, &[LINE, SLATE[4], SLATE[2], LINE]);
            self.brace((4, y - 7), (13, y), SLATE);
            self.courses(3, y - 9, 7, &[LINE, ICE, SLATE[1], LINE]);
        }
        for x in [18, 38, 57, 68] {
            self.rect(x, 65, 5, 14, LINE);
            self.rect(x + 1, 66, 2, 12, CEDAR[2]);
        }
        self.courses(10, 65, 66, &[LINE, CEDAR[4], CEDAR[2], CEDAR[1], LINE]);
        for (j, (x, y)) in [(19, 59), (19, 47), (25, 35)].into_iter().enumerate() {
            let count = 5 - j as i32;
            for n in 0..count {
                let u = x + n * 12;
                let rise = 3 + (n % 2);
                for step in 0..8 {
                    self.rect(u + step, y - 6 - step / 2, 10, 13, LINE);
                    self.rect(u + step, y - 5 - step / 2, 9, 11, CEDAR[1]);
                    self.rect(u + step, y - 5 - step / 2, 4, 9, CEDAR[2]);
                }
                self.girder((u - 1, y - 4), (u + 6, y - 4 - rise), CEDAR[4]);
                if self.snow && j==2 { for step in 0..9 {self.rect(u+step,y-6-step/2,8,2,SNOW);self.dot(u+step,y-4-step/2,ICE);} }
                for dy in -6i32..=6 {
                    for dx in -6i32..=6 {
                        let ink = match dx * dx + dy * dy {
                            0..=2 | 10..=13 => CEDAR[2],
                            3..=9 => CEDAR[3],
                            14..=21 if dy <= 0 => CEDAR[4],
                            14..=21 => CEDAR[3],
                            22..=30 => CEDAR[1],
                            31..=40 => LINE,
                            _ => continue,
                        };
                        self.dot(u + dx, y + dy, ink);
                    }
                }
            }
        }
        for x in [21, 54] {
            self.brace((x + 8, 27), (x, 67), CEDAR);
            self.courses(x, 62, 6, &[LINE, GOLD, BRASS, LINE]);
        }
        self.drift(24, 26, 43);
        self.drift(7, 80, 17);
        self.drift(94, 80, 27);
        self.depth = PORCH;
        self.courses(58, 44, 10, &[LINE, BRASS, LINE]);
        self.rect(58, 47, 10, 12, LINE);
        self.rect(60, 48, 6, 9, BRASS | LIT);
        self.rect(61, 49, 4, 7, GOLD | LIT);
        self.rect(62, 51, 2, 5, LIGHT | LIT);
        self.courses(57, 59, 12, &[LINE, BRASS, BEAM, LINE]);
        self.rect(45, 84, 36, 8, LINE);
        self.courses(46, 85, 34, &[LIGHT, GOLD, BRASS, BRASS, BRASS, BEAM]);
        for x in [48, 78] {
            self.dot(x, 87, BEAM);
        }
        self.rect(53, 87, 20, 1, CEDAR[1]);
        self.rect(56, 89, 14, 1, CEDAR[1]);
    }

    fn carved_woodsman(&mut self) {
        for x in [79, 99] {
            self.rect(x, 53, 16, 24, LINE);
            self.rect(x + 1, 55, 13, 21, LAKE[1]);
            self.rect(x + 2, 56, 6, 18, LAKE[2]);
            self.courses(x - 2, 70, 19, &[LINE, CEDAR[2], CEDAR[1], BEAM]);
            self.courses(x - 5, 74, 22, &[LINE, CEDAR[2], CEDAR[1], BEAM, LINE, LINE]);
        }
        // Checkered shirt with an outstretched mitten holding the lantern.
        for y in 32..58 {
            let inset = (38 - y).max(0);
            let a = if y < 43 { 64 + inset } else { 77 };
            let b = 122 - inset - (y - 45).max(0) / 2;
            self.rect(a - 1, y, b - a + 2, 1, LINE);
            for x in a..b {
                let color = match ((x / 5) % 2, (y / 5) % 2) {
                    (0, 0) => BERRY[3],
                    (1, 1) => BERRY[0],
                    _ => BERRY[2],
                };
                self.dot(x,y,if self.snow&&y<35&&(x+3)%8<5{ICE}else{color});
            }
        }
        self.courses(77, 53, 40, &[LINE, BEAM, BEAM, LINE, LINE]);
        self.rect(91, 52, 10, 7, GOLD);
        self.rect(93, 54, 6, 3, LINE);
        for x in [82, 106] {
            self.rect(x, 35, 4, 18, LINE);
            self.rect(x + 1, 35, 2, 17, IVORY[3]);
            self.dot(x + 1, 50, GOLD);
        }
        for (x, y) in [(58, 34), (111, 49)] {
            self.rect(x, y, 10, 10, LINE);
            self.rect(x + 1, y + 1, 8, 7, CEDAR[3]);
            self.rect(x + 1, y + 6, 8, 2, CEDAR[1]);
        }
        self.depth = EAVE;
        for (row, line) in CARVING.iter().enumerate() {
            for (column, mark) in line.bytes().enumerate() {
                let ink = match mark {
                    b'o' => LINE,
                    b'b' => BEAM,
                    b'r' if self.snow&&row<4 => SNOW,
                    b'R' if self.snow&&row<4 => ICE,
                    b'r' => BERRY[3],
                    b'R' => BERRY[2],
                    b's' => IVORY[3],
                    b'#' => CEDAR[3],
                    b'+' => LIGHT,
                    _ => continue,
                };
                self.rect(74 + column as i32 * 2, 3 + row as i32 * 2, 2, 2, ink);
            }
        }
    }
}
