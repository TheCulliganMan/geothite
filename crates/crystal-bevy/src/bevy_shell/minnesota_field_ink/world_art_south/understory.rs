//! Low plants in mixed blocks share the grass behind the neighboring crowns.
//! Keep their two lower quadrants independent. The pine trail has pairs of
//! mushroom patches as well as a single patch next to a trunk.

use super::{BattleTransitionTile, Color, Light};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::bevy_shell::minnesota_field_ink) enum Plant {
    Brush,
    RedCaps,
    GoldCaps,
}

pub(in crate::bevy_shell::minnesota_field_ink) fn beds(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    roles: &[String],
) -> Option<[Option<Plant>; 4]> {
    if !roles.iter().map(String::as_str).eq(["WALL"; 4]) {
        return None;
    }
    if bank == "mn_outdoor_johto_stairs" {
        return driftless_beds(block, art);
    }
    if !art[..8].iter().all(|g| matches!(g, 0xf0..=0xfe)) {
        return None;
    }
    let mut plants = [None; 4];
    for col in [0, 2] {
        let glyphs = [art[8 + col], art[9 + col], art[12 + col], art[13 + col]];
        if glyphs.iter().all(|g| matches!(g, 0xf0..=0xfe)) {
            continue;
        }
        let plant = match (bank, block, col, glyphs) {
            ("mn_headwaters", 0xb1 | 0xb7, _, [0xe7, 0xe6, 0xe9, 0xe8])
            | ("mn_headwaters", 0xb2 | 0xb3, 0, [0xe7, 0xe6, 0xe9, 0xe8]) => Plant::RedCaps,
            ("mn_headwaters", 0xb0 | 0xb8, 0, [0xeb, 0xea, 0xe9, 0xe8])
            | ("mn_headwaters", 0xb4..=0xb6, 2, [0xeb, 0xea, 0xe9, 0xe8]) => Plant::GoldCaps,
            ("mn_headwaters", 0xaf | 0xb9, 0, [0xef, 0xee, 0xed, 0xec]) => Plant::Brush,
            ("mn_outdoor_headwaters_stairs", _, _, _) => {
                let (x, expected) = match block {
                    0xc7 | 0xd4 | 0xde => (0, [0xef, 0xee, 0xed, 0xec]),
                    0xd5 | 0xe3 => (0, [0x73, 0x70, 0x6f, 0x6e]),
                    0xd1 | 0xdb | 0xe4 => (2, [0x73, 0x70, 0x6f, 0x6e]),
                    0xd9 | 0xe5 => (0, [0xe1, 0xe0, 0xd5, 0xd4]),
                    0xca | 0xd7 => (2, [0xe1, 0xe0, 0xd5, 0xd4]),
                    _ => return None,
                };
                if col != x || glyphs != expected {
                    return None;
                }
                Plant::Brush
            }
            _ => return None,
        };
        plants[2 + col / 2] = Some(plant);
    }
    Some(plants)
}

// Route 1 and Brainerd pack the same staggered boughs as the solid stands, with
// one or both lower quadrants replaced by a clump of mushrooms.
fn driftless_beds(block: u16, art: &[u8; 16]) -> Option<[Option<Plant>; 4]> {
    use Plant::{GoldCaps, RedCaps};

    let (reversed, left, right) = match block {
        0xa7 => (false, Some(GoldCaps), None),
        0xa8 => (false, None, Some(RedCaps)),
        0xa9 => (true, Some(RedCaps), Some(RedCaps)),
        0xaa => (true, Some(RedCaps), None),
        0xab => (false, Some(RedCaps), None),
        0xac => (false, None, Some(GoldCaps)),
        0xad => (true, Some(GoldCaps), None),
        0xae => (false, Some(RedCaps), Some(RedCaps)),
        0xaf => (true, None, Some(GoldCaps)),
        _ => return None,
    };
    let tops = if reversed {
        [0xcb, 0xca, 0xcb, 0xc9]
    } else {
        [0xcb, 0xc9, 0xcb, 0xca]
    };
    if art[..4] != tops || art[4..8] != [0xc8, 0x9f, 0xc8, 0x9f] {
        return None;
    }
    for (col, plant) in [(0, left), (2, right)] {
        let expected = match plant {
            Some(RedCaps) => [0x7f, 0x7e, 0x7d, 0x7c],
            Some(GoldCaps) => [0x7b, 0x7a, 0x7d, 0x7c],
            _ => [0xc8, 0x9f, 0x9e, 0x9d],
        };
        if [art[8 + col], art[9 + col], art[12 + col], art[13 + col]] != expected {
            return None;
        }
    }
    Some([None, None, left, right])
}

