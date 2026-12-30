//! Voyageurs and Superior. Dry benches carry short horizontal flecks. Reflected
//! light on the two glides runs diagonally across the movement squares.

use super::super::minnesota_field_ink::stone_steps;

struct Palette {
    snow: [u32; 5],
    ice: [u32; 7],
    rock: [u32; 5],
}

const UPPER: Palette = Palette {
    snow: [0x7776ae, 0x9c99d0, 0xb2afe0, 0xc0bee9, 0xe4dcff],
    ice: [
        0x338ab4, 0x4ebdda, 0x62cde7, 0x7bdff0, 0x98ecf8, 0xbffaff, 0xf0ffff,
    ],
    rock: [0x242047, 0x494881, 0x717bd0, 0x9ecdf5, 0xe2fbff],
};

const LOWER: Palette = Palette {
    snow: [0x454b78, 0x6876a2, 0x7c8ab1, 0x8e9cbe, 0xbac5e2],
    ice: [
        0x187997, 0x2caaa9, 0x44c0b7, 0x5dd4c4, 0x78e4cc, 0xa0f6d9, 0xdbfff1,
    ],
    rock: [0x131b37, 0x2a3e70, 0x476cb0, 0x72b9d1, 0xc5f7f2],
};

// Superior has narrow dry aisles between separate sheets of lake ice.
// Ground the lower room in bluer shale so the exit stays warm by contrast.
const SUPERIOR_MOUTH: Palette = Palette {
    snow: [0x406376, 0x608697, 0x8caeb7, 0x96b6bf, 0xbad6d6],
    ice: [
        0x1b596f, 0x247f98, 0x359cb4, 0x4eb6c7, 0x70d2dc, 0x94e4e7, 0xd0f9fa,
    ],
    rock: [0x132f3f, 0x25485b, 0x34687c, 0x69aec0, 0xc3ece4],
};

const SUPERIOR_DEEP: Palette = Palette {
    snow: [0x344c6e, 0x4b6984, 0x6688a0, 0x7494ac, 0xa6bbc8],
    ice: [
        0x103b61, 0x18697c, 0x26899d, 0x38a5b3, 0x51c5c8, 0x82e0d6, 0xc5f6eb,
    ],
    rock: [0x142139, 0x223e5c, 0x406d8d, 0x5b97ad, 0xa0dad5],
};

fn snow(p: &Palette, x: i32, y: i32) -> u32 {
    // Little chipped ledges stagger down the slope. Leave open patches
    // between them so the tiny sprites and pickups have clean silhouettes.
    let row = y.div_euclid(18);
    let offset = x + 13 * row;
    let seed = (offset.div_euclid(27) * 7 + row * 3).rem_euclid(11);
    let u = offset.rem_euclid(27) - seed;
    let v = y.rem_euclid(18) - (seed * 5).rem_euclid(9);
    let shade = match (u, v) {
        (2..=5, 2) | (1..=2, 3) | (6, 3) => 4,
        (2..=6, 4) | (3..=5, 3) => 1,
        (3..=4, 5) => 0,
        (9..=10, 1) | (8, 2) if seed < 5 => 4,
        (9..=11, 3) if seed < 5 => 1,
        _ if (x + 2 * y + (x - y).div_euclid(13) * 5).rem_euclid(43) < 12 => 3,
        _ => 2,
    };
    p.snow[shade]
}

// Broken pressure seams, each with a shaded lip and a tapered side branch.
// Their anchors are independent of the repeated 8x8 tile art.
fn fissure(x: i32, y: i32) -> Option<usize> {
    let row = y.div_euclid(39);
    let offset = x + row * 21;
    let seed = (offset.div_euclid(51) * 11 - row * 17).rem_euclid(19);
    let u = offset.rem_euclid(51) - 2 - seed;
    let v = y.rem_euclid(39) - 3 - (seed * 7).rem_euclid(14);
    if !(0..=26).contains(&u) || !(0..=20).contains(&v) {
        return None;
    }
    let u = if seed % 2 == 0 { u } else { 26 - u };
    let axis = match u {
        0..=8 => 3 + u / 2,
        9..=14 => 7 + (u - 8),
        15..=18 => 13,
        _ => 13 + (u - 18) / 2,
    };
    match v - axis {
        0 if (3..=20).contains(&u) => Some(0),
        0 => Some(1),
        1 if (4..=16).contains(&u) => Some(5),
        _ if (9..=16).contains(&u) && v == 17 - u => Some(1),
        _ => None,
    }
}

