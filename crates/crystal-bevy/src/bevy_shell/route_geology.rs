//! Weathered upper surfaces in the authored Minnesota route sheets.
//! The 2D painter and 3D projection both need the rock floor identity.

pub(super) fn scree(bank: &str, block: u16) -> bool {
    matches!(
        (bank, block),
        ("mn_winter_iron_range", 0xab | 0xb3 | 0xb4)
            | ("mn_north_shore", 0xf0..=0xf2)
            | ("mn_outdoor_winter_stairs", 0xa1 | 0xa3 | 0xa4)
            | ("mn_winter_north_shore", 0xab | 0xac | 0xad)
            | ("mn_outdoor_johto_stairs", 0xbd..=0xbf)
            | ("mn_winter_tamarack", 0xb0 | 0xb1 | 0xb3)
    )
}

// The Iron Range panels join a stair lane, two hard turns and a mine.
// Both projections compare the complete 4 × 4 drawing, including the
// timber around the door and the track through the foot of the steps.
pub(super) mod iron {
    pub const RIGHT: [u8; 16] = [
        0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c,
        0x9d, 0x9d, 0x9e, 0x9f, 0x9d, 0x9d, 0x9e, 0x9f,
    ];
    pub const LEFT: [u8; 16] = [
        0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c,
        0x9e, 0x9f, 0x9d, 0x9d, 0x9e, 0x9f, 0x9d, 0x9d,
    ];
    pub const LANDING: [u8; 16] = [
        0x9e, 0x9f, 0x3d, 0x3d, 0x9e, 0x9f, 0x3d, 0x3d,
        0x3c, 0x3c, 0x4d, 0x4d, 0x48, 0x3c, 0x4c, 0x4d,
    ];
    pub const WEST_FOOT: [u8; 16] = [
        6, 0x3b, 0x4b, 0x4c, 6, 0x4b, 0x4c, 0x4c, 6, 6, 6, 6, 6, 6, 6, 6,
    ];
    pub const EAST_FOOT: [u8; 16] = [
        0x4c, 0x4d, 0x3d, 6, 0x4c, 0x4c, 0x4d, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    ];
    pub const SUPPORT: [u8; 16] = [
        0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0xf3,
        0x4c, 0x4c, 0x4c, 0x44, 0x4c, 0x4c, 0x4c, 0x44,
    ];
    pub const MOUTH: [u8; 16] = [
        0x3c, 0x3c, 0x3c, 0x3c, 0xf4, 0xf4, 0xf4, 0xf5,
        0xf6, 0xf7, 0x44, 0x4c, 0xf9, 0xfa, 0x44, 0x4c,
    ];
}

pub(super) const TREE: [u8; 4] = [0x1e, 0x1f, 0x3e, 0x3f];
pub(super) const NOTICE: [u8; 4] = [0x4e, 0x4f, 0x5e, 0x5f];

pub(super) fn quadrant(art: &[u8; 16], q: usize) -> [u8; 4] {
    let i = (q / 2) * 8 + (q % 2) * 2;
    [art[i], art[i + 1], art[i + 4], art[i + 5]]
}

/// Match the short trees on the headwaters islands. Their original bank
/// uses a separate snow drawing, including in July. Each crown occupies a
/// single movement square, with the cuttable sapling retaining its own art.
pub(super) fn island_grove(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    roles: &[String],
) -> Option<(u16, [[u8; 4]; 4])> {
    if roles.len() != 4 || !art.contains(&0xe6) {
        return None;
    }
    let donor = match (bank, block) {
        (
            "mn_winter_headwaters" | "mn_winter_headwaters_stairs" | "mn_winter_itasca_trail",
            0x3c..=0x3f | 0x5b..=0x67,
        ) => block,
        // A meadow over two short crowns. The same address on the
        // summer sheet holds a shoreline, so use the actual tree pair.
        ("mn_winter_headwaters_stairs", 0x8a)
            if art[..8] == [0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1] => 0x65,
        _ => return None,
    };
    let mut squares = [[0; 4]; 4];
    for (q, role) in roles.iter().enumerate() {
        squares[q] = match (role.as_str(), quadrant(art, q)) {
            ("HEADBUTT_TREE", [0xe6, 0xe7, 0xea, 0xeb]) => TREE,
            ("CUT_TREE", [0xec, 0xed, 0xee, 0xef]) => [0x13, 0x15, 0x45, 0x1d],
            ("FLOOR", [0xe4, 0xe4, 0xe4, 0xe4]) => [5; 4],
            ("FLOOR", _) if block == 0x8a && q < 2 => [5; 4],
            _ => return None,
        };
    }
    Some((donor, squares))
}

