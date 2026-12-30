//! Packed snow on the real pedestrian surface. Retain the material's native
//! open seams, kerbs, planks and inlays rather than painting a white rectangle.
use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

#[derive(Clone, Copy)]
pub(super) enum Material {
    Stone,
    Timber,
    Lawn,
    Tree,
}

// The Fen has a source-authored, twelve-piece bank contour rather than
// a repeating all-rock block. Its original shoreline recipe is the
// authority; numeric Johto glyphs elsewhere may be roofs, cliff steps or
// nonseasonal props. Keep every original shape and permission intact.
const FEN_SHORE: &str =
    include_str!("../../../../../planning/minnesota/revisions/fen-waterline-v01/fen-shore.txt");
const FEN_GRANITE: Palette = [
    [232, 246, 252], // accumulated powder along the exposed upper face
    [194, 204, 210],
    [120, 140, 158],
    [64, 83, 109],
];
fn fen_shore_glyph(x: i32, y: i32) -> Option<u8> {
    let row = FEN_SHORE.lines().nth(usize::try_from(y).ok()?)?;
    let mark = *row.as_bytes().get(usize::try_from(x).ok()?)?;
    Some(match mark {
        b'n' => 0x4c,
        b'e' => 0x3b,
        b's' => 0x2c,
        b'w' => 0x3d,
        b'7' => 0x5c,
        b'9' => 0x5d,
        b'1' => 0x74,
        b'3' => 0x75,
        b'A' => 0x4d,
        b'B' => 0x4b,
        b'C' => 0x76,
        b'D' => 0x77,
        _ => return None, // water, tall grass, trees, roofs and dry paths
    })
}

// In the actual Fen's upper pond, the remaining corner rock is part of
// an authored Headbutt tree metatile. Its visible 8px mineral contour is
// independent of the tree's native collision. Keep every other tree pixel.
const FEN_TREE_BANK_RECIPE:[u8;16]=[117,224,30,31,5,226,62,63,30,31,30,31,62,63,62,63];
const FEN_TREE_BANK_MASK:[u8;64]=*b"3101122330000033130003332133323212232331013233200133321033321000";
fn fen_headbutt_bank([u,v]:[i32;2],block:u16,glyph:u8,recipe:&[u8],roles:&[String],palette:u8,tile:&BattleTransitionTile,light:Light)->bool {
    const DAY:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];
    const NIGHT:Palette=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|v|(v<<3)|(v>>2)));
    let expected=match light{Light::Day=>DAY,Light::Morning=>morning,Light::Night=>NIGHT};
    [u,v]==[24,24]&&block==0xc2&&glyph==0x75&&recipe==FEN_TREE_BANK_RECIPE&&palette==5
        &&roles.iter().map(String::as_str).eq(["HEADBUTT_TREE";4])&&tile.priority_from_row.is_none()
        &&tile.indices==FEN_TREE_BANK_MASK.map(|v|v-b'0')&&tile.palette==expected
}

#[cfg(test)]
#[test]
fn fen_original_headbutt_foreground_bank_is_one_exact_stone_glyph() {
    let roles=["HEADBUTT_TREE";4].map(str::to_owned);let indices=FEN_TREE_BANK_MASK.map(|v|v-b'0');
    for (light,palette) in [(Light::Day,[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]),(Light::Night,[[123,115,198],[99,74,123],[66,33,41],[0,0,0]])] {
        let tile=BattleTransitionTile{indices,palette,priority_from_row:None};
        assert!(fen_headbutt_bank([24,24],0xc2,0x75,&FEN_TREE_BANK_RECIPE,&roles,5,&tile,light));
        assert!(!fen_headbutt_bank([25,24],0xc2,0x75,&FEN_TREE_BANK_RECIPE,&roles,5,&tile,light));
        assert!(!fen_headbutt_bank([24,24],0xc2,0x75,&FEN_TREE_BANK_RECIPE,&["WATER";4].map(str::to_owned),5,&tile,light));
        let mut recipe=FEN_TREE_BANK_RECIPE;recipe[1]=5;
        assert!(!fen_headbutt_bank([24,24],0xc2,0x75,&recipe,&roles,5,&tile,light));
    }
}

// Seven mixed 2603 valley shore recipes. BUOY marks a solid bank in
// this exact route, not an ice field or navigation marker. Glyph 0x14
// remains the original animated river surface even inside these blocks.
fn route3_bank_recipe(block: u16) -> Option<[u8; 16]> {
    Some(match block {
        0x89 => [
            0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14,
            0x14, 0x14,
        ],
        0x8a => [
            0x14, 0x14, 0x14, 0x3b, 0x14, 0x14, 0x14, 0x3b, 0x14, 0x14, 0x14, 0x3b, 0x14, 0x14,
            0x14, 0x3b,
        ],
        0x8b => [
            0x4c, 0x4c, 0x4c, 0x4c, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14,
            0x14, 0x14,
        ],
        0x8c => [
            0x5c, 0x4c, 0x4c, 0x4c, 0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14,
            0x14, 0x14,
        ],
        0x8d => [
            0x4c, 0x4c, 0x4c, 0x5d, 0x14, 0x14, 0x14, 0x3b, 0x14, 0x14, 0x14, 0x3b, 0x14, 0x14,
            0x14, 0x3b,
        ],
        0x8e => [
            0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x4c, 0x4c,
            0x4c, 0x4c,
        ],
        0x8f => [
            0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14, 0x14, 0x14, 0x3d, 0x14, 0x14, 0x14, 0x4c, 0x4c,
            0x4c, 0x4c,
        ],
        _ => return None,
    })
}

fn route3_bank_palette(glyph: u8, u: i32, v: i32) -> Palette {
    // Broad runs share the same frost depth; the lower wet rock sides
    // remain exposed slate while the bank's top receives soft snow caps.
    let drift = (u.div_euclid(7) * 3 + v.div_euclid(8) * 5).rem_euclid(4);
    if matches!(glyph, 0x4c | 0x5c | 0x5d) && drift != 2 {
        [
            [233, 245, 249],
            [184, 205, 215],
            [125, 148, 164],
            [64, 84, 102],
        ]
    } else if matches!(glyph, 0x3b | 0x3d) {
        [
            [215, 229, 235],
            [168, 190, 202],
            [113, 137, 153],
            [59, 80, 99],
        ]
    } else {
        [
            [223, 237, 244],
            [178, 196, 207],
            [122, 145, 160],
            [64, 84, 102],
        ]
    }
}

// Map-space glyph receipt of the actual 2603 native strandline atlas,
// after its authored `strandlines.json` relief has been materialized. Only
// upper/lower rock edges and the original fossil relief are selected; the
// already snowy 0x3c gravel faces, swale, grass and cavern are not repainted.
const FORMER_SHORE: &str = include_str!(
    "../../../../../planning/minnesota/discoveries/former-shores-v01/winter-strandlines.txt"
);
fn former_shore_glyph(u: i32, v: i32) -> Option<u8> {
    let row = FORMER_SHORE.lines().nth(usize::try_from(v).ok()?)?;
    Some(match *row.as_bytes().get(usize::try_from(u).ok()?)? {
        b'[' => 0x2b,
        b':' => 0x2c,
        b']' => 0x2d,
        b'>' => 0x3d,
        b'(' => 0x4b,
        b'=' => 0x4c,
        b')' => 0x4d,
        g @ b'a'..=b'm' => 0xc0 + (g - b'a'),
        _ => return None,
    })
}
fn former_shore_palette(glyph: u8) -> Palette {
    match glyph {
        // The shell relief remains cream/ivory against a weathered slate
        // seam: its original shape and high contrast still lead the survey.
        0xc1..=0xc4 | 0xc9..=0xcc => [
            [250, 238, 210],
            [187, 192, 190],
            [135, 149, 155],
            [73, 91, 107],
        ],
        0x2b..=0x2d => [
            [233, 246, 250],
            [205, 222, 230],
            [137, 157, 170],
            [82, 104, 125],
        ],
        _ => [
            [217, 231, 236],
            [173, 188, 198],
            [119, 142, 159],
            [73, 91, 108],
        ],
    }
}

