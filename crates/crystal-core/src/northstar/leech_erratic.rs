//! Glacial erratics at Leech Lake, the Itasca headwaters and along the
//! northern trails. Keep their exact 4x4 glyph phases and owning map.
pub const ORIGIN:[i32;2]=[100,60];
/// Actual Itasca runtime materialization replaces native strips at
/// metatiles (7,6), (14,10), (7,18). Before that edit they are 05/02/02
/// and cannot pass the actual block86 source guard.
pub const ITASCA_ORIGINS:[[i32;2];3]=[[28,24],[56,40],[28,72]];
pub const SITES:[(&str,[i32;2]);4]=[
    ("MnLeechLake",ORIGIN),("MnLakeItasca",ITASCA_ORIGINS[0]),
    ("MnLakeItasca",ITASCA_ORIGINS[1]),("MnLakeItasca",ITASCA_ORIGINS[2]),
];
pub const RECIPE:[u16;16]=[5,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xcb,0xcc,0xcd,0xce,0xcf,0xd0,0xd1,0xd2];

pub fn capture(map:&str,bank:&str,x:i32,y:i32,block:u16,col:usize,row:usize,glyph:u16)->bool {
    bank=="mn_headwaters"&&block==0x86&&col<4&&row<4
        &&SITES.iter().any(|&(owner,[u,v])|owner==map&&x==u+col as i32&&y==v+row as i32)
        &&RECIPE[row*4+col]==glyph
}

/// A complete single-block trail boulder. Positions are local metatiles.
/// Cliffs, connected escarpments and movable rocks keep their own profiles.
/// The returned name is the source map, including in a joined viewport.
pub fn trail(
    map: &str,
    bank: &str,
    [x, y]: [i32; 2],
    block: u16,
    glyph: u16,
) -> Option<&'static str> {
    const STONE: [u16; 16] = [
        0x2b, 0x2c, 0x2c, 0x2d,
        0x3b, 0x3c, 0x3c, 0x3d,
        0x3b, 0x3c, 0x3c, 0x3d,
        0x4b, 0x4c, 0x4c, 0x4d,
    ];
    const MILLE: [u16; 16] = [
        5, 0xd3, 0xd4, 5,
        0xd5, 0xd6, 0xd7, 0xd8,
        0xd9, 0xda, 0xdb, 0xdc,
        0xdd, 0xde, 0xdf, 5,
    ];
    let site = [x.div_euclid(4), y.div_euclid(4)];
    let phase = (4 * y.rem_euclid(4) + x.rem_euclid(4)) as usize;
    if block == 0x28 && bank == "mn_winter_border_pines" {
        const PINES: [u16; 16] = [
            0x44, 0x45, 0x45, 0x46,
            0x47, 0x48, 0x48, 0x49,
            0x47, 0x48, 0x48, 0x49,
            0x4c, 0x4d, 0x4d, 0x4e,
        ];
        if glyph != PINES[phase] {
            return None;
        }
        return match (map, site) {
            ("MnR17C00R00", [17, 16]) => Some("MnR17C00R00"),
            ("MnR17C00R01", [13, 5 | 6]) => Some("MnR17C00R01"),
            _ => None,
        };
    }
    if block == 0x86 {
        // The lower Tamarack Loop uses its own top row. The eastern
        // thaw sheet reuses this block number for unrelated scenery.
        let expected = match phase {
            0..=2 => RECIPE[phase + 1],
            3 => 0xe0,
            _ => RECIPE[phase],
        };
        return (map == "MnR20C00R01" && bank == "mn_winter_tamarack"
            && site == [16, 4] && glyph == expected)
            .then_some("MnR20C00R01");
    }
    if block == 0x87 {
        return (map == "MnR18C00R00" && bank == "mn_r18_shore"
            && site == [1, 10] && glyph == MILLE[phase])
            .then_some("MnR18C00R00");
    }
    if block != 0x0a || glyph != STONE[phase] {
        return None;
    }
    for &(owner, sheet, sites) in TRAIL_SITES {
        if map == owner && bank == sheet && sites.contains(&site) {
            return Some(owner);
        }
    }
    None
}

