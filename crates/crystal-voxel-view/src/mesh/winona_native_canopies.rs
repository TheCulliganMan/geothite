//! Restore genuine Winona canal pine families and retain the existing
//! classic civic mixed stand on ordinary full tree drawings.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::winona::{CivicTree,half_at};

pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)>{
    if height!=4||s.tileset_id.as_ref()!=if matches!(map,"MnStCloud"|"MnRochester"){"johto_modern"}else{"johto"}||s.metatile_id!=5
        ||s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8
        {return None;}
    let (raw,kind)=half_at(map,p[0],p[1])?;
    let clear=match kind {
        CivicTree::Spruce=>Tree::ScreenSpruce,
        CivicTree::Cedar if raw==0x89=>Tree::ScreenCedar,
        CivicTree::Cedar=>Tree::AtlasCedar,
        CivicTree::Oak=>Tree::AtlasOak,CivicTree::Aspen=>Tree::AtlasAspen,
        CivicTree::Maple=>Tree::AtlasMaple,CivicTree::WhitePine=>Tree::WhitePine,
        CivicTree::Birch=>Tree::Birch,
    };
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},
        if raw==0x89 {0.90}else{0.85}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn actual_rochester_stock_civic_does_not_overlap_the_evergreen_screen(){
        let mut n=0;
        for y in (0..64).step_by(4){for x in (0..80).step_by(2){
            let Some((raw,_))=half_at("MnRochester",x,y)else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:raw,
                subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen("MnRochester",[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen("MnRochester",[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            assert!(crystal_core::northstar::tree_seasons::native_windbreak("MnRochester",[x,y]).is_none());
            s.metatile_id=0x01;assert!(screen("MnRochester",[x,y],&s,4,true).is_none());
            s.metatile_id=raw;s.tileset_id="johto".into();assert!(screen("MnRochester",[x,y],&s,4,true).is_none());n+=1;
        }}
        assert_eq!(n,130);
    }
    #[test]fn actual_st_cloud_modern_stock_keeps_civic_clear_and_winter_crowns(){
        let mut count=0;
        for y in (0..72).step_by(4){for x in (0..96).step_by(2){
            let Some((raw,_))=half_at("MnStCloud",x,y)else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:raw,
                subtile_column:(x%4)as u8,subtile_row:0,tile_index:0x1e};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen("MnStCloud",[x,y],&s,4,false).unwrap()else{panic!()};
            assert_eq!(screen("MnStCloud",[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
            s.tileset_id="johto".into();assert!(screen("MnStCloud",[x,y],&s,4,true).is_none());
            count+=1;
        }}
        assert_eq!(count,254);
    }
    #[test] fn canal_source_never_loses_evergreen_identity_in_winter() {
        let(mut canal,mut stock)=(0,0);
        for y in (0..56).step_by(4){for x in (0..64).step_by(2){
            let p=[x,y];let Some((raw,_))=half_at("MnWinona",x,y)else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,tile_index:0x1e,
                subtile_column:(x%4)as u8,subtile_row:0};
            let (GroveFamily::Minnesota{tree:clear,..},scale)=screen("MnWinona",p,&s,4,false).unwrap()
                else{panic!("native tree")};
            let (GroveFamily::Minnesota{tree:winter,..},winter_scale)=screen("MnWinona",p,&s,4,true).unwrap()
                else{panic!("native seasonal tree")};
            assert_eq!(winter,clear.winter_form());assert_eq!(scale,winter_scale);
            if raw==0x89 {assert!(matches!(clear,Tree::ScreenSpruce|Tree::ScreenCedar));canal+=1;}else{stock+=1;}
            assert!(screen("MnRochester",p,&s,4,true).is_none());
            assert!(screen("MnWinona",p,&s,2,true).is_none());
            s.metatile_id=0x89;assert!(screen("MnWinona",p,&s,4,true).is_none());
        }}
        assert_eq!((canal,stock),(28,70));
    }
}
