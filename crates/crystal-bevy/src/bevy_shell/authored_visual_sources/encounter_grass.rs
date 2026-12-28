//! Actual d4 native all-four encounter grass roles, including deliberately
//! open sparse patches. Each complete authored 32px drawing is validated
//! before per-cell geometry is lent; visual source palettes stay untouched.

pub(super) fn native_grass(name: &str, block: u16, glyphs: &[u8; 16]) -> bool {
    match (name, block) {
        ("johto", 0xfa)
        | ("mn_boundary_safari", 0xda)
        | ("mn_headwaters", 0xc9)
        | ("mn_headwaters_thaw", 0xd3)
        | ("mn_itasca_thaw", 0xf3)
        | ("mn_north_shore", 0xea)
        | ("mn_outdoor_headwaters_stairs", 0xf5)
        | ("mn_outdoor_johto_stairs", 0xba)
        | ("mn_prairie_headwaters", 0xf8)
        | ("mn_r18_shore", 0xc4)
        | ("mn_tamarack_thaw", 0xeb) => {
            glyphs
                == &[
                    0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05, 0x04, 0x05, 0x04, 0x04, 0x04,
                    0x04, 0x05, 0x04,
                ]
        }
        ("johto", 0xfb)
        | ("mn_boundary_safari", 0xe0)
        | ("mn_headwaters", 0xbf)
        | ("mn_headwaters_thaw", 0xd2)
        | ("mn_itasca_thaw", 0xe9)
        | ("mn_north_shore", 0xe9)
        | ("mn_outdoor_headwaters_stairs", 0xf1)
        | ("mn_outdoor_johto_stairs", 0xb7)
        | ("mn_prairie_headwaters", 0xf7)
        | ("mn_r18_shore", 0xc2)
        | ("mn_tamarack_thaw", 0xea)
        | ("mn_winter_north_shore", 0xb9) => {
            glyphs
                == &[
                    0x04, 0x05, 0x04, 0x04, 0x04, 0x04, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05,
                    0x04, 0x04, 0x05,
                ]
        }
        ("johto", 0xfc)
        | ("mn_boundary_safari", 0xdb)
        | ("mn_headwaters", 0xc3)
        | ("mn_headwaters_thaw", 0xd1)
        | ("mn_itasca_thaw", 0xf6)
        | ("mn_north_shore", 0xeb)
        | ("mn_outdoor_headwaters_stairs", 0xed)
        | ("mn_outdoor_johto_stairs", 0xb9)
        | ("mn_prairie_headwaters", 0xf6)
        | ("mn_r18_shore", 0xc1)
        | ("mn_tamarack_thaw", 0xec)
        | ("mn_winter_north_shore", 0xb5) => {
            glyphs
                == &[
                    0x04, 0x04, 0x04, 0x05, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05, 0x04, 0x05,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_prairie_headwaters", 0x85) => {
            glyphs
                == &[
                    0x05, 0x05, 0x04, 0x04, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_prairie_headwaters", 0x86) => {
            glyphs
                == &[
                    0x04, 0x04, 0x05, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_prairie_headwaters", 0x8c) => {
            glyphs
                == &[
                    0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x05,
                ]
        }
        ("mn_prairie_headwaters", 0x9c) => {
            glyphs
                == &[
                    0x05, 0x04, 0x04, 0x05, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_prairie_headwaters", 0xa4) => {
            glyphs
                == &[
                    0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05,
                    0x04, 0x05, 0x05,
                ]
        }
        ("mn_prairie_headwaters", 0xb7) => {
            glyphs
                == &[
                    0x05, 0x04, 0x04, 0x04, 0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_prairie_headwaters", 0xc3) => {
            glyphs
                == &[
                    0x05, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
                    0x04, 0x04, 0x04,
                ]
        }
        ("mn_shiner_narrows", 0xdf) => {
            glyphs
                == &[
                    0x52, 0x2c, 0x52, 0x52, 0x52, 0x52, 0x2c, 0x52, 0x52, 0x52, 0x52, 0x52, 0x2c,
                    0x52, 0x52, 0x2c,
                ]
        }
        ("mn_shiner_narrows", 0xe1) => {
            glyphs
                == &[
                    0x2c, 0x52, 0x52, 0x52, 0x52, 0x52, 0x52, 0x2c, 0x52, 0x2c, 0x52, 0x52, 0x52,
                    0x52, 0x2c, 0x52,
                ]
        }
        ("mn_shiner_narrows", 0xe2) => {
            glyphs
                == &[
                    0x52, 0x52, 0x52, 0x2c, 0x2c, 0x52, 0x52, 0x52, 0x52, 0x52, 0x2c, 0x52, 0x2c,
                    0x52, 0x52, 0x52,
                ]
        }
        _ => false,
    }
}

pub(super) fn grass_roles(roles: &[String]) -> bool {
    roles.len() == 4 && roles.iter().all(|role| role == "TALL_GRASS")
}

pub(super) fn cell(glyph: u8) -> (&'static str, u16, u8) {
    match glyph {
        0x04 => ("johto", 3, 4),
        0x05 => ("johto", 2, 5),
        0x52 => ("kanto", 0x0b, 0x52),
        0x2c => ("kanto", 0x0a, 0x2c),
        _ => unreachable!("authenticated encounter grass phase"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_encounter_grass_keeps_open_phases_and_rejects_changed_source_roles() {
        let a = [5, 4, 4, 4, 4, 4, 4, 5, 4, 5, 4, 4, 4, 4, 5, 4];
        assert!(native_grass("johto", 0xfa, &a));
        assert!(native_grass("mn_boundary_safari", 0xda, &a));
        assert!(!native_grass("johto", 0xfb, &a));
        let mut bad = a;
        bad[0] = 4;
        assert!(!native_grass("johto", 0xfa, &bad));
        let mut roles = [
            "TALL_GRASS".to_owned(),
            "TALL_GRASS".to_owned(),
            "TALL_GRASS".to_owned(),
            "TALL_GRASS".to_owned(),
        ];
        assert!(grass_roles(&roles));
        roles[2] = "FLOOR".to_owned();
        assert!(!grass_roles(&roles));
        assert_eq!(cell(4), ("johto", 3, 4));
        assert_eq!(cell(5), ("johto", 2, 5));
        assert_eq!(cell(0x52), ("kanto", 0x0b, 0x52));
        assert_eq!(cell(0x2c), ("kanto", 0x0a, 0x2c));
    }
}
