//! Contact light along the waterline. On land the artwork supplies its own
//! shadows. A blocking square includes open ground around the silhouette.
//! Sample one movement square beyond the painted view so that a stationary
//! edge has identical shading as the camera slides across a map connection.

pub(super) mod shore;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, ResolvedRenderSource, building_pixels, resolved_render_source_at,
    source_block_at, tileset_collision_tokens,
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
    Shoal,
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

// Each 8px tile touches just two sides of its movement square.
// Outside corners have a short, rounded falloff into the water.
#[derive(Clone, Copy)]
struct Edge {
    west: bool,
    north: bool,
    side: bool,
    end: bool,
    corner: bool,
}

impl Edge {
    fn at(cells: &[Surface], x: usize, y: usize) -> Option<Self> {
        let i = (1 + y / 2) * STRIDE + 1 + x / 2;
        if cells[i] != Surface::Water {
            return None;
        }
        let west = x.is_multiple_of(2);
        let north = y.is_multiple_of(2);
        let next = if west { i - 1 } else { i + 1 };
        let row = |j| if north { j - STRIDE } else { j + STRIDE };
        let bank = |j: usize| matches!(cells[j], Surface::Floor | Surface::Solid);
        let side = bank(next);
        let end = bank(row(i));
        let corner = bank(row(next));
        (side || end || corner).then_some(Self {
            west,
            north,
            side,
            end,
            corner,
        })
    }

