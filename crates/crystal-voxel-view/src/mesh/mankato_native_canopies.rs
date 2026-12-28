//! Exact original Mankato/Rochester windbreak and linked Route3 pine-half plots.
//! Receipts from fresh base624 raw WALL source recipes; the live projection
//! folds complete private crowns into Johto stock 05, so owner and local
//! coordinates are used only *after* that exact complete plot is verified.
use crate::foliage::{GroveFamily, Tree};
use crystal_render_api::VisualTileSource;
pub(super) fn screen(
    map: &str,
    p: [i32; 2],
    s: &VisualTileSource,
    height: usize,
    snow: bool,
) -> Option<(GroveFamily, f32)> {
    if height != 4
        || !(s.tileset_id.as_ref()=="johto" || (map=="MnRochester" && s.tileset_id.as_ref()=="johto_modern"))
        || s.metatile_id != 5
        || s.tile_index != 0x1e
        || s.subtile_row != 0
        || s.subtile_column != p[0].rem_euclid(4) as u8
        || !matches!(s.subtile_column, 0 | 2)
    {
        return None;
    }
    use crystal_core::northstar::tree_seasons::{native_windbreak,WindbreakTree};
    let receipt=native_windbreak(map,p)?;
    let (clear,scale)=match receipt.tree {
        WindbreakTree::Oak=>(Tree::Oak,0.79),
        WindbreakTree::Maple=>(Tree::Maple,0.79),
        WindbreakTree::Cedar=>(Tree::ScreenCedar,1.0),
        WindbreakTree::Spruce=>(Tree::ScreenSpruce,1.0),
    };
    let tree=if snow {clear.winter_form()} else {clear};
    Some((GroveFamily::Minnesota{tree,kanto:false},scale))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::northstar::tree_seasons::{native_windbreak,WindbreakTree};
    #[test]
    fn actual_rochester_halo_pines_keep_the_same_conifer_family_in_snow() {
        let mut count=0;
        for y in (0..64).step_by(4) {for x in (0..20).step_by(2) {
            let p=[x,y];let Some(h)=native_windbreak("MnRochester",p) else{continue;};
            let mut source=VisualTileSource {tileset_id:"johto_modern".into(),metatile_id:5,
                subtile_column:(x%4) as u8,subtile_row:0,tile_index:0x1e};
            let t=match h.tree {WindbreakTree::Spruce=>Tree::ScreenSpruce,WindbreakTree::Cedar=>Tree::ScreenCedar,_=>panic!("actual pine")};
            for snow in [false,true] {assert_eq!(screen("MnRochester",p,&source,4,snow),
                Some((GroveFamily::Minnesota{tree:if snow{t.winter_form()}else{t},kanto:false},1.)));}
            assert!(screen("MnR02C00R00",p,&source,4,true).is_none());
            source.metatile_id=0x9d;assert!(screen("MnRochester",p,&source,4,true).is_none());count+=1;
        }}
        assert_eq!(count,80);
    }

    #[test]
    fn exact_native_gate_and_route_receipts_agree_with_shared_family() {
        let source=|p:[i32;2],tile_index| VisualTileSource {tileset_id:"johto".into(),metatile_id:5,
            subtile_column:p[0].rem_euclid(4) as u8,subtile_row:0,tile_index};
        let mut count=[0;2];
        for map in ["MnMankato","MnR03C00R01","MnR03C00R00"] {
            for y in (0..96).step_by(4) { for x in (0..96).step_by(2) {
                let p=[x,y]; let Some(receipt)=native_windbreak(map,p) else {continue;};
                let (t,scale)=match receipt.tree {
                    WindbreakTree::Oak=>(Tree::Oak,0.79),WindbreakTree::Maple=>(Tree::Maple,0.79),
                    WindbreakTree::Cedar=>(Tree::ScreenCedar,1.0),WindbreakTree::Spruce=>(Tree::ScreenSpruce,1.0),
                };
                count[usize::from(scale==0.79)]+=1;
                for snow in [false,true] {
                    assert_eq!(screen(map,p,&source(p,0x1e),4,snow),Some((GroveFamily::Minnesota{
                        tree:if snow {t.winter_form()}else{t},kanto:false},scale)));
                }
                assert!(screen(map,p,&source(p,0x05),4,false).is_none());
                assert!(screen(map,p,&source(p,0x1e),2,false).is_none());
                assert!(screen("MnR20C00R00",p,&source(p,0x1e),4,true).is_none());
            }}
        }
        assert_eq!(count,[378,110]);
        for p in [[36,12],[24,20],[40,20]] {
            assert!(screen("MnR03C00R01",p,&source(p,0x1e),4,false).is_none());
        }
    }
}
