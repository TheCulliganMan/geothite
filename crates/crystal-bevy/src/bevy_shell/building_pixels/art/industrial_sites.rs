//! Distinct working-city elevations. Preserve the full original plot and
//! entrance; only named authenticated industrial sites use these roof courses.
use super::{BEAM, BRASS, BRICK, COPPER, EAVE, GOLD, ICE, LINE, LIT, SLATE, SNOW, STONE, Sprite};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IndustrialSite {
    OreWarehouse,
    CargoOffice,
    HarborWorkshop,
    ToolWorkshop,
    PrintShop,
    EastWorkshop,
}
impl IndustrialSite {
    fn from_sprite(s: &Sprite) -> Option<Self> {
        Some(if s.is_site("MN_DULUTH_X_OREWAREHOUSE_1F") {
            Self::OreWarehouse
        } else if s.is_site("MN_DULUTH_X_CARGOOFFICE") {
            Self::CargoOffice
        } else if s.is_site("MN_DULUTH_HARBOR_WORKSHOP") {
            Self::HarborWorkshop
        } else if s.is_site("MN_MINNEAPOLIS_TOOL_WORKSHOP") {
            Self::ToolWorkshop
        } else if s.is_site("MN_MINNEAPOLIS_PRINT_SHOP") {
            Self::PrintShop
        } else if s.is_site("MN_SPX_EAST_WORKSHOP") {
            Self::EastWorkshop
        } else {
            return None;
        })
    }
}
// Only the two actual uncovered Duluth metal sheds. The snow follows each
// stepped upper roof face, preserves the dark structural seam and stops
// short of the lower eave and vertical wall. Other named industries retain
// their existing art.
fn duluth_metal_powder(site:IndustrialSite,x:i32,row:i32,top:i32,eave:i32,seam:i32,snow:bool)->Option<u32>{
    if !snow||!matches!(site,IndustrialSite::OreWarehouse|IndustrialSite::CargoOffice)||seam==0||row<=top+1{return None;}
    let depth=(eave-top-5)*2/3+(x.rem_euclid(17)<9)as i32;
    let r=row-top;
    if r>depth||row>=eave-5{return None;}
    Some(if seam==1||r==depth{ICE}else if r<depth-2{SNOW}else{0xdbeef1})
}

