//! A low, open-sided cedar shelter on the Superior walk.

use super::{BEAM, BRASS, CEDAR, COPPER, EAVE, GOLD, IVORY, LIGHT, LINE, PINE, PORCH, Sprite, WALL};

impl Sprite {
    pub(super) fn shore_gate(&mut self) {
        self.depth = WALL;
        self.rect(32, 26, 64, 38, LINE);
        self.rect(34, 32, 60, 30, PINE[0]);
        for step in 0..5 {
            self.rect(37 + step * 11, 32, 10, 30, PINE[1]);
        }
        // A boardwalk at each end, with the same green runner as the
        // interior. The woven chevrons point into the side carpet warps.
        for east in [false, true] {
            let inward = |u| if east { 127 - u } else { u };
            for u in 0..36 {
                let x = inward(u);
                let wood = match u % 6 {
                    0 => BEAM,
                    1 => CEDAR[4],
                    5 => CEDAR[1],
                    _ => CEDAR[3],
                };
                let outside=if self.snow && u<14 && u%6!=0 {
                    if u%6==5 {0x9eafb7}else{0xdce8eb}
                }else{wood};
                self.rect(x, 32, 1, 32, outside);
                for y in [33, 62] {
                    if u % 6 == 3 {
                        self.dot(x, y, BEAM);
                    }
                }
                if u >= 14 {
                    let rug = if u < 28 { PINE[2] } else { PINE[1] };
                    self.rect(x, 34, 1, 28, rug);
                    self.courses(x, 34, 1, &[LINE, GOLD, PINE[0]]);
                    self.courses(x, 59, 1, &[PINE[0], GOLD, LINE]);
                }
            }
            for y in [40, 55] {
                for dy in -4i32..=4 {
                    let tip = 26 - dy.abs();
                    self.dot(inward(tip + 1), y + dy, PINE[0]);
                    self.dot(inward(tip), y + dy, LIGHT);
                    self.dot(inward(tip - 1), y + dy, GOLD);
                }
            }
        }

        // Flared copper eaves and a heavy double timber lintel.
        self.depth = EAVE;
        for x in 32i32..96 {
            let bevel = (43 - x.min(127 - x)).max(0);
            let y = 4 + bevel;
            self.rect(x, y, 1, 22 - y, LINE);
            let seam = match (x + 1) % 7 {
                0 => COPPER[1],
                1 => COPPER[3],
                _ => COPPER[2],
            };
            self.rect(x, y + 1, 1, 20 - y, seam);
            self.dot(x, y + 1, COPPER[4]);
            self.dot(x, y + 2, COPPER[3]);
        }
        self.courses(42, 2, 44, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        self.courses(32, 20, 64, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        if self.snow {
            // Snow on the flared copper roof, not the glazed counter or
            // the colored runner that marks the live side warps. The lower
            // flashing remains dark teal so the original seam is legible.
            for x in 32i32..96 {
                let bevel=(43-x.min(127-x)).max(0);let y=4+bevel;
                let depth=(18-y).max(0);
                if depth>0 {
                    self.rect(x,y+1,1,depth,if x.rem_euclid(7)==0{0xc1d9e0}else{0xe9f4f4});
                    if depth>3 && (x.div_euclid(4)+bevel).rem_euclid(5)>1 {self.dot(x,y+depth,0xa3c3d0);}
                }
            }
            self.courses(42,2,44,&[LINE,0xf4fbfa,0xdceef1,0xbad5df,LINE]);
            self.courses(33,20,62,&[0xdceef1,0xe9f4f4,0x9abfc9,COPPER[1]]);
        }
        self.courses(34, 25, 60, &[CEDAR[4], CEDAR[2], CEDAR[1], LINE, CEDAR[3], BEAM, LINE]);
        self.fixtures.eave = Some(24);

        self.depth = PORCH;
        for x in [44, 83] {
            self.rect(x - 3, 28, 7, 35, LINE);
            self.rect(x - 2, 30, 5, 31, CEDAR[1]);
            self.rect(x - 2, 31, 2, 28, CEDAR[3]);
            self.lantern(x, 32);
            self.courses(x - 4, 58, 9, &[LINE, IVORY[3], IVORY[2], BEAM, LINE]);
        }
        // The two open bays frame the ranger's counter and a pair of
        // paddles hung beneath it. No front-facing door on this crossing.
        self.window(50, 32, 12, 12, false);
        self.window(66, 32, 12, 12, false);
        self.courses(47, 46, 34, &[LINE, IVORY[4], BRASS, BEAM, LINE]);
        for i in 0..28 {
            let y = 52 + i / 3;
            for x in [50 + i, 77 - i] {
                self.rect(x, y - 1, 1, 3, BEAM);
                self.dot(x, y, CEDAR[4]);
                if (21..27).contains(&i) {
                    self.courses(x, y - 1, 1, &[LIGHT, BRASS, CEDAR[2]]);
                }
            }
        }
    }
}
