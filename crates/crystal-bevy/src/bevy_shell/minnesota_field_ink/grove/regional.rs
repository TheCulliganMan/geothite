//! Original whole native-scale tree art for additional regional stands.
//! Each silhouette has its own crown, branch/trunk proportion and ink rhythm.
use super::super::{Palette, northern_floor::hash};
use super::{BIRCH, FIR, MAPLE, OAK, SPRUCE, Tree, WHITE_PINE, stamp, season_tree};
use crate::bevy_shell::BattleTransitionTile;

// Tamarack: sparse fine ascending branch sprays and a long narrow trunk.
const TAMARACK: Tree = [
    b".......33.......",
    b"......3113......",
    b"......3123......",
    b"....3311133.....",
    b".....332233.....",
    b"......3133......",
    b"...33311123.....",
    b"....31222233....",
    b".....331233.....",
    b"..33311112233...",
    b"...3112222233...",
    b"....33322333....",
    b".......323......",
    b".......323......",
    b".......323......",
    b"......33333.....",
];
// Jack pine: bent, wind-carved asymmetric crown with exposed crooked stem.
const JACK_PINE: Tree = [
    b".........33.....",
    b"......3331133...",
    b".....311111223..",
    b"....3111212223..",
    b".....333223333..",
    b"....33112333....",
    b"...3111122233...",
    b"..31112212223...",
    b"...333222333....",
    b".....331233.....",
    b"......3323......",
    b".......323......",
    b".......323......",
    b"......323.......",
    b"......323.......",
    b".....33333......",
];
// Cedar: soft broad overlapping sprays, heavy lower skirt, tiny visible stem.
const CEDAR: Tree = [
    b"......333.......",
    b".....31133......",
    b"....3111123.....",
    b"...311112233....",
    b"..31112212233...",
    b"...3222112233...",
    b"..31112211223...",
    b".3111122222233..",
    b".31211212212233.",
    b"3111211222222233",
    b"3122222112122223",
    b".33322222222333.",
    b"..33333322333...",
    b"......3223......",
    b"......3223......",
    b".....333333.....",
];
// Aspen: broad airy rounded leaves above a pale, slender trunk.
const ASPEN: Tree = [
    b"......333.......",
    b"....3311133.....",
    b"...311011113....",
    b"..31111111223...",
    b".310111212223...",
    b".3111122112233..",
    b"..311221212233..",
    b"..332222222333..",
    b"....33313333....",
    b".....333033.....",
    b".......303......",
    b".......303......",
    b".......313......",
    b".......303......",
    b".......303......",
    b"......33333.....",
];
// Willow: softer laterally spreading crown, hanging leaf fingers and fork.
const WILLOW: Tree = [
    b".....333333.....",
    b"...3311111333...",
    b"..311111112223..",
    b".31112111122223.",
    b"3111112121222223",
    b"3112111222221223",
    b"3122212221222223",
    b"3122222112222223",
    b".32222221222223.",
    b".32223222232223.",
    b"..323333233323..",
    b".....323333.....",
    b"......3233......",
    b"......323.......",
    b"......323.......",
    b".....33333......",
];
const BARE_ASPEN: Tree = [
    b".......3........",
    b"......33.3......",
    b"....3..3.3......",
    b"....3..33.......",
    b".....3.3...3....",
    b"..3..333..3.....",
    b"...33.33.3......",
    b".....3333.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b"......3333......",
];
const BARE_WILLOW: Tree = [
    b"......3333......",
    b"....33....33....",
    b"..33...33...33..",
    b".33..333333..33.",
    b"33...3.33.3...33",
    b"3...3..33..3...3",
    b"3...3..33..3...3",
    b"3....3333....3.3",
    b".3...3333....3..",
    b".....3333.......",
    b"......333.......",
    b"......333.......",
    b"......333.......",
    b"......333.......",
    b"......333.......",
    b".....33333......",
];
const BARE_TAMARACK: Tree = [
    b".......33.......",
    b".......33.......",
    b".....3.33.3.....",
    b"......3333......",
    b".......33.......",
    b"...3...33...3...",
    b"....33333333....",
    b".......33.......",
    b"..3....33....3..",
    b"...3333333333...",
    b".......33.......",
    b".3.....33.....3.",
    b"..333333333333..",
    b".......33.......",
    b".......33.......",
    b"......3333......",
];
/// A single crown shared by the two halves of a woodland edge.
pub(in crate::bevy_shell::minnesota_field_ink) fn edge_crown(
    stand: Stand,
    seed: u32,
    snow: bool,
) -> &'static Tree {
    regional_season(species(stand, seed, seed >> 8).0, snow)
}

