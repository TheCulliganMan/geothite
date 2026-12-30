//! Draw whole short trees at exposed edges. Inside a grove their crowns
//! overlap, with one continuous palette across the source block seams.

pub(super) mod regional;
pub(super) mod seam;
use super::BattleTransitionTile;
use super::landscape;

type Tree = [&'static [u8; 16]; 16];

const BIRCH: Tree = [
    b"......333.......",
    b"....3311133.....",
    b"...310111113....",
    b"...3111021133...",
    b"..31111112223...",
    b"...3112122223...",
    b"..311121122223..",
    b"..312221212223..",
    b"...3211222233...",
    b"....3330233.....",
    b".....33003......",
    b"......3203......",
    b"......3003......",
    b"......3023......",
    b"......3003......",
    b".....333333.....",
];

const WHITE_PINE: Tree = [
    b"......333.......",
    b".....31113......",
    b"...33111223.....",
    b"....33222233....",
    b".....311133.....",
    b"...331122233....",
    b"..31112222233...",
    b"...333211333....",
    b"....31112233....",
    b"..33112222233...",
    b".31112222222233.",
    b"..333322233333..",
    b"......3223......",
    b"......3223......",
    b"......3223......",
    b".....333333.....",
];

// The full forest block on these sheets is permanently solid. Preserve lone
// interaction trees, signs, ledges and the mixed shoreline drawings.
pub(super) fn northwoods(source: &super::ResolvedRenderSource<'_>) -> Option<landscape::Light> {
    if !matches!(
        source.map.map_name.as_str(),
        "MnLeechLake"
            | "MnLakeItasca"
            | "MnMilleLacs"
            | "MnBrainerd"
            | "MnGrandMarais"
            | "MnDetroitLakes"
            | "MnR14C00R00"
    ) {
        return None;
    }
    let cells = super::super::tileset_collision_tokens(source.tileset, 5)?;
    if cells.len() != 4 || cells.iter().any(|token| token != "WALL") {
        return None;
    }
    landscape::Light::for_time(&source.art_key.time_of_day)
}

pub(super) fn mixed_stand(
    tile: &mut BattleTransitionTile,
    [x, y]: [i32; 2],
    light: landscape::Light,
    snow: bool,
) {
    let (col, row) = (x.div_euclid(4), y.div_euclid(4));
    let (u, v) = (x.rem_euclid(4) * 8, y.rem_euclid(4) * 8);
    tile.palette = light.illuminate(if snow {
        [
            [246, 252, 255],
            [203, 230, 243],
            [70, 132, 138],
            [33, 67, 87],
        ]
    } else {
        [[255, 243, 204], [159, 210, 94], [53, 138, 87], [23, 74, 66]]
    });
    if snow { bare_woodland_floor(tile,x,y,true); } else { tile.indices.fill(2); }
    let seed = landscape::variation(col, row);
    // Two offset ranks, with a smaller silhouette in the gap behind them.
    stamp(tile, [9 - u, 6 - v], &SPRUCE, 15, seed, [1, 2, 2, 3]);
    for (i, (left, top)) in [(0, 0), (15, 0), (0, 15), (15, 15)].into_iter().enumerate() {
        let pick = landscape::variation(2 * col + i as i32 % 2, 2 * row + i as i32 / 2);
        use crystal_core::northstar::lake_groves::{Crown,mixed_pick};
        let (tree, inks) = match mixed_pick(col,row,i) {
            Crown::Birch => (&BIRCH, [0, 1, 2, 3]),
            Crown::WhitePine => (&WHITE_PINE, [1, 1, 2, 3]),
            _ => (&SPRUCE, [1, 2, 2, 3]),
        };
        let size = 15 + (pick % 3) as i32;
        let dx = ((pick / 4) % (18 - size) as usize) as i32;
        stamp(
            tile,
            [left + dx - u, top + 17 - size - v],
            season_tree(tree, snow),
            size,
            pick,
            inks,
        );
    }
    // Ferns along the roots, with occasional light-catching fiddleheads.
    if seed % 4 != 0 {
        let side = if seed & 8 == 0 { 2 } else { 12 };
        for (dx, dy, ink) in [
            (0, 1, 3),
            (1, 2, 1),
            (2, 3, 3),
            (2, 1, 1),
            (3, 2, 1),
            (4, 1, 0),
        ] {
            let (a, b) = (side + dx - u, 27 + dy - v);
            if (0..8).contains(&a) && (0..8).contains(&b) {
                tile.indices[(b * 8 + a) as usize] = ink;
            }
        }
    }
}

const OAK: Tree = [
    b"......3333......",
    b"....33111133....",
    b"...3111111123...",
    b"..311111211123..",
    b".31112111222223.",
    b".31121112212223.",
    b"3111111222222233",
    b"3112112222112223",
    b"3122222111122223",
    b".32112221222233.",
    b".32222222223323.",
    b"..333223333233..",
    b"....33322333....",
    b".....33223......",
    b"......3233......",
    b".......33.......",
];

const MAPLE: Tree = [
    b".......33.......",
    b"....3331133.....",
    b"...3111111133...",
    b"...31112111123..",
    b"..311111112223..",
    b".31111221121223.",
    b".31122212222223.",
    b"3111211112222223",
    b"3111111222122223",
    b".32221222212223.",
    b".31222222222323.",
    b"..322233322233..",
    b"...333223333....",
    b"......3223......",
    b"......3323......",
    b".......33.......",
];

const SPRUCE: Tree = [
    b".......33.......",
    b"......3003......",
    b"......3013......",
    b".....300013.....",
    b"....30011123....",
    b"...3011222233...",
    b"....33200333....",
    b"...3000001123...",
    b"..300111112223..",
    b".30112222222233.",
    b"..33220001133...",
    b".3000000111123..",
    b"300011111122223.",
    b"3111222222222233",
    b".33333322333333.",
    b"......3333......",
];

const FIR: Tree = [
    b"................",
    b"......33........",
    b".....3003.......",
    b"....300013......",
    b"....3011123.....",
    b"...301122223....",
    b"..300000113.....",
    b".30001111223....",
    b"..11112222223...",
    b"...232200113....",
    b"..30000001123...",
    b".3000011111223..",
    b"300111221122223.",
    b"311222222222233.",
    b".333333223333...",
    b"......3333......",
];

const BARE_OAK: Tree = [
    b".......3........",
    b".....3.3......3.",
    b".3.3.3..3.3...3.",
    b".3.33...33...31.",
    b"..333...3....333",
    b"...33...33..3...",
    b"33.133..33.3...3",
    b"..3333.33.33..3.",
    b".....3.33.3.33..",
    b"......3333......",
    b"......3333......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
];

const BARE_MAPLE: Tree = [
    b"..3...3.3.......",
    b"..3...3.3..3..33",
    b"..3..3...33..3..",
    b"...3.3...3...3.3",
    b"3..3.3...3..31.3",
    b"3.1133..33..333.",
    b".33333..33.33...",
    b".....3.1333.....",
    b"......333.3.....",
    b"......3333......",
    b"......3333......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
];

const BARE_BIRCH: Tree = [
    b"......3......3..",
    b"..3...3......3..",
    b"..3....3.3..3...",
    b"..3....33...3...",
    b"...3...33..3....",
    b"...3...33113...3",
    b"....3..33333..3.",
    b"....33.3333.33..",
    b"..33.3.313......",
    b"......3333......",
    b"......333.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
    b".......33.......",
];

// Select taxonomy before weather. Hardwoods lose their leaves; conifers
// retain their precise silhouette and acquire only the snow pigment.
fn season_tree(tree: &'static Tree, snow: bool) -> &'static Tree {
    if !snow { return tree; }
    if tree == &OAK { &BARE_OAK } else if tree == &MAPLE { &BARE_MAPLE } else if tree == &BIRCH { &BARE_BIRCH } else { tree }
}
fn grove_species(farm: bool, x: i32, y: i32) -> &'static Tree {
    if farm {
        use crystal_core::northstar::tree_seasons::{orchard, OrchardTree};
        match orchard(x,y) { OrchardTree::Oak => &OAK, OrchardTree::Maple => &MAPLE }
    } else {
        match landscape::variation(x,y) % 9 { 0 => &BIRCH, 1..=4 => &SPRUCE, _ => &FIR }
    }
}
// The ink set is shared across the entire grove. Gold belongs to an
// individual crown, even when part of it overlaps the next source block.
fn stamp(
    tile: &mut BattleTransitionTile,
    origin: [i32; 2],
    tree: &Tree,
    size: i32,
    seed: usize,
    inks: [u8; 4],
) {
    let [left, top] = origin;
    if left >= 8 || top >= 8 || left + size <= 0 || top + size <= 0 {
        return;
    }
    for y in top.max(0)..(top + size).min(8) {
        let row = tree[((y - top) * 16 / size) as usize];
        for x in left.max(0)..(left + size).min(8) {
            let u = ((x - left) * 16 / size) as usize;
            let pixel = row[if seed & 8 == 0 { u } else { 15 - u }];
            if pixel != b'.' {
                tile.indices[(y * 8 + x) as usize] = inks[(pixel - b'0') as usize];
            }
        }
    }
}

/// Snow settles on the same low plants that break up the evergreen stand.
/// The heads keep their color below a narrow cap of frost.
pub(super) fn winter_brush(tile: &mut BattleTransitionTile, x: i32, y: i32, glyph: u8) {
    const BERRIES: Tree = [
        b"................",
        b"....1...........",
        b"...1221.........",
        b"...2223....11...",
        b".....3....1221..",
        b".....3....2223..",
        b"....13......3...",
        b"..1..3.13..13...",
        b".213331..13..1..",
        b"...23.31.13113..",
        b"..1.331.33.22...",
        b"...11.333.33....",
        b"...1131333111...",
        b"....11133111....",
        b"......1111......",
        b"................",
    ];
    const FROND: Tree = [
        b"................",
        b"................",
        b"................",
        b"..........11....",
        b".....11..12.....",
        b".....12.12......",
        b"..11..312...11..",
        b"...13.132.1123..",
        b"....13133123....",
        b"...1133232311...",
        b"11.122333311211.",
        b".1123232322211..",
        b"....11123211....",
        b".....111111.....",
        b"................",
        b"................",
    ];
    const CAPS: Tree = [
        b"................",
        b"................",
        b"................",
        b"................",
        b"................",
        b"........1111....",
        b".......111112...",
        b"......11222233..",
        b"...11..333323...",
        b"...111...13.....",
        b"..11223.12..11..",
        b"..323..13.1112..",
        b"..11111222231...",
        b".....1111111....",
        b"................",
        b"................",
    ];
    let (sprig, accent) = match glyph {
        0x73 | 0x70 | 0x6f | 0x6e => (&BERRIES, [173, 67, 59]),
        0xec..=0xef => (&FROND, [85, 128, 133]),
        _ => (&CAPS, [160, 110, 94]),
    };
    tile.palette = [[236, 247, 254], [167, 195, 212], accent, [60, 80, 92]];
    tile.indices.fill(0);
    stamp(tile, [-(x & 1) * 8, -(y & 1) * 8], sprig, 16, 0, [0, 1, 2, 3]);
}

/// The forked sapling is lower than the round, headbuttable tree.
/// Keep the trunk and the gap between the shoots distinct in snow.
pub(super) fn sapling(tile: &mut BattleTransitionTile, x: i32, y: i32, snow: bool) {
    const SHOOTS: Tree = [
        b"......333.......",
        b".....31113......",
        b"....3111223.....",
        b"....3112223.33..",
        b"..33.32223.3113.",
        b".3113.333.31123.",
        b"311123.32.31223.",
        b"312223.32..323..",
        b".3223.322.33....",
        b"..333332233.....",
        b".....33223......",
        b"......323.......",
        b"......323.......",
        b"......313.......",
        b".....33223......",
        b"...22.333.22....",
    ];
    tile.palette = if snow {
        [[236, 247, 254], [180, 219, 225], [81, 143, 145], [45, 76, 92]]
    } else {
        [[181, 239, 132], [161, 212, 84], [66, 151, 80], [36, 85, 64]]
    };
    tile.indices.fill(0);
    stamp(tile, [-(x & 1) * 8, -(y & 1) * 8], &SHOOTS, 16, 0, [0, 1, 2, 3]);
}

pub(super) fn headbutt(tile: &mut BattleTransitionTile, x: i32, y: i32, snow: bool) {
    // A round, isolated crown and exposed trunk distinguish an interactive tree.
    tile.palette = [
        [236, 247, 254],
        [180, 220, 223],
        [77, 144, 140],
        [46, 74, 84],
    ];
    tile.indices.fill(0);
    stamp(
        tile,
        [-(x & 1) * 8, -(y & 1) * 8],
        season_tree(&OAK, snow),
        16,
        0,
        [0, 1, 2, 3],
    );
}

// Group trees around offset centres a few squares apart. The original
// sheet alternates colours by column, even through the middle of a crown.
fn cluster(x: i32, y: i32) -> bool {
    let seed = landscape::variation(x.div_euclid(8), y.div_euclid(7));
    let dx = x.rem_euclid(8) - 2 - (seed % 4) as i32;
    let dy = y.rem_euclid(7) - 2 - ((seed >> 4) % 3) as i32;
    dx * dx + dy * dy <= 5
}

// A winter woodland has exposed snow beneath its actual trunks, not a
// saturated canopy-colour checker. Dappled drift and root shadows use the
// same world-pixel lattice across all four glyphs of a crown. The darker
// twig accents and actual overlapping branches retain the dense forest read.
fn bare_woodland_floor(tile:&mut BattleTransitionTile,x:i32,y:i32,dense:bool) {
    let wave=[-2,-1,0,1,2,1,0,-1];
    for (i,ink) in tile.indices.iter_mut().enumerate(){
        let px=x*8+(i%8)as i32;let py=y*8+(i/8)as i32;
        let u=px.rem_euclid(16);let v=py.rem_euclid(16);
        let ripple=wave[(py.div_euclid(4)).rem_euclid(8)as usize];
        let drift=(px+py.div_euclid(3)+ripple).rem_euclid(19);
        let grain=landscape::variation(px,py)%37;
        let root=(2*u-15).abs()+2*(v-14).abs();
        *ink=if v>=11 && root<=11 {
            if root<=4 && v>=13 {2}else{1}
        }else if dense && (drift<4 || grain<2) {1}
        else if dense && v>=10 && grain==3 && (u==3||u==12) {2}
        else {0};
    }
}

fn junction(x: i32, y: i32, tree_at: &impl Fn(i32, i32) -> bool) -> bool {
    tree_at(x, y) && tree_at(x - 1, y) && tree_at(x, y - 1) && tree_at(x - 1, y - 1)
}

// A low layer of leaves behind the trunks. The middle twelve rows and
// columns stay solid across the four quadrants of a dense junction.
const BRUSH: Tree = [
    b"......22..2.....",
    b"...2221222222...",
    b"..221122222222..",
    b"..2122221221222.",
    b".22222221222232.",
    b"212122332222232.",
    b"2222232223232222",
    b".222322232221222",
    b".23222222222222.",
    b"222212222322222.",
    b"2322222232222222",
    b".222223322222232",
    b"..2223322222322.",
    b"..222222222223..",
    b"....322223222...",
    b".....2223.......",
];

fn leafy_floor(
    tile: &mut BattleTransitionTile,
    [x, y]: [i32; 2],
    ink: u8,
    tree_at: &impl Fn(i32, i32) -> bool,
) {
    tile.indices.fill(0);
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    // Stamp across glyph boundaries in a consistent order. The fringe
    // stays inside the four tree squares, even beside a narrow path.
    for cy in gy..=gy + 1 {
        for cx in gx..=gx + 1 {
            if junction(cx, cy, tree_at) {
                let seed = landscape::variation(cx, cy);
                let size = 22 + (seed % 2) as i32;
                let origin = [cx * 16 - x * 8 - size / 2, cy * 16 - y * 8 - size / 2];
                stamp(tile, origin, &BRUSH, size, seed, [1, ink - 1, ink, 3]);
            }
        }
    }
}

// An anchor may grow up and to the left only into other tree squares.
// This lets rows overlap while every tree on the perimeter stays whole.
pub(super) fn draw(
    tile: &mut BattleTransitionTile,
    snowy: bool,
    farm: bool,
    x: i32,
    y: i32,
    tree_at: impl Fn(i32, i32) -> bool,
) {
    tile.palette = if snowy {
        [
            [236, 247, 254],
            [164, 207, 221],
            [66, 123, 132],
            [39, 75, 94],
        ]
    } else {
        [[246, 197, 99], [173, 194, 90], [97, 146, 71], [46, 87, 59]]
    };
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    let (left, top) = ((x & 1) * 8, (y & 1) * 8);
    // Exposed corners open directly onto snow or straw. Keep the deep
    // shade under the smaller trees that fill a four-way junction.
    let (cx, cy) = (gx + (x & 1), gy + (y & 1));
    let interior = junction(cx, cy, &tree_at);
    if farm && !snowy && !interior {
        tile.palette[0] = super::prairie::STRAW;
    }
    if snowy {
        if farm { tile.palette[1]=[195,218,229];tile.palette[2]=[99,132,142]; }
        bare_woodland_floor(tile,x,y,interior);
    } else {
        leafy_floor(tile, [x, y], 2, &tree_at);
    }
    if snowy && !interior && !tree_at(gx, gy + 1) {
        for (i, ink) in tile.indices.iter_mut().enumerate() {
            let u = left + i as i32 % 8;
            let v = top + i as i32 / 8;
            if v >= 13 && (2 * u - 15).abs() <= 12 - (v - 14).abs() * 3 {
                *ink = 1;
            }
        }
    }
    if interior && landscape::variation(cx, cy) % 5 == 0 {
        let seed = landscape::variation(cx, cy);
        let size = 13 + (seed % 4) as i32;
        stamp(
            tile,
            [(cx - gx) * 16 - left - 8, (cy - gy) * 16 - top - 8],
            season_tree(if farm { &OAK } else { &FIR }, snowy),
            size,
            seed,
            [1, 2, 2, 3],
        );
    }
    for row in gy..=gy + 1 {
        for col in gx..=gx + 1 {
            if !tree_at(col, row) {
                continue;
            }
            let seed = landscape::variation(col, row);
            let north = tree_at(col, row - 1);
            let west = tree_at(col - 1, row);
            let east = tree_at(col + 1, row);
            let south = tree_at(col, row + 1);
            let corner = tree_at(col - 1, row - 1);
            let shift = if west && (!north || corner) {
                let stagger = if row & 1 == 0 || !east { 0 } else { 5 };
                stagger + (seed % 5) as i32
            } else {
                0
            };
            let rise = if north { ((seed >> 4) % 8) as i32 } else { 0 };
            let size = 16 + shift.min(rise);
            let dx = if east { shift } else { size - 16 };
            let dy = if south { rise } else { size - 16 };
            let origin = [(col - gx) * 16 - left - dx, (row - gy) * 16 - top - dy];
            let tree = season_tree(grove_species(farm, col, row), snowy);
            let inks = if snowy || !farm {
                [u8::from(cluster(col, row)), 1, 2, 3]
            } else {
                [0, u8::from(!cluster(col, row)), 2, 3]
            };
            stamp(tile, origin, tree, size, seed, inks);
        }
    }
}

/// Neutral ground pigment used only on the exposed edges of a southern
/// stand. The caller binds it to the actual local meadow clock colour.
pub(super) const SOUTH_FOREST_GROUND: [u8; 3] = [176, 220, 126];

/// Mixed forest drawn in whole movement-square crowns rather than repeating
/// a strip of the same two halves. Regional stands cluster species naturally:
/// driftless/river oak and birch, bluff cedar, northern pine/tamarack.
pub(super) fn southern_stand(
    tile: &mut BattleTransitionTile,
    snow: bool,
    x: i32,
    y: i32,
    style: u8,
    tree_at: impl Fn(i32, i32) -> bool,
    native: impl Fn(i32,i32)->Option<crystal_core::northstar::tree_seasons::WindbreakTree>,
) {
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    let (u, v) = (x.rem_euclid(2) * 8, y.rem_euclid(2) * 8);
    let (cx, cy) = (gx + x.rem_euclid(2), gy + y.rem_euclid(2));
    let interior = junction(cx, cy, &tree_at);
    tile.palette = if snow {
        [
            [236, 247, 254],
            [181, 219, 234],
            [80, 140, 148],
            [40, 78, 96],
        ]
    } else {
        [
            SOUTH_FOREST_GROUND,
            [143, 195, 103],
            [61, 137, 84],
            [27, 76, 62],
        ]
    };
    if snow {
        bare_woodland_floor(tile, x, y, interior);
    } else {
        leafy_floor(tile, [x, y], 2, &tree_at);
    }
    // Ground visible beneath a crown's outer edge carries a soft root shadow,
    // not a rectangular wall of its own. Interior understory stays dense.
    if !interior && !tree_at(gx, gy + 1) {
        for (i, p) in tile.indices.iter_mut().enumerate() {
            let a = u + (i % 8) as i32;
            let b = v + (i / 8) as i32;
            if b >= 13 && (2 * a - 15).abs() <= 10 - (b - 14).abs() * 2 {
                *p = if snow { 1 } else { 2 };
            }
        }
    }
    // A second rank of saplings fills true four-way intersections.
    if interior && landscape::variation(cx, cy) % 5 == 0 {
        let seed = landscape::variation(cx, cy);
        let original=if style==0 {&OAK}else{&SPRUCE};
        let small=season_tree(native(cx,cy).map(regional::native_tree).unwrap_or(original),snow);
        stamp(
            tile,
            [(cx - gx) * 16 - u - 8, (cy - gy) * 16 - v - 8],
            small,
            13 + (seed % 4) as i32,
            seed,
            [1, 1, 2, 3],
        );
    }
    for row in gy..=gy + 1 {
        for col in gx..=gx + 1 {
            if !tree_at(col, row) {
                continue;
            }
            let local = landscape::variation(col, row);
            let stand = landscape::variation(col.div_euclid(5), row.div_euclid(6));
            let north = tree_at(col, row - 1);
            let west = tree_at(col - 1, row);
            let east = tree_at(col + 1, row);
            let south = tree_at(col, row + 1);
            let corner = tree_at(col - 1, row - 1);
            let shift = if west && (!north || corner) {
                (local % 5) as i32 + if row % 2 != 0 && east { 3 } else { 0 }
            } else {
                0
            };
            let rise = if north { (local / 5 % 7) as i32 } else { 0 };
            let size = 16 + shift.min(rise);
            let dx = if east { shift } else { size - 16 };
            let dy = if south { rise } else { size - 16 };
            let origin = [(col - gx) * 16 - u - dx, (row - gy) * 16 - v - dy];
            // Species is chosen by the stand as well as each anchor, so
            // pockets of rounded broadleaf or spruce emerge naturally.
            let broad = match style {
                0 => stand % 8 < 3,
                1 => stand % 5 == 1,
                _ => stand % 7 == 1,
            };
            let deciduous = broad && local % 5 != 0;
            let tree = if deciduous {
                if local % 4 == 0 {
                    &BIRCH
                } else if local % 2 == 0 {
                    &OAK
                } else {
                    &MAPLE
                }
            } else if local % 3 == 0 {
                &WHITE_PINE
            } else if local % 3 == 1 {
                &SPRUCE
            } else {
                &FIR
            };
            let tree=native(col,row).map(regional::native_tree).unwrap_or(tree);
            let deciduous=tree==&OAK || tree==&MAPLE || tree==&BIRCH;
            let inks = if snow {
                [0, 1, 2, 3]
            } else if deciduous {
                [1, 1, 2, 3]
            } else {
                // Keep the brightest needles on the exposed crown, not the
                // bare floor. A darker evergreen stand contrasts with oaks.
                [1, if stand % 3 == 0 { 2 } else { 1 }, 2, 3]
            };
            stamp(tile, origin, season_tree(tree, snow), size, local, inks);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_isolated_tree_has_one_complete_crown_and_trunk() {
        for snowy in [false, true] {
            for col in 0..8 {
                let mut square = [[0; 16]; 16];
                for y in 0..2 {
                    for x in 0..2 {
                        let mut tile = BattleTransitionTile {
                            indices: [0; 64],
                            palette: [[0; 3]; 4],
                            priority_from_row: None,
                        };
                        draw(&mut tile, snowy, true, col * 2 + x, y, |u, v| (u, v) == (col, 0));
                        for (i, ink) in tile.indices.iter().enumerate() {
                            square[y as usize * 8 + i / 8][x as usize * 8 + i % 8] = *ink;
                        }
                    }
                }
                assert_eq!(square[0][0], 0);
                assert_eq!(square[0][15], 0);
                assert!(square[..2].iter().any(|row| row[5..11].contains(&3)));
                assert_eq!(square[15][7..=8], [3, 3]);
                assert_eq!(square[15][0], 0);
                assert_eq!(square[15][15], 0);
            }
        }
    }

    #[test]
    fn orchard_and_boreal_taxonomy_survive_snow() {
        for y in 0..44 { for x in 0..60 {
            let farm = grove_species(true, x, y);
            assert_eq!(farm, if landscape::variation(x,y)&2==0 {&OAK} else {&MAPLE});
            assert_eq!(season_tree(farm, false), farm);
            let winter = season_tree(farm, true);
            assert!(winter == &BARE_OAK || winter == &BARE_MAPLE);
            let forest = grove_species(false, x, y);
            if forest == &BIRCH { assert_eq!(season_tree(forest, true), &BARE_BIRCH); }
            else { assert_eq!(season_tree(forest, true), forest); }
        }}
    }
    #[test]
    fn dense_winter_orchard_exposes_textured_snow_not_solid_teal_squares() {
        let mut inks=[0usize;4];
        for y in 4..28{for x in 4..28{
            let mut tile=BattleTransitionTile{indices:[0;64],palette:[[0;3];4],priority_from_row:None};
            bare_woodland_floor(&mut tile,x,y,true);
            assert!(tile.indices.iter().filter(|&&v|v<2).count()>=51);
            draw(&mut tile,true,true,x,y,|_,_|true);
            for v in tile.indices{inks[v as usize]+=1;}
        }}
        assert!(inks[0]+inks[1]>(24*24*64)/2,"actual exposed snow beneath bare branches {inks:?}");
        assert!(inks[3]>(24*24*64)/8,"actual dense dark branch forms remain {inks:?}");
    }
    #[test]
    fn winter_mixed_stands_keep_snow_between_existing_trunks() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::{Maple,Spruce};
        for style in [0,1,2] {
            let mut bright=0;let mut dark=0;
            for y in 22..36 {for x in 28..44 {
                let mut tile=BattleTransitionTile{indices:[0;64],palette:[[0;3];4],priority_from_row:None};
                // Native River/Valley movement anchor parity; compare the
                // same broadleaf/conifer positions on the shared chart.
                southern_stand(&mut tile,true,x,y,style,|_,_|true,
                    |u,v|Some(if (u+v).rem_euclid(3)!=0 {Maple}else{Spruce}));
                bright+=tile.indices.iter().filter(|&&p|p<=1).count();
                dark+=tile.indices.iter().filter(|&&p|p==3).count();
            }}
            assert!(bright>14*16*64/3,"snow vanishes behind a false solid block");
            assert!(dark>14*16*64/10,"real forest silhouette disappeared");
        }
    }
    #[test]
    fn accent_colours_form_groups_in_both_directions() {
        for y in 0..32 {
            for x in 0..64 {
                if cluster(x, y) {
                    assert!(cluster(x - 1, y) || cluster(x + 1, y));
                    assert!(cluster(x, y - 1) || cluster(x, y + 1));
                }
            }
        }
    }
}
