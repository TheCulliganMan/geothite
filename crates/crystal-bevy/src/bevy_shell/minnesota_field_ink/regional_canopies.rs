//! Additional native full-forest coverage. This never creates a new tree tile,
//! changes passability, or replaces an interactive tree, mixed prop, water,
//! grass, overhang, or an already-successful specialized regional painter.
use std::collections::BTreeMap;

use crystal_core::northstar::{lake_groves, tree_seasons::route19};

use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    grove::regional::{self, Stand},
    landscape::Light,
    regional_meadows::salt,
    world_art_south::{self, Plant, chart_origin},
};
const LEGACY: [u8; 16] = [
    0x1e, 0x1f, 0x1e, 0x1f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x3e, 0x3f, 0x3e, 0x3f,
];
const MODERN: [u8; 16] = [
    0x1e, 0x1f, 0x1e, 0x1f, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x13, 0x15, 0x3e, 0x3f, 0x3e, 0x3f,
];
// The Marais Cedar Approach's private map pack relocated the complete
// old forest sheet. Authenticate every raw crown donor, not just glyph ID.
const CEDAR_RECIPE: [u8; 16] = [3, 4, 3, 4, 5, 6, 5, 6, 5, 6, 5, 6, 7, 8, 7, 8];
const CEDAR_SOURCE: [&[u8; 64]; 6] = [
    b"1010100301210130101020300001031110133313013031230033323200311332",
    b"3010100013210101131020102231010022333010222323212323331033322300",
    b"1312111303331122103113210313332331122333331321230331112231132111",
    b"2222223022223331323223003223323033323323332323332232333023232323",
    b"3322322203232232103323320013331301111311011131101011123101001113",
    b"2222223323223231333233002233310121311110211311102322110011110001",
];
fn cedar_native(tiles: &[BattleTransitionTile]) -> bool {
    CEDAR_SOURCE.iter().enumerate().all(|(i, source)| {
        tiles.get(i + 3).is_some_and(|t| {
            t.priority_from_row.is_none()
                && t.indices
                    .iter()
                    .zip(source.iter())
                    .all(|(&a, &b)| a == b - b'0')
        })
    })
}
// Exact d4 native installed Bemidji tree donors. Preserve all collision
// and inspect the raw authored source, including the legacy and packed
// Northwoods tree families, before any clear-season stand replacement.
const BEMIDJI_RECIPE: [u8; 16] = [
    0xe3, 0xe4, 0xe3, 0xe4, 0xe5, 0xe6, 0xe5, 0xe6, 0xe5, 0xe6, 0xe5, 0xe6, 0xe7, 0xe8, 0xe7, 0xe8,
];
const BEMIDJI_SOURCE: [&[u8; 64]; 6] = [
    b"2121211312321231212131311112132221233323123132331133333311322333",
    b"3121211123321212232131213332121133333121333333323333332133333311",
    b"2323222313332233213223321323333332233333332332331332223332233222",
    b"3333333133333332333333113333333133333333333333333333333133333333",
    b"3333333313333333213333331123332312222322122232212122233212112223",
    b"3333333333333332333333113333321232322221322322213333221122221112",
];
const NORTHWOODS_SOURCE: [&[u8; 64]; 16] = [
    b"2223223232322332232332232332322323223223331123322112232233232222",
    b"3212221233233322223322322321333231112332322112332333112222223322",
    b"2123232211122232212212332221122322332233332233222331223221221233",
    b"2223121122311112231112113112211233212333223321222311212131122122",
    b"1122123233223322123323221122232222121223112222333223223213323322",
    b"2223112222332221222233112223111222311211231221222331223322233112",
    b"2222222233222222113222221213222232123222112332221222322212212322",
    b"2222222222222222222222232222223122222311222223322222231122223112",
    b"2322322323222332232223222333122323211123331122232112233233232222",
    b"3233223232222232223322322311333231121132312112332233112222223322",
    b"1222122313322332223322322223322221222322112222323311222322332333",
    b"3122211233122311223321332231121123112111311112223122112233122333",
    b"1211232211122232233112322223223322323322122232221122232221121223",
    b"2231121123111122331221122232333122223112222311122231121123111122",
    b"3222222213222222113222221223222221123222223322222323222222233222",
    b"2222222322222231222223112222311122231112222332112222231222231111",
];
fn exact_tree_run(tiles: &[BattleTransitionTile], first: usize, source: &[&[u8; 64]]) -> bool {
    source.iter().enumerate().all(|(i, s)| {
        tiles
            .get(first + i)
            .is_some_and(|t| t.indices.iter().zip(s.iter()).all(|(&a, &b)| a == b - b'0'))
    })
}
fn bemidji_tree(bank: &str, g: u8) -> bool {
    match bank {
        "mn_winter_bemidji" => matches!(g, 0xe3..=0xe8),
        "mn_winter_bemidji_northwoods" => matches!(g,0x66..=0x6b|0xe4..=0xe9|0xef..=0xfe),
        _ => false,
    }
}
fn bemidji_native(name: &str, bank: &str, tiles: &[BattleTransitionTile]) -> bool {
    match bank {
        "mn_winter_bemidji" => name == "MnBemidji" && exact_tree_run(tiles, 0xe3, &BEMIDJI_SOURCE),
        "mn_winter_bemidji_northwoods" => {
            name == "MnBemidjiNorthwoods"
                && exact_tree_run(tiles, 0x66, &CEDAR_SOURCE)
                && exact_tree_run(tiles, 0xe4, &BEMIDJI_SOURCE)
                && exact_tree_run(tiles, 0xef, &NORTHWOODS_SOURCE)
        }
        _ => true,
    }
}
const ELY_RECIPE: [u8; 16] = [
    0x60, 0x61, 0x60, 0x61, 0x64, 0x65, 0x64, 0x65, 0x64, 0x65, 0x64, 0x65, 0x62, 0x63, 0x62, 0x63,
];
fn ely_native(name: &str, bank: &str, tiles: &[BattleTransitionTile]) -> bool {
    if bank != "mn_ely_snow" {
        return true;
    }
    matches!(name, "MnEly" | "MnSoudan")
        && [0x60, 0x61, 0x64, 0x65, 0x62, 0x63]
            .into_iter()
            .zip(BEMIDJI_SOURCE)
            .all(|(g, s)| {
                tiles
                    .get(g)
                    .is_some_and(|t| t.indices.iter().zip(s.iter()).all(|(&a, &b)| a == b - b'0'))
            })
}
pub(super) fn stand_for(name: &str, env: &str) -> Stand {
    if matches!(
        name,
        "MnBemidji" | "MnBemidjiNorthwoods" | "MnEly" | "MnSoudan" | "MnRainyRiverIcefields"
    ) {
        Stand::Boreal
    } else {
        Stand::for_map(name, env)
    }
}
// The modern Johto-shaped sheet remaps the packed sculpted crown donor
// to seven logical addresses. Native d4 inventory authenticates all seven.
const MODERN_PACKED: [(u8, &[u8; 64]); 7] = [
    (
        0xca,
        b"3322222211322222111332222211232212212332112223221322332222333222",
    ),
    (
        0xcb,
        b"2122232223232232233232231232233212322232223223322323323332233322",
    ),
    (
        0xcc,
        b"2231122223122331332232232233223132322232232332323322233222333223",
    ),
    (
        0xd1,
        b"2223322221222322221232322232223332233223122233321122322222232222",
    ),
    (
        0xd2,
        b"2223111122311211231121123212212233233112223223212222311222231122",
    ),
    (
        0xe1,
        b"2222222232222222232222222233222222232222122233223122322222332222",
    ),
    (
        0xe2,
        b"2222222322222231222223112222311122231121222332112222231122223112",
    ),
];
fn packed_tree(g: u8) -> bool {
    MODERN_PACKED.iter().any(|(v, _)| *v == g)
}
fn modern_packed(name: &str, bank: &str, tiles: &[BattleTransitionTile]) -> bool {
    bank == "johto_modern"
        && matches!(name, "MnStaplesRailJunction" | "MnRochester")
        && MODERN_PACKED.iter().all(|(g, s)| {
            tiles
                .get(usize::from(*g))
                .is_some_and(|t| t.indices.iter().zip(s.iter()).all(|(&a, &b)| a == b - b'0'))
        })
}
fn packed_full(roles: &[String], g: &[u8]) -> bool {
    roles.iter().map(String::as_str).eq(["WALL"; 4])
        && g.len() == 16
        && g.iter().all(|&v| packed_tree(v))
}

