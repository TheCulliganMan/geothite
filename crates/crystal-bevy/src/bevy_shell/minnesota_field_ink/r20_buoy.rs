//! The native Rainy River and town boundary float chains surround the frozen
//! basin. Preserve the original ring markings and BUOY collision, but
//! frost their water-colored background to match the adjacent seasonal ice.
use super::{BattleTransitionTile,Palette,landscape::Light,winter};
const SHAPE:[u8;64]=*b"0022222220023322222300322230013222301003220311032220333022220020";
fn recipe(bank:&str,block:u16)->Option<[u8;16]> {
    let original=match block {
        0x07 if bank=="mn_headwaters"=>[50,51,88,88,66,67,88,88,20,20,88,88,20,20,88,88],
        0x32 if bank=="mn_winter_bemidji"=>[88,88,88,88,88,88,88,88,20,20,88,88,20,20,88,88],
        0x34 if bank=="mn_detroit_lakes_glacier_rail"=>[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],
        0x36 if matches!(bank,"mn_winter_bemidji"|"mn_headwaters")=>[20,20,88,88,20,20,88,88,20,20,88,88,20,20,88,88],
        0x30 if matches!(bank,"mn_winter_tamarack"|"mn_detroit_lakes_glacier_rail")=>[88,88,88,88,88,88,88,88,88,88,20,20,88,88,20,20],
        0x31=>[88,88,88,88,88,88,88,88,20,20,20,20,20,20,20,20],
        0x38 if matches!(bank,"mn_winter_tamarack"|"mn_winter_bemidji"|"mn_detroit_lakes_glacier_rail")=>[88,88,20,20,88,88,20,20,88,88,88,88,88,88,88,88],
        0x39 if matches!(bank,"mn_winter_tamarack"|"mn_winter_bemidji"|"mn_detroit_lakes_glacier_rail")=>[20,20,20,20,20,20,20,20,88,88,88,88,88,88,88,88],
        0x3a if matches!(bank,"mn_winter_tamarack"|"mn_winter_bemidji"|"mn_detroit_lakes_glacier_rail")=>[20,20,88,88,20,20,88,88,88,88,88,88,88,88,88,88],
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
        || matches!(name,"MnR20C01R00"|"MnR20C01R01")&&bank=="mn_tamarack_thaw"
        || name=="MnBemidji"&&bank=="mn_winter_bemidji"&&matches!(block,0x32|0x36|0x38|0x39|0x3a)
        || name=="MnDetroitLakes"&&bank=="mn_detroit_lakes_glacier_rail"&&matches!(block,0x30|0x34|0x38|0x39|0x3a)
        || matches!(name,"MnLakeItasca"|"MnMilleLacs")&&bank=="mn_headwaters"&&block==0x07
        || name=="MnLeechLake"&&bank=="mn_headwaters"&&matches!(block,0x07|0x36);
    map_bank&&role==Some("BUOY")&&x<4&&y<4
        && (glyph==0x58&&palette==3||glyph==0xed&&palette==11&&bank=="mn_tamarack_thaw")
        && recipe(bank,block).is_some_and(|r|r==art&&r[y*4+x]==glyph)
}
// The four authentic Mille Lacs western shore plots use the stock ring
// glyph, not traversable water. Frost the full original 36 glyphs only.
pub(super) fn r18_west_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],roles:&[String],palette:u8)->bool {
    if name!="MnR18C00R00"||bank!="mn_r18_shore"||glyph!=0x58||palette!=3{return false;}
    let (expected,recipe,collision)=match (u.div_euclid(4),v.div_euclid(4)){
        (0,20)=>(0x30,[88,88,88,88,88,88,88,88,88,88,20,20,88,88,20,20],["BUOY","BUOY","BUOY","WATER"]),
        (0,21..=23)=>(0x34,[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],["BUOY","WATER","BUOY","WATER"]),
        _=>return false,
    };
    let i=(v.rem_euclid(4)*4+u.rem_euclid(4))as usize;
    block==expected&&art==recipe&&recipe[i]==glyph&&roles.iter().map(String::as_str).eq(collision)
}

// Some authentic town sheets carry the standard native water palette,
// not the regional winter artist's blue ramp. Guard both original
// clock variants exactly, and only on the specifically matched town banks.
pub(super) const STOCK_DAY:Palette=[[115,198,247],[90,189,239],[49,148,222],[41,66,132]];
pub(super) const STOCK_NIGHT:Palette=[[123,115,198],[41,41,140],[24,24,82],[0,0,0]];
pub(super) fn paint(tile:&mut BattleTransitionTile,light:Light,stock:bool)->bool {
    let indices=SHAPE.map(|q|q-b'0');
    let morning=STOCK_DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    let source=if stock{match light{Light::Day=>STOCK_DAY,Light::Night=>STOCK_NIGHT,Light::Morning=>morning}}else{light.illuminate(winter::WATER)};
    if tile.indices!=indices||tile.priority_from_row.is_some()||tile.palette!=source{return false;}
    paint_frozen_ring(tile,light)
}

