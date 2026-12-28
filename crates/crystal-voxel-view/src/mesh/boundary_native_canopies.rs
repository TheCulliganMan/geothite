//! Source-authenticated BWCA evergreen half plots. Their original native
//! complete all-WALL recipe has already been accepted by the projection,
//! but its donor source is now Johto 05. Restore only the authentic owner.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;

pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)> {
    if height!=4 || s.tileset_id.as_ref()!="johto" || s.metatile_id!=5
        || s.tile_index!=0x1e || s.subtile_row!=0
        || s.subtile_column!=p[0].rem_euclid(4) as u8 {return None;}
    let h=crystal_core::northstar::tree_seasons::boundary::half_at(map,p[0],p[1])?;
    use crystal_core::northstar::tree_seasons::WindbreakTree::*;
    let clear=match h.tree {Spruce=>Tree::ScreenSpruce,Cedar=>Tree::ScreenCedar,_=>return None};
    let tree=if snow{clear.winter_form()}else{clear};
    Some((GroveFamily::Minnesota{tree,kanto:false},if h.short{0.76}else{1.0}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn native_bwca_902_physical_halves_remain_evergreen_year_round(){
        let mut n=0;
        for y in (0..96).step_by(4){for x in (0..128).step_by(2) {
            let p=[x,y];
            let Some(h)=crystal_core::northstar::tree_seasons::boundary::half_at("MnBoundaryWaters",x,y) else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:5,tile_index:0x1e,
                subtile_column:(x%4)as u8,subtile_row:0};
            let clear=match h.tree {
                crystal_core::northstar::tree_seasons::WindbreakTree::Spruce=>Tree::ScreenSpruce,
                crystal_core::northstar::tree_seasons::WindbreakTree::Cedar=>Tree::ScreenCedar,
                _=>panic!("native two evergreen silhouettes")
            };
            for winter in [false,true] {assert_eq!(screen("MnBoundaryWaters",p,&s,4,winter),
                Some((GroveFamily::Minnesota{tree:if winter{clear.winter_form()}else{clear},kanto:false},
                    if h.short{0.76}else{1.})));}
            assert!(screen("MnBoundarySafariC00R00",p,&s,4,true).is_none());
            assert!(screen("MnBoundaryWaters",p,&s,2,true).is_none());
            s.metatile_id=0x90;assert!(screen("MnBoundaryWaters",p,&s,4,true).is_none());n+=1;
        }}
        assert_eq!(n,902);
    }
}
