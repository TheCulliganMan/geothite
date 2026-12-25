//! The two edges of the Boundary pump works. Earlier journeys used a short
//! stair between these same rooms, so the live destination selects the art.

mod machinery;
mod outfitter;

use std::sync::LazyLock;

use super::{ResolvedRenderSource, Tile};

static SHUT: LazyLock<Vec<Tile>> = LazyLock::new(|| outfitter::shop(false));
static OPEN: LazyLock<Vec<Tile>> = LazyLock::new(|| outfitter::shop(true));
static FREIGHT: LazyLock<Vec<Tile>> = LazyLock::new(machinery::landing);
static MARSH: LazyLock<Vec<Tile>> = LazyLock::new(machinery::crossing);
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
            if links(13, 8, "MN_BOUNDARY_LANDING") =>
        {
            match map.blocks.get(4 * 8 + 6) {
                Some(0x0b) => &SHUT,
                Some(0x0a) => &OPEN,
                _ => &[],
            }
        }
        ("MnBoundaryLanding", "mn_boundary_landing", 44, 36) => &FREIGHT,
        ("MnBoundaryCrossing", "mn_boundary_crossing", 50, 40) => &MARSH,
        ("MnBoundaryIntake", "mn_verdigrim_intake", 16, 12)
            if map.blocks.get(9 * 16 + 2) == Some(&0x77) && links(5, 18, "MN_BOUNDARY_LANDING") =>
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

    fn dot(&mut self, x: usize, y: usize, color: u32) {
        self.fill(x, y, 1, 1, color);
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