// Native round boundary post, shared by the exact Kanto pair 0e/55
// (and the authored headwaters aliases 20/30). Index zero is its open
// background AND the small bevel on top; leaving it amber in snow gives
// every post a yellow rectangle. Preserve all actual wood and outline ink.
const POST_TOP: [u8; 64] = post_indices([
    "00000000", "00000000", "00033000", "00300300", "03000030", "03300330", "03133230", "03112230",
]);
const POST_BOTTOM: [u8; 64] = post_indices([
    "03112230", "03112230", "03112230", "03112230", "03112230", "02312320", "00233200", "00022000",
]);
const fn post_indices(rows: [&str; 8]) -> [u8; 64] {
    let mut pixels = [0; 64];
    let mut y = 0;
    while y < 8 {
        let bytes = rows[y].as_bytes();
        let mut x = 0;
        while x < 8 {
            pixels[y * 8 + x] = bytes[x] - b'0';
            x += 1;
        }
        y += 1;
    }
    pixels
}
fn post_pair(bank: &str) -> Option<[u8; 2]> {
    Some(match bank {
        "mn_prairie_kanto" | "kanto_glacier_rail" => [0x0e, 0x55],
        "mn_headwaters"
        | "mn_outdoor_headwaters_stairs"
        | "mn_itasca_thaw"
        | "mn_winter_tamarack"
        | "mn_tamarack_thaw"
        | "mn_winter_iron_range"
        | "mn_prairie_headwaters" => [0x20, 0x30],
        _ => return None,
    })
}
fn post_backing(
    bank: &str,
    glyph: u8,
    art: &[u8],
    column: usize,
    row: usize,
    role: Option<&str>,
    indices: &[u8; 64],
    palette: Palette,
    light: Light,
) -> Option<[u8; 3]> {
    let [top, bottom] = post_pair(bank)?;
    // An actual wooden WALL post is a top/bottom pair in the same walk
    // cell. Do not tint old bridge rail aliases or custom northern art.
    // A stock prairie 1b boundary has an intentionally passable FLOOR
    // variant in its native collision bank. Its decorative post still
    // collects snow; do not infer physical collision from its silhouette.
    let prairie_floor = bank == "mn_prairie_kanto"
        && role == Some("FLOOR")
        && art == [14,14,35,35,85,85,35,35,14,14,35,35,85,85,35,35];
    if (role != Some("WALL") && !prairie_floor) || column >= 4 || row >= 4 || art.len() != 16 {
        return None;
    }
    let upper = row / 2 * 2 * 4 + column;
    if (art[upper], art[upper + 4]) != (top, bottom) || art[row * 4 + column] != glyph {
        return None;
    }
    let expected = if row % 2 == 0 {
        &POST_TOP
    } else {
        &POST_BOTTOM
    };
    if indices != expected {
        return None;
    }
    let day: Palette = [
        [255, 222, 148],
        [222, 165, 82],
        [173, 107, 66],
        [82, 57, 57],
    ];
    let night = [[123, 115, 198], [99, 74, 123], [66, 33, 41], [0, 0, 0]];
    let morning = day.map(|[r, g, b]| {
        [
            (r >> 3).saturating_add(1).min(31),
            (g >> 3) - 1,
            (b >> 3) - 1,
        ]
        .map(|v| (v << 3) | (v >> 2))
    });
    if palette != day && palette != night && palette != morning {
        return None;
    }
    // Existing native day/night winter ground pigments, not a white halo.
    // Prairie and the lower Mississippi valley use packed meadow snow;
    // the northern native winter meadow uses the lighter powder ramp.
    let snow = if matches!(
        bank,
        "mn_prairie_kanto" | "mn_headwaters" | "mn_outdoor_headwaters_stairs"
    ) {
        [221, 235, 245]
    } else {
        [236, 247, 254]
    };
    Some(light.illuminate([snow; 4])[0])
}

// Keep native wood and outline inks. Powder overlaps the crown's
// bevel, slightly hangs down its shoulders, and collects around the foot.
// These pixels are confined to the already-authenticated original silhouette.
fn post_powder(tile: &mut BattleTransitionTile, upper: bool, snow: [u8; 3]) {
    tile.palette[0] = snow;
    if upper {
        for (x,y) in [(2,5),(5,5),(2,6),(5,6),(3,7)] {
            tile.indices[y*8+x] = 0;
        }
    } else {
        for (x,y) in [(1,5),(3,6),(4,6),(6,5)] {
            tile.indices[y*8+x] = 0;
        }
    }
}

// East Route 2 uses a genuine two-block-course dry rubble boundary rather
// than the round stock picket. Authenticate the full meadow/rubble recipes
// and original 2bpp stone before lifting its pale exposed faces into snow.
const PRAIRIE_RUBBLE: [u8; 64] = post_indices([
    "33110103","33111011","03310130","30303311","03010310","31101101","31010030","31101003",
]);
fn prairie_rubble_snow(art: &[u8], glyph: u8, column: usize, row: usize,
                      role: Option<&str>, tile: &mut BattleTransitionTile, light: Light) -> bool {
    const FIELD: [u8;16] = [39,39,17,17,39,39,17,17,39,39,17,17,39,39,17,17];
    const ROCK: [u8;16] = [39,44,44,44,39,44,44,44,39,44,44,44,39,44,44,44];
    if glyph != 0x27 || column >= 4 || row >= 4
        || (art != FIELD && art != ROCK)
        || art[row*4+column] != glyph
        || !matches!(role, Some("WALL" | "FLOOR"))
        || tile.indices != PRAIRIE_RUBBLE || tile.priority_from_row.is_some() {
        return false;
    }
    tile.palette = light.illuminate([[235,247,251],[204,221,230],[135,155,171],[81,98,115]]);
    true
}

// The horizontal stock picket fence is a different original shape from
// the round boundary post. The clear-season backdrop is baked into its
// otherwise opaque native tile; snow must reach that space, including the
// little cap on each picket. Keep all three structural rail/wood inks.
const PICKET_TOP: [u8;64] = post_indices([
    "00333000","03000300","03000300","03222300","33222333","00011100","22222222","33333333",
]);
const PICKET_BOTTOM: [u8;64] = post_indices([
    "03112300","03112300","03112300","03112300","02313200","00222220","22222222","00002222",
]);
const PICKET_VERTICAL: [u8;64] = post_indices([
    "03000320","03000302","03222320","03122302","03022320","03032322","03232322","03233322",
]);
// The native side rails and four bent ends are six original Johto recipes.
// In both lower turns the last top picket sits over a vertical rail, not
// the ordinary 59 bottom half. Authenticate each full recipe to avoid
// treating another same-ID wall, sign or reused prop as a fence corner.
const PICKET_TURNS: [[u8;16];6] = [
    [90,90,90,90,74,89,89,89,74,6,6,6,74,6,6,6],
    [90,90,90,90,89,89,89,74,6,6,6,74,6,6,6,74],
    [74,6,6,6,74,6,6,6,74,6,6,6,74,6,6,6],
    [6,6,6,74,6,6,6,74,6,6,6,74,6,6,6,74],
    [74,6,6,6,74,6,6,6,90,90,90,90,89,89,89,89],
    [6,6,6,74,6,6,6,74,90,90,90,90,89,89,89,89],
];
const PICKET_RECIPE: [u8;16] = [0x5a,0x5a,0x5a,0x5a,0x59,0x59,0x59,0x59,6,6,6,6,6,6,6,6];
fn picket_backing(glyph:u8,art:&[u8],column:usize,row:usize,role:Option<&str>,indices:&[u8;64],palette:Palette,light:Light)->Option<[u8;3]> {
    if role!=Some("WALL") || column>=4 || row>=4 || art.len()!=16 {return None;}
    let upper=row/2*8+column;
    if art[row*4+column]!=glyph {return None;}
    let turn=PICKET_TURNS.iter().any(|r|r==art);
    let expected=if glyph==0x4a && turn {&PICKET_VERTICAL}
        else if glyph==0x5a && row%2==0 && ((art[upper],art[upper+4])==(0x5a,0x59) || turn && art[upper+4]==0x4a) {&PICKET_TOP}
        else if glyph==0x59 && row%2==1 && (art[upper],art[upper+4])==(0x5a,0x59) {&PICKET_BOTTOM}
        else{return None;};
    if indices!=expected {return None;}
    let warm:Palette=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];
    let warm_night:Palette=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
    let green:Palette=[[222,255,222],[173,173,173],[107,107,107],[57,57,57]];
    let green_night:Palette=[[123,115,198],[90,90,156],[57,57,99],[0,0,0]];
    let morning=|p:Palette|p.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|v|(v<<3)|(v>>2)));
    // Already snow-colored iron fences and custom city/market art are
    // deliberately not overwritten even if they borrow these numeric IDs.
    if ![warm,warm_night,green,green_night,morning(warm),morning(green)].contains(&palette) {return None;}
    let snow=if glyph==0x5a {[232,245,250]}else{[216,231,241]};
    Some(light.illuminate([snow;4])[0])
}

