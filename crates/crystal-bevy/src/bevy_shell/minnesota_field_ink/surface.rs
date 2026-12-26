//! World-space reflections and small motions on the retained outdoor layer.
use super::super::{
    CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, building_pixels,
    tileset_collision_tokens,
};
use super::landscape::variation;
use super::{countryside, scenery, wildlife};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

const WIDTH: i32 = CLASSIC_SCROLL_TILES_X as i32 * 8;
const HEIGHT: i32 = CLASSIC_SCROLL_TILES_Y as i32 * 8;

struct Drop {
    x: i32,
    y: i32,
    phase: usize,
    pool: bool,
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Surface {
    origin: [i32; 2],
    night: bool,
    map: String,
    frozen: bool,
    town: building_pixels::Nightlife,
    pub(in crate::bevy_shell) scenery: scenery::Scenery,
    drops: Vec<Drop>,
    underlay: Vec<(usize, [u8; 3])>,
}

impl Surface {
    pub(in crate::bevy_shell) fn new(
        map: &RuntimeMapCatalogSnapshot,
        tileset: &RuntimeTilesetCatalogSnapshot,
        start: [i16; 2],
        time: &str,
        buildings: &building_pixels::Cache,
        frozen: bool,
    ) -> Self {
        let environment = map
            .attributes
            .environment
            .as_deref()
            .or_else(|| map.metadata.as_ref().map(|m| m.environment.as_str()));
        let stride = usize::from(map.attributes.width);
        if stride == 0
            || !map.map_name.starts_with("Mn")
            || !matches!(environment, Some("TOWN" | "ROUTE" | "FOREST" | "WATER"))
        {
            return Self::default();
        }
        let [left, top] = start.map(|t| (i32::from(t) - i32::from(CLASSIC_SCROLL_HALO_TILES)) * 8);
        let night = matches!(time, "nite" | "night");
        let mut drops = Vec::new();
        // Classify the visible collision quadrants once. Skip thresholds,
        // ledges, tall grass and walls, even when they use pavement art.
        for by in top.max(0) / 32..=(top + HEIGHT) / 32 {
            for bx in left.max(0) / 32..=((left + WIDTH) / 32).min(stride as i32 - 1) {
                let Some(&block) = map.blocks.get(by as usize * stride + bx as usize) else {
                    continue;
                };
                let Some(cells) = tileset_collision_tokens(tileset, block) else {
                    continue;
                };
                for (q, cell) in cells.iter().take(4).enumerate() {
                    let x = bx * 32 + q as i32 % 2 * 16;
                    let y = by * 32 + q as i32 / 2 * 16;
                    let seed = variation(x / 16, y / 16);
                    let pool = match cell.as_str() {
                        "FLOOR" if seed % 6 == 0 => environment == Some("TOWN") || seed % 18 == 0,
                        "WATER" if seed % 3 == 0 && !(frozen &&
                            crystal_core::northstar::winter_water::seasonal_basin(
                                &map.map_name, crystal_core::world::map::TilePosition::new((x/16) as i16,(y/16) as i16))) => false,
                        _ => continue,
                    };
                    drops.push(Drop {
                        x: x + 6 + (seed / 13 % 4) as i32,
                        y: y + 5 + (seed / 31 % 7) as i32,
                        phase: seed % 503,
                        pool,
                    });
                }
            }
        }
        Self {
            origin: [left, top],
            night,
            map: map.map_name.clone(),
            frozen,
            scenery: scenery::Scenery::default(),
            town: buildings.nightlife(night),
            drops,
            underlay: Vec::new(),
        }
    }

    pub(in crate::bevy_shell) fn outdoors(&self) -> bool {
        !self.map.is_empty()
    }

    pub(super) fn active(&self, rain: u8) -> bool {
        self.town.active()
            || self.scenery.active()
            || countryside::active(&self.map)
            || !self.underlay.is_empty()
            || self.outdoors() && rain != 0
    }

    pub(super) fn restore(&mut self, data: &mut [u8]) {
        for (at, rgb) in self.underlay.drain(..).rev() {
            data[at..at + 3].copy_from_slice(&rgb);
        }
    }

    pub(super) fn paint(
        &mut self,
        data: &mut [u8],
        tick: usize,
        rain: u8,
        street: Option<super::super::field_life::street::Street>,
        album: &mut wildlife::Album,
        shell: &super::super::BevyRuntimeShell,
    ) {
        let [left, top] = self.origin;
        let mut put = |x: i32, y: i32, ink: u32, alpha: u8| {
            let (x, y) = (x - left, y - top);
            if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) {
                return;
            }
            let at = ((y * WIDTH + x) * 4) as usize;
            if data[at + 3] == 0 {
                return;
            }
            self.underlay
                .push((at, [data[at], data[at + 1], data[at + 2]]));
            let [_, r, g, b] = ink.to_be_bytes();
            for (p, c) in data[at..at + 3].iter_mut().zip([r, g, b]) {
                *p = ((u16::from(*p) * u16::from(255 - alpha) + u16::from(c) * u16::from(alpha))
                    / 255) as u8;
            }
        };
        self.town.paint(street, tick, &mut put);
        countryside::paint(&self.map, self.origin, self.night, self.frozen, tick, &mut put);
        self.scenery.paint(tick, rain, album, shell, &mut put);
        if rain == 0 {
            return;
        }
        let mut wet = |x, y, c, a: u8| put(x, y, c, (u16::from(a) * u16::from(rain) / 255) as u8);
        for &Drop { x, y, phase, pool } in &self.drops {
            let age = (tick + phase) % (13 + phase % 15);
            if pool {
                let glint = if self.night && phase % 3 == 0 {
                    0xffba57
                } else {
                    0xbbeffa
                };
                for (dy, start, end) in
                    [(-2, -2, 3), (-1, -4, 5), (0, -6, 5), (1, -4, 3), (2, -2, 1)]
                {
                    for dx in start..=end {
                        wet(
                            x + dx,
                            y + dy,
                            if dy < 0 { 0x123661 } else { 0x377ba4 },
                            104,
                        );
                    }
                    let ray = (tick / 2 + phase + (dy + 2) as usize) % 7;
                    if ray < 5 {
                        wet(x + ray as i32 / 2 - 1, y + dy, glint, 125);
                    }
                }
                for dx in -4..=1 {
                    wet(x + dx, y + 1, glint, 107);
                }
                wet(x + 4, y, glint, 172);
            }
            if age > 4 {
                continue;
            }
            if age == 0 {
                wet(x, y - 1, 0xf1fffe, 226);
                wet(x, y, 0xe6feff, 189);
            } else {
                let w = age as i32;
                let alpha = 217 - age as u8 * 40;
                for sign in [-1, 1] {
                    wet(x + w * sign, y, 0xdbfbff, alpha);
                    for dx in 0..w - 1 {
                        wet(x + sign * dx, y + 1, 0xebfeff, alpha);
                        wet(x + sign * dx, y - 1, 0x86d2ed, alpha);
                    }
                }
            }
        }
        for [x, y] in self.town.gutters() {
            let step = ((tick + variation(x, y) % 12) % 12) as i32;
            wet(x, y + 1, 0x95dcf7, 209);
            if step < 6 {
                let bottom = y + 2 + step * (step + 1) / 2;
                for h in 0..=step / 2 {
                    wet(x, bottom - h, 0xb9f2ff, 183);
                }
                wet(x, bottom + 1, 0xf9ffff, 212);
            } else if step < 9 {
                for side in [-1, 1] {
                    wet(x + side * (step - 5), y + 18 - (step % 3), 0xc7faff, 180);
                }
            }
        }
    }
}
