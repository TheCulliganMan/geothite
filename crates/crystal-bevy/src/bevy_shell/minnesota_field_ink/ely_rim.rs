//! LCD-only angular Ely shoreline. The shared dimensional stones remain unchanged.
use super::ResolvedRenderSource;
use crate::bevy_shell::tileset_collision_tokens;
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b) ^ seed;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

#[derive(Clone, Copy)]
struct Slab {
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    max_corner: i32,
    edge_corner: i32,
}
struct Pattern {
    slabs: [Slab; 3],
    len: usize,
}
impl Pattern {
    fn new(qx: i32, qy: i32, mut water: impl FnMut(i32, i32) -> bool) -> Self {
        let h = hash(qx, qy, 0xe17a317b);
        let (mut dx, mut dy) = (0i32, 0i32);
        for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if water(qx + a, qy + b) {
                dx -= a;
                dy -= b;
            }
        }
        if dx == 0 && dy == 0 {
            dx = ((h >> 8) & 1) as i32 * 2 - 1;
            dy = ((h >> 9) & 1) as i32 * 2 - 1;
        }
        dx = dx.clamp(-1, 1);
        dy = dy.clamp(-1, 1);
        let main = [(7, 7, 6, 4), (8, 9, 5, 5), (7, 8, 6, 5)][(h % 3) as usize];
        let slabs = std::array::from_fn(|i| {
            let (mut cx, mut cy, rx, ry) = [main, (3, 12, 3, 3), (13, 3, 2, 2)][i];
            cx += (if i == 0 { dx } else { 0 }) + ((h >> (5 + i * 3)) & 3) as i32 - 1;
            cy += (if i == 0 { dy } else { 0 }) + ((h >> (13 + i * 2)) & 3) as i32 - 1;
            let style = f64::from(((h >> (i * 5)) & 3) as i32);
            let area = f64::from(rx * ry);
            Slab {
                cx: cx.clamp(rx, 15 - rx),
                cy: cy.clamp(ry, 15 - ry),
                rx,
                ry,
                // Preserve the reviewed floating threshold exactly, but quantize
                // once since all pixel corner scores are integers.
                max_corner: (area * (1.40 + style * 0.10)).floor() as i32,
                edge_corner: (area * (1.15 + style * 0.10)).ceil() as i32,
            }
        });
        Self {
            slabs,
            len: if (h >> 16) & 3 == 0 { 2 } else { 3 },
        }
    }
    fn ink(&self, u: i32, v: i32) -> u8 {
        let mut ink = 0;
        for s in &self.slabs[..self.len] {
            let d = u - s.cx;
            let e = v - s.cy;
            let a = d.abs();
            let b = e.abs();
            let corner = a * s.ry + b * s.rx;
            if a <= s.rx && b <= s.ry && corner <= s.max_corner {
                let edge = a == s.rx || b == s.ry || corner >= s.edge_corner;
                ink = if (edge && (d >= 0 || e >= 0)) || e >= s.ry - 1 {
                    3
                } else if e < 0 && d < s.rx - 1 && (e <= -s.ry + 2 || d <= -s.rx + 1) {
                    1
                } else {
                    2
                };
            }
        }
        ink
    }
}
fn raw_water(source: &ResolvedRenderSource<'_>, qx: i32, qy: i32) -> bool {
    if !(0..78).contains(&qx) || !(0..76).contains(&qy) {
        return false;
    }
    let Some(&block) = source.map.blocks.get((qy / 2 * 39 + qx / 2) as usize) else {
        return false;
    };
    tileset_collision_tokens(source.tileset, block)
        .and_then(|r| r.get((qy % 2 * 2 + qx % 2) as usize))
        .is_some_and(|v| v == "WATER")
}
// Caller has already authenticated exact map+bank+glyph88+BUOY+layout+mask
// and priority. This changes only its existing 64 indices, never palette or alpha.
pub(super) fn indices(source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> [u8; 64] {
    let pattern = Pattern::new(x.div_euclid(2), y.div_euclid(2), |qx, qy| {
        raw_water(source, qx, qy)
    });
    std::array::from_fn(|i| {
        pattern.ink(
            x.rem_euclid(2) * 8 + (i % 8) as i32,
            y.rem_euclid(2) * 8 + (i / 8) as i32,
        )
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::ely_shore_rim as rim;
    const SHORE: [[u8; 39]; 38] =
        include!("../../../../../planning/minnesota/regions/arrowhead/ely.rs");
    fn water(qx: i32, qy: i32) -> bool {
        if !(0..78).contains(&qx) || !(0..76).contains(&qy) {
            return false;
        }
        let b = SHORE[(qy / 2) as usize][(qx / 2) as usize];
        let m = match b {
            0x30 => 8,
            0x31 => 12,
            0x32 => 4,
            0x34 => 10,
            0x35 => 15,
            0x36 => 5,
            0x38 => 2,
            0x39 => 3,
            0x3a => 1,
            0x54 => 15,
            0x55 => 15,
            0x58 => 15,
            0x59 => 15,
            0x96 => 15,
            0x97 => 15,
            0x98 => 15,

            _ => 0,
        };
        m & (1 << (qy % 2 * 2 + qx % 2)) != 0
    }
    #[test]
    fn ely_lcd_rim_exact_buoy_coverage_and_study_ink() {
        let mut waters = 0;
        let mut quads = 0;
        let mut fp = 0xcbf29ce484222325u64;
        let mut colors = [0; 4];
        for qy in 0..76 {
            for qx in 0..78 {
                waters += usize::from(water(qx, qy));
                let b = SHORE[(qy / 2) as usize][(qx / 2) as usize] as u16;
                if !rim::site(rim::MAP, rim::BANK, qx * 2, qy * 2, b, 88) {
                    continue;
                }
                assert!(!water(qx, qy));
                quads += 1;
                let pattern = Pattern::new(qx, qy, water);
                for v in 0..16 {
                    for u in 0..16 {
                        let ink = pattern.ink(u, v);
                        colors[ink as usize] += 1;
                        fp = (fp ^ u64::from(ink)).wrapping_mul(0x100000001b3);
                    }
                }
            }
        }
        assert_eq!((waters, quads), (723, 153));
        assert!(colors.iter().all(|&n| n > 1000));
        assert_eq!(fp, 0x161bdc94d9db7aae);
    }
}
