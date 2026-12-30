//! The Boundary Waters carry routes and Rainy River's ice banks. The
//! shore-facing lip stays inside each solid footprint, including the
//! narrow peninsulas between two canoe passages.
use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LINE, PINE, PORCH, SLATE, SNOW,
    STONE, Sprite,
};

/// Original 11-pixel fallen cedar cross-section. Snow settles onto the
/// rising bark and irregular moss crests; the shaded lower bark and the
/// exposed saw-cut end are still their actual wood.
fn cedar_trunk_inks(x:i32,snow:bool)->[u32;11] {
    let mut p=[LINE,CEDAR[4],CEDAR[3],CEDAR[2],CEDAR[1],CEDAR[2],CEDAR[2],CEDAR[1],BEAM,BEAM,LINE];
    if snow {
        let drift=if x.rem_euclid(17)<12{3}else{2};
        p[1]=SNOW;
        p[2]=if x.rem_euclid(11)<9{0xdbeef1}else{ICE};
        if drift==3{p[3]=0xa2c5d1;}
    }
    p
}
fn cedar_moss_inks(snow:bool)->[u32;3] {
    if snow {[PINE[0],SNOW,ICE]}else{[PINE[1],PINE[3],PINE[2]]}
}

/// Powder on the crown of the real inverted canoe. Near the compressed
/// tips, the exposed upper face narrows instead of covering the gunwale.
fn portage_crown_powder(i:i32,r:i32,span:i32,row:i32,snow:bool)->Option<u32>{
    let thickness=if i.abs()*3<r*2 {3+(i.rem_euclid(19)<12) as i32}else{2};
    if !snow || row<1 || row>thickness || row>=span-3 {return None;}
    Some(match row {1=>SNOW,2=>0xdbeef1,3=>ICE,_=>0xa2c5d1})
}

impl Sprite {
    fn shelf(&mut self, x: i32, y: i32, r: i32, rise: i32, seed: i32) {
        let granite = [0x28364a, 0x495c6c, 0x7c8291, 0xacaca8, 0xe3dac0];
        for dx in -r..=r {
            let edge = dx * dx / r;
            let seam = (seed + dx).rem_euclid(16);
            let top = y - rise + edge / 3 - seam / 6;
            let bottom = y - edge / 5;
            self.rect(x + dx, top, 1, bottom - top + 1, granite[0]);
            for row in top + 1..bottom {
                let v = row - top;
                let tone = if v == 1 {
                    4
                } else if v < rise / 4 + 2 && seam != 0 {
                    3
                } else if dx > r / 2 || seam < 2 || row >= bottom - 2 {
                    1
                } else if (row + seam / 4) % 6 == 0 {
                    3
                } else {
                    2
                };
                self.dot(x + dx, row, granite[tone]);
            }
            if seam < 5 && dx.abs() < r - 3 {
                self.courses(x + dx, top + 1, 1, &[PINE[3], PINE[2], PINE[1]]);
            }
        }
    }

    // Short ledges in the two Boundary Waters lakes occupy one 32px
    // block. Keep the low end facing the same shore as the modeled slab.
    pub(super) fn island_ledge(
        &mut self,
        site: crystal_core::northstar::tree_seasons::boundary::Outcrop,
    ) {
        use crystal_core::northstar::tree_seasons::boundary::Cover;

        let [x, y] = site.at;
        let seed = x * 11 + y * 7;
        let side = if site.aspect[0] < 0 { -1 } else { 1 };
        let rise = 7 + i32::from(site.rise) / 2;
        self.shelf(15, 28, 15, rise, seed);
        self.shelf(15 - side * 5, 27 - rise / 2, 9, 7, seed + 3);
        self.shelf(15 + side * 6, 31, 8, 6, seed + 11);
        let foot = 27 - rise;
        for i in -11_i32..=11 {
            let v = foot + 4 + (i * side + i.abs() / 3).div_euclid(5);
            self.dot(15 + i, v, if i < 5 { 0xe5d8c7 } else { 0xbcb3ad });
            if self.snow {
                self.courses(15 + i, foot + i * i / 64, 1, &[SNOW, 0xc5e1e9]);
            }
        }
        self.depth = PORCH;
        let root = 14 - side * 4;
        if site.cover != Cover::Juniper {
            for j in 0..foot {
                let u = root + side * (j * j / 40 - j / 6);
                let v = foot + 1 - j;
                self.rect(u - 1, v, 3, 1, LINE);
                self.dot(u, v, if j % 3 == 0 { CEDAR[1] } else { CEDAR[3] });
                if j % 4 == 1 && j > 2 {
                    let length = 3 + (seed + j).rem_euclid(4);
                    let end = u + if j % 8 == 1 { side * length } else { -side * 3 };
                    self.girder((u, v), (end, v - 2), BEAM);
                    if site.cover == Cover::Pine {
                        for i in -4_i32..=4 {
                            self.courses(end + i, v - 4 + i.abs() / 3, 1, &[
                                PINE[0], if self.snow { SNOW } else { PINE[3] },
                                PINE[2], PINE[1], LINE,
                            ]);
                        }
                    }
                }
            }
        }
        self.greenery(root, foot + 3, 1);
        if site.cover == Cover::Juniper {
            self.greenery(16, foot + 2, 1);
        }
    }

