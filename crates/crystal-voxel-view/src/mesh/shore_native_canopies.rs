//! The native front tree chooses the species on each side of a stand.
//! Vary its height in groves along the North Shore and at exposed lips.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::shore::{ShoreTree,half_at};
pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)->Option<(GroveFamily,f32)>{
    let correct_bank=match map{
        "MnDuluth"=>matches!(s.tileset_id.as_ref(),"mn_duluth_expanded"|"johto_modern"),
        "MnDevilsKettle"|"MnR11C00R00"|"MnR11C00R01"|"MnR11C00R02"|"MnR11C00R03"|"MnR11C01R00"|"MnR11C01R03"|"MnR13C00R00"|"MnR13C00R01"|"MnR13C00R02"=>s.tileset_id.as_ref()=="johto",
        _=>false,
    };
    if height!=4||!correct_bank
        ||s.metatile_id!=5||s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8{return None;}
    let (clear,scale)=match half_at(map,p)?{
        ShoreTree::Aspen=>(Tree::AtlasAspen,0.82),
        ShoreTree::JackPine=>(Tree::WhitePine,0.74), // compact wind-carved pine
        ShoreTree::Cedar=>(Tree::ScreenCedar,1.),
        ShoreTree::WhitePine=>(Tree::WhitePine,0.91),
        ShoreTree::Fir=>(Tree::Spruce,0.84), // pointed fir silhouette
        ShoreTree::Spruce=>(Tree::ScreenSpruce,1.),
        ShoreTree::Tamarack=>(Tree::Tamarack,0.86),
    };
    // Shorter, wind-pruned leaders flank the exposed lip. Preserve the
    // species, seasonal form and original stand on both sides of the river.
    let spray = super::terrace_regions::north_shore::exposure(
        map,
        [p[0] as f32 + 1., p[1] as f32 + 2.],
    );
    let (clear, growth) = if crate::minnesota::chunk(map) == Some("MnR11")
        || map == "MnDevilsKettle"
    {
        use super::new_bark::{lattice, meadow_noise};

        let [dx, dz] = crate::minnesota::habitat::origin(map);
        let x = p[0] as f32 + dx;
        let z = p[1] as f32 + dz;
        let grove = meadow_noise(x * 0.074, z * 0.061);
        let individual = lattice(x as i32, z as i32) - 0.5;
        // Keep the deciduous crowns and the same species in winter.
        // Taller solitary leaders break up the dense evergreen screen.
        let mature = grove + individual * 0.62 > 0.22 && spray < 0.42;
        let tree = match clear {
            Tree::ScreenSpruce if mature => Tree::Spruce,
            Tree::ScreenCedar if mature => Tree::AtlasCedar,
            _ => clear,
        };
        let wind = ((x - 64.) / 42.).clamp(0., 1.);
        (tree, 1.035 + 0.34 * grove + 0.28 * individual - 0.13 * wind)
    } else {
        (clear, 1.)
    };
    let height = scale * growth * (1. - 0.36 * spray);
    let tree = if snow { clear.winter_form() } else { clear };
    Some((GroveFamily::Minnesota { tree, kanto: false }, height))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn kettle_natural_forest_source_matches_shore_clear_and_snow_without_rim_claims(){
    let mut count=0;
    for y in (0..72).step_by(4){for x in (0..80).step_by(2){
        let p=[x,y];let map="MnDevilsKettle";
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_row:0,subtile_column:(x%4)as u8,tile_index:0x1e};
        let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
        let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,ShoreTree::Aspen|ShoreTree::Tamarack),matches!(clear,Tree::AtlasAspen|Tree::Tamarack));
        s.metatile_id=0x33;assert!(screen(map,p,&s,4,true).is_none());count+=1;
    }}
    assert_eq!(count,354);
 }

 #[test]fn route11_authentic_motorless_woodland_retains_evergreens_and_deciduous_source(){
    for(map,w,expected)in[("MnR11C00R00",128,608),("MnR11C00R01",128,358),("MnR11C00R02",128,432),
        ("MnR11C00R03",128,702),("MnR11C01R00",16,28),("MnR11C01R03",96,8)]{
        let mut count=0;
        for y in (0..96).step_by(4){for x in (0..w).step_by(2){
            let p=[x,y];let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_row:0,subtile_column:(x%4)as u8,tile_index:0x1e};
            let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,ShoreTree::Aspen|ShoreTree::Tamarack),matches!(clear,Tree::AtlasAspen|Tree::Tamarack));
            s.tileset_id="johto_modern".into();assert!(screen(map,p,&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn north_shore_route_private_source_owners_keep_both_climates_and_exact_guard(){
    for (map,h,expected) in [("MnR13C00R00",96,666),("MnR13C00R01",96,420),("MnR13C00R02",64,568)]{
        let mut count=0;
        for y in (0..h).step_by(4){for x in (0..128).step_by(2){
            let p=[x,y];let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,subtile_row:0,subtile_column:(x%4)as u8,tile_index:0x1e};
            let Some(kind)=half_at(map,p)else{assert!(screen(map,p,&s,4,false).is_none());continue;};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,p,&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen(map,p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert_eq!(matches!(kind,ShoreTree::Aspen|ShoreTree::Tamarack),matches!(clear,Tree::AtlasAspen|Tree::Tamarack));
            s.tileset_id="johto_modern".into();assert!(screen(map,p,&s,4,true).is_none());count+=1;
        }}
        assert_eq!(count,expected);
    }
 }

 #[test]fn duluth_source_preserves_evergreen_or_deciduous_for_each_actual_half(){
    let mut count=0;
    for y in (0..184).step_by(4){for x in (0..256).step_by(2){
        let p=[x,y];let Some(kind)=half_at("MnDuluth",p)else{continue;};
        let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:5,subtile_row:0,subtile_column:(x%4)as u8,tile_index:0x1e};
        let (GroveFamily::Minnesota{tree: clear,..},scale)=screen("MnDuluth",p,&s,4,false).unwrap()else{panic!()};
        assert_eq!(screen("MnDuluth",p,&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
        assert_eq!(matches!(kind,ShoreTree::Aspen|ShoreTree::Tamarack),matches!(clear,Tree::AtlasAspen|Tree::Tamarack));
        assert!(screen("MnGrandMarais",p,&s,4,false).is_none());
        s.tile_index=0x1f;
        assert!(screen("MnDuluth",p,&s,4,true).is_none());
        count+=1;
    }}
    assert_eq!(count,1198);
 }
}

