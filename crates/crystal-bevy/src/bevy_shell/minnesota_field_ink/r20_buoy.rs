//! The Rainy River chain of native boundary floats surrounds the frozen
//! basin. Preserve the original ring markings and BUOY collision, but
//! frost their water-colored background to match the adjacent seasonal ice.
use super::{BattleTransitionTile,Palette,landscape::Light,winter};
const SHAPE:[u8;64]=*b"0022222220023322222300322230013222301003220311032220333022220020";
fn recipe(bank:&str,block:u16)->Option<[u8;16]> {
    let original=match block {
        0x30 if bank=="mn_winter_tamarack"=>[88,88,88,88,88,88,88,88,88,88,20,20,88,88,20,20],
        0x31=>[88,88,88,88,88,88,88,88,20,20,20,20,20,20,20,20],
        0x38 if bank=="mn_winter_tamarack"=>[88,88,20,20,88,88,20,20,88,88,88,88,88,88,88,88],
        0x39 if bank=="mn_winter_tamarack"=>[20,20,20,20,20,20,20,20,88,88,88,88,88,88,88,88],
        0x3a if bank=="mn_winter_tamarack"=>[20,20,88,88,20,20,88,88,88,88,88,88,88,88,88,88],
        0xb8 if bank=="mn_tamarack_thaw"=>[20,20,20,20,20,20,20,20,88,88,88,88,88,88,88,88],
        0xb9 if bank=="mn_tamarack_thaw"=>[20,20,88,88,20,20,88,88,88,88,88,88,88,88,88,88],
        0x8c if bank=="mn_tamarack_thaw"=>[237,237,237,237,237,237,237,237,20,20,20,20,20,20,20,20],
        0x8e if bank=="mn_tamarack_thaw"=>[237,237,20,20,237,237,20,20,237,237,237,237,237,237,237,237],
        _=>return None,
    };
    Some(original)
}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    let map_bank=matches!(name,"MnR20C00R00"|"MnR20C00R01")&&bank=="mn_winter_tamarack"
        || matches!(name,"MnR20C01R00"|"MnR20C01R01")&&bank=="mn_tamarack_thaw";
    map_bank&&role==Some("BUOY")&&x<4&&y<4
        && (glyph==0x58&&palette==3||glyph==0xed&&palette==11&&bank=="mn_tamarack_thaw")
        && recipe(bank,block).is_some_and(|r|r==art&&r[y*4+x]==glyph)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,light:Light)->bool {
    let indices=SHAPE.map(|q|q-b'0');
    if tile.indices!=indices||tile.priority_from_row.is_some()||tile.palette!=light.illuminate(winter::WATER){return false;}
    // Match the real frozen basin's blue ice backdrop (including the dark
    // RTC phase), but keep the chain visibly distinct from traversable ice.
    let day:Palette=[[187,222,237],[177,207,224],[140,178,201],[77,119,155]];
    tile.palette=match light{
        Light::Night=>[[91,119,163],[82,112,155],[66,95,136],[42,70,114]],
        _=>light.illuminate(day),
    };
    true
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn rainy_buoy_snow_owns_exact_ring_aliases_not_water(){
        let mut count=0;
        for (bank,name,blocks) in [("mn_winter_tamarack","MnR20C00R00",vec![0x30,0x31,0x38,0x39,0x3a]),("mn_tamarack_thaw","MnR20C01R00",vec![0x31,0x8c,0x8e,0xb8,0xb9])]{
            for b in blocks{let a=recipe(bank,b).unwrap();for i in 0..16{
                let g=a[i];if !matches!(g,0x58|0xed){continue;}let palette=if g==0x58{3}else{11};
                assert!(authentic(name,bank,b,&a,g,i%4,i/4,Some("BUOY"),palette));
                assert!(!authentic(name,bank,b,&a,g,i%4,i/4,Some("WATER"),palette));
                assert!(!authentic(name,bank,b,&a,g,i%4,i/4,Some("ICE"),palette));
                for light in [Light::Day,Light::Night]{
                    let indices=SHAPE.map(|q|q-b'0');
                    let mut tile=BattleTransitionTile{indices,palette:light.illuminate(winter::WATER),priority_from_row:None};
                    assert!(paint(&mut tile,light));assert_eq!(tile.indices,indices);
                    assert_eq!(tile.palette[0],super::super::dynamic_ice::palette(matches!(light,Light::Night))[0]);
                    assert_ne!(tile.palette[0],tile.palette[3]);assert!(!paint(&mut tile,light));
                }
                count+=1;
            }}
        }
        assert!(count>80);
    }
}
