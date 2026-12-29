//! The manor above the Duluth harbor. Its west tower, organ loft, projecting
//! gallery and broken east spire are deliberately different heights.

use super::{
    BEAM, BERRY, BRASS, EAVE, GOLD, ICE, Ink, LIGHT, LINE, LIT, PORCH, Ramp, SNOW, Sprite, TRIM, WALL,
};

const ASH: Ramp = [0x211d32, 0x48384a, 0x765765, 0xab8180, 0xe4be9b];
const SHALE: Ramp = [0x181931, 0x312947, 0x54416b, 0x786089, 0xa68cac];
const LINTEL: Ramp = [0x262039, 0x493f55, 0x7a7284, 0xb8a6a3, 0xf3dcbb];
const PATINA: Ramp = [0x17253a, 0x223b47, 0x305d5c, 0x538871, 0x8ac696];
const IVY: Ramp = [0x1c2437, 0x1b3f42, 0x33624d, 0x63934a, 0xaeb967];
const MIST: Ink = 0x72ffda | LIT;

// Snow on this abandoned slate roof is wind-scoured into connected patches.
// Narrow dark joints and the missing slates still describe the manor; only
// the upper roof faces, not the stone or ghost-lit window, use these inks.
fn wing_snow(x:i32,y:i32,tile:i32,ink:Ink)->Ink {
    let drift=6+(x.div_euclid(13)*17).rem_euclid(12);
    let shoulder=(x.div_euclid(19)+y.div_euclid(8)*2).rem_euclid(5);
    if tile==0||y%4==3 {return if y<23+drift&&shoulder!=3 {0x8492ae}else{ink};}
    if y<23+drift || (shoulder!=3&&shoulder!=4&&y<=49) {
        if y%4==0||(x+y*3).rem_euclid(11)==0 {SNOW}else if y%4==2 {ICE}else{0xc9deeb}
    } else {ink}
}
fn spire_snow(j:i32,r:i32,dx:i32,rise:i32,chip:bool,ink:Ink)->Ink {
    if chip||dx.abs()==r{return ink;}
    // The narrow lee-side face collects a strip from the finial down to the
    // dented copper eave. The shaded slate face remains recognisably violet.
    let width=(r*3/5).max(1);
    if dx<0&&dx>=-width&&j%5!=4 || j>rise*3/4&&dx<r/3&&j%5<=2&&dx.abs()<r-1 {
        if j%5==0||dx==-width{SNOW}else{0xc2d4e3}
    }else if j%5==3&&dx<0&&dx>=-width{ICE}else{ink}
}


impl Sprite {
    pub(super) fn manor(&mut self) {
        self.manor_wings();
        self.manor_bay();
        self.manor_tower(30, 1, 47);
        self.manor_tower(193, 16, 59);
        self.organ_loft();
        self.manor_steps();
        for (x, y, n) in [
            (14, 48, 15),
            (45, 78, 8),
            (62, 48, 7),
            (118, 61, 13),
            (171, 80, 10),
            (205, 57, 13),
            (133, 113, 3),
        ] {
            self.manor_ivy(x, y, n);
        }
        // Three cast Owletch finials. Carry the chevrons, white eye
        // masks and forked wing tips from the MN_F148 drawing.
        for (x, y) in [(48, 14), (138, 5), (195, 99)] {
            self.motif(
                x, y,
                &[
                    "     ooooooo     ",
                    "   oo==...==oo   ",
                    "  o==..===..==o  ",
                    "  o.++=...=++.o  ",
                    " oo++++===++++oo ",
                    "oo+ooo+...+ooo+oo",
                    "o=+o#o+o=o+o#o+=o",
                    "o=o+++o.+.o+++o=o",
                    "o.oo=o=====o=oo.o",
                    "o=o.o==+++==o.o=o",
                    " o o o=...=o o o ",
                    "     oo===oo     ",
                    "    o==ooo==o    ",
                    "    ooo   ooo    ",
                ],
                [LINE, 0x382d60, 0x86649f, GOLD | LIT, 0xede1ec],
            );
        }
    }