type TrailSites = (&'static str, &'static str, &'static [[i32; 2]]);

const TRAIL_SITES: &[TrailSites] = &[
    // Tall Tale's lone trail stone and the four rocks inside the two
    // clearings. Leave the long ridge, ox track and cut logs intact.
    ("MnTallTaleTrail", "johto", &[[13, 5]]),
    ("MnCedarHollow", "johto", &[[7, 4], [7, 5], [4, 6]]),
    ("MnBlueClayHollow", "johto", &[[9, 6]]),
    // Only the west bank uses flat trail rocks. The east outcrops at
    // (18, 17) and (20, 18) sit on the valley's continuous cliff top.
    ("MnR03C00R00", "mn_outdoor_headwaters_stairs", &[[3, 15], [4, 16]]),
    ("MnR03C00R01", "mn_headwaters", &[[8, 2]]),
    ("MnR06C00R00", "mn_outdoor_headwaters_stairs", &[[13, 13]]),
    ("MnR06C00R01", "mn_headwaters", &[[3, 2], [11, 5], [6, 18], [10, 18]]),
    ("MnR07C00R00", "mn_outdoor_headwaters_stairs", &[[30, 1], [14, 8]]),
    ("MnR07C00R01", "mn_headwaters", &[[6, 1], [12, 19]]),
    ("MnR08C00R00", "mn_winter_headwaters_stairs", &[
        [4, 10], [13, 11], [20, 11], [27, 14],
        [10, 15], [16, 15], [23, 16], [25, 17],
    ]),
    ("MnR08C00R01", "mn_headwaters_thaw", &[[17, 15]]),
    ("MnR08C01R01", "mn_headwaters_thaw", &[[3, 15]]),
    // The pair on row 19 belongs to the continuous raised quarry bench.
    // A flat trail plot there would cut through the mineral cap.
    ("MnR09C00R00", "mn_winter_iron_range", &[[22, 5], [27, 5], [24, 6], [29, 6], [20, 16]]),
    ("MnR09C00R01", "mn_winter_iron_range", &[[29, 2], [31, 2]]),
    ("MnR09C01R00", "mn_winter_iron_range", &[[7, 13], [24, 15]]),
    ("MnR09C01R01", "mn_winter_iron_range", &[[1, 3]]),
    ("MnR11C00R00", "mn_north_shore", &[[24, 14], [21, 16], [23, 17]]),
    ("MnR11C00R01", "mn_north_shore", &[[22, 1], [17, 20]]),
    ("MnR11C00R02", "mn_north_shore", &[[7, 16]]),
    ("MnR13C00R00", "mn_outdoor_winter_stairs", &[[20, 11], [4, 14], [12, 15], [13, 18]]),
    ("MnR13C00R01", "mn_winter_north_shore", &[[20, 3], [15, 8], [20, 9], [20, 15]]),
    ("MnR13C00R02", "mn_winter_north_shore", &[[19, 1]]),
];

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn three_materialized_itasca_erratics_use_the_same_exact_native_recipe(){
        for [u,v] in ITASCA_ORIGINS {for (i,&glyph) in RECIPE.iter().enumerate(){
            let (col,row)=(i%4,i/4);let [x,y]=[u+col as i32,v+row as i32];
            assert!(capture("MnLakeItasca","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x02,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x05,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x+4,y,0x86,col,row,glyph));
        }}
    }
    #[test]fn whole_source_is_only_the_original_island_rock(){
        for (i,&glyph) in RECIPE.iter().enumerate(){
            let (col,row)=(i%4,i/4);let [x,y]=[100+col as i32,60+row as i32];
            assert!(capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x+4,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph^1));
        }
    }
}
