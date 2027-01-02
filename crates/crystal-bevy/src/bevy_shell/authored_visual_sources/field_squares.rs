//! The outdoor path builder copies 16px squares into spare 32px blocks.
//! Match all four drawings against the sheet's paint and the live roles.
//! Only the geometry is normalized. A changed gate gets its own drawing.

use super::Drawing;
use crate::bevy_shell::route_geology::{NOTICE, TREE, quadrant};

// Private to the cached drawing table. Never published as a tileset.
pub(super) const MARKER: &str = "mn_field_squares";
const CUT: [u8; 4] = [0x13, 0x15, 0x45, 0x1d];
const BROADLEAF: [u8; 4] = [0x40, 0x41, 0x50, 0x51];
const SHRUB: [u8; 4] = [0x2d, 0x2e, 0x3d, 0x3e];
const ICE: [u8; 4] = [0xe4, 0xe5, 0xe5, 0xe4];
const SNOW: [[u8; 4]; 4] = [
    [0xe0, 0xe1, 0xe1, 0xe0], [0xe0, 0xe0, 0xe1, 0xe1],
    [0xe0, 0xe1, 0xe2, 0xe1], [0xe1, 0xe1, 0xe1, 0xe0],
];

#[derive(Clone, Copy)]
pub(super) enum Paint {
    Meadow,
    Prairie,
    Headwaters,
    IronRange,
    Mine,
    Tamarack,
    Gunflint,
    Border,
    SouthBorder,
    NorthShore,
    Narrows,
}

impl Paint {
    pub(super) fn for_sheet(bank: &str) -> Option<Self> {
        Some(match bank {
            "mn_outdoor_johto_stairs" | "mn_outdoor_headwaters_stairs" | "mn_headwaters"
            | "mn_north_shore" | "mn_r18_shore" | "mn_itasca_thaw" | "mn_boundary_safari"
            | "johto_glacier_rail" | "mn_detroit_lakes_glacier_rail" => Self::Meadow,
            "mn_prairie_headwaters" => Self::Prairie,
            "mn_headwaters_thaw" => Self::Headwaters,
            "mn_winter_iron_range" => Self::IronRange,
            "mn_iron_descent_thaw" => Self::Mine,
            "mn_winter_tamarack" => Self::Tamarack,
            "mn_winter_gunflint" | "mn_winter_outdoor" => Self::Gunflint,
            "mn_winter_border_pines" => Self::Border,
            "mn_winter_border_pines_south" => Self::SouthBorder,
            "mn_winter_north_shore" | "mn_outdoor_winter_stairs" => Self::NorthShore,
            "mn_shiner_narrows" | "kanto_glacier_rail" => Self::Narrows,
            _ => return None,
        })
    }

    fn square(self, role: &str, art: [u8; 4]) -> Option<[u8; 4]> {
        use Paint::{
            Border, Gunflint, Headwaters, IronRange, Meadow, Mine, Narrows, NorthShore, Prairie,
            SouthBorder, Tamarack,
        };

        // A wall copied from the top quarter of a tall tree fills exactly
        // one movement square. Its neighbor can be a path or even open ice.
        Some(match (self, role, art) {
            (Narrows, "WALL", BROADLEAF) => BROADLEAF,
            (Narrows, "CUT_TREE", SHRUB) => SHRUB,
            (Narrows, "FLOOR", [0x2c, 0x2c, 0x2c, 0x2c]) => art,
            (Narrows, "FLOOR", [0x39, 0x39, 0x39, 0x39]) => art,
            (Narrows, "TALL_GRASS", [0x52, 0x52, 0x52, 0x52]) => art,
            (Narrows, _, _) => return None,

            (Meadow | Prairie, "WALL", [0x1e, 0x1f, 0x2e, 0x2f])
            | (Headwaters | Tamarack | Mine, "WALL", [0xe6, 0xe7, 0xe8, 0xe9])
            | (Mine, "WALL", [0xe8, 0xe9, 0xea, 0xeb])
            | (IronRange, "WALL", [0xe4, 0xe5, 0xe6, 0xe7])
            | (Gunflint | Border | NorthShore, "WALL", [0xe6, 0xe7, 0xea, 0xeb])
            | (Meadow, "HEADBUTT_TREE", [0xc0, 0x1f, 0xc1, 0xc2])
            | (Meadow | Prairie | NorthShore, "HEADBUTT_TREE", TREE)
            | (Gunflint | Border | NorthShore, "HEADBUTT_TREE", [0xfa, 0xfb, 0xfc, 0xfd])
            | (SouthBorder, "HEADBUTT_TREE", [0xf3, 0xf4, 0xf5, 0xf6]) => TREE,

            (Meadow | Prairie | Headwaters | NorthShore, "CUT_TREE", CUT)
            | (Gunflint, "CUT_TREE", [0x54, 0x55, 0x56, 0x57])
            | (Border, "CUT_TREE", [0xff, 0x60, 0x61, 0x62]) => CUT,

            (Meadow | Prairie, "FLOOR", [5, 5, 5, 5])
            | (Prairie, "FLOOR", [0x35, 0x35, 0x35, 0x35])
            | (Border, "FLOOR", [0xfe, 0xfe, 0xfe, 0xfe]) => [5; 4],
            (IronRange | Mine | Tamarack | Gunflint | Border | SouthBorder | NorthShore, "FLOOR", _)
                if SNOW.contains(&art) => [5; 4],
            (Mine, "FLOOR", [0xe5, 0xe4, 0xe4, 0xe4]) => [5; 4],
            (Meadow | Prairie | NorthShore, "FLOOR", [6, 6, 6, 6])
            | (Headwaters | Mine, "FLOOR", [0xec, 0xec, 0xec, 0xec]) => [6; 4],
            (Meadow | Prairie, "TALL_GRASS", [4, 4, 4, 4])
            | (Gunflint | Border | NorthShore | IronRange | Tamarack, "TALL_GRASS",
                [0xe3, 0xe3, 0xe3, 0xe3]) => [4; 4],
            (Gunflint | Border | NorthShore, "ICE", ICE) => ICE,
            (Meadow | Headwaters, "WALL", NOTICE)
            | (Gunflint | Border | NorthShore, "WALL", [0xf6, 0xf7, 0xf8, 0xf9]) => NOTICE,
            _ => return None,
        })
    }