    pub(super) fn granite(&mut self, seed: i32) {
        let (w, h) = (self.w, self.h);
        if (w, h) == (64, 32) {
            self.shelf(17, 26, 16, 22, seed);
            self.shelf(42, 27, 19, 16, seed + 5);
            self.shelf(24, 30, 15, 9, seed + 8);
            self.greenery(8, 25, 1);
            self.greenery(48, 28, 1);
            return;
        }
        let c = w / 2;
        let pine = if seed % 3 == 0 { w / 3 } else { w * 2 / 3 };
        self.shelf(c, h - 7, c - 2, h / 3 + 9, seed);
        self.shelf(pine, h - 20, w / 4, h / 3, seed + 11);
        self.depth = PORCH;
        // A curved red pine with the longer boughs swept inland.
        let base = h - 23;
        for j in 0..base - 5 {
            let x = pine - j / 7 + j * j / (base * 5);
            self.rect(x - 2, base - j, 5, 1, LINE);
            self.rect(x - 1, base - j, 3, 1, CEDAR[1]);
            self.dot(x - 1, base - j, CEDAR[3]);
        }
        for i in 0..4 {
            let x = pine + i * 2;
            let y = 9 + i * (base - 17) / 4;
            let span = 7 + i * 3;
            self.girder((pine, y + 8), (x + span, y), BEAM);
            for dx in -span..=span {
                let v = y + dx * dx / (span * 3) - dx / 7;
                self.courses(
                    x + dx,
                    v,
                    1,
                    &[PINE[0], PINE[3], PINE[2], PINE[2], PINE[1], PINE[0]],
                );
                if (dx + seed) % 4 == 0 {
                    self.rect(x + dx, v + 3, 1, 4, PINE[1]);
                }
            }
        }
        self.shelf(w - pine, h - 4, w / 4, 14, seed + 6);
        self.greenery(pine, h - 16, 1);
        self.greenery(w - 12, h - 7, 1);
    }

    pub(super) fn fallen_cedar(&mut self) {
        let (w, h) = (self.w, self.h);
        let end = h - 11;
        if h > 32 {
            self.shelf(w / 2, end + 3, w / 2 - 3, 18, 5);
            self.spruce(w - 14, end - 9);
        }
        for i in 0..5 {
            let x = w - 17 - i * 5;
            self.girder((w - 16, end - 10), (x + 13, end - 3 * i - 10), CEDAR[1]);
            self.greenery(x + 7, end - 2 * i - 9, 1);
        }
        for (x, dy) in [(27, -7), (41, -11), (56, -4)] {
            let mut bark=CEDAR;
            if self.snow { bark[4]=0xdbeef1; }
            self.brace((x, end - x / 8), (x - 7, end - x / 8 + dy), bark);
        }
        for x in 10..w - 10 {
            let y = end - x * 11 / w;
            self.courses(
                x,
                y - 5,
                1,
                &cedar_trunk_inks(x,self.snow),
            );
            if x % 14 < 8 {
                self.courses(x, y - 5, 1, &cedar_moss_inks(self.snow));
            }
        }
        self.motif(
            3,
            end - 7,
            &[
                "   oooooo   ",
                "  o++++++o  ",
                " o+#=====#o ",
                " o+#=+++=#o ",
                "o+#=+===+=#o",
                "o+#=+=.==+#o",
                "o##=+=..=+#o",
                "o##=+===+=#o",
                " o##=+++=#o ",
                " o=##===#=o ",
                "  o======o  ",
                "   oooooo   ",
            ],
            CEDAR,
        );
        for x in [16, w / 3, w - 24] {
            self.greenery(x, h - 2, 1);
        }
    }

