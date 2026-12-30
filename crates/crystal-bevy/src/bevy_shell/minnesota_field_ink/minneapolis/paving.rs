//! Stonework, shadows and foliage under the small street drawings.
//! Store one extra eight-color layer only while scrolling. The transition
//! painter still has a complete, four-color view of each occupied square.

use super::super::{BattleTransitionTile, Color};
use super::landscape::{self, Light};

#[derive(Clone, Copy)]
pub(in super::super) struct Ground {
    rows: [u32; 8],
    colors: [Color; 8],
}

impl Ground {
    fn new(colors: [Color; 8], pixel: impl Fn(i32, i32) -> u8) -> Self {
        let rows = std::array::from_fn(|y| {
            (0..8).fold(0, |bits, x| bits | u32::from(pixel(x, y as i32)) << (3 * x))
        });
        Self { rows, colors }
    }

    pub(in super::super) fn color(&self, x: usize, y: usize) -> Color {
        self.colors[((self.rows[y] >> (3 * x)) & 7) as usize]
    }

    pub(super) fn bed(
        [u, v]: [i32; 2],
        [north, east, south, west]: [bool; 4],
        tall: bool,
        light: Light,
        snow: bool,
    ) -> Self {
        let stone = if snow {
            [[214, 227, 233], [170, 188, 203], [246, 251, 255], [119, 137, 158]]
        } else {
            [[215, 209, 190], [175, 164, 152], [249, 226, 182], [124, 103, 98]]
        };
        let mulch = if snow {
            [[172, 204, 223], [203, 225, 235], [230, 243, 253], [129, 172, 197]]
        } else {
            [[103, 154, 95], [137, 184, 99], [202, 216, 115], [62, 106, 77]]
        };
        let [a, b, c, d] = light.illuminate(stone);
        let [e, f, g, h] = light.illuminate(mulch);
        Self::new([a, b, c, d, e, f, g, h], |i, j| {
            let (px, py) = (u * 8 + i, v * 8 + j);
            let (x, y) = (px.rem_euclid(32), py.rem_euclid(32));
            // Round only exposed corners. A planting that spans two or more
            // blocks has one rim with no seams between the crowns.
            let dx = (if west { 10 - x } else { 0 }).max(if east { x - 21 } else { 0 }).max(0);
            let dy = (if north { 10 - y } else { 0 }).max(if south { y - 21 } else { 0 }).max(0);
            let r = dx * dx + dy * dy;
            let end = south && y >= 22;
            let joint = if dx > dy { py % 11 == 1 } else { px % 11 == 1 };
            match r {
                82.. => return u8::from((px + py / 12 * 10) % 20 == 0 || py % 12 == 0),
                65.. => return if end { 3 } else { 1 },
                50.. => return if end || joint { 1 } else { 2 },
                37.. => return if joint { 3 } else { 2 },
                26.. => return 3,
                _ => {}
            }
            let fleck = landscape::variation(px.div_euclid(2), py);
            let center = if tall { 16 } else { 18 };
            let shade = (x - center).pow(2) + 5 * (y - 25).pow(2);
            if shade < 137 || north && y < 7 {
                7
            } else if shade < 218 || fleck % 7 == 0 {
                4
            } else if fleck % 13 == 1 {
                6
            } else {
                5
            }
        })
    }

    pub(super) fn enamel(
        tile: &mut BattleTransitionTile,
        [u, v]: [i32; 2],
        light: Light,
        snow: bool,
    ) -> Self {
        const BOARD: [&[u8; 16]; 16] = [
            b"......1111......",
            b"...1112222111...",
            b"..122233332221..",
            b".11333322333311.",
            b".12222222222221.",
            b".12333232233221.",
            b".12222222222221.",
            b".12323233333221.",
            b".12222222222221.",
            b".11111111111111.",
            b"...12......21...",
            b"...13......31...",
            b"...12......21...",
            b"..1111....1111..",
            b"................",
            b"................",
        ];
        let (cx, cy) = (u.rem_euclid(2) * 8, v.rem_euclid(2) * 8);
        let [a, b, c, d] = tile.palette;
        let shade = [a, b, c, d].map(|color| color.map(|n| (u16::from(n) * 4 / 5) as u8));
        let ground = Self::new([a, b, c, d, shade[0], shade[1], shade[2], shade[3]], |x, y| {
            let shadow = ((x + cx - 8).pow(2) + 13 * (y + cy - 13).pow(2)) < 61;
            tile.indices[(y * 8 + x) as usize] + 4 * u8::from(shadow)
        });
        let brass = if snow { [223, 239, 245] } else { [232, 162, 71] };
        tile.palette = light.illuminate([[0; 3], [29, 51, 72], [39, 108, 119], brass]);
        tile.palette[0] = b;
        tile.indices = std::array::from_fn(|i| {
            match BOARD[cy as usize + i / 8][cx as usize + i % 8] {
                b'.' => 0,
                digit => digit - b'0',
            }
        });
        ground
    }
}
