//! Local details on the final native background, below sprites and overhangs.

use crystal_render_api::minnesota_places;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, ResolvedRenderSource, cave_pixels, floor_light::open_surface,
    resolved_render_source_at, source_block_at, tileset_collision_tokens,
};

#[cfg(test)]
mod coverage;
mod campsite;
mod duluth;
mod hospital;
pub(super) mod homes;
pub(super) fn duluth_path_reserved(x:i32,y:i32)->bool{duluth::path_reserved(x,y)}
pub(super) mod legends;
mod residences;
mod spoon;
mod south_plazas;
mod moorhead;
mod station_hall;
mod st_cloud;
pub(super) mod stairs;
mod tent;
mod world_art_north;
pub(super) fn regional_stair_palette(map:&str,snow:bool,time:&str)->Option<[[u8;3];4]>{world_art_north::stair_palette(map,snow,time)}
pub(super) fn regional_stair_landing_pixel(map:&str,snow:bool,time:&str,top:bool,old:[u8;3],x:i32,y:i32)->Option<[u8;3]>{world_art_north::landing_pixel(map,snow,time,top,old,x,y)}

const COLUMNS: usize = CLASSIC_SCROLL_TILES_X as usize;
const ROWS: usize = CLASSIC_SCROLL_TILES_Y as usize;

// A complete room is composed once. Copy just the visible 8-pixel cells and
// preserve the palette reduction used by the battle transition.
fn blit_room(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    room: &[[u8; 3]],
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let stride = source.width as usize * 8;
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let slot = sy as usize * COLUMNS + sx as usize;
            let src = ((sy - row) as usize * stride + (sx - col) as usize) * 8;
            let dst = (sy as usize * COLUMNS * 8 + sx as usize) * 8;
            let pixels = std::array::from_fn(|i| {
                let rgb = room[src + (i / 8) * stride + i % 8];
                let index = (dst + (i / 8) * COLUMNS * 8 + i % 8) * 4;
                data[index..index + 3].copy_from_slice(&rgb);
                rgb
            });
            cave_pixels::reduce(&pixels, &mut tiles[slot]);
        }
    }
}

pub(super) fn pigment(rgb: [u8; 3], time: &str) -> [u8; 3] {
    let gain: [u16; 3] = match time {
        "nite" => [119, 146, 195],
        "morn" => [250, 229, 203],
        _ => [255; 3],
    };
    std::array::from_fn(|i| ((u16::from(rgb[i]) * gain[i] + 127) / 255) as u8)
}

pub(super) fn paint_tile(
    data: &mut [u8],
    slot: usize,
    tile: &mut BattleTransitionTile,
    rows: &[&str],
    offset: usize,
    palette: &[[u8; 3]; 4],
) {
    if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
        return;
    }
    let top = slot / COLUMNS * 8;
    let left = slot % COLUMNS * 8;
    let mut changed = false;
    let mut colors = [[0; 3]; 64];
    for (y, row) in rows.iter().enumerate() {
        let start = ((top + y) * COLUMNS * 8 + left) * 4;
        let destination = &mut data[start..start + 32];
        for (x, pixel) in destination.chunks_exact_mut(4).enumerate() {
            let ink = row.as_bytes()[offset + x];
            if matches!(ink, b'0'..=b'3') {
                // Retain some of the underlying floor grain or wave animation.
                let dye = palette[usize::from(ink - b'0')];
                for c in 0..3 {
                    pixel[c] = ((u16::from(pixel[c]) + 3 * u16::from(dye[c]) + 2) / 4) as u8;
                }
                changed = true;
            }
            colors[y * 8 + x].copy_from_slice(&pixel[..3]);
        }
    }
    if changed {
        cave_pixels::reduce(&colors, tile);
    }
}

