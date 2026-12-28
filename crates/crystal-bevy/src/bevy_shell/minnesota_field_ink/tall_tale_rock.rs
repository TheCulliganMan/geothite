//! One real Tall Tale Trail glacial rock, in the only blocked southeast
//! quadrant of its mixed walkable block. The remaining 12 native floor
//! glyphs and its three walkable quadrants never enter this winter artist.
use super::{BattleTransitionTile,landscape::Light,Palette};
const RECIPE:[u8;16]=[5,5,5,5,5,5,5,5,5,5,0xc0,0xc1,5,5,0xc2,0xc3];
const GLYPHS:[(u8,&str);4]=[
    (0xc0,"0000000000003333003311110311222203121133031233110321311200331121"),
    (0xc1,"0000000030000000130000002133000033313000111113002222230011311230"),
    (0xc2,"0033112100031211000032130002021300000213000001220000000000000000"),
    (0xc3,"3333312033333312333333123322223232333332133331222222220000220000"),
];
fn original(glyph:u8)->Option<[u8;64]> {
    let row=GLYPHS.iter().find(|&&(g,_)|g==glyph)?.1.as_bytes();
    Some(std::array::from_fn(|i|row[i]-b'0'))
}
pub(super) fn authentic(map:&str,bank:&str,block:u16,art:&[u8],glyph:u8,u:i32,v:i32,role:Option<&str>,palette:u8)->bool {
    map=="MnTallTaleTrail"&&bank=="johto"&&block==0x80&&art==RECIPE
       &&(46..48).contains(&u)&&(58..60).contains(&v)&&role==Some("WALL")&&palette==8
       &&RECIPE[((v-56)*4+u-44)as usize]==glyph&&original(glyph).is_some()
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(original)=original(glyph)else{return false;};
    if tile.indices!=original||tile.priority_from_row.is_some(){return false;}
    let inks:Palette=if matches!(glyph,0xc0|0xc1) {
        [[236,247,254],[218,232,238],[148,169,182],[60,84,105]]
    }else{
        [[236,247,254],[159,180,192],[108,133,151],[55,78,96]]
    };
    tile.palette=light.illuminate(inks);true
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn actual_mixed_rock_owns_only_se_walls_never_native_floor(){
        let mut count=0;
        for (i,&g) in RECIPE.iter().enumerate(){
            let u=44+i as i32%4;let v=56+i as i32/4;
            let Some(indices)=original(g)else{
                assert!(!authentic("MnTallTaleTrail","johto",0x80,&RECIPE,g,u,v,Some("FLOOR"),8));continue;
            };
            assert!(authentic("MnTallTaleTrail","johto",0x80,&RECIPE,g,u,v,Some("WALL"),8));
            assert!(!authentic("MnTallTaleTrail","johto",0x80,&RECIPE,g,u,v,Some("FLOOR"),8));
            assert!(!authentic("MnBemidji","johto",0x80,&RECIPE,g,u,v,Some("WALL"),8));
            assert!(!authentic("MnTallTaleTrail","johto",0x80,&RECIPE,g,u+4,v,Some("WALL"),8));
            for light in [Light::Day,Light::Morning,Light::Night]{
                let mut t=BattleTransitionTile{indices,palette:[[181,255,82],[173,173,173],[107,107,107],[57,57,57]],priority_from_row:None};
                assert!(paint(&mut t,g,light));assert_eq!(t.indices,indices);assert!(!t.palette.contains(&[181,255,82]));
            }
            count+=1;
        }
        assert_eq!(count,4);
    }
}
