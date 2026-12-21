//! Town-specific clinic and market roofs. Return the enamel sign's anchor
//! independently of the door so a tower can occupy either side of the lot.
use super::super::{
    BEAM, BERRY, BRASS, COPPER, GOLD, ICE, IVORY, LIGHT, LINE, LIT, SNOW, STONE, Sprite,
};

impl Sprite {
    pub(super) fn clinic_skyline(&mut self, roof: i32) -> (i32, i32) {
        let c = self.w / 2;
        if self.h == 48 {
            self.slope(4, roof);
            self.chimney(48);
            return (c, 11);
        }
        if self.is_site("MN_BEMIDJI_POKECENTER_1F") {
            self.alpine(roof);
            for x in [8, self.w - 9] {
                self.spruce(x, 35);
            }
        } else if self.is_site("MN_BRAINERD_POKECENTER_1F") {
            self.boathouse();
        } else if self.is_site("MN_DETROIT_LAKES_POKECENTER_1F") {
            self.pavilion_bays();
            return (c, 17);
        } else if self.is_site("MN_DULUTH_POKECENTER_1F") {
            self.breakwater();
            return (self.door, 22);
        } else if self.is_site("MN_DULUTH_X_FIELDCLINIC") {
            self.slope(11, roof);
            for x in [14, self.w - 15] {
                self.dormer(x, 21);
            }
            self.cross_gable(c, 0, roof, 23);
            self.signal_flag(24);
        } else if self.is_site("MN_ELY_POKECENTER_1F") {
            self.twin_gables();
        } else if self.is_site("MN_GRAND_RAPIDS_POKECENTER_1F") {
            self.gambrel();
        } else if self.is_site("MN_INTERNATIONAL_FALLS_POKECENTER_1F") {
            self.sawtooth();
        } else if self.is_site("MN_MANKATO_POKECENTER_1F") {
            self.terraces(roof);
            for x in [8, self.w - 9] {
                self.pilaster(x, 14, 35);
            }
        } else if self.is_site("MN_MINNEAPOLIS_MILL_POKECENTER_1F") {
            self.sawtooth();
            return (c, 18);
        } else if self.is_site("MN_MINNEAPOLIS_POKECENTER_1F") {
            self.deco();
            return (c, 18);
        } else if self.is_site("MN_MOORHEAD_POKECENTER_1F") {
            self.grain_exchange();
            return (20, 19);
        } else if self.is_site("MN_SPLIT_ROCK_POKECENTER_1F") {
            self.beacon_house();
        } else if self.is_site("MN_ST_CLOUD_POKECENTER_1F") {
            self.swept_wings();
            return (c, 16);
        } else if self.is_site("MN_ST_PAUL_POKECENTER_1F") {
            self.classical();
            return (c, 19);
        } else if self.is_site("MN_SPX_EAST_AID_CLINIC") {
            self.victorian();
            return (22, 21);
        } else if self.is_site("MN_WINONA_POKECENTER_1F") {
            self.parapet();
            return (c, 17);
        } else {
            // Rochester's pulse trace also identifies a new clinic.
            self.clinic_dome(roof);
        }
        (c, 22)
    }

    pub(super) fn market_skyline(&mut self) -> (i32, i32) {
        let c = self.w / 2;
        if self.is_site("MN_BEMIDJI_MART") {
            self.gambrel();
        } else if self.is_site("MN_BRAINERD_MART") {
            self.pavilion_bays();
        } else if self.is_site("MN_DETROIT_LAKES_MART") {
            self.boathouse();
        } else if self.is_site("MN_DULUTH_MART") {
            self.beacon_house();
            return (c, 22);
        } else if self.is_site("MN_ELY_MART") {
            self.alpine(31);
        } else if self.is_site("MN_GRAND_RAPIDS_MART") {
            self.twin_gables();
            return (c, 21);
        } else if self.is_site("MN_INTERNATIONAL_FALLS_MART") {
            self.barrel(31);
            for x in [9, self.w - 10] {
                self.spruce(x, 32);
            }
        } else if self.is_site("MN_MANKATO_MART") {
            self.parapet();
        } else if self.is_site("MN_MINNEAPOLIS_DEPARTMENT_STORE_1F") {
            self.deco();
            for x in [22, self.w - 23] {
                self.clock_bay(x);
            }
        } else if self.is_site("MN_MINNEAPOLIS_SOUTH_MARKET") {
            self.trading_hall();
            for x in [21, self.w - 22] {
                self.cross_gable(x, 1, 28, 18);
            }
        } else if self.is_site("MN_MINNEAPOLIS_MART") {
            self.sawtooth();
        } else if self.is_site("MN_MOORHEAD_MART") {
            self.terraces(31);
        } else if self.is_site("MN_ROCHESTER_MART") {
            self.swept_wings();
        } else if self.is_site("MN_ST_CLOUD_MART") {
            self.grain_exchange();
            return (20, 18);
        } else if self.is_site("MN_ST_PAUL_MART") {
            self.victorian();
            return (21, 19);
        } else if self.is_site("MN_WINONA_MART") {
            self.slope(8, 31);
            self.clock_bay(14);
            return (43, 18);
        } else {
            self.trading_hall();
        }
        (c, 16)
    }