// The pre-field native daylight water palette is white and vivid GBC
// blue. The regular landscape painter replaces it with STOCK_DAY later.
// Route3's ornamental rim is selected before that pass; authenticate the
// actual loaded raw palette, not the later display pigment. Both day and
// morning share the same original water bank. Existing post-field callers
// continue to use paint() unchanged.
pub(super) const NATIVE_STOCK_DAY:Palette=[[255,255,255],[66,99,255],[8,33,255],[57,57,57]];
pub(super) fn paint_original_stock(tile:&mut BattleTransitionTile,light:Light)->bool {
    let source=if matches!(light,Light::Night){STOCK_NIGHT}else{NATIVE_STOCK_DAY};
    if tile.indices!=SHAPE.map(|q|q-b'0')||tile.priority_from_row.is_some()||tile.palette!=source{return false;}
    paint_frozen_ring(tile,light)
}
fn paint_frozen_ring(tile:&mut BattleTransitionTile,light:Light)->bool {
    // Match the real frozen basin's blue ice backdrop (including the dark
    // RTC phase), but keep the chain visibly distinct from traversable ice.
    let day:Palette=[[187,222,237],[177,207,224],[140,178,201],[77,119,155]];
    tile.palette=match light{
        Light::Night=>[[91,119,163],[82,112,155],[66,95,136],[42,70,114]],
        _=>light.illuminate(day),
    };
    true
}
#[cfg(test)]
#[test]
fn exact_mille_lacs_west_buoy_chain_frosts_only_original_ring_masks(){
    let mut count=0;
    for (y,b,recipe,collision) in [(20,0x30,[88,88,88,88,88,88,88,88,88,88,20,20,88,88,20,20],["BUOY","BUOY","BUOY","WATER"]),(21,0x34,[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],["BUOY","WATER","BUOY","WATER"]),(22,0x34,[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],["BUOY","WATER","BUOY","WATER"]),(23,0x34,[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],["BUOY","WATER","BUOY","WATER"])] {
        let roles=collision.map(str::to_owned);
        for(i,&glyph)in recipe.iter().enumerate(){
            let p=[i as i32%4,y*4+i as i32/4];
            assert_eq!(r18_west_source("MnR18C00R00","mn_r18_shore",b,&recipe,glyph,p,&roles,3),glyph==0x58);
            assert!(!r18_west_source("MnR18C00R01","mn_r18_shore",b,&recipe,glyph,p,&roles,3));
            assert!(!r18_west_source("MnR18C00R00","mn_r18_shore",b,&recipe,glyph,[p[0]+4,p[1]],&roles,3));
            if glyph==0x58 {count+=1;for (light,palette) in [(Light::Day,STOCK_DAY),(Light::Night,STOCK_NIGHT)] {
                let indices=SHAPE.map(|q|q-b'0');let mut tile=BattleTransitionTile{indices,palette,priority_from_row:None};
                assert!(paint(&mut tile,light,true));assert_eq!(tile.indices,indices);assert_ne!(tile.palette,palette);
            }}
        }
    }
    assert_eq!(count,36);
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
                    assert!(paint(&mut tile,light,false));assert_eq!(tile.indices,indices);
                    assert_eq!(tile.palette[0],super::super::dynamic_ice::palette(matches!(light,Light::Night))[0]);
                    assert_ne!(tile.palette[0],tile.palette[3]);assert!(!paint(&mut tile,light,false));
                }
                count+=1;
            }}
        }
        assert!(count>80);
    }
}

#[cfg(test)]
#[test]
fn town_frozen_buoy_chain_reuses_exact_shape_not_open_river(){
    for (name,bank,blocks,stock) in [
        ("MnBemidji","mn_winter_bemidji",vec![0x32,0x36,0x38,0x39,0x3a],false),
        ("MnDetroitLakes","mn_detroit_lakes_glacier_rail",vec![0x30,0x34,0x38,0x39,0x3a],true),
        ("MnLakeItasca","mn_headwaters",vec![7],true),
        ("MnMilleLacs","mn_headwaters",vec![7],true),
        ("MnLeechLake","mn_headwaters",vec![7,0x36],true),
    ]{for b in blocks{let a=recipe(bank,b).unwrap();for i in 0..16 {
        if a[i]!=0x58{continue;}
        assert!(authentic(name,bank,b,&a,0x58,i%4,i/4,Some("BUOY"),3));
        assert!(!authentic("MnMinneapolis","mn_minneapolis_city",b,&a,0x58,i%4,i/4,Some("BUOY"),3));
        assert!(!authentic(name,bank,b,&a,0x58,i%4,i/4,Some("WATER"),3));
        for light in [Light::Day,Light::Night]{
            let indices=SHAPE.map(|q|q-b'0');
            let palette=if stock{if matches!(light,Light::Night){STOCK_NIGHT}else{STOCK_DAY}}else{light.illuminate(winter::WATER)};
            let mut tile=BattleTransitionTile{indices,palette,priority_from_row:None};
            assert!(paint(&mut tile,light,stock));assert_eq!(tile.indices,indices);
        }
    }}}
}
