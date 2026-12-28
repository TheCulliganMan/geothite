//! Seasonal taxonomy is selected before weather. The original prairie
//! painter chooses clear oak/maple by this movement-square hash; both views
//! can render the same native crown without independently inventing species.
#[path="tree_seasons/shiner.rs"]
pub mod shiner;
#[path="tree_seasons/route19.rs"]
pub mod route19;
#[path="tree_seasons/route3_north.rs"]
pub mod route3_north;
#[path="tree_seasons/metro_south.rs"]
pub mod metro_south;
#[path="tree_seasons/moorhead.rs"]
pub mod moorhead;
#[path="tree_seasons/boundary.rs"]
pub mod boundary;
#[path="tree_seasons/winona.rs"]
pub mod winona;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrchardTree { Oak, Maple }

/// Exact original classic/Guide movement-square variation, independent of
/// camera, snow, day/night and terrain projection.
pub fn orchard(x:i32,y:i32)->OrchardTree {
    let n=(x as u32).wrapping_mul(0x9e37_79b9)^(y as u32).wrapping_mul(0x85eb_ca6b);
    let seed=(n^(n>>16)).wrapping_mul(0x7feb_352d)>>16;
    if seed&2==0 {OrchardTree::Oak}else{OrchardTree::Maple}
}

