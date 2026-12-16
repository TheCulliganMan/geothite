//! Shade the complete elevation before clipping at a map connection.

use super::{AMBIENT, LINE, LIT, PAVING, Sprite};

impl Sprite {
    /// Trace a short ray towards the upper-left sun. A fascia can shade the
    /// wall below it and a lintel can shade glass without darkening its frame.
    /// Only compare pixels of the same complete elevation, including off-map rows.
    fn sunlight(&self, i: usize, width: usize, morning: bool) -> i32 {
        let here = (self.pixels[i] >> 26) as i32;
        let x = i % width;
        let y = i / width;
        let mut shade = 0;
        for dy in 1..=y.min(5) {
            let dx = if morning { dy } else { dy / 2 };
            if dx > x {
                break;
            }
            let height = (self.pixels[i - dy * width - dx] >> 26) as i32;
            shade = shade.max(height - here - dy as i32 + 1);
        }
        if shade > 0 {
            -(shade * 8).min(82)
        } else if y > 0 && here > (self.pixels[i - width] >> 26) as i32 {
            21
        } else {
            0
        }
    }
    pub(super) fn finish(&self, morning: bool, start: usize, len: usize) -> Vec<[u8; 3]> {
        let width = self.w as usize;
        let height = self.h as usize;
        // A tent filter over lit glass gives a small pool of amber light on
        // nearby stone, sills and steps. Compute it once per cached night sprite.
        let mut light = Vec::new();
        if self.night {
            light.resize(self.pixels.len(), 0u8);
            for (row, dst) in self
                .pixels
                .chunks_exact(width)
                .zip(light.chunks_exact_mut(width))
            {
                for (x, &ink) in row.iter().enumerate() {
                    if ink & LIT != 0 {
                        let start = x.saturating_sub(5);
                        for (j, amount) in dst[start..(x + 6).min(width)].iter_mut().enumerate() {
                            *amount += (6 - x.abs_diff(start + j)) as u8;
                        }
                    }
                }
            }
        }
        (start..start + len)
            .map(|i| {
                let ink = self.pixels[i];
                let [_, r, g, b] = ink.to_be_bytes();
                let scale = |v: u8, f: u16| (u16::from(v) * f / 256) as u8;
                if ink & !0xffffff == PAVING {
                    // The source terrain already carries its time-of-day palette.
                    // Shade only where a wall or projecting roof interrupts it.
                    // Let a contact shadow fade out before the sprite ends.
                    // Exposed edge pixels must meet the unmodified map.
                    let x = i % width;
                    let inset = x.min(width - 1 - x).min(height - 1 - i / width);
                    let shade =
                        -self.sunlight(i, width, morning).min(0) as u16 * inset.min(4) as u16 / 4;
                    let shade = if self.night { shade / 2 } else { shade };
                    [
                        scale(r, 256 - shade),
                        scale(g, 256 - shade * 7 / 8),
                        scale(b, 256 - shade / 2),
                    ]
                } else if ink & (LIT | AMBIENT) != 0 {
                    [r, g, b]
                } else if self.night {
                    let x = i % width;
                    let y = i / width;
                    let mut lux = 0;
                    for row in y.saturating_sub(5)..(y + 6).min(height) {
                        lux += (6 - y.abs_diff(row)) * usize::from(light[row * width + x]);
                    }
                    let warm = (lux / if ink & 0xffffff == LINE { 14 } else { 8 }).min(98) as u8;
                    [
                        scale(r, 100) + warm,
                        scale(g, 122) + warm * 2 / 3,
                        scale(b, 167) + 16 + warm / 6,
                    ]
                } else {
                    let direct = self.sunlight(i, width, morning);
                    let tint = |v: u8, strength: i32| {
                        (i32::from(v) * (256 + strength) / 256).min(255) as u8
                    };
                    let red = tint(r, direct);
                    let green = tint(g, direct * 7 / 8);
                    let blue = tint(b, direct.min(0) / 2);
                    if morning {
                        [red, scale(green, 239), scale(blue, 220) + 8]
                    } else {
                        [red, green, blue]
                    }
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CEDAR, GOLD, Kind, PINE};
    use super::{LIT, PAVING, Sprite};

    #[test]
    fn overhang_casts_onto_recessed_wall_but_stops_at_matching_depth() {
        let mut model = Sprite {
            fixtures: Default::default(),
            w: 16,
            h: 16,
            door: 8,
            kind: Kind::House,
            double: false,
            seed: 0,
            snow: false,
            night: false,
            roof: PINE,
            wall: CEDAR,
            depth: super::super::EAVE,
            pixels: vec![CEDAR[2] | super::super::WALL; 256],
        };
        model.rect(1, 2, 14, 2, CEDAR[2]);
        model.rect(4, 4, 1, 8, CEDAR[2]);
        let sun = model.finish(false, 0, 256);
        assert!(sun[4 * 16 + 9][0] < sun[12 * 16 + 9][0]);
        assert_eq!(sun[4 * 16 + 4], sun[12 * 16 + 9]);
        assert_eq!(sun[5 * 16], sun[12 * 16 + 9]);

        // The native path is already tinted for the time of day. Its exposed
        // pixels must match the adjoining map, right up to a cast shadow.
        model.pixels.fill(PAVING | 0x849697);
        model.rect(1, 2, 14, 2, CEDAR[2]);
        for (morning, night) in [(false, false), (true, false), (false, true)] {
            model.night = night;
            let pavement = model.finish(morning, 0, 256);
            assert_eq!(pavement[12 * 16 + 9], [0x84, 0x96, 0x97]);
            assert!(pavement[4 * 16 + 9][0] < 0x84);
            assert_eq!(pavement[4 * 16 + 15], [0x84, 0x96, 0x97]);
            assert!(pavement[4 * 16 + 14][0] > pavement[4 * 16 + 9][0]);
        }
    }

    #[test]
    fn night_lamps_light_nearby_siding_without_wrapping_around_a_corner() {
        let mut house = Sprite {
            fixtures: Default::default(),
            depth: 0,
            w: 16,
            h: 16,
            door: 8,
            kind: Kind::House,
            double: false,
            seed: 0,
            snow: false,
            night: true,
            roof: PINE,
            wall: CEDAR,
            pixels: vec![CEDAR[1]; 256],
        };
        house.dot(0, 8, GOLD | LIT);
        let dusk = house.finish(false, 0, 256);
        assert_eq!(dusk[128], [0xff, 0xcf, 0x60]);
        assert!(dusk[129][0] > dusk[136][0]);
        assert_eq!(dusk[127], dusk[136]);
        assert_eq!(dusk[129], dusk[112]);
        house.night = false;
        let noon = house.finish(false, 0, 256);
        assert_eq!(noon[129], noon[136]);
    }
}
