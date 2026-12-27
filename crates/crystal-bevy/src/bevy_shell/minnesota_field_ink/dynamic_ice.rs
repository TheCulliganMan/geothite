//! Quiet, translucent lake ice. A pair of sparse fracture systems is
//! sampled at world-space pixels, without random state or tile-local noise.
//! Native authored ice courses and fishing holes retain their existing art.
pub(super) fn palette(night: bool) -> [[u8; 3]; 4] {
    if night {
        [
            [91, 119, 163],
            [118, 145, 185],
            [61, 91, 137],
            [42, 70, 114],
        ]
    } else {
        [
            [187, 222, 237],
            [218, 241, 248],
            [131, 179, 207],
            [73, 133, 172],
        ]
    }
}

fn hash(a: i32, b: i32, seed: u32) -> u32 {
    let mut n = (a as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add((b as u32).wrapping_mul(0x85eb_ca6b))
        .wrapping_add(seed);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^ (n >> 15)
}

/// Signed distance from irregular oblique pressure fractures. Endpoints are
/// shared by neighboring spans, so no 8px or 16px repetition is possible.
fn course(a: i32, b: i32, pitch: i32, span: i32, seed: u32, secondary: bool) -> u8 {
    let line = a.div_euclid(pitch);
    let segment = b.div_euclid(span);
    let t = b.rem_euclid(span);
    let offset = |s| (hash(line, s, seed) % 39) as i32 - 19;
    // Nearest fracture stays well inside its pitch strip (±19 px).
    let x0 = pitch / 2 + offset(segment);
    let x1 = pitch / 2 + offset(segment + 1);
    if secondary && hash(line, segment, seed ^ 0x6e74_82b1) % 5 < 2 {
        return 0;
    }
    let d = a.rem_euclid(pitch) - (x0 * (span - t) + x1 * t).div_euclid(span);
    if d == 0 {
        2
    } else if d == -1 || d == -2 && t % 11 < 5 {
        1
    } else {
        0
    }
}

pub(super) fn ink(x: i32, y: i32) -> u8 {
    // Fractures run in different oblique directions and intersect
    // occasionally, rather than repeating on a regular diagonal hatch.
    let primary = course(x + y.div_euclid(3), y, 101, 54, 0x17c2_a64d, false);
    let secondary = course(y - x.div_euclid(2), x, 149, 71, 0x74d1_365f, true);
    primary.max(secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_ice_is_pale_blue_and_not_snow() {
        for night in [false, true] {
            let [base, rim, seam, shore] = palette(night);
            assert!(base[2] - base[0] >= 49);
            assert!(rim[2] >= base[2] && rim[0] > base[0]);
            assert!(seam[0] < base[0] && shore[0] < seam[0]);
        }
    }

    #[test]
    fn pressure_fractures_are_sparse_continuous_and_not_metatile_repetitions() {
        let area = 512 * 512;
        let mut counts = [0; 4];
        for y in 0..512 {
            for x in 0..512 {
                let index = ink(x, y);
                counts[usize::from(index)] += 1;
                if index == 2 {
                    assert!(
                        (-2..=2).any(|dx| ink(x + dx, y + 1) == 2
                            || ink(x + 1, y + dx) == 2
                            || ink(x - 1, y + dx) == 2
                            || ink(x + dx, y - 1) == 2),
                        "isolated crack pixel {x},{y}"
                    );
                }
            }
        }
        assert!(counts[0] > area * 93 / 100, "ice is too busy: {counts:?}");
        assert!(counts[2] > area / 200, "no readable fractures");
        let differs = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| ink(x, y) != ink(x + 16, y))
            .count();
        assert!(differs > 50);
    }

    #[test]
    fn route_sections_share_one_world_pixel_phase() {
        use super::super::world_art_south::chart_origin;
        let west = chart_origin("MnR20C00R00");
        let east = chart_origin("MnR20C01R00");
        let south = chart_origin("MnR20C00R01");
        assert_eq!(east[0] * 8 - west[0] * 8, 1024);
        assert_eq!(south[1] * 8 - west[1] * 8, 768);
        // The neighboring section's own sample equals the continuation of
        // the prior section with the same world coordinate.
        for y in 0..64 {
            assert_eq!(ink(east[0] * 8, y), ink(west[0] * 8 + 1024, y));
        }
    }
}
