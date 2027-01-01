//! Purpose-built public Northern Minnesota buildings. The exact installed
//! 8px plot, south-facing doorway and seasonal lighting remain authoritative.
//! No decorative inaccessible buildings or aliases of ordinary houses.
use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT,
    PINE, Ramp, SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn north_city(&mut self) -> bool {
        if self.is_site("MN_WCN_MOOR_GRAIN_EXCHANGE") {
            self.north_city_grain_exchange();
        } else if self.is_site("MN_WCN_BRAINERD_LOCKWORKS") {
            self.lockworks();
        } else if self.is_site("MN_WCN_MARAIS_HARBOR_COOP") {
            self.harbor_coop();
        } else if self.is_site("MN_WCN_LEECH_HATCHERY_LAB") {
            self.hatchery();
        } else if self.is_site("MN_WCN_MILLE_LAKE_OBSERVATORY") {
            self.north_city_observatory();
        } else if self.is_site("MN_WCN_DETROIT_SHORECRAFT") {
            self.shorecraft(false);
        } else if self.is_site("MN_WCN_ELY_PORTAGE_WORKSHOP") {
            self.shorecraft(true);
        } else if self.is_site("MN_SOUDAN_DRY_HOUSE") {
            self.soudan();
        } else {
            return false;
        }
        self.depth = WALL;
        self.glazed_portal(false);
        true
    }
    pub(super) fn north_wall(&mut self, top: i32, material: Ramp, brick: bool) {
        let (w, h) = (self.w, self.h);
        self.wall = material;
        self.depth = WALL;
        self.rect(2, top, w - 4, h - top - 1, LINE);
        self.rect(3, top + 1, w - 6, h - top - 4, material[3]);
        for y in (top + 2..h - 5).step_by(if brick { 5 } else { 8 }) {
            self.courses(3, y, w - 6, &[material[2], material[4]]);
            if brick {
                for x in (5 + (y / 5 % 2) * 5..w - 5).step_by(10) {
                    self.rect(x, y, 1, 5, material[2]);
                    self.dot(x + 1, y + 2, material[4]);
                }
            } else {
                for x in (8..w - 6).step_by(12) {
                    self.rect(x, y + 2, 1, 6, material[1]);
                    self.rect(x + 1, y + 2, 1, 6, material[4]);
                }
            }
        }
        self.courses(2, h - 5, w - 4, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        self.rect(3, top, 3, h - top - 5, material[1]);
        self.rect(w - 6, top, 3, h - top - 5, material[1]);
        self.fixtures.eave = Some(top + 2);
    }
    pub(super) fn north_pane(&mut self, x: i32, y: i32, w: i32, h: i32, teal: bool) {
        if w < 8 || h < 8 {
            return;
        }
        let p = if teal { COPPER } else { LAKE };
        self.depth = TRIM;
        self.rect(x, y, w, h, LINE);
        self.rect(x + 1, y + 1, w - 2, h - 2, p[4]);
        self.rect(x + 2, y + 2, w - 4, h - 4, p[1]);
        for yy in y + 3..y + h - 3 {
            for xx in x + 3..x + w - 3 {
                let i = if (xx + yy) % 13 < 2 {
                    4
                } else if yy < y + 6 {
                    3
                } else {
                    2
                };
                self.dot(
                    xx,
                    yy,
                    if self.night && yy > y + 5 && (xx / 4) % 3 != 0 {
                        GOLD | LIT
                    } else {
                        p[i]
                    },
                );
            }
        }
        for xx in (x + 10..x + w - 4).step_by(9) {
            self.rect(xx, y + 2, 2, h - 4, LINE);
            self.rect(xx + 2, y + 2, 1, h - 4, p[4]);
        }
        self.courses(x - 1, y + h - 2, w + 2, &[LINE, STONE[4], STONE[2]]);
    }
    pub(super) fn north_sign(&mut self, x: i32, y: i32, txt: &str, trim: Ramp) {
        fn glyph(c: u8) -> [u8; 5] {
            match c {
                b'A' => [2, 5, 7, 5, 5],
                b'B' => [6, 5, 6, 5, 6],
                b'C' => [3, 4, 4, 4, 3],
                b'D' => [6, 5, 5, 5, 6],
                b'E' => [7, 4, 6, 4, 7],
                b'F' => [7, 4, 6, 4, 4],
                b'G' => [3, 4, 5, 5, 3],
                b'H' => [5, 5, 7, 5, 5],
                b'I' => [7, 2, 2, 2, 7],
                b'J' => [1, 1, 1, 5, 2],
                b'K' => [5, 5, 6, 5, 5],
                b'L' => [4, 4, 4, 4, 7],
                b'M' => [5, 7, 7, 5, 5],
                b'N' => [5, 7, 7, 7, 5],
                b'O' => [2, 5, 5, 5, 2],
                b'P' => [6, 5, 6, 4, 4],
                b'Q' => [2, 5, 5, 6, 3],
                b'R' => [6, 5, 6, 5, 5],
                b'S' => [3, 4, 2, 1, 6],
                b'T' => [7, 2, 2, 2, 2],
                b'U' => [5, 5, 5, 5, 7],
                b'V' => [5, 5, 5, 5, 2],
                b'W' => [5, 5, 7, 7, 5],
                b'X' => [5, 5, 2, 5, 5],
                b'Y' => [5, 5, 2, 2, 2],
                b'Z' => [7, 1, 2, 4, 7],
                b'8' => [7, 5, 7, 5, 7],
                b'-' => [0, 0, 7, 0, 0],
                _ => [0; 5],
            }
        }
        let len = txt.len() as i32 * 4 - 1;
        let left = x - len / 2;
        self.depth = TRIM;
        self.rect(left - 4, y - 2, len + 8, 9, LINE);
        self.rect(left - 3, y - 1, len + 6, 7, trim[1]);
        self.courses(left - 3, y - 1, len + 6, &[trim[4], trim[2]]);
        for (i, ch) in txt.bytes().enumerate() {
            for (yy, row) in glyph(ch).into_iter().enumerate() {
                for xx in 0..3 {
                    if row & (1 << (2 - xx)) != 0 {
                        self.dot(
                            left + i as i32 * 4 + xx,
                            y + yy as i32,
                            if self.night { LIGHT | LIT } else { LIGHT },
                        );
                    }
                }
            }
        }
        if self.night {
            self.fixtures.signs.push([x, y + 2]);
        }
    }
    fn north_silo(&mut self, c: i32, top: i32, bottom: i32, w: i32) {
        self.depth = EAVE;
        let half = w / 2;
        for y in top..top + 12 {
            let j = y - top;
            let span = (half * j / 12).max(2);
            self.rect(c - span, y, span * 2, 1, LINE);
            self.rect(
                c - span + 1,
                y,
                span * 2 - 2,
                1,
                if self.snow && j < 8 {
                    SNOW
                } else {
                    STONE[if j < 4 { 4 } else { 2 }]
                },
            );
        }
        self.courses(c - half, top + 12, w, &[LINE, STONE[4], STONE[2]]);
        for x in c - half..c + half {
            let left = x - (c - half);
            let tone = if left == 0 || left == w - 1 {
                LINE
            } else if left < w / 3 {
                STONE[3]
            } else if left < w * 2 / 3 {
                STONE[2]
            } else {
                STONE[1]
            };
            self.rect(x, top + 15, 1, bottom - top - 15, tone);
            if left % 4 == 1 {
                self.rect(x, top + 15, 1, bottom - top - 15, STONE[4]);
            }
        }
        self.rect(c + half - 5, top + 18, 2, bottom - top - 22, LINE);
        for y in (top + 20..bottom - 3).step_by(6) {
            self.rect(c + half - 7, y, 5, 1, STONE[3]);
        }
    }
    fn north_city_grain_exchange(&mut self) {
        let w=self.w;let m=w/2;
        self.roof=SLATE;
        // Two actual galvanized storage bins flank the classic Red River
        // square elevator headhouse. The pitched copper/iron roof, timber
        // clapboards and conveyor line distinguish it from any city hall.
        self.north_silo(w/6,12,58,38);
        self.north_silo(w*5/6,8,58,38);
        self.depth=EAVE;
        let a=m-22;let b=m+22;
        self.rect(a,15,b-a,49,LINE);
        self.rect(a+1,16,b-a-2,47,CEDAR[3]);
        for x in (a+3..b-2).step_by(5) {
            self.rect(x,17,1,45,CEDAR[1]); self.rect(x+1,17,1,45,CEDAR[4]);
        }
        self.rect(a+1,15,3,48,STONE[3]);self.rect(b-4,15,3,48,STONE[3]);
        for y in 2..17 {
            let span=((y-1)*23/14).clamp(1,24);
            self.rect(m-span,y,span*2,1,LINE);
            if span>2 {self.rect(m-span+1,y,span*2-2,1,if self.snow && y<12 {SNOW}else{SLATE[2+usize::from(y%4==0)]});}
        }
        self.courses(a-2,16,b-a+4,&[LINE,SLATE[4],SLATE[2],LINE]);
        for x in [m-14,m+4] {
            self.rect(x,23,10,13,LINE);self.rect(x+1,24,8,11,SLATE[1]);
            for y in (25..34).step_by(3){self.rect(x+2,y,6,1,STONE[3]);}
        }
        // Covered conveyors meet the two bins without hiding their complete
        // front silhouettes. This is loading machinery, not house ornament.
        for (left,right,y) in [(w/6+5,a+2,29),(b-2,w*5/6-5,26)]{
            self.rect(left,y,right-left,7,LINE);self.rect(left+1,y+1,right-left-2,4,SLATE[3]);
            self.rect(left+2,y+2,right-left-4,1,if self.snow {SNOW}else{STONE[4]});
            for x in (left+4..right-3).step_by(7){self.rect(x,y+3,1,3,SLATE[1]);}
        }
        self.north_wall(57,CEDAR,true);
        self.depth=EAVE;self.slope(47,59);
        self.north_sign(m, 60, "OATLET EXCHANGE", CEDAR);
        // Actual front access remains center. The closed corrugated delivery
        // hatch reads deliberately as a loading bay, not an extra door warp.
        self.depth=TRIM;
        let bay=37;self.rect(10,70,bay,19,LINE);self.rect(11,71,bay-2,17,SLATE[2]);
        for y in (72..87).step_by(3){self.rect(12,y,bay-4,1,SLATE[4]);self.rect(12,y+1,bay-4,1,SLATE[1]);}
        self.courses(8,68,bay+4,&[LINE,STONE[4],STONE[2]]);
        self.courses(8,89,bay+4,&[LINE,STONE[3],STONE[2]]);
        self.north_pane(self.door+16,70,w-self.door-26,17,false);
        self.depth=TRIM;
        for x in [54,w-15]{self.rect(x,72,2,12,GOLD);for y in [73,77,81]{self.rect(x-2,y,6,2,BRASS);}}
    }
    fn lockworks(&mut self) {
        let (w, h) = (self.w, self.h);
        self.roof = SLATE;
        self.north_wall(28, BRICK, true);
        // Sawtooth roof: three alternating pitched workshop bays with glass
        // north-light ridges, not a residence's dormer roof.
        self.depth = EAVE;
        for b in 0..3 {
            let left = 2 + b * (w - 4) / 3;
            let span = (w - 4) / 3;
            for y in 5..28 {
                let height = y - 5;
                let end = left + ((height * span) / 23).max(2);
                self.rect(left, y, end - left, 1, LINE);
                if end - left > 3 {
                    self.rect(
                        left + 1,
                        y,
                        end - left - 2,
                        1,
                        if self.snow && height < 14 {
                            SNOW
                        } else {
                            SLATE[if y % 4 == 0 { 3 } else { 2 }]
                        },
                    );
                }
            }
            self.rect(left + 1, 7, 3, 15, LINE);
            self.rect(left + 2, 8, 2, 12, COPPER[4]);
        }
        self.courses(1, 26, w - 2, &[LINE, SLATE[4], SLATE[2], LINE]);
        self.north_sign(w / 2, 31, "LOCKWORKS", SLATE);
        // Wide machinery observation window with signal lights visible.
        self.north_pane(self.door + 13, 42, w - self.door - 20, h - 47, true);
        self.depth = TRIM;
        for (i, col) in [BERRY[2], GOLD, PINE[3]].into_iter().enumerate() {
            let x = w - 30 + i as i32 * 7;
            self.rect(x, 45, 5, 6, LINE);
            self.rect(x + 1, 46, 3, 4, if self.night { col | LIT } else { col });
        }
    }
    fn harbor_coop(&mut self) {
        let (w, h) = (self.w, self.h);
        self.roof = LAKE;
        self.north_wall(28, IVORY, false);
        self.depth = EAVE;
        self.slope(5, 29);
        // Painted copper fish canopy with alternating scalloped battens.
        for y in 35..40 {
            self.rect(4, y, w - 8, 1, LINE);
            for x in 5..w - 5 {
                self.dot(
                    x,
                    y,
                    if (x / 6) % 2 == 0 {
                        COPPER[3]
                    } else {
                        IVORY[3]
                    },
                );
            }
        }
        if self.snow {
            self.courses(5, 34, w - 10, &[SNOW, ICE]);
        }
        self.north_sign(w / 2, 29, "HARBOR CO-OP", LAKE);
        self.north_pane(self.door + 13, 41, w - self.door - 19, h - 46, false);
        // Red and yellow working buoys hang from the timber fascia.
        self.depth = TRIM;
        for (i, col) in [BERRY[2], GOLD, BERRY[2]].into_iter().enumerate() {
            let x = w - 25 + i as i32 * 7;
            self.rect(x + 2, 39, 1, 5, LINE);
            self.rect(x, 44, 5, 7, LINE);
            self.rect(x + 1, 45, 3, 5, col);
            self.dot(x + 1, 45, LIGHT);
            self.rect(x + 1, 48, 3, 1, IVORY[4]);
        }
    }
    fn hatchery(&mut self) {
        let (w, h) = (self.w, self.h);
        self.roof = COPPER;
        self.north_wall(48, STONE, false);
        // Greenhouse roof over two brood tanks, each with sloping glazing
        // and a metal ventilator. Warm light shows the tanks at night.
        self.depth = EAVE;
        for y in 8..47 {
            let j = y - 8;
            let margin = (37 - j).max(0) / 3 + 2;
            self.rect(margin, y, w - margin * 2, 1, LINE);
            for x in margin + 1..w - margin - 1 {
                let col = if x % 16 == 0 {
                    COPPER[1]
                } else if x % 16 == 1 {
                    COPPER[4]
                } else if y % 8 == 0 {
                    LAKE[1]
                } else if (x + y) % 13 < 2 {
                    ICE
                } else {
                    COPPER[3]
                };
                self.dot(
                    x,
                    y,
                    if self.snow && j < 13 {
                        if j == 12 { ICE } else { SNOW }
                    } else {
                        col
                    },
                );
            }
        }
        self.courses(1, 46, w - 2, &[LINE, COPPER[4], COPPER[2], LINE]);
        for x in [w / 4, w * 3 / 4] {
            self.rect(x - 8, 13, 16, 8, LINE);
            self.rect(x - 7, 14, 14, 6, COPPER[1]);
            for q in (x - 5..x + 6).step_by(3) {
                self.rect(q, 15, 1, 4, COPPER[4]);
            }
        }
        self.north_sign(w / 2, 53, "LAKE HATCHERY", COPPER);
        self.north_pane(9, 65, self.door - 24, 22, true);
        self.north_pane(self.door + 13, 65, w - self.door - 21, 22, true);
        self.depth = TRIM;
        self.rect(w - 15, 50, 4, 12, SLATE[1]);
        self.rect(w - 14, 50, 1, 11, SLATE[4]);
    }
    fn north_city_observatory(&mut self) {
        let (w, h) = (self.w, self.h);
        self.roof = LAKE;
        self.north_wall(50, IVORY, false);
        // Broad half-dome of viewing glass with a raised axial slit. It
        // reads as an observatory from the lake, not a cabin or Pokecenter.
        self.depth = EAVE;
        let c = w / 2;
        for y in 5..51 {
            let j = y - 5;
            let span = ((j * (90 - j)) as f32).sqrt() as i32 + 12;
            self.rect(c - span, y, span * 2, 1, LINE);
            for x in c - span + 1..c + span - 1 {
                let side = (x - c).abs();
                let col = if side > span - 4 {
                    LAKE[1]
                } else if (x - c) % 13 == 0 {
                    LAKE[1]
                } else if (x - c) % 13 == 1 {
                    LAKE[4]
                } else if (x + y) % 17 < 2 {
                    ICE
                } else {
                    LAKE[if x < c { 3 } else { 2 }]
                };
                self.dot(
                    x,
                    y,
                    if self.snow && j < 20 {
                        if j > 17 { ICE } else { SNOW }
                    } else {
                        col
                    },
                );
            }
        }
        self.rect(c - 5, 5, 10, 38, LINE);
        self.rect(c - 3, 7, 6, 35, SLATE[1]);
        self.rect(c - 2, 8, 2, 34, COPPER[4]);
        self.courses(1, 48, w - 2, &[LINE, LAKE[4], LAKE[2], LINE]);
        self.north_sign(w / 2, 55, "LAKE OBSERVATORY", LAKE);
        self.north_pane(8, 68, self.door - 22, 17, false);
        self.north_pane(self.door + 13, 68, w - self.door - 22, 17, false);
        // Field instrument crest: three sonar rings above the entrance.
        self.depth = TRIM;
        for z in 0..3 {
            self.rect(c - 8 + z * 2, 65 + z * 3, 16 - z * 4, 1, BRASS);
        }
    }
    fn shorecraft(&mut self, portage: bool) {
        let (w, h) = (self.w, self.h);
        self.roof = if portage { PINE } else { CLAY };
        self.north_wall(29, if portage { STONE } else { CEDAR }, portage);
        self.depth = EAVE;
        self.slope(4, 30);
        self.north_sign(
            w / 2,
            30,
            if portage {
                "PORTAGE WORKS"
            } else {
                "SHORECRAFT"
            },
            self.roof,
        );
        self.north_pane(self.door + 13, 42, w - self.door - 20, h - 47, portage);
        // A big wooden tool display in the woodshop and two crossed paddles
        // in the outfitter's front. No false doorway is added.
        self.depth = TRIM;
        let c = w - 21;
        if portage {
            for j in 0..12 {
                self.rect(c - 10 + j, 42 + j, 3, 2, LINE);
                self.dot(c - 9 + j, 42 + j, GOLD);
                self.rect(c + 7 - j, 42 + j, 3, 2, LINE);
                self.dot(c + 8 - j, 42 + j, BRASS);
            }
            self.rect(c - 10, 41, 5, 4, BRASS);
            self.rect(c + 6, 41, 5, 4, GOLD);
        } else {
            for y in 0_i32..8 {
                let margin = (y - 3).abs() + 1;
                self.rect(c - 13 + margin, 43 + y, 26 - margin * 2, 1, LINE);
                self.rect(
                    c - 12 + margin,
                    43 + y,
                    24 - margin * 2,
                    1,
                    if y < 3 { CLAY[4] } else { CLAY[2] },
                );
            }
            self.rect(c - 7, 46, 14, 1, IVORY[4]);
            self.rect(c - 3, 45, 1, 4, BEAM);
            self.rect(c + 3, 45, 1, 4, BEAM);
        }
        if self.snow {
            self.drift(5, 27, w - 10);
        }
    }
}
