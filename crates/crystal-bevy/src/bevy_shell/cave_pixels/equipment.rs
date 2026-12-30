//! Original industrial pixel art over exact native machinery source courses.
use super::{Color, Site, Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Frame,
    Retracted,
    Console,
    GuardTop,
    GuardBottom,
    RailRight,
    RailHigh,
    Winch,
    TwinRail,
    VentGauge,
    VentDuct,
    Brace,
    Valve,
    GrateLow,
    GrateRight,
    GrateBottom,
    GrateHigh,
}

fn source(map: &str, block: u16) -> Option<(Role, [u8; 16])> {
    use Role::*;
    Some(match (map, block) {
        ("MnIronDrillCore", 0x12) => (
            Frame,
            [
                0x2e, 0x2e, 0x3d, 0x2e, 0x34, 0x34, 0x3e, 0x34, 0x42, 0x3f, 0x41, 0x42, 0x45, 0x43,
                0x44, 0x45,
            ],
        ),
        ("MnIronDrillCore", 0x16) => (
            Retracted,
            [
                0x2e, 0x3d, 0x2e, 0x2f, 0x34, 0x3e, 0x34, 0x2f, 0x35, 0x41, 0x35, 0x2f, 0x3c, 0x44,
                0x3c, 0x2f,
            ],
        ),
        ("MnIronDrillCore", 0x43) => (
            Frame,
            [
                0x2e, 0x3d, 0x2e, 0x2e, 0x34, 0x3e, 0x34, 0x34, 0x3f, 0x41, 0x42, 0x3f, 0x43, 0x44,
                0x45, 0x43,
            ],
        ),
        ("MnIronDrillCore", 0x44) => (
            Frame,
            [
                0x2e, 0x2e, 0x3d, 0x2e, 0x34, 0x34, 0x3e, 0x34, 0x42, 0x3f, 0x41, 0x42, 0x45, 0x43,
                0x44, 0x45,
            ],
        ),
        ("MnIronDrillCore", 0x45) => (
            Retracted,
            [
                0x2e, 0x3d, 0x2e, 0x2f, 0x34, 0x3e, 0x34, 0x2f, 0x35, 0x41, 0x35, 0x2f, 0x3c, 0x44,
                0x3c, 0x2f,
            ],
        ),
        ("MnIronDrillCore", 0x46) => (
            Console,
            [
                0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        ("MnIronDrillCore", 0x50) => (
            Console,
            [
                0xfe, 0xfd, 0xfa, 0xf9, 0xfc, 0xfb, 0xf8, 0xf7, 0x4e, 0x4f, 0x50, 0x51, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        ("MnIronDrillCore", 0x51) => (
            GuardTop,
            [
                0xf6, 0xf5, 0xf6, 0xf5, 0xf4, 0xf3, 0xf4, 0xf3, 0x42, 0x3f, 0x41, 0x42, 0x45, 0x43,
                0x44, 0x45,
            ],
        ),
        ("MnIronDrillCore", 0x52) => (
            GuardTop,
            [
                0xf6, 0xf5, 0xf6, 0xf5, 0xf4, 0xf3, 0xf4, 0xf3, 0x3f, 0x41, 0x42, 0x3f, 0x43, 0x44,
                0x45, 0x43,
            ],
        ),
        ("MnIronDrillCore", 0x53) => (
            GuardBottom,
            [
                0x2e, 0x2e, 0x3d, 0x2e, 0x34, 0x34, 0x3e, 0x34, 0xf6, 0xf5, 0xf6, 0xf5, 0xf4, 0xf3,
                0xf4, 0xf3,
            ],
        ),
        ("MnIronDrillCore", 0x54) => (
            GuardBottom,
            [
                0x2e, 0x3d, 0x2e, 0x2e, 0x34, 0x3e, 0x34, 0x34, 0xf6, 0xf5, 0xf6, 0xf5, 0xf4, 0xf3,
                0xf4, 0xf3,
            ],
        ),
        ("MnIronDrillCore", 0x4a) => (
            GrateRight,
            [
                0x01, 0x01, 0x56, 0x57, 0x01, 0x01, 0x58, 0x59, 0x01, 0x01, 0x56, 0x57, 0x01, 0x01,
                0x58, 0x59,
            ],
        ),
        ("MnIronDrillCore", 0x49) => (
            GrateBottom,
            [
                0x5a, 0x5a, 0x5a, 0x5a, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x56, 0x57, 0x01, 0x01,
                0x58, 0x59,
            ],
        ),
        ("MnIronDrillCore", 0x4b) => (
            GrateHigh,
            [
                0x01, 0x01, 0x56, 0x57, 0x01, 0x01, 0x58, 0x59, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery", 0x40) => (
            Winch,
            [
                0x00, 0x00, 0x00, 0x00, 0x02, 0x03, 0x06, 0x08, 0x09, 0x11, 0x12, 0x13, 0x18, 0x19,
                0x2c, 0x2d,
            ],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery", 0x41) => (
            TwinRail,
            [
                0x2e, 0x2f, 0x2e, 0x2f, 0x34, 0x2f, 0x34, 0x2f, 0x35, 0x2f, 0x35, 0x2f, 0x3c, 0x2f,
                0x3c, 0x2f,
            ],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery", 0x52) => (
            RailHigh,
            [
                0x01, 0x01, 0x5b, 0x5c, 0x01, 0x01, 0x5d, 0x5e, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery", 0x53) => (
            RailRight,
            [
                0x01, 0x01, 0x5b, 0x5c, 0x01, 0x01, 0x5b, 0x5c, 0x01, 0x01, 0x5b, 0x5c, 0x01, 0x01,
                0x5b, 0x5c,
            ],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery", 0x54) => (
            RailRight,
            [
                0x15, 0x15, 0x5b, 0x5c, 0x15, 0x15, 0x5b, 0x5c, 0x15, 0x15, 0x5b, 0x5c, 0x15, 0x15,
                0x5b, 0x5c,
            ],
        ),
        ("MnIronVentilation", 0x40) => (
            Winch,
            [
                0x00, 0x00, 0x00, 0x00, 0x02, 0x03, 0x06, 0x08, 0x09, 0x11, 0x12, 0x13, 0x18, 0x19,
                0x2c, 0x2d,
            ],
        ),
        ("MnIronVentilation", 0x41) => (
            TwinRail,
            [
                0x2e, 0x2f, 0x2e, 0x2f, 0x34, 0x2f, 0x34, 0x2f, 0x35, 0x2f, 0x35, 0x2f, 0x3c, 0x2f,
                0x3c, 0x2f,
            ],
        ),
        ("MnIronVentilation", 0x43) => (
            VentGauge,
            [
                0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x45, 0x46, 0x26, 0x26, 0x47, 0x48,
                0x26, 0x26,
            ],
        ),
        ("MnIronVentilation", 0x44) => (
            VentDuct,
            [
                0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x49, 0x49, 0x49, 0x49, 0x4a, 0x4a,
                0x4a, 0x4a,
            ],
        ),
        ("MnIronVentilation", 0x4d) => (
            VentDuct,
            [
                0x57, 0x57, 0x57, 0x57, 0x58, 0x58, 0x58, 0x58, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        ("MnIronVentilation", 0x50) => (
            Brace,
            [
                0xf2, 0xf1, 0xf0, 0xef, 0xee, 0xed, 0xec, 0xeb, 0xea, 0xe9, 0xe8, 0xe7, 0xe6, 0xe5,
                0xe4, 0xe3,
            ],
        ),
        ("MnIronSump", 0x41) => (
            TwinRail,
            [
                0x2e, 0x2f, 0x2e, 0x2f, 0x34, 0x2f, 0x34, 0x2f, 0x35, 0x2f, 0x35, 0x2f, 0x3c, 0x2f,
                0x3c, 0x2f,
            ],
        ),
        ("MnIronSump", 0x48) => (
            Valve,
            [
                0x4d, 0x4e, 0x4b, 0x4b, 0x4f, 0x50, 0x4c, 0x4c, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26,
                0x26, 0x26,
            ],
        ),
        ("MnIronSump", 0x4f) => (
            GrateLow,
            [
                0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x61, 0x62, 0x01, 0x01, 0x63, 0x64,
                0x01, 0x01,
            ],
        ),
        ("MnIronSump", 0x50) => (
            GrateRight,
            [
                0x01, 0x01, 0x61, 0x62, 0x01, 0x01, 0x63, 0x64, 0x01, 0x01, 0x61, 0x62, 0x01, 0x01,
                0x63, 0x64,
            ],
        ),
        ("MnIronSump", 0x51) => (
            GrateBottom,
            [
                0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x61, 0x62, 0x01, 0x01,
                0x63, 0x64,
            ],
        ),
        ("MnIronSump", 0x52) => (
            RailRight,
            [
                0x01, 0x01, 0x65, 0x66, 0x01, 0x01, 0x65, 0x66, 0x01, 0x01, 0x65, 0x66, 0x01, 0x01,
                0x65, 0x66,
            ],
        ),
        ("MnIronSump", 0x53) => (
            RailHigh,
            [
                0x01, 0x01, 0x65, 0x66, 0x01, 0x01, 0x65, 0x66, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
                0x01, 0x01,
            ],
        ),
        _ => return None,
    })
}

// All opaque new metal is confined to the existing machinery glyphs. Mixed
// land/equipment blocks return None on the native floor, water and rock cells.
pub(super) fn pixel(style: Style, site: Site, x: i32, y: i32) -> Option<Color> {
    if site.outside {
        return None;
    }
    if let Some(paint) = super::haulage::pixel(style.map, site, x, y) {
        return Some(paint);
    }
    let (role, glyphs) = source(style.map, site.block)?;
    let col = site.x.rem_euclid(4);
    let row = site.y.rem_euclid(4);
    if glyphs[(row * 4 + col) as usize] != site.tile {
        return None;
    }
    let x = x.rem_euclid(32);
    let y = y.rem_euclid(32);
    use Role::*;
    const DARK: Color = [21, 29, 39];
    const SHADE: Color = [43, 56, 65];
    const STEEL: Color = [79, 100, 107];
    const LIT: Color = [144, 170, 170];
    const GOLD: Color = [239, 176, 79];
    const RUST: Color = [131, 80, 50];
    const TEAL: Color = [99, 216, 198];
    let rivet = |x: i32, y: i32| (x == 2 || x == 29) && (y == 2 || y == 29);
    let rail = |u: i32, v: i32| {
        if u == 2 || u == 13 {
            LIT
        } else if (3..=5).contains(&u) || (10..=12).contains(&u) {
            STEEL
        } else if (u == 1 || u == 14) || v.rem_euclid(8) == 7 {
            DARK
        } else if v.rem_euclid(8) <= 1 {
            RUST
        } else if v.rem_euclid(8) == 2 {
            SHADE
        } else {
            DARK
        }
    };
    let hazard = |x: i32, y: i32| {
        if y.rem_euclid(16) == 0 || y.rem_euclid(16) == 15 {
            LIT
        } else if (x + y).rem_euclid(12) < 5 {
            GOLD
        } else {
            SHADE
        }
    };
    let frame = |x: i32, y: i32, retracted: bool| {
        if rivet(x, y) {
            LIT
        } else if x < 2 || x > 29 || y == 0 || y == 31 {
            DARK
        } else if x == 3 || x == 28 || y == 1 || y == 30 {
            LIT
        } else if x < 7 || x > 24 {
            if y % 8 == 4 { RUST } else { STEEL }
        } else if retracted {
            if (12..=19).contains(&x) {
                if y % 4 == 0 { LIT } else { STEEL }
            } else {
                SHADE
            }
        } else if (14..=17).contains(&x) {
            if y % 6 == 0 { LIT } else { STEEL }
        } else if y > 21 && y < 27 {
            if (9..=12).contains(&x) || (19..=22).contains(&x) {
                GOLD
            } else {
                DARK
            }
        } else if y % 8 == 0 {
            STEEL
        } else {
            DARK
        }
    };
    Some(match role {
        Frame => frame(x, y, false),
        Retracted => frame(x, y, true),
        GuardTop => {
            if y < 16 {
                hazard(x, y)
            } else {
                frame(x, y, false)
            }
        }
        GuardBottom => {
            if y >= 16 {
                hazard(x, y)
            } else {
                frame(x, y, false)
            }
        }
        Console => {
            if y >= 24 {
                return None;
            }
            if x == 0 || x == 31 || y == 0 || y == 23 {
                DARK
            } else if y == 1 || x == 1 || x == 30 {
                LIT
            } else if y < 15 && x < 15 && x > 2 {
                if y == 2 || y == 14 || x == 3 || x == 14 {
                    GOLD
                } else if (x - 8) * (x - 8) + (y - 8) * (y - 8) < 14 {
                    GOLD
                } else {
                    RUST
                }
            } else if y < 15 && x >= 17 {
                if y == 2 || y == 14 || x == 17 || x == 29 {
                    STEEL
                } else if y == 11 || (x >= 20 && x < 26 && y == 8 + (x - 20) % 3) {
                    TEAL
                } else {
                    DARK
                }
            } else if y > 17 && y < 21 && x % 7 < 4 {
                if x > 21 { GOLD } else { TEAL }
            } else {
                SHADE
            }
        }
        TwinRail => rail(x % 16, y),
        RailRight => {
            if col < 2 {
                return None;
            }
            rail(x % 16, y)
        }
        RailHigh => {
            if col < 2 || row >= 2 {
                return None;
            }
            rail(x % 16, y)
        }
        Winch => {
            if y < 8 || y == 31 {
                DARK
            } else if x == 1 || y == 8 || x == 30 {
                LIT
            } else if (x - 20) * (x - 20) + (y - 18) * (y - 18) < 55 {
                if (x - 20) * (x - 20) + (y - 18) * (y - 18) < 12 {
                    GOLD
                } else if (x + y) % 5 == 0 {
                    LIT
                } else {
                    STEEL
                }
            } else if x > 5 && x < 12 && y > 12 && y < 25 {
                if y % 4 == 0 { RUST } else { DARK }
            } else {
                SHADE
            }
        }
        VentGauge => {
            if col >= 2 || row < 2 {
                return None;
            }
            let (u, v) = (x, y - 16);
            if u == 0 || u == 15 || v == 0 || v == 15 {
                DARK
            } else if u == 1 || v == 1 {
                LIT
            } else if (u - 8) * (u - 8) + (v - 8) * (v - 8) < 29 {
                if u == 8 || u + v == 16 { TEAL } else { SHADE }
            } else {
                STEEL
            }
        }
        VentDuct => {
            let upper = site.block == 0x4d;
            if (upper && row >= 2) || (!upper && row < 2) {
                return None;
            }
            let v = y % 16;
            if v == 0 || v == 15 {
                DARK
            } else if v == 1 || v == 14 {
                LIT
            } else if x % 8 < 2 {
                STEEL
            } else if v % 4 == 0 {
                SHADE
            } else {
                DARK
            }
        }
        Brace => {
            if y < 4 {
                hazard(x, y)
            } else if x < 3 || x > 28 || y > 28 {
                DARK
            } else if x < 6 || x > 25 || ((x - y).abs() < 2) || ((31 - x - y).abs() < 2) {
                STEEL
            } else if (x - y).abs() == 2 || (31 - x - y).abs() == 2 {
                LIT
            } else {
                SHADE
            }
        }
        Valve => {
            if row >= 2 {
                return None;
            }
            if x >= 16 {
                if y == 5 || y == 11 {
                    LIT
                } else if (6..=10).contains(&y) {
                    STEEL
                } else {
                    DARK
                }
            } else {
                let d = (x - 7) * (x - 7) + (y - 7) * (y - 7);
                if (22..=50).contains(&d) || d < 5 {
                    RUST
                } else if d < 50 && (x == 7 || y == 7) {
                    GOLD
                } else {
                    DARK
                }
            }
        }
        GrateLow | GrateRight | GrateBottom | GrateHigh => {
            if (role == GrateLow && (col >= 2 || row < 2))
                || (role != GrateLow && col < 2)
                || (role == GrateBottom && row < 2)
                || (role == GrateHigh && row >= 2)
            {
                return None;
            }
            let (u, v) = (x % 16, y % 16);
            if u == 0 || v == 0 || u == 15 || v == 15 {
                DARK
            } else if u == 1 || v == 1 {
                LIT
            } else if v % 5 < 2 {
                STEEL
            } else {
                DARK
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equipment_guard_preserves_floor_and_fails_closed_on_changed_glyph() {
        let style = Style::room("MnIronSump", "mn_iron_sump_rock").unwrap();
        let site = |x, y, tile| Site {
            x,
            y,
            block: 0x53,
            tile,
            surface: super::super::Surface::Native,
            rock: [false; 4],
            bank: [false; 8],
            south: [false; 3],
            outside: false,
        };
        assert!(pixel(style, site(2, 0, 0x65), 16, 0).is_some());
        assert!(pixel(style, site(2, 0, 0x01), 16, 0).is_none());
        assert!(pixel(style, site(0, 0, 0x01), 0, 0).is_none());
        assert!(pixel(style, site(2, 2, 0x01), 16, 16).is_none());
        let left_grate = |x, tile| Site {
            block: 0x4f,
            x,
            y: 2,
            tile,
            ..site(0, 2, 0x61)
        };
        assert!(pixel(style, left_grate(0, 0x61), 0, 16).is_some());
        assert!(pixel(style, left_grate(2, 0x01), 16, 16).is_none());
    }
    #[test]
    fn live_drill_numeric_states_and_room_specific_native_courses_are_distinct() {
        assert_eq!(
            source("MnIronDrillCore", 0x12),
            source("MnIronDrillCore", 0x44)
        );
        assert_eq!(
            source("MnIronDrillCore", 0x16),
            source("MnIronDrillCore", 0x45)
        );
        assert_ne!(
            source("MnIronDrillCore", 0x12),
            source("MnIronDrillCore", 0x16)
        );
        assert_eq!(
            source("MnIronHaulage", 0x41),
            source("MnIronPumpGallery", 0x41)
        );
        assert_eq!(source("MnIronSump", 0x40), None);
        assert_eq!(source("MnMinneapolisPulseLab", 0x41), None);
    }
}