// The Route18 public lake pier is already winter-coated along its edge
// (9f/c3), but its true interior board pair (9d/9e) retained bright summer
// gold. Its dedicated bank has exact all-FLOOR and half-water dock recipes,
// distinct from the north/south BRIDGE_NS_DECK variants in the same bank.
const R18_DOCK: [u8;16] = [159,159,159,159,157,158,157,158,195,195,195,195,159,159,159,159];
const R18_DOCK_EDGE: [u8;16] = [20,20,20,20,20,20,20,20,159,159,159,159,157,158,157,158];
const R18_BOARD_A: [u8;64] = post_indices([
    "21111113","31211213","21111113","21121113","21111113","21111123","21111213","21111113",
]);
const R18_BOARD_B: [u8;64] = post_indices([
    "21111113","21121113","21111113","21221113","21111113","21111213","21111113","31111213",
]);
fn r18_board_snow(tile:&mut BattleTransitionTile,glyph:u8,light:Light,[u,v]:[i32;2])->bool {
    let old=match glyph {0x9d=>R18_BOARD_A,0x9e=>R18_BOARD_B,_=>return false};
    if tile.indices!=old || tile.priority_from_row.is_some(){return false;}
    let day:[[u8;3];3]=[[222,165,82],[173,107,66],[82,57,57]];
    let night=[[99,74,123],[66,33,41],[0,0,0]];
    let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if ![day,night,morning].iter().any(|p|tile.palette[1..]==p[..]){return false;}
    // Use the exact already-weathered native edge's timber colors; snow
    // gains one ink without adding a new 2bpp material or losing the wood
    // grain/vertical join. Broad asymmetric powder/scuff lobes continue
    // through plank glyph boundaries, never a repeated row of white keys.
    tile.palette[0]=light.illuminate([[224,238,246];4])[0];
    tile.palette[1..].copy_from_slice(match light {
        Light::Night=>&[[98,95,168],[73,67,117],[29,36,75]],
        Light::Day=>&[[211,198,172],[164,148,140],[88,89,103]],
        Light::Morning=>&[[217,198,167],[169,149,137],[91,87,99]],
    });
    for i in 0..64 {let x=u*8+i as i32%8;let y=v*8+i as i32/8;
        let drift=super::snow_meadow::field(x,y,47,17,0x55c126ca);
        let dust=super::snow_meadow::hash(x,y,0x72bd8bf1);
        // Original dark joint and grain are untouched; deposit snow only
        // on the board face. A little scuffing exposes the same timber as
        // the original winter rails.
        if old[i]==1 && (drift>122 || drift>85 && dust<100) && dust>5 {tile.indices[i]=0;}
    }
    true
}

// The runtime north-city district installs these three exact 0x88 open
// FLOOR panels immediately south of Leech's hatchery. The old shared drift
// leaves all four boards on the eastern panel bare. Supplement only the
// original timber face after successful native painting, preserving every
// dark join, existing snow pixel and the independent lakeside fishing pier.
fn leech_hatchery_powder(tile:&mut BattleTransitionTile,glyph:u8,[u,v]:[i32;2]) {
    if !(36..48).contains(&u)||v!=29{return;}
    let old=match glyph{0x9d=>R18_BOARD_A,0x9e=>R18_BOARD_B,_=>return};
    let face=old.iter().filter(|&&i|i==1).count();
    let caps=old.iter().zip(tile.indices.iter()).filter(|&(&old,&new)|old==1&&new==0).count();
    let minimum=(face*2).div_ceil(5);
    if caps>=minimum{return;}
    let mut available=(0..64).filter(|&i|old[i]==1&&tile.indices[i]==1).collect::<Vec<_>>();
    available.sort_by_key(|&i|{
        let x=u*8+i as i32%8;let y=v*8+i as i32/8;
        let drift=super::snow_meadow::field(x,y,27,17,0x9156ca7e);
        let grain=super::snow_meadow::hash(x,y,0xa159c873);
        std::cmp::Reverse((drift*3+grain,i))
    });
    for i in available.into_iter().take(minimum-caps){tile.indices[i]=0;}
}

const STREET: Palette = [
    [214, 229, 240],
    [185, 207, 224],
    [148, 177, 202],
    [93, 123, 151],
];
const DECK: Palette = [
    [239, 245, 248],
    [205, 218, 226],
    [158, 172, 184],
    [92, 108, 130],
];
const LAWN: Palette = [
    [239, 249, 255],
    [224, 239, 248],
    [184, 215, 234],
    [82, 122, 148],
];
const TREE: Palette = [
    [230, 245, 250],
    [188, 223, 235],
    [78, 137, 145],
    [35, 72, 94],
];

/// Palette transformation after any native or source-space pavement artist.
/// Night uses the same local illumination as the surrounding landscape.
pub(super) fn coat(tile: &mut BattleTransitionTile, light: Light, material: Material) {
    let (target, weight) = match material {
        Material::Stone => (STREET, 13),
        Material::Timber => (DECK, 10),
        Material::Lawn => (LAWN, 16),
        Material::Tree => (TREE, 16),
    };
    let target = light.illuminate(target);
    for (color, snow) in tile.palette.iter_mut().zip(target) {
        for (channel, ice) in color.iter_mut().zip(snow) {
            *channel =
                ((u16::from(*channel) * (16 - weight) + u16::from(ice) * weight + 8) / 16) as u8;
        }
    }
}

/// Only authentic open municipal lanes may collect plowed curb snow.
/// Door landings, water edges, occupied/event squares and decorated plazas
/// keep their own existing source artist. The walk permission never changes.
pub(super) fn plow_edges(field:&Field<'_>,x:i32,y:i32)->[bool;4] {
    if field.cell(x,y)!=Some("FLOOR") || field.reserved(x,y) {return [false;4];}
    let neighbors=[(x-1,y),(x+1,y),(x,y-1),(x,y+1)];
    if neighbors.iter().any(|&(a,b)|field.cell(a,b)==Some("DOOR")) {return [false;4];}
    neighbors.map(|(a,b)|matches!(field.cell(a,b),Some("WALL"|"UP_WALL"|"DOWN_WALL")))
}
fn plow_ink(u:i32,v:i32,edges:[bool;4])->Option<u8> {
    let x=u.rem_euclid(16);let y=v.rem_euclid(16);
    let mut snow=false;let mut slush=false;
    for (i,(on,distance,along)) in [(edges[0],x,v),(edges[1],15-x,v),(edges[2],y,u),(edges[3],15-y,u)].into_iter().enumerate() {
        if !on {continue;}
        // Long uneven wind-packed runs, not alternating per-square patches.
        // The phase is based on actual map pixels so it crosses 8px subtiles.
        let a=(along+i as i32*23).rem_euclid(83);
        let b=(along+i as i32*31).rem_euclid(47);
        let taper=(a.min(83-a)/13 + b.min(47-b)/19).min(4);
        let width=1+taper;
        if distance<width {snow=true;}
        else if distance==width && (along*7+i as i32*5).rem_euclid(17)<8 {slush=true;}
    }
    if snow {Some(0)} else if slush {Some(1)} else {None}
}
/// Paint powder at the curb, and retain the original exposed wet masonry
/// of the traveled lane. Minnesota city cores differ in their slush tint.
pub(super) fn plowed_pavement(tile:&mut BattleTransitionTile,light:Light,[u,v]:[i32;2],edges:[bool;4],old_city:bool) {
    if !edges.iter().any(|&e|e) || tile.priority_from_row.is_some() {return;}
    let mut touched=false;
    for (i,index) in tile.indices.iter_mut().enumerate() {
        if let Some(ink)=plow_ink(u*8+i as i32%8,v*8+i as i32/8,edges) {
            *index=ink;touched=true;
        }
    }
    // Only the light bevel ink is replaced on a touched edge tile. Joints,
    // exposed limestone and flagstone retain their previous clock pigments.
    if touched {
        let powder=if old_city {[226,237,243]}else{[236,247,252]};
        tile.palette[0]=light.illuminate([powder;4])[0];
    }
}

// Eight actual open-air BWCA benches, block $83. The only occupied SE
// quadrant has two native backrest and two seat/leg glyphs; the other
// twelve meadow tiles retain their existing snow underlay and navigation.
const BOUNDARY_BENCH:[u8;16]=[6,6,6,6,6,6,6,6,6,6,0x35,0x5b,6,6,0x9d,0x9e];
fn boundary_bench_powder(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let raw:&[u8;16]=match glyph {
        0x35=>&[0x00,0x00,0x3c,0x3c,0x7f,0x7f,0x80,0xff,0x80,0x80,0x80,0x92,0x80,0x9a,0x80,0x80],
        0x5b=>&[0x00,0x00,0x3c,0x3c,0xfe,0xfe,0x01,0xff,0x01,0x01,0x01,0xd9,0x01,0xd1,0x01,0x01],
        0x9d=>&[0x80,0x9a,0x80,0x9a,0x80,0x80,0x7f,0x7f,0x3c,0x24,0x24,0xe7,0x18,0xff,0x00,0x00],
        0x9e=>&[0x01,0x29,0x01,0xa9,0x01,0x01,0xfe,0xfe,0x3c,0x24,0x24,0xe7,0x18,0xff,0x00,0x00],
        _=>return false,
    };
    let native=std::array::from_fn::<_,64,_>(|i|{let bit=7-i%8;let row=i/8*2;((raw[row]>>bit)&1)|(((raw[row+1]>>bit)&1)<<1)});
    if tile.indices!=native || tile.priority_from_row.is_some(){return false;}
    // Snow on the exposed upper back rail and seat, not the upright planks,
    // braces, legs or surrounding snowy ground. The original top/back glyphs
    // never use ink1; the lower glyphs use it only in their seat highlight.
    let top=matches!(glyph,0x35|0x5b);
    let left=matches!(glyph,0x35|0x9d);
    tile.palette[1]=light.illuminate([[0;3],[236,246,250],[0;3],[0;3]])[1];
    for y in 0..8 { for x in 0..8 {
        let i=y*8+x;let ax=x+if left{0}else{8};
        let cap=if top { (y==1 && matches!(ax,3..=4|11..=12)) || (y==2 && (3..=12).contains(&ax)) || (y==3 && (2..=13).contains(&ax)) }
            else { y==3 && (2..=13).contains(&ax) };
        // Ink0 is shared by the upright wood and the baked ground.
        // The exact furthest rows are open around the silhouette; its
        // interior backrest/wood grain remains original warm ink0.
        let bare_ground= native[i]==0 && if top {y<=2} else {y>=4};
        if (cap && native[i]>=2) || bare_ground {tile.indices[i]=1;}
    }}
    true
}