    pub(super) fn portage(&mut self, blue: bool) {
        let (w, h) = (self.w, self.h);
        if h > 32 {
            self.spruce(9, 37);
            self.spruce(w - 12, 33);
            self.shelf(w / 2, h - 6, w / 2 - 1, 20, 3);
        }
        // A pair of timber A-frames carries an inverted canoe. A paddle
        // hangs below the gunwale, leaving the portage lane unobstructed.
        let y = h - 18;
        for x in [w / 4, 3 * w / 4] {
            self.brace((x, y - 4), (x - 5, h - 3), CEDAR);
            self.brace((x, y - 4), (x + 5, h - 3), CEDAR);
        }
        let paint = if blue { COPPER } else { BERRY };
        let r = w / 2 - 3;
        for i in -r..=r {
            let lift = i * i * 7 / (r * r);
            let top = y - 9 + lift / 2;
            let bottom = y + 4 - lift;
            self.rect(i + w / 2, top, 1, bottom - top + 1, LINE);
            self.rect(i + w / 2, top + 1, 1, bottom - top - 1, paint[2]);
            self.courses(i + w / 2, top + 1, 1, &[paint[4], paint[3]]);
            for row in 1..=4 {
                if let Some(ink)=portage_crown_powder(i,r,bottom-top,row,self.snow){
                    self.dot(i+w/2,top+row,ink);
                }
            }
            self.courses(i + w / 2, bottom - 3, 1, &[IVORY[4], paint[1], BEAM]);
            if (i.abs() - w / 4).abs() <= 1 {
                self.rect(i + w / 2, top, 1, bottom - top, STONE[1]);
                self.dot(i + w / 2, top + 1, if self.snow { SNOW } else { STONE[4] });
            }
        }
        self.courses(8, y + 7, w - 20, &[LINE, GOLD, LINE]);
        self.courses(
            w - 24,
            y + 5,
            16,
            &[LINE, IVORY[4], GOLD, GOLD, BRASS, BEAM, LINE],
        );
        self.greenery(8, h - 2, 1);
        self.greenery(w - 7, h - 2, 1);
    }

    pub(super) fn pressure_ridge(&mut self, seed: i32) {
        let (w, h) = (self.w, self.h);
        self.depth = EAVE;
        for rank in 0..2 {
            for i in 0..=w / 18 {
                let base = h - 8 + rank * 4;
                let x = 9 + i * 18 + rank * 4;
                let rise = (h / 2 + (i * 13 + seed) % (h / 3)) / (rank + 1);
                let skew = (seed + i * 7) % 13 - 6;
                // Asymmetric planes catch the low sun on their top edges.
                for dy in 0..rise {
                    let half = 1 + (rise - dy) * 11 / rise;
                    let center = x + skew * dy / rise;
                    let y = base - dy;
                    self.rect(center - half, y, half * 2 + 1, 1, SLATE[1]);
                    self.rect(center - half + 1, y, half, 1, ICE);
                    self.rect(center + 1, y, half - 1, 1, 0x458fc6);
                    self.rect(center - half + 1, y, 1 + half / 4, 1, SNOW);
                    if half > 3 {
                        self.dot(center, y, 0xd4f9ff);
                        self.dot(center + half - 2, y, 0x2f6399);
                    }
                    if dy < 3 {
                        self.rect(
                            center - half,
                            y,
                            half * 2,
                            1,
                            [SLATE[2], ICE, SNOW][dy as usize],
                        );
                    }
                }
            }
        }
        for x in (1..w - 6).step_by(9) {
            self.courses(x, h - 5 - x % 3, 6, &[SNOW, 0xd4f5ff, ICE]);
        }
    }
}

