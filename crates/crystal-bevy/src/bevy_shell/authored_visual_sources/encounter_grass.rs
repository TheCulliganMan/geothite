//! Actual d4 native all-four encounter grass roles, including deliberately
//! open sparse patches. Each complete authored 32px drawing is validated
//! before per-cell geometry is lent; visual source palettes stay untouched.

pub(super) fn native_grass(name: &str, block: u16, glyphs: &[u8; 16]) -> bool {
    // The southern border sheet repacks just the blades. The three exposed
    // snow pigments stay in their original positions in all three designs.
    let southern;
    let glyphs = if name == "mn_winter_border_pines_south" {
        if !glyphs.iter().all(|g| matches!(g, 0xe0..=0xe2 | 0xfb)) {
            return false;
        }
        southern = glyphs.map(|g| if g == 0xfb { 0xe3 } else { g });
        &southern
    } else {
        glyphs
    };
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
        // Sparse winter draws use three different ground pigments (e0/e1/e2),
        // while e3 is the byte-identical original Johto blade; neither snow
        // nor prairie stubble may be given the full-blade geometry.
        ("mn_headwaters_thaw", 0xcd)
        | ("mn_winter_outdoor", 0x5a)
        | ("mn_winter_gunflint", 0x74)
        | ("mn_winter_border_pines", 0x69)
        | ("mn_winter_border_pines_south", 0x49)
        | ("mn_outdoor_winter_stairs", 0xa5)
        | ("mn_tamarack_thaw", 0xe7)
        | ("mn_winter_bemidji_northwoods", 0x8e)
        | ("mn_winter_headwaters", 0x91)
        | ("mn_winter_headwaters_stairs", 0xa3)
        | ("mn_winter_iron_range", 0xb2)
        | ("mn_winter_itasca_trail", 0x97)
        | ("mn_winter_north_shore", 0xa8)
        | ("mn_winter_tamarack", 0xa4) => {
            glyphs
                == &[
                    0xe3, 0xe1, 0xe3, 0xe3, 0xe3, 0xe3, 0xe1, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe2,
                    0xe3, 0xe3, 0xe0,
                ]
        }
        ("mn_headwaters_thaw", 0xd4)
        | ("mn_winter_outdoor", 0x5e)
        | ("mn_winter_gunflint", 0x75)
        | ("mn_winter_border_pines", 0x6a)
        | ("mn_winter_border_pines_south", 0x50)
        | ("mn_iron_descent_thaw", 0xff)
        | ("mn_outdoor_winter_stairs", 0xa6)
        | ("mn_tamarack_thaw", 0xe8)
        | ("mn_winter_bemidji_northwoods", 0x92)
        | ("mn_winter_headwaters", 0x93)
        | ("mn_winter_headwaters_stairs", 0xa5)
        | ("mn_winter_iron_range", 0xac)
        | ("mn_winter_itasca_trail", 0x9c)
        | ("mn_winter_north_shore", 0xa9)
        | ("mn_winter_tamarack", 0xa9) => {
            glyphs
                == &[
                    0xe3, 0xe3, 0xe3, 0xe0, 0xe1, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe1, 0xe3, 0xe2,
                    0xe3, 0xe3, 0xe3,
                ]
        }
        ("mn_headwaters_thaw", 0xda)
        | ("mn_winter_outdoor", 0x5d)
        | ("mn_winter_gunflint", 0x73)
        | ("mn_winter_border_pines", 0x6e)
        | ("mn_winter_border_pines_south", 0x4a)
        | ("mn_outdoor_winter_stairs", 0xa2)
        | ("mn_tamarack_thaw", 0xe9)
        | ("mn_winter_bemidji_northwoods", 0x91)
        | ("mn_winter_headwaters", 0x97)
        | ("mn_winter_headwaters_stairs", 0xa1)
        | ("mn_winter_iron_range", 0xaf)
        | ("mn_winter_itasca_trail", 0x9b)
        | ("mn_winter_north_shore", 0xaa)
        | ("mn_winter_tamarack", 0xa6) => {
            glyphs
                == &[
                    0xe0, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe1, 0xe3, 0xe1, 0xe3, 0xe3, 0xe3,
                    0xe3, 0xe1, 0xe3,
                ]
        }
        ("mn_prairie_headwaters", 0xe6) => {
            glyphs
                == &[
                    0x35, 0x5b, 0x5b, 0x5b, 0x5b, 0x5b, 0x5b, 0x35, 0x5b, 0x35, 0x5b, 0x5b, 0x5b,
                    0x5b, 0x35, 0x5b,
                ]
        }
        ("mn_prairie_headwaters", 0xe7) => {
            glyphs
                == &[
                    0x5b, 0x5b, 0x5b, 0x35, 0x35, 0x5b, 0x5b, 0x5b, 0x5b, 0x5b, 0x35, 0x5b, 0x35,
                    0x5b, 0x5b, 0x5b,
                ]
        }
        ("mn_prairie_headwaters", 0xe8) => {
            glyphs
                == &[
                    0x5b, 0x35, 0x5b, 0x5b, 0x5b, 0x5b, 0x35, 0x5b, 0x5b, 0x5b, 0x5b, 0x5b, 0x35,
                    0x5b, 0x5b, 0x35,
                ]
        }
        ("mn_prairie_kanto", 0x97) => {
            glyphs
                == &[
                    0x82, 0x80, 0x82, 0x82, 0x82, 0x82, 0x80, 0x82, 0x82, 0x82, 0x82, 0x82, 0x80,
                    0x82, 0x82, 0x80,
                ]
        }
        ("mn_prairie_kanto", 0x99) => {
            glyphs
                == &[
                    0x80, 0x82, 0x82, 0x82, 0x82, 0x82, 0x82, 0x80, 0x82, 0x80, 0x82, 0x82, 0x82,
                    0x82, 0x81, 0x82,
                ]
        }
        ("mn_prairie_kanto", 0x9a) => {
            glyphs
                == &[
                    0x82, 0x82, 0x82, 0x80, 0x81, 0x82, 0x82, 0x82, 0x82, 0x82, 0x80, 0x82, 0x80,
                    0x82, 0x82, 0x82,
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
        0x04 | 0xe3 | 0xfb | 0x5b => ("johto", 3, 4),
        0x05 | 0xe0..=0xe2 | 0x35 => ("johto", 2, 5),
        0x52 | 0x82 => ("kanto", 0x0b, 0x52),
        0x2c | 0x80 | 0x81 => ("kanto", 0x0a, 0x2c),
        _ => unreachable!("authenticated encounter grass phase"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_snow_and_prairie_keep_actual_blade_and_bare_ground_phases() {
        let a = [
            0xe0, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe3, 0xe1, 0xe3, 0xe1, 0xe3, 0xe3, 0xe3, 0xe3,
            0xe1, 0xe3,
        ];
        assert!(native_grass("mn_winter_iron_range", 0xaf, &a));
        assert!(native_grass("mn_winter_gunflint", 0x73, &a));
        assert!(native_grass("mn_winter_border_pines", 0x6e, &a));
        let south = a.map(|g| if g == 0xe3 { 0xfb } else { g });
        assert!(native_grass("mn_winter_border_pines_south", 0x4a, &south));
        assert!(!native_grass("mn_winter_border_pines_south", 0x4a, &a));
        assert_eq!(cell(0xfb), cell(0xe3));
        assert!(!native_grass("mn_winter_iron_range", 0xac, &a));
        assert_eq!(cell(0xe3), ("johto", 3, 4));
        for glyph in 0xe0..=0xe2 {
            assert_eq!(cell(glyph), ("johto", 2, 5));
        }
        assert_eq!(cell(0x5b), ("johto", 3, 4));
        assert_eq!(cell(0x35), ("johto", 2, 5));
        assert_eq!(cell(0x82), ("kanto", 0x0b, 0x52));
        for glyph in [0x80, 0x81] {
            assert_eq!(cell(glyph), ("kanto", 0x0a, 0x2c));
        }
        let mut shifted = a;
        shifted[0] = 0xe3;
        assert!(!native_grass("mn_winter_iron_range", 0xaf, &shifted));
    }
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
