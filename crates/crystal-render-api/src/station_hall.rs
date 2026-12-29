//! Source-authenticated presentation catalog of the five Glacier Line halls.
//! No track, passenger, warp, or train-controller mutation is involved.
pub mod depot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Winona,
    StCloud,
    Staples,
    DetroitLakes,
    UnionDepot,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Floor {
    Platform,
    Hall,
    Garden,
}
impl Station {
    pub fn named(map: &str) -> Option<Self> {
        Some(match map {
            "MnWinonaStation" => Self::Winona,
            "MnStCloudStation" => Self::StCloud,
            "MnStaplesStation" => Self::Staples,
            "MnDetroitLakesStation" => Self::DetroitLakes,
            "MnStPaulUnionDepot" => Self::UnionDepot,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Winona => "WINONA",
            Self::StCloud => "ST CLOUD",
            Self::Staples => "STAPLES",
            Self::DetroitLakes => "DETROIT LAKES",
            Self::UnionDepot => "UNION DEPOT",
        }
    }
    pub fn size(self) -> [i32; 2] {
        match self {
            Self::Winona => [40, 36],
            Self::StCloud => [40, 40],
            Self::Staples => [36, 36],
            Self::DetroitLakes => [48, 40],
            Self::UnionDepot => [64, 48],
        }
    }
    pub fn train_x(self) -> i32 {
        if self == Self::UnionDepot { 20 } else { 8 }
    }

    /// Metatile occupied by the branch station's schedule and call bell.
    pub fn call_desk(self) -> Option<[usize; 2]> {
        Some(match self {
            Self::DetroitLakes => [9, 5],
            Self::StCloud => [3, 8],
            Self::Staples => [8, 5],
            Self::Winona => [8, 7],
            Self::UnionDepot => return None,
        })
    }
    pub fn accent(self) -> [u8; 3] {
        match self {
            Self::Winona => [106, 51, 48],
            Self::StCloud => [53, 83, 110],
            Self::Staples => [115, 79, 44],
            Self::DetroitLakes => [36, 102, 101],
            Self::UnionDepot => [47, 67, 98],
        }
    }
    pub fn palette(self, f: Floor) -> [[u8; 3]; 4] {
        match f {
            Floor::Platform => match self {
                Self::Winona => [
                    [112, 102, 90],
                    [160, 147, 130],
                    [192, 180, 160],
                    [231, 211, 154],
                ],
                Self::StCloud => [
                    [104, 115, 125],
                    [152, 165, 174],
                    [188, 202, 207],
                    [231, 211, 154],
                ],
                Self::Staples => [
                    [119, 110, 94],
                    [164, 151, 125],
                    [202, 187, 155],
                    [231, 211, 154],
                ],
                Self::DetroitLakes => [
                    [95, 116, 122],
                    [145, 167, 170],
                    [183, 202, 199],
                    [231, 211, 154],
                ],
                Self::UnionDepot => [
                    [112, 113, 112],
                    [164, 162, 151],
                    [205, 201, 182],
                    [239, 216, 155],
                ],
            },
            Floor::Garden => [
                [91, 115, 87],
                [129, 151, 110],
                [163, 175, 124],
                [197, 195, 145],
            ],
            Floor::Hall => match self {
                Self::Winona => [
                    [115, 80, 64],
                    [160, 113, 88],
                    [202, 163, 132],
                    [235, 207, 167],
                ],
                Self::StCloud => [
                    [100, 104, 109],
                    [151, 156, 158],
                    [190, 190, 183],
                    [223, 220, 205],
                ],
                Self::Staples => [
                    [118, 86, 53],
                    [156, 119, 75],
                    [199, 161, 110],
                    [225, 189, 138],
                ],
                Self::DetroitLakes => [
                    [79, 107, 106],
                    [121, 154, 153],
                    [163, 190, 179],
                    [217, 224, 194],
                ],
                Self::UnionDepot => [
                    [104, 106, 119],
                    [157, 157, 151],
                    [212, 207, 188],
                    [242, 230, 199],
                ],
            },
        }
    }
}
// Every row is the original packed complete 4x4 tile, owner bitset and
// exact FLOOR mask derived from all four collision quadrants of that source.
#[rustfmt::skip]
const FLOORS:&[(u16,u8,u16,[u8;16])]=&[
    (0x04,0x1f,0xffff,[50,50,50,50,51,51,51,51,62,62,62,62,62,62,62,62]),
    (0x06,0x1f,0x00ff,[62,62,62,62,62,62,62,62,8,8,8,8,24,24,24,24]),
    (0x07,0x1f,0xcccc,[53,54,62,62,55,56,62,62,57,58,62,62,59,60,62,62]),
    (0x08,0x18,0x00cc,[53,54,62,62,55,56,62,62,57,58,8,8,59,60,24,24]),
    (0x0b,0x1f,0xffff,[62,62,62,62,62,62,62,62,62,62,62,62,51,51,51,51]),
    (0x19,0x10,0xffff,[87,87,87,87,87,87,87,87,87,87,87,87,87,87,87,87]),
    (0x1c,0x1f,0xffff,[86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86]),
    (0x1d,0x08,0xcccc,[72,73,86,86,88,89,86,86,74,75,86,86,90,91,86,86]),
    (0x1e,0x08,0x3333,[86,86,72,73,86,86,88,89,86,86,74,75,86,86,90,91]),
    (0x21,0x18,0xcccc,[80,81,87,87,82,83,87,87,82,83,87,87,84,85,87,87]),
    (0x22,0x18,0x3333,[87,87,80,81,87,87,82,83,87,87,82,83,87,87,84,85]),
    (0x23,0x08,0xff00,[80,81,80,81,84,85,84,85,87,87,87,87,87,87,87,87]),
    (0x24,0x1f,0xff00,[48,48,48,48,48,48,48,48,86,86,86,86,86,86,86,86]),
    (0x25,0x1f,0xff00,[78,79,78,79,94,95,94,95,86,86,86,86,86,86,86,86]),
    (0x26,0x12,0xcccc,[72,73,86,86,88,89,86,86,16,1,86,86,90,91,86,86]),
    (0x27,0x12,0x3333,[86,86,72,73,86,86,88,89,86,86,16,1,86,86,90,91]),
    (0x40,0x1f,0xff00,[132,133,134,135,136,137,138,139,86,86,86,86,86,86,86,86]),
    (0x4c,0x08,0xffff,[236,235,234,233,232,231,231,230,229,231,231,228,227,226,225,224]),
    (0x4d,0x08,0xff00,[48,48,48,48,48,48,48,48,229,231,231,228,227,226,225,224]),
    (0x4e,0x08,0x3333,[236,235,80,81,232,231,82,83,229,231,82,83,227,226,84,85]),
    (0x4f,0x08,0xff00,[64,65,64,65,66,67,66,67,229,231,231,228,227,226,225,224]),
    (0x50,0x08,0xcccc,[80,81,234,233,82,83,231,230,82,83,231,228,84,85,225,224]),
    (0x51,0x08,0x00ff,[236,235,234,233,232,231,231,230,14,14,14,14,30,30,30,30]),
    (0x56,0x02,0xffff,[195,194,195,194,193,192,193,192,195,194,195,194,193,192,193,192]),
    (0x57,0x02,0xcccc,[80,81,195,194,82,83,193,192,82,83,195,194,84,85,193,192]),
    (0x58,0x02,0xff00,[64,65,64,65,66,67,66,67,195,194,195,194,193,192,193,192]),
    (0x59,0x02,0x00ff,[195,194,195,194,193,192,193,192,14,14,14,14,30,30,30,30]),
    (0x5e,0x10,0xffff,[187,186,185,184,183,182,182,180,127,182,182,126,125,124,123,122]),
    (0x5f,0x10,0xff00,[80,81,80,81,84,85,84,85,127,182,182,126,125,124,123,122]),
    (0x60,0x10,0xff00,[64,65,64,65,66,67,66,67,127,182,182,126,125,124,123,122]),
    (0x61,0x10,0x3333,[187,186,68,128,183,182,69,129,127,182,68,128,125,124,69,129]),
    (0x62,0x10,0x3333,[187,186,68,128,183,182,69,129,127,182,70,130,125,124,71,131]),
    (0x63,0x10,0xffcc,[80,81,185,184,82,83,182,180,84,85,182,126,61,61,123,122]),
    (0x64,0x10,0xcccc,[80,81,185,184,82,83,182,180,82,83,182,126,84,85,123,122]),
    (0x65,0x10,0x3333,[187,186,80,81,183,182,82,83,127,182,82,83,125,124,84,85]),
    (0x66,0x10,0x00ff,[187,186,185,184,183,182,182,180,14,14,14,14,30,30,30,30]),
    (0x69,0x04,0xffff,[117,116,115,117,115,117,117,116,117,116,115,117,115,117,117,116]),
    (0x6a,0x04,0xff00,[64,65,64,65,66,67,66,67,117,116,115,117,115,117,117,116]),
    (0x6b,0x04,0xcccc,[80,81,115,117,82,83,117,116,82,83,115,117,84,85,117,116]),
    (0x6c,0x04,0x00ff,[117,116,115,117,115,117,117,116,14,14,14,14,30,30,30,30]),
    (0x6f,0x01,0xffff,[108,107,106,105,104,103,103,102,101,103,103,100,99,98,97,96]),
    (0x70,0x01,0xcccc,[80,81,106,105,82,83,103,102,82,83,103,100,84,85,97,96]),
    (0x71,0x01,0xff00,[64,65,64,65,66,67,66,67,101,103,103,100,99,98,97,96]),
    (0x72,0x01,0x00ff,[108,107,106,105,104,103,103,102,14,14,14,14,30,30,30,30]),
];
pub fn floor(s: Station, b: u16, col: u8, row: u8, glyph: Option<u16>) -> Option<Floor> {
    if col >= 4 || row >= 4 {
        return None;
    }
    // Earning the local Last Post stamp only changes the upper two rows.
    let b = match (s, b) {
        (Station::UnionDepot, 0x73 | 0x78) if row >= 2 && col >= 2 => 0x24,
        (Station::UnionDepot, 0x74 | 0x75) if row >= 2 => 0x5f,
        (Station::UnionDepot, 0x76 | 0x77) if row >= 2 => 0x60,
        (Station::Winona, 0x41)
        | (Station::UnionDepot, 0x42)
        | (Station::StCloud, 0x43)
        | (Station::Staples, 0x44)
        | (Station::DetroitLakes, 0x45) if row >= 2 => 0x40,
        _ => b,
    };
    let i = usize::from(row) * 4 + usize::from(col);
    let own = 1u8 << (s as u8);
    let &(_, _, mask, tiles) = FLOORS.iter().find(|r| r.0 == b && r.1 & own != 0)?;
    if mask & (1 << i) == 0 || glyph.is_some_and(|v| v != u16::from(tiles[i])) {
        return None;
    }
    Some(if matches!(b, 4 | 6 | 7 | 8 | 0x0b) {
        Floor::Platform
    } else if s == Station::UnionDepot && matches!(b, 0x19 | 0x21 | 0x22 | 0x23) {
        Floor::Garden
    } else {
        Floor::Hall
    })
}
pub fn ink(s: Station, f: Floor, x: i32, z: i32) -> usize {
    let grain = (x * 19 + z * 31 + x * z).rem_euclid(97);
    match f {
        Floor::Platform => {
            if matches!(z, 56 | 57 | 104 | 105 | 128 | 129) {
                3
            } else if x.rem_euclid(16) == 0 || z.rem_euclid(16) == 0 {
                1
            } else if grain == 1 {
                0
            } else {
                2
            }
        }
        Floor::Garden => {
            if (x + z).rem_euclid(16) == 0 || grain == 3 {
                1
            } else if grain == 1 {
                3
            } else {
                2
            }
        }
        Floor::Hall => match s {
            Station::Winona => {
                if z.rem_euclid(8) == 0
                    || (x + z.div_euclid(8).rem_euclid(2) * 8).rem_euclid(16) == 0
                {
                    1
                } else if grain == 1 {
                    0
                } else {
                    2
                }
            }
            Station::StCloud => {
                if x.rem_euclid(16) == 0 || z.rem_euclid(16) == 0 {
                    1
                } else if grain < 3 {
                    3
                } else {
                    2
                }
            }
            Station::Staples => {
                if x.rem_euclid(6) == 0
                    || (z + x.div_euclid(6).rem_euclid(2) * 12).rem_euclid(24) == 0
                {
                    1
                } else if grain == 3 {
                    0
                } else {
                    2
                }
            }
            Station::DetroitLakes => {
                if x.rem_euclid(16) == 0 || z.rem_euclid(16) == 0 {
                    1
                } else if (x.rem_euclid(16) + z.rem_euclid(16)) == 15 {
                    3
                } else {
                    2
                }
            }
            Station::UnionDepot => {
                if x.rem_euclid(24) == 0 || z.rem_euclid(24) == 0 {
                    1
                } else if (x.rem_euclid(24) + z.rem_euclid(24)).abs_diff(24) < 2
                    && x.rem_euclid(24) < 5
                {
                    0
                } else {
                    2
                }
            }
        },
    }
}
pub fn letter(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        _ => [0; 5],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_doors_or_track_are_floors() {
        for s in [
            Station::Winona,
            Station::StCloud,
            Station::Staples,
            Station::DetroitLakes,
            Station::UnionDepot,
        ] {
            assert_eq!(floor(s, 0x04, 1, 0, Some(50)), Some(Floor::Platform));
            assert!(floor(s, 0x04, 1, 0, Some(51)).is_none());
            assert!(floor(s, 0x11, 0, 3, None).is_none());
            assert!(floor(s, 0x14, 1, 2, None).is_none());
            assert!(floor(s, 0x06, 0, 3, None).is_none());
        }
        assert!(floor(Station::Winona, 0x5e, 0, 0, None).is_none());
        assert!(Station::named("GoldenrodMagnetTrainStation").is_none());
    }
}
/// Original painted block addresses in order across the north wall.
pub fn rear(s: Station) -> &'static [u16] {
    match s {
        Station::Winona => &[0x6d, 0x6e, 0x68, 0x5d, 0x4a, 0x55, 0x4a, 0x49, 0x4a, 0x49],
        Station::StCloud => &[0x52, 0x47, 0x53, 0x54, 0x4a, 0x55, 0x4a, 0x49, 0x4a, 0x49],
        Station::Staples => &[0x67, 0x47, 0x68, 0x5d, 0x4b, 0x49, 0x4a, 0x49, 0x4a],
        Station::DetroitLakes => &[
            0x46, 0x47, 0x48, 0x49, 0x4a, 0x49, 0x4b, 0x49, 0x4a, 0x49, 0x4a, 0x49,
        ],
        Station::UnionDepot => &[
            0x5a, 0x49, 0x5b, 0x5c, 0x5b, 0x5d, 0x4a, 0x49, 0x4b, 0x49, 0x4a, 0x49, 0x4a, 0x49,
            0x4a, 0x49,
        ],
    }
}