#[cfg(test)]
#[test]
fn native_boundary_bench_powder_preserves_ground_legs_and_day_night_source(){
    let masks=[
        (0x35,["00000000","00333300","03333333","32222222","30000000","30020020","30022020","30000000"]),
        (0x5b,["00000000","00333300","33333330","22222223","00000003","22022003","22020003","00000003"]),
        (0x9d,["30022020","30022020","30000000","03333333","00311300","22300322","22233222","00000000"]),
        (0x9e,["00202003","20202003","00000003","33333330","00311300","22300322","22233222","00000000"]),
    ];
    for (glyph,rows) in masks {
        let original=std::array::from_fn::<_,64,_>(|i|rows[i/8].as_bytes()[i%8]-b'0');
        for light in [Light::Day,Light::Night] {
            let palette=light.illuminate([[220,237,242],[230,183,101],[196,128,51],[81,55,48]]);
            let mut tile=BattleTransitionTile{indices:original,palette,priority_from_row:None};
            assert!(boundary_bench_powder(&mut tile,glyph,light));
            assert!(tile.indices.iter().zip(original).filter(|(a,b)|**a!=*b).count()>=4);
            for i in 0..64 {
                let row=i/8;
                let top=matches!(glyph,0x35|0x5b);
                if top && row>=4 || !top && row<3 || !top && row>=4&&original[i]>=2 {assert_eq!(tile.indices[i],original[i]);}
                if original[i]==0 && (top&&row<=2 || !top&&row>=4) {assert_eq!(tile.indices[i],1);}
            }
            for i in [0,2,3] {assert_eq!(tile.palette[i],palette[i]);}
            assert_eq!(tile.palette[1],light.illuminate([[0;3],[236,246,250],[0;3],[0;3]])[1]);
            let mut damaged=BattleTransitionTile{indices:original,palette,priority_from_row:None};damaged.indices[0]=1;
            assert!(!boundary_bench_powder(&mut damaged,glyph,light));
        }
    }
}

/// Generic native roads may use neutral/brown material palettes outside the
/// special street drawers. Classify a repeated tile by the actual installed
/// block and walking cells; never repaint a facade, flower, sign, moving
/// water, rail, ice or a bridge rail's occlusion pixels.
pub(super) struct Native<'a> {
    field: Field<'a>,
    layout: &'a [u8],
    light: Light,
    private_meadow: bool,
    trail_donors:[bool;6],
}

impl<'a> Native<'a> {
    pub(super) fn new(source: &ResolvedRenderSource<'a>, layout: &'a [u8]) -> Option<Self> {
        Some(Self {
            field: Field {
                map: source.map,
                tileset: source.tileset,
            },
            layout,
            light: Light::for_time(&source.art_key.time_of_day)?,
            private_meadow:super::snow_meadow::private_bank(&source.tileset.tileset_id,layout,&source.tileset.palette_map),
            trail_donors:super::snow_trail::donor_map(layout,&source.tileset.palette_map),
        })
    }

    pub(super) fn draw_meadow(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        use super::snow_meadow;
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        if self.field.cell(x,y)!=Some("FLOOR") || self.field.reserved(x,y)
            || self.field.block(x,y)!=Some(block)
            || self.layout.get(usize::from(block)*16+(v.rem_euclid(4)*4+u.rem_euclid(4)) as usize)!=Some(&glyph)
        {return false;}
        let ordinary=glyph==5 && self.layout.get(32..48)==Some(&[5;16])
            && self.field.tileset.palette_map.get(5).is_some_and(|p|p&7==2) && snow_meadow::accepts(tile,self.light);
        let inland=self.private_meadow && matches!(glyph,0xe0..=0xe2)
            && self.field.tileset.palette_map.get(usize::from(glyph))==Some(&11) && snow_meadow::accepts_private(tile,self.light);
        if !ordinary && !inland {return false;}
        let Some(chart)=snow_meadow::chart(&self.field.map.map_name,self.field.map.attributes.width,self.field.map.attributes.height) else{return false;};
        let positions=[(x-1,y),(x+1,y),(x,y-1),(x,y+1)];
        let grass=positions.map(|(x,y)|self.field.cell(x,y)==Some("TALL_GRASS") || inland && self.field.reserved(x,y));
        let tree=positions.map(|(x,y)|self.field.cell(x,y)==Some("WALL") && self.field.block(x,y)==Some(5)
            && self.layout.get(80..96).is_some_and(|g|g.starts_with(&[0x1e,0x1f,0x1e,0x1f]) && g.ends_with(&[0x3e,0x3f])));
        if inland {snow_meadow::paint_inland(tile,self.light,chart,[u,v],tree,grass);}
        else {snow_meadow::paint(tile,self.light,chart,[u,v],tree,grass);}
        true
    }

    fn trail_cell(&self,x:i32,y:i32)->bool {
        if self.field.cell(x,y)!=Some("FLOOR"){return false;}
        let Some(block)=self.field.block(x,y) else {return false;};
        let at=usize::from(block)*16+y.rem_euclid(2) as usize*8+x.rem_euclid(2) as usize*2;
        [0,1,4,5].iter().filter(|&&i|self.layout.get(at+i).is_some_and(|&g|super::snow_trail::donor(g,self.trail_donors))).count()>=3
    }
    // The dedicated Prairie ground artist reconstructs the road's indices
    // and palette. This one authentic six-fleck donor has to be admitted
    // before that destructive resampling; the ordinary final-paint guard
    // still protects every other road and biome.
    pub(super) fn prairie_trail_source(&self, [u,v]:[i32;2], glyph:u8) -> bool {
        self.field.map.map_name == "MnR02C00R00"
            && self.field.tileset.tileset_id == "mn_prairie_kanto"
            && glyph == 0x39
            && !((56..=71).contains(&u) && (44..=55).contains(&v))
    }

    pub(super) fn draw_trail(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        use super::{snow_meadow,snow_trail};
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        if self.field.cell(x,y)!=Some("FLOOR") || self.field.reserved(x,y) || self.field.block(x,y)!=Some(block)
            || !snow_trail::donor(glyph,self.trail_donors) || !snow_trail::accepts(tile,self.light)
            || self.layout.get(usize::from(block)*16+(v.rem_euclid(4)*4+u.rem_euclid(4)) as usize)!=Some(&glyph)
        {return false;}
        let Some(chart)=snow_meadow::chart(&self.field.map.map_name,self.field.map.attributes.width,self.field.map.attributes.height) else{return false;};
        let neighbors=[(x-1,y),(x+1,y),(x,y-1),(x,y+1)];
        if neighbors.iter().any(|&(x,y)|self.field.cell(x,y)==Some("DOOR")){return false;}
        let horizontal=[-2,-1,1,2].iter().filter(|&&d|self.trail_cell(x+d,y)).count();
        let vertical=[-2,-1,1,2].iter().filter(|&&d|self.trail_cell(x,y+d)).count();
        let axis=if horizontal>vertical{snow_trail::Axis::Horizontal}else if vertical>horizontal{snow_trail::Axis::Vertical}else{snow_trail::Axis::Junction};
        let soft=neighbors.map(|(x,y)| matches!(self.field.cell(x,y),Some("FLOOR"|"TALL_GRASS")) && !self.trail_cell(x,y));
        snow_trail::paint(tile,self.light,chart,[u,v],axis,soft);
        true
    }

