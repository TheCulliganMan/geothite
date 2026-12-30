//! Stone underpass and a recessed gate, fitted to the native track-support lot.
use super::Plot;
use super::{
    BRASS, COPPER, EAVE, GOLD, ICE, LIGHT, LINE, LIT, SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

pub(super) fn applies(plot: Plot, street: Option<&super::super::Street<'_>>) -> bool {
    (plot.x, plot.y, plot.width, plot.height, plot.door) == (48, 0, 8, 8, 24)
        && street.is_some_and(|s| {
            let m = s.map;
            let w = usize::from(m.attributes.width);
            m.map_name == "MnDetroitLakes"
                && m.attributes.tileset_name == "mn_detroit_lakes_glacier_rail"
                && m.events
                    .warps
                    .iter()
                    .any(|w| w.x == 25 && w.y == 3 && w.target_map == "MN_R19_DETROIT_GATE")
                && m.blocks.get(12..14).is_some_and(|b| b == [0x93, 0x94])
                && m.blocks
                    .get(w + 12..w + 14)
                    .is_some_and(|b| b == [0x95, 0x96])
        })
}
impl Sprite {
    // North-up. Two live carpet squares sit on a sunlit flagstone landing.
    // The steps narrow and fall away from the player towards the viaduct.
    pub(super) fn prairie_entrance(&mut self) {
        self.depth = 0;
        self.rect(0, 0, 64, 48, LINE);
        self.rect(15, 0, 34, 13, 0xe1bd86);
        for y in [0, 4, 8] {
            self.courses(16, y, 32, &[0xffefba, 0xf3db9e, 0xf3db9e, 0xd7ad77]);
            for x in (18 + (y / 4 % 2) * 6..48).step_by(12) {
                self.rect(x, y, 1, 3, 0xd7ad77);
                self.dot(x + 1, y + 1, 0xffefba);
            }
        }
        // Charcoal arrows set into the flags, with a dark edge on the
        // riser. Keep the walking surface continuous between the two.
        for x in [20, 36] {
            self.motif(
                x, 2,
                &[
                    "oo    oo",
                    "o==oo==o",
                    "+o====o+",
                    " +o==o+ ",
                    "  +oo+  ",
                    "   ++   ",
                ],
                [0x422d33, 0xb95627, 0xcf5531, GOLD, LIGHT],
            );
        }
        for (step, [edge, face, riser, shadow]) in [
            [0xffefbd, 0xe5c89d, 0xba9274, 0x866452],
            [0xffe2ac, 0xd6ad80, 0xae8064, 0x72514c],
            [0xf4cf98, 0xcda27a, 0x9c735f, 0x654854],
            [0xe4b283, 0xbb8a6d, 0x8e6153, 0x58404c],
            [0xc8906e, 0xa37563, 0x745258, 0x493849],
            [0xaa7d6e, 0x886363, 0x604654, 0x392d40],
            [0x8a6a65, 0x70535a, 0x523c4f, 0x302538],
            [0x664956, 0x533949, 0x3c2c40, 0x231f30],
        ].into_iter().enumerate() {
            let i = step as i32;
            let y = 11 + 4 * i;
            let left = 15 + i / 2;
            let width = 64 - left * 2;
            self.courses(left, y, width, &[edge, face, riser, shadow]);
            self.rect(left, y, 2, 3, shadow);
            self.rect(62 - left, y, 2, 3, shadow);
            for x in (left + 5 + i % 2 * 6..60 - left).step_by(12) {
                self.rect(x, y, 1, 2, riser);
            }
        }
        self.rect(18, 43, 28, 5, 0x17192c);
        self.depth = WALL;
        for side in [false, true] {
            let outside = if side { 49 } else { 0 };
            let post = if side { 56 } else { 7 };
            // Buff cut stone wing walls with inset blue spandrels.
            for row in 0..10 {
                let y = row * 5;
                self.courses(outside, y, 15, &[STONE[4], STONE[3], STONE[3], STONE[2], STONE[1]]);
                self.rect(outside + 4 + row % 2 * 6, y, 1, 4, STONE[2]);
            }
            self.rect(outside + 2, 13, 11, 32, LINE);
            self.rect(outside + 3, 14, 9, 30, COPPER[1]);
            self.rect(outside + 4, 15, 7, 28, 0x172f49);
            self.courses(outside, 31, 15, &[LINE, GOLD, BRASS, LINE]);
            for x in [post - 2, post + 2] {
                self.rect(x, 17, 1, 11, BRASS);
                self.rect(x, 18, 1, 5, GOLD);
            }
            self.motif(
                post - 4, 18,
                &["    +    ", "   #+#   ", "  #+++#  ", "##+++++##",
                  "  #+++#  ", "   #+#   ", "    +    "],
                [LINE, COPPER[1], BRASS, GOLD, LIGHT],
            );
            self.rect(outside, 0, 15, 14, LINE);
            self.rect(outside + 1, 1, 13, 11, SLATE[1]);
            self.rect(outside + 2, 1, 11, 10, 0x12324a);
            self.lantern(post, 1);
            self.courses(outside, 12, 15, &[STONE[4], STONE[2], LINE]);
            self.greenery(post, 47, 2);

            // The brass handrails follow the treads down and disappear
            // into the dark. No fascia closes off either walking lane.
            for y in 0..48 {
                let offset = 14 + (y + 1) / 9;
                let x = if side { 63 - offset } else { offset };
                self.rect(x - 1, y, 3, 1, SLATE[0]);
                self.dot(x, y, if y < 13 { GOLD } else if y < 37 { BRASS } else { 0x905345 });
                if y % 9 == 1 {
                    self.rect(x - 1, y, 3, 2, BRASS);
                    self.dot(x, y, LIGHT);
                }
            }
            for y in [29, 39] {
                let x = if side { 47 - y / 9 } else { 16 + y / 9 };
                self.rect(x, y, 1, 2, GOLD | LIT);
            }
            if self.snow {
                self.courses(outside, 0, 15, &[SNOW, ICE]);
                self.courses(outside, 12, 15, &[SNOW, ICE]);
                self.courses(outside, 32, 15, &[SNOW, ICE]);
            }
        }
    }

    pub(super) fn detroit_underpass(&mut self) {
        let stone = [0x303b4a, 0x435465, 0x617584, 0x91a3a7, 0xc8d3cb];
        // Continuous masonry in the track's transparent gaps instead of an
        // accidental visible house roof. The rail compositor still owns all
        // running rails, sleepers, girder and train silhouettes above it.
        self.depth = WALL;
        self.rect(0, 0, 64, 64, stone[1]);
        for y in (0..64).step_by(8) {
            self.rect(0, y, 64, 1, stone[0]);
            for x in ((if y % 16 == 0 { 0 } else { 8 })..64).step_by(16) {
                self.rect(x, y, 1, 8, stone[0]);
                self.rect(x + 1, y + 1, 13, 1, stone[2]);
            }
        }
        // A staffed station entrance. Raked limestone piers take the load
        // of the bridge, and the clerestory lights match the glass doors
        // across the concourse. The doors line up with the single warp.
        self.depth = WALL;
        self.rect(0, 32, 64, 32, 0x352734);
        for y in (34..63).step_by(4) {
            self.courses(0, y, 64, &[0xc36640, 0xa34537, 0x944037, 0x69313a]);
            for x in (3 + y % 8..64).step_by(9) {
                self.rect(x, y, 1, 3, 0x783439);
            }
        }
        self.depth = TRIM;
        for x in [0, 38, 58] {
            self.rect(x, 36, 6, 28, LINE);
            for y in (39..60).step_by(4) {
                self.courses(x + 1, y, 4, &[STONE[4], STONE[3], STONE[3], STONE[2]]);
            }
            self.courses(x, 59, 6, &[STONE[4], STONE[2], STONE[1], STONE[1], LINE]);
        }
        // Enamel nameplate bolted to the face of the viaduct. The track
        // renderer retains both rails and all of the sleepers above it.
        self.depth = EAVE;
        self.rect(0, 24, 64, 13, LINE);
        self.courses(0, 24, 64, &[0x102537, 0x47868b, 0x24485b]);
        for x in [1, 58] {
            self.rect(x, 26, 5, 9, COPPER[1]);
            self.rect(x + 1, 26, 1, 8, COPPER[2]);
            self.dot(x + 2, 27, GOLD);
            self.dot(x + 2, 33, GOLD);
        }
        self.rect(6, 24, 52, 13, LINE);
        self.rect(7, 25, 50, 11, BRASS);
        self.rect(8, 26, 48, 9, 0x16263c);
        self.courses(8, 25, 48, &[GOLD]);
        self.gate_letters(12, 27, "GLACIER", LIGHT | LIT);
        for x in [9, 54] {
            self.dot(x, 30, GOLD);
            self.dot(x + 1, 30, LIGHT);
        }
        self.courses(0, 37, 64, &[COPPER[1], COPPER[3], GOLD, 0x94462b, LINE]);
        for x in [1, 8, 37, 44, 55, 61] {
            self.rect(x, 37, 2, 2, BRASS);
            self.dot(x, 37, LIGHT);
        }
        let c = self.door;
        self.depth = TRIM;
        self.rect(c - 11, 46, 23, 18, LINE);
        for x in [c - 12, c + 10] {
            for y in (46..62).step_by(4) {
                self.courses(x, y, 3, &[STONE[4], STONE[3], STONE[2], STONE[1]]);
            }
        }
        self.motif(
            c - 13, 36,
            &[
                "       ooooooooooooo       ",
                "    ooo++####o####++ooo    ",
                "  o++oo..##..o..##..oo++o  ",
                " o+#o.+..+++.o.+++..+.o#+o ",
                " o+#o.++..++.o.++..++.o#+o ",
                "o+#o..+++.++.o.++.+++..o#+o",
                "o+#o...+++.+.o.+.+++...o#+o",
                "o+#o.#..++...o...++..#.o#+o",
                "o+#o...##..ooooo..##...o#+o",
                "o=#ooooooooooooooooooooo#=o",
                "o++#####################++o",
            ],
            [LINE, COPPER[1], STONE[2], 0xf8b961, LIGHT | LIT],
        );
        // Paired leaves with brass pulls, warm glazing and raised panels.
        for x in [c - 8, c + 1] {
            self.rect(x, 48, 8, 14, COPPER[1]);
            self.rect(x, 48, 7, 13, COPPER[2]);
            self.rect(x, 48, 7, 8, LINE);
            self.rect(x + 1, 49, 5, 6, LIGHT | LIT);
            self.rect(x + 1, 53, 5, 2, GOLD | LIT);
            self.rect(x + 3, 49, 1, 6, BRASS);
            self.rect(x + 1, 51, 5, 1, BRASS);
            self.rect(x + 1, 57, 5, 4, COPPER[1]);
            self.rect(x + 1, 57, 5, 1, COPPER[3]);
        }
        for x in [c - 2, c + 1] {
            self.rect(x, 55, 1, 4, GOLD);
            self.dot(x, 55, LIGHT);
        }
        self.courses(c - 9, 62, 19, &[STONE[4], STONE[1]]);
        for x in [8, 40] {
            self.lantern(x, 43);
        }
        // Enamel route shield in the old service bay. It faces the player
        // coming from town and has no sill or handle to suggest a second warp.
        self.rect(44, 43, 14, 12, LINE);
        self.rect(45, 44, 12, 11, 0xb43336);
        for (y, half) in [(55, 6), (56, 5), (57, 3), (58, 1)] {
            self.rect(51 - half, y, half * 2, 1, LINE);
            self.rect(52 - half, y, half * 2 - 2, 1, 0xb43336);
        }
        self.courses(45, 44, 12, &[LIGHT, GOLD]);
        self.motif(46, 47, &[
            "  +   +++ ",
            " ++  +   +",
            "  +  +   +",
            "  +   ++++",
            "  +      +",
            "  +     + ",
            " +++  ++  ",
        ], [LINE, LINE, BRASS, GOLD, LIGHT | LIT]);
        self.courses(44, 60, 14, &[STONE[4], STONE[2], STONE[1], LINE]);
        if self.snow {
            for (x, y, width) in [(0, 32, 6), (58, 32, 6), (0, 37, 13), (36, 37, 28), (44, 60, 14)] {
                self.courses(x, y, width, &[SNOW, ICE]);
            }
            for x in [0, 38, 58] {
                self.courses(x, 59, 6, &[SNOW, ICE]);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn snow_caps_do_not_fill_the_real_doorway_or_paint_the_train() {
    use super::{CLEAR, Fixtures, Kind, LIGHT, LINE};
    let make = |snow| {
        let mut s = Sprite {
            depth: 0,
            w: 64,
            h: 64,
            door: 24,
            kind: Kind::Lodge,
            double: false,
            seed: 0,
            snow,
            night: false,
            roof: SLATE,
            wall: SLATE,
            pixels: vec![CLEAR; 4096],
            fixtures: Fixtures::default(),
        };
        s.detroit_underpass();
        s.pixels
    };
    let dry = make(false);
    let cold = make(true);
    assert_ne!(dry, cold);
    for (x, y) in [(24, 55), (24, 60), (24, 62), (10, 20), (55, 20)] {
        assert_eq!(dry[y * 64 + x], cold[y * 64 + x]);
    }
    assert_eq!(dry[55 * 64 + 24] & 0xffffff, LINE);
    assert_eq!(dry[50 * 64 + 21] & 0xffffff, LIGHT);
    assert_eq!(cold[32 * 64 + 1] & 0xffffff, SNOW);
}