#[rustfmt::skip]
const REAR:&[(u16,[u8;16])]=&[
    (0x46,[207,206,206,205,204,203,202,201,204,200,199,201,198,197,197,196]),
    (0x47,[250,249,248,249,246,245,244,245,246,242,241,242,240,239,238,239]),
    (0x48,[248,247,254,254,244,243,253,252,241,243,253,252,238,237,251,251]),
    (0x49,[250,249,248,247,246,245,244,243,246,242,241,243,240,239,238,237]),
    (0x4a,[254,254,254,254,253,252,253,252,253,252,253,252,251,251,251,251]),
    (0x4b,[223,222,221,220,219,218,217,216,215,214,213,212,211,210,209,208]),
    (0x52,[207,206,206,205,204,191,190,201,204,189,188,201,198,197,197,196]),
    (0x53,[248,249,248,247,244,245,244,243,241,242,241,243,238,239,238,237]),
    (0x54,[254,254,254,254,253,252,253,252,253,252,253,252,251,251,251,251]),
    (0x55,[223,222,221,220,219,218,217,216,215,214,213,212,211,210,209,208]),
    (0x5a,[207,206,206,205,204,121,120,201,204,119,118,201,198,197,197,196]),
    (0x5b,[254,254,250,249,253,252,246,245,253,252,246,242,251,251,240,239]),
    (0x5c,[248,249,248,247,244,245,244,243,241,242,241,243,238,239,238,237]),
    (0x5d,[248,247,254,254,244,243,253,252,241,243,253,252,238,237,251,251]),
    (0x67,[207,206,206,205,204,112,111,201,204,110,109,201,198,197,197,196]),
    (0x68,[248,249,248,249,244,245,244,245,241,242,241,242,238,239,238,239]),
    (0x6d,[207,206,206,205,204,63,52,201,204,35,34,201,198,197,197,196]),
    (0x6e,[254,254,250,249,253,252,246,245,253,252,246,242,251,251,240,239]),
];
/// Recover the verified drawing at the given position within a north-wall block.
pub fn rear_glyph(block: u16, col: u8, row: u8) -> Option<u16> {
    if col >= 4 || row >= 4 {
        return None;
    }
    let (_, tiles) = REAR.iter().find(|r| r.0 == block)?;
    Some(u16::from(tiles[usize::from(row) * 4 + usize::from(col)]))
}

/// The depot's existing central winged railway mosaic is a named source
/// landmark, not an empty replacement floor. Retain its authored image.
pub fn floor_allowed_at(s: Station, [x, z]: [i32; 2]) -> bool {
    s != Station::UnionDepot || !(25..=38).contains(&x) || !(27..=32).contains(&z)
}
