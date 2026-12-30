//! Overlay the native waterfall animation with continuous falling threads,
//! an uneven lip and churning spray only at contact with the plunge pool.
use super::landscape::variation;
use super::scenery::{Field, Pen, Window};

mod north_shore;

pub(super) struct Falls {
    x: i32,
    y: i32,
    crest: bool,
    pool: bool,
    left: bool,
    right: bool,
    chute: Option<north_shore::Chute>,
}

impl Falls {
    pub(super) fn at(field: &Field<'_>, x: i32, y: i32) -> Self {
        Self {
            x: x * 16,
            y: y * 16,
            crest: field.cell(x, y - 1) != Some("WATERFALL"),
            pool: field.cell(x, y + 1) == Some("WATER"),
            left: field.cell(x - 1, y) != Some("WATERFALL"),
            right: field.cell(x + 1, y) != Some("WATERFALL"),
            chute: north_shore::Chute::at(&field.map.map_name, x, y),
        }
    }

    pub(super) fn paint(&self, tick: usize, window: Window, put: &mut Pen<'_>) {
        if let Some(chute) = &self.chute {
            chute.paint(self, tick, &mut |x, y, ink, alpha| put(x, y, window.tint(ink), alpha));
            return;
        }
        let [deep, blue, spray, light] = if window.night {
            [0x17335b, 0x3174a4, 0x78becd, 0xcdedfa]
        } else {
            [0x165288, 0x37afe1, 0x98edea, 0xf2ffff]
        };
        for u in 0..16 {
            let x = self.x + u;
            let rim = (self.left && u < 2) || (self.right && u > 13);
            let seed = variation(x / 2, 71);
            let flow = (tick * (2 + seed % 3) + seed) as i32;
            let drift = ((flow / 5 + x).rem_euclid(6) - 3).abs();
            if self.crest {
                put(x, self.y, deep, 147);
                put(x, self.y + 1, spray, 229);
                put(x, self.y + 2 + drift / 2, light, 230);
            }
            for v in 0..16 {
                let y = self.y + v;
                let distance = (flow - y).rem_euclid(27);
                let (ink, a) = match (rim, distance, x % 2) {
                    (true, 0..=3, _) => (spray, 186),
                    (true, _, _) => (deep, 128),
                    (_, 0..=3, 0) => (light, 226),
                    (_, 0..=10, _) => (spray, 128),
                    (_, 11..=14, 1) => (deep, 81),
                    _ => (blue, 106),
                };
                put(x, y, ink, a);
            }
            if !self.pool {
                continue;
            }
            let bottom = self.y + 16;
            let churn = ((tick + seed) % 5) as i32;
            for v in -drift..=4 + churn / 2 {
                let color = if v < 1 || (churn + v) % 4 == 0 { light } else { spray };
                put(x, bottom + v, color, 202);
            }
            put(x, bottom + 5 + churn / 2, deep, 126);
            let ring = (tick + seed / 3) % 9;
            if ring < 6 {
                put(x, bottom + 8 + ring as i32, spray, 170 - ring as u8 * 23);
            }
        }
        if !self.pool {
            return;
        }
        // Separate, rising wisps pass behind the brighter ballistic droplets.
        for n in 0..3 {
            let seed = variation(self.x + n, self.y);
            let age = ((tick + seed) % 20) as i32;
            let cx = self.x + 2 + n * 5 + age / 4;
            let cy = self.y + 17 - age;
            let radius = 3 + age / 4;
            for v in -radius..=radius {
                for u in -radius..=radius {
                    let d = u * u + 2 * v * v;
                    if d < radius * radius {
                        let a = (20 - age) * 5 * (radius * radius - d) / (radius * radius);
                        put(cx + u, cy + v, light, a as u8);
                    }
                }
            }
            let t = ((tick + seed / 8) % 12) as i32;
            let y = self.y + 16 - t * (9 - t) / 2;
            if t < 10 {
                let x = self.x + 3 + n * 4 + (n - 1) * t / 2;
                put(x, y, light, 244);
                put(x, y + 1, spray, 232);
            }
        }
    }
}
