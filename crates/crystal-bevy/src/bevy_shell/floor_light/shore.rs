//! Draw the shore on the water side of the live collision boundary. A single
//! 32px picture can cover two different landings or an open channel between them.

use super::{Edge, Surface, WIDTH};
use crate::bevy_shell::{
    BattleTransitionTile, Palette, ResolvedRenderSource, TilesetArt, cave_pixels,
    minnesota_field_ink, source_block_at, tileset_collision_tokens,
};

pub(in crate::bevy_shell) const WATER: u8 = 0x14;
type Color = [u8; 3];

#[derive(Clone, Copy)]
pub(in crate::bevy_shell) struct Bank<'a> {
    pub(in crate::bevy_shell) water: u16,
    indices: &'a [u8; 64],
    ramp: Palette,
    snow: bool,
    night: bool,
}

// Require both the open-water drawing and the adjoining rock family.
// Numerically identical glyphs in the other sheets can be snow, a buoy,
// a waterfall, or part of an actual pier.
fn family(layout: &[u8], glyph: u8) -> Option<(u16, usize)> {
    let block = |id: usize| layout.get(id * 16..id * 16 + 16);
    if block(0x35) == Some(&[WATER; 16]) && block(0x54)?.starts_with(&[0x5c, 0x4c, 0x4c, 0x4c]) {
        matches!(glyph, WATER | 0x21 | 0x3b..=0x3d | 0x4b..=0x4d | 0x58 | 0x5c | 0x5d)
            .then_some((0x35, 0x4c))
    } else if block(0x43) == Some(&[WATER; 16]) && block(0x1d)?.starts_with(&[0x33; 4]) {
        matches!(glyph, WATER | 0x31 | 0x33 | 0x54).then_some((0x43, 0x33))
    } else if block(2) == Some(&[WATER; 16]) && block(3)?.starts_with(&[0x2a; 4]) {
        matches!(
            glyph,
            WATER | 0x09 | 0x0b | 0x19 | 0x1b | 0x2a | 0x43 | 0x4c | 0x4e
        )
        .then_some((2, 0x2a))
    } else {
        None
    }
}

pub(in crate::bevy_shell) fn resolve<'a>(
    source: &ResolvedRenderSource<'_>,
    art: &'a TilesetArt,
    [x, y]: [i32; 2],
    block: u16,
    glyph: u8,
) -> Option<Bank<'a>> {
    if !source.map.map_name.starts_with("Mn")
        || !matches!(
            source.map.attributes.environment.as_deref(),
            Some("TOWN" | "ROUTE" | "FOREST")
        )
        || source.art_key.time_of_day == "dark"
        || source.tileset.tileset_id == "mn_shiner_narrows"
    {
        return None;
    }
    let layout = &art.metatile_layout;
    let (water, rock) = family(layout, glyph)?;
    let quadrant = (y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize;
    match (
        tileset_collision_tokens(source.tileset, block)?
            .get(quadrant)?
            .as_str(),
        glyph,
    ) {
        // Preserve the marked navigation limits at ports and sea routes.
        // Inland river bars block Surf just like the rock beneath them.
        ("BUOY", 0x58)
            if source.map.map_name.starts_with("MnMississippi")
                || source.map.map_name.starts_with("MnBoundary") => {}
        ("WATER", glyph) if glyph != 0x58 => {}
        _ => return None,
    }
    // Keep the timber foot below the real raised paths on Routes 3, 6 and
    // 7. A leftover strip below trees, meadow or water has no supporting wall.
    if glyph == 0x21 && y.rem_euclid(4) == 0 {
        let above = usize::from(source_block_at(source, x, y - 1)) * 16;
        if layout.get(above + 8..above + 16)
            == Some(&[0x20, 0x20, 0x20, 0x20, 0x30, 0x30, 0x30, 0x30])
        {
            return None;
        }
    }
    let stone = art.transition_tiles.get(rock)?;
    let winter =
        minnesota_field_ink::winter_rock(&source.tileset.tileset_id, &source.art_key.time_of_day);
    Some(Bank {
        water,
        indices: &stone.indices,
        ramp: winter.unwrap_or(stone.palette),
        snow: winter.is_some(),
        night: matches!(source.art_key.time_of_day.as_str(), "nite" | "night"),
    })
}

