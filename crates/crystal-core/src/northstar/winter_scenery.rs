//! Exact Winona native limestone retaining-course identities. Both visual
//! paths share this receipt; railway, doors, floor and open Mississippi are excluded.
pub fn winona_retaining(block:u16,row:usize,col:usize,glyph:u16)->bool {
    if row>=4||col>=4 {return false;}
    let (mask,recipe):(u16,[u16;16])=match block{
        0xa4=>(0xfff0,[0xbf,0xbe,0xbd,0xbc,0xbb,0xba,0xb9,0xb8,0xb7,0xb6,0xb4,0xb3,0xb2,0xb0,0xaf,0xae]),
        0xa9=>(0xeee0,[0x83,0xbe,0xbd,0xbc,0x82,0xba,0xb9,0xb8,0x81,0xb6,0xb4,0xb3,0x80,0xb0,0xaf,0xae]),
        0xae=>(0xeeee,[0x83,0xac,0xab,0xaa,0x82,0xa8,0xa7,0xa6,0x81,0xb6,0xb4,0xb3,0x80,0xb0,0xaf,0xae]),
        0xb4=>(0xeee,[0x83,0xac,0xab,0xaa,0x82,0xa8,0xa7,0xa6,0x81,0x99,0x98,0x97,0x80,0x96,0x95,0x94]),
        0xb5=>(0xffff,[0xad,0xac,0xab,0xaa,0xa9,0xa8,0xa7,0xa6,0xb7,0xb6,0xb4,0xb3,0xb2,0xb0,0xaf,0xae]),
        0xb8=>(0x7ff,[0xad,0xac,0xab,0xaa,0xa9,0xa8,0xa7,0xa6,0xa5,0xa4,0xa3,0xa2,0xa1,0xa0,0x9c,0x9b]),
        0xcc=>(0xeff,[0xad,0xac,0xab,0xaa,0xa9,0xa8,0xa7,0xa6,0x9a,0x99,0x98,0x97,0x9b,0x96,0x95,0x94]),
        _=>return false,
    };let i=row*4+col;mask&(1<<i)!=0&&recipe[i]==glyph
}
#[cfg(test)]mod tests{use super::*;#[test]fn limestone_is_not_rail_or_forest(){assert!(winona_retaining(0xa4,1,0,0xbb));assert!(!winona_retaining(0xa4,0,0,0xbf));assert!(!winona_retaining(0x80,1,0,0x9e));assert!(!winona_retaining(0xae,0,0,0x83));}}

