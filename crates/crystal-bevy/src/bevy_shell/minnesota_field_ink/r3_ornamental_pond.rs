 //! Exact original southern Route 3 fenced water-garden rim. The pond
 //! freezes only as visual decoration, not a new walk or fishing route.
use super::{BattleTransitionTile,landscape::Light};
const TOP_RECIPE:[u8;16]=[33,33,33,33,20,20,20,20,20,20,20,20,20,20,20,20];
const TOP_INKS:[u8;64]=*b"2222222200000000333333332231132222311312213003122130030220022000";
fn lower_recipe(block:u16)->Option<([u8;16],[&'static str;4])>{
    Some(match block{
        0x38=>([88,88,20,20,88,88,20,20,88,88,88,88,88,88,88,88],["BUOY","WATER","BUOY","BUOY"]),
        0x39=>([20,20,20,20,20,20,20,20,88,88,88,88,88,88,88,88],["WATER","WATER","BUOY","BUOY"]),
        0x3a=>([20,20,88,88,20,20,88,88,88,88,88,88,88,88,88,88],["WATER","BUOY","BUOY","BUOY"]),
        _=>return None,
    })
}
pub(super) fn top(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],g:u8,roles:&[String],palette:u8)->bool{
    map=="MnR03C00R01"&&bank=="mn_headwaters"&&(56..72).contains(&u)&&v==20
       &&block==0x80&&art==TOP_RECIPE&&g==0x21&&palette==5&&roles.iter().map(String::as_str).eq(["WATER";4])
}
pub(super) fn lower(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],g:u8,roles:&[String],palette:u8)->bool{
    if map!="MnR03C00R01"||bank!="mn_headwaters"||g!=0x58||palette!=3||v.div_euclid(4)!=7{return false;}
    let expected=match u.div_euclid(4){14=>0x38,15|16=>0x39,17=>0x3a,_=>return false,};
    let Some((recipe,roles_expected))=lower_recipe(expected)else{return false;};
    let i=(v.rem_euclid(4)*4+u.rem_euclid(4))as usize;
    block==expected&&art==recipe&&recipe[i]==g&&roles.iter().map(String::as_str).eq(roles_expected)
       && roles_expected[v.rem_euclid(4)as usize/2*2+u.rem_euclid(4)as usize/2]=="BUOY"
}
pub(super) fn paint_top(tile:&mut BattleTransitionTile,light:Light)->bool{
    if tile.indices!=TOP_INKS.map(|n|n-b'0')||tile.priority_from_row.is_some(){return false;}
    // Horizontal upper plank collects a thin fresh snow cap, but the
    // lower join and supporting dark timber face are still recognizable.
    tile.palette=light.illuminate([[235,246,250],[192,206,213],[151,125,99],[75,65,67]]);
    tile.indices[..8].fill(0);
    true
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn all_original_ornamental_rim_glyphs_keep_exact_nonwalkable_course(){
        let mut top_count=0;let mut lower_count=0;
        for u in 56..72{
            let roles=["WATER";4].map(str::to_owned);
            assert!(top("MnR03C00R01","mn_headwaters",[u,20],0x80,&TOP_RECIPE,0x21,&roles,5));
            assert!(!top("MnR03C00R00","mn_headwaters",[u,20],0x80,&TOP_RECIPE,0x21,&roles,5));
            let mut t=BattleTransitionTile{indices:TOP_INKS.map(|n|n-b'0'),palette:[[0;3];4],priority_from_row:None};
            let original=t.indices;assert!(paint_top(&mut t,Light::Day));
            assert_eq!(t.indices[8..],original[8..]);assert_eq!(t.indices[..8],[0;8]);top_count+=1;
        }
        for (bx,b) in [(14,0x38),(15,0x39),(16,0x39),(17,0x3a)]{
            let(a,r)=lower_recipe(b).unwrap();let roles=r.map(str::to_owned);
            for i in 0..16{if a[i]!=0x58{continue;}
                assert!(lower("MnR03C00R01","mn_headwaters",[bx*4+i as i32%4,28+i as i32/4],b,&a,0x58,&roles,3));
                use super::super::r20_buoy::{self,NATIVE_STOCK_DAY,STOCK_NIGHT,STOCK_DAY};
                let indices=b"0022222220023322222300322230013222301003220311032220333022220020".map(|v|v-b'0');
                for (light,source) in [(Light::Day,NATIVE_STOCK_DAY),(Light::Morning,NATIVE_STOCK_DAY),(Light::Night,STOCK_NIGHT)]{
                    let mut t=BattleTransitionTile{indices,palette:source,priority_from_row:None};
                    assert!(r20_buoy::paint_original_stock(&mut t,light));
                    assert_eq!(t.indices,indices);assert_ne!(t.palette,source);
                    assert!(!r20_buoy::paint_original_stock(&mut t,light));
                }
                let mut wrong=BattleTransitionTile{indices,palette:STOCK_DAY,priority_from_row:None};
                assert!(!r20_buoy::paint_original_stock(&mut wrong,Light::Day));
                lower_count+=1;
            }
        }
        assert_eq!((top_count,lower_count),(16,40));
    }
}
