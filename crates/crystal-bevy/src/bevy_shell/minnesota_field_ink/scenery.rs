//! Resolve scenery against the installed walking squares when the camera moves.
//! Static marks sit below pickups. Small moving marks use the water layer's
//! reversible compositing so each frame uncovers the exact previous ground.
use super::super::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y,
    ResolvedRenderSource, TilesetArt, building_pixels, place_pixels::legends,
    resolved_render_source_at, tileset_collision_tokens,
};
use super::landscape::{Light, variation};
use super::{BattleTransitionTile, cascade, fishing, understory, wildlife};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

mod agates;
mod sign_ground;
mod split_rock;
mod woodland_edges;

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
    agates: Vec<agates::Stone>,
    docks: Vec<fishing::Dock>,
    drifts: Vec<understory::Drift>,
    visitors: Vec<wildlife::Range>,
    woods: woodland_edges::Edges,
}

impl Scenery {
    pub(in crate::bevy_shell) fn bind(
        &mut self,
        sources: &[ResolvedRenderSource<'_>],
        source: &ResolvedRenderSource<'_>,
        start: [i16; 2],
        snow: bool,
        active_frozen: bool,
        atlas: &TilesetArt,
        viewport: &[BattleTransitionTile],
        buildings: &building_pixels::Cache,
        data: &mut [u8],
    ) {
        let active = std::ptr::eq(source, &sources[0]);
        let map = source.map;
        let tileset = source.tileset;
        let time = source.art_key.time_of_day.as_str();
        let mut window = Window::new(start, time);
        if active {
            self.window = window;
        } else {
            if !map.map_name.starts_with("Mn")
                || !matches!(map.attributes.environment.as_deref(), Some("TOWN" | "ROUTE" | "FOREST" | "WATER"))
            {
                return;
            }
            window.left -= source.origin_x * 8;
            window.top -= source.origin_y * 8;
            if !window.sees([-32, -32], source.width * 8 + 112, source.height * 8 + 64) {
                return;
            }
        }
        let frozen = if active {
            active_frozen
        } else {
            snow && crystal_core::northstar::winter_water::seasonal_water_map(&map.map_name)
        };
        let Some(light) = Light::for_time(time) else { return };
        let field = Field { map, tileset };
        let morning = matches!(light, Light::Morning);
        sign_ground::paint(&field, window, atlas, viewport, buildings, data);
        let plants = understory::Plants::new(
            &field, &atlas.metatile_layout, &atlas.transition_tiles, snow, morning,
        );
        self.woods.bind(
            sources, source, self.window, atlas, &plants, viewport, buildings, light, snow, data,
        );
        let mut put = |x, y, c, a| window.paint(data, x, y, c, a);
        if active && map.map_name == "MnR11C00R01"
            && window.sees([62 * 16, 18 * 16], 32, 32)
            && field.block(62, 18) == Some(0x0a)
            && map.events.bg_events.iter().any(|e| e.script == "MnR11BlackBeachSign")
        {
            agates::iron_point(snow, &mut put);
        }
        if active {
            self.morning = morning;
            split_rock::paint(&field, window, snow, &mut put);
            agates::scatter(&field, window, snow, &mut put);
            if !frozen { self.docks = fishing::docks(&field, window, &mut put); }
        }
        // Include anchors just outside the texture. Otherwise half a branch
        // or the end of a Pokémon's run would pop in on a camera step.
        let end_x = ((window.left + W + 32) / 16).min(i32::from(map.attributes.width) * 2 - 1);
        let end_y = ((window.top + H + 32) / 16).min(i32::from(map.attributes.height) * 2 - 1);
        // Sample the staggered crowns already drawn in the scrolling window,
        // including its halo. A building may have replaced a forest square.
        let tile_at = |x: i32, y: i32| {
            let (u, v) = (x - window.left, y - window.top);
            if !(0..W).contains(&u) || !(0..H).contains(&v) {
                return None;
            }
            let slot = (v / 8 * (W / 8) + u / 8) as usize;
            viewport.get(slot).filter(|_| !buildings.covers(slot))
        };
        for y in (window.top - 32).max(0) / 16..=end_y {
            for x in (window.left - 80).max(0) / 16..=end_x {
                // Overlapping route sections must agree with terrain ownership.
                if !active && !std::ptr::eq(source, resolved_render_source_at(
                    sources, source.origin_x + x * 2, source.origin_y + y * 2,
                ).0) {
                    continue;
                }
                let Some(cell) = field.cell(x, y) else { continue };
                if frozen && cell == "WATER"
                    && crystal_core::northstar::winter_water::seasonal_basin(
                        &map.map_name, crystal_core::world::map::TilePosition::new(x as i16,y as i16))
                { continue; }
                let seed = variation(x, y);
                if active && cell == "FLOOR"
                    && crystal_core::northstar::agatot::stone(&map.map_name, x, y)
                    && let Some(event) = map.events.bg_events.iter().find(|e| {
                        (i32::from(e.x), i32::from(e.y)) == (x, y)
                            && e.script.starts_with("MN_AGATOT_")
                    })
                {
                    self.agates.push(agates::Stone {
                        at: [x * 16, y * 16],
                        flag: format!("EVENT_{}", event.script),
                    });
                    continue;
                }
                if active && cell == "WATERFALL" {
                    self.falls.push(cascade::Falls::at(&field, x, y));
                    continue;
                }
                if active && matches!(cell, "TALL_GRASS" | "WATER")
                    && let Some(home) = wildlife::Range::at(&field, x, y, cell)
                {
                    self.visitors.push(home);
                }
                if !field.reserved(x, y)
                    && let Some(drift) = plants.draw(&field, [x, y], cell, seed, tile_at, &mut put)
                {
                    self.drifts.push(drift.translated(source.origin_x * 8, source.origin_y * 8));
                }
            }
        }
    }

    pub(super) fn active(&self) -> bool {
        self.landmarks.active()
            || !self.falls.is_empty()
            || !self.agates.is_empty()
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
        for agate in &self.agates {
            let asleep = shell.shell.session().state().flags
                .is_event_flag_set(&agate.flag).unwrap_or(false);
            agate.draw(window, tick, asleep, put);
        }
        for waterfall in &self.falls {
            waterfall.paint(tick, window, &mut |x, y, ink, alpha| {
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