    fn manor_wings(&mut self) {
        self.depth = WALL;
        self.rect(13, 48, 198, 77, ASH[0]);
        for row in 0..15 {
            let y = 49 + 5 * row;
            for x in (14 + row % 2 * 6..201).step_by(12) {
                let tone = if (x + row * 3) % 7 < 2 { 2 } else { 3 };
                self.rect(x, y, 11, 4, ASH[tone]);
                self.rect(x + 1, y, 5, 1, ASH[4]);
            }
        }
        for y in [77, 117] {
            self.courses(11, y, 202, &[LINE, LINTEL[4], LINTEL[2], LINTEL[1], LINE]);
        }
        self.depth = EAVE;
        for y in 23..55 {
            let left = 12 + (55 - y) / 2;
            for x in left..224 - left {
                let tile = (x + 4 * (y / 4 % 2)) % 8;
                let ink = match (y % 4, tile) {
                    (3, _) | (_, 0) => SHALE[1],
                    (0, 1..=5) => SHALE[3],
                    _ => SHALE[2],
                };
                self.dot(x, y, if self.snow {wing_snow(x,y,tile,ink)} else {ink});
            }
        }
        self.courses(25, 22, 174, &[LINE, SHALE[4], SHALE[2], LINE]);
        self.courses(10, 52, 204, &[LINE, PATINA[3], PATINA[1], LINE, ASH[2], BEAM]);
        // A few missing courses reveal the old lath under the slates.
        for (x, y, w) in [(51, 33, 13), (113, 29, 9), (119, 37, 13), (168, 41, 11)] {
            self.courses(x, y, w, &[LINE, SHALE[0], ASH[2], LINE]);
            self.courses(x + 2, y + 4, w - 5, &[SHALE[0], ASH[1], LINE]);
        }
        for (x, y) in [(115, 9), (164, 16)] {
            self.rect(x, y, 12, 30 - y, LINE);
            for h in (y + 2..29).step_by(4) {
                self.courses(x + 1, h, 10, &[ASH[3], ASH[2], ASH[2], ASH[1]]);
                self.rect(x + 2 + h % 7, h, 1, 3, ASH[1]);
            }
            self.courses(x - 2, y, 16, &[LINE, LINTEL[3], LINTEL[2], LINE]);
        }
        if self.snow {
            self.drift(27, 22, 170);
            // Exposed chimney coping only; warmed brick and the old vents
            // keep their original dark faces.
            for (x,y) in [(115,9),(164,16)] {self.rect(x-1,y,14,1,SNOW);self.rect(x,y+1,12,1,ICE);}
        }
        for x in [55, 120, 170] {
            self.lancet(x, 59, 15, false);
            self.lancet(x, 89, 22, x == 120);
        }
    }

    // A lancet has a pointed hood, two recessed lights and a stone sill.
    fn lancet(&mut self, c: i32, y: i32, height: i32, lit: bool) {
        let old = self.depth;
        self.depth = TRIM;
        let glass = if lit {
            [0x246379, 0x39adab, MIST, 0xe2ffe0 | LIT]
        } else {
            [0x191c35, 0x2c2c52, 0x44436c, 0x75749b]
        };
        for dx in -6i32..=6 {
            let x = c + dx;
            let top = y + dx.abs() * 3 / 4;
            self.rect(x, top, 1, y + height - top, LINE);
            if dx.abs() < 5 {
                self.rect(x, top + 2, 1, y + height - top - 3, glass[0]);
                self.rect(x, top + 4, 1, y + height - top - 6, glass[1]);
                self.rect(x, y + height - 6, 1, 4, glass[2]);
                self.dot(x, y + height - 3, glass[3]);
            } else if dx.abs() == 5 {
                self.rect(x, top + 1, 1, y + height - top - 1, LINTEL[2]);
            }
            self.courses(x, top, 1, &[LINTEL[4], LINTEL[1], LINE]);
        }
        self.rect(c, y + 4, 1, height - 4, LINE);
        self.rect(c - 4, y + height / 2, 9, 1, LINE);
        self.courses(c - 7, y + height, 15, &[LINE, LINTEL[3], LINTEL[1], LINE]);
        if lit && self.night {
            self.fixtures.pane(c - 4, y + 4, 9, height - 5);
        }
        self.depth = old;
    }

