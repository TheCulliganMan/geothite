//! Actual Minneapolis south city boundary tree motif, including the
//! connected Route3 northern bridge camera halo. The private native
//! Modern $05 complete wall has already been authenticated by projection.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::metro_south::{CityTree,half_at};
pub(super) fn screen(map:&str,p:[i32;2],source:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)> {
    if height!=4||source.tileset_id.as_ref()!="johto_modern"||source.metatile_id!=5
        ||source.tile_index!=0x1e||source.subtile_row!=0||source.subtile_column!=p[0].rem_euclid(4)as u8
        {return None;}
    let(clear,scale)=match half_at(map,p[0],p[1])?{
        CityTree::WhitePine=>(Tree::WhitePine,0.74),CityTree::Birch=>(Tree::Birch,0.74),
    };
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale))
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn actual_south_city_half_sources_match_the_classic_pine_birch_motif(){
        let(mut pine,mut birch)=(0,0);
        for y in [120,124]{for x in (0..160).step_by(2){
            let p=[x,y];let Some(kind)=half_at("MnMinneapolis",x,y)else{continue;};
            let mut s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:5,
                tile_index:0x1e,subtile_column:(x%4)as u8,subtile_row:0};
            let clear=match kind {CityTree::WhitePine=>{pine+=1;Tree::WhitePine},
                CityTree::Birch=>{birch+=1;Tree::Birch}};
            for snow in [false,true]{assert_eq!(screen("MnMinneapolis",p,&s,4,snow),
                Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},0.74)));}
            assert!(screen("MnR03C00R00",p,&s,4,true).is_none());
            s.metatile_id=0x80;assert!(screen("MnMinneapolis",p,&s,4,true).is_none());
        }}
        assert_eq!((pine,birch),(88,8));
    }
}
