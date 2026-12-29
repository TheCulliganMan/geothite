//! Exact mixed short conifer and path drawings beside the Iron Descent mine.
use super::{Drawing, Sheet};
use crystal_runtime::CrystalRuntime;
pub(super) const MARKER: &str = "mn_iron_mine_verge";
pub(super) const BANK: &str = "mn_iron_descent_thaw";
const MAP: &str = "MnR10C00R00";
type Recipe = (u16, [usize; 2], u16, [u8; 16], [&'static str; 4]);
const RECIPES: &[Recipe] = &[
    (
        0x10,
        [22, 4],
        0x5d,
        [
            230, 231, 230, 231, 232, 233, 232, 233, 5, 5, 236, 236, 5, 5, 236, 236,
        ],
        ["WALL", "WALL", "HOP_DOWN", "FLOOR"],
    ),
    (
        0x11,
        [22, 5],
        0x62,
        [
            5, 5, 230, 231, 76, 76, 232, 233, 236, 236, 230, 231, 236, 236, 232, 233,
        ],
        ["WALL", "WALL", "FLOOR", "WALL"],
    ),
    (
        0x12,
        [22, 6],
        0x3d,
        [
            236, 236, 230, 231, 236, 236, 232, 233, 236, 236, 236, 236, 236, 236, 236, 236,
        ],
        ["FLOOR", "WALL", "FLOOR", "FLOOR"],
    ),
    (
        0x13,
        [22, 7],
        0x62,
        [
            236, 236, 230, 231, 236, 236, 232, 233, 236, 236, 230, 231, 236, 236, 232, 233,
        ],
        ["FLOOR", "WALL", "FLOOR", "WALL"],
    ),
    (
        0x14,
        [23, 4],
        0x5d,
        [
            230, 231, 230, 231, 232, 233, 232, 233, 236, 236, 236, 236, 236, 236, 236, 236,
        ],
        ["WALL", "WALL", "FLOOR", "FLOOR"],
    ),
    (
        0x15,
        [23, 5],
        0x60,
        [
            230, 231, 236, 236, 232, 233, 236, 236, 230, 231, 236, 236, 232, 233, 236, 236,
        ],
        ["WALL", "FLOOR", "WALL", "FLOOR"],
    ),
    (
        0x16,
        [23, 6],
        0x3c,
        [
            230, 231, 236, 236, 232, 233, 236, 236, 236, 236, 236, 236, 236, 236, 236, 236,
        ],
        ["WALL", "FLOOR", "FLOOR", "FLOOR"],
    ),
];
const INK: &[(u8, u8, [u8; 16])] = &[
    (
        5,
        2,
        [168, 0, 85, 32, 162, 8, 20, 0, 170, 0, 85, 2, 10, 0, 20, 0],
    ),
    (
        76,
        5,
        [
            92, 226, 120, 60, 72, 60, 151, 124, 75, 188, 174, 125, 94, 255, 249, 231,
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
    (236, 8, [0, 0, 65, 0, 8, 0, 0, 0, 128, 0, 1, 0, 0, 0, 64, 0]),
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
    source: &Sheet<'_>,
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
        || map.blocks.get(r.1[1] * 32 + r.1[0]).map(|&b| u16::from(b)) != Some(block)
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
                k == g && source.palettes.get(*k as usize) == Some(p) && source.glyph(*k) == Some(b)
            })
        })
        || rt.data().maps.values().any(|m| {
            m.attributes.tileset_name == BANK
                && m.blocks.iter().enumerate().any(|(i, &b)| {
                    u16::from(b) == block && (m.id != map.id || i != r.1[1] * 32 + r.1[0])
                })
        })
    {
        return None;
    }
    // Confirm the existing donor really has precisely the four crown phases
    // at every blocked source quadrant before lending its geometry vocabulary.
    let donor = Sheet::from_runtime(rt, "johto")?;
    let native = donor.layout.get(r.2 as usize)?;
    for i in 0..16 {
        if let Some(g) = crown(art[i]) {
            if native[i] != g {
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
fn crown(g: u8) -> Option<u8> {
    Some(match g {
        230 => 0x1e,
        231 => 0x1f,
        232 => 0x3e,
        233 => 0x3f,
        _ => return None,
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
    if role == "WALL"
        && let Some(k) = crown(g)
    {
        return Some(("johto", r.2, k));
    }
    // The actual source HOP_DOWN and its other WALL-ledged shoulder are not
    // reassigned to path. Native collision, jump and rock geometry remain.
    (role == "FLOOR" && g == 236).then_some(("johto", 1, 6))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_right_verge_recovers_only_original_tree_and_floor_phases() {
        let mut trees = 0;
        let mut paths = 0;
        for r in RECIPES {
            for y in 0..4 {
                for x in 0..4 {
                    let k = r.3[y * 4 + x];
                    let role = r.4[y / 2 * 2 + x / 2];
                    let p = cell(r.0, &r.3, x, y);
                    match p {
                        Some(("johto", 1, 6)) => {
                            assert_eq!((k, role), (236, "FLOOR"));
                            paths += 1;
                        }
                        Some(("johto", b, g)) => {
                            assert_eq!((b, Some(g), role), (r.2, crown(k), "WALL"));
                            trees += 1;
                        }
                        None => assert!(matches!(role, "WALL" | "HOP_DOWN") && matches!(k, 5 | 76)),
                        _ => panic!("unintended projection"),
                    }
                    let mut bad = r.3;
                    bad[15] ^= 1;
                    assert!(cell(r.0, &bad, x, y).is_none());
                }
            }
            let mut roles = r.4.map(str::to_owned);
            assert!(roles_match(r, &roles));
            roles[0] = "WATER".into();
            assert!(!roles_match(r, &roles));
        }
        assert_eq!(trees, 48);
        assert_eq!(paths, 56);
    }
}