pub(super) fn paint(
    sources: &[ResolvedRenderSource<'_>],
    start_x: i16,
    start_y: i16,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    active_frozen: bool,
    ground_snow: bool,
    ely_layout: Option<&[u8]>,
) {
    let west = i32::from(start_x) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let north = i32::from(start_y) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    for (index, source) in sources.iter().enumerate() {
        let frozen = crystal_core::northstar::winter_water::seasonal_water_map(&source.map.map_name)
            && if index == 0 { active_frozen } else { ground_snow };
        let time = source.art_key.time_of_day.as_str();
        let col = source.origin_x - west;
        let row = source.origin_y - north;
        if time == "dark"
            || col >= COLUMNS as i32
            || row >= ROWS as i32
            || col + source.width <= 0
            || row + source.height <= 0
        {
            continue;
        }
        if hospital::paint(source, col, row, data, tiles)
            || homes::paint(source, col, row, data, tiles)
            || tent::paint(source, col, row, data, tiles)
        {
            continue;
        }
        campsite::paint(source, col, row, data, tiles, ground_snow);
        spoon::paint(source, col, row, data, tiles, ground_snow);
        if source.map.map_name == "MnStCloud" {
            st_cloud::paint(source, col, row, data, tiles, ground_snow);
        } else if source.map.map_name == "MnDuluth" {
            duluth::paint(source, col, row, data, tiles, ground_snow);
        }
        south_plazas::paint(source, col, row, data, tiles, ground_snow);
        moorhead::paint(source,col,row,data,tiles,ground_snow);
        station_hall::paint(source,col,row,data,tiles);
        residences::paint(source, col, row, data, tiles);
        world_art_north::paint(sources, source, col, row, west, north, data, tiles, ground_snow, frozen);
        if let Some(layout) = ely_layout {
            world_art_north::ely::paint(sources, source, layout, col, row, west, north, data, tiles, ground_snow);
        }
        // The classic furniture plans already include complete rugs and
        // thresholds. A second print clipped by collision leaves fragments.
        let name = source.map.map_name.as_str();
        if name == "MnIcemythServicePassage"
            || (name == "MnLeagueLobby" && source.map.attributes.width == 12)
            || name.starts_with("Mn")
                && (matches!(source.map.attributes.environment.as_deref(), Some("INDOOR" | "GATE"))
                    || name.ends_with("Lighthouse"))
                && !name.ends_with("Gym")
                && !name.starts_with("MnIce")
                && !matches!(
                    name,
                    "MnLeagueLobby" | "MnRyansHouse" | "MnMinneapolisDispatchOffice"
                        | "MnMinneapolisBattleClub" | "MnMothlightLodge" | "MnMothlightLoft"
                        | "MnMankatoPrairieLab" | "MnBrainerdRangerStation"
                        | "MnMinneapolisGrainExchange"
                )
        {
            continue;
        }
        let cave =
            cave_pixels::Style::room(&source.map.map_name, &source.map.attributes.tileset_name);
        minnesota_places::draw(&source.map.map_name, &mut |print| {
            if minnesota_places::seasonal_ground_inks(&print, ground_snow, false, false).is_none() {
                return;
            }
            // The League forecourt spans both door lanes and has a single
            // centered star. The old snow marker belongs to the west lane.
            if (source.map.map_name.as_str(), print.x, print.y) == ("MnEly", 25, 17) {
                return;
            }
            let left = col + print.x * 2;
            let top = row + print.y * 2;
            if left >= COLUMNS as i32
                || top >= ROWS as i32
                || left + print.art.first().map_or(0, |line| line.len() as i32 / 8) <= 0
                || top + print.art.len() as i32 / 8 <= 0
            {
                return;
            }
            let palette = cave.map_or_else(
                || {
                    let inks = if ground_snow {
                        minnesota_places::winter_vegetation_inks(&print).unwrap_or(print.inks)
                    } else { print.inks };
                    inks.map(|color| pigment(color, time))
                },
                cave_pixels::Style::floor_inks,
            );
            for (dy, strip) in print.art.chunks_exact(8).enumerate() {
                let y = print.y * 2 + dy as i32;
                let sy = row + y;
                if !(0..ROWS as i32).contains(&sy) || !(0..source.height).contains(&y) {
                    continue;
                }
                for dx in 0..strip[0].len() / 8 {
                    let x = print.x * 2 + dx as i32;
                    let sx = col + x;
                    if !(0..COLUMNS as i32).contains(&sx) || !(0..source.width).contains(&x) {
                        continue;
                    }
                    let (owner, _, _) = resolved_render_source_at(sources, west + sx, north + sy);
                    if !std::ptr::eq(owner, source) || !open_surface(source, x, y) {
                        continue;
                    }
                    // A native WATER cell can be solid winter ice (or a small
                    // rod hole). Keep the authored dock, path and grass marks;
                    // never stamp open-water lilies or ripples over its ice.
                    if frozen && crystal_core::northstar::winter_water::seasonal_basin(
                        &source.map.map_name, crystal_core::world::map::TilePosition::new(x.div_euclid(2) as i16,y.div_euclid(2) as i16))
                        && tileset_collision_tokens(source.tileset, source_block_at(source,x,y))
                        .and_then(|cells| cells.get(((y.rem_euclid(4)/2)*2 + x.rem_euclid(4)/2) as usize))
                        .is_some_and(|token| matches!(token.as_str(), "WATER" | "WATER_21" | "ICE" | "ICE_23" | "ICE_2B"))
                    {
                        continue;
                    }
                    let slot = sy as usize * COLUMNS + sx as usize;
                    if let Some(tile) = tiles.get_mut(slot) {
                        paint_tile(data, slot, tile, strip, dx * 8, &palette);
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, COLUMNS, paint_tile, pigment};

    #[test]
    fn sparse_inlay_preserves_the_surface_mask_and_updates_the_transition() {
        let mut data = vec![60; COLUMNS * 64 * 4];
        let mut tile = BattleTransitionTile {
            priority_from_row: None,
            indices: [0; 64],
            palette: [[60; 3]; 4],
        };
        let paint = |bytes: &mut [u8], tile: &mut BattleTransitionTile| {
            paint_tile(bytes, 1, tile, &["0......."; 8], 0, &[[180; 3]; 4]);
        };
        paint(&mut data, &mut tile);
        assert_eq!(data[32..40], [150, 150, 150, 60, 60, 60, 60, 60]);
        assert_eq!(tile.palette[usize::from(tile.indices[0])], [150; 3]);
        let first = data.clone();
        tile.priority_from_row = Some(0);
        paint(&mut data, &mut tile);
        tile.priority_from_row = None;
        tile.palette = [[0; 3]; 4];
        paint(&mut data, &mut tile);
        assert_eq!(data, first);
        assert!(pigment([180; 3], "nite")[0] < pigment([180; 3], "day")[0]);
    }
}
