//! Farmyard silhouettes sit on the blocked side of each field boundary.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PINE, PORCH, SNOW,
    SLATE, STONE, Sprite, TRIM, WALL,
};

// Parking aprons stay within the same native blocked plot. Two shallow
// compacted tire tracks and irregular slush edges separate packed snow from
// actual cultivated fields; most of the apron still reads as continuous snow.
fn farm_winter_yard_ink(x: i32, y: i32, w: i32, h: i32, top: i32) -> u32 {
    let wave = (x / 13 + x / 31).rem_euclid(4) - 1;
    let rut = (y - (h - 8 + wave)).abs().min((y - (h - 16 + wave)).abs());
    let weather = (x / 7 * 13 + x / 19 * 5 + y / 4 * 17).rem_euclid(13);
    let grain = (x * 13 + y * 19 + x / 7 * 23).rem_euclid(71);
    if y < top + 3 {
        if weather < 4 { 0xc3d4df } else { 0xd5e6ef }
    } else if x > 7 && x < w - 9 && rut <= 1 && weather < 9 {
        if grain < 9 { 0x9babb6 } else if rut == 0 { 0xc1c9cb } else { 0xcddbe4 }
    } else if x > 8 && x < w - 10 && rut <= 3 && weather < 4 {
        0xd5e1e6
    } else if grain < 2 {
        0xcbdce6
    } else if grain < 6 || y > h - 4 {
        0xe8f1f7
    } else {
        0xdceaf2
    }
}

impl Sprite {
    fn yard(&mut self, top: i32) {
        for y in top..self.h {
            let edge = 1 + (self.h - y) / 9;
            for x in edge..self.w - edge {
                let fleck = (x / 3 * 13 + y * 19 + x / 7 * 23) % 71;
                self.dot(
                    x,
                    y,
                    if self.snow {
                        farm_winter_yard_ink(x, y, self.w, self.h, top)
                    } else { match fleck {
                        0..=2 => IVORY[2],
                        3..=6 => 0xf8de89,
                        _ if y < top + 4 => CEDAR[2],
                        _ if y % 11 == 0 => 0xdfb065,
                        _ => 0xe7bf73,
                    } },
                );
            }
        }
    }

    fn fence(&mut self, base: i32) {
        for y in [base - 13, base - 7] {
            self.courses(
                2, y, self.w - 4,
                if self.snow { &[SNOW, ICE, 0xb5b2ac, BEAM] }
                else { &[BEAM, IVORY[4], IVORY[2], BEAM] },
            );
            if self.snow {
                // Powder on the upper rail, not an indiscriminate white face.
                for x in (5..self.w - 5).step_by(7) {
                    self.rect(x, y + 1, 3, 1, SNOW);
                }
            }
        }
        let count = (self.w - 8) / 14;
        for n in 0..=count {
            let x = 4 + (self.w - 9) * n / count;
            self.rect(x - 2, base - 16, 5, 17, LINE);
            self.rect(x - 1, base - 15, 3, 15, CEDAR[2]);
            self.rect(x - 1, base - 15, 1, 14, CEDAR[4]);
            self.courses(
                x - 2, base - 17, 5,
                if self.snow { &[LINE, SNOW, ICE] }
                else { &[LINE, IVORY[4], BEAM] },
            );
            if self.snow {
                self.dot(x - 2, base - 16, SNOW);
                self.dot(x + 2, base - 16, ICE);
                self.rect(x - 1, base - 14, 2, 2, 0xcbdde6);
            }
            for y in [base - 12, base - 6] {
                self.dot(x, y, LINE);
            }
        }
    }

