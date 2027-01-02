//! Match woodland and the trails between stands on both sides of an
//! outdoor connection, even when looking back into the previous map.

use crystal_render_api::woodland::{self, Join};

use super::super::grove::regional::{self, Stand};
use super::super::landscape::Light;
use super::super::{
    Palette, prairie, regional_canopies, regional_trails, understory, winter, world_art_south,
};
use super::{
    BattleTransitionTile, Field, H, Point, ResolvedRenderSource, TilesetArt, W, Window,
    building_pixels, resolved_render_source_at, tileset_collision_tokens,
};

const DEPTH: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cover {
    Trees,
    Trail,
}

struct Strip {
    pair: [usize; 2],
    depth: Vec<Option<(Cover, i32)>>,
}

#[derive(Default)]
pub(super) struct Edges(Vec<Strip>);

impl Edges {
    // Each source arrives with its own tileset. Keep only the depth of
    // uninterrupted cover on the first side until its partner is bound.
    pub(super) fn bind(
        &mut self,
        sources: &[ResolvedRenderSource<'_>],
        source: &ResolvedRenderSource<'_>,
        window: Window,
        art: &TilesetArt,
        plants: &understory::Plants,
        viewport: &[BattleTransitionTile],
        buildings: &building_pixels::Cache,
        light: Light,
        snow: bool,
        data: &mut [u8],
    ) {
        let Some(index) = sources.iter().position(|s| std::ptr::eq(s, source)) else { return };
        let field = Field { map: source.map, tileset: source.tileset };
        let bank = field.tileset.tileset_id.as_str();
        let surfaces = std::cell::LazyCell::new(|| {
            winter::surfaces(bank, &source.art_key.time_of_day, &art.transition_tiles)
        });
        let cover = |[x, y]: Point| {
            let (u, v) = ((x - source.origin_x) / 2, (y - source.origin_y) / 2);
            let block = field.block(u, v)?;
            let roles = tileset_collision_tokens(field.tileset, block)?;
            if !std::ptr::eq(source, resolved_render_source_at(sources, x, y).0)
                || field.reserved(u, v)
            {
                return None;
            }
            let start = usize::from(block) * 16;
            let glyphs = art.metatile_layout.get(start..start + 16)?;
            let q = ((v & 1) * 8 + (u & 1) * 2) as usize;
            let quad = [0, 1, 4, 5].map(|i| glyphs[q + i]);
            let kind = if !snow
                && field.cell(u, v) == Some("FLOOR")
                && regional_trails::crossing(&field.map.map_name, bank, quad, &art.transition_tiles)
            {
                Cover::Trail
            } else if roles.iter().map(String::as_str).eq(["WALL"; 4])
                && (plants.woodland(block)
                    || regional_canopies::crown_quadrant(bank, "WALL", quad)
                    || regional_canopies::recipe(bank, roles, glyphs)
                    || world_art_south::forest_recipe(bank, block, glyphs)
                    || glyphs.iter().all(|&g| {
                        let i = usize::from(g);
                        if bank == "mn_prairie_kanto" {
                            art.transition_tiles.get(i).is_some_and(|t| prairie::surface(i, t).tree())
                        } else {
                            surfaces.get(i).is_some_and(|s| s.tree())
                        }
                    }))
            {
                Cover::Trees
            } else {
                return None;
            };
            for dy in 0..2 {
                for dx in 0..2 {
                    if let Some(offset) = window.offset((x + dx) * 8, (y + dy) * 8) {
                        let i = offset / 4 / W as usize / 8 * (W as usize / 8)
                            + offset / 4 % W as usize / 8;
                        if buildings.covers(i) || viewport[i].priority_from_row.is_some() {
                            return None;
                        }
                    }
                }
            }
            Some(kind)
        };

        for (other_index, other) in sources.iter().enumerate() {
            if index == other_index || !other.map.map_name.starts_with("Mn") {
                continue;
            }
            let maps = [source, other];
            let Some(join) = Join::between(
                maps.map(|m| [m.origin_x, m.origin_y]),
                maps.map(|m| [m.width, m.height]),
            ) else { continue };
            let axis = join.axis;
            let along = 1 - axis;
            let origin = [window.left, window.top];
            let extent = [W, H];
            let line = join.start[axis] * 8 - origin[axis];
            if !(-DEPTH * 16..extent[axis] + DEPTH * 16).contains(&line) {
                continue;
            }
            let link = |a: usize, b: usize, direction: &str| {
                maps[a].map.attributes.connections.iter().any(|c| {
                    c.target_map == maps[b].map.map_name && c.direction.eq_ignore_ascii_case(direction)
                        && c.offset * 4 == [maps[b].origin_x - maps[a].origin_x,
                            maps[b].origin_y - maps[a].origin_y][along]
                })
            };
            let first = join.first;
            let second = 1 - first;
            if !link(first, second, ["east", "south"][axis])
                || !link(second, first, ["west", "north"][axis])
            {
                continue;
            }
            let low = (origin[along] - join.start[along] * 8).div_euclid(16);
            let from = (low - 1).max(0);
            let to = (low + extent[along] / 16 + 3).min(join.length / 2);
            if from >= to {
                continue;
            }
            let depth = (from..to).map(|row| {
                let at = |d| {
                    let across = if first == 0 { -2 - d * 2 } else { d * 2 };
                    cover(join.point(across, row * 2))
                };
                let kind = at(0)?;
                let count = 1 + (1..DEPTH).take_while(|&d| at(d) == Some(kind)).count() as i32;
                Some((kind, count))
            }).collect::<Vec<_>>();
            let pair = [index.min(other_index), index.max(other_index)];
            let Some(i) = self.0.iter().position(|s| s.pair == pair) else {
                self.0.push(Strip { pair, depth });
                continue;
            };
            let previous = self.0.swap_remove(i);
            let stands = [first, second].map(|i| {
                let map = maps[i].map;
                regional_canopies::stand_for(&map.map_name, map.attributes.environment.as_deref().unwrap_or(""))
            });
            let seed = join.seed(maps.map(|s| s.map.map_name.as_str()));
            let palette = light.illuminate(shared_inks(stands, snow));
            let tones = palette.map(|rgb| brightness(&rgb));
            let harbor = maps.iter().any(|s| s.map.map_name == "MnGrandMarais");
            for (i, (a, b)) in depth.into_iter().zip(previous.depth).enumerate() {
                let (Some((kind, a)), Some((other_kind, b))) = (a, b) else { continue };
                if kind != other_kind {
                    continue;
                }
                let row = from + i as i32;
                let depths = if first == 0 { [a, b] } else { [b, a] };
                match kind {
                    Cover::Trees => paint_row(
                        window, join, row, depths, seed, stands, palette, tones, snow, harbor, data,
                    ),
                    Cover::Trail => blend_trail(window, join, row, depths, seed, data),
                }
            }
        }
    }
}

// Shift the base tint without copying pebbles or other details from the
// neighboring path. Only the two matched strips of open sand participate.
fn blend_trail(
    window: Window,
    join: Join,
    row: i32,
    depths: [i32; 2],
    seed: u32,
    data: &mut [u8],
) {
    let base = join.point(0, row * 2).map(|v| v * 8);
    let at = |across: i32, along: i32| {
        let mut p = base;
        p[join.axis] += across;
        p[1 - join.axis] += along;
        window.offset(p[0], p[1])
    };
    // Sand is the lightest common ink. Sample a patch on each side so
    // one band of darker pebbles cannot tint an entire walking square.
    let sand = |side: i32| {
        let mut samples = [[0; 3]; 25];
        for (i, color) in samples.iter_mut().enumerate() {
            let distance = 2 + i as i32 / 5 * 2;
            let across = if side == 0 { -1 - distance } else { distance };
            let s = at(across, 2 + i as i32 % 5 * 3)?;
            color.copy_from_slice(&data[s..s + 3]);
        }
        let (_, base, _) = samples.select_nth_unstable_by_key(18, |rgb| brightness(rgb));
        Some(*base)
    };
    let (Some(a), Some(b)) = (sand(0), sand(1)) else { return };
    if a == b {
        return;
    }
    for side in 0..2 {
        let reach = (depths[side] * 16).min(36);
        for distance in 0..reach {
            let across = if side == 0 { -1 - distance } else { distance };
            for along in 0..16 {
                let Some(offset) = at(across, along) else { continue };
                let grain = woodland::variation(seed, across.div_euclid(2), row * 8 + along / 2);
                let d = (distance + (grain % 7) as i32 - 3).clamp(0, reach);
                let weight = (reach - d) * 128 / reach;
                for k in 0..3 {
                    let delta = i32::from(b[k]) - i32::from(a[k]);
                    let shift = if side == 0 { delta } else { -delta };
                    let value = i32::from(data[offset + k]) + shift * weight / 256;
                    data[offset + k] = value.clamp(0, 255) as u8;
                }
            }
        }
    }
}

fn shared_inks(stands: [Stand; 2], snow: bool) -> Palette {
    if snow {
        return [[236, 247, 254], [181, 219, 234], [80, 140, 148], [40, 78, 96]];
    }
    let [a, b] = stands.map(Stand::inks);
    std::array::from_fn(|i| std::array::from_fn(|c| a[i][c].midpoint(b[i][c])))
}

fn brightness(rgb: &[u8]) -> u16 {
    u16::from(rgb[0]) + 2 * u16::from(rgb[1]) + u16::from(rgb[2])
}

fn paint_row(
    window: Window,
    join: Join,
    row: i32,
    [left, right]: [i32; 2],
    seed: u32,
    stands: [Stand; 2],
    palette: Palette,
    tones: [u16; 4],
    snow: bool,
    harbor: bool,
    data: &mut [u8],
) {
    let local = woodland::variation(seed, 0, row);
    let group = woodland::variation(seed, 1, row / 3);
    let stand = stands[((group ^ (local >> 3)) & 1) as usize];
    let crown = regional::edge_crown(stand, local, snow);
    let sapling = regional::edge_crown(stands[0], group, snow);
    let size = 12 + (local % 5) as i32;
    let center = (local >> 8) as i32 % 9 - 4;
    let reach = 38 + (group % 17) as i32;
    let base = join.point(0, row * 2).map(|v| v * 8);
    for across in -left * 16..right * 16 {
        let distance = if across < 0 { -across - 1 } else { across };
        if distance >= reach {
            continue;
        }
        let end = 16 * if across < 0 { left } else { right };
        let fade = (end - distance - 1).min(10);
        for along in 0..16 {
            let mut p = base;
            p[join.axis] += across;
            p[1 - join.axis] += along;
            let Some(offset) = window.offset(p[0], p[1]) else { continue };
            // Regional trees can reveal turf where the original tile had
            // a solid canopy. Match the painted light and shadow so those
            // clearings stay open, even on short stands beside a trail.
            let pixel = &mut data[offset..offset + 3];
            let light = brightness(pixel);
            let mut shade = 0;
            for i in 1..4 {
                if tones[i].abs_diff(light) < tones[shade].abs_diff(light) {
                    shade = i;
                }
            }
            // The harbor's airy street trees meet the solid cedar stand.
            // Broken patches of shade around the roots close the bright
            // strip of turf without filling the whole town-side clearing.
            let mut weight = (reach - distance) * 18 * fade / reach;
            if harbor && !snow && shade == 0 {
                let grain = woodland::variation(local, across.div_euclid(3), along / 3);
                let margin = 12 + (grain % 6) as i32;
                weight = weight * (margin - distance).max(0) / margin;
                shade = 2;
            }
            let weight = weight as u16;
            for (channel, &target) in pixel.iter_mut().zip(&palette[shade]) {
                *channel = ((u16::from(*channel) * (256 - weight)
                    + u16::from(target) * weight + 128) >> 8) as u8;
            }
            // Interlock the silhouettes. Both sides read the same upright
            // crown, even across a north/south join or a staggered route.
            let mut stamp = |tree: &[&[u8; 16]; 16], a: i32, b: i32, width: i32| {
                if (0..width).contains(&a) && (0..width).contains(&b) {
                    let [u, v] = if join.axis == 0 { [a, b] } else { [b, a] };
                    let mark = tree[(v * 16 / width) as usize][(u * 16 / width) as usize];
                    if mark != b'.' {
                        pixel.copy_from_slice(&palette[usize::from(mark - b'0')]);
                    }
                }
            };
            if harbor && local % 3 != 0 {
                stamp(sapling, across - 4 + (group % 6) as i32, along - (local % 4) as i32, 12);
            }
            if local % 5 != 0 {
                stamp(crown, across - center + size / 2, along - (16 - size), size);
            }
        }
    }
}
