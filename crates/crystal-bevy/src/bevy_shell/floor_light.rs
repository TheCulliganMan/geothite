//! Contact light on the walkable side of native walls and at the waterline.
//! Sample one movement square beyond the painted view so that a stationary
//! edge has identical shading as the camera slides across a map connection.

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, ResolvedRenderSource, building_pixels, resolved_render_source_at,
    tileset_collision_tokens,
};

const WIDTH: usize = CLASSIC_SCROLL_TILES_X as usize;
const HEIGHT: usize = CLASSIC_SCROLL_TILES_Y as usize;
// Two 8px tiles per movement square, an odd scroll phase, and both neighbours.
const STRIDE: usize = WIDTH / 2 + 3;
const ROWS: usize = HEIGHT / 2 + 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Other,
    Floor,
    Water,
    Solid,
}

fn surface(token: &str) -> Surface {
    match token {
        "FLOOR" => Surface::Floor,
        "WATER" => Surface::Water,
        "WALL" | "COUNTER" | "HEADBUTT_TREE" | "CUT_TREE" | "MART_SHELF" | "BOOKSHELF" | "TV"
        | "WINDOW" | "RADIO" | "TOWN_MAP" | "PC" => Surface::Solid,
        _ => Surface::Other,
    }
}

fn sample(source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> Surface {
    if !(0..source.width).contains(&x)
        || !(0..source.height).contains(&y)
        || source.art_key.time_of_day == "dark"
    {
        return Surface::Other;
    }
    let index = y as usize / 4 * source.map.attributes.width as usize + x as usize / 4;
    let quadrant = y as usize / 2 % 2 * 2 + x as usize / 2 % 2;
    source
        .map
        .blocks
        .get(index)
        .and_then(|&id| tileset_collision_tokens(source.tileset, id))
        .and_then(|cells| cells.get(quadrant))
        .map_or(Surface::Other, |kind| surface(kind))
}

pub(super) fn open_surface(source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> bool {
    matches!(sample(source, x, y), Surface::Floor | Surface::Water)
}

impl Surface {
    fn receives_from(self, neighbour: Self) -> bool {
        matches!(
            (self, neighbour),
            (Self::Floor | Self::Water, Self::Solid) | (Self::Water, Self::Floor)
        )
    }
}

// Each 8px tile touches just two sides of its movement square. Deepest
// contact falls on north and west edges. An outside corner has a short,
// rounded falloff instead of projecting a square shadow into open ground.
#[derive(Clone, Copy)]
struct Edge {
    west: bool,
    north: bool,
    side: bool,
    end: bool,
    corner: bool,
    water: bool,
}

impl Edge {
    fn strength(self, x: usize, y: usize) -> u16 {
        let u = if self.west { x } else { 7 - x };
        let v = if self.north { y } else { 7 - y };
        let fade = |d: usize, deep: bool| -> u16 {
            match (self.water, deep) {
                (true, _) => [63, 34, 14, 0, 0, 0, 0, 0][d],
                (_, true) => [52, 29, 14, 6, 0, 0, 0, 0][d],
                _ => [29, 11, 0, 0, 0, 0, 0, 0][d],
            }
        };
        let side = if self.side { fade(u, self.west) } else { 0 };
        let end = if self.end { fade(v, self.north) } else { 0 };
        if self.corner && !self.side && !self.end {
            return match u * u + v * v {
                0 => 32,
                1..=2 => 18,
                3..=5 => 8,
                _ => 0,
            };
        }
        side.max(end) + side.min(end) / 3
    }
}

fn shade(color: &mut [u8], strength: u16) {
    for (channel, value) in color.iter_mut().take(3).enumerate() {
        let gain = 256 - strength + strength * channel as u16 / 9;
        *value = ((u16::from(*value) * gain + 128) >> 8) as u8;
    }
}

fn finish(data: &mut [u8], slot: usize, tile: &mut BattleTransitionTile, edge: Edge) {
    // The battle flash keeps four colors and its original indices. Carry
    // the mean received light per ink to preserve the native silhouette.
    let mut shade_sum = [0_u16; 4];
    let mut counts = [0_u16; 4];
    for (i, &ink) in tile.indices.iter().enumerate() {
        let (x, y) = (i % 8, i / 8);
        let strength = edge.strength(x, y);
        counts[usize::from(ink)] += 1;
        if strength == 0 {
            continue;
        }
        let row = slot / WIDTH * 8 + y;
        let col = slot % WIDTH * 8 + x;
        let start = (row * WIDTH * 8 + col) * 4;
        shade(&mut data[start..start + 3], strength);
        shade_sum[usize::from(ink)] += strength;
    }
    for (i, color) in tile.palette.iter_mut().enumerate() {
        if let Some(mean) = shade_sum[i].checked_div(counts[i]) {
            shade(color, mean);
        }
    }
}

pub(super) fn paint(
    sources: &[ResolvedRenderSource<'_>],
    buildings: &building_pixels::Cache,
    start_x: i16,
    start_y: i16,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let west = i32::from(start_x) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let north = i32::from(start_y) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let mut cells = [Surface::Other; STRIDE * ROWS];
    for (i, cell) in cells.iter_mut().enumerate() {
        let x = (west.div_euclid(2) + (i % STRIDE) as i32 - 1) * 2;
        let y = (north.div_euclid(2) + (i / STRIDE) as i32 - 1) * 2;
        let (source, sx, sy) = resolved_render_source_at(sources, x, y);
        *cell = sample(source, sx, sy);
        // The collision box extends into the negative space beside each
        // roof. A second shadow here would outline that invisible box.
        if *cell == Surface::Solid && buildings.shades_ground(sources, source, sx, sy) {
            *cell = Surface::Other;
        }
    }
    for (slot, tile) in tiles.iter_mut().enumerate() {
        if tile.priority_from_row.is_some() {
            continue;
        }
        let x = slot % WIDTH + west.rem_euclid(2) as usize;
        let y = slot / WIDTH + north.rem_euclid(2) as usize;
        let i = (1 + y / 2) * STRIDE + 1 + x / 2;
        let center = cells[i];
        if !matches!(center, Surface::Floor | Surface::Water) {
            continue;
        }
        let west = x.is_multiple_of(2);
        let north = y.is_multiple_of(2);
        let next = if west { i - 1 } else { i + 1 };
        let row = |j| if north { j - STRIDE } else { j + STRIDE };
        let side = center.receives_from(cells[next]);
        let end = center.receives_from(cells[row(i)]);
        let corner = center.receives_from(cells[row(next)]);
        if side || end || corner {
            finish(
                data,
                slot,
                tile,
                Edge {
                    west,
                    north,
                    side,
                    end,
                    corner,
                    water: center == Surface::Water,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, Edge, Surface, WIDTH, finish, surface};

    #[test]
    fn rejected_tiles_cannot_cast_shadows_or_expose_hidden_routes() {
        for token in [
            "PIT",
            "WARP_PANEL",
            "TALL_GRASS",
            "ICE",
            "HOP_DOWN",
            "0x13",
            "DOOR",
        ] {
            assert!(surface(token) == Surface::Other);
            assert!(!Surface::Floor.receives_from(surface(token)));
            assert!(!surface(token).receives_from(Surface::Solid));
        }
        assert!(Surface::Water.receives_from(Surface::Floor));
        assert!(!Surface::Floor.receives_from(Surface::Water));
    }

    #[test]
    fn light_falls_off_toward_open_floor_and_preserves_alpha_and_indices() {
        let mut data = vec![192; WIDTH * 64 * 4];
        let mut tile = BattleTransitionTile {
            priority_from_row: None,
            indices: [1; 64],
            palette: [[192; 3]; 4],
        };
        let edge = Edge {
            west: true,
            north: true,
            side: false,
            end: true,
            corner: false,
            water: false,
        };
        finish(&mut data, 0, &mut tile, edge);
        let stride = WIDTH * 8 * 4;
        assert!(data[0] < data[stride] && data[stride] < data[stride * 2]);
        assert_eq!(data[stride * 4], 192);
        assert_eq!(data[3], 192);
        assert_eq!(data[32], 192);
        assert_eq!(tile.indices, [1; 64]);
        assert!(tile.palette[1][0] < 192);
        assert_eq!(tile.palette[0], [192; 3]);
        let corner = Edge {
            corner: true,
            end: false,
            ..edge
        };
        assert!(corner.strength(0, 0) > corner.strength(1, 1));
        assert_eq!(corner.strength(2, 2), 0);
    }
}
