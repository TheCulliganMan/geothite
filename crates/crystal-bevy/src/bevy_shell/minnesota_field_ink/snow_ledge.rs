//! The old Johto ledge/stair-side atlas has several mixed recipes not
//! owned by the full granite artist. Retain every native stair tread,
//! jump direction, tree and adjacent floor; only summer stone ink is
//! brought into the local winter ledge color family.
use super::{BattleTransitionTile,landscape::Light,mille_rim};
const GRANITE:[u8;16]=[43,44,44,45,59,60,60,61,59,60,60,61,75,76,76,77];
const LIP:[u8;16]=[6,6,6,6,6,6,6,6,6,6,6,6,76,76,76,76];
const STAIR_SIDE:[u8;16]=[60,60,60,60,60,60,60,60,76,76,33,48,76,76,33,48];
const TREE_LIP:[u8;16]=[5,5,5,5,5,5,5,5,5,5,30,31,76,76,46,47];
const END_LIP:[u8;16]=[6,6,6,61,76,76,76,77,6,6,6,6,6,6,6,6];
pub(super) fn authentic(name:&str,bank:&str,layout:&[u8],block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    if !name.starts_with("Mn") || role!=Some("WALL") || palette!=5 || x>=4 || y>=4 || !matches!(glyph,0x3d|0x4c|0x4d)
        || layout.get(0xa0..0xb0)!=Some(GRANITE.as_slice()) || art.get(y*4+x)!=Some(&glyph) {return false;}
    match (bank,block) {
        ("johto"|"mn_headwaters"|"mn_outdoor_johto_stairs"|"mn_outdoor_headwaters_stairs"|"mn_prairie_headwaters",0x56)=>art==LIP,
        ("mn_outdoor_johto_stairs",0x80)=>art==STAIR_SIDE,
        ("mn_outdoor_johto_stairs",0xd3)=>art==TREE_LIP,
        ("mn_headwaters",0x75)=>art==END_LIP,
        _=>false,
    }
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    // Use the existing dry-rim original 3d/4c/4d mask and amber pigment
    // authentication. Preserve all 64 native indices and priority.
    if !mille_rim::paint(tile,glyph,light){return false;}
    tile.palette=light.illuminate([[205,215,213],[166,178,185],[123,138,150],[76,101,122]]);true
}
#[cfg(test)]mod tests {use super::*;
    #[test]fn mixed_native_ledge_and_stair_rock_own_no_treads_or_grass() {
        let mut atlas=vec![0;0xb0];atlas[0xa0..0xb0].copy_from_slice(&GRANITE);
        for (bank,b,a) in [("johto",0x56,LIP),("mn_headwaters",0x56,LIP),("mn_outdoor_johto_stairs",0x80,STAIR_SIDE),("mn_outdoor_johto_stairs",0xd3,TREE_LIP),("mn_headwaters",0x75,END_LIP)]{
            for i in 0..16{let g=a[i];let ok=matches!(g,61|76|77);
                assert_eq!(authentic("MnR19C00R00",bank,&atlas,b,&a,g,i%4,i/4,Some("WALL"),5),ok);
                assert!(!authentic("MnR19C00R00",bank,&atlas,b,&a,g,i%4,i/4,Some("FLOOR"),5));
            }
        }
        let wrong=[5;16];assert!(!authentic("MnR19C00R00","johto",&atlas,0x56,&wrong,76,0,3,Some("WALL"),5));
        let mut old=BattleTransitionTile{priority_from_row:None,indices:[2;64],palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]};assert!(!paint(&mut old,0x4c,Light::Day));
        let source=b"2321112001333200012232001223231121223211123233122323333233311223".map(|q|q-b'0');old.indices=source;
        assert!(paint(&mut old,0x4c,Light::Day));assert_eq!(old.indices,source);assert_eq!(old.palette,[[205,215,213],[166,178,185],[123,138,150],[76,101,122]]);assert!(!paint(&mut old,0x4c,Light::Day));
    }
}