    // A cap above plank siding with one narrow skylight on each return.
    fn gambrel(&mut self) {
        let w = self.w;
        let p = self.roof;
        self.chimney(14);
        for v in 0..29 {
            let inset = if v < 9 {
                9 + (9 - v) * 2
            } else {
                2 + (29 - v) / 3
            };
            let y = 3 + v;
            self.rect(inset, y, w - 2 * inset, 1, LINE);
            if v == 0 {
                continue;
            }
            for x in inset + 1..w - inset - 1 {
                let d = x.min(w - 1 - x) - inset;
                let shade = match d {
                    1..=2 if self.snow => SNOW,
                    1..=2 if x < w / 2 => p[4],
                    1..=2 => p[2],
                    3..=4 => p[1],
                    5 => LINE,
                    6 => LIGHT,
                    _ if x % 5 == 0 => p[1],
                    _ if x < w / 2 => p[3],
                    _ => p[2],
                };
                self.dot(x, y, shade);
            }
        }
        self.courses(w / 2 - 5, 2, 10, &[LINE, LIGHT, p[3], p[1]]);
        self.courses(1, 30, w - 2, &[LINE, LIGHT, p[2], p[0], LINE]);
        for x in [14, w - 15] {
            self.window(x - 3, 20, 7, 10, false);
        }
    }

    fn twin_gables(&mut self) {
        self.slope(13, 32);
        for x in [16, self.w - 17] {
            self.cross_gable(x, 1, 29, 15);
            self.lantern(x, 13);
        }
    }

    fn victorian(&mut self) {
        self.slope(9, 31);
        self.cross_gable(21, 2, 31, 19);
        self.turret(self.w - 14, 31);
    }

    fn signal_flag(&mut self, x: i32) {
        self.rect(x, 0, 2, 17, LINE);
        self.rect(x, 1, 1, 15, BRASS);
        for i in 0..12 {
            let y = 1 + i / 4;
            self.rect(x + i + 2, y, 1, 8 - i / 2, LINE);
            self.rect(x + i + 2, y + 1, 1, 6 - i / 2, BERRY[2]);
            self.dot(x + i + 2, y + 1, BERRY[4]);
        }
    }

    fn breakwater(&mut self) {
        self.slope(10, 32);
        self.signal_flag(12);
        self.clock_bay(self.w - 13);
        for x in [5, self.w - 6] {
            self.lantern(x, 27);
        }
    }

    fn clock_bay(&mut self, x: i32) {
        let p = self.roof;
        self.rect(x - 10, 8, 21, 24, LINE);
        self.rect(x - 9, 9, 19, 21, p[1]);
        for dx in -10i32..=10 {
            let y = 1 + dx.abs() * 2 / 3;
            self.rect(x + dx, y, 1, 12 - y, p[2]);
            self.courses(x + dx, y, 1, &[LINE, p[4], p[2], LINE, LIGHT]);
        }
        for dx in [-8, 7] {
            self.rect(x + dx, 13, 2, 17, p[3]);
        }
        for i in -7i32..=7 {
            let r = (53 - i * i).isqrt();
            self.rect(x - r, 17 + i, 2 * r + 1, 1, LINE);
            self.rect(x - r + 1, 17 + i, 2 * r - 1, 1, LIGHT | LIT);
        }
        self.rect(x, 13, 1, 5, LINE);
        self.rect(x, 17, 4, 1, LINE);
        for (u, v) in [(0, 5), (5, 0), (0, -5), (-5, 0)] {
            self.dot(x + u, 17 + v, BEAM);
        }
        self.courses(x - 11, 27, 23, &[LINE, p[4], p[2], p[0], LINE]);
    }

