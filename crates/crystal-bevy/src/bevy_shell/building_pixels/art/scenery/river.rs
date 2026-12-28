//! Mississippi valley masonry. On both sites, the exposed foundations
//! meet a solid tree line and have no implied street-level door.

use super::super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT,
    PINE, PORCH, SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn flour_mill(&mut self) {
        if self.night {
            self.fixtures.chimneys.push([15, 3]);
            self.fixtures.signs.push([48, 24]);
        }
        self.fixtures.eave = Some(38);
        // Offset flue, iron hoops and the copper seams of the long roof.
        self.depth = WALL;
        self.rect(9, 5, 13, 36, LINE);
        self.rect(10, 6, 11, 34, BRICK[1]);
        self.rect(11, 7, 6, 32, BRICK[3]);
        for y in [10, 16, 22, 28] {
            self.courses(9, y, 13, &[BRICK[1], SLATE[1]]);
        }
        self.courses(7, 3, 17, &[LINE, STONE[4], STONE[2], BEAM, LINE]);
        self.rect(3, 34, 90, 89, LINE);
        self.rect(4, 34, 88, 87, BRICK[2]);
        for y in (36..119).step_by(4) {
            self.rect(4, y, 88, 1, BRICK[1]);
            for x in (5 + y % 8..88).step_by(10) {
                self.rect(x, y, 1, 4, BRICK[1]);
                if (x / 10 + y / 4) % 3 == 0 {
                    self.rect(x + 1, y + 1, 3, 1, BRICK[3]);
                }
            }
        }
        for x in [4, 21, 38, 55, 72, 89] {
            self.rect(x, 37, 3, 82, BRICK[1]);
            self.rect(x, 38, 2, 81, BRICK[3]);
            self.dot(x, 40, BRICK[4]);
        }
        self.depth = TRIM;
        for y in [43, 64] {
            for x in (9..86).step_by(17) {
                self.window(x, y, 10, 13, false);
                for u in -6i32..=6 {
                    let top = y - 3 + u.abs().pow(2) / 10;
                    self.courses(x + 5 + u, top, 1, &[BEAM, STONE[3], LINE]);
                }
                self.courses(x - 1, y + 13, 12, &[STONE[4], STONE[1], BEAM]);
            }
        }
        self.courses(3, 59, 90, &[STONE[3], BRICK[1]]);
        self.courses(2, 81, 92, &[BEAM, STONE[4], STONE[2], LINE]);
        self.depth = EAVE;
        self.slope(18, 36);

        // Hoist loft, its peak over the projecting flour sign.
        for x in 26..=70i32 {
            let top = 2 + (x - 48).abs() / 2;
            self.rect(x, top, 1, 33 - top, LINE);
            if (27..=69).contains(&x) {
                let slat = if x % 5 == 0 { BRICK[1] } else { BRICK[3] };
                self.rect(x, top + 2, 1, 29 - top, slat);
            }
            self.courses(x, top, 1, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        }
        for x in [42, 47, 52] {
            self.rect(x, 11, 3, 6, LINE);
            self.rect(x + 1, 12, 1, 4, GOLD | LIT);
        }
        self.rect(28, 17, 41, 15, LINE);
        self.rect(29, 18, 39, 13, IVORY[3]);
        self.rect(30, 19, 37, 11, BERRY[1]);
        self.motif(
            34,
            21,
            &[
                "+++++ +      +++  +   + ++++ ",
                "+     +     +   + +   + +   +",
                "+     +     +   + +   + +   +",
                "++++  +     +   + +   + ++++ ",
                "+     +     +   + +   + + +  ",
                "+     +     +   + +   + +  + ",
                "+     +++++  +++   +++  +   +",
            ],
            IVORY,
        );
        self.courses(26, 31, 45, &[LINE, IVORY[4], BRASS, BEAM, LINE]);
        self.depth = TRIM;
        self.rect(7, 84, 47, 35, SLATE[0]);
        for x in [8, 14, 19, 41, 47] {
            self.rect(x, 85, 4, 35, LAKE[2]);
            self.rect(x + 1, 85, 2, 35, COPPER[3]);
            for y in (85 + x % 6..111).step_by(9) {
                self.rect(x + 2, y, 1, 5, ICE);
            }
        }
        self.courses(2, 119, 92, &[LINE, STONE[3], STONE[2], STONE[1], LINE]);
        for dx in [62, 76] {
            self.window(dx, 91, 10, 18, false);
            self.courses(dx - 1, 110, 12, &[LIGHT, STONE[2], BEAM]);
        }
        self.lantern(72, 83);
        self.depth = PORCH;
        self.mill_race();
        for x in [61, 78, 88] {
            self.greenery(x, 125, 2);
        }
    }

    fn mill_race(&mut self) {
        let (cx, cy) = (30, 99);
        let spokes = [
            (0, -22), (11, -19), (19, -11), (22, 0), (19, 11), (11, 19),
            (0, 22), (-11, 19), (-19, 11), (-22, 0), (-19, -11), (-11, -19),
        ];
        for (u, v) in spokes {
            self.brace((cx, cy), (cx + u, cy + v), CEDAR);
        }
        for dx in -24i32..=24 {
            for dy in -24i32..=24 {
                let lit = dx + dy < 1;
                let color = match dx * dx + dy * dy {
                    0..=4 => LIGHT,
                    5..=9 | 26..=38 | 302..=343 | 488..=541 => LINE,
                    10..=25 => if lit { GOLD } else { BRASS },
                    344..=386 => if lit { CEDAR[4] } else { CEDAR[1] },
                    387..=487 => if lit { CEDAR[3] } else { CEDAR[2] },
                    _ => continue,
                };
                self.dot(cx + dx, cy + dy, color);
            }
        }
        for (u, v) in spokes {
            let (x, y) = (cx + u, cy + v);
            self.rect(x - 1, y - 1, 3, 3, LINE);
            self.dot(x, y, GOLD);
            self.dot(x, y - 1, STONE[3]);
        }
        for x in 5_i32..55 {
            let lip = 120 + (x % 9 - 4).abs() / 2;
            self.courses(x, lip, 1, &[SNOW, ICE, LAKE[3], LAKE[1], LINE]);
            if x % 7 == 1 {
                self.dot(x + 1, lip - 2, ICE);
            }
        }
    }

    pub(super) fn water_tower(&mut self) {
        // A broad polygonal tank rests on arched, buttressed piers. Open
        // spans retain the dark tree line behind the foundations.
        let stone = [0x34304a, 0x64596a, 0xae8e7e, 0xe3bd8f, 0xffe3b6];
        self.depth = WALL;
        for x in 8i32..56 {
            let pier = (x - 8) % 16;
            let drop = 6 + (50 - (pier - 8).pow(2)).max(0).isqrt();
            self.rect(x, 47, 1, 20 - drop, stone[1]);
            self.courses(x, 65 - drop, 1, &[stone[4], stone[2], stone[0]]);
        }
        for x in [9, 24, 40, 55] {
            self.rect(x - 3, 48, 7, 40, LINE);
            self.rect(x - 2, 49, 5, 39, stone[2]);
            self.rect(x - 2, 49, 2, 39, stone[3]);
            for y in (61..86).step_by(6) {
                self.rect(x - 2, y, 5, 1, stone[1]);
            }
            self.courses(x - 4, 51, 9, &[LINE, stone[4], stone[2], stone[1]]);
            self.courses(x - 5, 85, 11, &[LINE, stone[4], stone[2], stone[1], LINE]);
        }
        self.depth = TRIM;
        for dx in -27i32..=27 {
            let x = 32 + dx;
            let curve = 4 - dx * dx / 162;
            let face: usize = match dx {
                -27 | 27 => 0,
                -26..=-21 | 12..=20 => 2,
                -20..=-12 => 4,
                -11..=11 => 3,
                _ => 1,
            };
            self.rect(x, 20, 1, 28 + curve, stone[face]);
            for y in [23, 29, 35, 41] {
                self.dot(x, y + curve, stone[face.saturating_sub(1)]);
            }
            self.courses(x, 44 + curve, 1, &[LINE, stone[4], stone[2], stone[1], LINE]);
            let roof = 4 + dx.abs() / 2;
            self.rect(x, roof, 1, 17 + curve - roof, COPPER[if dx < 0 { 3 } else { 2 }]);
            self.courses(x, roof, 1, &[LINE, COPPER[4], COPPER[2]]);
            if dx % 6 == 0 {
                self.rect(x, roof + 2, 1, 15 + curve - roof, COPPER[1]);
            }
            if self.snow {
                // Heavy powder rests on the sloping copper crown, with the
                // lower edge and original standing-seam metal still visible.
                let deep=(17+curve-roof-2).max(0);
                if deep>0 {self.rect(x,roof+1,1,(deep*3/4).max(1),SNOW);}
                if dx%6==0 && deep>2 {self.dot(x,roof+2,ICE);}
                self.courses(x,17+curve,1,&[LINE, SNOW, ICE, LINE]);
            } else {self.courses(x, 17 + curve, 1, &[LINE, ICE, SLATE[2], LINE]);}
        }
        self.depth = PORCH;
        self.courses(31, 0, 3, &[LINE, GOLD | LIT, BRASS, LINE, LINE]);
        self.motif(
            24,
            27,
            &[
                "     ooooooo     ", "   oo..+++..oo   ", "  o.....+.....o  ",
                " o.....+++.....o ", " o..+..+++..+..o ", "o....+++++++....o",
                "o..+++++#+++++..o", "o++++++###++++++o", "o..+++++#+++++..o",
                "o....+++++++....o", " o..+..+++..+..o ", " o.....+++.....o ",
                "  o.....+.....o  ", "   oo..+++..oo   ", "     ooooooo     ",
            ],
            [LINE, PINE[1], COPPER[2], BRASS, LIGHT | LIT],
        );
        for x in [8, 55] {
            self.lantern(x, 54);
        }
        for x in [4, 16, 32, 48, 61] {
            self.greenery(x, 94, if x == 32 { 1 } else { 2 });
        }
    }
}
