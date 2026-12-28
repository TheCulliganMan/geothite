//! Shiner Narrows' custom Kanto exposed fishing dock and native wall lip.
//! The covered bridge reuses several deck glyphs, but its traversal is
//! BRIDGE_NS_DECK, never the exposed fishing pier's FLOOR. Keep them separate.
use super::{BattleTransitionTile,landscape::Light,Palette,boundary_pier};
fn recipe(block:u16)->Option<[u8;16]>{Some(match block{
    0x07=>[44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 55, 55, 55, 55],
    0x47=>[57, 57, 13, 36, 57, 57, 13, 36, 57, 57, 13, 36, 57, 57, 13, 36],
    0x5b=>[44, 44, 44, 36, 44, 44, 44, 36, 44, 44, 44, 36, 55, 55, 55, 52],
    0x8b=>[101, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 103, 102, 102, 102],
    0x8c=>[100, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 102, 102, 102, 102],
    0x8d=>[100, 100, 109, 35, 96, 97, 109, 35, 110, 111, 109, 57, 102, 102, 109, 35],
    _=>return None,
})}
const fn shape(rows:[&str;8])->[u8;64]{let mut out=[0;64];let mut y=0;while y<8{let mut x=0;while x<8{out[y*8+x]=rows[y].as_bytes()[x]-b'0';x+=1;}y+=1;}out}
fn rock(glyph:u8)->Option<[u8;64]>{Some(match glyph{
    0x24=>shape(["30313233","23032333","23313331","23331313","22313131","23231323","23313133","33131323"]),
    0x34=>shape(["31313133","03032323","10313233","21231323","02123233","21213323","22231332","33313122"]),
    0x37=>shape(["31212123","03022320","10233202","21233121","02131322","21313322","22331233","33311113"]),
    _=>return None,
})}
// Exact same imported pier bitmap family as Boundary Waters, different
// glyph slot in this source bank. Reuse its winter craft and mask guard.
fn dock(glyph:u8)->Option<u8>{Some(match glyph{0x60..=0x67=>glyph+0x68,0x6e..=0x6f=>glyph+0x62,_=>return None})}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    if name!="MnR15C00R00"||bank!="mn_shiner_narrows"||x>=4||y>=4{return false;}
    // Two tiny baked-in warm ground aliases edge the exact bank and dock
    // respectively. The first is decorative wall backing, the second the
    // native dry pier approach; neither changes its actual role.
    if palette==0 && ((block==0x47&&glyph==0x0d&&role==Some("WALL"))||(block==0x8d&&glyph==0x23&&role==Some("FLOOR"))) {
        return recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph);
    }
    if palette!=5{return false;}
    let valid=if matches!(block,0x07|0x47|0x5b){role==Some("WALL")&&rock(glyph).is_some()}else if matches!(block,0x8b..=0x8d){role==Some("FLOOR")&&dock(glyph).is_some()}else{false};
    valid&&recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light,position:[i32;2])->bool {
    if matches!(glyph,0x0d|0x23) {
        let shape=if glyph==0x0d{shape(["00000000","00000001","01001000","00000000","00000000","00001001","00000000","01000000"])}else{[0;64]};
        let day:Palette=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];let night=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
        if tile.indices!=shape||tile.priority_from_row.is_some()||![day,night].iter().any(|p|(0..4).all(|i|!shape.contains(&(i as u8))||tile.palette[i]==p[i])){return false;}
        tile.palette=light.illuminate([[213,228,239],[177,201,222],[152,181,208],[79,107,138]]);return true;
    }
    if let Some(alias)=dock(glyph){return boundary_pier::paint(tile,alias,light,position);}
    let Some(indices)=rock(glyph)else{return false;};if tile.indices!=indices||tile.priority_from_row.is_some(){return false;}
    let day:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];let night=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if ![day,night,morning].iter().any(|p|(0..4).all(|i|!indices.contains(&(i as u8))||tile.palette[i]==p[i])){return false;}
    // Match the already-authored Shiner dry cliff rim beside its frozen
    // lake. Existing warm river water and every original stone pixel stay.
    tile.palette=light.illuminate([[219,236,242],[174,195,201],[117,142,151],[56,86,105]]);true
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn authentic_shiner_pier_and_rim_never_own_covered_bridge_or_water(){
        for b in [0x07,0x47,0x5b,0x8b,0x8c,0x8d]{let a=recipe(b).unwrap();for i in 0..16{let g=a[i];let role=if b<0x8b{Some("WALL")}else{Some("FLOOR")};
            if rock(g).is_some()||dock(g).is_some(){assert!(authentic("MnR15C00R00","mn_shiner_narrows",b,&a,g,i%4,i/4,role,5));}
            for r in ["BRIDGE_NS_DECK","WATER"]{assert!(!authentic("MnR15C00R00","mn_shiner_narrows",b,&a,g,i%4,i/4,Some(r),5));}
        }}
        for g in [0x24,0x34,0x37]{let indices=rock(g).unwrap();let mut t=BattleTransitionTile{indices,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};assert!(paint(&mut t,g,Light::Day,[0,0]));assert_eq!(t.indices,indices);assert!(!paint(&mut t,g,Light::Day,[0,0]));}
        let bank=recipe(0x47).unwrap();assert!(authentic("MnR15C00R00","mn_shiner_narrows",0x47,&bank,0x0d,2,0,Some("WALL"),0));
        let edge=recipe(0x8d).unwrap();assert!(authentic("MnR15C00R00","mn_shiner_narrows",0x8d,&edge,0x23,3,0,Some("FLOOR"),0));
        let mut tiny=BattleTransitionTile{indices:[0;64],palette:[[255,247,206],[214,189,148],[148,123,107],[74,57,66]],priority_from_row:None};assert!(paint(&mut tiny,0x23,Light::Day,[83,28]));assert_eq!(tiny.indices,[0;64]);
        let mask=b"2111111331211213211111132112111321111113211111232111121321111113".map(|q|q-b'0');let mut t=BattleTransitionTile{indices:mask,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};assert!(paint(&mut t,0x60,Light::Day,[68,29]));for i in 0..64{if mask[i]>=2{assert_eq!(t.indices[i],mask[i]);}}
    }
}