    // The fenced side of Nelson Farm sits behind the farmhouse. Its only
    // opening is a high hayloft, keeping the playable front door distinct.
    pub(super) fn nelson_farm(&mut self) {
        self.depth = WALL;
        self.yard(94);
        self.grain_silo();
        self.depth = TRIM;
        // A slate gambrel with a shallow ridge and two steep lower pitches.
        for dx in -35i32..=35 {
            let x = 36 + dx;
            let rise = dx.abs();
            let y = 34 + rise.min(21) / 2 + (rise - 21).max(0) * 2;
            if rise <= 32 {
                let shade = match dx {
                    -32 | 32 => LINE,
                    _ if x % 5 == 0 => BERRY[1],
                    _ if x % 5 == 1 && dx < 14 => BERRY[3],
                    _ => BERRY[2],
                };
                self.rect(x, y + 5, 1, 108 - y, shade);
            }
            self.courses(
                x,
                y,
                1,
                &[
                    LINE,
                    if self.snow { SNOW } else if dx < 0 { ICE } else { SLATE[3] },
                    if self.snow { 0xd1e7f1 } else { SLATE[2] },
                    if self.snow { ICE } else { SLATE[1] },
                    LINE,
                    IVORY[4],
                    IVORY[3],
                    BEAM,
                ],
            );
        }
        for x in [5, 64] {
            self.rect(x, 72, 3, 40, IVORY[3]);
            self.rect(x, 72, 1, 40, LIGHT);
        }
        self.courses(3, 77, 67, &[LINE, LIGHT, IVORY[3], BEAM, LINE]);
        self.courses(3, 109, 67, &[BEAM, STONE[4], STONE[2], STONE[1], LINE]);
        for x in [12, 30, 48] {
            self.window(x, 86, 13, 12, false);
            self.courses(x - 1, 84, 15, &[LINE, LIGHT]);
        }

        // Open shutters, white diagonal braces and loose straw over the sill.
        self.depth = EAVE;
        self.rect(24, 52, 25, 24, LINE);
        self.rect(25, 53, 23, 22, LIGHT);
        self.rect(27, 55, 19, 19, BEAM);
        for x in [13, 49] {
            self.rect(x, 56, 11, 18, LINE);
            self.rect(x + 1, 57, 9, 16, BERRY[1]);
            for d in 0..9 {
                self.rect(x + 1 + d, 57 + d * 14 / 8, 1, 2, IVORY[3]);
                self.rect(x + 1 + d, 71 - d * 14 / 8, 1, 2, LIGHT);
            }
        }
        for x in 27..46 {
            let y = 62 + (x - 36i32).abs() / 2 + x * 7 % 5;
            self.rect(x, y, 1, 76 - y, BRASS);
            self.rect(x, y, 1, 4, GOLD);
            self.dot(x, y, LIGHT);
        }
        self.courses(23, 74, 27, &[LINE, CEDAR[4], CEDAR[1]]);
        self.lantern(36, 43);
        self.depth = PORCH;
        self.straw_bale(55, 98);
        self.straw_bale(73, 98);
        self.straw_bale(64, 83);
        self.fence(123);
        for x in [4, 18, 39, 77, 89] {
            self.greenery(x, 126, 1);
        }
    }

    fn grain_silo(&mut self) {
        // Bands bow down across the cylinder. The ladder stays on the
        // shaded right edge, visible beside the projecting barn roof.
        for dx in -18i32..=18 {
            let x = 74 + dx;
            let crown = (18 * 18 - dx * dx).isqrt();
            let top = 24 - crown;
            let bow = 4 - dx * dx / 81;
            let shade = match dx {
                -18 | 18 => 0,
                -17..=-13 | 6..=10 => 2,
                -12..=-7 => 4,
                -6..=5 => 3,
                _ => 1,
            };
            self.rect(x, top, 1, 103 + bow - top, LINE);
            if shade == 0 {
                continue;
            }
            self.rect(x, top + 1, 1, 25 + bow - top, SLATE[shade]);
            if self.snow {let run=(24+bow-top).max(1);let cover=(run*3/4+(x%4)-1).clamp(1,run);
                self.rect(x,top+1,1,cover,SNOW);self.dot(x,top+cover+1,ICE);}

            self.rect(x, 26 + bow, 1, 75, STONE[shade]);
            self.courses(x, 24 + bow, 1, &[LINE, ICE, SLATE[2], LINE]);
            for y in (34..99).step_by(10) {
                self.courses(x, y + bow, 1, &[STONE[1], STONE[shade.max(3)]]);
            }
        }
        self.courses(69,3,11,if self.snow{&[LINE,SNOW,ICE,SLATE[1],LINE]}else{&[LINE,ICE,SLATE[3],SLATE[1],LINE]});
        for x in [84, 91] {
            self.rect(x, 21, 2, 79, LINE);
            self.rect(x, 22, 1, 77, SLATE[3]);
        }
        for y in (23..100).step_by(6) {
            self.courses(85, y, 6, &[SLATE[4], LINE]);
        }
    }

