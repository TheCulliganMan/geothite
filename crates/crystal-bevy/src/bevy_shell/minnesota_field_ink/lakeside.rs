//! Birch and pine at the edge of the lake country. Each group is painted
//! from fixed world roots. Open sides have a lawn, leaf litter and shadows
//! under the branches. Only adjoining solid forest can share a crown.

mod trees;

use std::sync::LazyLock;

use crystal_core::northstar::lake_groves::{Crown, mixed_pick};

use super::landscape::{Light, variation};
use super::{BattleTransitionTile, Color};

#[derive(Clone, Copy)]
pub(super) struct Sprite {
    rows: &'static [&'static str],
    width: i32,
}

impl Sprite {
    const fn new(rows: &'static [&'static str]) -> Self {
        let mut i = 0;
        let mut width = 0;
        while i < rows.len() {
            let n = rows[i].len();
            if n > width {
                width = n;
            }
            i += 1;
        }
        Self { rows, width: width as i32 }
    }
}

type Inks = [Color; 16];
const SUMMER: Inks = [
    [181, 239, 132], [155, 219, 117], [112, 183, 99], [73, 138, 83],
    [27, 65, 61], [28, 92, 76], [39, 122, 80], [65, 157, 86],
    [109, 192, 90], [172, 220, 94], [70, 58, 53], [144, 89, 54],
    [200, 141, 71], [250, 237, 194], [229, 96, 117], [255, 221, 120],
];
const WINTER: Inks = [
    [236, 247, 254], [218, 237, 246], [184, 218, 235], [138, 184, 205],
    [43, 76, 95], [42, 98, 107], [67, 136, 143], [142, 195, 207],
    [207, 238, 247], [251, 253, 255], [67, 66, 83], [122, 99, 90],
    [184, 151, 114], [249, 250, 247], [197, 55, 78], [251, 239, 203],
];

static SEASONS: LazyLock<[[Inks; 3]; 2]> = LazyLock::new(|| {
    [SUMMER, WINTER].map(|season| {
        [Light::Morning, Light::Day, Light::Night].map(|light| {
            season.map(|color| light.illuminate([color; 4])[0])
        })
    })
});

/// One 8px drawing with four bits per pixel. Battle transitions keep a
/// simultaneous four-color projection, just like the shopfronts.
#[derive(Clone, Copy)]
pub(super) struct Tile {
    rows: [u32; 8],
    inks: &'static Inks,
    ground: [Color; 3],
}

impl Tile {
    fn new(light: Light, snow: bool, lawn: Option<Color>) -> Self {
        let period = match light {
            Light::Morning => 0,
            Light::Day => 1,
            Light::Night => 2,
        };
        let inks = &SEASONS[usize::from(snow)][period];
        let ground = if let Some(grass) = lawn.filter(|_| !snow) {
            // Interpolate the two penumbra tones from the actual street
            // or meadow so the cast shadow has no rectangular backing.
            std::array::from_fn(|n| std::array::from_fn(|i| {
                ((usize::from(grass[i]) * (3 - n) + usize::from(inks[3][i]) * n) / 3) as u8
            }))
        } else {
            [inks[0], inks[1], inks[2]]
        };
        Self { rows: [0; 8], inks, ground }
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        let row = &mut self.rows[y as usize];
        let shift = 4 * x;
        *row = (*row & !(15 << shift)) | (color << shift);
    }

    pub(super) fn index(&self, x: usize, y: usize) -> usize {
        ((self.rows[y] >> (4 * x)) & 15) as usize
    }

    pub(super) fn color(&self, x: usize, y: usize) -> Color {
        let index = self.index(x, y);
        if index < 3 { self.ground[index] } else { self.inks[index] }
    }

    fn project(&self, tile: &mut BattleTransitionTile) {
        tile.palette = [self.ground[0], self.inks[8], self.inks[6], self.inks[4]];
        const RAMP: [u8; 16] = [0, 0, 1, 2, 3, 3, 2, 2, 1, 1, 3, 3, 2, 0, 1, 0];
        tile.indices = std::array::from_fn(|i| RAMP[self.index(i % 8, i / 8)]);
    }

    fn stamp(&mut self, [x, y]: [i32; 2], art: Sprite, size: i32, seed: usize, shade: bool) {
        let height = art.rows.len() as i32;
        let width = art.width;
        let span = (width * size + height / 2) / height;
        let left = x - span / 2;
        let top = y - size;
        if left >= 8 || top >= 8 || left + span <= 0 || y <= 0 {
            return;
        }
        let back = u32::from(shade);
        for v in top.max(0)..y.min(8) {
            let line = art.rows[((v - top) * height / size) as usize].as_bytes();
            for u in left.max(0)..(left + span).min(8) {
                let column = (u - left) * width / span;
                let index = if seed & 1 == 0 { column } else { width - column - 1 };
                let ink = match line.get(index as usize).copied() {
                    Some(b'o') => 4,
                    Some(c @ b'1'..=b'5') => 4 + u32::from(c - b'0') - back,
                    Some(b't') => 10,
                    Some(b'a') => 11,
                    Some(b'l') => 12,
                    Some(b'w') => 13,
                    Some(b'e') => 14,
                    Some(b'f') => 15,
                    _ => continue,
                };
                self.put(u, v, ink);
            }
        }
    }