// The east edge of Rochester also uses the round half of the packed
// windbreak. The lower-left quadrant can be a separate mushroom bed.
fn rochester_crowns(block: usize, g: &[u8]) -> Option<[bool; 4]> {
    if g[..8] != [0xe4, 0xe3, 0xe2, 0xe1, 0xe0, 0xd3, 0xd2, 0xd1] {
        return None;
    }
    match (block, &g[8..]) {
        (0x9d, [0xd0, 0xcf, 0xd2, 0xd1, 0xce, 0xcd, 0xcc, 0xcb]) => Some([true; 4]),
        (0xa1, [0xc9, 0xc8, 0xd2, 0xd1, 0xc7, 0xc6, 0xcc, 0xcb])
        | (0xa2, [0xc5, 0xc4, 0xd2, 0xd1, 0xc3, 0xc2, 0xcc, 0xcb]) => {
            Some([true, true, false, true])
        }
        _ => None,
    }
}
// d4 native thaw banks relocate both tall pines and packed woodland
// crowns. These per-glyph 64-index signatures guard exact original forms,
// and actual wall collision remains the sole authority for painting.
const ITASCA_THAW: &[(u8, u64)] = &[
    (0x79, 0x10cc0087fe2d918f),
    (0x7a, 0x90573925815187d5),
    (0x7b, 0x5155966808fb1555),
    (0x7c, 0x1bf5a1c8ea7a8609),
    (0x7d, 0x89585b8b002b3bed),
    (0x7e, 0x1ff50bed01a8254b),
    (0xc9, 0xd99e28c7615c5f60),
    (0xca, 0x48ded89667ecc525),
    (0xcb, 0x646add1ba6086d4b),
    (0xcc, 0x697878e3d9a370d1),
    (0xcd, 0xb8b1550673f66a91),
    (0xce, 0xbb7688833fe15150),
    (0xcf, 0x4fcef9d154d89dd3),
    (0xd0, 0xe2e8781072d50147),
    (0xd1, 0x0dab3bd5d7808c81),
    (0xd2, 0x152e73b027603084),
    (0xd3, 0xba6e0f1139331411),
    (0xd4, 0xeffa6db4065be9c6),
    (0xd5, 0xe750d0c4f692c415),
    (0xd6, 0xdd45f59769048300),
    (0xd7, 0x35293ce8f2d2a490),
    (0xd8, 0x1d054f0115457f64),
    (0xd9, 0x8906bde026c39481),
    (0xda, 0x02cd58d55c25055a),
    (0xdb, 0x83190f44ef5d3575),
    (0xdc, 0x2c8d2bdfbe1d2418),
    (0xdd, 0x08c1fb930ad65d6e),
    (0xde, 0x5bad3bb04c6228bc),
    (0xdf, 0x4934334c5448c073),
    (0xe6, 0xd7c99bd39c86dec1),
    (0xe7, 0x14207d58c147c255),
    (0xe8, 0x4a31c22c23fb24db),
    (0xe9, 0xd29df2e956b82664),
    (0xea, 0x7d5c585bdbeb8daa),
    (0xeb, 0xe52195cdfc59d4d5),
];
const TAMARACK_THAW: &[(u8, u64)] = &[
    (0x6c, 0x10cc0087fe2d918f),
    (0x6d, 0x90573925815187d5),
    (0x6e, 0x5155966808fb1555),
    (0x6f, 0x1bf5a1c8ea7a8609),
    (0x70, 0x89585b8b002b3bed),
    (0x71, 0x1ff50bed01a8254b),
    (0xc1, 0x5bad3bb04c6228bc),
    (0xc2, 0x8906bde026c39481),
    (0xc3, 0x02cd58d55c25055a),
    (0xc4, 0xf7b65dfb6bf77b85),
    (0xc5, 0xa296e85cdd865251),
    (0xc6, 0x367f2e34a5c05319),
    (0xc7, 0x230641c63c5ba463),
    (0xc8, 0x83190f44ef5d3575),
    (0xc9, 0x2c8d2bdfbe1d2418),
    (0xca, 0xc2a71b25395337a8),
    (0xcb, 0x67447e7447d5f3d1),
    (0xcc, 0x08c1fb930ad65d6e),
    (0xcd, 0x4934334c5448c073),
    (0xce, 0x1fd18493776ab472),
    (0xcf, 0x37adb69e341178ec),
    (0xd0, 0xd99e28c7615c5f60),
    (0xd1, 0x48ded89667ecc525),
    (0xd2, 0x0dab3bd5d7808c81),
    (0xd3, 0x152e73b027603084),
    (0xd4, 0x646add1ba6086d4b),
    (0xd5, 0x697878e3d9a370d1),
    (0xd6, 0xba6e0f1139331411),
    (0xd7, 0xeffa6db4065be9c6),
    (0xd8, 0xb8b1550673f66a91),
    (0xd9, 0xbb7688833fe15150),
    (0xda, 0xe750d0c4f692c415),
    (0xdb, 0xdd45f59769048300),
    (0xdc, 0x4fcef9d154d89dd3),
    (0xdd, 0xe2e8781072d50147),
    (0xde, 0x35293ce8f2d2a490),
    (0xdf, 0x1d054f0115457f64),
    (0xe6, 0xd7c99bd39c86dec1),
    (0xe7, 0x14207d58c147c255),
    (0xe8, 0x4a31c22c23fb24db),
    (0xe9, 0xd29df2e956b82664),
    (0xea, 0x7d5c585bdbeb8daa),
    (0xeb, 0xe52195cdfc59d4d5),
];
// Native Rainy River private crown donor. The clear-season graphic
// keeps the blocked original shoreline silhouette and never changes ice.
const RAINY_THAW: &[(u8, u64)] = &[
    (0xd1, 0xd99e28c7615c5f60),
    (0xd2, 0x48ded89667ecc525),
    (0xd3, 0x0dab3bd5d7808c81),
    (0xd4, 0x152e73b027603084),
    (0xd5, 0x646add1ba6086d4b),
    (0xd6, 0x697878e3d9a370d1),
    (0xd7, 0xba6e0f1139331411),
    (0xd8, 0xeffa6db4065be9c6),
    (0xd9, 0xb8b1550673f66a91),
    (0xda, 0xbb7688833fe15150),
    (0xdb, 0xe750d0c4f692c415),
    (0xdc, 0xdd45f59769048300),
    (0xdd, 0x4fcef9d154d89dd3),
    (0xde, 0xe2e8781072d50147),
    (0xdf, 0x35293ce8f2d2a490),
    (0xfe, 0x1d054f0115457f64),
];
fn thaw_donors(bank: &str) -> &'static [(u8, u64)] {
    match bank {
        "mn_itasca_thaw" => ITASCA_THAW,
        "mn_tamarack_thaw" => TAMARACK_THAW,
        "mn_winter_outdoor" => RAINY_THAW,
        _ => &[],
    }
}
fn thaw_signature(ink: &[u8; 64]) -> u64 {
    ink.iter().fold(0xcbf29ce484222325u64, |h, &v| {
        (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
    })
}
fn late_thaw_native(map: &str, bank: &str, tiles: &[BattleTransitionTile]) -> bool {
    let intended = match bank {
        "mn_itasca_thaw" => map.starts_with("MnR14C"),
        "mn_tamarack_thaw" => map.starts_with("MnR20C"),
        "mn_winter_outdoor" => map == "MnRainyRiverIcefields",
        _ => false,
    };
    intended
        && thaw_donors(bank).iter().all(|(g, s)| {
            tiles
                .get(usize::from(*g))
                .is_some_and(|t| thaw_signature(&t.indices) == *s)
        })
}
fn thaw_tree(bank: &str, g: u8) -> bool {
    thaw_donors(bank).iter().any(|(v, _)| *v == g)
}
fn supported(bank: &str) -> bool {
    matches!(
        bank,
        "johto"
            | "johto_modern"
            | "johto_glacier_rail"
            | "mn_duluth_expanded"
            | "mn_outdoor_headwaters_stairs"
            | "mn_state_fair_native"
            | "mn_headwaters"
            | "mn_north_shore"
            | "mn_boundary_safari"
            | "mn_prairie_headwaters"
            | "mn_outdoor_johto_stairs"
            | "mn_r18_shore"
            | "mn_itasca_thaw"
            | "mn_outdoor_modern_stairs_glacier_rail"
            | "mn_tamarack_thaw"
            | "mn_detroit_lakes_glacier_rail"
            | "mn_headwaters_thaw"
            | "mn_marais_shore"
            | "mn_iron_descent_thaw"
            | "mn_minneapolis_city"
            | "mn_winter_north_shore"
            | "mn_river_park"
            | "mn_winter_bemidji_northwoods"
            | "mn_winter_bemidji"
            | "mn_ely_snow"
            | "mn_winter_iron_range"
            | "mn_winter_gunflint"
            | "mn_outdoor_winter_stairs"
            | "mn_winter_border_pines"
            | "mn_winter_border_pines_south"
            | "mn_winter_tamarack"
            | "mn_winter_headwaters_stairs"
            | "mn_winter_headwaters"
            | "mn_winter_itasca_trail"
            | "mn_mothlight_exterior"
            | "mn_winter_outdoor"
    )
}
// Each private winter-bank family has a different packed tree address. The
// interval is only a source candidate: the original clock-resolved native
// tree palette class below must agree for every glyph of a complete WALL.
fn private_tree_glyph(bank: &str, g: u8) -> bool {
    match bank {
        "mn_winter_iron_range" => matches!(g, 0xcf..=0xde),
        "mn_iron_descent_thaw" => matches!(g,0x69..=0x6e|0xcc..=0xdb|0xe6..=0xeb),
        "mn_winter_gunflint" => matches!(g, 0xca..=0xd9),
        "mn_outdoor_winter_stairs" => matches!(g, 0xd0..=0xdf),
        "mn_winter_north_shore" => matches!(g, 0xc8..=0xd7),
        "mn_winter_border_pines" => matches!(g, 0xcc..=0xdb),
        "mn_winter_border_pines_south" => matches!(g,0xd4..=0xdf|0xfc..=0xfe),
        "mn_winter_tamarack" => matches!(g,0xd4..=0xdf|0xec..=0xf7),
        "mn_winter_headwaters_stairs" | "mn_winter_itasca_trail" => {
            matches!(g,0xdc..=0xdf|0xf0..=0xfb)
        }
        "mn_winter_headwaters" => matches!(g, 0xef..=0xfe),
        _ => false,
    }
}
fn private_map(map: &str, bank: &str) -> bool {
    match bank {
        "mn_winter_iron_range" => map.starts_with("MnR09C"),
        "mn_iron_descent_thaw" => map.starts_with("MnR10C"),
        "mn_winter_gunflint" => map.starts_with("MnR12C"),
        "mn_outdoor_winter_stairs" | "mn_winter_north_shore" => {
            map.starts_with("MnR13C") || map == "MnElyShorePass"
        }
        "mn_winter_border_pines" | "mn_winter_border_pines_south" => map.starts_with("MnR17C"),
        "mn_winter_tamarack" => map.starts_with("MnR20C"),
        "mn_winter_headwaters_stairs" | "mn_winter_headwaters" => map.starts_with("MnR08C"),
        "mn_winter_itasca_trail" => map.starts_with("MnR14C"),
        _ => false,
    }
}
fn private_quad(
    bank: &str,
    role: &str,
    g: [u8; 4],
    surfaces: &[super::landscape::Surface],
) -> bool {
    role == "WALL"
        && g.into_iter().all(|v| {
            private_tree_glyph(bank, v) && surfaces.get(usize::from(v)).is_some_and(|s| s.tree())
        })
}
pub(super) fn recipe(bank: &str, roles: &[String], g: &[u8]) -> bool {
    if !roles.iter().map(String::as_str).eq(["WALL"; 4]) || g.len() != 16 || !supported(bank) {
        return false;
    }
    (bank == "mn_mothlight_exterior" && g == CEDAR_RECIPE)
        || (bank == "mn_winter_bemidji" && g == BEMIDJI_RECIPE)
        || (bank == "mn_ely_snow" && g == ELY_RECIPE)
        || (bank == "mn_winter_bemidji_northwoods" && g.iter().all(|&v| bemidji_tree(bank, v)))
        || g == LEGACY
        || g == MODERN
        || matches!(
            bank,
            "johto"
                | "mn_headwaters"
                | "mn_outdoor_headwaters_stairs"
                | "mn_north_shore"
                | "mn_boundary_safari"
                | "mn_r18_shore"
                | "mn_river_park"
        ) && g.iter().all(|v| matches!(v, 0xf0..=0xfe))
}
// A mixed composition may have one genuinely complete tree quadrant next
// to a preserved log, flower, sign or wall. Its four source glyphs and its
// own collision must all prove a crown; do not ever paint the other quadrant.
pub(super) fn crown_quadrant(bank: &str, role: &str, g: [u8; 4]) -> bool {
    if role != "WALL" || !supported(bank) {
        return false;
    }
    (bank == "mn_winter_bemidji_northwoods" && g.iter().all(|&v| bemidji_tree(bank, v)))
        || matches!(
            g,
            [0x1e, 0x1f, 0x2e, 0x2f]
                | [0x2e, 0x2f, 0x3e, 0x3f]
                | [0x1e, 0x1f, 0x13, 0x15]
                | [0x13, 0x15, 0x3e, 0x3f]
        )
        || matches!(
            bank,
            "johto"
                | "mn_headwaters"
                | "mn_outdoor_headwaters_stairs"
                | "mn_north_shore"
                | "mn_boundary_safari"
                | "mn_r18_shore"
                | "mn_river_park"
        ) && g.iter().all(|v| matches!(v, 0xf0..=0xfe))
}
fn family(name: &str) -> &str {
    let tail = name.get(name.len().saturating_sub(6)..).unwrap_or("");
    if tail.len() == 6
        && tail.as_bytes()[0] == b'C'
        && tail.as_bytes()[3] == b'R'
        && [1, 2, 4, 5]
            .into_iter()
            .all(|i| tail.as_bytes()[i].is_ascii_digit())
    {
        &name[..name.len() - 6]
    } else {
        name
    }
}
pub(super) struct Art<'a> {
    name:&'a str,
    bank:&'a str,
    blocks: &'a [u16],
    layout: &'a [u8],
    forest: Vec<[bool; 4]>,
    beds: BTreeMap<u16, [Option<Plant>; 4]>,
    width: i32,
    height: i32,
    chart: [i32; 2],
    salt: i32,
    joins: [bool; 4],
    ground: [u8; 3],
    stand: Stand,
    light: Light,
    snow: bool,
    seam:bool,
    canopy_clearings: std::collections::BTreeSet<(i32,i32)>,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        colored: &[BattleTransitionTile],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let name = &source.map.map_name;
        let bank = &source.tileset.tileset_id;
        let env = source.map.attributes.environment.as_deref()?;
        if !matches!(ground, Ground::Green | Ground::Snow)
            || !name.starts_with("Mn")
            || !matches!(env, "TOWN" | "ROUTE" | "FOREST")
            || !supported(bank)
            || !bemidji_native(name, bank, native)
            || !ely_native(name, bank, native)
            || (bank == "mn_winter_outdoor" && !late_thaw_native(name, bank, native))
            || (bank == "mn_mothlight_exterior"
                && (name != "MnMaraisCedarApproach" || !cedar_native(native)))
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let packed = modern_packed(name, bank, native);
        let late = late_thaw_native(name, bank, native);
        let private = private_map(name, bank)
            .then(|| super::winter::surfaces(bank, &source.art_key.time_of_day, native));
        let mut beds = BTreeMap::new();
        let forest = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(id, g)| {
                let roles = tileset_collision_tokens(source.tileset, id as u16);
                if bank=="mn_outdoor_headwaters_stairs"&&crystal_core::northstar::tree_seasons::route3_north::known_recipe(id as u16)
                    && !crystal_core::northstar::tree_seasons::route3_north::exact_recipe(id as u16,g) {
                    return [false;4];
                }
                let whole = |q: usize| {
                    let a=q/2*8+q%2*2;
                    [g[a],g[a+1],g[a+4],g[a+5]].into_iter().all(|id| native.get(usize::from(id)).is_some_and(|t|t.priority_from_row.is_none()))
                };
                if packed && name == "MnRochester"
                    && roles.is_some_and(|r| r.iter().map(String::as_str).eq(["WALL"; 4]))
                    && let Some(crowns) = rochester_crowns(id, g)
                {
                    return std::array::from_fn(|q| crowns[q] && whole(q));
                }
                // The pines and the caps share a single four-wall block.
                // Paint each on the same lawn as the adjoining woodland.
                if name == "MnBrainerd" && bank == "mn_outdoor_johto_stairs"
                    && ground == Ground::Green
                    && let Some(roles) = roles
                    && let Ok(art) = g.try_into()
                    && let Some(plants) = world_art_south::beds(bank, id as u16, art, roles)
                    && (0..4).all(whole)
                {
                    beds.insert(id as u16, plants);
                    return plants.map(|p| p.is_none());
                }
                if roles.is_some_and(|r| {
                    recipe(bank, r, g)
                        || name == "MnR19C00R00"
                            && bank == "mn_outdoor_johto_stairs"
                            && r.iter().map(String::as_str).eq(["WALL"; 4])
                            && route19::exact_recipe(id as u16, g)
                        || packed && packed_full(r, g)
                        || late
                            && r.iter().map(String::as_str).eq(["WALL"; 4])
                            && g.iter().all(|&v| thaw_tree(bank, v))
                }) {
                    return std::array::from_fn(whole);
                }
                // Mixed wall/floor eave shapes own a priority layer in the
                // native compositor. Preserve those complete metatiles even
                // if a reused lower glyph resembles a crown.
                if roles.is_some_and(|r| {
                    r.len() == 4
                        && r[0] == "FLOOR"
                        && r[1] == "FLOOR"
                        && r[2..]
                            .iter()
                            .all(|v| v == "WALL" || super::super::priority_collision_token(v))
                }) {
                    return [false; 4];
                }
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    whole(q) && roles.and_then(|r| r.get(q)).is_some_and(|role| {
                        crown_quadrant(bank, role, [g[a], g[a + 1], g[a + 4], g[a + 5]])
                            || (packed
                                && role == "WALL"
                                && [g[a], g[a + 1], g[a + 4], g[a + 5]]
                                    .into_iter()
                                    .all(packed_tree))
                            || (late
                                && role == "WALL"
                                && [g[a], g[a + 1], g[a + 4], g[a + 5]]
                                    .into_iter()
                                    .all(|v| thaw_tree(bank, v)))
                            || private.as_ref().is_some_and(|surfaces| {
                                private_quad(
                                    bank,
                                    role,
                                    [g[a], g[a + 1], g[a + 4], g[a + 5]],
                                    surfaces,
                                )
                            })
                    })
                })
            })
            .collect::<Vec<_>>();
        if forest.iter().all(|v| !v.contains(&true)) {
            return None;
        }
        // Exposed crown corners use the actual clock-lit native open-lawn backing.
        // On an unusual sheet without that source, the regular forest ground ink is
        // safer than borrowing an unrelated foreground's palette index.
        let snow = ground == Ground::Snow;
        let ground = if snow {
            light.illuminate([[236,247,254];4])[0]
        } else if name == "MnElyShorePass" && bank == "mn_winter_north_shore" {
            light.illuminate(super::northern_floor::PORTAGE)[0]
        } else { colored
            .get(if bank == "mn_ely_snow" { 0x2c } else { 5 })
            .filter(|t| {
                t.indices.iter().filter(|&&i| i == 0).count() >= 30
                    && super::regional_meadows::generic_palette(t.palette, light).is_some()
            })
            .map(|t| t.palette[0])
            .unwrap_or(light.illuminate([[181, 239, 132]; 4])[0]) };
        let f = family(name);
        let joins = ["north", "east", "south", "west"].map(|dir| {
            source.map.attributes.connections.iter().any(|c| {
                c.direction.eq_ignore_ascii_case(dir) && c.offset == 0 && family(&c.target_map) == f
            })
        });
        Some(Self {
            name,
            bank,
            blocks: &source.map.blocks,
            layout,
            forest,
            beds,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(name),
            salt: salt(name),
            joins,
            ground,
            stand: stand_for(name, env),
            light,
            snow,
            seam:super::grove::seam::valid(source,layout,super::grove::seam::Side::Rochester),
            canopy_clearings: super::super::building_pixels::canopy_clearings(source.map,source.tileset),
        })
    }
    pub(super) fn is_forest(&self, x: i32, y: i32) -> bool {
        let (w, h) = (self.width * 2, self.height * 2);
        if y < 0 && !self.joins[0]
            || x >= w && !self.joins[1]
            || y >= h && !self.joins[2]
            || x < 0 && !self.joins[3]
        {
            return false;
        }
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        if self.canopy_clearings.contains(&(x,y)) {return false;}
        self.blocks
            .get((y / 2 * self.width + x / 2) as usize)
            .and_then(|&b| self.forest.get(usize::from(b)))
            .is_some_and(|r| r[(y % 2 * 2 + x % 2) as usize])
    }
    fn native_windbreak(&self,x:i32,y:i32)->Option<crystal_core::northstar::tree_seasons::WindbreakTree> {
        if self.name=="MnBoundaryWaters" {
            if x<0 || y<0 || x>=self.width*2 || y>=self.height*2
                || !self.is_forest(x,y) || !self.is_forest(x,y^1) {return None;}
            let raw=*self.blocks.get((y/2*self.width+x/2)as usize)?;
            let recipe=self.layout.get(raw as usize*16..raw as usize*16+16)?;
            return crystal_core::northstar::tree_seasons::boundary::movement(self.name,self.bank,x,y,raw,recipe);
        }
        if self.name=="MnMilleLacs" {
            if x<0||y<0||x>=self.width*2||y>=self.height*2||!self.is_forest(x,y)||!self.is_forest(x,y^1){return None;}
            let raw=*self.blocks.get((y/2*self.width+x/2) as usize)?;
            let layout=self.layout.get(usize::from(raw)*16..(usize::from(raw)+1)*16)?;
            return crystal_core::northstar::lake_groves::private_movement(self.name,self.bank,x,y,raw,layout);
        }
        if !matches!(self.name,"MnMankato"|"MnRochester"|"MnR03C00R00"|"MnR03C00R01")
           || x<0 || y<0 || x>=self.width*2 || y>=self.height*2
           || !self.is_forest(x,y) || !self.is_forest(x,y^1) {return None;}
        let raw=*self.blocks.get((y/2*self.width+x/2) as usize)?;
        crystal_core::northstar::tree_seasons::movement_windbreak(self.name,self.bank,x,y,raw)
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        t: &mut BattleTransitionTile,
    ) -> Option<super::Fill<'static>> {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if t.priority_from_row.is_some()
            || self
                .layout
                .get(usize::from(block) * 16 + (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize)
                != Some(&glyph)
        {
            return None;
        }
        let outside = |u: i32, v: i32| u < 0 || v < 0 || u >= self.width || v >= self.height;
        let margin = outside(a, b);
        if !margin
            && let Some(plants) = self.beds.get(&block)
            && let Some(plant) = plants[((y % 4 / 2) * 2 + x % 4 / 2) as usize]
            && self.blocks.get((b * self.width + a) as usize) == Some(&block)
        {
            world_art_south::mushrooms(t, [x, y], plant, self.ground, self.light, self.snow);
            return Some(super::Fill::Tile);
        }
        if !margin && self.name == "MnRochester" && matches!(block, 0xa1 | 0xa2)
            && x % 4 < 2 && y % 4 >= 2
            && self.blocks.get((b * self.width + a) as usize) == Some(&block)
            && self.forest.get(usize::from(block)) == Some(&[true, true, false, true])
        {
            super::world_art_south::rochester_mushrooms(t, [x, y], block, self.ground, self.light, self.snow);
            return Some(super::Fill::Tile);
        }
        if margin {
            // The compositor has already resolved connected maps. Only
            // extend a complete, known four-wall border drawing into the
            // unused camera margin. No clamped path, log or building may
            // acquire a crown from the adjacent map.
            if self.forest.get(usize::from(block)) != Some(&[true; 4]) {
                return None;
            }
        } else if self.blocks.get((b * self.width + a) as usize) != Some(&block)
            || !self.is_forest(x.div_euclid(2), y.div_euclid(2))
        {
            return None;
        }
        let chart = self.chart;
        let tree_at = |u: i32, v: i32| {
            let (col, row) = (u - chart[0] / 2, v - chart[1] / 2);
            (margin && outside(col.div_euclid(2), row.div_euclid(2))) || self.is_forest(col, row)
        };
        if matches!(self.name, "MnR19C00R00" | "MnR19C00R01") {
            // Use a continuous coordinate system through the north/south
            // join. Each paired evergreen keeps the shape in the 3D stand.
            let tile = super::lakeside::stand(
                t,
                [x + chart[0], y + chart[1]],
                self.light,
                self.snow,
                None,
                tree_at,
                |col, row, q| {
                    let x = col * 4 + (q % 2) as i32 * 2;
                    match route19::crown_at("MnR19C00R00", x, row * 4) {
                        Some(route19::Crown::Cedar) => lake_groves::Crown::Cedar,
                        Some(route19::Crown::Spruce) => lake_groves::Crown::Spruce,
                        None => lake_groves::mixed_pick(col, row, q),
                    }
                },
            );
            return Some(super::Fill::Trees(tile));
        }
        regional::draw(
            t,
            x + chart[0],
            y + chart[1],
            self.stand,
            self.salt,
            self.snow,
            tree_at,
            |u,v| self.native_windbreak(u-chart[0]/2,v-chart[1]/2),
        );
        if self.seam {super::grove::seam::redraw(t,self.snow,super::grove::seam::Side::Rochester,x,y,
            |u,v|self.is_forest(u,v),|u,v|self.native_windbreak(u,v));}
        t.palette = self.light.illuminate(t.palette);
        t.palette[0] = self.ground;
        if self.seam {super::grove::seam::blend_palette(t,self.light,self.snow,super::grove::seam::Side::Rochester,x,y);}
        Some(super::Fill::Tile)
    }
}
#[cfg(test)]
pub(super) fn proof_palette(map: &str, env: &str, time: &str) -> Option<[[u8; 3]; 4]> {
    Some(Light::for_time(time)?.illuminate(stand_for(map, env).inks()))
}
#[cfg(test)]
pub(super) fn proof_source(bank: &str, roles: &[String], layout: &[u8]) -> bool {
    recipe(bank, roles, layout) || (bank == "johto_modern" && packed_full(roles, layout))
}
#[cfg(test)]
pub(super) fn proof_private(bank: &str, g: [u8; 4]) -> bool {
    g.into_iter().all(|v| private_tree_glyph(bank, v))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mille_private_rounded_left_and_evergreen_right_are_their_real_native_halves() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::*;
        let mut blocks=vec![0;24*28];blocks[24+3]=0xae;
        let mut layout=vec![0;0xaf*16];layout[0xae*16..0xaf*16].copy_from_slice(&[0xf7,0xf6,0xfe,0xfd,0xf5,0xf4,0xfb,0xfa,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]);
        let mut forest=vec![[false;4];0xaf];forest[0xae]=[true;4];
        let mut art=Art{name:"MnMilleLacs",bank:"mn_headwaters",blocks:&blocks,layout:&layout,forest,width:24,height:28,chart:[160,-4],salt:0,joins:[false;4],ground:[1,2,3],stand:Stand::Boreal,light:Light::Day,snow:false,seam:false,canopy_clearings:Default::default()};
        for snow in [false,true] {art.snow=snow;for y in [2,3] {assert_eq!(art.native_windbreak(6,y),Some(Maple));assert_eq!(art.native_windbreak(7,y),Some(Spruce));}}
        art.canopy_clearings.insert((6,3));assert!(art.native_windbreak(6,2).is_none());assert_eq!(art.native_windbreak(7,2),Some(Spruce));
    }
        #[test]
    fn rochester_modern_west_bank_keeps_true_conifer_not_civic_deciduous() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::*;
        let mut blocks=vec![0;20*16];blocks[10*20]=5;
        let layout=[0;96];let mut forest=vec![[false;4];6];forest[5]=[true;4];
        let mut art=Art{name:"MnRochester",bank:"johto_modern",blocks:&blocks,layout:&layout,
            forest,width:20,height:16,chart:[0,0],salt:0,joins:[false;4],ground:[1,2,3],
            stand:Stand::Civic,light:Light::Day,snow:false,seam:false,canopy_clearings:Default::default()};
        for x in [0,1] {
            let clear=art.native_windbreak(x,20).unwrap();assert!(matches!(clear,Spruce|Cedar));
            for snow in [false,true] {art.snow=snow;assert_eq!(art.native_windbreak(x,21),Some(clear));}
        }
        assert!(art.native_windbreak(0,18).is_none());
        art.canopy_clearings.insert((1,21));assert!(art.native_windbreak(1,20).is_none());
    }

    #[test]
    fn mankato_native_windbreak_rejects_wrong_source_and_preserves_both_anchors() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::*;
        let blocks=[0,0,0,0,5];let layout=[0;96];
        let mut forest=vec![[false;4];6];forest[5]=[true;4];
        let mut art=Art {name:"MnMankato",bank:"johto",blocks:&blocks,layout:&layout,
            forest,width:5,height:1,chart:[0,0],salt:0,joins:[false;4],ground:[1,2,3],
            stand:Stand::Civic,light:Light::Day,snow:false,seam:false,canopy_clearings:Default::default()};
        let expected=art.native_windbreak(8,0).unwrap();assert!(matches!(expected,Spruce|Cedar));
        assert_eq!(art.native_windbreak(8,1),Some(expected));
        art.snow=true;assert_eq!(art.native_windbreak(8,0),Some(expected));
        assert!(art.native_windbreak(7,0).is_none());
        art.forest[5][2]=false;
        assert!(art.native_windbreak(8,0).is_none());
    }

    #[test]
    fn private_tree_requires_the_authored_bank_range_palette_and_wall() {
        use super::super::landscape::Surface;
        let mut surfaces = vec![Surface::Native; 256];
        for g in [0xd1, 0xd2, 0xd5, 0xd6] {
            surfaces[g] = Surface::Fir;
        }
        let g = [0xd6, 0xd5, 0xd2, 0xd1];
        assert!(private_quad("mn_winter_iron_range", "WALL", g, &surfaces));
        assert!(!private_quad(
            "mn_winter_iron_range",
            "HEADBUTT_TREE",
            g,
            &surfaces
        ));
        assert!(!private_quad("johto", "WALL", g, &surfaces));
        let wall = vec!["WALL".to_owned(); 4];
        assert!(recipe("mn_mothlight_exterior", &wall, &CEDAR_RECIPE));
        assert!(recipe("mn_winter_bemidji", &wall, &BEMIDJI_RECIPE));
        assert!(recipe("mn_ely_snow", &wall, &ELY_RECIPE));
        assert!(packed_full(&wall, &[0xd1; 16]));
        assert!(thaw_tree("mn_itasca_thaw", 0xd1));
        assert!(thaw_tree("mn_winter_outdoor", 0xfe));
        assert!(!thaw_tree("mn_winter_outdoor", 0xdc - 12));
        assert!(thaw_tree("mn_tamarack_thaw", 0x6c));
        assert!(!thaw_tree("mn_tamarack_thaw", 0x69));
        assert!(!thaw_tree("mn_itasca_thaw", 0xf0));
        assert!(!thaw_tree("mn_winter_tamarack", 0x6c));

        assert!(!packed_full(&wall, &[0x6; 16]));
        assert!(!packed_full(
            &["WALL".into(), "WALL".into(), "WALL".into(), "FLOOR".into()],
            &[0xd1; 16]
        ));
        assert!(!recipe("johto", &wall, &ELY_RECIPE));
        assert!(crown_quadrant(
            "mn_winter_bemidji_northwoods",
            "WALL",
            [0x66, 0x67, 0x68, 0x69]
        ));
        assert!(!crown_quadrant(
            "mn_winter_bemidji_northwoods",
            "WALL",
            [0xe3, 0xe4, 0xe6, 0xe7]
        ));
        assert!(!crown_quadrant(
            "mn_winter_bemidji_northwoods",
            "HEADBUTT_TREE",
            [0x66, 0x67, 0x68, 0x69]
        ));
        assert!(!recipe("johto", &wall, &CEDAR_RECIPE));
        assert!(!recipe(
            "mn_mothlight_exterior",
            &["WALL".into(), "FLOOR".into(), "WALL".into(), "WALL".into()],
            &CEDAR_RECIPE
        ));
        surfaces[0xd1] = Surface::Snow;
        assert!(!private_quad("mn_winter_iron_range", "WALL", g, &surfaces));
        assert!(private_map("MnR09C00R00", "mn_winter_iron_range"));
        assert!(!private_map("MnGrandRapids", "mn_winter_iron_range"));
    }
    #[test]
    fn only_real_whole_forest_canopy_qualifies() {
        let wall = vec!["WALL".to_owned(); 4];
        assert!(recipe("johto", &wall, &LEGACY));
        assert!(recipe("mn_north_shore", &wall, &[0xf8; 16]));
        assert!(!recipe("johto", &wall, &[0xe0; 16]));
        assert!(crown_quadrant("johto", "WALL", [0xf8, 0xf9, 0xfc, 0xfd]));
        assert!(!crown_quadrant("johto", "FLOOR", [0xf8, 0xf9, 0xfc, 0xfd]));
        assert!(!crown_quadrant("johto", "WALL", [0xf8, 3, 0xfc, 0xfd]));
        let mut grass = wall;
        grass[0] = "HEADBUTT_TREE".into();
        assert!(!recipe("johto", &grass, &LEGACY));
        assert!(!recipe("cave", &vec!["WALL".into(); 4], &LEGACY));
    }
}
