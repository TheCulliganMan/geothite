//! Small Minnesota field pickups. Buried items belong to the ground layer
//! and keep the native facing interaction and Itemfinder receipt.

use bevy::prelude::{Assets, Image};
use image::{Rgba, RgbaImage};

use super::{
    BattleTransitionTile, BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, OverworldDirectionArt, RuntimeShellSnapshot, SOURCE_TILE_SIZE,
    SpriteArt, TILE_SIZE, northstar_cast, place_pixels,
};

// Ink, vermilion enamel, shaded steel, reflected light and the rim of the lid.
const COLORS: [[u8; 3]; 5] = [
    [49, 35, 54],
    [247, 65, 49],
    [156, 173, 194],
    [255, 251, 231],
    [165, 41, 58],
];

const LOOSE: [&str; 9] = [
    "...000...",
    ".0011100.",
    ".0311110.",
    "013111140",
    "041000440",
    "000030000",
    ".0333320.",
    ".0022200.",
    "...000...",
];

// The bottom of the shell disappears into the surrounding snow, soil or stone.
// These are the lower two 8px tiles of the interaction square.
const BURIED: [&str; 8] = [
    "................",
    "......0000......",
    ".....031110.....",
    ".....011110.....",
    ".....003000.....",
    ".....033320.....",
    "......00.0......",
    "................",
];

pub(super) fn loose(time: &str, images: &mut Assets<Image>) -> SpriteArt {
    // Retain a 16px frame so the contact point stays centered on the event.
    let mut pixels = RgbaImage::new(16, 16);
    let colors = COLORS.map(|c| place_pixels::pigment(c, time));
    for (y, row) in LOOSE.iter().enumerate() {
        for (x, ink) in row.bytes().enumerate() {
            if ink.is_ascii_digit() {
                let [r, g, b] = colors[usize::from(ink - b'0')];
                pixels.put_pixel(x as u32 + 3, y as u32 + 5, Rgba([r, g, b, 255]));
            }
        }
    }
    for x in 5..=11 {
        pixels.put_pixel(x, 14, Rgba([32, 22, 44, 84]));
    }
    let pose = OverworldDirectionArt {
        standing: northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images),
        walking: None,
        alternate_walking: None,
    };
    SpriteArt {
        down: pose.clone(),
        up: pose.clone(),
        left: pose.clone(),
        right: pose,
    }
}

pub(super) fn nearby(
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    time: &str,
) -> Vec<[u16; 2]> {
    let name = &snapshot.overworld.map_name;
    let mut visible = Vec::new();
    if !name.starts_with("Mn") || time == "dark" {
        return visible;
    }
    let Some(room) = shell.shell.runtime().data().maps.get(name) else {
        return visible;
    };
    let player = snapshot.overworld.tile;
    for event in &room.events.bg_events {
        if event.event_type != "BGEVENT_ITEM" {
            continue;
        }
        let dx = i32::from(event.x) - i32::from(player.x);
        let dy = i32::from(event.y) - i32::from(player.y);
        if dx.abs() + dy.abs() > 2 {
            continue;
        }
        let receipt = room
            .script_field_pickups
            .iter()
            .find(|p| p.command == "hiddenitem" && p.source_script == event.script)
            .and_then(|p| p.event_flag.as_deref());
        if receipt.is_some_and(|flag| !snapshot.progression.active_event_flags.contains(flag)) {
            visible.push([event.x, event.y]);
        }
    }
    visible
}

pub(super) fn paint(
    visible: &[[u16; 2]],
    start: [i16; 2],
    time: &str,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let colors = [0, 1, 2, 3].map(|i| place_pixels::pigment(COLORS[i], time));
    let [west, north] = start.map(|p| i32::from(p) - i32::from(CLASSIC_SCROLL_HALO_TILES));
    let width = CLASSIC_SCROLL_TILES_X as i32;
    for &[x, y] in visible {
        let row = 2 * i32::from(y) + 1 - north;
        let col = 2 * i32::from(x) - west;
        if !(0..CLASSIC_SCROLL_TILES_Y as i32).contains(&row) || col < 0 || col + 1 >= width {
            continue;
        }
        let first = (row * width + col) as usize;
        for half in 0..2 {
            let slot = first + half;
            place_pixels::paint_tile(data, slot, &mut tiles[slot], &BURIED, half * 8, &colors);
        }
    }
}
