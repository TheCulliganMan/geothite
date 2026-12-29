//! The fourteen native, exposed Prairie Farm fieldstones.
 //! Distinct bridge-support stone copies are already authored by the bridge.
use super::{BattleTransitionTile,Palette,landscape::Light};
const RECIPES:[(u16,[u8;16],[&str;4]);3]=[
    (0x40,[42,43,44,44,58,59,44,44,44,44,44,44,44,44,44,44],["WALL","FLOOR","FLOOR","FLOOR"]),
    (0x41,[44,44,44,44,44,44,44,44,42,43,44,44,58,59,44,44],["FLOOR","FLOOR","WALL","FLOOR"]),
    (0x13,[42,43,42,43,58,59,58,59,42,43,42,43,58,59,58,59],["WALL";4]),
];
const SITES:[(i32,i32,u16);5]=[(4,6,0x40),(7,6,0x41),(23,6,0x13),(23,9,0x13),(11,19,0x13)];
const MASKS:[(u8,&[u8;64]);4]=[
    (0x2a,b"0000033300033111003110000310000003100000030110000300011103100000"),
    (0x2b,b"3300000011330000001130000000130000001300001103001100030000001300"),
    (0x3a,b"0321100003222111032222110322221102322211002332110002233300000222"),
    (0x3b,b"0011230011222300122223001222230012223200123320003322000022000000"),
];
fn mask(g:u8)->Option<[u8;64]>{Some(MASKS.iter().find(|(k,_)|*k==g)?.1.map(|v|v-b'0'))}
pub(super) fn authentic(map:&str,bank:&str,[u,v]:[i32;2],block:u16,recipe:&[u8],glyph:u8,roles:&[String],palette:u8)->bool{
    if map!="MnR02C00R00"||bank!="mn_prairie_kanto"||palette!=0
        ||!SITES.contains(&(u.div_euclid(4),v.div_euclid(4),block)){return false;}
    let Some((_,art,rs))=RECIPES.iter().find(|(b,_,_)|*b==block)else{return false;};
    let i=(v.rem_euclid(4)*4+u.rem_euclid(4))as usize;
    recipe==art&&roles.iter().map(String::as_str).eq(*rs)&&rs[v.rem_euclid(4)as usize/2*2+u.rem_euclid(4)as usize/2]=="WALL"
      &&art[i]==glyph&&mask(glyph).is_some()
}
const DAY:Palette=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];
const NIGHT:Palette=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool{
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    let Some(original)=mask(glyph)else{return false;};
    if tile.indices!=original||tile.priority_from_row.is_some()||![DAY,NIGHT,morning].contains(&tile.palette){return false;}
    // Keep the old material inks and outlines: only the backing, the
    // bounded crown inside the masonry silhouette, and a few formerly
    // pale core highlights below the crown are touched.
    tile.palette[0]=light.illuminate([[213,228,239];4])[0];
    let upper=matches!(glyph,0x2a|0x2b);
    if upper {tile.palette[2]=light.illuminate([[236,247,254];4])[0];}
    let left=matches!(glyph,0x2a|0x3a);
    let (a,b)=if upper{(0x2a,0x2b)}else{(0x3a,0x3b)};
    let (l,r)=(mask(a).unwrap(),mask(b).unwrap());
    for y in 0..8 {
        let row:[u8;16]=std::array::from_fn(|x|if x<8{l[y*8+x]}else{r[y*8+x-8]});
        let Some(first)=row.iter().position(|&v|v!=0)else{continue;};let last=row.iter().rposition(|&v|v!=0).unwrap();
        for x in 0..8{
            let gx=if left{x}else{x+8};let i=y*8+x;
            if gx<=first||gx>=last{continue;}
            if upper&&y<=5&&original[i]<=1{
                tile.indices[i]=if y==5||(y>=3&&gx>=10){0}else{2};
            }
            else if original[i]==0{tile.indices[i]=1;}
        }
    }
    true
}
#[cfg(test)]mod tests{
  use super::*;
  #[test]fn exact_native_fieldstones_keep_all_fourteen_anchors_and_outlines(){
    let mut count=0;
    for (bx,by,block) in SITES{
      let (_,art,rs)=RECIPES.iter().find(|(b,_,_)|*b==block).unwrap();
      let roles=rs.map(str::to_owned);
      for (i,&g)in art.iter().enumerate(){
        let Some(indices)=mask(g)else{continue;};let p=[bx*4+i as i32%4,by*4+i as i32/4];
        assert!(authentic("MnR02C00R00","mn_prairie_kanto",p,block,art,g,&roles,0));
        assert!(!authentic("MnR02C00R00","mn_prairie_kanto",[p[0],44],0x51,art,g,&roles,0));
        for (light,old)in [(Light::Day,DAY),(Light::Night,NIGHT)]{
          let mut t=BattleTransitionTile{indices,palette:old,priority_from_row:None};
          assert!(paint(&mut t,g,light));assert_ne!(t.palette[0],old[0]);assert_eq!(t.palette[3],old[3]);assert_eq!(t.palette[1],old[1]);
          for (before,after)in indices.iter().zip(t.indices){if *before==3||*before==2{assert_eq!(*before,after);}}
          assert!(!paint(&mut t,g,light));
        }
        count+=1;
      }
    }
    assert_eq!(count,56);
  }
}