    pub(super) fn drawing(
        self,
        block: u16,
        art: &[u8; 16],
        roles: &[String],
    ) -> Option<Drawing<'static>> {
        if roles.len() != 4 {
            return None;
        }
        // The two surveyed mine verges have their own positional and
        // indexed-pixel checks. Never retry those blocks as generic trees.
        if matches!(self, Self::Mine) && !matches!(block, 0xd8 | 0xdb | 0xdd | 0xde | 0xe9) {
            return None;
        }
        let mut squares = [[0; 4]; 4];
        for (q, role) in roles.iter().enumerate() {
            let face = quadrant(art, q);
            // The terrace renderer already builds the vertical jump face.
            // Only retire its painted strip together with the takeoff.
            squares[q] = match (self, role.as_str(), face) {
                (Self::Meadow, "HOP_DOWN", [5, 5, 5, 5])
                    if q < 2 && roles[q + 2] == "WALL"
                        && quadrant(art, q + 2) == [5, 5, 0x4c, 0x4c] => [5; 4],
                (Self::Meadow, "WALL", [5, 5, 0x4c, 0x4c])
                    if q >= 2 && roles[q - 2] == "HOP_DOWN" => face,
                (Self::Meadow, "WALL", [0x3b, 6, 0x3b, 6])
                    if q % 2 == 0 && roles[q + 1] == "HOP_LEFT" => [6; 4],
                (Self::Meadow, "HOP_LEFT", [6, 6, 6, 6])
                    if q % 2 == 1 && roles[q - 1] == "WALL"
                        && quadrant(art, q - 1) == [0x3b, 6, 0x3b, 6] => [6; 4],
                (Self::NorthShore, "HOP_RIGHT", [6, 6, 6, 6])
                    if q % 2 == 0 && roles[q + 1] == "WALL"
                        && quadrant(art, q + 1) == [6, 0x3d, 6, 0x3d] => [6; 4],
                (Self::NorthShore, "WALL", [6, 0x3d, 6, 0x3d])
                    if q % 2 == 1 && roles[q - 1] == "HOP_RIGHT" => [6; 4],
                _ => self.square(role, face)?,
            };
            if squares[q] == NOTICE && !matches!(q, 0 | 3) {
                return None;
            }
        }
        // Leave whole fields, water, structures and dedicated cover drawings
        // with their own builders. Only composed scenery needs this adapter.
        if !squares.iter().any(|s| matches!(*s, TREE | CUT | BROADLEAF | SHRUB | NOTICE)) {
            return None;
        }
        if matches!(self, Self::Mine) {
            for q in 0..2 {
                if quadrant(art, q) == [0xe6, 0xe7, 0xe8, 0xe9]
                    && quadrant(art, q + 2) == [0xe8, 0xe9, 0xea, 0xeb]
                {
                    squares[q] = [0x1e, 0x1f, 0x2e, 0x2f];
                    squares[q + 2] = [0x2e, 0x2f, 0x3e, 0x3f];
                }
            }
        }
        let glyphs = std::array::from_fn(|i| squares[i / 8 * 2 + i % 4 / 2][i / 4 % 2 * 2 + i % 2]);
        Some(Drawing { tileset: MARKER, block, glyphs })
    }
}