const CAPS: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0000333300000000",
    b"0003112130000000",
    b"0031122223000000",
    b"0312212212300000",
    b"0322222222333300",
    b"0033111133122130",
    b"0000333312212223",
    b"0000323003333300",
    b"0100323000323000",
    b"0030323010323010",
    b"0131223111323100",
    b"0013331111333100",
    b"0000113333110000",
    b"0000000010000000",
    b"0000000000000000",
];

pub(in crate::bevy_shell::minnesota_field_ink) fn rochester_mushrooms(
    frame: &mut BattleTransitionTile,
    position: [i32; 2],
    block: u16,
    lawn: Color,
    light: Light,
    snow: bool,
) {
    let plant = if block == 0xa1 {
        Plant::GoldCaps
    } else {
        Plant::RedCaps
    };
    mushrooms(frame, position, plant, lawn, light, snow);
}

pub(in crate::bevy_shell::minnesota_field_ink) fn mushrooms(
    frame: &mut BattleTransitionTile,
    [x, y]: [i32; 2],
    plant: Plant,
    lawn: Color,
    light: Light,
    snow: bool,
) {
    let low = y.rem_euclid(2) != 0;
    let ink = match (snow, low, plant) {
        (true, true, _) => [[196, 219, 231], [147, 181, 198], [78, 103, 117]],
        (true, false, _) => [[254, 254, 253], [175, 202, 226], [82, 95, 120]],
        (false, true, _) => [[117, 181, 82], [246, 210, 144], [58, 79, 56]],
        (false, false, Plant::GoldCaps) => [[255, 238, 166], [238, 156, 42], [114, 70, 36]],
        (false, false, _) => [[255, 224, 172], [233, 77, 56], [111, 49, 48]],
    };
    frame.palette = light.illuminate([lawn, ink[0], ink[1], ink[2]]);
    frame.palette[0] = lawn;
    let mirrored = x.div_euclid(2) % 2 != 0;
    let left = x.rem_euclid(2) as usize * 8;
    let top = usize::from(low) * 8;
    frame.indices = std::array::from_fn(|i| {
        let u = left + i % 8;
        CAPS[top + i / 8][if mirrored { 15 - u } else { u }] - b'0'
    });
}

#[cfg(test)]
mod tests {
    use super::{Plant, beds};

    #[test]
    fn route_one_mixed_pines_preserve_the_mushroom_quadrants() {
        const BANK: &str = "mn_outdoor_johto_stairs";
        let mut roles = ["WALL"; 4].map(String::from);
        let mut glyphs = [
            0xcb, 0xca, 0xcb, 0xc9, 0xc8, 0x9f, 0xc8, 0x9f, 0x7f, 0x7e, 0x7f, 0x7e, 0x7d, 0x7c,
            0x7d, 0x7c,
        ];
        let caps = Some(Plant::RedCaps);
        assert!(beds(BANK, 0xa9, &glyphs, &roles) == Some([None, None, caps, caps]));
        glyphs[10..12].copy_from_slice(&[0xc8, 0x9f]);
        glyphs[14..].copy_from_slice(&[0x9e, 0x9d]);
        assert!(beds(BANK, 0xaa, &glyphs, &roles) == Some([None, None, caps, None]));
        assert!(beds(BANK, 0xa9, &glyphs, &roles).is_none());
        assert!(beds("johto_modern", 0xaa, &glyphs, &roles).is_none());
        roles[3] = "FLOOR".into();
        assert!(beds(BANK, 0xaa, &glyphs, &roles).is_none());
    }
}
