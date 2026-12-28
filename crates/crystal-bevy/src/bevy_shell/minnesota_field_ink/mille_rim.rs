//! Native dry rock rims around the Route18/Mille Lacs lake district.
//! The original shoreline stone is FLOOR, not water or a new obstacle.
use super::{BattleTransitionTile,landscape::Light,Palette};
fn recipe(mille:bool,block:u16)->Option<[u8;16]>{Some(match (mille,block){
    (true,0x96)=>[6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 92],
    (true,0x97)=>[5, 5, 5, 61, 5, 92, 76, 77, 5, 61, 20, 20, 76, 77, 20, 20],
    (true,0x98)=>[6, 6, 6, 61, 6, 92, 76, 77, 6, 61, 20, 20, 6, 77, 20, 20],
    (true,0x99)=>[6, 6, 20, 20, 6, 6, 20, 20, 6, 6, 20, 20, 6, 45, 20, 20],
    (true,0x9b)=>[6, 61, 44, 45, 6, 6, 5, 61, 6, 6, 5, 61, 6, 6, 3, 5],
    (true,0x9c)=>[20, 20, 20, 20, 20, 20, 20, 20, 44, 45, 20, 20, 5, 61, 20, 20],
    (true,0x9e)=>[5, 61, 44, 45, 3, 5, 5, 61, 5, 5, 5, 61, 5, 5, 5, 77],
    (true,0x9f)=>[6, 6, 6, 61, 6, 6, 6, 61, 6, 6, 6, 61, 6, 6, 6, 61],
    (false,0x9d)=>[20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 43, 44, 20, 20, 59, 5],
    (false,0x9e)=>[20, 20, 20, 20, 20, 20, 20, 20, 44, 44, 44, 44, 5, 5, 5, 5],
    (false,0x9f)=>[20, 20, 20, 20, 20, 20, 20, 20, 44, 44, 44, 45, 5, 5, 5, 61],
    (false,0xa1)=>[43, 44, 77, 5, 59, 5, 5, 5, 6, 6, 5, 5, 6, 6, 6, 5],
    (false,0xa8)=>[6, 6, 6, 6, 6, 6, 6, 5, 6, 6, 5, 5, 6, 6, 76, 76],
    (false,0xad)=>[44, 44, 44, 45, 5, 5, 5, 61, 5, 5, 5, 75, 5, 5, 5, 5],
    (false,0xae)=>[20, 20, 20, 20, 20, 20, 20, 20, 44, 45, 20, 20, 5, 61, 20, 20],
    (false,0xaf)=>[5, 61, 20, 20, 5, 61, 20, 20, 5, 61, 20, 20, 5, 61, 20, 20],
    (false,0xb0)=>[5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 92],
    (false,0xb1)=>[5, 61, 20, 20, 5, 61, 20, 20, 5, 61, 20, 20, 76, 77, 20, 20],
    (false,0xb2)=>[5, 5, 5, 61, 5, 92, 76, 77, 5, 61, 20, 20, 76, 77, 20, 20],
    _=>return None,
})}
const fn shape(rows:[&str;8])->[u8;64] {let mut out=[0;64];let mut y=0;while y<8{let mut x=0;while x<8{out[y*8+x]=rows[y].as_bytes()[x]-b'0';x+=1;}y+=1;}out}
fn original(glyph:u8)->Option<[u8;64]>{Some(match glyph{
    0x2b=>shape(["12121212","21212132","12123332","21230311","12300310","23300102","13000031","33100123"]),
    0x2c=>shape(["22233322","33200023","10000010","01010101","20101212","11112121","11111212","12111111"]),
    0x2d=>shape(["12121212","33212121","03331212","23233121","22313212","23231331","23313132","33131323"]),
    0x3b=>shape(["33112333","33223221","03332230","30303311","03000310","31000101","31000230","31102223"]),
    0x3d=>shape(["31313233","23132323","23313233","23331332","22323232","23232332","23323233","33232323"]),
    0x4b=>shape(["32220103","33211020","33110221","23011212","23122120","12321212","11233222","11122333"]),
    0x4c=>shape(["23211120","01333200","01223200","12232311","21223211","12323312","23233332","33311223"]),
    0x4d=>shape(["31313133","03032323","10313233","21231332","02123232","21213322","22233222","33322220"]),
    0x5c=>shape(["00002002","00123333","01333220","02332312","23323221","03232312","23223232","33331223"]),
    _=>return None,
})}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    let mille=name=="MnMilleLacs";
    if !(mille&&bank=="mn_headwaters" || matches!(name,"MnR18C00R00"|"MnR18C01R00")&&bank=="mn_r18_shore") || role!=Some("FLOOR") || palette!=5 || x>=4 || y>=4 {return false;}
    recipe(mille,block).is_some_and(|r|r==art&&r[y*4+x]==glyph)&&original(glyph).is_some()
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(shape)=original(glyph)else{return false;};
    if tile.indices!=shape||tile.priority_from_row.is_some(){return false;}
    let day:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];
    let night=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if ![day,night,morning].iter().any(|pal| (0..4).all(|i|!shape.contains(&(i as u8))||tile.palette[i]==pal[i])){return false;}
    // Same cool stone family as the existing snow caps alongside it.
    // Keep every original granite pixel; only the old amber summer ramp
    // becomes powder, exposed slate and shaded lower rock.
    tile.palette=light.illuminate(if matches!(glyph,0x2b..=0x2d|0x5c|0x5d) {
        [[232,246,252],[205,222,230],[137,157,170],[82,104,125]]
    }else{[[221,235,242],[182,198,209],[123,145,160],[68,88,108]]});true
}
#[cfg(test)]mod tests{use super::*;#[test]fn original_dry_shore_owns_only_actual_stone(){
    let mut count=0;for (mille,name,bank,blocks)in [(false,"MnR18C00R00","mn_r18_shore",vec![0x9d,0x9e,0x9f,0xa1,0xa8,0xad,0xae,0xaf,0xb0,0xb1,0xb2]),(true,"MnMilleLacs","mn_headwaters",vec![0x96,0x97,0x98,0x99,0x9b,0x9c,0x9e,0x9f])]{for b in blocks{let a=recipe(mille,b).unwrap();for i in 0..16{let g=a[i];let Some(indices)=original(g)else{continue;};assert!(authentic(name,bank,b,&a,g,i%4,i/4,Some("FLOOR"),5));assert!(!authentic(name,bank,b,&a,g,i%4,i/4,Some("WATER"),5));assert!(!authentic(name,bank,b,&a,g,i%4,i/4,Some("FLOOR"),3));let mut t=BattleTransitionTile{indices,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,indices);assert!(!paint(&mut t,g,Light::Day));count+=1;}}}assert!(count>50);
}}
