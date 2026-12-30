//! The six North Shore rivers use the same waterfall drawing. Shape the
//! moving sheets in continuous source pixels across its individual tiles.

use super::{Falls, Pen, variation};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    Baptism,
    Gorge,
    TemperanceUpper,
    TemperanceLower,
    Knife,
    StoneyUpper,
    StoneyLower,
    Lester,
}

pub(super) struct Chute {
    left: i32,
    top: i32,
    height: i32,
    reach: Reach,
}

impl Chute {
    pub(super) fn at(map: &str, x: i32, y: i32) -> Option<Self> {
        // Local walking squares, two across. Restart the crest after each
        // ordinary-water pool, including the eastward step at Stoney Point.
        let drops: &[(i32, i32, i32, Reach)] = match map {
            "MnR11C00R00" => &[(18, 20, 6, Reach::Baptism)],
            "MnR11C00R01" => &[(20, 18, 6, Reach::Gorge)],
            "MnR11C00R02" => &[
                (18, 4, 2, Reach::TemperanceUpper),
                (18, 8, 2, Reach::TemperanceLower),
                (24, 22, 2, Reach::Knife),
            ],
            "MnR11C00R03" => &[
                (20, 4, 4, Reach::StoneyUpper),
                (22, 10, 2, Reach::StoneyLower),
                (28, 32, 6, Reach::Lester),
            ],
            _ => return None,
        };
        let &(left, top, height, reach) = drops.iter().find(|&&(a, b, h, _)| {
            (a..a + 2).contains(&x) && (b..b + h).contains(&y)
        })?;
        Some(Self { left: left * 16, top: top * 16, height: height * 16, reach })
    }

    // Width of exposed rock on each bank at quarter points down the face.
    // The gorge pinches to the right, the two tiers at Temperance alternate
    // banks, and the Lester fans out across the full width of the toe.
    fn banks(&self, v: i32) -> [i32; 2] {
        let cuts = match self.reach {
            Reach::Baptism => [[1, 1], [1, 1], [1, 1], [0, 0], [0, 0]],
            Reach::Gorge => [[4, 2], [10, 3], [7, 6], [5, 4], [2, 1]],
            Reach::TemperanceUpper => [[2, 6], [3, 7], [6, 4], [5, 1], [3, 0]],
            Reach::TemperanceLower => [[5, 1], [7, 2], [4, 5], [2, 4], [1, 3]],
            Reach::Knife => [[1, 0], [1, 2], [3, 1], [2, 0], [0, 0]],
            Reach::StoneyUpper => [[1, 6], [3, 5], [5, 3], [8, 2], [6, 0]],
            Reach::StoneyLower => [[1, 7], [2, 5], [1, 3], [3, 3], [2, 1]],
            Reach::Lester => [[7, 5], [6, 3], [3, 3], [2, 1], [0, 0]],
        };
        let step = self.height / 4;
        let i = (v / step) as usize;
        let t = v % step;
        [0, 1].map(|side| (cuts[i][side] * (step - t) + cuts[i + 1][side] * t) / step)
    }

    pub(super) fn paint(&self, tile: &Falls, tick: usize, put: &mut Pen<'_>) {
        let time = (tick % 1_680) as i32;
        let split = self.reach == Reach::Baptism;
        let [shadow, water, spray] = match self.reach {
            Reach::Gorge => [0x284363, 0x69a6bc, 0xb4dce1],
            Reach::TemperanceUpper | Reach::TemperanceLower => [0x285565, 0x70b7b7, 0xb8e8dc],
            Reach::Knife => [0x42586a, 0x93b9c0, 0xd7e7e0],
            Reach::StoneyUpper | Reach::StoneyLower => [0x325371, 0x70b2c5, 0xbbe1e8],
            Reach::Baptism | Reach::Lester => [0x365c79, 0x87c4cf, 0xc1e8e6],
        };
        for y in tile.y..tile.y + 16 {
            let v = y - self.top;
            let [left, right] = self.banks(v);
            for x in tile.x..tile.x + 16 {
                let u = x - self.left;
                let nose = u - 14 + v / 18;
                let ledge = 5 - (v - 21).abs() / 6 + (v / 7) % 2;
                let gap = if split && v < 54 { nose.abs() - ledge } else { 10 };
                let bank = (u - left).min(31 - u - right) - (u + v / 9).rem_euclid(3).min(1);
                let grain = variation(x / 2, y / 3);

                // Wet facets and the narrow sunlit seam on the left face.
                let ink = if gap <= 0 || bank < 0 {
                    let seam = (u + v / 6).rem_euclid(5);
                    match (gap, nose, seam) {
                        (0, ..=-1, _) if v < 21 => 0xbc9574,
                        (_, ..=-1, 0) if bank == -1 && grain % 3 != 0 => 0xa47b61,
                        (_, ..=-1, 1..=2) if grain % 4 != 0 => 0x745954,
                        (_, ..=0, _) | (_, _, 2) => 0x494456,
                        _ => 0x242e41,
                    }
                } else {
                    // Follow the narrowing channel. Only High Falls has a
                    // central buttress. The Knife crosses a low diagonal lip.
                    let curl = match self.reach {
                        Reach::Baptism => nose.signum() * (5 - (v - 25).abs() / 6).max(0) / 2,
                        Reach::Knife => v / 6,
                        Reach::Lester => (u - 15) * v / (self.height * 3),
                        _ => (left - right) / 2,
                    };
                    let lane = u - curl + (v / 11 + u / 4) % 2;
                    let seed = variation(lane / 2, 13) as i32;
                    let run = (v - time * (2 + seed.rem_euclid(3)) + seed % 53).rem_euclid(31);
                    let froth = (time + u * 2 + v).rem_euclid(7);
                    let lip = if self.reach == Reach::Knife { u / 4 } else { 0 };
                    if v <= lip + 1 + (u / 3) % 3 || v > self.height - 7 + froth / 2 {
                        if froth < 2 { 0xb8e7e2 } else { 0xfffee9 }
                    } else if bank == 0 || gap == 1 || (split && (13..=15).contains(&u) && v < 65) {
                        if run > 23 { 0x619caa } else { shadow }
                    } else if run <= 4 || lane.rem_euclid(7) == 1 && run < 21 {
                        0xf6ffff
                    } else if lane.rem_euclid(5) == 0 && run >= 14 {
                        0x5291a5
                    } else if run <= 18 || lane.rem_euclid(7) < 3 {
                        spray
                    } else {
                        water
                    }
                };
                put(x, y, ink, 255);
            }
        }
        if tile.pool {
            let bottom = tile.y + 16;
            let [left, right] = self.banks(self.height - 1);
            for x in tile.x..tile.x + 16 {
                let u = x - self.left;
                let depth = (u - left).min(31 - u - right);
                if depth < 0 {
                    continue;
                }
                let roll = (time / 2 + u / 3).rem_euclid(5);
                let rim = 2 + self.height / 40 + roll.min(5 - roll) + depth / 4;
                for v in 0..=rim {
                    let foam = (u + time + v).rem_euclid(6);
                    let color = if foam <= 1 || v < 2 { 0xf6fffa } else { 0x9adbd9 };
                    put(x, bottom + v, color, if v == rim { 225 } else { 188 });
                }
                put(x, bottom + rim + 2, 0x579aaf, 185);
                let age = (time + (u * 7) % 13).rem_euclid(12);
                if age < 9 {
                    put(x, bottom - 1 - age * (10 - age) / 2, 0xf4fffa, 225);
                }
            }
        }
    }
}