    fn manor_tower(&mut self, c: i32, top: i32, eave: i32) {
        // Three facets catch different amounts of light. The side windows
        // stay narrow as they turn the corner of the bay.
        self.depth = EAVE;
        for dx in -18i32..=18 {
            let x = c + dx;
            let face = match dx {
                -18 | -10 | 10 | 18 => LINE,
                -17..=-11 => LINTEL[2],
                -9..=9 => ASH[3],
                _ => ASH[1],
            };
            self.rect(x, eave, 1, 123 - eave, face);
            for y in [eave + 3, 80, 115] {
                let bevel = (dx.abs() - 10).max(0) / 3;
                self.courses(x, y - bevel, 1, &[LINE, LINTEL[3], LINTEL[2], LINTEL[1], LINE]);
            }
        }
        for (y, height) in [(eave + 8, 68 - eave + 3), (87, 23)] {
            self.lancet(c, y, height, (c == 30) == (y < 80));
            for x in [c - 15, c + 12] {
                self.rect(x - 1, y + 4, 6, height - 3, SHALE[0]);
                self.rect(x, y + 6, 3, height - 7, SHALE[2]);
                self.rect(x, y + height / 2, 3, 1, LINE);
            }
        }
        if c == 30 {
            for j in -8..=8 {
                for y in [94 + j / 3, 102 - j / 3] {
                    self.courses(c + j, y, 1, &[LINE, ASH[4], ASH[2], LINE]);
                }
            }
        }
        // Bell-shaped slate spire with lifted copper at the broken verge.
        let rise = eave - top;
        for j in 0..rise {
            let r = 1 + j * 8 / rise + j * j * 16 / (rise * rise);
            for dx in -r..=r {
                let tone = match dx * 8 / r {
                    -8 | 8 => 0,
                    -7..=-5 => 2,
                    -4 | 2 => 4,
                    -3..=1 => 3,
                    _ => 1,
                };
                let chip = c > 100 && (j + dx / 2).rem_euclid(27) <= 2 && dx > 2;
                let ink = if chip { SHALE[0] } else if j % 5 == 4 && tone > 0 {
                    SHALE[tone - 1]
                } else {
                    SHALE[tone]
                };
                self.dot(c + dx, top + j, if self.snow {spire_snow(j,r,dx,rise,chip,ink)} else {ink});
            }
        }
        self.courses(c - 24, eave - 1, 49, &[LINE, PATINA[4], PATINA[2], PATINA[1], LINE]);
        self.courses(c - 2, top, 5, &[LINE, GOLD, BRASS, LINE]);
        if self.snow {
            self.drift(c - 22, eave, 45);
        }
    }

    fn manor_bay(&mut self) {
        self.depth = EAVE;
        for dx in -24i32..=24 {
            let x = 146 + dx;
            let side = (dx.abs() - 9).max(0) / 4;
            self.rect(x, 48, 1, 76 - side, LINE);
            let face = if dx < -8 { ASH[3] } else if dx > 8 { ASH[1] } else { ASH[2] };
            self.rect(x, 50, 1, 68 - side, face);
            let top = 17 + dx.abs() * 5 / 4;
            self.rect(x, top, 1, 54 - top, SHALE[1]);
            self.courses(x, top, 1, &[LINE, PATINA[4], PATINA[2], LINE, ASH[4], LINE]);
            if self.snow {
                self.dot(x,top+1,SNOW);
                if dx.abs()<21 {self.dot(x,top+2,ICE);if dx<0&&dx.rem_euclid(6)<4 {self.dot(x,top+3,0xc9deeb);}}
            }
            for y in [51, 82, 117] {
                self.courses(x, y - side, 1, &[LINE, LINTEL[4], LINTEL[2], LINTEL[1], LINE]);
            }
        }
        self.lancet(146, 32, 14, false);
        for x in [130, 146, 162] {
            self.lancet(x, 56, 20, x == 146);
            self.lancet(x, 88, 23, x != 146);
        }
        // Cracked lead glass in the projecting gallery.
        for i in 0..11 {
            self.dot(143 + i / 3 + i % 3, 63 + i, LINE);
        }
    }

    fn organ_loft(&mut self) {
        self.depth = EAVE;
        let c = self.door;
        for dx in -38i32..=38 {
            let x = c + dx;
            let top = 7 + dx.abs() * 6 / 5;
            let tone = if dx < 0 { 3 } else { 2 };
            self.rect(x, top, 1, 64 - top, ASH[tone]);
            if dx % 7 == 0 {
                self.rect(x, top, 2, 64 - top, ASH[1]);
            }
            let cap = if self.snow { SNOW } else { SHALE[4] };
            self.courses(x, top, 1, &[LINE, cap, SHALE[2], SHALE[1], LINE, ASH[4], BEAM]);
            if self.snow {
                self.dot(x,top+2,ICE);
                if dx.rem_euclid(7)<4 { self.dot(x,top+3,0xd7e6ee); }
            }
            if dx % 4 == 0 {
                self.courses(x, top + 7, 2, &[ASH[4], ASH[2], LINE]);
            }
        }
        self.rect(c - 1, 1, 3, 10, LINE);
        self.courses(c - 3, 3, 7, &[LINE, BRASS, LINE]);
        // Jewel-like quatrefoil over the organ pipes.
        for dx in -15i32..=15 {
            for dy in -15i32..=15 {
                let radius = dx * dx + dy * dy;
                let petals = (dx.abs() - 5).pow(2) + (dy.abs() - 5).pow(2);
                let ink = match radius {
                    0..=8 => LIGHT | LIT,
                    9..=13 | 126..=146 | 196..=225 => LINE,
                    14..=125 if dx == 0 || dy == 0 || petals > 24 => SHALE[0],
                    14..=125 if petals < 8 => MIST,
                    14..=125 => PATINA[3],
                    147..=195 => LINTEL[3],
                    _ => continue,
                };
                self.dot(c + dx, 39 + dy, ink);
            }
        }
        for i in -1i32..=1 {
            let y = 56 + i.abs() * 6;
            self.lancet(c + 15 * i, y, 79 - y, i == 0);
        }
        self.depth = PORCH;
        for x in (c - 28..=c + 28).step_by(4) {
            self.rect(x, 74, 2, 12, LINE);
            self.rect(x, 76, 1, 9, LINTEL[2]);
            self.dot(x, 73, BRASS);
        }
        self.courses(c - 30, 75, 61, &[LINE, LINTEL[3], LINE]);
        self.courses(c - 32, 84, 65, &[LINE, LINTEL[4], LINTEL[2], BEAM, LINE]);
    }

