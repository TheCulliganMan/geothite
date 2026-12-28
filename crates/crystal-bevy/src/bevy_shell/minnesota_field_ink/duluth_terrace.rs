//! The native Duluth hill terraces use deliberate mixed corner and stair
//! pieces, not the full-granite block. Old snow left each corner and stair
//! abutment ochre. Match actual native art and roles, preserving the stairs
//! and each original stone/grain pixel. No collision or map edits.
use super::{BattleTransitionTile,landscape::Light,Palette};
fn recipe(block:u16)->Option<[u8;16]>{Some(match block{
    0x6a=>[5, 43, 44, 44, 43, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60],
    0x6b=>[44, 44, 45, 5, 60, 60, 61, 45, 60, 60, 61, 61, 60, 60, 61, 61],
    0x8d=>[60, 60, 60, 60, 60, 60, 60, 60, 164, 164, 165, 166, 164, 164, 165, 166],
    0x8e=>[60, 60, 60, 60, 60, 60, 60, 60, 165, 166, 164, 164, 165, 166, 164, 164],
    0x8f=>[60, 60, 61, 61, 60, 60, 61, 61, 165, 166, 167, 168, 165, 166, 164, 167],
    0x90=>[164, 164, 165, 166, 164, 164, 165, 166, 60, 60, 60, 60, 60, 60, 60, 60],
    _=>return None,
})}
const fn shape(rows:[&str;8])->[u8;64]{let mut out=[0;64];let mut y=0;while y<8{let mut x=0;while x<8{out[y*8+x]=rows[y].as_bytes()[x]-b'0';x+=1;}y+=1;}out}
fn original(glyph:u8)->Option<[u8;64]>{Some(match glyph{
    0x2b=>shape(["12121212","21212132","12123332","21230311","12300310","23300102","13000031","33100123"]),
    0x2c=>shape(["22233322","33200023","10000010","01010101","20101212","11112121","11111212","12111111"]),
    0x2d=>shape(["12121212","33212121","03331212","23233121","22313212","23231331","23313132","33131323"]),
    0x3b=>shape(["33112333","33223221","03332230","30303311","03000310","31000101","31000230","31102223"]),
    0x3d=>shape(["31313233","23132323","23313233","23331332","22323232","23232332","23323233","33232323"]),
    0xa4=>shape(["23211120","01333200","01223200","12232311","21223211","12323312","23233332","33311223"]),
    0xa7=>shape(["31313133","03032323","10313233","21231332","02123232","21213322","22233222","33322220"]),
    0xa8=>shape(["33333233","23132323","23313233","23331332","22323232","23232332","23323233","33232323"]),
    _=>return None,
})}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    if name!="MnDuluth"||bank!="mn_duluth_expanded"||!matches!(role,Some("WALL"|"UP_WALL"))||x>=4||y>=4{return false;}
    if palette!=if matches!(glyph,0xa4|0xa7|0xa8){13}else{5}{return false;}
    recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph)&&original(glyph).is_some()
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(indices)=original(glyph)else{return false;};if tile.indices!=indices||tile.priority_from_row.is_some(){return false;}
    let day:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];let night=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if ![day,night,morning].iter().any(|p|(0..4).all(|i|!indices.contains(&(i as u8))||tile.palette[i]==p[i])){return false;}
    // Match the exact neighboring native granite artist's old cap and
    // vertical face colors; never a different custom stone on the seam.
    tile.palette=light.illuminate(if matches!(glyph,0x2b..=0x2d){[[232,246,252],[205,222,230],[137,157,170],[82,104,125]]}
        else{[[197,205,204],[166,168,165],[126,133,137],[73,91,108]]});true
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn duluth_mixed_native_stone_matches_winter_without_owning_stairs(){
        let mut count=0;for block in [0x6a,0x6b,0x8d,0x8e,0x8f,0x90]{let a=recipe(block).unwrap();for i in 0..16{let g=a[i];let Some(indices)=original(g)else{continue;};let p=if matches!(g,0xa4|0xa7|0xa8){13}else{5};assert!(authentic("MnDuluth","mn_duluth_expanded",block,&a,g,i%4,i/4,Some("WALL"),p));assert!(!authentic("MnDuluth","mn_duluth_expanded",block,&a,g,i%4,i/4,Some("FLOOR"),p));let mut t=BattleTransitionTile{priority_from_row:None,indices,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]};assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,indices);assert!(!paint(&mut t,g,Light::Day));count+=1;}}assert!(count>30);
        let a=recipe(0x8e).unwrap();assert!(!authentic("MnDuluth","mn_duluth_expanded",0x8e,&a,0xa5,0,2,Some("WALL"),8));
    }
}