pub(super) fn cell(block: u16, x: usize, y: usize, art: &[u8; 16]) -> (&'static str, u16, u8) {
    let q = y / 2 * 2 + x / 2;
    let glyph = art[y * 4 + x];
    // The southwest pine and southeast shrub both contain glyph 0x3e.
    // Dispatch on the complete square, never on a single corner.
    match quadrant(art, q) {
        TREE => ("johto", 0x3c + q as u16, glyph),
        [0x1e, 0x1f, 0x2e, 0x2f] | [0x2e, 0x2f, 0x3e, 0x3f] => ("johto", 5, glyph),
        CUT => ("johto", [0x67, 0x5b, 0x63, 0x5f][q], glyph),
        BROADLEAF => ("kanto", 0x0f, glyph),
        SHRUB => ("kanto", [0x34, 0x32, 0x60, 0x33][q], glyph),
        ICE => ("mn_live_ice", block, glyph),
        NOTICE => (crystal_render_api::RIDGE_NOTICE, 2, 5),
        _ => match glyph {
            0x2c => ("kanto", 0x0a, glyph),
            0x39 => ("kanto", 0x31, glyph),
            0x52 => ("kanto", 0x0b, glyph),
            0x4c => ("johto", 0x72, glyph),
            4 => ("johto", 3, glyph),
            6 => ("johto", 1, glyph),
            _ => ("johto", 2, 5),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{BROADLEAF, ICE, Paint, SHRUB, SNOW};

    fn panel([nw, ne, sw, se]: [[u8; 4]; 4]) -> [u8; 16] {
        [
            nw[0], nw[1], ne[0], ne[1], nw[2], nw[3], ne[2], ne[3],
            sw[0], sw[1], se[0], se[1], sw[2], sw[3], se[2], se[3],
        ]
    }

    #[test]
    fn painted_trail_walls_keep_their_square_even_when_the_slot_changes() {
        for (sheet, id, tree, floor, ground) in [
            ("mn_outdoor_johto_stairs", 0xc6, [0x1e, 0x1f, 0x2e, 0x2f], [6; 4], 6),
            ("mn_headwaters_thaw", 0xe7, [0xe6, 0xe7, 0xe8, 0xe9], [0xec; 4], 6),
            ("mn_winter_iron_range", 0xbc, [0xe4, 0xe5, 0xe6, 0xe7], SNOW[0], 5),
            ("mn_winter_gunflint", 0x79, [0xe6, 0xe7, 0xea, 0xeb], SNOW[0], 5),
            ("mn_winter_tamarack", 0xb5, [0xe6, 0xe7, 0xe8, 0xe9], SNOW[0], 5),
        ] {
            let paint = Paint::for_sheet(sheet).expect("outdoor paint");
            let mut art = panel([tree, tree, floor, floor]);
            let roles = ["WALL", "WALL", "FLOOR", "FLOOR"].map(str::to_owned);
            for slot in [id, 0xff] {
                let draw = paint.drawing(slot, &art, &roles).expect("roadside pair");
                assert_eq!(draw.cell(0, 0), ("johto", 0x3c, 0x1e));
                assert_eq!(draw.cell(3, 1), ("johto", 0x3d, 0x3f));
                assert_eq!(draw.cell(2, 2).2, ground);
            }
            art[5] ^= 1;
            assert!(paint.drawing(id, &art, &roles).is_none());
        }
    }

    #[test]
    fn border_gate_keeps_the_ice_and_two_pines_after_cut() {
        let pine = [0xe6, 0xe7, 0xea, 0xeb];
        let art = panel([pine, ICE, pine, [0xff, 0x60, 0x61, 0x62]]);
        let mut roles = ["WALL", "ICE", "WALL", "CUT_TREE"].map(str::to_owned);
        let gate = Paint::Border.drawing(0x7e, &art, &roles).expect("pine gate");
        assert_eq!(gate.cell(3, 3), ("johto", 0x5f, 0x1d));
        assert_eq!(gate.cell(2, 0), ("mn_live_ice", 0x7e, 0xe4));
        roles[3] = "FLOOR".into();
        assert!(Paint::Border.drawing(0x7e, &art, &roles).is_none());
        let cleared = panel([pine, ICE, pine, SNOW[0]]);
        let open = Paint::Border.drawing(0x73, &cleared, &roles).expect("open path");
        assert_eq!(open.cell(3, 3), ("johto", 2, 5));
        assert_eq!(open.cell(0, 2), gate.cell(0, 2));
        assert_eq!(open.cell(0, 2), ("johto", 0x3e, 0x1e));
    }

    #[test]
    fn narrows_shrub_keeps_its_four_kanto_cells() {
        let art = panel([[0x2c; 4], BROADLEAF, SHRUB, BROADLEAF]);
        let roles = ["FLOOR", "WALL", "CUT_TREE", "WALL"].map(str::to_owned);
        let draw = Paint::Narrows.drawing(0x60, &art, &roles).expect("thicket");
        assert_eq!(draw.cell(1, 3), ("kanto", 0x60, 0x3e));
        assert_eq!(draw.cell(3, 3), ("kanto", 0x0f, 0x51));
        assert!(Paint::Meadow.drawing(0x60, &art, &roles).is_none());
    }
}
