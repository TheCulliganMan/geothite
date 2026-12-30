//! Source-owned nonwalkable rocky boundary of the long Ely inland pond.
//! The game retains original BUOY collision and exact water/ice/rod roles.
const SHORE: [[u8; 39]; 38] = include!("../../../planning/minnesota/regions/arrowhead/ely.rs");
pub const MAP: &str = "MnElyShorePass";
pub const BANK: &str = "mn_winter_north_shore";
pub const OPEN: &str = "mn_ely_rock_rim_water";
pub const FROZEN: &str = "mn_ely_rock_rim_ice";
pub const SOURCE_MASK: [u8; 64] =
    *b"0022222220023322222300322230013222301003220311032220333022220020";
pub fn recipe(block: u16) -> Option<[u8; 16]> {
    let roles = match block {
        0x30 => [88, 88, 88, 20],
        0x31 => [88, 88, 20, 20],
        0x32 => [88, 88, 20, 88],
        0x34 => [88, 20, 88, 20],
        0x36 => [20, 88, 20, 88],
        0x38 => [88, 20, 88, 88],
        0x39 => [20, 20, 88, 88],
        0x3a => [20, 88, 88, 88],
        _ => return None,
    };
    Some(std::array::from_fn(|i| roles[i / 8 * 2 + i % 4 / 2]))
}
pub fn site(map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
    map == MAP
        && bank == BANK
        && glyph == 88
        && SHORE
            .get(y.div_euclid(4) as usize)
            .and_then(|row| row.get(x.div_euclid(4) as usize))
            .is_some_and(|&b| u16::from(b) == block)
        && recipe(block).is_some_and(|a| a[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize] == 88)
}
// Original pebble layouts shared by LCD/Guide and the dimensional world.
// Pixel coordinates use each actual 16px blocked movement square.
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub cx: f32,
    pub cy: f32,
    pub rx: f32,
    pub ry: f32,
    pub height: f32,
    pub phase: f32,
}
fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b) ^ s;
    n = (n ^ (n >> 15)).wrapping_mul(0x7feb352d);
    (n % 997) as f32 / 996.
}
pub fn stones(x: i32, y: i32) -> [Stone; 3] {
    let flip = hash(x, y, 7) > 0.5;
    [
        (0.30, 0.32, 0.29, 0.25, 0.26),
        (0.68, 0.68, 0.29, 0.27, 0.35),
        (0.75, 0.24, 0.16, 0.16, 0.18),
    ]
    .map(|(cx, cy, rx, ry, h)| {
        let seed = hash(x, y, (cx * 100.) as u32 + 31);
        let dx = (seed - 0.5) * 0.09;
        let dy = (hash(x, y, (cy * 100.) as u32 + 17) - 0.5) * 0.09;
        let rx = rx * (0.83 + seed * 0.17);
        let ry = ry * (0.85 + seed * 0.15);
        Stone {
            cx: (if flip { 1. - cx + dx } else { cx + dx }).clamp(rx + 0.01, 0.99 - rx),
            cy: (cy + dy).clamp(ry + 0.01, 0.99 - ry),
            rx,
            ry,
            height: h * (0.84 + seed * 0.28),
            phase: seed,
        }
    })
}
pub fn stone_pixel(x: i32, y: i32) -> u8 {
    let u = (x.rem_euclid(16) as f32 + 0.5) / 16.;
    let v = (y.rem_euclid(16) as f32 + 0.5) / 16.;
    let mut ink = 0;
    for s in stones(x.div_euclid(16), y.div_euclid(16)) {
        let a = (u - s.cx) / s.rx;
        let b = (v - s.cy) / s.ry;
        let r = a * a + b * b;
        let facet = ((x * 11 + y * 7).rem_euclid(9) as f32 - 4.) * 0.025;
        if r < 1. + facet {
            ink = if r > 0.66 || b > 0.45 {
                3
            } else if b < -0.12 && a < 0.45 {
                1
            } else {
                2
            };
        }
    }
    ink
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_new_shore_donor_cells_and_jitter_are_bounded() {
        let mut n = 0;
        for (by, row) in SHORE.iter().enumerate() {
            for (bx, &block) in row.iter().enumerate() {
                let b = u16::from(block);
                let Some(layout) = recipe(b) else { continue };
                for v in 0..4 {
                    for u in 0..4 {
                        let g = layout[(v * 4 + u) as usize];
                        assert_eq!(
                            site(MAP, BANK, bx as i32 * 4 + u, by as i32 * 4 + v, b, g.into()),
                            g == 88
                        );
                        n += usize::from(g == 88);
                    }
                }
            }
        }
        assert_eq!(n, 612);
        assert!(!site("MnR11C00R02", BANK, 8, 40, 0x30, 88));
        assert!(!site(MAP, BANK, 0, 0, 0x30, 88));
        assert!(!site(MAP, BANK, 156, 152, 0x32, 88));
        for y in 0..76 {
            for x in 0..78 {
                for s in stones(x, y) {
                    assert!(
                        s.cx - s.rx >= 0.
                            && s.cy - s.ry >= 0.
                            && s.cx + s.rx <= 1.
                            && s.cy + s.ry <= 1.
                    );
                }
            }
        }
        let mut counts = [0; 4];
        for y in 0..160 {
            for x in 0..160 {
                counts[stone_pixel(x, y) as usize] += 1;
            }
        }
        assert!(counts.iter().all(|&v| v > 1000));
    }
}