    // Separate ellipses for the trunk and its cast shadow. A gap between
    // branches exposes the same pale meadow as the unoccupied trail verge.
    fn shadow(&mut self, [x, y]: [i32; 2], r: i32, seed: usize) {
        for v in (y - 2 * r / 3).max(0)..(y + r / 3).min(8) {
            let dy = 3 * (v - y) + r / 2;
            for u in (x - r).max(0)..(x + r + 1).min(8) {
                let dx = u - x;
                let flicker = (variation(dx + (seed % 59) as i32, dy) & 7) as i32;
                let d = dx * dx + dy * dy + (flicker - 3) * r / 2;
                let ink = if d * 4 < r * r {
                    3
                } else if d * 7 < 4 * r * r {
                    2
                } else if d < r * r {
                    1
                } else {
                    continue;
                };
                if self.index(u as usize, v as usize) < ink {
                    self.put(u, v, ink as u32);
                }
            }
        }
    }
}

fn branches(species: Crown, snow: bool) -> Sprite {
    match species {
        Crown::Spruce => trees::SPRUCE,
        Crown::Cedar => trees::CEDAR,
        Crown::WhitePine => trees::PINE,
        Crown::Maple if snow => trees::WINTER_MAPLE,
        Crown::Maple => trees::MAPLE,
        Crown::Birch if snow => trees::WINTER,
        Crown::Birch => trees::BIRCH,
    }
}

pub(super) fn draw(
    tile: &mut BattleTransitionTile,
    position: [i32; 2],
    light: Light,
    snow: bool,
    tree: impl Fn(i32, i32) -> bool,
) -> Tile {
    stand(tile, position, light, snow, None, tree, mixed_pick)
}

/// Coordinates count source glyphs. The stand mask counts movement
/// squares, and the species callback selects a quadrant of a 32px block.
pub(super) fn stand(
    tile: &mut BattleTransitionTile,
    [x, y]: [i32; 2],
    light: Light,
    snow: bool,
    lawn: Option<Color>,
    tree: impl Fn(i32, i32) -> bool,
    species: impl Fn(i32, i32, usize) -> Crown,
) -> Tile {
    let mut patch = Tile::new(light, snow, lawn);
    let (px, py) = (8 * x, 8 * y);
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    let (u, v) = (px.rem_euclid(16), py.rem_euclid(16));
    let seed = variation(gx, gy);
    for j in 0..8 {
        let scatter = variation(px, py + j);
        if scatter % 3 == 0 {
            let x = (scatter % 7) as i32;
            patch.put(x, j, 1);
            patch.put(x + 1, j, 1);
        }
    }
    let whole = |col: i32, row: i32| {
        let (a, b) = (2 * col, 2 * row);
        tree(a, b) && tree(a + 1, b) && tree(a, b + 1) && tree(a + 1, b + 1)
    };
    let (col, row) = (x.div_euclid(4), y.div_euclid(4));
    if !whole(col, row) {
        // Leave mushrooms, logs, trail markers and openings in mixed blocks
        // exactly where they are. Fit a single stem to the solid quadrant.
        let pick = species(col, row, (gy.rem_euclid(2) * 2 + gx.rem_euclid(2)) as usize);
        patch.shadow([8 - u, 14 - v], 8, seed);
        patch.stamp([8 - u, 16 - v], branches(pick, snow), 16, seed, false);
        patch.project(tile);
        return patch;
    }

    // Draw the distant rank first. A crown can lean over a boundary only
    // when the next block is also a complete stand. All offsets are stable
    // in map coordinates, including when the camera sees the adjoining map.
    for by in row..=row + i32::from(y.rem_euclid(4) == 3) {
        let west = col - i32::from(x.rem_euclid(4) == 0);
        let east = col + i32::from(x.rem_euclid(4) == 3);
        for bx in west..=east {
            if !whole(bx, by) {
                continue;
            }
            let hash = variation(bx, by);
            let (left, top) = (32 * bx - px, 32 * by - py);
            let tall = whole(bx, by - 1);
            let front = usize::from(hash & 16 != 0);
            let side = if front == 0 { 1 } else { -1 };
            let lean = whole(bx - side, by);
            let inset = if lean { 5 + (hash % 3) as i32 } else { 2 };
            let crown = species(bx, by, front + 2);
            let back = species(bx, by, 1 - front);
            let rear = [left + 16 + 7 * side, top + 18 + ((hash >> 5) % 7) as i32];
            let base = [left + 16 - inset * side, top + 29 + (hash % 3) as i32];
            let height = 27 + i32::from(tall) * 3 + ((hash >> 10) % 5) as i32;
            let height = if tall { height } else { height.min(base[1] - top) };
            let height = if lean { height } else { height.min(29) };
            patch.shadow([rear[0], rear[1] - 1], 9, hash >> 3);
            patch.shadow([base[0], base[1] - 2], 11, hash);
            patch.stamp(rear, branches(back, snow), 19.min(rear[1] - top), hash >> 1, true);
            patch.stamp(base, branches(crown, snow), height, hash, false);
            let bush = if hash % 4 == 0 && !snow { trees::FIREWEED } else { trees::FERN };
            patch.stamp([rear[0], top + 29], bush, 8, hash >> 3, false);
            if hash % 3 == 0 {
                patch.stamp([left + 16 - 10 * side, top + 30], trees::FERN, 6, hash, true);
            }
        }
    }
    patch.project(tile);
    patch
}