/// Exact original source half-crown taxonomy in the north gate and both
/// linked Route 3 approaches. A 2x4 source-glyph half contains two coarse
/// classic movement-square crowns but one rooted dimensional tree. Both
/// views retain the authenticated conifer/hardwood family at this anchor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindbreakTree { Spruce, Cedar, Oak, Maple }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Windbreak { pub raw_block:u16, pub tree:WindbreakTree }
const MANKATO: &[([i32;2],u16)] = &[
    ([16, 0], 0x05),
    ([18, 0], 0x05),
    ([20, 0], 0x05),
    ([22, 0], 0x05),
    ([24, 0], 0x05),
    ([26, 0], 0x05),
    ([28, 0], 0x05),
    ([30, 0], 0x05),
    ([32, 0], 0x05),
    ([34, 0], 0x05),
    ([36, 0], 0x05),
    ([38, 0], 0x05),
    ([40, 0], 0x05),
    ([42, 0], 0x05),
    ([44, 0], 0x05),
    ([46, 0], 0x05),
    ([52, 0], 0x05),
    ([54, 0], 0x05),
    ([56, 0], 0x05),
    ([58, 0], 0x05),
    ([60, 0], 0x05),
    ([62, 0], 0x05),
    ([64, 0], 0x05),
    ([66, 0], 0x05),
    ([68, 0], 0x05),
    ([70, 0], 0x05),
    ([72, 0], 0x05),
    ([74, 0], 0x05),
    ([76, 0], 0x05),
    ([78, 0], 0x05),
    ([80, 0], 0x05),
    ([82, 0], 0x05),
    ([24, 4], 0x05),
    ([26, 4], 0x05),
    ([28, 4], 0x05),
    ([30, 4], 0x05),
    ([40, 4], 0x05),
    ([42, 4], 0x05),
    ([44, 4], 0x05),
    ([46, 4], 0x05),
    ([52, 4], 0x05),
    ([54, 4], 0x05),
    ([80, 4], 0x05),
    ([82, 4], 0x05),
    ([44, 8], 0x05),
    ([46, 8], 0x05),
    ([80, 8], 0x05),
    ([82, 8], 0x05),
];
const ROUTE3: &[([i32;2],u16)] = &[
    ([0, 0], 0xc1),
    ([2, 0], 0xc1),
    ([4, 0], 0xac),
    ([6, 0], 0xac),
    ([8, 0], 0xc4),
    ([10, 0], 0xc4),
    ([14, 0], 0xbe),
    ([18, 0], 0xbb),
    ([20, 0], 0xac),
    ([22, 0], 0xac),
    ([24, 0], 0xbc),
    ([26, 0], 0xbc),
    ([30, 0], 0xbe),
    ([38, 0], 0xba),
    ([66, 0], 0xbb),
    ([70, 0], 0xae),
    ([0, 4], 0xbc),
    ([2, 4], 0xbc),
    ([4, 4], 0xc4),
    ([6, 4], 0xc4),
    ([8, 4], 0xc1),
    ([10, 4], 0xc1),
    ([22, 4], 0xbe),
    ([24, 4], 0xc5),
    ([26, 4], 0xc5),
    ([2, 8], 0xae),
    ([2, 12], 0xae),
    ([2, 16], 0xbb),
    ([0, 20], 0xbc),
    ([2, 20], 0xbc),
    ([76, 20], 0xc5),
    ([78, 20], 0xc5),
    ([80, 20], 0xc2),
    ([82, 20], 0xc2),
    ([0, 24], 0xc1),
    ([2, 24], 0xc1),
    ([48, 24], 0xbc),
    ([50, 24], 0xbc),
    ([78, 24], 0xba),
    ([80, 24], 0xc2),
    ([82, 24], 0xc2),
    ([2, 28], 0xae),
    ([6, 28], 0xbe),
    ([8, 28], 0xc8),
    ([10, 28], 0xc8),
    ([14, 28], 0xbe),
    ([16, 28], 0xc2),
    ([18, 28], 0xc2),
    ([20, 28], 0xac),
    ([22, 28], 0xac),
    ([24, 28], 0xc1),
    ([26, 28], 0xc1),
    ([28, 28], 0xac),
    ([30, 28], 0xac),
    ([32, 28], 0xc2),
    ([34, 28], 0xc2),
    ([42, 28], 0xbe),
    ([44, 28], 0xc1),
    ([46, 28], 0xc1),
    ([48, 28], 0xbc),
    ([50, 28], 0xbc),
    ([52, 28], 0xad),
    ([54, 28], 0xad),
    ([72, 28], 0xac),
    ([74, 28], 0xac),
    ([76, 28], 0xc5),
    ([78, 28], 0xc5),
    ([80, 28], 0xc2),
    ([82, 28], 0xc2),
];
const ROUTE3_HARDWOOD: &[([i32;2],u16)] = &[
    ([12, 0], 0xbe),
    ([16, 0], 0xbb),
    ([28, 0], 0xbe),
    ([36, 0], 0xba),
    ([64, 0], 0xbb),
    ([68, 0], 0xae),
    ([20, 4], 0xbe),
    ([0, 8], 0xae),
    ([0, 12], 0xae),
    ([0, 16], 0xbb),
    ([76, 24], 0xba),
    ([0, 28], 0xae),
    ([4, 28], 0xbe),
    ([12, 28], 0xbe),
    ([40, 28], 0xbe),
];
const ROUTE3_NORTH_PINE: &[([i32;2],u16)] = &[
    ([0, 64], 0xc5),
    ([2, 64], 0xc5),
    ([6, 64], 0xe8),
    ([90, 64], 0xe7),
    ([92, 64], 0xef),
    ([94, 64], 0xef),
    ([0, 68], 0xc5),
    ([2, 68], 0xc5),
    ([4, 68], 0xf4),
    ([6, 68], 0xf4),
    ([34, 68], 0xe7),
    ([88, 68], 0xec),
    ([90, 68], 0xec),
    ([92, 68], 0xf4),
    ([94, 68], 0xf4),
    ([0, 72], 0xea),
    ([2, 72], 0xea),
    ([32, 72], 0xf0),
    ([34, 72], 0xf0),
    ([88, 72], 0xea),
    ([90, 72], 0xea),
    ([92, 72], 0xf0),
    ([94, 72], 0xf0),
    ([2, 76], 0xe6),
    ([32, 76], 0xea),
    ([34, 76], 0xea),
    ([88, 76], 0xef),
    ([90, 76], 0xef),
    ([94, 76], 0xe6),
    ([2, 80], 0xe6),
    ([34, 80], 0xe7),
    ([90, 80], 0xc6),
    ([92, 80], 0xf4),
    ([94, 80], 0xf4),
    ([2, 84], 0xc6),
    ([32, 84], 0xee),
    ([34, 84], 0xee),
    ([84, 84], 0xc5),
    ([86, 84], 0xc5),
    ([88, 84], 0xc5),
    ([90, 84], 0xc5),
    ([92, 84], 0xef),
    ([94, 84], 0xef),
    ([0, 88], 0xf0),
    ([2, 88], 0xf0),
    ([4, 88], 0xf4),
    ([6, 88], 0xf4),
    ([34, 88], 0xe8),
    ([86, 88], 0xe6),
    ([88, 88], 0xea),
    ([90, 88], 0xea),
    ([92, 88], 0xec),
    ([94, 88], 0xec),
    ([0, 92], 0xec),
    ([2, 92], 0xec),
    ([4, 92], 0xec),
    ([6, 92], 0xec),
    ([8, 92], 0xef),
    ([10, 92], 0xef),
    ([12, 92], 0xc4),
    ([14, 92], 0xc4),
    ([16, 92], 0xc4),
    ([18, 92], 0xc4),
    ([22, 92], 0xe6),
    ([26, 92], 0xc6),
    ([30, 92], 0xe7),
    ([34, 92], 0xc6),
    ([38, 92], 0xe6),
    ([64, 92], 0xf0),
    ([66, 92], 0xf0),
    ([68, 92], 0xc4),
    ([70, 92], 0xc4),
    ([84, 92], 0xc5),
    ([86, 92], 0xc5),
    ([88, 92], 0xef),
    ([90, 92], 0xef),
    ([94, 92], 0xe6),
];
const ROUTE3_NORTH_HARDWOOD: &[([i32;2],u16)] = &[
    ([4, 64], 0xe8),
    ([88, 64], 0xe7),
    ([32, 68], 0xe7),
    ([0, 76], 0xe6),
    ([92, 76], 0xe6),
    ([0, 80], 0xe6),
    ([32, 80], 0xe7),
    ([88, 80], 0xc6),
    ([0, 84], 0xc6),
    ([32, 88], 0xe8),
    ([84, 88], 0xe6),
    ([20, 92], 0xe6),
    ([24, 92], 0xc6),
    ([28, 92], 0xe7),
    ([32, 92], 0xc6),
    ([36, 92], 0xe6),
    ([92, 92], 0xe6),
];

