//! Stone underpass and a recessed gate, fitted to the native track-support lot.
use super::Plot;
use super::{BRASS, EAVE, GOLD, ICE, LINE, LIT, SLATE, SNOW, Sprite, TRIM, WALL};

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
        // Thick cap stones and exposed weather ledges below the steel bridge.
        self.depth = EAVE;
        self.courses(0, 32, 64, &[stone[0], stone[3], stone[2], stone[0]]);
        self.courses(1, 39, 62, &[stone[3], stone[2], stone[1], stone[0]]);
        self.depth = TRIM;
        for x in [1, 54] {
            self.rect(x, 43, 9, 21, stone[0]);
            self.rect(x + 1, 43, 7, 19, stone[2]);
            self.rect(x + 1, 43, 2, 19, stone[3]);
            self.courses(x, 60, 9, &[stone[3], stone[1], stone[0]]);
        }
        // Door is exactly centered on the actual walking tile (25,3).
        let c = self.door;
        let bottom = 63;
        let spring = 52;
        for y in 43..=bottom {
            for x in c - 13..=c + 13 {
                let dx = x - c;
                let dy = (spring - y).max(0);
                let inner = dx * dx + dy * dy;
                if inner <= 100 {
                    self.dot(x, y, if y >= spring + 3 { 0x171f31 } else { 0x26384b });
                } else if inner <= 169 {
                    self.dot(x, y, if (x + y) % 5 == 0 { stone[2] } else { stone[4] });
                }
            }
        }
        // Arc imposts and a dark tunnel floor keep passage legible at 1x.
        self.rect(c - 13, spring, 4, 2, stone[3]);
        self.rect(c + 10, spring, 4, 2, stone[3]);
        self.rect(c - 8, bottom - 1, 16, 1, 0xc89e68);
        self.rect(c - 7, bottom, 14, 1, stone[0]);
        // Recessed service window on the original eastern bay; not a door.
        self.rect(43, 46, 10, 11, LINE);
        self.rect(44, 47, 8, 8, SLATE[1]);
        self.rect(45, 48, 6, 6, 0x6eacac);
        self.rect(47, 48, 1, 7, SLATE[0]);
        self.rect(45, 51, 6, 1, SLATE[0]);
        self.rect(43, 56, 10, 2, stone[3]);
        // A small brass directional plate and light flank the real entrance.
        self.rect(38, 59, 13, 4, LINE);
        self.rect(39, 60, 11, 2, BRASS);
        for x in [c - 15, c + 15] {
            self.rect(x - 1, 50, 3, 4, LINE);
            self.dot(x, 51, GOLD | LIT);
            self.dot(x, 52, BRASS | LIT);
        }
        if self.snow {
            self.depth = EAVE;
            for (x, y, w) in [
                (0, 33, 64),
                (1, 40, 62),
                (1, 60, 8),
                (54, 60, 9),
                (43, 56, 10),
            ] {
                self.rect(x, y, w, 1, ICE);
                self.rect(x, y - 1, w, 1, SNOW);
            }
            // Small powder accumulation at the exposed sill, not inside the tunnel.
            self.dot(c - 12, 62, SNOW);
            self.dot(c + 12, 62, SNOW);
        }
    }
}

#[cfg(test)]
#[test]
fn snow_caps_do_not_fill_the_real_doorway_or_paint_the_train() {
    use super::super::{CLEAR, Fixtures, Kind};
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
    assert_eq!(dry[55 * 64 + 24] & 0xffffff, 0x171f31);
    assert_eq!(cold[32 * 64 + 1] & 0xffffff, SNOW);
}
