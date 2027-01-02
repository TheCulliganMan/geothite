//! Winona's limestone pinnacle, the brush above it and the wooded talus
//! below it. The street supplies the real lawn between the branches.

use super::super::{EAVE, ICE, PORCH, Ramp, SNOW, Sprite, TRIM, WALL, gardens};

const LIMESTONE: Ramp = [0x503946, 0x98604b, 0xca885c, 0xeab678, 0xffe6a4];

const FERN: &[&str] = &[
    "     +#     ",
    " +#  #=   +#",
    "  #=  =  ## ",
    "   == . =.  ",
    "+#= .=.=  #+",
    "  #=....==# ",
    "    ..o..   ",
];

// The two faces meet at a deep, stepped joint. Short bands on the sunlit
// west side end at the joint instead of continuing through the shadow.
const PINNACLE: &[&str] = &[
    "       ooooooo",
    "    ooo++++++#ooo",
    "   o+++#++##==#++oo",
    "   o#######=..===#o",
    "  o#==###=.=..==..o",
    "  o###=##=.o..==..o",
    "  o++####==o.==..o",
    "  o#=##==..o.==..o",
    "   o=====..o..=..o",
    "   o#++++#=o.###=oo",
    "   o##==###=.==.==o",
    "  o##=####==.==.=.o",
    "  o#==##=##=..=...o",
    "  o#=####==.o.==.o",
    "  o#=##=#==.o..=.o",
    "  o===#====.o....o",
    "   o##==....o.==.o",
    "   o+++##===o.==.o",
    "   o##+####=o.==..o",
    "   o####====.===..o",
    "  o###=####=.==...o",
    "  o#====##=..=.=.oo",
    "  o=###=##=..=.=.=o",
    "  o##=#===..o..=.=o",
    " o###=##==..o....=o",
    " o##==#==...o==....o",
    " o#=##==.==..===...o",
    " o#====.===...==..==o",
    "o===#=..==...=.=....o",
    "o==#==.===.o...==...o",
    "o===...==..o..==...oo",
    "o===...=...o.......o",
];

const CEDAR: &[&str] = &[
    "       o",
    "      o#o",
    "      o#=o",
    "     o+#.o",
    "     o#==o",
    "    o#=..=o",
    "   o#==#=.o",
    "    oo#=..oo",
    "    o+#==o",
    "   o##=#.=o",
    "   o#===..o",
    "  o=#.=#=.=o",
    " o===#==...oo",
    "  oo#=#=.=oo",
    "   o+#===.o",
    "  o##==#=.oo",
    "  o#=#===..=o",
    " o==#=.=.=..o",
    "o#===.==..=..o",
    " oo=...=....oo",
    "   oooo.oooo",
    "      o.o",
    "      o.o",
    "     oo.oo",
];

impl Sprite {
    pub(super) fn bluff(&mut self) {
        let leaves = if self.snow {
            [0x305364, 0x457980, 0x76a7ac, 0xb9dce7, SNOW]
        } else {
            [0x164b3c, 0x1e6240, 0x398d50, 0x73bb57, 0xa5d966]
        };
        // The upper-right corner used to carry two isolated conifers.
        // Taper a single thicket into the meadow beside the flower bed.
        self.depth = WALL;
        for (x, y) in [(40, 0), (32, 3), (37, 8), (32, 15), (33, 24), (44, 25)] {
            self.motif(x, y, gardens::CROWN, leaves);
        }
        for (x, y) in [(49, 5), (42, 13), (38, 18), (47, 22), (36, 28), (51, 32)] {
            self.motif(x, y, FERN, leaves);
        }
        for (x, y) in [(55, 1), (57, 14), (50, 18), (59, 22), (45, 21)] {
            self.dot(x, y, leaves[3]);
            self.dot(x + 1, y + 1, leaves[2]);
            self.dot(x + 2, y, leaves[3]);
        }
        // The rock and its trees start two walking squares below the brush.
        let rise = 32;
        for (x, y) in [
            (6, 0), (18, 2), (31, 0), (44, 1), (54, 4), (11, 6), (24, 7),
            (39, 8), (50, 9), (5, 15), (17, 14), (45, 17), (55, 18),
            (11, 23), (22, 26), (37, 23), (47, 27), (7, 32), (17, 35),
            (44, 35), (51, 39), (11, 44), (7, 54), (10, 64),
        ] {
            self.motif(x - 7, rise + y, gardens::CROWN, leaves);
        }
        self.depth = TRIM;
        self.motif(5, rise + 9, CEDAR, leaves);
        self.motif(41, rise + 15, CEDAR, leaves);
        self.motif(20, rise + 8, PINNACLE, LIMESTONE);
        if self.snow {
            self.courses(27, rise + 8, 7, &[SNOW, ICE]);
            self.rect(24, rise + 9, 5, 2, SNOW);
            self.rect(33, rise + 10, 4, 1, SNOW);
        }

        // Offset bedding planes and staggered joints give the rock a
        // broken silhouette. Each bench shields the one beneath it.
        self.depth = EAVE;
        for (left, right, top, height, dip) in [
            (18_i32, 43, 35, 11, 7), (16, 46, 43, 14, 9), (13, 50, 54, 12, 8),
            (8, 48, 62, 17, 11), (18, 55, 74, 13, 8), (10, 47, 84, 11, 13),
            (20, 56, 92, 13, 10),
        ] {
            for x in left..right {
                let u = x - left;
                let edge = u.min(right - 1 - x);
                let joint = (x + top * 3).rem_euclid(13);
                let brow = top + u / dip + (joint < 3) as i32 + (2 - edge).max(0);
                let foot = top + height + u / dip - (3 - edge).max(0);
                for y in brow..=foot {
                    let d = y - brow;
                    let crack = joint == i32::from(y > brow + height / 2);
                    let ink = match d {
                        0 if self.snow => SNOW,
                        0 if edge < 2 || joint < 3 => LIMESTONE[1],
                        0 => LIMESTONE[3],
                        1 if self.snow => ICE,
                        1 => LIMESTONE[4],
                        _ if edge == 0 || y == foot => LIMESTONE[0],
                        _ if crack || y >= foot - 2 || x >= right - 6 => LIMESTONE[1],
                        _ if d == 2 || (u < 10 && joint > d / 2) => LIMESTONE[3],
                        _ => LIMESTONE[2],
                    };
                    self.dot(x, rise + y, ink);
                }
            }
        }
        self.depth = PORCH;
        for (x, y) in [(16, 40), (43, 57), (24, 68), (52, 78), (19, 87), (34, 98)] {
            self.greenery(x, rise + y, 1);
        }
        for (x, y) in [(2, 36), (41, 47), (9, 58), (1, 72), (46, 84), (23, 89)] {
            self.motif(x, rise + y, CEDAR, leaves);
        }
        for (x, y) in [
            (2, 65), (9, 77), (0, 86), (16, 86), (9, 93), (34, 95),
            (1, 101), (19, 99), (30, 105), (42, 104), (13, 110), (36, 112),
        ] {
            self.motif(x, rise + y, gardens::CROWN, leaves);
        }
        for (x, y) in [(4, 99), (21, 102), (47, 96)] {
            self.motif(x, rise + y, CEDAR, leaves);
        }
    }
}