// West Rochester's actual stock-modern pine bank, including the southwest
// halo visible from the east end of Route 2. Raw 05 is an evergreen pair;
// mixed hardwoods, city roofs and all other civic trees remain outside.
const ROCHESTER_WEST:&[([i32;2],u16)]=&[
    ([0,0],0x05),
    ([2,0],0x05),
    ([4,0],0x05),
    ([6,0],0x05),
    ([8,0],0x05),
    ([10,0],0x05),
    ([12,0],0x05),
    ([14,0],0x05),
    ([16,0],0x05),
    ([18,0],0x05),
    ([0,4],0x05),
    ([2,4],0x05),
    ([4,4],0x05),
    ([6,4],0x05),
    ([0,8],0x05),
    ([2,8],0x05),
    ([4,8],0x05),
    ([6,8],0x05),
    ([0,12],0x05),
    ([2,12],0x05),
    ([0,16],0x05),
    ([2,16],0x05),
    ([4,16],0x05),
    ([6,16],0x05),
    ([0,20],0x05),
    ([2,20],0x05),
    ([0,24],0x05),
    ([2,24],0x05),
    ([4,24],0x05),
    ([6,24],0x05),
    ([0,28],0x05),
    ([2,28],0x05),
    ([4,28],0x05),
    ([6,28],0x05),
    ([0,32],0x05),
    ([2,32],0x05),
    ([4,32],0x05),
    ([6,32],0x05),
    ([0,40],0x05),
    ([2,40],0x05),
    ([4,40],0x05),
    ([6,40],0x05),
    ([8,40],0x05),
    ([10,40],0x05),
    ([0,44],0x05),
    ([2,44],0x05),
    ([4,44],0x05),
    ([6,44],0x05),
    ([8,44],0x05),
    ([10,44],0x05),
    ([0,48],0x05),
    ([2,48],0x05),
    ([4,48],0x05),
    ([6,48],0x05),
    ([8,48],0x05),
    ([10,48],0x05),
    ([0,52],0x05),
    ([2,52],0x05),
    ([4,52],0x05),
    ([6,52],0x05),
    ([8,52],0x05),
    ([10,52],0x05),
    ([0,56],0x05),
    ([2,56],0x05),
    ([4,56],0x05),
    ([6,56],0x05),
    ([8,56],0x05),
    ([10,56],0x05),
    ([12,56],0x05),
    ([14,56],0x05),
    ([0,60],0x05),
    ([2,60],0x05),
    ([4,60],0x05),
    ([6,60],0x05),
    ([8,60],0x05),
    ([10,60],0x05),
    ([12,60],0x05),
    ([14,60],0x05),
    ([16,60],0x05),
    ([18,60],0x05),
];
/// Shared presentation-only blend weight across the actual Route2 east /
/// Rochester west connection. Inputs are 8px source glyph coordinates in
/// Route2's chart; Rochester local transforms by (+120,-8). The boundary
/// is x=120, with native overlap y=0..56. Vary depth gently along the shore
/// of the woodland instead of drawing a straight second-colored strip.
pub fn rochester_seam_weight(world_x:f32,world_y:f32)->f32 {
    let ripple=(world_y.rem_euclid(32.)-16.).abs()/16.;
    let depth=18.+8.*ripple;
    let h=(1.-(world_x-120.).abs()/depth).clamp(0.,1.);
    let outside=(-world_y).max(world_y-56.).max(0.);
    let v=(1.-outside/8.).clamp(0.,1.);
    let smooth=|t:f32|t*t*(3.-2.*t);
    smooth(h)*smooth(v)
}

