 //! Exact partial weather-transition trail at Ely's north connection.
 //! Its existing authored powder fade stays intact; only the inherited
 //! bare reference pigment behind the native transition is seasonal.
use super::{BattleTransitionTile,landscape::Light};
pub(super) const RECIPE:[u8;16]=[102,103,104,105,106,107,108,109,110,111,57,57,57,57,57,57];
fn original(g:u8)->Option<[u8;64]> {
    Some(match g {
        0x68=>*b"1111111211111211111111121111111121111111111111111111211112110000",
        0x6b=>*b"1111111211111211111111121111111021111100111110031111000012100000",
        0x6c|0x6f=>*b"2100000013000003000030000000000030000000000000030000000003000000",
        0x6d=>*b"0121211103221212000121210000121130000121000000020000000003000000",
        0x6e=>*b"1111111211111211111111121111111021111100111100031100000003000000",
        _=>return None,
    }.map(|v|v-b'0'))
}
pub(super) fn authentic(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],g:u8,roles:&[String],palette:u8)->bool {
    map=="MnEly" && bank=="mn_ely_snow" && u.div_euclid(4)==12 && v.div_euclid(4)==0
       && block==0x84 && art==RECIPE && RECIPE[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==g
       && original(g).is_some() && roles.iter().map(String::as_str).eq(["FLOOR";4]) && palette==0
}
pub(super) fn paint(tile:&mut BattleTransitionTile,g:u8,light:Light)->bool {
    let Some(indices)=original(g)else{return false;};
    if tile.indices!=indices || tile.priority_from_row.is_some()
        || !matches!(tile.palette[0],[222,255,222]|[231,255,132]|[123,115,198]) {return false;}
    tile.palette[0]=light.illuminate([[213,228,239];4])[0];
    true
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn partial_ely_fade_evicts_only_green_backing_and_keeps_existing_snow_flecks() {
        let roles=["FLOOR";4].map(str::to_owned);
        let mut removed=0;
        for (i,&g) in RECIPE.iter().enumerate() {
            let Some(indices)=original(g)else{continue;};
            let p=[48+i as i32%4,i as i32/4];
            assert!(authentic("MnEly","mn_ely_snow",p,0x84,&RECIPE,g,&roles,0));
            assert!(!authentic("MnEly","mn_ely_snow",p,0x84,&RECIPE,g,&["ICE";4].map(str::to_owned),0));
            assert!(!authentic("MnEly","mn_ely_snow",[p[0]-4,p[1]],0x84,&RECIPE,g,&roles,0));
            let mut tile=BattleTransitionTile{indices,priority_from_row:None,palette:[[222,255,222],[239,255,255],[206,231,239],[173,173,173]]};
            let palette=tile.palette;
            assert!(paint(&mut tile,g,Light::Day));
            assert_eq!(tile.palette[0],[213,228,239]);
            assert_eq!(tile.palette[1..],palette[1..]);
            assert_eq!(tile.indices,indices);
            assert!(!paint(&mut tile,g,Light::Day));
            removed+=indices.iter().filter(|&&v|v==0).count();
        }
        assert_eq!(removed,182);
    }
}
