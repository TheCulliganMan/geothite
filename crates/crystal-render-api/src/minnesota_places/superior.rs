//! Low freestanding ridges interrupt the ice lanes of Superior. The
//! edges of the cavern, plaque, hanging frost and ladders stay separate.

/// Form of a blocked two-by-two walking plot in Superior's ice chambers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ridge {
    Rift,
    Crown,
    Moraine,
    Splinter,
}

/// Resolve a single glyph of the original 32-pixel ice wall drawing.
/// Coordinates are eight-pixel glyph positions within the owning room.
pub fn ridge(map: &str, [x, y]: [i32; 2], block: u16, glyph: u16) -> Option<Ridge> {
    const WALL: [u16; 16] = [
        0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8, 0xf7,
        0xfa, 0xfa, 0xfa, 0xfa, 0xfa, 0xf6, 0xf5, 0xf4,
    ];
    if block != 0x48 || glyph != WALL[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize] {
        return None;
    }
    match (map, x.div_euclid(4), y.div_euclid(4)) {
        ("MnSuperiorIceCave1F", 2 | 10, 7) | ("MnSuperiorIceCaveB1F", 3 | 8, 7) => {
            Some(Ridge::Rift)
        }
        ("MnSuperiorIceCave1F", 3 | 9, 7) | ("MnSuperiorIceCaveB1F", 7, 7) => Some(Ridge::Crown),
        ("MnSuperiorIceCave1F", 6, 4) | ("MnSuperiorIceCaveB1F", 11, 6) => Some(Ridge::Moraine),
        ("MnSuperiorIceCaveB1F", 2, 7) => Some(Ridge::Splinter),
        _ => None,
    }
}