#[cfg(test)]
#[test]
fn fallen_cedar_powder_keeps_its_original_bark_endgrain_and_moss_silhouette() {
    let clear=[LINE,CEDAR[4],CEDAR[3],CEDAR[2],CEDAR[1],CEDAR[2],CEDAR[2],CEDAR[1],BEAM,BEAM,LINE];
    // The actual five Preserve landmark source plots are 96x64 (2),
    // 128x32 (1), and 96x32 (2). All have the same native trunk course.
    for width in [96,128] {
        let mut caps=0;
        let mut shallow=0;
        for x in 10..width-10 {
            assert_eq!(cedar_trunk_inks(x,false),clear);
            let snow=cedar_trunk_inks(x,true);
            assert_eq!(snow[0],LINE);
            assert_eq!(snow[1],SNOW);
            assert_eq!(snow[4..],clear[4..],"lower bark and silhouette");
            if snow[3]==clear[3]{shallow+=1;}else{caps+=1;}
        }
        assert!(caps>40&&shallow>15);
    }
    assert_eq!(cedar_moss_inks(false),[PINE[1],PINE[3],PINE[2]]);
    assert_eq!(cedar_moss_inks(true),[PINE[0],SNOW,ICE]);
}

#[cfg(test)]
#[test]
fn inverted_portage_hull_powder_tapers_before_the_original_gunwale(){
    // Whole-source rack sizes: Boundary Waters and two Preserve racks 64x64,
    // the remaining two Preserve racks 96x32 and 96x64.
    for w in [64i32,96] {
        let r=w/2-3;let mut powder=0;let mut bare_tips=0;
        for i in -r..=r {
            let lift=i*i*7/(r*r);let span=13-lift-lift/2;
            for row in 0..=span {
                assert_eq!(portage_crown_powder(i,r,span,row,false),None);
                let cap=portage_crown_powder(i,r,span,row,true);
                if cap.is_some(){assert!(row>0&&row<span-3);powder+=1;}
                if row>=span-3{assert_eq!(cap,None);}
            }
            if portage_crown_powder(i,r,span,1,true).is_none(){bare_tips+=1;}
        }
        assert!(powder>100&&bare_tips>=2);
    }
}

#[cfg(test)]
#[test]
fn native_portage_rack_art_retains_gunwale_straps_and_hull_in_both_clocks(){
    use super::super::{CLEAR,Fixtures,Kind};
    for (w,h,blue) in [(64,64,false),(96,32,false),(64,64,true),(64,64,true),(96,64,true)] {
        for night in [false,true] {
            let paint=if blue{COPPER}else{BERRY};
            let draw=|snow|{
                let mut a=Sprite{depth:EAVE,w,h,door:-1,kind:Kind::Portage,double:false,seed:0,snow,night,roof:PINE,wall:CEDAR,pixels:vec![CLEAR;(w*h)as usize],fixtures:Fixtures::default()};
                a.portage(blue);a.pixels
            };
            let a=draw(false);let b=draw(true);let r=w/2-3;let y=h-18;let mut powder=0;
            for i in -r..=r {
                let lift=i*i*7/(r*r);let top=y-9+lift/2;let bottom=y+4-lift;
                let x=i+w/2;
                let ink=|p:&Vec<u32>,row:i32|p[(row*w+x)as usize]&0xffffff;
                if (i.abs()-w/4).abs()<=1{
                    assert_eq!(ink(&a,top+1),STONE[4]);assert_eq!(ink(&b,top+1),SNOW);
                    for row in top+2..bottom {assert_eq!(ink(&a,row),STONE[1]);assert_eq!(ink(&b,row),STONE[1]);}
                    continue;
                }
                if bottom-top>6 {
                    assert_eq!(ink(&a,top),LINE);assert_eq!(ink(&b,top),LINE);
                    assert_eq!(ink(&a,bottom-3),IVORY[4]);assert_eq!(ink(&b,bottom-3),IVORY[4]);
                    assert_eq!(ink(&a,bottom-2),paint[1]);assert_eq!(ink(&b,bottom-2),paint[1]);
                    assert_eq!(ink(&a,bottom-1),BEAM);assert_eq!(ink(&b,bottom-1),BEAM);
                    for row in 1..=4 {
                        if let Some(cap)=portage_crown_powder(i,r,bottom-top,row,true){assert_eq!(ink(&b,top+row),cap);assert_ne!(ink(&a,top+row),cap);powder+=1;}
                    }
                }
            }
            assert!(powder>80);
        }
    }
}
