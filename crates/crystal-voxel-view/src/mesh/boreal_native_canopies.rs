//! Exact projected modern crown halves of Bemidji's original winter
//! private stock tree family. Original 2D clear identity picks both forms.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::boreal::{BorealTree,half_at};
pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)->Option<(GroveFamily,f32)>{
    if height!=4||s.tileset_id.as_ref()!="johto_modern"||s.metatile_id!=5||
        s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8{return None;}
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