/// Match a single native glyph of the farmstead, sales house, municipal
/// tower or logging monument. Require the entire drawing before claiming it.
pub fn outdoor_landmark(map:&str,bank:&str,x:i32,y:i32,block:u16,row:usize,col:usize,glyph:u16)->bool {
    if row>=4||col>=4||row!=y.rem_euclid(4)as usize||col!=x.rem_euclid(4)as usize{return false;}
    let recipe:[u16;16]=match(map,bank){
        ("MnR01C00R00","mn_outdoor_johto_stairs") if (88..100).contains(&x)&&(8..24).contains(&y)=>{
            let b=[0xb5,0xb0,0xb0,0xb1,0xa6,0xa5,0xa5,0xa6,0xb2,0xb0,0xb5,0x8e][((y-8)/4*3+(x-88)/4)as usize];
            if b!=block{return false;}
            match block{
                0x8e=>[0xe5,0xe4,0xd5,0xd4,0xe3,0xe2,0xd3,0xd2,0xe1,0xe0,0xd1,0xd0,0xd7,0xd6,0xcd,0xcc],
                0xa5=>[0xcb,0xc9,0xcb,0xca,0xc8,0x9f,0xc8,0x9f,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                0xa6=>[0xcb,0xca,0xcb,0xc9,0xc8,0x9f,0xc8,0x9f,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                0xb0=>[0x9e,0x9d,0xcb,0xc9,0xcb,0xca,0xc8,0x9f,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                0xb1=>[0xcb,0xca,0x9e,0x9d,0xc8,0x9f,0xcb,0xc9,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                0xb2=>[0x9e,0x9d,0x9e,0x9d,0xcb,0xc9,0xcb,0xca,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                0xb5=>[0x9e,0x9d,0x9e,0x9d,0xcb,0xca,0xcb,0xc9,0xc8,0x9f,0xc8,0x9f,0x9e,0x9d,0x9e,0x9d],
                _=>return false,
            }
        }
        ("MnR02C00R00", "mn_prairie_kanto")
            if (100..112).contains(&x) && (60..68).contains(&y) =>
        {
            let slot = ((y - 60) / 4 * 3 + (x - 100) / 4) as usize;
            if block != [0x20, 0x54, 0x21, 0x37, 0x3a, 0x7e][slot] {
                return false;
            }
            match block {
                0x20 => [0x4c,0x4e,0x4e,0x4e,0x5a,0x5e,0x5e,0x5e,0x5a,0x5e,0x5e,0x5e,0x5c,0x5f,0x5f,0x5f],
                0x54 => [0x4e,0x4e,0x4e,0x4e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5f,0x5f,0x5f,0x5f],
                0x21 => [0x4e,0x4e,0x4e,0x4d,0x5e,0x5e,0x5e,0x5a,0x5e,0x5e,0x5e,0x5a,0x5f,0x5f,0x5f,0x5d],
                0x37 => [0x0f,0x32,0x0a,0x0a,0x0f,0x4b,0x4b,0x4b,0x0f,0x4b,0x4b,0x4b,0x1d,0x1a,0x1a,0x1a],
                0x3a => [0x32,0x4b,0x4b,0x32,0x4b,0x4b,0x4b,0x4b,0x0b,0x0c,0x0a,0x0a,0x1b,0x1c,0x1a,0x1a],
                0x7e => [0x32,0x0a,0x32,0x1f,0x4b,0x4b,0x4b,0x1f,0x4b,0x4b,0x4b,0x1f,0x1a,0x1a,0x1a,0x3c],
                _ => return false,
            }
        }
        ("MnBrainerd", "mn_outdoor_johto_stairs" | "johto" | "forest")
            if (108..116).contains(&x) && (64..76).contains(&y) && block == 5 =>
        {
            [0x1e,0x1f,0x1e,0x1f,0x2e,0x2f,0x2e,0x2f,0x2e,0x2f,0x2e,0x2f,0x3e,0x3f,0x3e,0x3f]
        }
        ("MnBemidji","mn_winter_bemidji") if (32..48).contains(&x)&&(60..72).contains(&y)&&block==5=>[0xe3,0xe4,0xe3,0xe4,0xe5,0xe6,0xe5,0xe6,0xe5,0xe6,0xe5,0xe6,0xe7,0xe8,0xe7,0xe8],
        _=>return false,
    };recipe[row*4+col]==glyph
}
#[cfg(test)]mod landmark_tests{use super::*;#[test]fn actual_donor_wall_plots_are_not_global_forest_aliases(){
    assert!(outdoor_landmark("MnR01C00R00","mn_outdoor_johto_stairs",88,8,0xb5,0,0,0x9e));
    assert!(!outdoor_landmark("MnR01C00R00","mn_outdoor_johto_stairs",84,8,0xb5,0,0,0x9e));
    let shop = |x, block, glyph| outdoor_landmark(
        "MnR02C00R00", "mn_prairie_kanto", x, 67, block, 3, 3, glyph,
    );
    assert!(shop(111, 0x7e, 0x3c));
    assert!(!shop(111, 0x21, 0x3c));
    assert!(!shop(111, 0x7e, 0x1a));
    assert!(!shop(115, 0x7e, 0x3c));
    assert!(outdoor_landmark("MnBrainerd", "mn_outdoor_johto_stairs", 115, 75, 5, 3, 3, 0x3f));
    assert!(!outdoor_landmark("MnBrainerd", "mn_outdoor_johto_stairs", 115, 75, 5, 3, 3, 0xe8));
    assert!(outdoor_landmark("MnBemidji","mn_winter_bemidji",32,60,5,0,0,0xe3));
    assert!(!outdoor_landmark("MnBemidji","mn_winter_bemidji",32,56,5,0,0,0xe3));
}}

/// Ely's entire native 36-WATER basin is a 3x3 metatile rectangle. The
/// shared bank painter rounds only sub-tile shoreline pixels: all native
/// movement-cell centres remain wet or ice, including legal rod openings.
pub fn ely_pond_glyph(x:i32,y:i32,block:u16,glyph:u16)->bool {
    let (bx,by)=(x.div_euclid(4),y.div_euclid(4));
    let raw=match (bx,by) {
        (3,4)=>0x1d,(4,4)=>0x78,(5,4)=>0x1e,
        (3,5|6)=>0x65,(4,5|6)=>0x43,(5,5|6)=>0x64,
        _=>return false,
    };
    if block!=raw {return false}
    let (sx,sy)=(x.rem_euclid(4),y.rem_euclid(4));
    let expected=match raw {
        0x1d if sx==0||sy==0=>0x33,0x78 if sy==0=>0x31,
        0x1e if sy==0=>0x33,0x1e|0x64 if sx==3=>0x54,
        0x65 if sx==0=>0x33,_=>0x14,
    };
    expected==glyph
}

/// Positive is shallow/open water, or ice. Negative is the exposed bank.
/// The coarse natural shoreline is tied to native map pixels (x=96..192,
/// y=128..224), never screen position or incidental climate palette.
pub fn ely_pond_depth(x:f32,y:f32)->f32 {
    let (x,y)=(x-144.,y-176.);
    let (a,b)=(x.abs()-36.,y.abs()-36.);
    let d=(a.max(0.).powi(2)+b.max(0.).powi(2)).sqrt()+a.max(b).min(0.)-12.;
    -d-(1.8+0.9*(x*0.21+y*0.09).sin()+0.6*(x*0.13-y*0.18).cos())
}

#[cfg(test)]
#[test]
fn ely_native_pond_retains_every_cast_or_movement_centre() {
    let mut dry=0;
    for y in 128..224 {for x in 96..192 {if ely_pond_depth(x as f32+0.5,y as f32+0.5)<=0.{dry+=1;}}}
    assert!(dry>500&&dry<1400);
    for y in 8..=13 {for x in 6..=11 {
        assert!(ely_pond_depth(x as f32*16.+8.,y as f32*16.+8.)>2.);
    }}
    assert!(ely_pond_glyph(12,16,0x1d,0x33));
    assert!(!ely_pond_glyph(12,16,0x1d,0x14));
    assert!(!ely_pond_glyph(12,28,0x1d,0x33));
}

/// Actual exposed Root/Headwaters crossing post pairs and four detached
/// public piers in the native 624fbea2 Guide. The bridge centre remains its
/// original road/dirt; the separate south WATER courses are never claimed.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NorthTimber {PostCap,PostBody,Pier}

pub fn north_timber_recipe(role:NorthTimber,block:u16)->Option<[u8;16]> {
    use NorthTimber::*;
    Some(match (role,block) {
        (PostCap|PostBody,0x82)=>[0x20,0x20,0x20,0x20,0x30,0x30,0x30,0x30,6,6,6,6,6,6,6,6],
        (PostCap|PostBody,0x81)=>[6,6,6,6,6,6,6,6,0x20,0x20,0x20,0x20,0x30,0x30,0x30,0x30],
        (Pier,0x83|0x92)=>[0xc5,0xc4,0xc4,0xc4,0xc0,0xc1,0xc2,0xc3,0xce,0xcf,0xce,0xcf,0xc7,0xc6,0xc6,0xc6],
        (Pier,0x84|0x91)=>[0xc4,0xc4,0xc4,0xc4,0xc0,0xc1,0xc2,0xc3,0xce,0xcf,0xce,0xcf,0xc6,0xc6,0xc6,0xc6],
        _=>return None,
    })
}
/// An exposed fishing pier, in native metatile coordinates.
#[derive(Clone, Copy)]
pub struct FishingPier {
    /// Shore and lake ends of the continuous deck, respectively.
    pub shore: i32,
    pub end: i32,
    /// Northern edge of the four-glyph walk.
    pub row: i32,
    cap: u16,
    boards: u16,
}

/// Identify the authored deck shared by the map and the edge fittings.
pub fn fishing_pier(map: &str, bank: &str) -> Option<FishingPier> {
    let (shore, end, row, cap, boards) = match (map, bank) {
        ("MnR01C00R00", "mn_outdoor_johto_stairs") => (9, 6, 17, 0x83, 0x84),
        ("MnR05C00R01", "mn_outdoor_headwaters_stairs") => (25, 30, 20, 0x91, 0x91),
        ("MnR06C00R00", "mn_outdoor_headwaters_stairs") => (18, 15, 21, 0x92, 0x91),
        ("MnR07C00R00", "mn_outdoor_headwaters_stairs") => (16, 20, 7, 0x91, 0x91),
        _ => return None,
    };
    Some(FishingPier { shore, end, row, cap, boards })
}

impl FishingPier {
    /// The outermost visual cell, and the sign of the lake-facing normal.
    pub fn tip(self) -> (i32, i32) {
        let dir = (self.end - self.shore).signum();
        (self.end * 4 + if dir > 0 { 3 } else { 0 }, dir)
    }
}

/// Identify the complete causeway panels, including their path or water
/// underlay. Only the individual post glyphs are themselves physical timber.
pub fn causeway_panel(map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
    let (left, right, north, south) = match (map, bank) {
        ("MnR03C00R00", "mn_outdoor_headwaters_stairs") => (9, 12, 13, 15),
        ("MnR03C00R01", "mn_headwaters") => (14, 17, 2, 4),
        ("MnR06C00R01", "mn_headwaters") => (13, 18, 8, 10),
        ("MnR07C00R00", "mn_outdoor_headwaters_stairs") => (12, 21, 18, 19),
        ("MnR07C00R01", "mn_headwaters") => (13, 21, 9, 11),
        _ => return false,
    };
    if !(left..=right).contains(&x.div_euclid(4)) {
        return false;
    }
    let row = y.div_euclid(4);
    let line = y.rem_euclid(4);
    if row == south + 1 && block == 0x80 {
        return glyph == if line == 0 { 0x21 } else { 0x14 };
    }
    if !((row == north && block == 0x82) || (row == south && block == 0x81)) {
        return false;
    }
    north_timber_recipe(NorthTimber::PostCap, block).is_some_and(|panel| {
        u16::from(panel[(line * 4 + x.rem_euclid(4)) as usize]) == glyph
    })
}

/// Select a single authored timber cell without including nearby water or paths.
pub fn north_timber_source(
    map: &str,
    bank: &str,
    x: i32,
    y: i32,
    block: u16,
    glyph: u16,
) -> Option<NorthTimber> {
    let (bx, by) = (x.div_euclid(4), y.div_euclid(4));
    if let Some(p) = fishing_pier(map, bank)
        && by == p.row
        && (p.shore.min(p.end)..=p.shore.max(p.end)).contains(&bx)
        && block == if bx == p.end { p.cap } else { p.boards }
    {
        let deck = north_timber_recipe(NorthTimber::Pier, block)?;
        let at = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        return (u16::from(deck[at]) == glyph).then_some(NorthTimber::Pier);
    }
    if !causeway_panel(map, bank, x, y, block, glyph) {
        return None;
    }
    match glyph {
        0x20 => Some(NorthTimber::PostCap),
        0x30 => Some(NorthTimber::PostBody),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn north_timber_claims_exact_pier_and_post_not_water_or_road() {
    use NorthTimber::*;
    assert_eq!(north_timber_source("MnR07C00R00","mn_outdoor_headwaters_stairs",48,72,0x82,0x20),Some(PostCap));
    assert_eq!(north_timber_source("MnR07C00R00","mn_outdoor_headwaters_stairs",48,73,0x82,0x30),Some(PostBody));
    assert_eq!(north_timber_source("MnR07C00R00","mn_outdoor_headwaters_stairs",48,74,0x82,6),None);
    assert_eq!(north_timber_source("MnR07C00R00","mn_outdoor_headwaters_stairs",48,80,0x80,0x21),None);
    assert_eq!(north_timber_source("MnR01C00R00","mn_outdoor_johto_stairs",28,70,0x84,0xce),Some(Pier));
    assert_eq!(north_timber_source("MnR01C00R00","mn_outdoor_johto_stairs",28,70,0x84,0x14),None);
    assert_eq!(north_timber_source("MnR01C00R00","mn_outdoor_johto_stairs",28,74,0x84,0xce),None);
}

#[cfg(test)]
#[test]
fn north_timber_receipt_counts_every_authored_glyph() {
    use NorthTimber::*;
    let sites = [
        ("MnR01C00R00","mn_outdoor_johto_stairs",6,9,17,17),
        ("MnR05C00R01","mn_outdoor_headwaters_stairs",25,30,20,20),
        ("MnR06C00R00","mn_outdoor_headwaters_stairs",15,18,21,21),
        ("MnR07C00R00","mn_outdoor_headwaters_stairs",16,20,7,7),
        ("MnR03C00R00","mn_outdoor_headwaters_stairs",9,12,13,15),
        ("MnR03C00R01","mn_headwaters",14,17,2,4),
        ("MnR06C00R01","mn_headwaters",13,18,8,10),
        ("MnR07C00R00","mn_outdoor_headwaters_stairs",12,21,18,19),
        ("MnR07C00R01","mn_headwaters",13,21,9,11),
    ];
    let mut counts=[0;3];
    for (map,bank,left,right,north,south) in sites {
        for by in north..=south {for bx in left..=right {
            for block in [0x81,0x82,0x83,0x84,0x91,0x92] {
                let recipe=north_timber_recipe(if block<=0x82{PostCap}else{Pier},block).unwrap();
                for (i,glyph) in recipe.into_iter().enumerate() {
                    let role=north_timber_source(map,bank,bx*4+(i%4) as i32,by*4+(i/4) as i32,block,glyph.into());
                    if let Some(role)=role {counts[match role {PostCap=>0,PostBody=>1,Pier=>2}]+=1;}
                }
            }
        }}
    }
    assert_eq!(counts,[264,264,304]);
}

/// Exact native Marais shore-gate central shelter. The two 0e/0b side
/// warp-carpet lanes and their ordinary floor neighbours are never owned.
pub fn cedar_shore_gate_source(map:&str,bank:&str,x:i32,y:i32,block:u16,glyph:u16)->bool {
    if map!="MnMaraisCedarApproach"||bank!="mn_mothlight_exterior"{return false;}
    let recipe=match (x.div_euclid(4),y.div_euclid(4),block) {
        (10,6,8)=>[9,10,10,10,11,12,12,12,11,12,12,12,13,14,14,14],
        (11,6,9)=>[10,10,10,15,12,12,12,16,12,12,12,16,14,14,14,17],
        (10,7,0x10)=>[19,20,20,20,19,21,21,20,19,20,20,20,22,23,23,23],
        (11,7,0x11)=>[20,20,20,24,20,21,21,24,20,20,20,24,23,23,23,25],
        _=>return false,
    };recipe[(y.rem_euclid(4)*4+x.rem_euclid(4))as usize]==glyph
}

#[cfg(test)]
#[test]
fn cedar_gate_never_claims_warp_carpet_or_other_houses() {
    assert!(cedar_shore_gate_source("MnMaraisCedarApproach","mn_mothlight_exterior",40,24,8,9));
    assert!(cedar_shore_gate_source("MnMaraisCedarApproach","mn_mothlight_exterior",47,31,0x11,25));
    assert!(!cedar_shore_gate_source("MnMaraisCedarApproach","mn_mothlight_exterior",36,28,0x0e,1));
    assert!(!cedar_shore_gate_source("MnMaraisCedarApproach","mn_mothlight_exterior",48,28,0x0b,18));
    assert!(!cedar_shore_gate_source("MnMaraisCedarApproach","mn_mothlight_exterior",40,24,8,18));
}

/// Private bridge and compact headbutt crowns own their exact native drawing,
/// not an unrelated byte-matching boundary stake or canonical forest donor.
/// Coordinates are source-local 8px glyphs (not movement cells).
pub fn causeway_native_source(map:&str,bank:&str,x:i32,y:i32,block:u16,glyph:u16)->bool {
    let i=(y.rem_euclid(4)*4+x.rem_euclid(4)) as usize;
    let recipe=match (map,bank) {
        // Preserve both halves of the Young Mississippi boardwalk.
        // One donor sheet otherwise replaces only the southern course,
        // separating its cap posts from the rest of the deck.
        ("MnR14C00R00", "mn_itasca_thaw") if (84..108).contains(&x) && (72..80).contains(&y) => {
            if y < 76 && block == 0xd7 {
                [32,32,32,32,48,48,48,48,6,6,6,6,6,6,6,6]
            } else if y >= 76 && block == 0xd6 {
                [6,6,6,6,6,6,6,6,32,32,32,32,48,48,48,48]
            } else {
                return false;
            }
        }
        ("MnR20C00R00","mn_winter_tamarack") if (76..100).contains(&x)&&(80..88).contains(&y) => {
            let expected=if y<84{0x82}else{0x81};
            if block!=expected{return false;}
            if y<84 {[32,32,32,32,48,48,48,48,6,6,6,6,6,6,6,6]}
            else {[6,6,6,6,6,6,6,6,32,32,32,32,48,48,48,48]}
        }
        ("MnStCloud","mn_outdoor_modern_stairs_glacier_rail") if (44..52).contains(&x)&&(32..44).contains(&y)=>{
            if block!=if x<48{0x44}else{0x46}{return false;}
            return glyph==if x==44||x==51{74}else{6};
        }
        ("MnR20C00R00","mn_winter_tamarack") => match (x.div_euclid(4),y.div_euclid(4),block) {
            (2,18,0x5d)|(25,20,0x5d)=>[230,231,230,231,234,235,234,235,228,228,228,228,228,228,228,228],
            (3,18,0x61)=>[230,231,230,231,234,235,234,235,230,231,230,231,234,235,234,235],
            _=>return false,
        },
        _=>return false,
    }; glyph==recipe[i]
}

#[cfg(test)]
#[test]
fn causeway_receipt_claims_only_exact_native_glyphs() {
    let a=causeway_native_source;
    assert!(a("MnR20C00R00","mn_winter_tamarack",80,86,0x81,32));
    assert!(a("MnR20C00R00","mn_winter_tamarack",100,81,0x5d,234));
    assert!(a("MnR20C00R00","mn_winter_tamarack",100,82,0x5d,228));
    assert!(a("MnStCloud","mn_outdoor_modern_stairs_glacier_rail",44,32,0x44,74));
    assert!(!a("MnR20C00R00","mn_winter_tamarack",80,86,0x81,20));
    assert!(!a("MnR20C00R00","mn_winter_tamarack",104,80,0x5d,230));
    assert!(!a("MnStCloud","mn_outdoor_modern_stairs_glacier_rail",43,32,0x44,74));
    assert!(!a("MnR20C00R01","mn_winter_tamarack",80,86,0x81,32));
}

/// Native Minneapolis closed backdrop roof groups. The raw $05 is a WALL
/// collision donor, not a forest inside these four verified compounds.
pub const METRO_ROOF_LOTS:[(i32,i32,i32,i32);4]=[(6,0,9,3),(22,0,26,3),(26,0,31,2),(36,0,40,3)];
pub const METRO_ROOF_DRAWING:[u8;16]=[30,31,30,31,19,21,19,21,19,21,19,21,62,63,62,63];
pub fn metro_roof_lot(x:i32,y:i32)->Option<(i32,i32,i32,i32)> {
    METRO_ROOF_LOTS.into_iter().find(|&(l,t,r,b)|(l..r).contains(&x)&&(t..b).contains(&y))
}
pub fn metro_roof_source(map:&str,bank:&str,x:i32,y:i32,block:u16,glyph:u16)->bool {
    map=="MnMinneapolis"&&bank=="mn_minneapolis_city"&&block==5&&metro_roof_lot(x.div_euclid(4),y.div_euclid(4)).is_some()
        &&u16::from(METRO_ROOF_DRAWING[(y.rem_euclid(4)*4+x.rem_euclid(4))as usize])==glyph
}
#[cfg(test)]
#[test]
fn four_metro_roofs_own_only_actual_blocked_drawing() {
    let mut count=0;
    for y in 0..128 {for x in 0..160 {
        let g=METRO_ROOF_DRAWING[(y%4*4+x%4)as usize];
        if metro_roof_source("MnMinneapolis","mn_minneapolis_city",x,y,5,g.into()) {count+=1;}
        assert!(!metro_roof_source("MnMinneapolis","mn_minneapolis_city",x,y,5,255));
    }}
    assert_eq!(count,688);
    assert!(!metro_roof_source("MnMinneapolis","mn_minneapolis_city",23,0,5,31));
    assert!(!metro_roof_source("MnStPaul","mn_minneapolis_city",24,0,5,30));
}


// Three native Winona canal boulder platforms at block column 13, rows
// 6..8. All source quadrants are WALL; the Johto projection keeps the
// identical legacy 0a recipe. Water, masonry, and other cliff plots are
// not this exposed winter stone.
pub fn winona_canal_rock(map:&str,bank:&str,x:i32,y:i32,block:u16,row:usize,col:usize,glyph:u16)->bool{
    if map!="MnWinona"||!matches!(bank,"johto_glacier_rail"|"johto"|"johto_modern")
        ||!(52..56).contains(&x)||!(24..36).contains(&y)||block!=0x0a
        ||row!=y.rem_euclid(4)as usize||col!=x.rem_euclid(4)as usize {return false;}
    [0x2b,0x2c,0x2c,0x2d,0x3b,0x3c,0x3c,0x3d,0x3b,0x3c,0x3c,0x3d,0x4b,0x4c,0x4c,0x4d][row*4+col]==glyph
}
#[cfg(test)]mod winona_canal_tests{
    use super::*;
    #[test]fn actual_three_canal_platforms_are_exact_walls_not_water_or_neighboring_retaining_course(){
        let recipe=[0x2b,0x2c,0x2c,0x2d,0x3b,0x3c,0x3c,0x3d,0x3b,0x3c,0x3c,0x3d,0x4b,0x4c,0x4c,0x4d];
        let mut count=0;
        for y in 24..36{for x in 52..56{
            let r=y%4;let c=x%4;let g=recipe[(r*4+c)as usize];
            assert!(winona_canal_rock("MnWinona","johto_glacier_rail",x,y,10,r as usize,c as usize,g));
            assert!(winona_canal_rock("MnWinona","johto",x,y,10,r as usize,c as usize,g));
            assert!(!winona_canal_rock("MnWinona","johto",x,y,0x35,r as usize,c as usize,g));
            assert!(!winona_canal_rock("MnRochester","johto",x,y,10,r as usize,c as usize,g));
            assert!(!winona_canal_rock("MnWinona","johto",x-4,y,10,r as usize,c as usize,g));
            count+=1;
        }}
        assert_eq!(count,48);
    }
}