impl Sprite {
    pub(super) fn industrial_elevation(&mut self, eave: i32) -> bool {
        let Some(site) = IndustrialSite::from_sprite(self) else {
            return false;
        };
        if self.w < 48 || eave < 16 {
            return false;
        }
        let w = self.w;
        let y = eave;
        self.depth = EAVE;
        let (metal, trim) = match site {
            IndustrialSite::OreWarehouse => (SLATE, STONE),
            IndustrialSite::CargoOffice => (COPPER, STONE),
            IndustrialSite::HarborWorkshop => (SLATE, BRICK),
            IndustrialSite::ToolWorkshop => (COPPER, BRICK),
            IndustrialSite::PrintShop => (SLATE, BRICK),
            IndustrialSite::EastWorkshop => (SLATE, STONE),
        };
        self.roof = metal;
        // Long silos/metal shed roofs are not the repeated sawtooth chapel.
        // The roof face is stepped by actual pixel row and stops at the old eave.
        let top_at = |x: i32| -> i32 {
            let c = w / 2;
            match site {
                IndustrialSite::OreWarehouse => 4 + (x - c).abs() * 10 / c.max(1),
                IndustrialSite::CargoOffice => 9 + if x < 9 || x >= w - 9 { 3 } else { 0 },
                IndustrialSite::HarborWorkshop => 4 + (x - c).abs() * 13 / c.max(1),
                IndustrialSite::ToolWorkshop => 7 + (x % ((w / 2).max(1))) * 7 / (w / 2).max(1),
                IndustrialSite::PrintShop => 8 + (x - c).abs() * 5 / c.max(1),
                IndustrialSite::EastWorkshop => 5 + (x % ((w / 3).max(1))) * 10 / (w / 3).max(1),
            }
            .min(y - 5)
        };
        for x in 1..w - 1 {
            let top = top_at(x);
            self.rect(x, top, 1, y - top, LINE);
            self.dot(x, top + 1, if self.snow { SNOW } else { metal[4] });
            for row in top + 2..y - 4 {
                let seam = x.rem_euclid(if matches!(site, IndustrialSite::OreWarehouse) {
                    11
                } else {
                    9
                });
                let color = if seam == 0 {
                    metal[1]
                } else if seam == 1 {
                    metal[3]
                } else if row - top < 4 {
                    metal[3]
                } else if row > y - 8 {
                    metal[1]
                } else {
                    metal[2]
                };
                self.dot(x, row, duluth_metal_powder(site,x,row,top,y,seam,self.snow).unwrap_or(color));
            }
        }
        // Each real trade has a different built service on the roof.
        match site {
            IndustrialSite::OreWarehouse => {
                // Raised rail transloading monitor under the long gable, vents in pairs.
                let x = w / 5;
                let span = w * 3 / 5;
                self.rect(x, 3, span, 9, LINE);
                self.rect(x + 1, 4, span - 2, 7, SLATE[2]);
                for i in (x + 3..x + span - 3).step_by(9) {
                    self.rect(i, 5, 6, 4, SLATE[1]);
                    self.rect(i + 1, 5, 1, 3, if self.night { GOLD | LIT } else { ICE });
                }
                self.courses(
                    x - 1,
                    3,
                    span + 2,
                    &[LINE, if self.snow { SNOW } else { SLATE[4] }],
                );
                self.rect(5, y - 9, 2, 8, BRASS);
                self.rect(w - 7, y - 9, 2, 8, BRASS);
            }
            IndustrialSite::CargoOffice => {
                // Low masonry parapet and telegraph dispatcher clerestory.
                self.courses(
                    1,
                    8,
                    w - 2,
                    &[
                        LINE,
                        if self.snow { SNOW } else { STONE[4] },
                        STONE[2],
                        STONE[1],
                    ],
                );
                let x = w / 4;
                let span = w / 2;
                self.rect(x, 3, span, 9, LINE);
                self.rect(x + 1, 4, span - 2, 7, COPPER[2]);
                if self.snow {
                    self.courses(x+1,4,span-2,&[SNOW,ICE]);
                }
                for i in (x + 3..x + span - 3).step_by(8) {
                    self.rect(i, 6, 5, 4, if self.night { GOLD | LIT } else { COPPER[0] });
                    self.dot(i, 6, ICE);
                }
                self.rect(w - 10, 2, 3, 13, LINE);
                self.rect(w - 9, 2, 1, 10, BRASS);
            }
            IndustrialSite::HarborWorkshop => {
                // Ventilated marine repair shed, single broad steel roof and hooded stacks.
                for x in [w / 4, w * 3 / 4] {
                    self.rect(x - 4, 4, 9, 10, LINE);
                    self.courses(
                        x - 5,
                        3,
                        11,
                        &[LINE, if self.snow { SNOW } else { SLATE[4] }, SLATE[2]],
                    );
                    self.rect(x - 2, 7, 5, 5, SLATE[1]);
                    for v in (7..12).step_by(2) {
                        self.rect(x - 2, v, 5, 1, SLATE[3]);
                    }
                }
                self.rect(4, y - 10, 8, 6, COPPER[0]);
                self.rect(5, y - 9, 6, 4, COPPER[2]);
                self.rect(w - 12, y - 10, 8, 6, COPPER[0]);
                self.rect(w - 11, y - 9, 6, 4, COPPER[2]);
            }
            IndustrialSite::ToolWorkshop => {
                // Counterweighted extractor boxes and twin rooftop ducts.
                for x in [w / 4, w * 3 / 4] {
                    self.rect(x - 6, 4, 13, 10, LINE);
                    self.rect(x - 5, 5, 11, 8, SLATE[3]);
                    for vx in (x - 4..x + 5).step_by(3) {
                        self.rect(vx, 7, 1, 5, SLATE[1]);
                    }
                    self.courses(
                        x - 7,
                        3,
                        15,
                        &[LINE, if self.snow { SNOW } else { SLATE[4] }],
                    );
                }
                self.rect(w / 2 - 1, 4, 3, 12, LINE);
                self.rect(w / 2, 5, 1, 9, BRASS);
            }
            IndustrialSite::PrintShop => {
                // Glass reader's monitor and flat press-plant ventilation.
                let x = w / 5;
                let span = w * 3 / 5;
                self.rect(x, 3, span, 10, LINE);
                self.rect(x + 1, 4, span - 2, 8, SLATE[1]);
                for i in (x + 3..x + span - 2).step_by(10) {
                    self.rect(i, 5, 7, 5, if self.night { GOLD | LIT } else { COPPER[2] });
                    self.rect(i, 5, 6, 1, ICE);
                    self.dot(i + 1, 6, ICE);
                }
                self.courses(
                    x - 1,
                    3,
                    span + 2,
                    &[LINE, if self.snow { SNOW } else { SLATE[4] }],
                );
                self.rect(w - 11, 3, 5, 13, LINE);
                self.rect(w - 10, 4, 3, 10, BRICK[3]);
            }
            IndustrialSite::EastWorkshop => {
                // Spaced ash stacks and three blacksmith furnace clerestories.
                let span = (w / 3).max(1);
                for k in 0..3 {
                    let x = k * span + span / 2;
                    self.rect(x - 3, 2, 7, 14, LINE);
                    self.rect(x - 2, 3, 5, 12, BRICK[2]);
                    self.rect(x - 2, 3, 2, 11, BRICK[3]);
                    self.courses(
                        x - 5,
                        1,
                        11,
                        &[LINE, if self.snow { SNOW } else { STONE[3] }, BRICK[1]],
                    );
                    for v in (6..14).step_by(4) {
                        self.rect(x - 2, v, 5, 1, BRICK[1]);
                    }
                }
            }
        }
        // Original eave/front attachment is unchanged; only distinct metal trim.
        self.courses(
            0,
            y - 4,
            w,
            &[
                LINE,
                if self.snow { SNOW } else { trim[4] },
                trim[2],
                trim[1],
                LINE,
                BEAM,
            ],
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_duluth_industrial_faces_hold_powder_without_losing_metal_seams_or_monitor_glass(){
        use super::super::{CLEAR,Kind,facade_seed};
        for (name,w,h,site) in [("MN_DULUTH_X_OREWAREHOUSE_1F",192,96,IndustrialSite::OreWarehouse),("MN_DULUTH_X_CARGOOFFICE",96,64,IndustrialSite::CargoOffice)] {
            for night in [false,true] {
                let draw=|snow|{
                    let mut s=Sprite{depth:EAVE,w,h,door:40,kind:Kind::Hall,double:false,seed:facade_seed(name),snow,night,roof:SLATE,wall:BRICK,pixels:vec![CLEAR;(w*h)as usize],fixtures:super::super::Fixtures::default()};
                    assert!(s.industrial_elevation(30));s.pixels
                };
                let clear=draw(false);let snow=draw(true);let mut powder=0;
                for x in 1..w-1 {
                    let top=match site{IndustrialSite::OreWarehouse=>4+(x-w/2).abs()*10/(w/2),_=>9+if x<9||x>=w-9{3}else{0}};
                    let seam=x.rem_euclid(if site==IndustrialSite::OreWarehouse{11}else{9});
                    for row in top+2..26 {
                        let i=(row*w+x)as usize;
                        if let Some(cap)=duluth_metal_powder(site,x,row,top,30,seam,true){if snow[i]&0xffffff==cap && clear[i]!=snow[i]{powder+=1;}}
                        assert_eq!(duluth_metal_powder(site,x,row,top,30,seam,false),None);
                    }
                }
                assert!(powder>if w==192{900}else{500},"{name} visible powder={powder}");
                let (x,span,first)=if w==192{(w/5,w*3/5,5)}else{(w/4,w/2,6)};
                for row in first..first+4 {for col in x+3..x+span-3 {let i=(row*w+col)as usize;assert_eq!(clear[i],snow[i],"monitor {name} {col},{row}");}}
                assert_eq!(&clear[(28*w)as usize..],&snow[(28*w)as usize..],"unchanged lower roof/eave/facade");
            }
        }
    }
    #[test]
    fn six_exact_industrial_sites_have_distinct_winter_and_summer_roofs() {
        use super::super::{CLEAR, Kind, facade_seed};
        let names = [
            "MN_DULUTH_X_OREWAREHOUSE_1F",
            "MN_DULUTH_X_CARGOOFFICE",
            "MN_DULUTH_HARBOR_WORKSHOP",
            "MN_MINNEAPOLIS_TOOL_WORKSHOP",
            "MN_MINNEAPOLIS_PRINT_SHOP",
            "MN_SPX_EAST_WORKSHOP",
        ];
        let mut summer = std::collections::BTreeSet::new();
        for name in names {
            let fixture = |snow| Sprite {
                depth: 0,
                w: 96,
                h: 64,
                door: 48,
                kind: Kind::Hall,
                double: false,
                seed: facade_seed(name),
                snow,
                night: false,
                roof: SLATE,
                wall: BRICK,
                pixels: vec![CLEAR; 96 * 64],
                fixtures: super::super::Fixtures::default(),
            };
            let mut dry = fixture(false);
            let mut winter = fixture(true);
            assert!(dry.industrial_elevation(30));
            assert!(winter.industrial_elevation(30));
            assert_ne!(dry.pixels, winter.pixels);
            assert_eq!(dry.door, 48);
            assert!(dry.pixels[32 * 96..].iter().all(|&v| v == CLEAR));
            assert!(winter.pixels[32 * 96..].iter().all(|&v| v == CLEAR));
            assert!(summer.insert(dry.pixels));
        }
    }
}