pub(super) fn regional_season(tree: &'static Tree, snow: bool) -> &'static Tree {
    if !snow { tree } else if tree==&ASPEN {&BARE_ASPEN} else if tree==&WILLOW {&BARE_WILLOW} else if tree==&TAMARACK {&BARE_TAMARACK} else {season_tree(tree,snow)}
}
// Low thimbleberry and hazel understory. It sits behind every complete
// blocked crown square, so the gaps between lofty trunks read as dense
// impassable shrubs rather than inviting grass clearings.
pub(super) const UNDERSTORY: Tree = [
    b"................",
    b"................",
    b"................",
    b"......33........",
    b"....331133......",
    b"...31122233.....",
    b"..31122223333...",
    b".3112222111223..",
    b".31222211222233.",
    b"3112122221222233",
    b"3122222222222223",
    b".32222232222333.",
    b"..333333233333..",
    b"...3333333333...",
    b".....333333.....",
    b"................",
];
// The same low hazel/thimbleberry layer in winter: snow-laden low twig
// forks, drifting snow and exposed dark stems. Preserve its corner extent
// and physical forest role; do not leave summer's solid teal leaf mass.
const SNOW_UNDERSTORY: Tree = [
    b"................",
    b"................",
    b"................",
    b".......3........",
    b"....3..3..3.....",
    b"...3.3.3.3.3....",
    b"...13.333.31....",
    b"..3..3.3.3..3...",
    b".31..3333..13...",
    b".003..33..300...",
    b"003.33333.3000..",
    b".0113000331100..",
    b"..0011331100....",
    b"...00033000.....",
    b".....11111......",
    b"................",
];

// Light passes between the low boughs of a spruce. Keep the deepest
// shadow close to the stems and leave openings for the moss below.
const SPRUCE_BRUSH: Tree = [
    b"................",
    b"................",
    b"................",
    b"................",
    b"................",
    b"......12........",
    b"....1122...1....",
    b".....122..122...",
    b"..12..23.122....",
    b".1122.23223..12.",
    b"...1222323.122..",
    b".....2233222....",
    b"...1223332......",
    b".....232322.....",
    b".......22.......",
    b"................",
];
pub(super) fn understory(snow:bool)->&'static Tree {
    if snow { &SNOW_UNDERSTORY } else { &UNDERSTORY }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::bevy_shell::minnesota_field_ink) enum Stand {
    Shore,
    Boundary,
    Boreal,
    River,
    Prairie,
    Civic,
}
impl Stand {
    pub(in crate::bevy_shell::minnesota_field_ink) fn for_map(map: &str, env: &str) -> Self {
        if matches!(map, "MnBoundaryWaters" | "MnPreservePineEntry")
            || map.starts_with("MnBoundarySafariC")
        {
            return Self::Boundary;
        }
        if matches!(map, "MnDuluth" | "MnGrandMarais" | "MnDevilsKettle")
            || map.starts_with("MnMarais")
            || map.starts_with("MnR11")
            || map.starts_with("MnR13")
        {
            return Self::Shore;
        }
        if map.starts_with("MnMississippi") || map.starts_with("MnR03") || map.starts_with("MnR05")
        {
            return Self::River;
        }
        if map.starts_with("MnR16")
            || map.starts_with("MnR19")
            || matches!(
                map,
                "MnMoorhead"
                    | "MnDetroitLakes"
                    | "MnDetroitLakesApproach"
                    | "MnFieldMargin"
                    | "MnFormerShores"
            )
        {
            return Self::Prairie;
        }
        if env == "TOWN"
            && !matches!(
                map,
                "MnLeechLake" | "MnMilleLacs" | "MnLakeItasca"
            )
        {
            return Self::Civic;
        }
        Self::Boreal
    }
    pub(in crate::bevy_shell::minnesota_field_ink) fn inks(self) -> Palette {
        let back = super::SOUTH_FOREST_GROUND;
        match self {
            Self::Shore => [back, [148, 207, 110], [52, 142, 92], [24, 78, 64]],
            Self::Boundary => [back, [141, 188, 107], [51, 117, 88], [22, 61, 62]],
            Self::Boreal => [back, [141, 208, 105], [54, 141, 88], [24, 80, 63]],
            Self::River => [back, [159, 211, 109], [66, 150, 88], [29, 82, 63]],
            Self::Prairie => [back, [158, 211, 100], [65, 148, 83], [30, 82, 60]],
            Self::Civic => [back, [154, 214, 107], [62, 151, 88], [26, 82, 63]],
        }
    }
}
pub(super) fn native_tree(kind:crystal_core::northstar::tree_seasons::WindbreakTree)->&'static Tree {
    use crystal_core::northstar::tree_seasons::WindbreakTree::*;
    match kind {Spruce=>&SPRUCE,Cedar=>&CEDAR,Oak=>&OAK,Maple=>&MAPLE}
}
pub(super) fn species(stand: Stand, local: u32, cluster: u32) -> (&'static Tree, [u8; 4]) {
    let broad = cluster % 7;
    let pick = (local % 9) as usize;
    let (tree, mut inks) = match stand {
        Stand::Shore => {
            use crystal_core::northstar::tree_seasons::shore::{ShoreTree,shore_tree};
            (match shore_tree(pick,broad) {
                ShoreTree::Aspen=>&ASPEN,ShoreTree::JackPine=>&JACK_PINE,
                ShoreTree::Cedar=>&CEDAR,ShoreTree::WhitePine=>&WHITE_PINE,
                ShoreTree::Fir=>&FIR,ShoreTree::Spruce=>&SPRUCE,ShoreTree::Tamarack=>&TAMARACK,
            },[1,1,2,3])
        }
        Stand::Boreal | Stand::Boundary => {
            use crystal_core::northstar::tree_seasons::boreal::{BorealTree,boreal_tree};
            (match boreal_tree(pick,broad) {
                BorealTree::Tamarack=>&TAMARACK,BorealTree::Aspen=>&ASPEN,
                BorealTree::Birch=>&BIRCH,BorealTree::Cedar=>&CEDAR,
                BorealTree::Spruce=>&SPRUCE,BorealTree::WhitePine=>&WHITE_PINE,
                BorealTree::Fir=>&FIR,BorealTree::JackPine=>&JACK_PINE,
            },[1,1,2,3])
        }
        Stand::River => {
            use crystal_core::northstar::tree_seasons::winona::{RiverTree,river_tree};
            (match river_tree(pick,broad) {
                RiverTree::Willow=>&WILLOW,RiverTree::Aspen=>&ASPEN,
                RiverTree::Birch=>&BIRCH,RiverTree::Maple=>&MAPLE,RiverTree::Oak=>&OAK,
                RiverTree::WhitePine=>&WHITE_PINE,RiverTree::Cedar=>&CEDAR,
                RiverTree::JackPine=>&JACK_PINE,RiverTree::Spruce=>&SPRUCE,
            },[1,1,2,3])
        }
        Stand::Prairie => {
            use crystal_core::northstar::tree_seasons::moorhead::{PrairieTree,prairie_tree};
            (match prairie_tree(pick,broad) {
                PrairieTree::Oak=>&OAK,PrairieTree::Aspen=>&ASPEN,PrairieTree::Maple=>&MAPLE,
                PrairieTree::Birch=>&BIRCH,PrairieTree::Willow=>&WILLOW,
                PrairieTree::JackPine=>&JACK_PINE,PrairieTree::Cedar=>&CEDAR,
                PrairieTree::WhitePine=>&WHITE_PINE,
            },[1,1,2,3])
        }
        Stand::Civic => {
            use crystal_core::northstar::tree_seasons::winona::{CivicTree,civic_tree};
            (match civic_tree(pick) {
                CivicTree::Oak=>&OAK,CivicTree::Aspen=>&ASPEN,CivicTree::Maple=>&MAPLE,
                CivicTree::WhitePine=>&WHITE_PINE,CivicTree::Cedar=>&CEDAR,
                CivicTree::Birch=>&BIRCH,CivicTree::Spruce=>&SPRUCE,
            }, [1,1,2,3])
        },
    };
    // Pale aspen/birch trunks and slightly darker conifer pockets add
    // variation inside each cohesive local palette, not random recolours.
    if std::ptr::eq(tree, &ASPEN) || std::ptr::eq(tree, &BIRCH) {
        inks[0] = 0;
    }
    if cluster % 2 == 0
        && (std::ptr::eq(tree, &SPRUCE)
            || std::ptr::eq(tree, &FIR)
            || std::ptr::eq(tree, &JACK_PINE)
            || std::ptr::eq(tree, &CEDAR))
    {
        inks[1] = 2;
    }
    (tree, inks)
}
/// Whole movement-square tree anchors. Crowns only overlap existing adjacent
/// forest. Species cluster and stagger under a stable map-family seed.
pub(in crate::bevy_shell::minnesota_field_ink) fn draw(
    tile: &mut BattleTransitionTile,
    x: i32,
    y: i32,
    stand: Stand,
    salt: i32,
    snow: bool,
    tree_at: impl Fn(i32, i32) -> bool,
    native: impl Fn(i32,i32)->Option<crystal_core::northstar::tree_seasons::WindbreakTree>,
) {
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    let (u, v) = (x.rem_euclid(2) * 8, y.rem_euclid(2) * 8);
    let (cx, cy) = (gx + x.rem_euclid(2), gy + y.rem_euclid(2));
    let interior = super::junction(cx, cy, &tree_at);
    tile.palette = if snow { [[236,247,254],[181,219,234],[80,140,148],[40,78,96]] } else { stand.inks() };
    let boreal = !snow && stand == Stand::Boreal;
    if snow {
        super::bare_woodland_floor(tile, x, y, interior);
    } else {
        super::leafy_floor(tile, [x, y], if boreal { 2 } else { 3 }, &tree_at);
    }
    // Layered low brush always belongs to an actual blocked anchor. Mature
    // crowns stamp over it below; where their shifted branches leave a gap,
    // this original lobed shrub still reads as a physical woodland barrier.
    let root = hash(gx + salt, gy - salt);
    let (brush, inks) = if boreal {
        (&SPRUCE_BRUSH, [0, 1, 2, 3])
    } else {
        (understory(snow), if snow { [0,1,2,3] } else { [1,2,2,3] })
    };
    stamp(tile, [-u, -v], brush, 16, root as usize, inks);
    if !boreal && !interior && !tree_at(gx, gy + 1) {
        for (i, p) in tile.indices.iter_mut().enumerate() {
            let a = u + (i % 8) as i32;
            let b = v + (i / 8) as i32;
            if b >= 13 && (2 * a - 15).abs() <= 11 - (b - 14).abs() * 2 {
                *p = if snow { 1 } else { 2 };
            }
        }
    }
    let j = hash(cx + salt, cy - salt);
    if interior && j % 4 == 0 {
        let (tree, mut inks) = species(
            stand,
            j,
            hash(cx.div_euclid(5) + salt, cy.div_euclid(5) - salt),
        );
        let tree=native(cx,cy).map(native_tree).unwrap_or(tree);
        inks[0] = 1;
        stamp(
            tile,
            [(cx - gx) * 16 - u - 8, (cy - gy) * 16 - v - 8],
            regional_season(tree,snow),
            12 + (j % 4) as i32,
            j as usize,
            inks,
        );
    }
    for row in gy..=gy + 1 {
        for col in gx..=gx + 1 {
            if !tree_at(col, row) {
                continue;
            }
            let local = hash(col + salt, row - salt);
            let group = hash(col.div_euclid(5) + salt, row.div_euclid(6) - salt);
            let (north, west, east, south, corner) = (
                tree_at(col, row - 1),
                tree_at(col - 1, row),
                tree_at(col + 1, row),
                tree_at(col, row + 1),
                tree_at(col - 1, row - 1),
            );
            let shift = if west && (!north || corner) {
                (local % 7) as i32 + if row % 2 != 0 && east { 3 } else { 0 }
            } else {
                0
            };
            let rise = if north { ((local >> 5) % 8) as i32 } else { 0 };
            let size = 16 + shift.min(rise).min(5);
            let dx = if east { shift } else { size - 16 };
            let dy = if south { rise } else { size - 16 };
            let (tree, mut inks) = species(stand, local, group);
            let tree=if let Some(kind)=native(col,row) {
                inks=[1,1,2,3];native_tree(kind)
            } else {tree};
            if interior {
                inks[0] = 1;
            }
            stamp(
                tile,
                [(col - gx) * 16 - u - dx, (row - gy) * 16 - v - dy],
                regional_season(tree,snow),
                size,
                local as usize,
                inks,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windbreak_classic_crown_library_matches_native_species_and_seasons() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::*;
        for (kind,clear) in [(Spruce,&SPRUCE),(Cedar,&CEDAR),(Oak,&OAK),(Maple,&MAPLE)] {
            let tree=native_tree(kind);
            assert_eq!(tree,clear);
            assert_eq!(regional_season(tree,false),clear);
            let winter=regional_season(tree,true);
            if matches!(kind,Spruce|Cedar) {assert_eq!(winter,clear);}
            else {assert_ne!(winter,clear);assert_eq!(winter,season_tree(clear,true));}
        }
    }

    #[test]
    fn solid_forest_keeps_dense_understory_between_real_crowns() {
        for stand in [
            Stand::Shore,
            Stand::Boreal,
            Stand::Boundary,
            Stand::River,
            Stand::Prairie,
            Stand::Civic,
        ] {
            for y in 0..24 {
                for x in 0..24 {
                    let mut tile = BattleTransitionTile {
                        indices: [0; 64],
                        palette: [[0; 3]; 4],
                        priority_from_row: None,
                    };
                    draw(&mut tile, x, y, stand, 91, false, |_, _| true,|_,_|None);
                    assert!(
                        tile.indices.iter().all(|&v| v != 0),
                        "blocked interior must not read as a lawn opening"
                    );
                }
            }
        }
    }
    #[test]
    fn snowy_civic_woodland_preserves_blocked_brush_and_bright_ground() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::{Maple,Spruce};
        let mut clear=[0usize;4];let mut cold=[0usize;4];
        for y in 16..36 {for x in 24..44 {
            for (snow,ink) in [(false,&mut clear),(true,&mut cold)] {
                let mut tile=BattleTransitionTile{indices:[0;64],palette:[[0;3];4],priority_from_row:None};
                draw(&mut tile,x,y,Stand::Civic,91,snow,|_,_|true,
                    |u,v|Some(if (u+v).rem_euclid(3)!=0 {Maple}else{Spruce}));
                for p in tile.indices {ink[p as usize]+=1;}
            }
        }}
        assert_eq!(clear[0],0,"no clear forest change");
        assert!(cold[0]+cold[1]>20*20*64/3,"snow-covered civic forest floor");
        assert!(cold[3]>20*20*64/10,"snow does not remove blocked canopy/brush");
    }
    #[test]
    fn every_regional_species_keeps_its_taxonomy_in_winter() {
        for stand in [Stand::Shore, Stand::Boundary, Stand::Boreal, Stand::River, Stand::Prairie, Stand::Civic] {
            for seed in 0..63 { for group in 0..49 {
                let (tree,_) = species(stand,seed,group);
                let w=regional_season(tree,true);
                if tree==&ASPEN {assert_eq!(w,&BARE_ASPEN)} else if tree==&WILLOW {assert_eq!(w,&BARE_WILLOW)} else if tree==&TAMARACK {assert_eq!(w,&BARE_TAMARACK)} else {assert_eq!(w,season_tree(tree,true));}
            }}
        }
    }
    #[test]
    fn signature_tree_drawings_are_distinct_and_full_height() {
        let forms = [&TAMARACK, &JACK_PINE, &CEDAR, &ASPEN, &WILLOW];
        let mut set = std::collections::BTreeSet::new();
        for t in forms {
            assert!(
                t.iter()
                    .all(|r| r.iter().all(|b| matches!(b, b'.' | b'0'..=b'3')))
            );
            assert!(t[0].contains(&b'3') && t[15].contains(&b'3'));
            set.insert(t.iter().flat_map(|r| r.iter()).copied().collect::<Vec<_>>());
        }
        assert_eq!(set.len(), 5);
    }
}