    pub(super) fn paddock(&mut self) {
        let (w, h) = (self.w, self.h);
        self.yard(18);
        self.fence(25);
        for x in [4, w - 6] {
            for y in (24..h - 2).step_by(12) {
                self.rect(x - 1, y - 11, 4, 13, BEAM);
                self.rect(x, y - 11, 2, 13, IVORY[3]);
                self.courses(
                    x - 2, y - 9, 6,
                    if self.snow { &[LINE, SNOW, ICE, BEAM] }
                    else { &[LINE, IVORY[4], CEDAR[2], BEAM] },
                );
            }
        }
        // Feed rack with split timber supports, hay and a hanging brass bell.
        let y = h / 2;
        for x in [13, 35] {
            self.rect(x - 2, y - 13, 5, 28, BEAM);
            self.rect(x - 1, y - 12, 2, 26, CEDAR[3]);
        }
        for x in 11..=37i32 {
            let top = y - 7 + (x - 24).abs() / 3 + x % 3;
            self.rect(x, top, 1, y + 11 - top, GOLD);
            self.rect(x, top, 1, 5, IVORY[4]);
            if self.snow { self.rect(x, top, 1, 2 + (x % 3 == 0) as i32, SNOW); }
            if x % 4 == 0 {
                self.rect(x, y + 1, 2, 10, BEAM);
            }
        }
        for dy in [0, 9] {
            self.courses(10, y + dy, 29, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
        }
        self.courses(
            9, y - 16, 36,
            if self.snow { &[LINE, SNOW, ICE, BERRY[1], LINE] }
            else { &[LINE, BERRY[3], BERRY[2], BERRY[1], LINE] },
        );
        self.motif(
            38,
            y - 11,
            &[
                "   o   ", "   o   ", "  ooo  ", " o+#=o ", " o##=o ", "o+###=o", "ooooooo",
                "   =   ",
            ],
            [LINE, BEAM, BRASS, GOLD, IVORY[4]],
        );
        let trough = w - 33;
        self.rect(trough, h - 31, 23, 12, LINE);
        self.courses(
            trough + 1,
            h - 30,
            21,
            if self.snow { &[SNOW, ICE, COPPER[2], ICE, SLATE[1]] } else { &[SLATE[4], COPPER[1], COPPER[2], ICE, SLATE[1]] },
        );
        self.rect(trough + 1, h - 25, 21, 5, SLATE[3]);
        self.rect(trough + 3, h - 25, 5, 5, SLATE[4]);
        if w > 80 {
            self.straw_bale(w - 34, 16);
            self.straw_bale(w - 51, 18);
        }
        self.depth = PORCH;
        self.fence(h - 4);
        for x in [9, w / 2, w - 11] {
            self.greenery(x, h - 1, 1);
        }
    }

    // Convex pixel faces with a one-pixel outline. Each vehicle is drawn
    // as an overhead solid (top, near flank and leading face), never a
    // side elevation. All coordinates are still local to its blocked plot.
    fn tractor_face(&mut self, points: &[(i32, i32)], ink: u32, outline: bool) {
        let xmin = points.iter().map(|p| p.0).min().unwrap();
        let xmax = points.iter().map(|p| p.0).max().unwrap();
        let ymin = points.iter().map(|p| p.1).min().unwrap();
        let ymax = points.iter().map(|p| p.1).max().unwrap();
        for y in ymin..=ymax {
            for x in xmin..=xmax {
                let mut pos = false;
                let mut neg = false;
                for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
                    let cross = (b.0-a.0)*(y-a.1)-(b.1-a.1)*(x-a.0);
                    pos |= cross > 0;
                    neg |= cross < 0;
                }
                if !(pos && neg) { self.dot(x,y,ink); }
            }
        }
        if outline {
            for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)) {
                self.girder(a,b,LINE);
            }
        }
    }

    // The two axles use four actual tires. The far silhouettes read as
    // thick treads, the near pair reveal the recessed hub and cast shadow.
    fn tractor_tire(&mut self, x:i32, y:i32, rx:i32, ry:i32, far:bool) {
        for j in -ry..=ry {
            for i in -rx..=rx {
                let dist = 100*(i*i*ry*ry+j*j*rx*rx)/(rx*rx*ry*ry);
                if dist > 100 { continue; }
                let color=if dist>76 { LINE }
                    else if far { if (i+j).rem_euclid(4)==0 { SLATE[2] } else { SLATE[1] } }
                    else if dist<13 { SLATE[1] }
                    else if dist<28 { if i+j<0 { IVORY[3] } else { CEDAR[2] } }
                    else if dist<36 { BEAM }
                    else if (i+j/2).rem_euclid(5)==0 && j<ry-2 { SLATE[2] }
                    else { SLATE[1] };
                self.dot(x+i,y+j,color);
            }
        }
        if !far { self.dot(x-1,y-1,SLATE[4]); }
    }

    fn tractor_ground_shadow(&mut self, x:i32, y:i32, width:i32, height:i32) {
        let ink=if self.snow {0xaebecb} else {0xc49a60};
        for j in -height..=height {
            for i in -width..=width {
                if i*i*height*height+j*j*width*width<=width*width*height*height {
                    // Irregular, one-pixel quiet ground shadow.
                    if (i+j).rem_euclid(7)!=0 || j.abs()<height-1 { self.dot(x+i,y+j,ink); }
                }
            }
        }
    }

    pub(super) fn tractor(&mut self) {
        let trailer=self.w>100;
        let x=if trailer {60} else {20};
        let y=self.h-13;
        let body=if trailer {PINE} else {BERRY};
        self.yard(if trailer {16} else {21});
        self.fence(if trailer {17} else {22});
        self.tractor_ground_shadow(x+28,y-1,29,6);

        if trailer {
            // Low open hay wagon behind the tractor. Visible floor, rear
            // wall, near wall, slanted leading end and two small axles.
            let u=7; let v=y-6;
            self.tractor_ground_shadow(u+21,v+8,23,6);
            self.tractor_tire(u+15,v-13,6,7,true);
            self.tractor_tire(u+37,v-10,6,7,true);
            self.tractor_face(&[(u+39,v-8),(u+56,v-12),(u+56,v-8),(u+40,v-4)],SLATE[1],true);
            self.tractor_face(&[(u,v-13),(u+10,v-23),(u+46,v-19),(u+38,v-9)],CEDAR[3],true);
            self.tractor_face(&[(u+4,v-13),(u+11,v-21),(u+41,v-18),(u+35,v-11)],BRASS,false);
            // Top-view hay bales with binding and uneven snow caps.
            for col in 0..3 {
                let bx=u+8+col*10;
                let by=v-17+col;
                self.tractor_face(&[(bx,by),(bx+4,by-5),(bx+11,by-4),(bx+7,by+1)],
                    if self.snow {SNOW} else {GOLD},true);
                self.girder((bx+3,by-1),(bx+7,by-5),if self.snow {ICE} else {CEDAR[2]});
            }
            self.tractor_face(&[(u,v-13),(u+38,v-9),(u+38,v+2),(u,v-2)],CEDAR[2],true);
            self.tractor_face(&[(u+38,v-9),(u+46,v-19),(u+46,v-8),(u+38,v+2)],CEDAR[1],true);
            for bx in [u+4,u+14,u+24,u+34] {
                self.girder((bx,v-12+(bx-u)/10),(bx,v-3+(bx-u)/10),CEDAR[4]);
            }
            self.girder((u+1,v-13),(u+37,v-9),if self.snow {SNOW} else {IVORY[3]});
            self.tractor_tire(u+12,v+2,7,7,false);
            self.tractor_tire(u+32,v+4,7,7,false);
        }

        // Four separated wheel centers convey width and foreshortening.
        self.tractor_tire(x+19,y-27,10,11,true);
        self.tractor_tire(x+55,y-25,6,8,true);
        // Chassis: top plane and near flank above the rear/front axles.
        self.tractor_face(&[(x+4,y-19),(x+16,y-33),(x+54,y-28),(x+47,y-14)],SLATE[2],true);
        self.tractor_face(&[(x+4,y-19),(x+47,y-14),(x+47,y-6),(x+4,y-10)],SLATE[1],true);
        // Cab side and distinct angled windscreen face, plus window recesses.
        self.tractor_face(&[(x+8,y-42),(x+29,y-38),(x+29,y-17),(x+8,y-21)],body[1],true);
        self.tractor_face(&[(x+29,y-38),(x+39,y-47),(x+39,y-27),(x+29,y-17)],COPPER[1],true);
        self.tractor_face(&[(x+11,y-39),(x+26,y-36),(x+26,y-26),(x+11,y-29)],COPPER[2],true);
        self.tractor_face(&[(x+31,y-36),(x+37,y-42),(x+37,y-31),(x+31,y-23)],COPPER[3],false);
        self.girder((x+12,y-38),(x+21,y-36),ICE);
        self.girder((x+32,y-35),(x+36,y-39),ICE);
        self.girder((x+18,y-38),(x+18,y-28),SLATE[1]);
        self.girder((x+25,y-23),(x+25,y-21),GOLD);
        // Raised cab canopy: genuine broad top surface, roof drip edge.
        self.tractor_face(&[(x+5,y-43),(x+17,y-53),(x+41,y-49),(x+30,y-39)],
            if self.snow {SNOW} else {body[3]},true);
        self.tractor_face(&[(x+5,y-43),(x+30,y-39),(x+30,y-36),(x+5,y-40)],
            if self.snow {ICE} else {body[1]},true);
        self.tractor_face(&[(x+12,y-44),(x+19,y-50),(x+38,y-48),(x+29,y-41)],
            if self.snow {0xe4f1f5} else {body[3]},false);
        self.girder((x+10,y-44),(x+17,y-50),if self.snow {ICE} else {body[4]});
        self.girder((x+8,y-43),(x+17,y-51),if self.snow {ICE} else {body[4]});
        if !self.snow {
            self.girder((x+22,y-49),(x+15,y-43),body[4]);
            self.girder((x+23,y-49),(x+16,y-43),body[2]);
            self.rect(x+29,y-43,3,2,body[2]);
        }
        self.girder((x+18,y-51),(x+38,y-48),if self.snow {ICE} else {body[4]});
        if self.snow {
            self.girder((x+7,y-42),(x+15,y-41),SNOW);
            self.girder((x+24,y-39),(x+29,y-38),SNOW);
        }
        // Hood rises between the two nearby front tires. Its top, flank
        // and forward radiator are individually colored, not broad stripes.
        self.tractor_face(&[(x+29,y-28),(x+40,y-39),(x+59,y-36),(x+50,y-25)],
            if self.snow {SNOW} else {body[3]},true);
        self.tractor_face(&[(x+29,y-28),(x+50,y-25),(x+50,y-14),(x+29,y-17)],body[2],true);
        self.tractor_face(&[(x+50,y-25),(x+59,y-36),(x+59,y-25),(x+50,y-14)],body[0],true);
        self.girder((x+31,y-26),(x+48,y-23),body[4]);
        self.girder((x+41,y-37),(x+57,y-35),if self.snow {ICE} else {body[4]});
        self.girder((x+39,y-31),(x+54,y-29),if self.snow {0xd6e7ef} else {body[4]});
        if !self.snow { self.girder((x+39,y-30),(x+54,y-28),body[2]); }
        else { self.dot(x+47,y-28,SNOW); self.dot(x+48,y-28,SNOW); }
        for i in 0..3 { self.girder((x+44-i*4,y-20-i/2),(x+44-i*4,y-17-i/2),body[1]); }
        for i in 0..3 { self.girder((x+52+i*2,y-24-i*2),(x+52+i*2,y-18-i*2),SLATE[2]); }
        self.dot(x+52,y-23,GOLD|LIT);
        self.dot(x+58,y-30,GOLD|LIT);
        // Low cylinder exhaust, one weather-lit cap.
        self.rect(x+42,y-43,3,11,LINE);
        self.rect(x+43,y-42,1,9,SLATE[3]);
        self.rect(x+41,y-44,5,2,if self.snow {ICE} else {SLATE[4]});
        // Near rear and front tires carry compact hub and tread detail.
        // Their exposed top strips show tire width and fender curve.
        self.tractor_tire(x+10,y-13,10,13,false);
        self.tractor_tire(x+46,y-8,7,8,false);
        self.tractor_face(&[(x-1,y-16),(x+4,y-26),(x+17,y-25),(x+21,y-16),(x+16,y-17),(x+4,y-18)],
            body[1],true);
        self.tractor_face(&[(x+1,y-18),(x+5,y-25),(x+17,y-24),(x+19,y-18),(x+5,y-20)],
            if self.snow {SNOW} else {body[3]},false);
        self.girder((x+5,y-25),(x+16,y-24),if self.snow {ICE} else {body[4]});
        self.girder((x+40,y-14),(x+44,y-17),if self.snow {SNOW} else {body[3]});
        self.girder((x+44,y-17),(x+51,y-15),if self.snow {ICE} else {body[3]});
        // Small footstep remains readable without extending the footprint.
        self.tractor_face(&[(x+20,y-15),(x+28,y-13),(x+31,y-10),(x+21,y-12)],SLATE[3],true);
        for x in [6,self.w-11] { self.greenery(x,self.h-2,1); }
    }
}