    pub(super) fn draw_farm_round_stone(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnR02C00R00"||!matches!(block,0x13|0x40|0x41){return false;}
        let (x,y)=(u.div_euclid(2),v.div_euclid(2));
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        self.field.block(x,y)==Some(block)
            &&super::farm_round_stones::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,[u,v],block,art,glyph,roles,palette)
            &&super::farm_round_stones::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_park_rim(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnR04C00R00"||!matches!(block,0x1c..=0x26|0x40|0x43|0x46|0x47){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::park_rim::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            &&super::park_rim::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_r20_buoy(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!(glyph,0x58|0xed){return false;}
        let stock=matches!(self.field.map.map_name.as_str(),"MnDetroitLakes"|"MnLakeItasca"|"MnMilleLacs"|"MnLeechLake");
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        if self.field.map.map_name=="MnR18C00R00" {
            let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
            return self.field.block(x,y)==Some(block)&&super::r20_buoy::r18_west_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],roles,palette)
                && super::r20_buoy::paint(tile,self.light,true);
        }
        self.field.block(x,y)==Some(block)&&super::r20_buoy::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::r20_buoy::paint(tile,self.light,stock)
    }
    /// These five blocked Mothlight plaza plots already have physical winter
    /// furniture in voxel. Reconcile the native LCD/Guide art, preserving the
    /// individually snow-covered shrubs and the original timber joins.
    pub(super) fn draw_cedar_plaza(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnMaraisCedarApproach"||self.field.tileset.tileset_id!="mn_mothlight_exterior" {return false;}
        let bx=u.div_euclid(4);let by=v.div_euclid(4);let x=u.div_euclid(2);let y=v.div_euclid(2);
        let recipe=match (bx,by,block) {
            (11,5,0xa9)|(18,5|7,0xa9)=>[133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148],
            (12,5,0xaa)|(18,6,0xaa)=>[131,132,131,132,149,150,150,151,152,153,154,155,132,131,132,131],
            (13,9,0x56)=>[1,1,1,1,1,1,1,1,1,1,1,1,30,30,30,30],
            _=>return false,
        };
        let subrow=v.rem_euclid(4);let idx=(subrow*4+u.rem_euclid(4))as usize;
        let role=self.field.cell(x,y);
        if self.field.block(x,y)!=Some(block)||self.layout.get(usize::from(block)*16..usize::from(block)*16+16)!=Some(recipe.as_slice())||recipe[idx]!=glyph
            || if block==0x56 {if subrow<2{role!=Some("HOP_DOWN")}else{role!=Some("WALL")}}else{role!=Some("WALL")} {return false;}
        if block==0xa9 && subrow<2 {return false;}
        let paving=matches!(glyph,0x83|0x84|0x91..=0x94|1);
        tile.palette=self.light.illuminate(if paving {[[238,247,250],[211,225,231],[159,180,192],[79,96,111]]}
            else if block==0x56 {[[226,240,246],[177,200,213],[115,142,160],[61,82,101]]}
            else {[[239,247,247],[203,185,163],[143,120,105],[73,66,71]]});
        // Exposed bench top and seat, and planter lip: preserve the lower
        // wood body and dark outline. Palette0 is the original light grain.
        if matches!(glyph,0x8d..=0x90|0x95..=0x9b) {
            for py in 0..8 {for px in 0..8 {let i=py*8+px;
                if tile.indices[i]==1 && py<2+(u*3+v+px as i32).rem_euclid(3)as usize {tile.indices[i]=0;}
            }}
        }
        true
    }
    pub(super) fn draw_native_gravel(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!(self.field.map.map_name.as_str(),"MnR06C00R01"|"MnR07C00R01"|"MnBoundarySafariC00R01"|"MnBoundarySafariC01R00"|"MnBoundarySafariC01R01") || !matches!(glyph,0xe3|0xe4|0x9f) {return false;}
        let x=u.div_euclid(2); let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::native_gravel::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,roles,palette)
            && super::native_gravel::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_north_shore_pebbles(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnR13C00R02" || !matches!(glyph,0xd8..=0xdf){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::north_shore_pebbles::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,[u,v],block,art,glyph,roles,palette)
            && super::north_shore_pebbles::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_ely_entrance(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnEly" || block!=0x84 {return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::ely_entrance_snow::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,[u,v],block,art,glyph,roles,palette)
            && super::ely_entrance_snow::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_itasca_marker(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!((self.field.map.map_name.as_str(),block),("MnLakeItasca",0xa0)|("MnMilleLacs",0xab)) {return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::itasca_marker::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,[u,v],block,art,glyph,roles,palette)
            && super::itasca_marker::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_marais_rocks(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnGrandMarais"||!matches!(block,0x8a..=0x8d|0xb3){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::marais_rocks::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            &&super::marais_rocks::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_native_mushroom(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!(glyph,0xf7|0xc5|0xeb|0x7f|0xee|0xe7){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        let Some(roles)=self.field.tileset.collision.get(&format!("{block:02x}"))else{return false;};
        if self.field.block(x,y)!=Some(block){return false;}
        if super::native_mushroom::shiner_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles)
            || super::native_mushroom::r19_north_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles)
            || super::native_mushroom::brainerd_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles)
            || super::native_mushroom::former_shores_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles)
            || super::native_mushroom::mille_lacs_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles) {
            return super::native_mushroom::paint_private_stock(tile,self.light);
        }
        if let Some(wall)=super::native_mushroom::gunflint_source(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],palette,roles) {
            return super::native_mushroom::paint_gunflint(tile,self.light,wall);
        }
        roles.iter().map(String::as_str).eq(["WALL";4])
            &&super::native_mushroom::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,palette)
            &&super::native_mushroom::paint(tile,self.light)
    }
    pub(super) fn draw_native_pier_alias(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!(self.field.map.map_name.as_str(),"MnDetroitLakes"|"MnR01C00R00"|"MnR05C00R01"|"MnR06C00R00"|"MnR07C00R00"){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        if self.field.block(x,y)!=Some(block){return false;}
        let Some(alias)=super::boundary_pier::detroit_alias(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            .or_else(||{
                let roles=self.field.tileset.collision.get(&format!("{block:02x}"))?;
                if !roles.iter().map(String::as_str).eq(["FLOOR";4]){return None;}
                super::boundary_pier::southern_alias(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,[u,v],self.field.cell(x,y),palette)
            })else{return false;};
        if self.field.map.map_name=="MnDetroitLakes" {
            return super::boundary_pier::paint_detroit(tile,alias,self.light,[u,v]);
        }
        super::boundary_pier::paint(tile,alias,self.light,[u,v])
    }
    pub(super) fn draw_shiner_winter(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnR15C00R00"||!matches!(block,0x07|0x47|0x5b|0x8b..=0x8d){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::shiner_winter::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::shiner_winter::paint(tile,glyph,self.light,[u,v])
    }
    pub(super) fn draw_winona_retaining(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnWinona"||self.field.tileset.tileset_id!="johto_glacier_rail"||self.field.cell(u.div_euclid(2),v.div_euclid(2))!=Some("WALL")||!crystal_core::northstar::winter_scenery::winona_retaining(block,v.rem_euclid(4)as usize,u.rem_euclid(4)as usize,glyph.into()){return false;}
        // Snow sits on native warm horizontal shelves; dark fissures and
        // vertical rock remain exposed. Preserve the actual indexed shape.
        tile.palette=self.light.illuminate([[239,249,252],[204,218,224],[157,137,112],[84,68,61]]);
        true
    }
    pub(super) fn draw_duluth_pontoon(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        // The long fixed western freight berth is NOT one of the public
        // floating piers. Its private deck previously left whole orange
        // lanes in snowy Guide views. Authenticate its original sheet,
        // mixed-block floor quadrant and coordinates before coating.
        let q=&self.field;let x=u.div_euclid(2);let y=v.div_euclid(2);
        if q.cell(x,y)==Some("FLOOR")&&q.block(x,y)==Some(block)&&tile.priority_from_row.is_none()
            && crystal_render_api::duluth_berth::site(&q.map.map_name,&q.tileset.tileset_id,u,v,block,glyph.into()).is_some()
            && crystal_render_api::duluth_berth::recipe(block).is_some_and(|(a,_)|self.layout.get(block as usize*16..block as usize*16+16).is_some_and(|v|v==a))
        {
            tile.palette=self.light.illuminate(crystal_render_api::duluth_berth::palette(true));
            for i in 0..64 {tile.indices[i]=crystal_render_api::duluth_berth::snow_ink(tile.indices[i],u*8+(i%8) as i32,v*8+(i/8)as i32);}
            return true;
        }
        if self.field.map.map_name!="MnDuluth" || self.field.tileset.tileset_id!="mn_duluth_expanded" || self.field.cell(u.div_euclid(2),v.div_euclid(2))!=Some("FLOOR") || !crystal_core::northstar::harbor_props::landing_glyph(u,v,block,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,glyph.into()) {return false;}
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        if art[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]!=glyph||tile.priority_from_row.is_some(){return false;}
        // Retain all original plank joins. Top-face snow only; neither open
        // Superior water nor metal or safety equipment accepts this pigment.
        tile.palette=self.light.illuminate([[235,246,250],[211,222,224],[151,153,151],[76,86,99]]);
        for i in 0..64 {let x=u*8+i as i32%8;let y=v*8+i as i32/8;
            if tile.indices[i]==1 && super::snow_meadow::hash(x,y,0x86a928e4)>28 {tile.indices[i]=0;}
        }true
    }
    pub(super) fn draw_duluth_terrace(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnDuluth"||!matches!(block,0x6a|0x6b|0x8d|0x8e|0x8f|0x90){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::duluth_terrace::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::duluth_terrace::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_snow_ledge(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if !matches!(glyph,0x3d|0x4c|0x4d){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::snow_ledge::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,self.layout,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::snow_ledge::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_boundary_bench(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        let q=&self.field;
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        if !(q.map.map_name=="MnBoundaryWaters" || q.map.map_name.starts_with("MnBoundarySafariC"))
            || q.tileset.tileset_id!="mn_boundary_safari" || block!=0x83 || q.block(x,y)!=Some(block)
            || q.cell(x,y)!=Some("WALL") || self.layout.get(0x83*16..0x84*16)!=Some(BOUNDARY_BENCH.as_slice())
            || BOUNDARY_BENCH[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]!=glyph
            || q.tileset.palette_map.get(usize::from(glyph))!=Some(&(if matches!(glyph,0x35|0x5b){5}else{13}))
        {return false;}
        boundary_bench_powder(tile,glyph,self.light)
    }
    pub(super) fn draw_boundary_pier(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        if self.field.map.map_name!="MnBoundaryWaters"||!matches!(glyph,0xc8..=0xd1){return false;}
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)&&super::boundary_pier::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::boundary_pier::paint(tile,glyph,self.light,[u,v])
    }
    pub(super) fn draw_leech_boulder(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::leech_boulder::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u,v,self.field.cell(x,y),palette)
            && super::leech_boulder::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_mille_rim(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block) && super::mille_rim::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,self.field.cell(x,y),palette)
            && super::mille_rim::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_r18_pier(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        // Mille and Leech import the same exact board pair. Leech's
        // 0x88 middle also forms the hatchery's public boardwalk; keep
        // the already-coated native tip and fishing water untouched.
        let mille=self.field.map.map_name=="MnMilleLacs" && self.field.tileset.tileset_id=="mn_headwaters";
        let leech=self.field.map.map_name=="MnLeechLake" && self.field.tileset.tileset_id=="mn_headwaters" && block==0x88;
        if !(mille || leech || self.field.tileset.tileset_id=="mn_r18_shore" && matches!(self.field.map.map_name.as_str(),"MnR18C00R00"|"MnR18C01R00"))
            || !matches!(glyph,0x9d|0x9e) || self.field.cell(x,y)!=Some("FLOOR")
            || self.field.block(x,y)!=Some(block)
            || self.field.tileset.palette_map.get(usize::from(glyph))!=Some(&13)
        {return false;}
        let recipe=match block {0x88=>&R18_DOCK,0x89=>&R18_DOCK_EDGE,_=>return false};
        if self.layout.get(usize::from(block)*16..usize::from(block)*16+16)!=Some(recipe.as_slice())
            || recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]!=glyph {return false;}
        let [ox,oy]=super::world_art_south::chart_origin(&self.field.map.map_name);
        if !r18_board_snow(tile,glyph,self.light,[u+ox,v+oy]){return false;}
        if leech && self.field.tileset.collision.get(&format!("{block:02x}")).is_some_and(|roles|roles.iter().map(String::as_str).eq(["FLOOR";4])) {
            leech_hatchery_powder(tile,glyph,[u,v]);
        }
        true
    }

    pub(super) fn draw_tall_tale_rock(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)else{return false;};
        let Some(&palette)=self.field.tileset.palette_map.get(usize::from(glyph))else{return false;};
        self.field.block(x,y)==Some(block)
            && super::tall_tale_rock::authentic(&self.field.map.map_name,&self.field.tileset.tileset_id,block,art,glyph,u,v,self.field.cell(x,y),palette)
            && super::tall_tale_rock::paint(tile,glyph,self.light)
    }
    pub(super) fn draw_north_timber(&self,[u,v]:[i32;2],block:u16,glyph:u8,tile:&mut BattleTransitionTile)->bool {
        use crystal_core::northstar::winter_scenery::{NorthTimber, north_timber_source,north_timber_recipe};
        let Some(role)=north_timber_source(&self.field.map.map_name,&self.field.tileset.tileset_id,u,v,block,u16::from(glyph))else{return false};
        let Some(recipe)=north_timber_recipe(role,block)else{return false};
        let x=u.div_euclid(2);let y=v.div_euclid(2);
        if self.field.block(x,y)!=Some(block)||self.field.cell(x,y)!=Some(if role==NorthTimber::Pier{"FLOOR"}else{"WALL"})
            ||self.layout.get(usize::from(block)*16..usize::from(block)*16+16)!=Some(recipe.as_slice()){return false}
        // Snow on exposed crowns and horizontal plank highlights; the deep
        // timber seams and outline remain exactly the original ink geometry.
        // Background (ink0) on fence-post glyphs is untouched.
        let ground=tile.palette[0];
        match role {
            NorthTimber::Pier=>{
                tile.palette=self.light.illuminate([[242,249,252],[213,197,174],[151,142,130],[79,81,91]]);
                for y in 0..8 {for x in 0..8 {let i=y*8+x;
                    if tile.indices[i]==1 && ((u*11+v*7+x as i32*3+y as i32*5).rem_euclid(17)<12 || y<1){tile.indices[i]=0;}
                }}
            }
            NorthTimber::PostCap=>{
                tile.palette=self.light.illuminate([[232,244,248],[236,249,252],[165,137,112],[76,65,68]]);tile.palette[0]=ground;
                // The genuine round cap has transparent central holes.
                // Fill only the enclosed crown, leaving the outline legible.
                for (y,left,right) in [(3,3,4),(4,2,5),(5,3,4)]{for x in left..=right{tile.indices[y*8+x]=1;}}
                for y in 6..8 {for x in 0..8 {let i=y*8+x;if tile.indices[i]==1{tile.indices[i]=2;}}}
            }
            NorthTimber::PostBody=>{
                tile.palette=self.light.illuminate([[232,244,248],[192,170,146],[144,111,90],[76,65,68]]);tile.palette[0]=ground;
            }
        }
        true
    }

    pub(super) fn draw(
        &self,
        [u, v]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (u.div_euclid(2), v.div_euclid(2));
        // Authenticate both the source drawing and live installed block.
        // The earlier mixed granite rule skipped every Fen bank block
        // because this shoreline mixes rock, water and meadow. It left
        // thousands of amber pixels surrounding the frozen blue lakes.
        if self.field.map.map_name == "MnLayeredFen"
            && self.field.tileset.tileset_id == "johto"
            && (
                self.field.map.attributes.width,
                self.field.map.attributes.height,
            ) == (20, 13)
            && fen_shore_glyph(u, v) == Some(glyph)
            && self.field.block(x, y) == Some(block)
            && self
                .layout
                .get(usize::from(block) * 16 + (v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize)
                == Some(&glyph)
            && (matches!(self.field.cell(x, y), Some("WALL" | "UP_WALL" | "FLOOR" | "TALL_GRASS" | "LEDGE_HOP_DOWN"))
                || self.field.cell(x,y)==Some("HEADBUTT_TREE")
                    && self.layout.get(usize::from(block)*16..usize::from(block)*16+16).is_some_and(|recipe|
                        self.field.tileset.collision.get(&format!("{block:02x}")).is_some_and(|roles|
                            self.field.tileset.palette_map.get(usize::from(glyph)).is_some_and(|&palette|
                                fen_headbutt_bank([u,v],block,glyph,recipe,roles,palette,tile,self.light)))))
        {
            // Palette only: original 2bpp contour, ice-hole eligibility,
            // Surf/Waterfall and all collision/encounters are unchanged.
            tile.palette = self.light.illuminate(FEN_GRANITE);
            return true;
        }
        // Only the exact Route 3 valley's solid stone bank. The normal
        // in-game shore artist deliberately skips BUOY so the river's
        // outline and waterway remain authentic; tint only its stone ink.
        if self.field.map.map_name == "MnR03C00R00"
            && self.field.tileset.tileset_id == "mn_outdoor_headwaters_stairs"
            && (
                self.field.map.attributes.width,
                self.field.map.attributes.height,
            ) == (24, 24)
            && self.field.block(x, y) == Some(block)
            && self.field.cell(x, y) == Some("BUOY")
            && matches!(glyph, 0x3b | 0x3d | 0x4c | 0x5c | 0x5d)
            && self
                .field
                .tileset
                .palette_map
                .get(usize::from(glyph))
                .is_some_and(|p| p & 7 == 5)
            && route3_bank_recipe(block).is_some_and(|recipe| {
                self.layout
                    .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                    == Some(recipe.as_slice())
                    && recipe[(v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize] == glyph
            })
        {
            tile.palette = self.light.illuminate(route3_bank_palette(glyph, u, v));
            return true;
        }
        // Former Shores mixes original stone cap/foot glyphs and authored
        // shell-bearing relief with its already snowy gravel and swale.
        // Authenticate each map-space tile and the installed native recipe.
        if self.field.map.map_name == "MnFormerShores"
            && self.field.tileset.tileset_id == "mn_prairie_headwaters"
            && (
                self.field.map.attributes.width,
                self.field.map.attributes.height,
            ) == (18, 14)
            && former_shore_glyph(u, v) == Some(glyph)
            && self.field.block(x, y) == Some(block)
            && self
                .layout
                .get(usize::from(block) * 16 + (v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize)
                == Some(&glyph)
            && self
                .field
                .tileset
                .palette_map
                .get(usize::from(glyph))
                .is_some_and(|p| p & 7 == 5)
            && matches!(
                self.field.cell(x, y),
                Some("FLOOR" | "WALL" | "UP_WALL" | "TALL_GRASS")
            )
        {
            tile.palette = self.light.illuminate(former_shore_palette(glyph));
            return true;
        }
        // The round stock boundary fence crosses multiple outdoor banks.
        // Authenticate both original glyphs, role and 2bpp shape before
        // replacing only its two inherited amber background/cap inks.
        let bank = self.field.tileset.tileset_id.as_str();
        if let Some(pair) = post_pair(bank)
            && pair.iter().all(|g| {
                self.field
                    .tileset
                    .palette_map
                    .get(usize::from(*g))
                    .is_some_and(|p| p & 7 == 5)
            })
            && let Some(art) = self
                .layout
                .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
            && self.field.block(x, y) == Some(block)
            && let Some(backing) = post_backing(
                bank,
                glyph,
                art,
                u.rem_euclid(4) as usize,
                v.rem_euclid(4) as usize,
                self.field.cell(x, y),
                &tile.indices,
                tile.palette,
                self.light,
            )
        {
            post_powder(tile, v.rem_euclid(2) == 0, backing);
            return true;
        }
        if bank == "mn_prairie_kanto"
            && self.field.tileset.palette_map.get(0x27).is_some_and(|p| p & 7 == 5)
            && self.field.block(x,y) == Some(block)
            && let Some(art) = self.layout.get(usize::from(block)*16..usize::from(block)*16+16)
            && prairie_rubble_snow(art,glyph,u.rem_euclid(4) as usize,v.rem_euclid(4) as usize,
                self.field.cell(x,y),tile,self.light)
        {
            return true;
        }
        // The existing Johto fence recipe proves this atlas really carries
        // the same original pair. Guard the live WALL quadrant and original
        // pixel/pigment in addition to this canonical native donor.
        if matches!(glyph,0x4a|0x59|0x5a)
            && self.layout.get(0x410..0x420)==Some(PICKET_RECIPE.as_slice())
            && self.field.tileset.palette_map.get(0x59..0x5b)==Some(&[0,0])
            && (glyph!=0x4a || self.field.tileset.palette_map.get(0x4a)==Some(&0)
                && self.layout.get(0x440..0x450)==Some(PICKET_TURNS[2].as_slice()))
            && self.field.block(x,y)==Some(block)
            && let Some(art)=self.layout.get(usize::from(block)*16..usize::from(block)*16+16)
            && let Some(backing)=picket_backing(glyph,art,u.rem_euclid(4) as usize,v.rem_euclid(4) as usize,
                self.field.cell(x,y),&tile.indices,tile.palette,self.light)
        {
            tile.palette[0]=backing;
            if glyph == 0x5a {
                for i in [3,4,11,12,19,20,24+3,24+4] { tile.indices[i]=0; }
            } else if glyph == 0x59 {
                for i in [5*8+2,5*8+3,5*8+4] { tile.indices[i]=0; }
            }
            return true;
        }
        // Exact native raised-granite recipe, shared by the Minnesota Johto
        // outdoor banks. The top cap collects powder and the vertical face
        // retains a muted, exposed granite grain. Do not classify by brown
        // palette alone: that would also repaint doors, houses and docks.
        let granite = [
            0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c,
            0x4c, 0x4d,
        ];
        let rock = |g| matches!(g, 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d);
        let cell = self.field.cell(x, y);
        if self
            .layout
            .get(0xa0..0xb0)
            .is_some_and(|base| base == granite)
            && self
                .layout
                .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| art.iter().all(|&g| rock(g)))
            && rock(glyph)
            && matches!(cell, Some("WALL" | "UP_WALL" | "FLOOR" | "LEDGE_HOP_DOWN"))
        {
            let cap = if matches!(glyph, 0x2b..=0x2d) || cell == Some("FLOOR") && glyph == 0x3c {
                [
                    [232, 246, 252],
                    [205, 222, 230],
                    [137, 157, 170],
                    [82, 104, 125],
                ]
            } else {
                [
                    [197, 205, 204],
                    [166, 168, 165],
                    [126, 133, 137],
                    [73, 91, 108],
                ]
            };
            tile.palette = self.light.illuminate(cap);
            return true;
        }
        // The native downward ledge has lawn above and a one-glyph rock
        // lip below. Match the complete mixed recipe, not the glyph number
        // on its own; Mankato's long west terrace uses precisely this lip.
        let hop_lip = [
            0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x4c, 0x4c,
            0x4c, 0x4c,
        ];
        if glyph == 0x4c
            && cell == Some("WALL")
            && self
                .layout
                .get(0xa0..0xb0)
                .is_some_and(|base| base == granite)
            && self
                .layout
                .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| art == hop_lip)
            && self
                .field
                .tileset
                .collision
                .get(&format!("{block:02x}"))
                .is_some_and(|cells| {
                    cells
                        .iter()
                        .map(String::as_str)
                        .eq(["HOP_DOWN", "HOP_DOWN", "WALL", "WALL"])
                })
        {
            tile.palette = self.light.illuminate([
                [205, 215, 213],
                [166, 178, 185],
                [123, 138, 150],
                [76, 101, 122],
            ]);
            return true;
        }
        // Imported public pier glyphs are shared with normal flooring bank
        // slots. Require a full water-backed timber metatile recipe before
        // changing those slots, so a shore sign/door is never tinted.
        let bank = self.field.tileset.tileset_id.as_str();
        let timber = |g: u8| match bank {
            "mn_outdoor_johto_stairs" | "mn_outdoor_headwaters_stairs" | "mn_duluth_expanded" => {
                matches!(g, 0xc0..=0xc7 | 0xce | 0xcf)
            }
            "mn_boundary_safari" => matches!(g, 0xc8..=0xcf | 0xd0 | 0xd1),
            "mn_winter_bemidji" => matches!(g, 0xb0..=0xb9),
            "mn_detroit_lakes_glacier_rail" => matches!(g, 0xd0..=0xd9),
            "mn_headwaters_thaw" => matches!(g, 0xd0..=0xd7 | 0xde | 0xdf),
            "mn_prairie_headwaters" => matches!(g, 0xd3..=0xdc),
            "mn_winter_tamarack" => matches!(g, 0xd8..=0xdf | 0xf0 | 0xf1),
            "mn_headwaters" => matches!(g, 0x9d..=0x9f | 0xc3),
            _ => false,
        };
        if timber(glyph)
            && cell == Some("FLOOR")
            && self
                .field
                .tileset
                .palette_map
                .get(usize::from(glyph))
                .is_some_and(|p| p & 7 == 5)
            && self
                .layout
                .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| {
                    art.iter().any(|&g| g == 0x14) && art.iter().all(|&g| g == 0x14 || timber(g))
                })
        {
            tile.palette = self.light.illuminate([
                [241, 249, 252],
                [209, 224, 230],
                [161, 172, 179],
                [94, 108, 126],
            ]);
            return true;
        }
        if self.field.cell(x, y) != Some("FLOOR") || tile.priority_from_row.is_some() {
            return false;
        }
        let Some(row) = self.field.tileset.collision.get(&format!("{block:02x}")) else {
            return false;
        };
        // Permit mixed native ground/sign tiles only when the same repeated
        // base path is actually in the floor quadrant. Timber bridge spans
        // have explicit collision and never meet this predicate.
        let Some(art) = self
            .layout
            .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
        else {
            return false;
        };
        let occurrences = art.iter().filter(|&&g| g == glyph).count();
        let Some(&pal) = self.field.tileset.palette_map.get(usize::from(glyph)) else {
            return false;
        };
        let floor_count = row.iter().filter(|r| r.as_str() == "FLOOR").count();
        if !matches!(pal & 7, 0 | 1 | 5) || occurrences < 4 || floor_count < 2 {
            return false;
        }
        // Single, isolated landscape ornament tiles are neither roads nor
        // sidewalk. A repeated material must continue across another
        // walking square unless it is an original native sand glyph.
        if glyph != 6
            && ![(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .into_iter()
                .any(|(a, b)| self.field.cell(a, b) == Some("FLOOR"))
        {
            return false;
        }
        coat(
            tile,
            self.light,
            if pal & 7 == 5 && tile.indices.iter().filter(|&&v| v == 3).count() >= 16 {
                Material::Timber
            } else {
                Material::Stone
            },
        );
        true
    }
}

#[cfg(test)]
mod former_shores_tests {
    use super::*;
    #[test]
    fn former_shores_receipt_excludes_meadow_gravel_and_swale() {
        assert_eq!(FORMER_SHORE.lines().count(), 56);
        assert!(FORMER_SHORE.lines().all(|row| row.len() == 72));
        let glyphs: Vec<_> = (0..56)
            .flat_map(|v| (0..72).filter_map(move |u| former_shore_glyph(u, v)))
            .collect();
        assert_eq!(glyphs.len(), 208);
        assert!(
            glyphs
                .iter()
                .all(|g| matches!(g,0x2b..=0x2d|0x3d|0x4b..=0x4d|0xc0..=0xcc))
        );
        let shell = former_shore_palette(0xc1);
        assert!(shell[0][0] > shell[0][2] && shell[0][0] - shell[3][0] > 150);
        assert_ne!(shell, former_shore_palette(0x2c));
    }
}

#[cfg(test)]
mod wood_posts_tests {
    use super::*;
    #[test]
    fn native_wood_post_pair_owns_only_the_legacy_wall_backing() {
        let day: Palette = [
            [255, 222, 148],
            [222, 165, 82],
            [173, 107, 66],
            [82, 57, 57],
        ];
        let banks = [
            "mn_prairie_kanto",
            "kanto_glacier_rail",
            "mn_headwaters",
            "mn_outdoor_headwaters_stairs",
            "mn_itasca_thaw",
            "mn_winter_tamarack",
            "mn_tamarack_thaw",
            "mn_winter_iron_range",
            "mn_prairie_headwaters",
        ];
        for bank in banks {
            let [a, b] = post_pair(bank).unwrap();
            let art = [a, a, 5, 5, b, b, 5, 5, a, a, 5, 5, b, b, 5, 5];
            for (glyph, row, indices) in [
                (a, 0, &POST_TOP),
                (b, 1, &POST_BOTTOM),
                (a, 2, &POST_TOP),
                (b, 3, &POST_BOTTOM),
            ] {
                let updated = post_backing(
                    bank,
                    glyph,
                    &art,
                    0,
                    row,
                    Some("WALL"),
                    indices,
                    day,
                    Light::Day,
                )
                .unwrap();
                assert!(updated[2] > updated[0]);
                for other in ["BRIDGE_EW_RAIL", "FLOOR", "WATER", "UP_WALL"] {
                    assert!(
                        post_backing(
                            bank,
                            glyph,
                            &art,
                            0,
                            row,
                            Some(other),
                            indices,
                            day,
                            Light::Day
                        )
                        .is_none()
                    );
                }
                assert!(
                    post_backing(
                        bank,
                        glyph,
                        &art,
                        0,
                        row,
                        Some("WALL"),
                        &[0; 64],
                        day,
                        Light::Day
                    )
                    .is_none()
                );
                let mut altered = art;
                altered[row * 4] = 5;
                assert!(
                    post_backing(
                        bank,
                        glyph,
                        &altered,
                        0,
                        row,
                        Some("WALL"),
                        indices,
                        day,
                        Light::Day
                    )
                    .is_none()
                );
                let mut native = day;
                native[0] = updated;
                assert!(
                    post_backing(
                        bank,
                        glyph,
                        &art,
                        0,
                        row,
                        Some("WALL"),
                        indices,
                        native,
                        Light::Day
                    )
                    .is_none()
                );
            }
        }
        assert!(post_pair("unrelated").is_none());
    }
}

#[cfg(test)]
mod plow_tests {
    use super::*;
    #[test]
    fn authentic_plowed_edges_keep_clear_cores_and_vary_through_subtiles() {
        assert!((0..128).all(|v|(0..16).all(|u|plow_ink(u,v,[false;4]).is_none())));
        let widths:std::collections::BTreeSet<_>=(0..166).map(|v|(0..16).take_while(|&u|plow_ink(u,v,[true,false,false,false])==Some(0)).count()).collect();
        assert!(widths.len()>=4 && widths.iter().all(|w|(1..=5).contains(w)));
        for v in 0..166 {
            assert!((6..16).all(|u|plow_ink(u,v,[true,false,false,false]).is_none()));
            assert_eq!(plow_ink(0,v,[true,false,false,false]),Some(0));
        }
        let mut t=BattleTransitionTile{priority_from_row:None,indices:[2;64],palette:[[201,210,220],[171,182,191],[110,125,140],[70,91,108]]};
        let old=t.clone();plowed_pavement(&mut t,Light::Day,[0,0],[true,false,false,false],false);
        assert_eq!(t.palette[0],[236,247,252]);assert_eq!(t.palette[1..],old.palette[1..]);
        assert!(t.indices.iter().any(|&i|i==0));assert!(t.indices.iter().any(|&i|i==2));
        let mut other=old.clone();plowed_pavement(&mut other,Light::Day,[0,0],[true,false,false,false],true);
        assert_eq!(other.palette[0],[226,237,243]);assert_ne!(t.palette[0],other.palette[0]);
    }
}

#[cfg(test)]
mod picket_tests {
    use super::*;
    #[test]
    fn native_picket_fence_owns_only_summer_backdrop_not_wood_or_other_roles() {
        let warm:Palette=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];
        let green:Palette=[[222,255,222],[173,173,173],[107,107,107],[57,57,57]];
        let night=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
        let cold=[[239,255,255],[173,173,173],[107,107,107],[57,57,57]];
        for (row,g,i) in [(0,0x5a,&PICKET_TOP),(1,0x59,&PICKET_BOTTOM)] {
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("WALL"),i,warm,Light::Day).is_some());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("WALL"),i,green,Light::Day).is_some());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("WALL"),i,night,Light::Night).is_some());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("WALL"),i,cold,Light::Day).is_none());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("BRIDGE_NS_RAIL"),i,warm,Light::Day).is_none());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("FLOOR"),i,warm,Light::Day).is_none());
            assert!(picket_backing(g,&PICKET_RECIPE,0,row,Some("WALL"),&[0;64],warm,Light::Day).is_none());
            let mut wrong=PICKET_RECIPE;wrong[4]=6;
            assert!(picket_backing(g,&wrong,0,row,Some("WALL"),i,warm,Light::Day).is_none());
        }
        for turn in PICKET_TURNS {
            for (at,glyph) in turn.into_iter().enumerate() {
                if glyph!=0x4a {continue;}
                assert!(picket_backing(glyph,&turn,at%4,at/4,Some("WALL"),&PICKET_VERTICAL,warm,Light::Day).is_some());
                let mut unrelated=turn;unrelated[(at+2)%16]=0x35;
                assert!(picket_backing(glyph,&unrelated,at%4,at/4,Some("WALL"),&PICKET_VERTICAL,warm,Light::Day).is_none());
            }
        }
        assert!(picket_backing(0x5a,&PICKET_TURNS[0],0,0,Some("WALL"),&PICKET_TOP,warm,Light::Day).is_some());
        assert!(picket_backing(0x5a,&PICKET_TURNS[1],3,0,Some("WALL"),&PICKET_TOP,warm,Light::Day).is_some());
    }
}