fn mix(a: Color, b: Color, weight: u16) -> Color {
    std::array::from_fn(|i| {
        ((u16::from(a[i]) * (16 - weight) + u16::from(b[i]) * weight + 8) / 16) as u8
    })
}

impl Bank<'_> {
    // A bar is a cluster of exposed river stones and rushes, never a
    // continuation of the bank into the adjacent, traversable water.
    fn bar(self, x: i32, y: i32, water: Color, open: [bool; 4]) -> Color {
        const OUTCROPS: [[[u8; 16]; 15]; 3] = [
            [
                *b"................",
                *b"...........l....",
                *b".........l.g....",
                *b"....####.g.g.l..",
                *b"..##**++#g.Gg.l.",
                *b".#**+++++#gGg.g.",
                *b".#+++=++=#GG.g..",
                *b"#++==+===#G####.",
                *b"#====+==-##**+=#",
                *b".#==----##++===#",
                *b".-######-#====#.",
                *b"..--~~----####-.",
                *b"...~....----~~..",
                *b".........~......",
                *b"................",
            ],
            [
                *b"................",
                *b".......l........",
                *b".....l.g..l.....",
                *b".....g.G.lg.....",
                *b"...l.g.G.gg.l...",
                *b"....gggGgG.gl...",
                *b".l..gGGGGGgg.l..",
                *b"..g###GGGGGgg...",
                *b"..#*++##GG####..",
                *b".#++===#G#**+=#.",
                *b".#=====-#+====#.",
                *b"..##--###===-#..",
                *b".---##---####-..",
                *b".....~~---..~~..",
                *b"................",
            ],
            [
                *b"................",
                *b"..........###...",
                *b"........##**+#..",
                *b"..l....#*+++=#..",
                *b"l.g..l.#++===-#.",
                *b".gg.g..#====--#.",
                *b".gGg####---###-.",
                *b"..##*+++#---~...",
                *b".#*++++==#......",
                *b".#++===--#.###..",
                *b".#===---###*++#.",
                *b"..######-#===-#.",
                *b".------~~-####..",
                *b"..~~.....----~..",
                *b"................",
            ],
        ];
        let (tx, ty) = (x.div_euclid(16), y.div_euclid(16));
        // Advance by one or two motifs on each axis so adjacent squares
        // never copy a silhouette, even in the long bar on the west bank.
        let variant = (tx + tx.div_euclid(4) + ty + ty.div_euclid(3)).rem_euclid(3);
        let seed = (tx * 17 + ty * 13 + (tx + ty).div_euclid(3) * 11).rem_euclid(23);
        let (u, v) = (x.rem_euclid(16), y.rem_euclid(16));
        let col = if seed % 2 == 0 { u } else { 15 - u };
        let outcrop = &OUTCROPS[variant as usize];
        let row = (v + 1 - (seed / 2) % 4).clamp(0, outcrop.len() as i32 - 1);
        let glyph = outcrop[row as usize][col as usize];
        let ramp = self.ramp;
        let stone = |i: usize| mix(ramp[i], water, 5);
        let green = if self.night {
            [39, 85, 92]
        } else {
            [86, 150, 76]
        };
        match glyph {
            b'*' => mix(ramp[0], water, 5),
            b'+' => stone(1),
            b'=' => stone(2),
            b'#' => stone(3),
            b'l' => mix(green, ramp[0], 7),
            b'g' => green,
            b'G' => mix(green, ramp[3], 9),
            b'~' => mix(water, ramp[0], 6),
            b'-' => mix(water, ramp[3], 9),
            _ => {
                let distance = [v, 15 - u, 15 - v, u]
                    .into_iter()
                    .zip(open)
                    .filter_map(|(d, outside)| outside.then_some(d))
                    .min()
                    .unwrap_or(8);
                mix(water, green, distance.min(5) as u16)
            }
        }
    }

    pub(super) fn shoal(
        self,
        data: &mut [u8],
        slot: usize,
        tile: &mut BattleTransitionTile,
        open: [bool; 4],
        [sx, sy]: [i32; 2],
    ) {
        let pixels = std::array::from_fn(|i| {
            let start = ((slot / WIDTH * 8 + i / 8) * WIDTH * 8 + slot % WIDTH * 8 + i % 8) * 4;
            let water = [data[start], data[start + 1], data[start + 2]];
            let color = self.bar(
                sx * 8 + (i % 8) as i32,
                sy * 8 + (i / 8) as i32,
                water,
                open,
            );
            data[start..start + 3].copy_from_slice(&color);
            color
        });
        cave_pixels::reduce(&pixels, tile);
    }

    pub(super) fn paint(
        self,
        data: &mut [u8],
        slot: usize,
        tile: &mut BattleTransitionTile,
        edge: Edge,
        shores: [Surface; 2],
        [sx, sy]: [i32; 2],
    ) {
        let mut pixels = [[0; 3]; 64];
        for (i, color) in pixels.iter_mut().enumerate() {
            let (x, y) = (i % 8, i / 8);
            let row = slot / WIDTH * 8 + y;
            let col = slot % WIDTH * 8 + x;
            let at = (row * WIDTH * 8 + col) * 4;
            let water = [data[at], data[at + 1], data[at + 2]];
            let u = if edge.west { x } else { 7 - x };
            let v = if edge.north { y } else { 7 - y };
            let world_x = sx * 8 + x as i32;
            let world_y = sy * 8 + y as i32;
            let side = edge.side && (!edge.end || u < v);
            let (across, along, face) = if side {
                (u, world_y, shores[0])
            } else {
                (v, world_x, shores[1])
            };
            *color = if !edge.side && !edge.end {
                // Convex land corner. Continue the fringe around the tip.
                match u * u + v * v {
                    0..=2 => self.ramp[2],
                    3..=6 => mix(water, self.ramp[3], 7),
                    _ => water,
                }
            } else {
                // Diagonal cut at the head of an inlet joins the two banks.
                let d = if edge.side && edge.end && u + v < 8 {
                    across.saturating_sub(1)
                } else {
                    across
                };
                let bank = if side { sx / 2 } else { sy / 2 };
                self.pixel(face, along + 7 * bank, d, water, tile.palette[0])
            };
            data[at..at + 3].copy_from_slice(color);
        }
        cave_pixels::reduce(&pixels, tile);
    }

    fn pixel(self, face: Surface, along: i32, d: usize, water: Color, sky: Color) -> Color {
        // Thin gravel washes out to water at a canoe launch. Save the
        // raised split rock and occasional rushes for impassable banks.
        let raised = face == Surface::Solid;
        let phase = along.rem_euclid(32) as usize;
        let roll = [0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0];
        let width = if raised { 3 } else { 1 } + roll[phase / 2];
        let ramp = self.ramp;
        let ink = self.indices[d * 8 + phase % 8] as usize;
        let stone = ramp[ink];
        if raised && !self.snow && (along + 11).rem_euclid(64) < 8 {
            let blade = (along + 11).rem_euclid(64) as usize;
            let reeds = [
                b"..o..o..",
                b"o.o.oo..",
                b".oooo.o.",
                b".ooooo..",
                b"..ooo...",
            ];
            if d < reeds.len() && reeds[d][blade] == b'o' {
                let green = if self.night {
                    [48, 103, 108]
                } else {
                    [117, 157, 67]
                };
                return if d == 4 || blade == 2 {
                    mix(green, ramp[3], 9)
                } else {
                    mix(green, sky, 3)
                };
            }
        }
        if d < width {
            if !raised {
                return mix(mix(ramp[1], stone, 6), water, 4);
            }
            if self.snow && d == 0 {
                return mix(stone, sky, 11);
            }
            return mix(
                mix(stone, ramp[if d + 1 == width { 2 } else { 1 }], 6),
                water,
                3,
            );
        }
        if d == width {
            return mix(water, ramp[3], if raised { 10 } else { 5 });
        }
        if d == width + 1 && matches!(phase, 1..=4 | 12..=13 | 21..=23 | 28) {
            return mix(water, sky, 4);
        }
        water
    }
}