/// Coordinates are the top-left glyph of a complete, source-proved 2x4
/// crown. The caller still owns actual tile/collision provenance; this table
/// only supplies the species and raw preimage, never a collision or placement.
pub fn native_windbreak(map:&str,p:[i32;2])->Option<Windbreak> {
    let (conifers,hardwoods)=match map {
        "MnMankato"=>(MANKATO,&[][..]),
        "MnRochester"=>(ROCHESTER_WEST,&[][..]),
        "MnR03C00R01"=>(ROUTE3,ROUTE3_HARDWOOD),
        "MnR03C00R00"=>(ROUTE3_NORTH_PINE,ROUTE3_NORTH_HARDWOOD),
        _=>return None,
    };
    let find=|sites:&[([i32;2],u16)]|sites.iter().find(|(at,_)|*at==p).map(|(_,raw)|*raw);
    if let Some(raw_block)=find(hardwoods) {
        let tree=if (p[0]/2+p[1]/4)%3==0 {WindbreakTree::Maple}else{WindbreakTree::Oak};
        return Some(Windbreak{raw_block,tree});
    }
    let Some(raw_block)=find(conifers) else {
        return if map=="MnR03C00R00" {route3_north::half_at(p)}else{None};
    };
    let tree=if (p[0].div_euclid(2)+p[1].div_euclid(4)*7).rem_euclid(5)==0 {WindbreakTree::Cedar}else{WindbreakTree::Spruce};
    Some(Windbreak{raw_block,tree})
}
/// Classic square anchor normalized to its original two-glyph-wide source
/// half, with exact map/tileset/raw block authentication. Both vertical
/// movement squares share family, not an invented one-to-one trunk geometry.
pub fn movement_windbreak(map:&str,bank:&str,x:i32,y:i32,raw_block:u16)->Option<WindbreakTree> {
    if !matches!((map,bank),("MnMankato","johto")|("MnRochester","johto_modern")|("MnR03C00R01","mn_headwaters")|("MnR03C00R00","mn_outdoor_headwaters_stairs")) {return None;}
    let p=[x*2,y.div_euclid(2)*4];
    let receipt=native_windbreak(map,p)?;
    (receipt.raw_block==raw_block).then_some(receipt.tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_windbreak_source_halves_share_both_classic_movement_anchors() {
        let mut count=[0;2];
        for (map,bank,sites,hardwood) in [("MnMankato","johto",MANKATO,false),
            ("MnR03C00R01","mn_headwaters",ROUTE3,false),("MnR03C00R01","mn_headwaters",ROUTE3_HARDWOOD,true),
            ("MnR03C00R00","mn_outdoor_headwaters_stairs",ROUTE3_NORTH_PINE,false),("MnR03C00R00","mn_outdoor_headwaters_stairs",ROUTE3_NORTH_HARDWOOD,true)] {
            for &(p,raw) in sites {
                let receipt=native_windbreak(map,p).unwrap();
                assert_eq!(receipt.raw_block,raw);
                assert_eq!(matches!(receipt.tree,WindbreakTree::Oak|WindbreakTree::Maple),hardwood);
                for y in [p[1]/2,p[1]/2+1] {
                    assert_eq!(movement_windbreak(map,bank,p[0]/2,y,raw),Some(receipt.tree));
                    assert_eq!(movement_windbreak(map,bank,p[0]/2,y,raw^1),None);
                    assert_eq!(movement_windbreak(map,"foreign",p[0]/2,y,raw),None);
                }
                count[usize::from(hardwood)]+=1;
            }
        }
        assert_eq!(count,[194,32]);
    }
    #[test]
    fn seam_weight_is_shared_across_actual_connected_native_coordinates() {
        for y in 0..56 {assert_eq!(rochester_seam_weight(119.5,y as f32),rochester_seam_weight(120.5,y as f32));}
        for y in [0.,14.,28.,55.] {
            assert_eq!(rochester_seam_weight(120.,y),1.);
            assert_eq!(rochester_seam_weight(90.,y),0.);
            assert_eq!(rochester_seam_weight(150.,y),0.);
            let mut previous=1.;for x in 120..150 {let w=rochester_seam_weight(x as f32,y);assert!(w<=previous);previous=w;}
        }
        assert_eq!(rochester_seam_weight(120.,64.),0.);
        assert_eq!(rochester_seam_weight(120.,-8.),0.);
    }
    #[test]
    fn rochester_west_evergreens_use_native_neighbor_coordinates_not_route2_orchard() {
        assert_eq!(ROCHESTER_WEST.len(),80);
        assert_eq!(ROCHESTER_WEST.iter().filter(|(p,_)|p[1]>=40).count(),42);
        for &(p,raw) in ROCHESTER_WEST {
            let s=native_windbreak("MnRochester",p).unwrap();
            assert!(matches!(s.tree,WindbreakTree::Spruce|WindbreakTree::Cedar));
            assert_eq!(raw,5);
            for y in [p[1]/2,p[1]/2+1] {
                assert_eq!(movement_windbreak("MnRochester","johto_modern",p[0]/2,y,raw),Some(s.tree));
                assert!(movement_windbreak("MnR02C00R00","mn_prairie_kanto",p[0]/2,y,raw).is_none());
                assert!(movement_windbreak("MnRochester","johto_modern",p[0]/2,y,0x9d).is_none());
            }
        }
        // Actual west door/road and native hardwood mixed plot remain excluded.
        for p in [[0,36],[4,20],[8,4],[12,4],[16,4]] {
            assert!(native_windbreak("MnRochester",p).is_none());
        }
    }
    #[test]
    fn route2_orchard_retains_original_clear_crown_selector() {
        let mut total=[0;2];
        for y in 0..44 {
            for x in 0..60 {
                let seed=(x as u32).wrapping_mul(0x9e37_79b9)
                    ^(y as u32).wrapping_mul(0x85eb_ca6b);
                let seed=(seed^(seed>>16)).wrapping_mul(0x7feb_352d)>>16;
                let k=orchard(x,y);
                assert_eq!(k,if seed&2==0{OrchardTree::Oak}else{OrchardTree::Maple});
                total[usize::from(k==OrchardTree::Maple)]+=1;
            }
        }
        assert!(total.into_iter().all(|n|n>1000));
    }
}

#[path="tree_seasons/shore.rs"]
pub mod shore;

#[path="tree_seasons/boreal.rs"]
pub mod boreal;
