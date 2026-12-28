//! One walking square cut into a ridge. The two adjoining landings and the
//! solid half of the cliff retain their own terrain, including in winter.

use super::super::tileset_collision_tokens;
use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

// Four worn stone treads. The upper end is narrower between the cheeks
// of the cut. Keep both ends open, unlike a stairwell through a ceiling.
const FLIGHT: [&[u8; 16]; 16] = [
    b"2332111111112332",
    b"2013200000003102",
    b"2123222212223212",
    b"3233333333333323",
    b"3012111111111103",
    b"3121000000000123",
    b"3232222122222323",
    b"2333333333333332",
    b"3021111111111103",
    b"3110000000000013",
    b"3222222222122223",
    b"3333333333333333",
    b"2111111111111112",
    b"1000000000000001",
    b"2221222222222122",
    b"3111111111111113",
];

pub(in crate::bevy_shell) fn shade(x: usize, y: usize) -> usize {
    usize::from(FLIGHT[y][x] - b'0')
}

// From the side, the lip rises with each flagstone. Keep the shadow
// below the near edge in both directions.
fn side(x: usize, y: usize) -> usize {
    let rise = x / 4;
    match y + rise {
        0..=2 => 2,
        3 | 15 => 3,
        4 => 2,
        5..=13 => [2, 1, 1, 0][x % 4],
        14 => [3, 2, 2, 1][x % 4],
        _ => 2,
    }
}

// The pack relocates the stair glyphs between banks, sometimes even
// within a single bank. Identify the paired treads by their ink pattern.
// The shaded jamb belongs on the left and the open end on the right.
fn treads(tiles: &[BattleTransitionTile], block: &[u8; 16], i: usize) -> bool {
    let (left, right) = (block[i], block[i + 1]);
    if left == right || block[i + 4] != left || block[i + 5] != right {
        return false;
    }
    let (Some(a), Some(b)) = (tiles.get(usize::from(left)), tiles.get(usize::from(right))) else {
        return false;
    };
    let jamb = a.indices.as_chunks::<8>().0;
    let face = b.indices.as_chunks::<8>().0;
    [0, 4].into_iter().all(|row| {
        jamb[row][0] == 3
            && jamb[row][7] == 0
            && jamb[row + 2] == [3; 8]
            && face[row] == [0; 8]
            && face[row + 1] == [0; 8]
            && face[row + 2] == [3; 8]
            && face[row + 3] == [2; 8]
    })
}

#[derive(Clone, Copy)]
enum Ascent {
    North,
    East,
    West,
}

pub(super) struct Flights {
    // One entry per metatile, one direction per walk square.
    blocks: Vec<[Option<Ascent>; 4]>,
    colors: Palette,
    landings: Option<super::stair_landings::Art>,
}

impl Flights {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        tiles: &[BattleTransitionTile],
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let bank = source.tileset.tileset_id.as_str();
        let mut blocks = Vec::new();
        for (id, glyphs) in layout.as_chunks::<16>().0.iter().enumerate() {
            for (q, start) in [0, 2, 8, 10].into_iter().enumerate() {
                if !treads(tiles, glyphs, start)
                    || !tileset_collision_tokens(source.tileset, id as u16)
                        .and_then(|cells| cells.get(q))
                        .is_some_and(|kind| kind == "FLOOR")
                {
                    continue;
                }
                // Two turns in the Iron Range drop cross the snowline
                // sideways. The western turn still stops at the Cut tree.
                let ascent = match (bank, id, q) {
                    ("mn_iron_descent_thaw", 0xe5, 2) => Ascent::East,
                    ("mn_iron_descent_thaw", 0xe0, 1) => Ascent::West,
                    _ => Ascent::North,
                };
                if blocks.len() <= id {
                    blocks.resize(id + 1, [None; 4]);
                }
                blocks[id][q] = Some(ascent);
            }
        }
        if blocks.is_empty() {
            return None;
        }
        let stone = if snow {
            [
                [240, 249, 252],
                [174, 204, 221],
                [95, 119, 151],
                [44, 55, 80],
            ]
        } else {
            [
                [255, 241, 197],
                [221, 186, 142],
                [151, 105, 78],
                [78, 55, 59],
            ]
        };
        Some(Self {
            blocks,
            colors: light.illuminate(stone),
            landings: super::stair_landings::Art::new(source, layout, snow),
        })
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let site = self.landings.as_ref().and_then(|a| a.part([x, y], block));
        if let Some(part) = site
            && let Some(art) = &self.landings
            && art.draw(part, [x, y], tile)
        {
            return true;
        }
        let Some(squares) = self.blocks.get(usize::from(block)) else {
            return false;
        };
        let col = x.rem_euclid(4) as usize;
        let row = y.rem_euclid(4) as usize;
        let Some(ascent) = squares[row / 2 * 2 + col / 2] else {
            return false;
        };
        tile.palette = if matches!(site, Some(super::stair_landings::Part::Steps)) {
            self.landings
                .as_ref()
                .and_then(|a| a.palette())
                .unwrap_or(self.colors)
        } else {
            self.colors
        };
        for (i, ink) in tile.indices.iter_mut().enumerate() {
            let u = col % 2 * 8 + i % 8;
            let v = row % 2 * 8 + i / 8;
            *ink = match ascent {
                Ascent::North => shade(u, v),
                Ascent::East => side(u, v),
                Ascent::West => side(15 - u, v),
            } as u8;
        }
        true
    }
}
