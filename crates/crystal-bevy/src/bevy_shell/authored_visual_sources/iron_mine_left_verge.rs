//! Iron Descent mixes tall paired spruce halves with one-square thickets.
//! Keep each isolated half within its own square and leave the adjoining
//! gravel, cliff and cuttable sapling independent.
use super::{Drawing, Sheet};
use crate::bevy_shell::route_geology::{TREE, quadrant};
use crystal_runtime::CrystalRuntime;
pub(super) const MARKER: &str = "mn_iron_mine_left_verge";
pub(super) const BANK: &str = "mn_iron_descent_thaw";
const MAP: &str = "MnR10C00R00";
type Recipe = (u16, &'static [[usize; 2]], u8, [u8; 16], [&'static str; 4]);
const RECIPES: &[Recipe] = &[
    (
        0xd9,
        &[[5, 2], [10, 3]],
        1,
        [
            230, 231, 224, 224, 232, 233, 225, 225, 232, 233, 225, 225, 234, 235, 225, 224,
        ],
        ["WALL", "FLOOR", "WALL", "FLOOR"],
    ),
    (
        0xdc,
        &[[7, 1], [8, 2], [6, 3]],
        0,
        [
            224, 225, 224, 224, 225, 224, 225, 225, 232, 233, 232, 233, 234, 235, 234, 235,
        ],
        ["FLOOR", "FLOOR", "WALL", "WALL"],
    ),
    (
        0xdf,
        &[[9, 3]],
        2,
        [
            224, 225, 230, 231, 225, 224, 232, 233, 232, 233, 232, 233, 234, 235, 234, 235,
        ],
        ["FLOOR", "WALL", "WALL", "WALL"],
    ),
    (
        0xe1,
        &[[10, 2]],
        3,
        [
            230, 231, 230, 231, 232, 233, 232, 233, 224, 225, 225, 225, 226, 225, 225, 224,
        ],
        ["WALL", "WALL", "FLOOR", "FLOOR"],
    ),
    (
        0xe3,
        &[[10, 4]],
        1,
        [
            230, 231, 224, 224, 232, 233, 225, 225, 232, 233, 236, 236, 234, 235, 236, 236,
        ],
        ["WALL", "FLOOR", "WALL", "FLOOR"],
    ),
    (
        0xe8,
        &[[13, 2]],
        2,
        [
            242, 242, 230, 231, 242, 242, 232, 233, 242, 242, 232, 233, 242, 242, 234, 235,
        ],
        ["WALL", "WALL", "WALL", "WALL"],
    ),
    (
        0xe2,
        &[[10, 5]],
        0,
        [
            32, 91, 236, 236, 111, 112, 236, 236, 232, 233, 232, 233, 234, 235, 234, 235,
        ],
        ["CUT_TREE", "FLOOR", "WALL", "WALL"],
    ),
];
const INK: &[(u8, u8, [u8; 16])] = &[
    (
        32,
        3,
        [
            170, 0, 65, 20, 168, 106, 85, 124, 130, 254, 87, 127, 239, 255, 93, 127,
        ],
    ),
    (
        91,
        3,
        [
            170, 40, 213, 252, 162, 254, 85, 255, 250, 254, 85, 252, 236, 126, 189, 88,
        ],
    ),
    (
        111,
        3,
        [
            172, 47, 66, 23, 170, 66, 86, 2, 165, 12, 90, 12, 166, 15, 81, 7,
        ],
    ),
    (
        112,
        3,
        [
            42, 224, 85, 192, 234, 64, 213, 64, 106, 48, 213, 56, 104, 242, 149, 224,
        ],
    ),
    (
        224,
        11,
        [
            254, 1, 251, 4, 254, 1, 255, 0, 127, 128, 255, 0, 247, 8, 191, 64,
        ],
    ),
    (
        225,
        11,
        [
            87, 168, 170, 117, 93, 170, 235, 20, 85, 170, 170, 87, 245, 10, 235, 20,
        ],
    ),
    (
        226,
        11,
        [
            255, 0, 251, 4, 223, 32, 255, 0, 250, 5, 221, 34, 255, 0, 255, 0,
        ],
    ),
    (
        230,
        11,
        [
            87, 169, 171, 118, 95, 170, 236, 23, 93, 191, 187, 111, 255, 63, 231, 63,
        ],
    ),
    (
        231,
        11,
        [
            215, 168, 106, 245, 93, 234, 235, 244, 253, 250, 254, 255, 253, 254, 255, 252,
        ],
    ),
    (
        232,
        11,
        [
            81, 255, 243, 127, 102, 191, 223, 127, 159, 255, 219, 255, 227, 127, 152, 255,
        ],
    ),
    (
        233,
        11,
        [
            255, 254, 254, 255, 255, 252, 255, 254, 255, 255, 255, 255, 255, 254, 255, 255,
        ],
    ),
    (
        234,
        11,
        [
            255, 255, 255, 127, 127, 191, 221, 63, 132, 127, 137, 126, 70, 191, 177, 79,
        ],
    ),
    (
        235,
        11,
        [
            255, 255, 254, 255, 255, 252, 250, 253, 161, 254, 145, 254, 243, 252, 14, 241,
        ],
    ),
    (236, 8, [0, 0, 65, 0, 8, 0, 0, 0, 128, 0, 1, 0, 0, 0, 64, 0]),
    (
        242,
        13,
        [
            251, 175, 117, 223, 123, 239, 126, 247, 42, 255, 86, 255, 107, 255, 213, 255,
        ],
    ),
];
fn recipe(block: u16, art: &[u8; 16]) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.0 == block && &r.3 == art)
}
fn roles_match(r: &Recipe, roles: &[String]) -> bool {
    roles.len() == 4 && roles.iter().zip(r.4).all(|(a, b)| a == b)
}
pub(super) fn drawing<'a>(
    rt: &CrystalRuntime,
    name: &'a str,
    s: &Sheet<'_>,
    block: u16,
    art: &[u8; 16],
) -> Option<Drawing<'a>> {
    if name != BANK {
        return None;
    }
    let r = recipe(block, art)?;
    let map = rt.data().maps.get(MAP)?;
    if map.attributes.tileset_name != BANK
        || (map.attributes.width, map.attributes.height) != (32, 20)
        || !r
            .1
            .iter()
            .all(|[x, y]| map.blocks.get(y * 32 + x).map(|&b| u16::from(b)) == Some(block))
        || !roles_match(
            r,
            rt.data()
                .tilesets
                .get(name)?
                .collision
                .get(&format!("{block:02x}"))?,
        )
        || art.iter().any(|g| {
            !INK.iter().any(|(k, p, b)| {
                k == g && s.palettes.get(*k as usize) == Some(p) && s.glyph(*k) == Some(b)
            })
        })
        || rt.data().maps.values().any(|m| {
            m.attributes.tileset_name == BANK
                && m.blocks.iter().enumerate().any(|(i, &b)| {
                    u16::from(b) == block && (m.id != map.id || !r.1.contains(&[i % 32, i / 32]))
                })
        })
    {
        return None;
    }
    let donor = Sheet::from_runtime(rt, "johto")?;
    for i in 0..16 {
        if let Some(("johto", b, g)) = cell(block, art, i % 4, i / 4) {
            // For floor identity borrow normal unbroken lawn/path; genuine
            // projected complete tree phase must match its donor at same position.
            if donor.layout.get(b as usize)?.get(i).copied() != Some(g) {
                return None;
            }
        }
    }
    Some(Drawing {
        tileset: MARKER,
        block,
        glyphs: *art,
    })
}
pub(super) fn cell(
    block: u16,
    art: &[u8; 16],
    x: usize,
    y: usize,
) -> Option<(&'static str, u16, u8)> {
    let r = recipe(block, art)?;
    if x >= 4 || y >= 4 {
        return None;
    }
    let g = art[y * 4 + x];
    let role = r.4[y / 2 * 2 + x / 2];
    if role == "FLOOR" {
        return match g {
            224..=226 => Some(("johto", 2, 5)),
            236 => Some(("johto", 1, 6)),
            _ => None,
        };
    }
    if role == "CUT_TREE" {
        // The transplanted Gunflint shrub occupies the northwest square.
        return Some(("johto", 0x67, [0x13, 0x15, 0x45, 0x1d][y * 2 + x]));
    }
    if role != "WALL" {
        return None;
    }
    let complete = match r.2 {
        1 => x < 2,
        2 => x >= 2,
        3 => y < 2,
        _ => false,
    };
    if !complete {
        let q = y / 2 * 2 + x / 2;
        return (quadrant(art, q) == [0xe8, 0xe9, 0xea, 0xeb])
            .then(|| ("johto", 0x3c + q as u16, TREE[y % 2 * 2 + x % 2]));
    }
    let b = if r.2 == 3 { 0x5d } else { 5 };
    let k = match (r.2, y, g) {
        (_, 0, 230 | 231) => 0x1e + (g - 230),
        (3, 1, 232 | 233) => 0x3e + (g - 232),
        (1 | 2, 1 | 2, 232 | 233) => 0x2e + (g - 232),
        (1 | 2, 3, 234 | 235) => 0x3e + (g - 234),
        _ => return None,
    };
    Some(("johto", b, k))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mine_plots_keep_the_cliff_separate_from_crowns_and_cuttable_shrubs() {
        let mut count = [0; 4];
        for r in RECIPES {
            let mut roles = r.4.map(str::to_owned);
            assert!(roles_match(r, &roles));
            roles[3] = "WATER".into();
            assert!(!roles_match(r, &roles));
            for i in 0..16 {
                let role = r.4[(i / 4) / 2 * 2 + (i % 4) / 2];
                let g = r.3[i];
                match cell(r.0, &r.3, i % 4, i / 4) {
                    Some(("johto", 1 | 2, _)) => {
                        assert_eq!(role, "FLOOR");
                        count[0] += r.1.len();
                    }
                    Some(("johto", 5 | 0x5d | 0x3e | 0x3f, _)) => {
                        assert_eq!(role, "WALL");
                        count[1] += r.1.len();
                    }
                    None => {
                        assert_eq!(role, "WALL");
                        assert_eq!(g, 242);
                        count[2] += r.1.len();
                    }
                    Some(("johto", 0x67, _)) => {
                        assert_eq!(role, "CUT_TREE");
                        count[3] += r.1.len();
                    }
                    _ => panic!(),
                }
                let mut bad = r.3;
                bad[0] ^= 1;
                assert!(cell(r.0, &bad, i % 4, i / 4).is_none());
            }
        }
        assert_eq!(count, [64, 84, 8, 4]);
    }
}