    fn boathouse(&mut self) {
        self.barrel(31);
        let ring = [
            "  ooooo  ",
            " o#+++#o ",
            "o##ooo##o",
            "o+o   o+o",
            "o+o   o+o",
            "o+o   o+o",
            "o##ooo##o",
            " o#+++#o ",
            "  ooooo  ",
        ];
        for x in [11, self.w - 12] {
            self.rect(x - 1, 14, 3, 17, LINE);
            self.rect(x, 14, 1, 17, BRASS);
            self.motif(x - 4, 17, &ring, [LINE, BEAM, BRASS, BERRY[2], SNOW]);
        }
        self.signal_flag(self.w - 18);
    }

    fn beacon_house(&mut self) {
        self.slope(12, 32);
        let c = self.w / 2;
        let p = self.roof;
        self.rect(c - 8, 4, 17, 16, LINE);
        self.rect(c - 7, 5, 15, 10, IVORY[3]);
        for x in [c - 6, c - 1, c + 4] {
            self.rect(x - 1, 4, 5, 8, LINE);
            self.rect(x, 5, 3, 6, GOLD | LIT);
            self.rect(x, 6, 2, 4, LIGHT | LIT);
        }
        for dx in -9i32..=9 {
            self.courses(c + dx, dx.abs() / 3, 1, &[LINE, p[3], p[1], LINE]);
        }
        self.courses(c - 10, 12, 21, &[LINE, LIGHT, BRASS, BEAM]);
        self.courses(5, 20, self.w - 10, &[p[0], SNOW, ICE, SNOW, p[1]]);
        if self.snow {
            self.drift(3, 29, self.w - 6);
        }
    }

    // The grain exchange has a timber headhouse and two metal bins.
    fn grain_exchange(&mut self) {
        let p = self.roof;
        self.rect(2, 15, self.w - 4, 17, p[0]);
        for x in [41, 54] {
            for d in -7i32..=7 {
                let y = 9 + d.abs() / 2;
                let shade = match d {
                    -7 | 7 => LINE,
                    -6..=-4 => STONE[4],
                    -3..=1 => STONE[3],
                    2..=4 => STONE[2],
                    _ => STONE[1],
                };
                self.rect(x + d, y, 1, 32 - y, shade);
                self.courses(x + d, y, 1, &[LINE, p[4], p[2], p[1], LINE]);
            }
            for y in [20, 27] {
                self.courses(x - 6, y, 13, &[STONE[1], STONE[4]]);
            }
        }
        self.rect(5, 2, 30, 31, LINE);
        self.rect(6, 3, 28, 29, p[2]);
        for x in (7..33).step_by(5) {
            self.rect(x, 6, 1, 26, p[1]);
        }
        self.courses(3, 1, 34, &[LINE, p[4], p[3], p[1], LINE]);
        self.courses(1, 31, self.w - 2, &[LINE, LIGHT, p[2], LINE]);
    }

    // Three intersecting barrel vaults, each with radial glazing.
    fn pavilion_bays(&mut self) {
        let p = self.roof;
        for (c, r) in [(12, 11i32), (self.w - 13, 11), (self.w / 2, 16)] {
            for d in -r..=r {
                let y = 18 - (r * r - d * d).isqrt();
                let x = c + d;
                self.rect(x, y, 1, 33 - y, LINE);
                if d.abs() == r {
                    continue;
                }
                self.rect(x, y + 1, 1, 31 - y, p[2]);
                self.courses(x, y, 1, &[LINE, p[4], p[3], p[1], LINE]);
                let glass = if self.night { GOLD | LIT } else { COPPER[3] };
                let tint = if d % 5 == 0 { p[0] } else { glass };
                self.rect(x, y + 5, 1, 20 - y, tint);
                if d % 5 == 1 {
                    self.dot(x, y + 7, ICE);
                }
            }
        }
        self.courses(1, 27, self.w - 2, &[LINE, LIGHT, BRASS, p[1], p[0], LINE]);
    }