fn glide(p: &Palette, x: i32, y: i32) -> u32 {
    // Broad translucent blue planes crossed by sparse, tapered reflected
    // light and pressure seams. The directional slant still distinguishes
    // the actual native sliding lane from adjacent snowy walking benches,
    // but no high-contrast candy stripes are tiled over the whole lake.
    let along = x - y;
    let bend = (along.rem_euclid(86) - 43).abs() / 9
        - ((along + 17).rem_euclid(38) - 19).abs() / 7;
    let diagonal = x + y + bend;
    let band = diagonal.div_euclid(57);
    let stripe = diagonal.rem_euclid(57);
    let offset = (band * 29).rem_euclid(71);
    let phase = (along + offset).rem_euclid(113);
    let plane = (diagonal + (along + 7).div_euclid(31)).rem_euclid(73);
    let shade = match (stripe, phase) {
        (5, 28..=43) | (36, 76..=84) => 6,
        (5..=6, 18..=52) | (36..=37, 65..=94) => 5,
        (3..=8, 11..=60) | (34..=39, 59..=102) => 4,
        (1..=10, 6..=69) | (32..=41, 51..=110) => 3,
        _ if plane < 12 => 1,
        _ => 2,
    };
    p.ice[fissure(x, y).unwrap_or(shade)]
}

// Each blocked quadrant of a mixed ice block is a single crystal outcrop.
// A low contact shadow belongs entirely to that same movement square.
const STOP: [&[u8; 16]; 16] = [
    b"......####......",
    b".....#WWWL#.###.",
    b"....#WWLLLM#WL#.",
    b"..##WLLMMMDWLM#.",
    b".#WL#LLMMMDLMMD#",
    b"#WLLM#LMMMDLMDD#",
    b"#WLLMM#LMMDMMDD#",
    b"#LLMMMD#LMDMMDD#",
    b"#LMMMMDD#LDMMDD#",
    b".#MMMDDDD#DMMDD#",
    b".#MMDDDDDD#DDD#.",
    b"..#DDDDDDDMD##..",
    b"..##DDDDDD##ss..",
    b"..ss######sss...",
    b"...sssssssss....",
    b".....sssss......",
];

fn stop(p: &Palette, x: i32, y: i32, on_ice: bool) -> u32 {
    let column = x.rem_euclid(16) as usize;
    let row = y.rem_euclid(16) as usize;
    let mirrored = (x.div_euclid(16) + y.div_euclid(16)).rem_euclid(3) == 0;
    match STOP[row][if mirrored { 15 - column } else { column }] {
        b'#' => p.rock[0],
        b'D' => p.rock[1],
        b'M' => p.rock[2],
        b'L' => p.rock[3],
        b'W' => p.rock[4],
        b's' if on_ice => p.ice[0],
        b's' => p.snow[0],
        _ if on_ice => glide(p, x, y),
        _ => snow(p, x, y),
    }
}

// Sheer south face on either side of the stair. The lip catches the light
// before the darker vertical striations and the narrow shadow at the foot.
fn shelf(p: &Palette, x: i32, y: i32) -> u32 {
    let row = y.rem_euclid(16);
    let split = (x + row / 4).rem_euclid(16);
    let tip = (split - 8).abs();
    let shade = match (row, split) {
        (0 | 15, _) | (13..=14, 0..=2 | 12..=15) => 0,
        (1, _) | (2..=4, 2..=8) => 4,
        (2..=4, _) => 3,
        (_, 0) => 0,
        (5..=11, 1..=2) => 3,
        (5..=10, 3..=6) if row + split < 13 => 2,
        (5..=12, _) if row + tip < 11 => 3,
        _ if row >= 6 && row + tip < 14 => 2,
        _ => 1,
    };
    p.rock[shade]
}

fn brass(p: &Palette) -> [u32; 4] {
    [0xffebaa, 0xe9a460, 0x85525c, p.rock[0]]
}

fn relief(p: &Palette, tile: u16, x: i32, y: i32, source: [u8; 3]) -> u32 {
    // Retain the native ladder, exit, stair rails and wall outlines.
    // Warm metal distinguishes traversable fittings from the ice.
    let [r, g, b] = source.map(u16::from);
    let shade = match r + 2 * g + b {
        0..=300 => 0,
        301..=650 => 1,
        651..=850 => 2,
        _ => 3,
    };
    if matches!(
        tile,
        0x0a | 0x0b | 0x1a | 0x1b | 0x2a | 0x2b | 0x3a | 0x3b | 0xae | 0xaf | 0xbe | 0xbf
    ) {
        return brass(p)[3 - shade];
    }
    let glint = (x + y + 5 * y.div_euclid(16)).rem_euclid(23);
    p.rock[if shade >= 2 && glint < 5 {
        shade + 1
    } else {
        shade
    }]
}

