//! The two edges of the Boundary pump works. Earlier journeys used a short
//! stair between these same rooms, so the live destination selects the art.

use std::sync::LazyLock;

use super::{ResolvedRenderSource, Tile};

static SHUT: LazyLock<Vec<Tile>> = LazyLock::new(|| freight(false));
static OPEN: LazyLock<Vec<Tile>> = LazyLock::new(|| freight(true));
static RETURN: LazyLock<Vec<Tile>> = LazyLock::new(motor);

pub(super) fn tiles(source: &ResolvedRenderSource<'_>) -> &'static [Tile] {
    let map = source.map;
    let attrs = &map.attributes;
    let links = |x, y, target: &str| {
        map.events
            .warps
            .iter()
            .any(|warp| warp.x == x && warp.y == y && warp.target_map == target)
    };
    match (
        map.map_name.as_str(),
        attrs.tileset_name.as_str(),
        attrs.width,
        attrs.height,
    ) {
        ("MnBoundaryWatersSurveyShelter", "mn_echo_shelter", 8, 6)
            if links(13, 8, "MN_BOUNDARY_LIFT") =>
        {
            match map.blocks.get(4 * 8 + 6) {
                Some(0x0b) => &SHUT,
                Some(0x0a) => &OPEN,
                _ => &[],
            }
        }
        ("MnBoundaryIntake", "mn_verdigrim_intake", 16, 12)
            if map.blocks.get(9 * 16 + 2) == Some(&0x77) && links(5, 18, "MN_BOUNDARY_TURBINE") =>
        {
            &RETURN
        }
        _ => &[],
    }
}

const INK: u32 = 0x10182c;
const IRON: u32 = 0x374968;
const STEEL: u32 = 0x7395aa;
const ICE: u32 = 0x3bcdd3;
const WHITE: u32 = 0xf0fff2;
const GOLD: u32 = 0xffda74;
const BRASS: u32 = 0xcf773d;
const RED: u32 = 0xff5345;
const GREEN: u32 = 0x66ef9c;

// A small tile-aligned cutout. Transparent samples leave the original
// deck, shadows and the Intake return flight intact.
struct Plate {
    cols: usize,
    tiles: Vec<Tile>,
}

impl Plate {
    fn new(x: i32, y: i32, cols: usize, rows: usize) -> Self {
        Self {
            cols,
            tiles: (0..cols * rows)
                .map(|i| Tile {
                    x: x / 8 + (i % cols) as i32,
                    y: y / 8 + (i / cols) as i32,
                    pixels: [[0; 4]; 64],
                    guard: None,
                })
                .collect(),
        }
    }

    fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        for v in y..y + h {
            for u in x..x + w {
                let tile = &mut self.tiles[(v / 8) * self.cols + u / 8];
                tile.pixels[v % 8 * 8 + u % 8] = [r, g, b, 255];
            }
        }
    }

    fn sign(&mut self, x: usize, y: usize, letters: &[u16]) {
        // Three pixels per letter, most significant octal row first.
        for (n, pattern) in letters.iter().enumerate() {
            for i in 0..15 {
                if pattern & (1 << (14 - i)) != 0 {
                    self.fill(x + n * 4 + i % 3, y + i / 3, 1, 1, WHITE);
                }
            }
        }
    }

    fn tread(&mut self, x: usize, y: usize, width: usize) {
        self.fill(x, y, width, 5, INK);
        for u in 0..width {
            for v in 0..3 {
                if (u + v) % 6 < 3 {
                    self.fill(x + u, y + v + 1, 1, 1, GOLD);
                }
            }
        }
    }
}

fn freight(open: bool) -> Vec<Tile> {
    let mut b = Plate::new(192, 128, 4, 4);
    b.fill(0, 0, 32, 32, INK);
    b.fill(0, 0, 16, 1, STEEL);
    b.sign(1, 3, &[0o44447, 0o72227, 0o74644, 0o72222]); // LIFT
    b.fill(1, 10, 14, 5, IRON);
    b.fill(2, 11, 12, 3, if open { GREEN } else { RED });
    b.fill(4, 11, 8, 1, WHITE);
    for x in [16, 30] {
        b.fill(x, 0, 2, 16, BRASS);
        b.fill(x, 1, 1, 13, GOLD);
    }
    if open {
        // The top-right square alone warps. Three walkable approach
        // quadrants share a flat sill, with the arrow just below the flight.
        for n in 0..4 {
            b.fill(19 + n, 2 + 3 * n, 10 - n * 2, 2, BRASS);
            b.fill(19 + n, 2 + 3 * n, 10 - n * 2, 1, WHITE);
        }
        b.fill(0, 16, 32, 16, STEEL);
        for y in [17, 22, 27] {
            for x in [1, 6, 11] {
                b.fill(x, y, 3, 1, IRON);
                b.fill(x, y + 1, 3, 1, 0x9cbcc8);
            }
        }
        for n in 0..4 {
            b.fill(23 - n, 19 + n, 2 + n * 2, 1, INK);
        }
        b.fill(22, 23, 4, 4, INK);
        b.fill(17, 29, 14, 2, WHITE);
    } else {
        b.fill(20, 2, 8, 6, STEEL);
        b.fill(22, 4, 4, 4, INK);
        b.fill(19, 7, 10, 7, RED);
        b.fill(20, 7, 8, 1, WHITE);
        b.fill(23, 9, 2, 4, INK);
        for x in [1, 17] {
            b.fill(x, 16, 14, 10, IRON);
            for y in [17, 20, 23] {
                b.fill(x + 1, y, 12, 1, STEEL);
            }
        }
        b.tread(0, 27, 32);
    }
    b.tiles
}

fn motor() -> Vec<Tile> {
    let mut b = Plate::new(32, 272, 10, 6);
    // Two flush conduits continue the wall feeds to the brass stair head.
    for (y, color) in [(5, ICE), (11, BRASS)] {
        b.fill(0, y, 40, 4, IRON);
        b.fill(0, y + 1, 40, 2, color);
        for x in [3, 23] {
            b.fill(x, y - 1, 5, 6, INK);
            b.fill(x + 1, y, 3, 4, STEEL);
            b.fill(x + 1, y, 3, 1, WHITE);
        }
    }
    b.fill(39, 1, 35, 15, INK);
    b.fill(40, 2, 33, 1, GOLD);
    b.sign(47, 5, &[0o57755, 0o75557, 0o72222, 0o75557, 0o65655]); // MOTOR
    for x in [41, 68] {
        b.fill(x, 5, 4, 6, GREEN);
        b.fill(x + 1, 6, 1, 3, WHITE);
    }
    b.tread(41, 11, 31);
    for x in [39, 70] {
        b.fill(x, 16, 3, 6, BRASS);
        b.fill(x, 16, 2, 4, GOLD);
        b.fill(x, 37, 3, 7, GOLD);
    }
    b.tiles
}
