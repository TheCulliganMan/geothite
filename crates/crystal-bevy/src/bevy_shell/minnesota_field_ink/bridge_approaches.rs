//! Dry shoreline landing at the actual native bridge edge. This is only the
//! first 8px of authenticated FLOOR, never the bridge deck, rail, water or
//! ledge. A short dressed stone sill and worn approach replace grass-to-wood
//! square cuts, while normal road and meadow art continues outside the sill.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource, landscape::Light,
    northern_floor::hash,
};
#[derive(Clone, Copy)]
struct End {
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
    b: u16,
    deck: u16,
    g: u8,
}
const fn end(x: i32, y: i32, dx: i32, dy: i32, b: u16, deck: u16, g: u8) -> End {
    End {
        x,
        y,
        dx,
        dy,
        b,
        deck,
        g,
    }
}
const R3: &[End] = &[
    end(20, 1, 0, 1, 0x01, 0x84, 6),
    end(21, 1, 0, 1, 0x01, 0x84, 6),
];
const R5: &[End] = &[
    end(21, 11, 0, 1, 0x02, 0x83, 5),
    end(22, 11, 0, 1, 0xc0, 0x84, 5),
    end(23, 11, 0, 1, 0xc0, 0x84, 6),
    end(24, 11, 0, 1, 0x45, 0x85, 6),
    end(22, 14, 0, -1, 0x01, 0x84, 6),
    end(23, 14, 0, -1, 0x01, 0x84, 6),
];
const R16W: &[End] = &[
    end(9, 23, 1, 0, 0x02, 0xca, 5),
    end(9, 24, 1, 0, 0xf1, 0xcb, 6),
    end(26, 23, -1, 0, 0xef, 0xca, 6),
    end(26, 24, -1, 0, 0xf1, 0xcb, 6),
    end(61, 29, 1, 0, 0xf0, 0xca, 6),
    end(61, 30, 1, 0, 0xf1, 0xcb, 6),
];
const R16E: &[End] = &[
    end(2, 29, -1, 0, 0xef, 0xca, 6),
    end(2, 30, -1, 0, 0xf1, 0xcb, 6),
];
fn endpoints(map: &str, bank: &str) -> &'static [End] {
    match (map, bank) {
        ("MnR03C00R00", "mn_outdoor_headwaters_stairs") => R3,
        ("MnR05C00R02", "mn_headwaters") => R5,
        ("MnR16C00R00" | "MnR16C01R00", "mn_prairie_headwaters") => {
            if map == "MnR16C00R00" {
                R16W
            } else {
                R16E
            }
        }
        _ => &[],
    }
}
fn grain(tile: &BattleTransitionTile, g: u8) -> bool {
    let mut counts = [0u8; 4];
    for i in tile.indices {
        counts[usize::from(i)] += 1;
    }
    tile.priority_from_row.is_none()
        && match g {
            5 => matches!(counts, [37, 24, 3, 0] | [30, 30, 4, 0]),
            6 => counts == [58, 6, 0, 0],
            _ => false,
        }
}
fn pigments(g: u8, light: Light) -> Palette {
    let colors = if g == 5 {
        [
            [181, 239, 132],
            [158, 207, 111],
            [224, 204, 161],
            [160, 135, 104],
        ]
    } else {
        [
            [255, 247, 206],
            [231, 214, 173],
            [218, 193, 151],
            [160, 135, 104],
        ]
    };
    light.illuminate(colors)
}
fn pixels(e: End, [gx, gy]: [i32; 2], source: &[u8; 64]) -> Option<[u8; 64]> {
    let (u, v) = (gx - e.x * 2, gy - e.y * 2);
    if !(0..2).contains(&u) || !(0..2).contains(&v) {
        return None;
    }
    if (e.dx == 1 && u != 1)
        || (e.dx == -1 && u != 0)
        || (e.dy == 1 && v != 1)
        || (e.dy == -1 && v != 0)
    {
        return None;
    }
    Some(std::array::from_fn(|i| {
        let x = u * 8 + i as i32 % 8;
        let y = v * 8 + i as i32 / 8;
        let (depth, along) = if e.dx == 1 {
            (15 - x, e.y * 16 + y)
        } else if e.dx == -1 {
            (x, e.y * 16 + y)
        } else if e.dy == 1 {
            (15 - y, e.x * 16 + x)
        } else {
            (y, e.x * 16 + x)
        };
        let weave = hash(along, depth + 113);
        match depth {
            0 => 3,
            1 => {
                if along.rem_euclid(9) == 0 {
                    3
                } else {
                    2
                }
            }
            2 => {
                if along.rem_euclid(9) == 0 {
                    3
                } else {
                    2
                }
            }
            3 => {
                if along.rem_euclid(9) == 0 || weave % 7 == 0 {
                    3
                } else {
                    2
                }
            }
            4..=5 => {
                if weave % 9 < 2 {
                    3
                } else {
                    2
                }
            }
            6 if weave % 3 != 0 => 2,
            7 if weave % 4 == 0 => 2,
            _ => u8::from(source[i] != 0),
        }
    }))
}
pub(super) struct Art {
    ends: Vec<End>,
    source: [[u8; 64]; 2],
    light: Light,
}
impl Art {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        if ground != Ground::Green {
            return None;
        }
        let specs = endpoints(&source.map.map_name, &source.tileset.tileset_id);
        if specs.is_empty() {
            return None;
        }
        let (w, h) = (
            i32::from(source.map.attributes.width) * 2,
            i32::from(source.map.attributes.height) * 2,
        );
        let cell = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w || y >= h {
                return None;
            }
            let b = *source.map.blocks.get((y / 2 * w / 2 + x / 2) as usize)?;
            let q = (y % 2 * 2 + x % 2) as usize;
            let role = tileset_collision_tokens(source.tileset, b)?
                .get(q)?
                .as_str();
            let a = q / 2 * 8 + q % 2 * 2;
            let glyphs = layout.get(usize::from(b) * 16..usize::from(b) * 16 + 16)?;
            Some((
                b,
                role,
                [glyphs[a], glyphs[a + 1], glyphs[a + 4], glyphs[a + 5]],
            ))
        };
        let grass = native.get(5)?;
        let sand = native.get(6)?;
        if !grain(grass, 5) || !grain(sand, 6) {
            return None;
        }
        let ends = specs
            .iter()
            .copied()
            .filter(|e| {
                let role = if e.dx == 0 {
                    "BRIDGE_EW_DECK"
                } else {
                    "BRIDGE_NS_DECK"
                };
                cell(e.x, e.y) == Some((e.b, "FLOOR", [e.g; 4]))
                    && cell(e.x + e.dx, e.y + e.dy)
                        .is_some_and(|(b, r, _)| b == e.deck && r == role)
            })
            .collect::<Vec<_>>();
        if ends.is_empty() {
            return None;
        }
        Some(Self {
            ends,
            source: [grass.indices, sand.indices],
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }
    pub(super) fn draw(
        &self,
        pos: [i32; 2],
        b: u16,
        g: u8,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        if frame.priority_from_row.is_some() {
            return false;
        }
        let Some(e) = self
            .ends
            .iter()
            .copied()
            .find(|e| e.b == b && e.g == g && pos[0] / 2 == e.x && pos[1] / 2 == e.y)
        else {
            return false;
        };
        let source = &self.source[usize::from(g - 5)];
        if frame.indices != *source {
            return false;
        }
        let Some(ink) = pixels(e, pos, source) else {
            return false;
        };
        frame.indices = ink;
        frame.palette = pigments(g, self.light);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approach_is_only_inner_half_and_never_bridge() {
        for e in R3.iter().chain(R5).chain(R16W).chain(R16E) {
            let n = (0..2)
                .flat_map(|y| (0..2).map(move |x| [e.x * 2 + x, e.y * 2 + y]))
                .filter(|&p| pixels(*e, p, &[0; 64]).is_some())
                .count();
            assert_eq!(n, 2);
            assert!(pixels(*e, [(e.x + e.dx) * 2, (e.y + e.dy) * 2], &[0; 64]).is_none());
        }
    }
}
