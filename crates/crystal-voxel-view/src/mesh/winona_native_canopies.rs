//! Restore genuine Winona canal pine families and retain the existing
//! classic civic mixed stand on ordinary full tree drawings.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::winona::{CivicTree,RiverTree,half_at,border_half_at,mouth_half_at};

pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)>{
    if height!=4||s.tileset_id.as_ref()!=if matches!(map,"MnStCloud"|"MnRochester"){"johto_modern"}else{"johto"}||s.metatile_id!=5
        ||s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8
        {return None;}
    if map=="MnMississippiWinonaMouth" {
        let species=mouth_half_at(p[0],p[1])?;
        let clear=match species {
            RiverTree::Willow=>Tree::Willow,RiverTree::Aspen=>Tree::AtlasAspen,
            RiverTree::Birch=>Tree::Birch,RiverTree::Maple=>Tree::AtlasMaple,
            RiverTree::Oak=>Tree::AtlasOak,RiverTree::WhitePine=>Tree::WhitePine,
            RiverTree::Cedar=>Tree::AtlasCedar,RiverTree::JackPine=>Tree::WhitePine,
            RiverTree::Spruce=>Tree::AtlasSpruce,
        };
        return Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},if species==RiverTree::JackPine {0.74}else{0.85}));
    }
    let (raw,kind)=half_at(map,p[0],p[1]).or_else(|| {
        if map=="MnWinona" {border_half_at(p[0],p[1]).map(|t|(5,t))} else {None}
    })?;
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

// The single native 61 block outside the Quilt House is four compact
// HEADBUTT_TREE evergreen crowns, not four tall deciduous city trees.
// The caller has already checked every phase of the complete 2x2 drawing.
pub(super) fn compact_headbutt(
    map: &str, p: [i32;2], s: &VisualTileSource, width:usize, height:usize, snow:bool,
) -> Option<(GroveFamily,f32)> {
    if map != "MnWinona" || width != 2 || height != 2
        || !matches!(p,[24|26,28|30])
        || s.tileset_id.as_ref() != "johto" || s.metatile_id != 0x61
        || s.tile_index != 0x1e
        || [s.subtile_column,s.subtile_row] != p.map(|q|q.rem_euclid(4) as u8)
    {return None;}
    let clear=Tree::ScreenCedar;
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},0.56))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn winona_mouth_and_stock_border_keep_their_warm_tree_in_winter(){
        let mut n=0;
        for (map,w,h) in [("MnMississippiWinonaMouth",64,16),("MnWinona",80,72)]{
            for y in (-16..h).step_by(4){for x in (-16..w).step_by(2){
                let expected=if map=="MnWinona"{border_half_at(x,y).is_some()}else{mouth_half_at(x,y).is_some()};
                if !expected{continue;}
                let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,
                    subtile_column:x.rem_euclid(4)as u8,subtile_row:0,tile_index:0x1e};
                let (GroveFamily::Minnesota{tree:clear,..},scale)=screen(map,[x,y],&s,4,false).unwrap()else{panic!()};
                assert_eq!(screen(map,[x,y],&s,4,true),Some((GroveFamily::Minnesota{tree:clear.winter_form(),kanto:false},scale)));
                s.metatile_id=4;assert!(screen(map,[x,y],&s,4,true).is_none());
                if map=="MnMississippiWinonaMouth"{n+=1;}
            }}
        }
        assert_eq!(n,58);
    }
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
