 //! The Itasca and Mille Lacs interpretive markers share a native water-emblem
 //! drawing, not one of the ordinary wooden signs. Keep all logo inks.
use super::{BattleTransitionTile,landscape::Light};
const RECIPE:[u8;16]=[96,97,6,6,98,99,6,6,6,6,6,6,6,6,6,6];
fn original(g:u8)->Option<[u8;64]> {
    Some(match g {
        0x60=>*b"3333333331111113310000323100032031003200310032013100031131000033",
        0x61=>*b"3333333331111113230000131230001312230013122300132230001333000013",
        0x62=>*b"3112200032211222333333330032000000320000003200000033000003223000",
        0x63=>*b"0002211322211223333333330000230000002300000023000000330000032230",
        _=>return None,
    }.map(|v|v-b'0'))
}
pub(super) fn authentic(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],g:u8,roles:&[String],palette:u8)->bool {
    matches!((map,block,u.div_euclid(4),v.div_euclid(4)),("MnLakeItasca",0xa0,2,12)|("MnMilleLacs",0xab,1,5))
       && bank=="mn_headwaters" && u.rem_euclid(4)<2 && v.rem_euclid(4)<2
       && art==RECIPE && RECIPE[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==g
       && original(g).is_some() && roles.iter().map(String::as_str).eq(["WALL","FLOOR","FLOOR","FLOOR"]) && palette==6
}
pub(super) fn paint(tile:&mut BattleTransitionTile,g:u8,light:Light)->bool {
    let Some(indices)=original(g)else{return false;};
    if tile.indices!=indices || tile.priority_from_row.is_some()
        || !matches!(tile.palette[0],[222,255,222]|[231,255,132]|[123,115,198]) {return false;}
    tile.palette[0]=super::urban_signs::backing(tile.palette[0],light,true);
    true
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn original_headwaters_droplet_and_legs_keep_every_ink_and_warp_role() {
        let roles=["WALL","FLOOR","FLOOR","FLOOR"].map(str::to_owned);
        let mut count=0;
        for (map,block,bx,by) in [("MnLakeItasca",0xa0,2,12),("MnMilleLacs",0xab,1,5)]{
        for (i,&g) in RECIPE.iter().enumerate() {
            let Some(indices)=original(g)else{continue;};
            let p=[bx*4+i as i32%4,by*4+i as i32/4];
            assert!(authentic(map,"mn_headwaters",p,block,&RECIPE,g,&roles,6));
            assert!(!authentic(map,"mn_headwaters",p,block,&RECIPE,g,&["FLOOR";4].map(str::to_owned),6));
            assert!(!authentic("MnLeechLake","mn_headwaters",p,0xa0,&RECIPE,g,&roles,6));
            for (light,old) in [(Light::Day,[[222,255,222],[123,255,255],[41,140,255],[57,57,57]]),(Light::Night,[[123,115,198],[107,99,189],[90,74,165],[0;3]])]{
                let mut t=BattleTransitionTile{indices,priority_from_row:None,palette:old};
                assert!(paint(&mut t,g,light));
                assert_eq!(t.palette[0],light.illuminate([[213,228,239];4])[0]);
                assert_eq!(t.palette[1..],old[1..]);assert_eq!(t.indices,indices);
                assert!(!paint(&mut t,g,light));
            }
            count+=indices.iter().filter(|&&v|v==0).count();
        }
        }
        assert_eq!(count,204);
    }
}
