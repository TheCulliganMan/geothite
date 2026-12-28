//! The wheel sits west of the quiz counter. Twelve upright enclosed
//! gondolas are suspended from the pin joints of two concentric rims.

use super::super::{
    BERRY, BRASS, COPPER, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PLUM, PORCH, SLATE, Sprite, SNOW, ICE,
};

impl Sprite {
    pub(super) fn midway(&mut self) {
        let cx = self.w / 2;
        let cy = self.h / 2 - 17;
        let radius = (self.w / 2 - 10).min(cy - 11);
        // Native-size gondolas, larger ride structure. Twelve equally spaced
        // hanging cars, proportionate steel, and separate loading platform.
        let vectors = [
            (0, -100),
            (50, -87),
            (87, -50),
            (100, 0),
            (87, 50),
            (50, 87),
            (0, 100),
            (-50, 87),
            (-87, 50),
            (-100, 0),
            (-87, -50),
            (-50, -87),
        ];
        let pins = vectors.map(|(u, v)| (cx + u * radius / 100, cy + v * radius / 100));
        let hub = (cx, cy);
        for &(x, y) in &pins {
            self.girder((x, y), hub, LINE);
            self.girder((x + 1, y), (cx + 1, cy), IVORY[3]);
        }
        for x in cx - radius - 3..=cx + radius + 3 {
            for y in cy - radius - 3..=cy + radius + 3 {
                let r = (x - cx).pow(2) + (y - cy).pow(2);
                let outer = radius;
                let inner = radius - 7;
                let close = |v: i32, thickness: i32| {
                    (v - thickness).pow(2) <= r && r <= (v + thickness).pow(2)
                };
                let ink = if close(outer, 1) || close(inner, 1) {
                    GOLD | LIT
                } else if close(outer, 2) || close(inner, 2) {
                    LINE
                } else {
                    continue;
                };
                self.dot(x, y, ink);
            }
        }
        for i in 0..12 {
            let (x, y) = pins[i];
            let (u, v) = pins[(i + 1) % 12];
            let inner = (cx + (x + u - 2 * cx) * 2 / 5, cy + (y + v - 2 * cy) * 2 / 5);
            self.girder((x, y), inner, BERRY[2]);
            self.girder(inner, (u, v), BERRY[2]);
            self.dot((x + u) / 2, (y + v) / 2, LIGHT | LIT);
        }
        let foot = self.h - 24;
        self.brace((cx - radius + 8, foot), hub, LAKE);
        self.brace((cx + radius - 8, foot), hub, LAKE);
        self.brace(
            (cx - radius / 2, foot - 11),
            (cx + radius / 2, foot - 11),
            SLATE,
        );
        self.depth = PORCH;
        for (i, (x, y)) in pins.into_iter().enumerate() {
            let p = [BERRY, COPPER, PLUM, LAKE][i % 4];
            let glass = if self.night { GOLD | LIT } else { 0xbdedee };
            self.motif(
                x - 4,
                y - 2,
                &[
                    "   ooo   ",
                    "   o+o   ",
                    "  oo.oo  ",
                    " oo###oo ",
                    "o#######o",
                    " o++o++o ",
                    " o++o++o ",
                    "o#######o",
                    "o#=====.o",
                    " o.....o ",
                    "  ooooo  ",
                ],
                [LINE, p[1], p[2], p[3], glass],
            );
            if self.snow {
                self.rect(x-1,y-2,3,1,SNOW);
                self.rect(x-2,y-1,5,1,ICE);
            }
        }
        self.motif(
            cx - 6,
            cy - 6,
            &[
                "    ooooo    ",
                "  oo##+##oo  ",
                " o#==+++==#o ",
                " o#==+++==#o ",
                "o#==+++++==#o",
                "o#+++++++++#o",
                "o+++++#+++++o",
                "o#+++++++++#o",
                "o#==+++++==#o",
                " o#==+++==#o ",
                " o#==+++==#o ",
                "  oo##+##oo  ",
                "    ooooo    ",
            ],
            [LINE, BRASS, BERRY[2], GOLD, LIGHT | LIT],
        );
        // A striped ticket awning and a closed picket fence at the foot of
        // the ride, aligned with the row of booths on its east side.
        let platform = if self.w > 128 { 84 } else { 56 };
        let left = cx - platform / 2;
        let top = self.h - 27;
        self.rect(left, top + 1, platform, 22, LINE);
        for u in 1_i32..platform - 1 {
            let x = left + u;
            let p = if u / 6 % 2 == 0 { BERRY } else { IVORY };
            let hem = top + 11 - (u % 6 - 2).abs() / 2;
            self.rect(x,top+2,1,hem-top-2,p[3]);
            if self.snow {self.rect(x,top+2,1,2+(u/8%2),if u%6==0{ICE}else{SNOW});}
            self.courses(x, hem - 2, 1, &[p[2], p[1], LINE]);
        }
        self.courses(
            left - 1,
            top,
            platform + 2,
            &[LINE, GOLD, BERRY[2], BERRY[1]],
        );
        for u in (2..platform - 1).step_by(5) {
            let x = left + u;
            self.dot(x, top + 1, LIGHT | LIT);
            self.rect(x, top + 13, 3, 9, SLATE[2]);
            self.rect(x, top + 13, 1, 8, SLATE[4]);
            self.dot(x + 1, top + 13, GOLD | LIT);
        }
        self.courses(
            left - 2,
            top + 16,
            platform + 4,
            &[LINE, IVORY[4], BRASS, LINE],
        );
        self.courses(
            left - 3,
            top + 22,
            platform + 6,
            &[LINE, LAKE[3], LAKE[1], LINE],
        );
        if platform > 56 {
            use crate::bevy_shell::northstar_journal::glyph;
            // A real ticket marquee for the attraction and the flags of
            // the midway rising on both corners of its loading platform.
            let sign = "SKY WHEEL";
            let sx = cx - sign.len() as i32 * 3 - 4;
            self.rect(sx, top - 10, sign.len() as i32 * 6 + 8, 13, LINE);
            self.rect(sx + 1, top - 9, sign.len() as i32 * 6 + 6, 11, GOLD | LIT);
            self.rect(sx + 3, top - 7, sign.len() as i32 * 6 + 2, 7, LAKE[0]);
            for (i, letter) in sign.bytes().enumerate() {
                for (v, bits) in glyph(letter).into_iter().enumerate() {
                    for u in 0..5 {
                        if bits & (16 >> u) != 0 {
                            self.dot(sx + 4 + i as i32 * 6 + u, top - 7 + v as i32, LIGHT | LIT);
                        }
                    }
                }
            }
            for (x, ramp, side) in [(left - 10, BERRY, -1), (left + platform + 9, COPPER, 1)] {
                self.rect(x, top - 23, 2, 25, LINE);
                self.rect(x + 1, top - 22, 1, 23, GOLD);
                for k in 0..15 {
                    self.rect(x + side * k, top - 22, 1, 8 - k / 2, ramp[2]);
                    self.dot(x + side * k, top - 22, ramp[4]);
                }
            }
        }
    }
}
