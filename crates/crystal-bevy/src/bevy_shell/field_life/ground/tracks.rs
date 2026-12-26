//! Short-lived boot tracks on soft ground. Each one belongs to the
//! departed square, independently of where the camera scrolls next.

use bevy::prelude::Vec2;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use image::{Rgba, RgbaImage};

use super::{BevyRuntimeShell, Drawing, RenderedTilesetArt, SCALE, Track};
use crate::bevy_shell::{minnesota_field_ink, outdoor_precipitation, outdoor_weather_policy};

struct Print {
    tile: TilePosition,
    facing: Direction,
    left: bool,
    track: Track,
    since: u64,
}

#[derive(Default)]
pub(super) struct Trail {
    map: String,
    bank: String,
    surfaces: Vec<Option<Track>>,
    previous: Option<TilePosition>,
    left: bool,
    prints: Vec<Print>,
}

impl Trail {
    pub(super) fn step(
        &mut self,
        shell: &BevyRuntimeShell,
        sheets: &RenderedTilesetArt,
        now: u64,
        still: bool,
    ) {
        let world = shell.shell.session().overworld();
        let tile = world.player.tile;
        if still || world.player.mode != MovementMode::Normal {
            self.previous = None;
            self.prints.clear();
            return;
        }
        if self.map != world.map.name {
            self.map.clone_from(&world.map.name);
            self.bank.clear();
            self.surfaces.clear();
            self.prints.clear();
            self.previous = Some(tile);
            if let Some(room) = shell.shell.runtime().data().maps.get(&self.map)
                && (matches!(room.attributes.environment.as_deref(), Some("TOWN" | "ROUTE" | "FOREST"))
                    || self.map == "MnBrainerdGym")
            {
                self.bank.clone_from(&room.attributes.tileset_name);
            }
            return;
        }
        self.prints.retain(|p| now.saturating_sub(p.since) < 3000);
        let Some(from) = self.previous.replace(tile) else { return };
        if from == tile || self.bank.is_empty() || shell.visible_ledge_jump.is_some() {
            return;
        }
        let facing = match (tile.x - from.x, tile.y - from.y) {
            (0, -1) => Direction::Up,
            (0, 1) => Direction::Down,
            (-1, 0) => Direction::Left,
            (1, 0) => Direction::Right,
            _ => {
                self.prints.clear();
                return;
            }
        };
        self.left = !self.left;
        let Some(cell) = sample_collision(&world.map, &world.tileset, from)
            .filter(|c| c.permission == permissions::FLOOR)
        else { return };
        let Some((key, sheet)) = sheets.cache.iter()
            .find(|(key, _)| key.tileset_id == self.bank && key.time_of_day != "dark")
        else { return };
        if self.surfaces.is_empty() {
            self.surfaces = minnesota_field_ink::track_surfaces(
                &self.bank, &key.time_of_day, &sheet.transition_tiles,
            );
        }
        // A print straddles all four glyphs. Require the whole square to
        // agree, keeping water, ledges and boardwalks free of tracks.
        let start = usize::from(cell.metatile_id) * 16 + cell.quadrant / 2 * 8 + cell.quadrant % 2 * 2;
        let material = |i: usize| {
            let glyph = usize::from(*sheet.metatile_layout.get(start + i)?);
            if self.map == "MnBrainerdGym" {
                return (!matches!(key.palette_map.get(glyph), Some(3 | 6))).then_some(Track::Sand);
            }
            self.surfaces.get(glyph).copied().flatten()
        };
        let Some(mut track) = material(0) else { return };
        if ![1, 4, 5].into_iter().all(|i| material(i) == Some(track)) {
            return;
        }
        if self.map.starts_with("Mn") && self.map != "MnBrainerdGym" {
            if outdoor_weather_policy::Ground::at(&self.map, &shell.shell.session().state().time)
                == outdoor_weather_policy::Ground::Snow
            {
                track = Track::Snow;
            } else if track == Track::Snow {
                return;
            }
        }
        if track == Track::Sand
            && let Some((_, snapshot)) = &shell.cached_snapshot
            && outdoor_precipitation::scene_weather(snapshot, shell.shell.session().state()).rain > 0.35
        {
            track = Track::Mud;
        }
        self.prints.retain(|p| p.tile != from);
        self.prints.push(Print { tile: from, facing, left: self.left, track, since: now });
    }

    pub(super) fn draw(
        &self,
        origin: Vec2,
        now: u64,
        show: &mut impl FnMut(Drawing, Vec2, f32),
    ) {
        for print in &self.prints {
            let (x, y) = print.facing.delta();
            let side = if print.left { 2 } else { -2 };
            let center = Vec2::new(
                f32::from(print.tile.x * 16 + 8 + y * side),
                -f32::from(print.tile.y * 16 + 10 - x * side),
            );
            let age = now.saturating_sub(print.since);
            let alpha = 204 - (age.saturating_sub(1000) / 200) as u8 * 21;
            show(Drawing::Print(print.track, print.facing, alpha), origin + center * SCALE, 0.24);
        }
    }
}

pub(super) fn paint(art: &mut RgbaImage, track: Track, facing: Direction, alpha: u8) {
    let (shadow, base, rim) = match track {
        Track::Snow => (0x436891_u32, 0x89adc8_u32, 0xfaffff_u32),
        Track::Sand => (0x996339, 0xcb9459, 0xffefbd),
        Track::Mud => (0x512f35, 0x865039, 0xd99960),
    };
    // The toe points forward, the heel is separated by a shallow arch.
    let (dx, dy) = facing.delta();
    for (j, row) in [".ss.", "sbbh", ".bbh", "....", ".ssh", ".bh."].iter().enumerate() {
        for (i, ink) in row.bytes().enumerate() {
            let rgb = match ink {
                b's' => shadow,
                b'b' => base,
                b'h' => rim,
                _ => continue,
            };
            let [_, r, g, b] = rgb.to_be_bytes();
            let x = 10 + dx * (3 - j as i16) - dy * (i as i16 - 1);
            let y = 8 + dy * (3 - j as i16) + dx * (i as i16 - 1);
            art.put_pixel(x as u32, y as u32, Rgba([r, g, b, alpha]));
        }
    }
}
