//! Resolve scenery against the installed walking squares when the camera moves.
//! Static marks sit below pickups. Small moving marks use the water layer's
//! reversible compositing so each frame uncovers the exact previous ground.
use super::super::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y,
    place_pixels::legends, tileset_collision_tokens,
};
use super::landscape::{Light, variation};
use super::{BattleTransitionTile, cascade, fishing, understory, wildlife};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

pub(super) type Point = [i32; 2];
pub(super) type Pen<'a> = dyn FnMut(i32, i32, u32, u8) + 'a;

const W: i32 = CLASSIC_SCROLL_TILES_X as i32 * 8;
const H: i32 = CLASSIC_SCROLL_TILES_Y as i32 * 8;

#[derive(Default, Clone, Copy)]
pub(super) struct Window {
    left: i32,
    top: i32,
    pub(super) night: bool,
}

impl Window {
    pub(super) fn new(start: [i16; 2], time: &str) -> Self {
        let [left, top] = start.map(|s| (i32::from(s) - i32::from(CLASSIC_SCROLL_HALO_TILES)) * 8);
        Self { left, top, night: matches!(time, "nite" | "night") }
    }

    pub(super) fn sees(self, [x, y]: Point, w: i32, h: i32) -> bool {
        x + w > self.left && y + h > self.top && x < self.left + W && y < self.top + H
    }

    pub(super) fn offset(self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.left, y - self.top);
        ((0..W).contains(&x) && (0..H).contains(&y)).then(|| ((y * W + x) * 4) as usize)
    }

    pub(super) fn tint(self, ink: u32) -> u32 {
        if !self.night {
            return ink;
        }
        let [_, r, g, b] = ink.to_be_bytes();
        u32::from_be_bytes([0, r / 2, g / 2 + g / 16, b / 2 + b / 4 + 26])
    }

    pub(super) fn paint(self, data: &mut [u8], x: i32, y: i32, ink: u32, alpha: u8) {
        let Some(at) = self.offset(x, y) else { return };
        let [_, r, g, b] = self.tint(ink).to_be_bytes();
        for (p, c) in data[at..at + 3].iter_mut().zip([r, g, b]) {
            *p = ((u16::from(*p) * u16::from(255 - alpha) + u16::from(c) * u16::from(alpha))
                / 255) as u8;
        }
    }
}

pub(super) struct Field<'a> {
    pub(super) map: &'a RuntimeMapCatalogSnapshot,
    pub(super) tileset: &'a RuntimeTilesetCatalogSnapshot,
}

impl Field<'_> {
    pub(super) fn block(&self, x: i32, y: i32) -> Option<u16> {
        let width = i32::from(self.map.attributes.width);
        if x < 0 || y < 0 || x >= width * 2 {
            return None;
        }
        self.map.blocks.get((y / 2 * width + x / 2) as usize).copied()
    }

    pub(super) fn cell(&self, x: i32, y: i32) -> Option<&str> {
        let row = tileset_collision_tokens(self.tileset, self.block(x, y)?)?;
        row.get((x % 2 + 2 * (y % 2)) as usize).map(String::as_str)
    }

    pub(super) fn reserved(&self, x: i32, y: i32) -> bool {
        let here = (x as u16, y as u16);
        let events = &self.map.events;
        events.bg_events.iter().any(|e| (e.x, e.y) == here)
            || events.coord_events.iter().any(|e| (e.x, e.y) == here)
            || events.warps.iter().any(|e| (e.x, e.y) == here)
            || self.map.objects.iter().any(|o| (o.x, o.y) == here)
    }
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Scenery {
    pub(in crate::bevy_shell) landmarks: legends::Coverage,
    window: Window,
    morning: bool,
    falls: Vec<cascade::Falls>,
    docks: Vec<fishing::Dock>,
    drifts: Vec<understory::Drift>,
    visitors: Vec<wildlife::Range>,
}

impl Scenery {
    pub(in crate::bevy_shell) fn bind(
        &mut self,
        map: &RuntimeMapCatalogSnapshot,
        tileset: &RuntimeTilesetCatalogSnapshot,
        start: [i16; 2],
        time: &str,
        snow: bool,
        frozen: bool,
        layout: &[u8],
        tiles: &[BattleTransitionTile],
        data: &mut [u8],
    ) {
        let window = Window::new(start, time);
        self.window = window;
        let Some(light) = Light::for_time(time) else { return };
        let field = Field { map, tileset };
        self.morning = matches!(light, Light::Morning);
        let mut put = |x, y, c, a| window.paint(data, x, y, c, a);
        // Draft skiffs and bobbing rod tackle are open-water scenery.
        // The native moorings/deck remain visible when the lake freezes.
        if !frozen { self.docks = fishing::docks(&field, window, &mut put); }
        // Include anchors just outside the texture. Otherwise half a branch
        // or the end of an animal's run would pop in on a camera step.
        let end_x = ((window.left + W + 32) / 16).min(i32::from(map.attributes.width) * 2 - 1);
        let end_y = ((window.top + H + 32) / 16).min(i32::from(map.attributes.height) * 2 - 1);
        let plants = understory::Plants::new(&field, layout, tiles, snow, self.morning);
        for y in (window.top - 32).max(0) / 16..=end_y {
            for x in (window.left - 80).max(0) / 16..=end_x {
                let Some(cell) = field.cell(x, y) else { continue };
                if frozen && cell == "WATER"
                    && crystal_core::northstar::winter_water::seasonal_basin(
                        &map.map_name, crystal_core::world::map::TilePosition::new(x as i16,y as i16))
                { continue; }
                let seed = variation(x, y);
                if cell == "WATERFALL" {
                    self.falls.push(cascade::Falls::at(&field, x, y));
                    continue;
                }
                if matches!(cell, "TALL_GRASS" | "WATER")
                    && let Some(home) = wildlife::Range::at(&field, x, y, cell)
                {
                    self.visitors.push(home);
                }
                if !field.reserved(x, y)
                    && let Some(drift) = plants.draw(&field, [x, y], cell, seed, &mut put)
                {
                    self.drifts.push(drift);
                }
            }
        }
    }

    pub(super) fn active(&self) -> bool {
        self.landmarks.active()
            || !self.falls.is_empty()
            || !self.docks.is_empty()
            || !self.drifts.is_empty()
            || !self.visitors.is_empty()
    }

    pub(super) fn paint(
        &self,
        tick: usize,
        rain: u8,
        album: &mut wildlife::Album,
        shell: &BevyRuntimeShell,
        put: &mut Pen<'_>,
    ) {
        let window = self.window;
        // Indoor surfaces have a zero origin and use texture coordinates directly.
        self.landmarks.animate(tick, |x, y, ink, alpha| {
            put(x + window.left, y + window.top, ink, alpha);
        });
        for waterfall in &self.falls {
            waterfall.paint(tick, window.night, &mut |x, y, ink, alpha| {
                let (u, v) = (x - window.left, y - window.top);
                if (0..W).contains(&u)
                    && (0..H).contains(&v)
                    && !self.landmarks.covers(u as usize, v as usize)
                {
                    put(x, y, ink, alpha);
                }
            });
        }
        for dock in &self.docks {
            dock.paint(tick, window, put);
        }
        for home in &self.visitors {
            home.paint(shell, album, self.morning, window, tick, put);
        }
        if rain < 128 {
            for drift in &self.drifts {
                drift.paint(tick, window.night, put);
            }
        }
    }
}
