//! Exact Route19 north staggered packed evergreen silhouettes. Each source
//! half is a real complete WALL tree. The two authored tops (CB/C9 wide,
//! CB/CA narrow) stay the same species in clear and snow. A vertically
//! shifted top is the same crown, not another tree or an empty clearing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crown {
    Cedar,
    Spruce,
}

const RECIPES: [(u16, [u8; 16]); 8] = [
    (
        0xa5,
        [
            203, 201, 203, 202, 200, 159, 200, 159, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xa6,
        [
            203, 202, 203, 201, 200, 159, 200, 159, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb0,
        [
            158, 157, 203, 201, 203, 202, 200, 159, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb1,
        [
            203, 202, 158, 157, 200, 159, 203, 201, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb2,
        [
            158, 157, 158, 157, 203, 201, 203, 202, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb3,
        [
            203, 201, 158, 157, 200, 159, 203, 202, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb4,
        [
            158, 157, 203, 202, 203, 201, 200, 159, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
    (
        0xb5,
        [
            158, 157, 158, 157, 203, 202, 203, 201, 200, 159, 200, 159, 158, 157, 158, 157,
        ],
    ),
];

const PLOTS: [&[u8; 32]; 24] = [
    b"ACCCEHCFGDEHGBDECCGCFCDGBCDAAGAE",
    b"BDFGCCBBEAFAAGGHEEDFABCABFHCBDDF",
    b"BCBA.....BD.DGGHBGFDEBCEAEGFCHGF",
    b"BCFF.....D.......FABEDDDBFDAGEGF",
    b"FGFB..C.B........EC...DF..DEEDFD",
    b"CDFD......................HG..GF",
    b"HGE...................H.B.......",
    b"DFF.....................CEE.GDHF",
    b"BD...............E....G..B.BBABH",
    b"CB.........EEFGDDEF.FB.H....ADBD",
    b"F.........C..............HE.GHEF",
    b"F.........D...............CBGBBB",
    b"A...HAF.BHE.................BDAH",
    b"C.......BCE..................EBG",
    b"B........................GFEEDGE",
    b"D...................FCH....CCFBD",
    b"H............................FBF",
    b"D............................CEC",
    b"E............................GFG",
    b"HB...........................ADE",
    b"FBF........................AAFBC",
    b"FFBE..................A....EFGBE",
    b"EHHH..................DHADBCFFAB",
    b"CGGG....AA......GHCCGEBCCCHBEGBC",
];

pub fn known_recipe(block: u16) -> bool {
    RECIPES.iter().any(|(id, _)| *id == block)
}

pub fn exact_recipe(block: u16, glyphs: &[u8]) -> bool {
    RECIPES
        .iter()
        .any(|(id, art)| *id == block && art == glyphs)
}

pub fn crown_at(map: &str, x: i32, y: i32) -> Option<Crown> {
    if map != "MnR19C00R00" || x < 0 || y < 0 || x % 2 != 0 || y % 4 != 0 {
        return None;
    }
    let symbol = *PLOTS.get((y / 4) as usize)?.get((x / 4) as usize)?;
    let index = symbol.checked_sub(b'A')? as usize;
    let (_, art) = RECIPES.get(index)?;
    let c = (x % 4) as usize;
    for row in 0..2 {
        match (art[row * 4 + c], art[row * 4 + c + 1]) {
            (203, 201) => return Some(Crown::Cedar),
            (203, 202) => return Some(Crown::Spruce),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_596_full_halves_keep_the_original_two_evergreen_shapes() {
        let mut count = [0; 2];
        for y in (0..96).step_by(4) {
            for x in (0..128).step_by(2) {
                let Some(t) = crown_at("MnR19C00R00", x, y) else {
                    continue;
                };
                count[usize::from(t == Crown::Spruce)] += 1;
                assert!(crown_at("MnR19C00R01", x, y).is_none());
                assert!(crown_at("MnR19C00R00", x + 1, y).is_none());
            }
        }
        assert_eq!(count, [298, 298]);
        assert_eq!(crown_at("MnR19C00R00", 0, 0), Some(Crown::Cedar));
        assert_eq!(crown_at("MnR19C00R00", 2, 0), Some(Crown::Spruce));
        for (id, art) in RECIPES {
            assert!(exact_recipe(id, &art));
            let mut changed = art;
            changed[0] ^= 1;
            assert!(!exact_recipe(id, &changed));
        }
    }
}