    fn classical(&mut self) {
        let p = self.roof;
        for x in 1..self.w - 1 {
            let y = 1 + (x - self.w / 2).abs() / 3;
            self.rect(x, y, 1, 32 - y, p[2]);
            if x % 5 == 0 {
                self.rect(x, y, 1, 32 - y, p[1]);
            }
            self.courses(x, y, 1, &[LINE, LIGHT, IVORY[3], p[1], LINE, p[4]]);
        }
        for x in [8, self.w - 9] {
            self.pilaster(x, 18, 36);
        }
        self.courses(1, 29, self.w - 2, &[LINE, LIGHT, BRASS, BEAM]);
    }

    // Vertical ribs step out of the glass in front of the skyline.
    fn deco(&mut self) {
        let c = self.w / 2;
        let p = self.roof;
        for x in 2..self.w - 2 {
            let d = (x - c).abs();
            let y = 1 + 4 * (d / 7).min(3);
            let glass = if self.night { GOLD | LIT } else { COPPER[2] };
            let color = match d % 7 {
                0 => LINE,
                1 => p[4],
                2 => p[2],
                3 => p[1],
                4 => p[0],
                _ => glass,
            };
            self.rect(x, y, 1, 32 - y, color);
            self.courses(x, y, 1, &[LINE, LIGHT, BRASS, p[1], p[2], p[2], p[0]]);
        }
        self.courses(1, 30, self.w - 2, &[LINE, LIGHT, BRASS, p[0], LINE]);
    }

    fn parapet(&mut self) {
        let p = self.roof;
        let c = self.w / 2;
        for x in 2..self.w - 2 {
            let d = (x - c).abs().min(15);
            let y = 2 + (d * d / 17).min(11);
            self.rect(x, y, 1, 32 - y, p[2]);
            self.courses(x, y, 1, &[LINE, LIGHT, IVORY[3], BEAM, p[1], p[3]]);
        }
        for x in [7, self.w - 8] {
            self.rect(x - 3, 8, 7, 24, LINE);
            self.rect(x - 2, 10, 5, 21, p[1]);
            self.rect(x - 2, 10, 2, 21, p[3]);
            self.courses(x - 4, 8, 9, &[LINE, LIGHT, BRASS, BEAM]);
            self.lantern(x, 14);
        }
        self.courses(1, 28, self.w - 2, &[LINE, LIGHT, IVORY[3], BEAM, LINE]);
    }

    fn sawtooth(&mut self) {
        let p = self.roof;
        for x in 2..self.w - 2 {
            let d = (x - 2) % 20;
            let y = 2 + d * 3 / 4;
            self.rect(x, y, 1, 32 - y, p[2]);
            self.courses(x, y, 1, &[LINE, p[4], p[3], p[1], LINE]);
            if d < 9 {
                let glass = if self.night { GOLD | LIT } else { ICE };
                self.rect(x, y + 5, 1, 21 - y, if d % 4 == 0 { LINE } else { glass });
            }
            if self.snow {
                self.courses(x, y + 1, 1, &[SNOW, SNOW, ICE]);
            }
        }
        self.courses(1, 27, self.w - 2, &[LINE, p[4], p[3], p[1], LINE]);
        if self.snow {
            self.drift(2, 27, self.w - 4);
        }
    }

    fn swept_wings(&mut self) {
        let p = self.roof;
        for x in 1..self.w - 1 {
            let d = x.min(self.w - 1 - x);
            let y = 2 + (d / 2).min(10);
            self.rect(x, y, 1, 32 - y, p[2]);
            self.courses(x, y, 1, &[LINE, p[4], p[3], p[1], LINE]);
            for offset in [7, 12] {
                self.courses(x, y + offset, 1, &[p[0], LIGHT, BRASS, p[1]]);
            }
        }
        self.courses(1, 28, self.w - 2, &[LINE, p[4], p[3], p[1], LINE]);
    }
}
