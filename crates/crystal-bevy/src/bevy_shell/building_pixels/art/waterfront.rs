//! Boat sheds, sailing clubs and fishing cabins. The skiff stays on the
//! wider side of the door, even when the whole elevation faces the other way.
use super::{
    BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PORCH,
    SLATE, SNOW, Sprite,
};

const SLOOP: &[&str] = &[
    "          o###o       ",
    "         +o           ",
    "       +++o=#         ",
    "      ++++o=##        ",
    "    ++++++o=###       ",
    "  oooooooooooooooooo  ",
    "   o==###########=o   ",
    "    oooooooooooooo    ",
    " +++   +++++    ++++  ",
];

// The Duluth boatbuilder's real curved upper keel roof is outdoors, not
// one of its portholes or wall panels. Snow settles on the topmost courses
// and narrows with the curved end, leaving the original cedar lip below.
fn boatbuilder_keel_powder(x:i32,top:i32,eave:i32,row:i32,snow:bool)->Option<u32>{
    if !snow||row<=top||row>=eave-4{return None;}
    let drift=5+(x.rem_euclid(19)<12)as i32;
    match row-top {1=>Some(SNOW),2=>Some(0xdbeef1),3=>Some(ICE),4..=6 if row-top<=drift=>Some(0xb9d2dd),_=>None}
}

impl Sprite {
    pub(super) fn pier_flag(&mut self, x: i32, y: i32) {
        let dir = if x < self.w / 2 { 1 } else { -1 };
        self.rect(x - 1, y, 3, 15, LINE);
        self.rect(x, y + 1, 1, 13, CEDAR[3]);
        self.dot(x, y + 1, GOLD);
        for i in 1..=11 {
            let top = y + 2 + i / 5;

            self.rect(x + i * dir, top, 1, 8, LINE);
            self.rect(x + i * dir, top + 1, 1, 6, BERRY[2]);
            self.rect(
                x + i * dir,
                top + 3,
                1,
                2,
                if i <= 7 { LIGHT } else { BERRY[1] },
            );
        }
    }

    pub(super) fn harbor_roof(&mut self, c: i32, end: i32, y: i32) {
        let cyan = self.is_site("MN_MINNEAPOLIS_RIVER_NATURALIST")
            || self.is_site("MN_PINE_COUNTRY_FISHING_GURU_HOUSE");
        let canoe = self.is_site("MN_DETROIT_LAKES_CANOE_CABIN");
        let club = self.is_site("MN_DULUTH_X_SAILORCLUB_1F");
        let builder = self.is_site("MN_DULUTH_X_BOATBUILDER");
        let tower =
            self.is_site("MN_DULUTH_X_LAKESIDEHOME") || self.is_site("MN_DULUTH_X_BOATCLUB_1F");
        let masted = self.w > 64 || self.is_site("MN_DULUTH_HARBOR_HOUSE");
        let cabin = self.is_site("MN_DRIFTLESS_FISHING_GURU_HOUSE")
            || self.is_site("MN_DULUTH_X_FISHERCOTTAGE");
        self.roof = if cyan {
            PINE
        } else if club || canoe {
            BERRY
        } else if builder || cabin {
            SLATE
        } else if tower {
            COPPER
        } else {
            LAKE
        };
        let p = self.roof;
        if builder {
            // A long copper keel over the bays of the boatyard.
            for x in 1..self.w - 1 {
                let edge = x.min(self.w - 1 - x);
                let top = 3 + (21 - edge).max(0).pow(2) / 18;
                self.rect(x, top, 1, y - top, LINE);
                self.rect(
                    x,
                    top + 1,
                    1,
                    y - top - 2,
                    if x % 9 < 2 { CEDAR[1] } else { CEDAR[2] },
                );
                self.courses(x, top, 1, &[LINE, IVORY[4], CEDAR[3], CEDAR[1], LINE]);
                for row in top+1..(top+7).min(y-4) {
                    if let Some(ink)=boatbuilder_keel_powder(x,top,y,row,self.snow){self.dot(x,row,ink);}
                }
            }
            for x in (22..self.w - 10).step_by(18) {
                self.porthole(x, y - 10);
            }
            self.chimney(self.w - 16);
            return;
        }
        self.slope(if tower || canoe || club { 12 } else { 6 }, y);
        if self.w > 64 {
            for x in (16..self.w - 10).step_by(28) {
                if (x - c).abs() > 24 && (x - end).abs() > 12 {
                    self.dormer(x, y - 4);
                }
            }
        }
        if tower {
            self.turret(end, y);
        } else if cabin {
            self.chimney(end);
        } else if masted || canoe {
            self.pier_flag(end, 1);
        } else {
            self.dormer(end, y - 4);
        }
        if club || self.is_site("MN_MINNEAPOLIS_BOAT_HOUSE") {
            self.sailcloth(self.w / 2, y);
        } else if masted || canoe {
            self.cross_gable(c, 1, y, 21);
            if canoe {
                self.porthole(c, y - 10);
            } else {
                self.trade_sign(c, y - 10);
            }
        } else if self.is_site("MN_MINNEAPOLIS_RIVER_NATURALIST") {
            self.shed_dormer(c, y);
            self.greenery(c - 15, y, 3);
            self.greenery(c + 14, y, 2);
        } else {
            if self.h > 48 {
                if cyan || cabin {
                    self.cross_gable(c, 1, y, 22);
                } else if self.is_site("MN_MINNEAPOLIS_ANGLER_HOME") {
                    self.shed_dormer(c, y - 2);
                }
            }
            self.depth = PORCH;
            self.rect(c - 12, y - 16, 25, 13, LINE);
            self.rect(c - 11, y - 15, 23, 10, p[1]);
            self.motif(
                c - 11,
                y - 15,
                SLOOP,
                [
                    LINE,
                    p[1],
                    if cyan { BERRY[2] } else { COPPER[2] },
                    if cyan { BERRY[4] } else { COPPER[4] },
                    SNOW,
                ],
            );
            self.courses(c - 13, y - 5, 27, &[LINE, BRASS, LINE]);
        }
        self.depth = EAVE;
    }

