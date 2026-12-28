//! Native shoreline pebble clusters (including the dry harbor walk).
//! Baked warm sand squares behind the rock sprites were still visible
//! in winter. Match the exact imported shapes, not every pale floor.
use super::{BattleTransitionTile,Palette,landscape::Light};

fn source(block:u16)->Option<[u8;16]>{
    Some(match block{
        0x8a=>[6,6,6,6,6,6,6,6,216,217,6,6,219,6,6,6],
        0x8b=>[6,6,219,6,6,6,218,6,6,6,6,6,6,6,6,6],
        0x8c=>[6,6,6,6,6,6,6,6,6,219,6,6,6,6,216,217],
        0x8d=>[6,6,6,6,6,6,6,6,218,6,6,6,219,6,6,6],
        0xb3=>[6,6,67,67,6,6,67,67,6,219,67,67,6,6,67,67],
        _=>return None,
    })
}
fn original(g:u8)->Option<[u8;64]>{
    Some(match g{
        0xd8=>*b"0000000001000001000010000000011110111212011222230022333001000000",
        0xd9=>*b"0000000001000001001120001222230022222220223333010022000001000000",
        0xda=>*b"0000000001000001000112000011222011101222012232230022332001000000",
        0xdb=>*b"0000000001000001000011000001222010002200000000010120000001000000",
        _=>return None,
    }.map(|v|v-b'0'))
}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],g:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool{
    name=="MnGrandMarais"&&bank=="mn_marais_shore"&&role==Some("FLOOR")&&palette==8&&x<4&&y<4&&original(g).is_some()&&source(block).is_some_and(|r|r==art&&r[y*4+x]==g)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,g:u8,light:Light)->bool{
    let Some(indices)=original(g)else{return false;};
    const DAY:Palette=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];
    const NIGHT:Palette=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if tile.indices!=indices||tile.priority_from_row.is_some()||![DAY,NIGHT,morning].iter().any(|p|(0..4).all(|i|!indices.contains(&(i as u8))||tile.palette[i]==p[i])){return false;}
    // Borrow the authentic native shore snow base, and let the exposed
    // dark pebbles keep their contours in a naturally cool wet stone ramp.
    tile.palette=light.illuminate([[226,240,251],[188,190,184],[137,153,160],[73,97,116]]);
    true
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn marais_snow_backing_preserves_every_pebble_and_rejects_other_roles(){
        for b in [0x8a,0x8b,0x8c,0x8d,0xb3]{let a=source(b).unwrap();for i in 0..16{
            let g=a[i];let Some(indices)=original(g)else{continue;};
            assert!(authentic("MnGrandMarais","mn_marais_shore",b,&a,g,i%4,i/4,Some("FLOOR"),8));
            assert!(!authentic("MnGrandMarais","mn_marais_shore",b,&a,g,i%4,i/4,Some("WATER"),8));
            assert!(!authentic("MnGrandMarais","mn_marais_shore",b,&a,g,i%4,i/4,Some("WALL"),8));
            let mut t=BattleTransitionTile{indices,priority_from_row:None,palette:[[255,247,206],[214,189,148],[148,123,107],[74,57,66]]};
            assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,indices);
            assert!(!paint(&mut t,g,Light::Day));
        }}
    }
}