    fn strength(self, x: usize, y: usize) -> u16 {
        let u = if self.west { x } else { 7 - x };
        let v = if self.north { y } else { 7 - y };
        let fade = [63, 34, 14, 0, 0, 0, 0, 0];
        let side = if self.side { fade[u] } else { 0 };
        let end = if self.end { fade[v] } else { 0 };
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

    // The bank's reflection falls further into the water on the south
    // side of a bank. Break the rim into short strokes along the shore.
    fn reflection(self, [sx, sy]: [i32; 2], x: usize, y: usize) -> (u16, bool) {
        const WRINKLE: [usize; 24] = [
            0, 0, 0, 1, 1, 1, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1, 1, 0,
        ];
        let across = (sx * 8 + x as i32).rem_euclid(24) as usize;
        let along = (sy * 8 + y as i32).rem_euclid(24) as usize;
        let u = if self.west { x } else { 7 - x };
        let v = if self.north { y } else { 7 - y };
        let side = 3 + WRINKLE[along];
        let end = 3 + WRINKLE[across] + usize::from(self.north);
        let reach = |distance: usize, depth: usize| {
            [0, 11, 17, 22, 25, 28, 31][depth.saturating_sub(distance)]
        };
        let shadow = (if self.side { reach(u, side) } else { 0 })
            .max(if self.end { reach(v, end) } else { 0 });
        let rim = (self.side && u == side && matches!(along, 3..=4 | 12 | 20..=21))
            || (self.end && v == end && matches!(across, 0..=2 | 6..=7 | 13..=15 | 17));
        (shadow, rim && shadow == 0)
    }
}

fn shade(color: &mut [u8], strength: u16) {
    for (channel, value) in color.iter_mut().take(3).enumerate() {
        let gain = 256 - strength + strength * channel as u16 / 9;
        *value = ((u16::from(*value) * gain + 128) >> 8) as u8;
    }
}

fn finish(
    data: &mut [u8],
    slot: usize,
    tile: &mut BattleTransitionTile,
    edge: Edge,
    bank: Option<[i32; 2]>,
) {
    // The battle flash keeps four colors and its original indices. Carry
    // the mean received light per ink to preserve the native silhouette.
    let mut shade_sum = [0_u16; 4];
    let mut counts = [0_u16; 4];
    for (i, &ink) in tile.indices.iter().enumerate() {
        let (x, y) = (i % 8, i / 8);
        let (extra, rim) = bank.map_or((0, false), |origin| edge.reflection(origin, x, y));
        let strength = edge.strength(x, y) + extra;
        counts[usize::from(ink)] += 1;
        if strength == 0 && !rim {
            continue;
        }
        let row = slot / WIDTH * 8 + y;
        let col = slot % WIDTH * 8 + x;
        let start = (row * WIDTH * 8 + col) * 4;
        let pixel = &mut data[start..start + 3];
        shade(pixel, strength);
        if rim {
            for (value, sky) in pixel.iter_mut().zip(tile.palette[0]) {
                *value = ((u16::from(*value) * 5 + u16::from(sky) * 3 + 4) / 8) as u8;
            }
        }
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
    banks: &[Option<shore::Bank<'_>>],
) {
    let west = i32::from(start_x) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let north = i32::from(start_y) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let mut cells = [Surface::Other; STRIDE * ROWS];
    for (i, cell) in cells.iter_mut().enumerate() {
        let x = (west.div_euclid(2) + (i % STRIDE) as i32 - 1) * 2;
        let y = (north.div_euclid(2) + (i / STRIDE) as i32 - 1) * 2;
        let (source, sx, sy) = resolved_render_source_at(sources, x, y);
        *cell = if source.map.map_name.starts_with("Mn")
            && matches!(source.map.attributes.environment.as_deref(), Some("TOWN" | "ROUTE" | "FOREST"))
        {
            // Resolve across connected rooms before sampling the actual
            // border drawing. Buoys, falls and bridge lanes stay in the water.
            let quadrant = (sy.rem_euclid(4) / 2 * 2 + sx.rem_euclid(4) / 2) as usize;
            let block = source_block_at(source, sx, sy);
            match tileset_collision_tokens(source.tileset, block)
                .and_then(|row| row.get(quadrant))
                .map(String::as_str)
            {
                Some("WALL") if crystal_core::northstar::trestles::rail_at(
                    &source.map.map_name, &source.tileset.tileset_id, sx, sy, block,
                ) => Surface::Other,
                Some("BUOY") => Surface::Shoal,
                Some("TALL_GRASS") => Surface::Floor,
                Some("UP_WALL" | "HOP_DOWN_RIGHT" | "HOP_RIGHT") => Surface::Solid,
                Some(token) => surface(token),
                None => Surface::Other,
            }
        } else {
            sample(source, sx, sy)
        };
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
        if cells[i] == Surface::Shoal && let Some(shore) = banks[slot] {
            let (_, sx, sy) = resolved_render_source_at(
                sources,
                west + (slot % WIDTH) as i32,
                north + (slot / WIDTH) as i32,
            );
            let open = [i - STRIDE, i + 1, i + STRIDE, i - 1]
                .map(|j| cells[j] == Surface::Water);
            shore.shoal(data, slot, tile, open, [sx, sy]);
            continue;
        }
        if let Some(edge) = Edge::at(&cells, x, y) {
            let (source, sx, sy) = resolved_render_source_at(
                sources,
                west + (slot % WIDTH) as i32,
                north + (slot / WIDTH) as i32,
            );
            let bank = (source.map.map_name.starts_with("Mn")
                && matches!(
                    source.map.attributes.environment.as_deref(),
                    Some("TOWN" | "ROUTE" | "FOREST")
                ))
            .then_some([sx, sy]);
            finish(data, slot, tile, edge, bank);
            if let Some(shore) = banks[slot] {
                let side = cells[if edge.west { i - 1 } else { i + 1 }];
                let end = cells[if edge.north { i - STRIDE } else { i + STRIDE }];
                shore.paint(data, slot, tile, edge, [side, end], [sx, sy]);
            }
        }
    }
}

// Independent exact source topology for the two exposed WATER strips on
// Itasca's north/south cedar crossing. Its adjoining dry floor receives a
// real snowy gravel bevel and reflected contact light after pressure ice.
// Reproduce the two compositor passes, not a four-pigment-only count.
#[cfg(test)]
pub(super) fn itasca_frozen_bridge_end_proof(sx:i32,sy:i32,night:bool,rock:&[u8;64])->[[u8;3];64]{
    assert!((44..48).contains(&sx)&&matches!(sy,48|49|54|55));
    let palette=if night{[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]}
        else{[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]};
    let indices=std::array::from_fn(|i|{
        let (x,y)=(sx*8+(i%8)as i32,sy*8+(i/8)as i32);
        let base=super::minnesota_field_ink::lake_ice_pixel([x,y],night);
        let mut ink=palette.iter().position(|&p|p==base).unwrap()as u8;
        let (u,v)=(x.rem_euclid(16),y.rem_euclid(16));
        // The raw deck is dry for the preceding pressure-ice bevel but
        // the contact-light pass below treats its native bridge role as Other.
        let sides=[sy>=54,sx>=46,sy<50,sx<46];
        for (side,d) in [v,15-u,15-v,u].into_iter().enumerate(){
            if !sides[side]{continue;}
            let along=if side%2==0{x}else{y};
            let ridge=[1,1,2,3,3,2,1,0][along.div_euclid(3).rem_euclid(8)as usize];
            if d==ridge+2&&along.rem_euclid(19)<13{ink=2;}
            else if d<=ridge+1&&along.rem_euclid(7)>2{ink=1;}
        }
        ink
    });
    let mut tile=BattleTransitionTile{indices,palette,priority_from_row:None};
    let mut data=vec![255;WIDTH*8*8*4];
    for(i,&ink)in tile.indices.iter().enumerate(){
        let at=((i/8)*WIDTH*8+i%8)*4;
        data[at..at+3].copy_from_slice(&palette[ink as usize]);
    }
    if sx==44||sx==47{
        let edge=Edge{west:sx==44,north:sy%2==0,side:true,end:false,corner:true};
        finish(&mut data,0,&mut tile,edge,Some([sx,sy]));
        shore::Bank::itasca_frozen_bank_proof(rock,night).paint(&mut data,0,&mut tile,edge,
            [Surface::Floor,Surface::Other],[sx,sy]);
    }
    std::array::from_fn(|i|{
        let at=((i/8)*WIDTH*8+i%8)*4;
        data[at..at+3].try_into().unwrap()
    })
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, Edge, ROWS, STRIDE, Surface, WIDTH, finish, surface};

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
            let mut cells = [surface(token); STRIDE * ROWS];
            cells[STRIDE + 1] = Surface::Water;
            assert!(Edge::at(&cells, 0, 0).is_none());
        }
    }

    #[test]
    fn collision_boxes_never_outline_floor_or_grass() {
        for token in ["WALL", "HEADBUTT_TREE", "COUNTER", "BOOKSHELF", "FLOOR"] {
            let mut cells = [surface(token); STRIDE * ROWS];
            for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                cells[STRIDE + 1] = Surface::Floor;
                assert!(Edge::at(&cells, x, y).is_none(), "{token} on land");
                cells[STRIDE + 1] = Surface::Water;
                assert!(Edge::at(&cells, x, y).is_some(), "{token} at waterline");
            }
        }
    }

    #[test]
    fn light_falls_off_toward_open_water_and_preserves_alpha_and_indices() {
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
        };
        finish(&mut data, 0, &mut tile, edge, None);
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