pub(super) fn pixel(
    map: &str,
    block: u16,
    tile: u16,
    x: i32,
    y: i32,
    source: [u8; 3],
) -> Option<[u8; 3]> {
    let p = match map {
        "MnVoyageursIce1F" => &UPPER,
        "MnVoyageursIceB1F" => &LOWER,
        "MnSuperiorIceCave1F" => &SUPERIOR_MOUTH,
        "MnSuperiorIceCaveB1F" => &SUPERIOR_DEEP,
        _ => return None,
    };
    let color = match (block, tile) {
        (0x1f | 0x2c..=0x2f | 0x44, 0xc6 | 0xc7 | 0xd6 | 0xd7) => glide(p, x, y),
        (0x44, 0x30 | 0x31) => match x.rem_euclid(8) {
            1 => p.ice[0],
            2 => p.ice[5],
            _ => glide(p, x, y),
        },
        (0x2c..=0x2f, 0x82 | 0x83 | 0x92 | 0x93) => stop(p, x, y, true),
        (0x18 | 0x1a | 0x1e, 0xc4 | 0xc5 | 0xd4 | 0xd5)
        | (0x1a, 0x82 | 0x83 | 0x92 | 0x93) => stop(p, x, y, false),
        (0x46, 0x32 | 0x33) | (0x12 | 0x3e, 0x80 | 0x81 | 0x90 | 0x91) => shelf(p, x, y),
        // The outer rails keep their highlights from the source.
        (0x12, 0xae | 0xaf | 0xbe | 0xbf) if (1..15).contains(&x.rem_euclid(16)) => {
            let u = x.rem_euclid(16) as usize;
            let v = y.rem_euclid(16) as usize;
            brass(p)[stone_steps::shade(u, v)]
        }
        (0x02..=0x18 | 0x1a..=0x1e | 0x3e | 0x46, 0x12 | 0x19 | 0x9a | 0x9b | 0xaa | 0xab) => {
            snow(p, x, y)
        }
        (0x03..=0x0e | 0x12 | 0x19 | 0x1e | 0x3e | 0x45 | 0x46, _) => relief(p, tile, x, y, source),
        _ => return None,
    };
    let [_, r, g, b] = color.to_be_bytes();
    Some([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_lanes_share_a_world_pattern_but_not_the_snow_palette() {
        for (map, p) in [("MnVoyageursIce1F", &UPPER), ("MnVoyageursIceB1F", &LOWER)] {
            let mut seen = [false; 7];
            assert!(p.snow.iter().all(|c| !p.ice.contains(c)));
            for y in 0..96 {
                for x in 0..96 {
                    let [_, r, g, b] = glide(p, x, y).to_be_bytes();
                    let rgb = [r, g, b];
                    assert_eq!(pixel(map, 0x1f, 0xc6, x, y, [0; 3]), Some(rgb));
                    assert_eq!(pixel(map, 0x2c, 0xd7, x, y, [255; 3]), Some(rgb));
                    let i = p
                        .ice
                        .iter()
                        .position(|&c| c == glide(p, x, y))
                        .expect("slide color");
                    seen[i] = true;
                }
            }
            assert!(seen.into_iter().all(|used| used));
        }
    }

    #[test]
    fn voyageurs_ice_reflections_remain_sparse_nonrepeating_and_readable() {
        for p in [&UPPER, &LOWER] {
            let mut bright = 0;
            let mut repeats = 0;
            let mut seams = 0;
            for y in 0..128 {
                for x in 0..128 {
                    let color=glide(p,x,y);
                    bright += usize::from(color == p.ice[5] || color == p.ice[6]);
                    repeats += usize::from(color == glide(p,x+32,y+32));
                    seams += usize::from(color == p.ice[0]);
                }
            }
            assert!(bright > 80 && bright < 128*128/12);
            assert!(repeats < 128*128*8/10);
            assert!(seams > 40, "real pressure fissures remain visible");
        }
    }

    #[test]
    fn mixed_blocks_keep_their_stops_and_native_stairs_keep_contrast() {
        for map in ["MnVoyageursIce1F", "MnVoyageursIceB1F"] {
            for (block, tile, x, y) in [
                (0x2c, 0x82, 7, 7),
                (0x2d, 0x82, 7, 23),
                (0x2e, 0x82, 23, 7),
                (0x2f, 0x82, 23, 23),
            ] {
                assert_ne!(
                    pixel(map, block, tile, x, y, [0; 3]),
                    pixel(map, 0x1f, 0xc6, x, y, [0; 3])
                );
            }
            let stair = |source| pixel(map, 0x12, 0xae, 16, 16, source);
            assert_ne!(stair([41, 0, 74]), stair([206, 255, 255]));
            assert_ne!(
                stair([206, 255, 255]),
                pixel(map, 0x46, 0x32, 0, 16, [206, 255, 255])
            );
            for block in 0x47..=0x49 {
                assert!(pixel(map, block, 0x3c, 0, 0, [0; 3]).is_none());
            }
        }
        assert!(pixel("IcePath1F", 0x1f, 0xc6, 0, 0, [0; 3]).is_none());
    }
}