    fn porthole(&mut self, c: i32, y: i32) {
        for a in -7i32..=7 {
            for b in -7i32..=7 {
                let ink = match a * a + b * b {
                    0..=18 if a + b == -2 => {
                        if self.night {
                            LIGHT | LIT
                        } else {
                            ICE
                        }
                    }
                    0..=18 if self.night => GOLD | LIT,
                    0..=18 => COPPER[2],
                    19..=26 | 43..=52 => LINE,
                    27..=42 if a + b <= 0 => IVORY[3],
                    27..=42 => BRASS,
                    _ => continue,
                };
                self.dot(c + a, y + b, ink);
            }
        }
    }

    fn sailcloth(&mut self, x: i32, y: i32) {
        self.depth = PORCH;
        for dy in 0..21 {
            let left = x - 2 - dy * 6 / 5;
            self.rect(left, dy + 3, x - left - 1, 1, LINE);
            self.rect(
                left + 2,
                dy + 3,
                x - left - 4,
                1,
                if dy % 6 == 5 { IVORY[3] } else { LIGHT },
            );
            if dy > 5 {
                self.rect(x + 2, dy + 3, dy, 1, LINE);
                self.rect(
                    x + 3,
                    dy + 3,
                    dy - 3,
                    1,
                    if dy % 6 == 0 { ICE } else { SNOW },
                );
            }
        }
        self.rect(x - 1, 1, 3, y - 4, LINE);
        self.rect(x, 1, 1, y - 4, BRASS);
        self.courses(x + 1, 1, 9, &[LINE, BERRY[2], BERRY[3], LINE]);
        for row in 0..6 {
            self.rect(
                x - 29 + row,
                y - 7 + row,
                56 - row * 2,
                1,
                [LINE, IVORY[4], BERRY[3], BERRY[1], BERRY[1], LINE][row as usize],
            );
        }
        self.depth = EAVE;
    }
}

#[cfg(test)]
#[test]
fn native_duluth_boatbuilder_keel_crown_preserves_every_porthole_and_lower_lip(){
    use super::{CLEAR,Fixtures,Kind,facade_seed};
    let(w,h,y)=(128,64,30);
    for night in [false,true] {
        let draw=|snow|{
            let mut s=Sprite{depth:EAVE,w,h,door:40,kind:Kind::Harbor,double:false,seed:facade_seed("MN_DULUTH_X_BOATBUILDER"),snow,night,roof:SLATE,wall:CEDAR,pixels:vec![CLEAR;(w*h)as usize],fixtures:Fixtures::default()};
            s.harbor_roof(40,w-14,y);s.pixels
        };
        let clear=draw(false);let snow=draw(true);let mut powder=0;
        for x in 1..w-1 {
            let edge=x.min(w-1-x);let top=3+(21-edge).max(0).pow(2)/18;
            for row in top+1..(top+7).min(y-4) {
                assert_eq!(boatbuilder_keel_powder(x,top,y,row,false),None);
                if let Some(cap)=boatbuilder_keel_powder(x,top,y,row,true){let i=(row*w+x)as usize;if snow[i]&0xffffff==cap&&clear[i]!=snow[i]{powder+=1;}}
            }
        }assert!(powder>400,"actual inverted boatbuilder roof powder: {powder}");
        for x in (22..w-10).step_by(18){for a in -7i32..=7{for b in -7i32..=7{
            if a*a+b*b<=52 {let i=((y-10+b)*w+x+a)as usize;assert_eq!(clear[i],snow[i],"original porthole {x} {a},{b}");}
        }}}
        assert_eq!(&clear[((y-4)*w)as usize..],&snow[((y-4)*w)as usize..]);
    }
}