/// The two painters must agree on mixed rock, foliage and notice panels.
/// Check all four native squares before either uses an individual glyph.
pub(super) fn mixed_terrace(bank: &str, block: u16, art: &[u8; 16], roles: &[String]) -> bool {
    if roles.len() != 4 {
        return false;
    }
    match (bank, block) {
        // Concave cliff turns have one directional wall. The three
        // walking quadrants continue the upper shelf around the bend.
        ("mn_outdoor_headwaters_stairs", 0x9e) | ("mn_outdoor_johto_stairs", 0x8c) => {
            let turn = if block == 0x9e { 0x3b } else { 0x2b };
            roles == ["UP_WALL", "FLOOR", "FLOOR", "FLOOR"]
                && art[..2] == [0x2c, turn]
                && art[2..] == [0x3c; 14]
        }
        ("mn_outdoor_headwaters_stairs", 0x9f) | ("mn_winter_headwaters_stairs", 0x89) => {
            roles == ["FLOOR", "UP_WALL", "FLOOR", "FLOOR"]
                && art[..4] == [0x3c, 0x3c, 0x3d, 0x2c]
                && art[4..] == [0x3c; 12]
        }
        // The east return has a stone turn with grass below the ink.
        // All four glyphs of the directional wall share its stone face.
        ("mn_outdoor_headwaters_stairs", 0xb6) => {
            roles == ["FLOOR", "UP_WALL", "FLOOR", "FLOOR"]
                && art[..4] == [5, 5, 0x3d, 0x2c]
                && art[4..] == [5; 12]
        }
        ("mn_outdoor_headwaters_stairs", 0xa1) => {
            roles == ["FLOOR", "UP_WALL", "FLOOR", "FLOOR"]
                && art[..8] == [5, 5, 0x3d, 0x2c, 5, 3, 5, 3]
                && art[8..] == [3, 5, 3, 5, 5, 5, 5, 5]
        }
        ("mn_outdoor_johto_stairs", 0x82) => {
            roles == ["WALL", "FLOOR", "FLOOR", "FLOOR"]
                && quadrant(art, 0) == NOTICE
                && (1..4).all(|q| quadrant(art, q) == [0x3c; 4])
        }
        ("mn_outdoor_headwaters_stairs", 0xb5) => {
            roles == ["FLOOR", "FLOOR", "CAVE", "WALL"]
                && art[..8] == [0x3c; 8]
                && quadrant(art, 2) == [0x46, 0x47, 0x56, 0x57]
                && quadrant(art, 3) == [0x3c, 0x3c, 0x4c, 0x4c]
        }
        ("mn_outdoor_headwaters_stairs", 0xa7..=0xc3) => {
            // Each complete crown is either one short tree or both
            // matching halves of a tall one. Never claim a loose twig.
            let mut feature = false;
            for (q, role) in roles.iter().enumerate() {
                let square = quadrant(art, q);
                if square.iter().all(|&g| matches!(g, 5 | 6)) {
                    if role != "FLOOR" {
                        return false;
                    }
                    continue;
                }
                feature = true;
                if (square == NOTICE && q == 0) || square == TREE {
                    if role != "WALL" {
                        return false;
                    }
                } else if matches!(square, [0x1e, 0x1f, 0x2e, 0x2f] | [0x2e, 0x2f, 0x3e, 0x3f]) {
                    if role != "WALL"
                        || quadrant(art, q % 2) != [0x1e, 0x1f, 0x2e, 0x2f]
                        || quadrant(art, q % 2 + 2) != [0x2e, 0x2f, 0x3e, 0x3f]
                    {
                        return false;
                    }
                } else if !matches!(role.as_str(), "FLOOR" | "WALL" | "UP_WALL")
                    || !square.iter().all(|&g| matches!(g, 5 | 6 | 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d))
                {
                    return false;
                }
            }
            feature
        }
        _ => false,
    }
}