#[cfg(test)]
mod r18_pier_tests {
    use super::*;
    #[test]
    fn real_r18_wood_keeps_joints_and_has_nonrepeating_native_snow() {
        let mut variants=std::collections::BTreeSet::new();let mut powder=0;let mut timber=0;
        for u in 32..64 {let (g,old)=if u%2==0{(0x9d,R18_BOARD_A)}else{(0x9e,R18_BOARD_B)};
            let mut tile=BattleTransitionTile{priority_from_row:None,indices:old,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]};
            assert!(r18_board_snow(&mut tile,g,Light::Day,[u,45]));
            for i in 0..64 {if old[i]>=2{assert_eq!(tile.indices[i],old[i]);}else if tile.indices[i]==0{powder+=1;}else{timber+=1;}}
            variants.insert(tile.indices);
            assert_eq!(tile.palette[1..],[[211,198,172],[164,148,140],[88,89,103]]);
            assert!(!r18_board_snow(&mut tile,g,Light::Day,[u,45]));
        }
        assert!(powder>350 && timber>50 && variants.len()>16,"powder={powder} timber={timber} motifs={}",variants.len());
    }
}

#[cfg(test)]
#[test]
fn leech_hatchery_every_exposed_board_has_local_powder_without_changing_pier_or_grain(){
    let mut total=0;
    for u in 36..48 {
        let (glyph,old)=if u%2==0{(0x9d,R18_BOARD_A)}else{(0x9e,R18_BOARD_B)};
        for(light,palette)in[(Light::Day,[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]),(Light::Night,[[123,115,198],[99,74,123],[66,33,41],[0,0,0]])] {
            let mut tile=BattleTransitionTile{indices:old,palette,priority_from_row:None};
            assert!(r18_board_snow(&mut tile,glyph,light,[u,29]));let previous=tile.indices;let colors=tile.palette;
            let face=old.iter().filter(|&&x|x==1).count();let before=old.iter().zip(previous.iter()).filter(|&(&a,&b)|a==1&&b==0).count();
            leech_hatchery_powder(&mut tile,glyph,[u,29]);
            let actual=old.iter().zip(tile.indices.iter()).filter(|&(&a,&b)|a==1&&b==0).count();
            assert_eq!(actual,before.max((face*2).div_ceil(5)));assert_eq!(tile.palette,colors);
            for i in 0..64{if old[i]>=2||previous[i]==0{assert_eq!(tile.indices[i],previous[i]);}}
            if matches!(light,Light::Day){total+=actual;eprintln!("native Leech hatchery glyph {u}: {before} -> {actual}");}
            let after=tile.indices;leech_hatchery_powder(&mut tile,glyph,[u+32,41]);assert_eq!(tile.indices,after);
            let mut pier=BattleTransitionTile{indices:old,palette,priority_from_row:None};assert!(r18_board_snow(&mut pier,glyph,light,[u+32,41]));let original=pier.indices;
            leech_hatchery_powder(&mut pier,glyph,[u+32,41]);assert_eq!(pier.indices,original);
        }
    }assert!(total>300);
}