    fn manor_steps(&mut self) {
        let c = self.door;
        self.depth = PORCH;
        for x in [c - 22, c + 16] {
            self.rect(x, 89, 7, 34, LINE);
            self.rect(x + 1, 90, 5, 31, LINTEL[2]);
            self.rect(x + 1, 90, 2, 30, LINTEL[3]);
            for y in [89, 116] {
                self.courses(x - 2, y, 11, &[LINE, LINTEL[4], LINTEL[2], LINTEL[1], LINE]);
            }
            self.lantern(x + 3, 98);
        }
        for dx in -14i32..=14 {
            let y = 89 + dx.abs() * dx.abs() / 17;
            self.rect(c + dx, y, 1, 123 - y, LINE);
            if dx.abs() <= 10 {
                let ink = if dx % 5 == 0 { BEAM } else { BERRY[1] };
                self.rect(c + dx, y + 5, 1, 118 - y, ink);
            }
            self.courses(c + dx, y, 1, &[LINE, LINTEL[4], LINTEL[2], BEAM, LINE]);
        }
        self.courses(c - 3, 89, 7, &[LINE, GOLD, BRASS, BEAM, LINE]);
        for x in [c - 8, c + 2] {
            self.rect(x - 1, 100, 8, 13, LINE);
            self.rect(x, 101, 6, 11, PATINA[2]);
            self.courses(x, 107, 6, &[PATINA[3], MIST, MIST, PATINA[3]]);
            self.rect(x + 2, 101, 1, 11, LINE);
            self.rect(x, 105, 6, 1, LINE);
        }
        self.rect(c - 1, 95, 2, 28, LINE);
        for x in [c - 4, c + 2] {
            self.courses(x, 114, 3, &[LINE, GOLD, BRASS, LINE]);
        }
        for i in 0..3 {
            let r = 17 + 3 * i;
            self.courses(c - r, 119 + i * 3, 2 * r, &[LINE, LINTEL[3], LINTEL[1]]);
            if self.snow {for x in [c-r+1,c+10] {self.rect(x,120+i*3,(r-11).max(1),1,SNOW);}}
            self.courses(c - 8, 119 + i * 3, 16, &[BERRY[1], BERRY[3], BERRY[2]]);
        }
        for x in [c - 7, c + 6] {
            self.rect(x, 119, 1, 9, BRASS);
        }
    }

    fn manor_ivy(&mut self, x: i32, y: i32, count: i32) {
        for j in 0..count {
            let dx = (j * 7 + x).rem_euclid(9) - 4;
            let top = y + j * 4;
            self.rect(x, top, 1, 5, IVY[1]);
            self.motif(
                x + dx - 4,
                top,
                &["  oo  oo ", " o+#oo=#o", "o#+#=##.o", " o##==.o ", "  o==.o  ", "   oo    "],
                IVY,
            );
            if self.snow && j%3==0 {self.dot(x+dx-2,top,ICE);self.dot(x+dx+3,top,SNOW);}
            if j % 4 == 0 {
                self.dot(x + dx, top + 2, BERRY[3]);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn winter_slate_retains_joints_and_storm_damage() {
    let mut coated=0;let mut bare=0;
    for y in 23..55 {for x in 30..195 {
        let tile=(x+4*(y/4%2))%8;let ink=SHALE[2];let paint=wing_snow(x,y,tile,ink);
        if paint!=ink {coated+=1}else{bare+=1;}
    }}
    assert!(coated>2200&&bare>1000);
    for j in 0..45 {for dx in -8..=8 {assert_eq!(spire_snow(j,9,dx,45,true,SHALE[0]),SHALE[0]);}}
}
