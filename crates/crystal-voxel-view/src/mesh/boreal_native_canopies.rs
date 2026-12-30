//! Exact projected modern crown halves of Bemidji's original winter
//! private stock tree family. Original 2D clear identity picks both forms.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::boreal::{BorealTree,half_at,HeadwatersTree,headwaters_half};
pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)->Option<(GroveFamily,f32)>{
    let bank=match map{"MnBemidji"=>"johto_modern","MnR18C00R00"|"MnR18C01R00"|"MnR01C00R00"|"MnR05C00R00"|"MnR05C00R01"|"MnR05C00R02"|"MnRainyRiverIcefields"|"MnElyShorePass"|"MnR06C00R00"|"MnR06C00R01"|"MnR07C00R00"|"MnR07C00R01"|"MnR08C00R00"|"MnR08C00R01"|"MnR08C01R00"|"MnR08C01R01"|"MnR10C00R00"|"MnR20C01R00"|"MnR20C01R01"|"MnR20C00R00"|"MnR20C00R01"|"MnR09C00R00"|"MnR09C00R01"|"MnR09C01R00"|"MnR09C01R01"|"MnR12C00R00"|"MnR12C00R01"|"MnR14C00R00"|"MnR14C00R01"|"MnR14C01R00"|"MnR14C01R01"|"MnR17C00R00"|"MnR17C00R01"|"MnR17C00R02"=>"johto",_=>return None};
    if height!=4||s.tileset_id.as_ref()!=bank||s.metatile_id!=5||
        s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8{return None;}
    if let Some(kind)=headwaters_half(map,p){
        let (clear,scale)=match kind{
            HeadwatersTree::Birch=>(Tree::Birch,0.84),HeadwatersTree::Oak=>(Tree::AtlasOak,0.79),
            HeadwatersTree::Maple=>(Tree::AtlasMaple,0.79),HeadwatersTree::WhitePine=>(Tree::WhitePine,0.91),
            HeadwatersTree::Spruce=>(Tree::ScreenSpruce,1.),HeadwatersTree::Fir=>(Tree::Spruce,0.84),
        };
        return Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale));
    }
    let (clear,scale)=match half_at(map,p)?{
        BorealTree::Tamarack=>(Tree::Tamarack,0.86),BorealTree::Aspen=>(Tree::AtlasAspen,0.82),
        BorealTree::Birch=>(Tree::Birch,0.84),BorealTree::Cedar=>(Tree::ScreenCedar,1.),
        BorealTree::Spruce=>(Tree::ScreenSpruce,1.),BorealTree::WhitePine=>(Tree::WhitePine,0.91),
        BorealTree::Fir=>(Tree::Spruce,0.84),BorealTree::JackPine=>(Tree::WhitePine,0.74),
    };
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn rainy_river_native_forest_source_keeps_species_through_thaw_and_snow(){
    let mut count=0;
    for y in (0..96).step_by(4){for x in (0..128).step_by(2){
        let p=[x,y];let map="MnRainyRiverIcefields";
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
        s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,622);
 }

 #[test]fn route18_native_riparian_crown_owner_keeps_clear_winter_and_water_guard(){
    for(map,w,expected)in[("MnR18C00R00",128,538),("MnR18C01R00",32,138)]{
        let mut count=0;
        for y in (0..176).step_by(4){for x in (0..w).step_by(2){
            let p=[x,y];let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=headwaters_half(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,HeadwatersTree::Birch|HeadwatersTree::Oak|HeadwatersTree::Maple),matches!(clear,Tree::Birch|Tree::AtlasOak|Tree::AtlasMaple));
            s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn pine_lake_source_crowns_keep_seasonal_identity_and_continuous_original_owner(){
    for(map,h,expected)in[("MnR06C00R00",96,506),("MnR06C00R01",80,410),("MnR07C00R00",96,378),("MnR07C00R01",96,376)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let p=[x,y];let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=headwaters_half(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,HeadwatersTree::Birch|HeadwatersTree::Oak|HeadwatersTree::Maple),matches!(clear,Tree::Birch|Tree::AtlasOak|Tree::AtlasMaple));
            s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn driftless_native_full_crown_role_preserves_same_clear_and_snow_species(){
    let mut count=0;
    for y in (0..80).step_by(4){for x in (0..128).step_by(2){
        let map="MnR01C00R00";let p=[x,y];
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let Some(kind)=headwaters_half(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,HeadwatersTree::Birch|HeadwatersTree::Oak|HeadwatersTree::Maple),matches!(clear,Tree::Birch|Tree::AtlasOak|Tree::AtlasMaple));
        s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,504);
 }

 #[test]fn bluff_native_full_crowns_retain_southern_style_one_species_both_climates(){
    for(map,h,expected)in[("MnR05C00R00",96,570),("MnR05C00R01",96,600),("MnR05C00R02",32,216)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=headwaters_half(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,HeadwatersTree::Birch|HeadwatersTree::Oak|HeadwatersTree::Maple),matches!(clear,Tree::Birch|Tree::AtlasOak|Tree::AtlasMaple));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn ely_pass_native_crown_remains_exact_in_clear_and_snow(){
    let mut count=0;
    for y in (0..152).step_by(4){for x in (0..156).step_by(2){
        let p=[x,y];let map="MnElyShorePass";
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
        s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,894);
 }

 #[test]fn headwaters_original_southern_boreal_crowns_keep_species_and_exact_owner(){
    for (map,w,expected) in [("MnR08C00R00",128,388),("MnR08C00R01",128,450),("MnR08C01R00",32,170),("MnR08C01R01",32,96)]{
        let mut count=0;
        for y in (0..96).step_by(4){for x in (0..w).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=headwaters_half(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,HeadwatersTree::Birch|HeadwatersTree::Oak|HeadwatersTree::Maple),matches!(clear,Tree::Birch|Tree::AtlasOak|Tree::AtlasMaple));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn west_itasca_thaw_exact_crown_owner_preserves_clear_and_winter_species(){
    for (map,h,expected) in [("MnR14C00R00",96,558),("MnR14C00R01",32,210)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=half_at(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn eastern_tamarack_thaw_signatures_keep_same_climate_species_and_owners(){
    for (map,h,expected) in [("MnR20C01R00",96,326),("MnR20C01R01",32,190)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=half_at(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn iron_descent_source_guards_preserve_boreal_clear_and_winter_crown_ownership(){
    let mut count=0;
    for y in (0..80).step_by(4){for x in (0..128).step_by(2){
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let p=[x,y];let map="MnR10C00R00";
        let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
        s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,364);
 }

 #[test]fn west_tamarack_native_crown_projection_retains_evergreen_and_deciduous_species(){
    for (map,h,expected) in [("MnR20C00R00",96,392),("MnR20C00R01",32,244)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=half_at(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn all_four_iron_range_native_crown_sheets_keep_exact_species_through_snow(){
    for (map,h,expected) in [("MnR09C00R00",96,502),("MnR09C00R01",48,294),("MnR09C01R00",96,584),("MnR09C01R01",48,352)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=half_at(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn both_gunflint_source_sheets_preserve_climate_species_and_exact_projection(){
    for (map,h,expected) in [("MnR12C00R00",96,598),("MnR12C00R01",32,218)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let Some(kind)=half_at(map,[x,y])else{assert!(screen(map,[x,y],&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x33;assert!(screen(map,[x,y],&s,4,true).is_none());
            count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn route17_original_alternate_needle_crowns_never_become_bare(){
    use crystal_core::northstar::tree_seasons::boreal::alternate_crown;
    let mut count=0;
    for y in (0..96).step_by(4){for x in (0..128).step_by(2){
        let Some(kind)=alternate_crown("MnR17C00R01",[x,y])else{continue;};
        let s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let (c,w)=if kind==BorealTree::Cedar{(Tree::ScreenCedar,Tree::ScreenSnowCedar)}
            else{(Tree::ScreenSpruce,Tree::ScreenSnowSpruce)};
        assert_eq!(screen("MnR17C00R01",[x,y],&s,4,false),Some((GroveFamily::Minnesota{tree:c,kanto:false},1.)));
        assert_eq!(screen("MnR17C00R01",[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:w,kanto:false},1.)));
        count+=1;
    }}
    assert_eq!(count,346);
 }
 #[test]fn route17_three_exact_private_donors_keep_both_seasons_and_source_guard(){
    for (map,h,expected) in [("MnR17C00R00",96,660),("MnR17C00R01",96,778),("MnR17C00R02",32,240)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let Some(kind)=half_at(map,[x,y])else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,
                subtile_row:0,tile_index:0x1e};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.metatile_id=0x4c;assert!(screen(map,[x,y],&s,4,true).is_none());
            count+=1;
        }}
        assert_eq!(count,expected);
    }
 }
 #[test]fn exact_private_route14_projection_is_johto_and_retains_clear_family(){
    for (map,h,expected) in [("MnR14C01R00",96,328),("MnR14C01R01",32,68)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..64).step_by(2){
            let Some(kind)=half_at(map,[x,y])else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_column:(x%4)as u8,
                subtile_row:0,tile_index:0x1e};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
            s.tileset_id="johto_modern".into();assert!(screen(map,[x,y],&s,4,true).is_none());
            count+=1;
        }}
        assert_eq!(count,expected);
    }
 }
 #[test]fn bemidji_private_stock_projection_keeps_exact_clear_and_winter_owners(){
    let mut count=0;
    for y in (0..96).step_by(4){for x in (0..96).step_by(2){
        let Some(kind)=half_at("MnBemidji",[x,y])else{continue;};
        let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:5,
            subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen("MnBemidji",[x,y],&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen("MnBemidji",[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,BorealTree::Tamarack|BorealTree::Aspen|BorealTree::Birch),matches!(clear,Tree::Tamarack|Tree::AtlasAspen|Tree::Birch));
        assert!(screen("MnBemidjiNorthwoods",[x,y],&s,4,true).is_none());
        s.tile_index=0x1f;assert!(screen("MnBemidji",[x,y],&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,488);
 }
}
