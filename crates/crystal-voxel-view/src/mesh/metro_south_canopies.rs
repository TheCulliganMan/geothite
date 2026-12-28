//! Actual Minneapolis south city boundary tree motif, including the
//! connected Route3 northern bridge camera halo. The private native
//! Modern $05 complete wall has already been authenticated by projection.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::metro_south::{CityTree,half_at,paul_at};
pub(super) fn screen(map:&str,p:[i32;2],source:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)> {
    let kanto=map=="MnStPaul";
    let family=if kanto{
        if height!=2||source.tileset_id.as_ref()!="kanto"||source.metatile_id!=0x0f||source.tile_index!=0x40
            ||source.subtile_row!=p[1].rem_euclid(4)as u8||source.subtile_column!=p[0].rem_euclid(4)as u8{return None;}
        paul_at(map,p[0],p[1],0x0f).or_else(||paul_at(map,p[0],p[1],0x13))?
    }else{
        if height!=4||source.tileset_id.as_ref()!="johto_modern"||source.metatile_id!=5
            ||source.tile_index!=0x1e||source.subtile_row!=0||source.subtile_column!=p[0].rem_euclid(4)as u8{return None;}
        half_at(map,p[0],p[1])?
    };
    let(clear,scale)=match family {
        CityTree::WhitePine=>(Tree::WhitePine,0.74),CityTree::Birch=>(Tree::Birch,0.74),
    };
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto},scale))
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn actual_city_edges_use_the_shared_modern_and_kanto_native_crown_owners(){
        let mut total=[0,0];
        for y in (0..128).step_by(4){for x in (0..160).step_by(2){
            let Some(kind)=half_at("MnMinneapolis",x,y)else{continue;};
            let s=VisualTileSource{tileset_id:"johto_modern".into(),metatile_id:5,tile_index:0x1e,
                subtile_column:(x%4)as u8,subtile_row:0};
            let tree=if kind==CityTree::Birch{Tree::Birch}else{Tree::WhitePine};
            assert_eq!(screen("MnMinneapolis",[x,y],&s,4,true),
                Some((GroveFamily::Minnesota{tree:tree.winter_form(),kanto:false},0.74)));
            total[0]+=1;
        }}
        for y in (0..136).step_by(2){for x in (0..160).step_by(2){
            let Some(kind)=paul_at("MnStPaul",x,y,0x0f).or_else(||paul_at("MnStPaul",x,y,0x13))else{continue;};
            let mut s=VisualTileSource{tileset_id:"kanto".into(),metatile_id:0x0f,tile_index:0x40,subtile_column:(x%4)as u8,subtile_row:(y%4)as u8};
            let tree=if kind==CityTree::Birch{Tree::Birch}else{Tree::WhitePine};
            for snow in [false,true]{assert_eq!(screen("MnStPaul",[x,y],&s,2,snow),
                Some((GroveFamily::Minnesota{tree:if snow{tree.winter_form()}else{tree},kanto:true},0.74)));}
            s.metatile_id=0x13;s.tile_index=0x2a;
            assert!(screen("MnStPaul",[x,y],&s,2,true).is_none());
            total[1]+=1;
        }}
        assert_eq!(total,[318,1000]);
    }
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
