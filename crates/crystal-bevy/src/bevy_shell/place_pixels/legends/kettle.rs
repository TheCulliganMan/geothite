//! Devil's Kettle is a split river, not an illustration pasted over a room.
//! Every painted 8px tile is authenticated against the native collision role.
//! The two channels and the bluff follow the existing 20x18 coastal map.
use std::sync::OnceLock;

use super::{ResolvedRenderSource, Tile};
use crate::bevy_shell::tileset_collision_tokens;

mod trail;

type Pixel = [u8; 4];
const CLEAR: Pixel = [0; 4];

/// Bind each drawing to both live warp lanes and the walkable shape of
/// its approach. A changed or older trail keeps its native ground.
pub(super) fn trail_tiles(source: &ResolvedRenderSource<'_>, snow: bool) -> &'static [Tile] {
    static CEDAR: [OnceLock<Vec<Tile>>;2] = [const { OnceLock::new() };2];
    static KETTLE: [OnceLock<Vec<Tile>>;2] = [const { OnceLock::new() };2];
    let map = source.map;
    let warp = |x, y, target: &str| {
        map.events
            .warps
            .iter()
            .any(|w| w.x == x && w.y == y && w.target_map == target)
    };
    let block = |x: usize, y: usize, floor: bool| {
        let Some(&id) = map.blocks.get(y * usize::from(map.attributes.width) + x) else {
            return false;
        };
        let role = if floor { "FLOOR" } else { "WALL" };
        tileset_collision_tokens(source.tileset, id)
            .is_some_and(|cells| cells.len() == 4 && cells.iter().all(|s| s == role))
    };
    match (map.map_name.as_str(), map.attributes.width, map.attributes.height) {
        ("MnMaraisCedarApproach", 25, 12)
            if [12, 13].iter().all(|&x| warp(x, 4, "MN_DEVILS_KETTLE"))
                && (0..5).all(|y| {
                    (4..9).all(|x| block(x, y, (x == 6 && y >= 2) || (x == 7 && y == 4)))
                }) =>
        {
            CEDAR[usize::from(snow)].get_or_init(||trail::cedar(snow))
        }
        ("MnDevilsKettle", 20, 18)
            if [32, 33].iter().all(|&y| warp(28, y, "MN_MARAIS_CEDAR_APPROACH"))
                && (15..18).all(|y| (11..15).all(|x| block(x, y, x == 14 && y < 17))) =>
        {
            KETTLE[usize::from(snow)].get_or_init(||trail::return_path(snow))
        }
        _ => &[],
    }
}

#[derive(Clone, Copy)]
pub(super) enum Guard {
    Bedrock,
    Falls,
    Water,
}

impl Guard {
    pub(super) fn accepts(self, source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> bool {
        let stride = i32::from(source.map.attributes.width);
        let Some(block) = source
            .map
            .blocks
            .get((y / 4 * stride + x / 4) as usize)
            .copied()
        else {
            return false;
        };
        let q = (y % 4 / 2 * 2 + x % 4 / 2) as usize;
        let Some(cells) = tileset_collision_tokens(source.tileset, block) else {
            return false;
        };
        let Some(role) = cells.get(q).map(String::as_str) else {
            return false;
        };
        match self {
            Self::Bedrock => source.map.map_name == "MnDevilsKettle" && source.tileset.tileset_id == "mn_north_shore"
                && role == "WALL" && matches!(block, 0x0a | 0x89..=0x8c),
            Self::Falls => role == "WATERFALL",
            Self::Water => role == "WATER",
        }
    }
}

// Deliberately authored bedrock joins: the short vertical spine divides the
// falls; the enclosing low walls guide the visible stair path to the overlook.
// These are metatile anchors only. A mismatched future map never inherits ink.
const BEDROCK: [&str; 18] = [
    "....................",
    "...#####............",
    "..##..#..##.........",
    "..#...#...##........",
    "..#...#....##.......",
    "..#...#.....##......",
    "..#..........#......",
    "..#........#.#......",
    "..#.......##.####...",
    "..#.#####....##..#..",
    "..#.....###.####..#.",
    "..####....#.........",
    ".....###..###.......",
    ".....###............",
    ".......#######......",
    ".............#......",
    ".............#......",
    "....................",
];

fn ink(rgb: u32, opacity: u8) -> Pixel {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, opacity]
}

fn rock_at(x: i32, y: i32) -> bool {
    y >= 0
        && x >= 0
        && BEDROCK
            .get(y as usize)
            .and_then(|row| row.as_bytes().get(x as usize))
            == Some(&b'#')
}

// Coarse angular rock plates have offset, continuous fractures rather than
// a tiled brick pattern. The dividing basalt spine has longer vertical joints.
fn facet(x: i32, y: i32, spine: bool) -> u32 {
    let (w, h) = if spine { (9, 27) } else { (15, 19) };
    let (gx, gy) = (x / w, y / h);
    let mut nearest = i32::MAX;
    let mut second = i32::MAX;
    let mut offset = (0, 0, 0);
    for j in gy - 1..=gy + 1 {
        for i in gx - 1..=gx + 1 {
            let seed = (i * 31 + j * 73 + i * j * 11).rem_euclid(97);
            let cx = i * w + 3 + seed.rem_euclid(w - 5);
            let cy = j * h + 3 + (seed * 7).rem_euclid(h - 5);
            let (dx, dy) = (x - cx, y - cy);
            let d = dx * dx * h + dy * dy * w;
            if d < nearest {
                second = nearest;
                nearest = d;
                offset = (dx, dy, seed);
            } else if d < second {
                second = d;
            }
        }
    }
    let (dx, dy, seed) = offset;
    if second - nearest < 140 {
        return if spine { 0x454f50 } else { 0x746655 };
    }
    let face = if spine {
        [0x505d60, 0x687574, 0x87918a, 0x9da69b]
    } else if seed % 3 == 0 {
        [0x786a58, 0xa6997b, 0xc2ad8c, 0xdcc7a0]
    } else {
        [0x6c6555, 0x928774, 0xb6a78c, 0xd3c1a0]
    };
    if dy < -4 && dx <= 2 {
        face[3]
    } else if dx < -2 || dy < -1 {
        face[2]
    } else if dx > w / 3 || dy > h / 3 {
        face[0]
    } else {
        face[1]
    }
}

fn rock(x: i32, y: i32, snow: bool) -> Pixel {
    let (bx, by) = (x / 32, y / 32);
    let (u, v) = (x % 32, y % 32);
    let (north, south, west, east) = (
        rock_at(bx, by - 1),
        rock_at(bx, by + 1),
        rock_at(bx - 1, by),
        rock_at(bx + 1, by),
    );
    // Small stepped corners preserve authentic adjacent ground pixels.
    let cut = 2 + (bx * 3 + by * 5).rem_euclid(4);
    if !north && (!west && u + v < cut || !east && 31 - u + v < cut)
        || !south && (!west && u + 31 - v < cut || !east && 62 - u - v < cut)
    {
        return CLEAR;
    }
    let top = 2 + (x / 6 + by).rem_euclid(4);
    let foot = 26 + (x / 9 + by).rem_euclid(3);
    let spine = bx == 6 && by <= 5;
    let color =
        if !north && v == 0 || (!west && u == 0) || (!east && u == 31) || (!south && v == 31) {
            0x595347
        } else if !north && v <= top {
            if (x / 4 + by * 3).rem_euclid(9) < 3 && v < 4 {
                0x74845b
            } else if v == 1 {
                0xc7b690
            } else {
                facet(x, y - 4, spine)
            }
        } else if !south && v >= foot {
            if v == foot { 0x8e816d } else { 0x716858 }
        } else {
            facet(x, y, spine)
        };
    if !snow { return ink(color,255); }
    // Keep the original angular plate seams and silhouette. The front of
    // each mineral plate is cool stone; only a true upper face and the
    // exposed canyon crown carries deposited powder. Wet spine remains dark.
    let snowy=if !north && v<=top && v>0 {
        if v<=2+(x.div_euclid(5)+by).rem_euclid(3) {0xe4f0f3} else {0xbbd0d8}
    } else { match color {
        0x595347 | 0x746655 | 0x454f50 => 0x505d65,
        0x74845b => 0xc0d6dd,
        0xc7b690 => 0xe4f0f3,
        0x8e816d => 0x8296a0,
        0x716858 => 0x63747b,
        0xdcc7a0 | 0xd3c1a0 => if (x.div_euclid(7)+y.div_euclid(5)).rem_euclid(7)<5 {0xd6e6e9} else {0xaebfc6},
        0xc2ad8c | 0xb6a78c => 0xa1b4bb,
        0xa6997b | 0x928774 => 0x879ba3,
        0x786a58 | 0x6c6555 => 0x677c86,
        0x9da69b if spine => 0x9eb8c4,
        0x87918a if spine => 0x78939f,
        0x687574 if spine => 0x587481,
        0x505d60 if spine => 0x415764,
        _=>color,
    }};
    ink(snowy,255)
}

// Smooth directional lines, broad shadowed sheets, and broken white lips.
// Exactly the two native 64px x 64px waterfall blocks can receive these.
fn falls(x: i32, y: i32) -> Pixel {
    let u = if x < 192 { x - 128 } else { x - 224 };
    let v = y - 96;
    let lane = u / 2;
    let wave = (v + lane * 11 + lane * lane / 5).rem_euclid(23);
    let rim = u <= 2 + (v / 8 % 3) || u >= 61 - (v / 9 % 3);
    if rim && (u % 7 == 0 || (v + u) % 9 < 3) || v < (u / 5 % 3) {
        return CLEAR;
    }
    let color = if v == 0 {
        0x265d83
    } else if v <= 3 + (u / 5 % 3) {
        if rim { 0x69b7c9 } else { 0xd2eeeb }
    } else if v >= 59 + (u / 7 % 3) {
        if wave < 13 { 0xdbeee9 } else { 0x9ad8d6 }
    } else if rim {
        0x285e7b
    } else if u % 2 == 0 && wave < 13 {
        0xbbebec
    } else if u % 4 <= 1 {
        0x83cbdc
    } else if lane % 5 == 2 {
        0x4f9cb8
    } else if wave <= 6 {
        0x5fb1cd
    } else {
        0x3987ae
    };
    ink(color, if rim { 175 } else { 255 })
}

fn water(x: i32, y: i32) -> Pixel {
    // Foam fans outward only onto native water below each fall. Left foam
    // crosses the shadow of the kettle, visibly linking the fall to its hole.
    for c in [160, 256] {
        let dx = (x - c).abs();
        if (159..=174).contains(&y) && dx <= 34 - (y - 159) / 3 {
            let v = y - 159;
            if (x / 2 + v * 2).rem_euclid(9) < 3 || v < 5 {
                return ink(if v < 4 { 0xdbeee9 } else { 0x9bd4d8 }, (218 - v * 9) as u8);
            }
        }
    }
    // The left plunge is an uneven, shadowed bedrock pothole with a wet lip.
    // Leave broken edges and reflection streaks, never a perfect dark disk.
    let dy = y - 188;
    let dx = x - (159 + (dy / 7).rem_euclid(4));
    let radius = dx * dx * 24 * 24 + dy * dy * 28 * 28;
    let boundary = 28 * 28 * 24 * 24;
    let edge = radius * 100 / boundary + (dx / 5 + dy / 7).rem_euclid(11) - 5;
    if edge < 100 && y >= 162 {
        let color = if edge < 43 {
            if dy < 0 { 0x1f3d57 } else { 0x2b5067 }
        } else if edge < 69 {
            0x37657b
        } else if edge < 87 {
            if dy > 1 { 0x4b788a } else { 0x36586a }
        } else if (dx / 5 + dy / 6).rem_euclid(7) < 4 {
            0x678992
        } else {
            return CLEAR;
        };
        if dy > 4 && (y + x / 5).rem_euclid(13) == 0 && dx.abs() < 18 && x.rem_euclid(17) < 8 {
            return ink(0x8eb9c4, 136);
        }
        return ink(color, if edge < 69 { 228 } else { 174 });
    }
    if (224..288).contains(&x) && (176..273).contains(&y) {
        let flow = (y + (x / 8 % 4) * 3).rem_euclid(19);
        if flow < 2 && (x + (y / 19) * 7).rem_euclid(23) < 12 {
            return ink(0xadd9de, 143);
        }
    }
    CLEAR
}

fn tile(x: i32, y: i32, guard: Guard, paint: impl Fn(i32, i32) -> Pixel) -> Option<Tile> {
    let pixels = std::array::from_fn(|i| paint(x * 8 + i as i32 % 8, y * 8 + i as i32 / 8));
    pixels.iter().any(|p| p[3] != 0).then_some(Tile {
        x,
        y,
        pixels,
        guard: Some(guard),
    })
}

pub(super) fn tiles(snow: bool) -> Vec<Tile> {
    let mut result = Vec::new();
    for by in 0..18 {
        for bx in 0..20 {
            if !rock_at(bx, by) {
                continue;
            }
            for y in by * 4..by * 4 + 4 {
                for x in bx * 4..bx * 4 + 4 {
                    result.extend(tile(x, y, Guard::Bedrock, |x,y|rock(x,y,snow)));
                }
            }
        }
    }
    for y in 12..20 {
        for x in (16..24).chain(28..36) {
            result.extend(tile(x, y, Guard::Falls, falls));
        }
    }
    for y in 19..35 {
        for x in 15..38 {
            result.extend(tile(x, y, Guard::Water, water));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_channels_and_no_painted_sky_or_approach() {
        let art = tiles(false);
        assert!(
            art.iter()
                .filter(|t| matches!(t.guard, Some(Guard::Falls)))
                .all(|t| {
                    (12..20).contains(&t.y) && ((16..24).contains(&t.x) || (28..36).contains(&t.x))
                })
        );
        assert!(!art.iter().any(|t| t.x == 42 && t.y == 24));
        assert!(!art.iter().any(|t| t.x == 60 && t.y == 64));
        assert_eq!(water(160, 188), ink(0x2b5067, 228));
        assert_eq!(water(256, 196), CLEAR);
    }
}

#[cfg(test)]
#[test]
fn winter_overlay_preserves_both_channels_and_every_cliff_pixel_mask() {
    let (green,snow)=(tiles(false),tiles(true));
    assert_eq!(green.len(),snow.len());
    let mut changed=0;let mut powder=0;let mut bedrock=0;
    for (a,b) in green.iter().zip(&snow) {
        assert_eq!((a.x,a.y),(b.x,b.y));
        if matches!(a.guard,Some(Guard::Bedrock)) {
            bedrock+=1;
            for (g,s) in a.pixels.iter().zip(&b.pixels) {
                assert_eq!(g[3],s[3]);
                changed+=usize::from(g!=s);
                powder+=usize::from(s[3]==255 && s[0]>200 && s[1]>=s[0] && s[2]>=s[1]);
            }
        } else {assert_eq!(a.pixels,b.pixels,"snow changed the real falls/river");}
    }
    assert!(bedrock>1000 && changed>50000 && powder>1500,"{bedrock} native rock placements {changed} cold pixels {powder} powder pixels");
}
