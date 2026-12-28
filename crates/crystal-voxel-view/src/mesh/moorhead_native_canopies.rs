//! Moorhead's real stock modern crown plots use the same visible front
//! species as the approved classic Prairie art. Jack pine is compact in
//! the native drawing, represented by a shorter existing pine family.
use crate::foliage::{GroveFamily,Tree};
use crystal_render_api::VisualTileSource;
use crystal_core::northstar::tree_seasons::moorhead::{PrairieTree,half_at};

pub(super) fn screen(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)
    ->Option<(GroveFamily,f32)>{
    if height!=4||!matches!(s.tileset_id.as_ref(),"johto"|"johto_modern")||s.metatile_id!=5
        ||s.tile_index!=0x1e||s.subtile_row!=0||s.subtile_column!=p[0].rem_euclid(4)as u8
        {return None;}
    let kind=half_at(map,p[0],p[1])?;
    let(clear,scale)=match kind {
        PrairieTree::JackPine=>(Tree::WhitePine,0.74),PrairieTree::WhitePine=>(Tree::WhitePine,0.91),
        PrairieTree::Cedar=>(Tree::AtlasCedar,0.83),PrairieTree::Oak=>(Tree::AtlasOak,0.85),
        PrairieTree::Aspen=>(Tree::AtlasAspen,0.85),PrairieTree::Maple=>(Tree::AtlasMaple,0.85),
        PrairieTree::Birch=>(Tree::Birch,0.85),PrairieTree::Willow=>(Tree::Willow,0.85),
    };
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn source_moorhead_conifer_row_remains_evergreen_and_ground_footprint_fixed(){
        let(mut count,mut needles)=(0,0);
        for y in (0..48).step_by(4){for x in (0..64).step_by(2){
            let p=[x,y];let Some(kind)=half_at("MnMoorhead",x,y)else{continue;};
            for bank in ["johto_modern","johto"]{
                let mut s=VisualTileSource{tileset_id:bank.into(),metatile_id:5,tile_index:0x1e,
                    subtile_column:(x%4)as u8,subtile_row:0};
                let (GroveFamily::Minnesota{tree:clear,..},scale)=screen("MnMoorhead",p,&s,4,false).unwrap()
                    else{panic!("native tree")};
                let (GroveFamily::Minnesota{tree:winter,..},winter_scale)=screen("MnMoorhead",p,&s,4,true).unwrap()
                    else{panic!("native seasonal tree")};
                assert_eq!(winter,clear.winter_form());assert_eq!(scale,winter_scale);
                let is_conifer=matches!(kind,PrairieTree::JackPine|PrairieTree::WhitePine|PrairieTree::Cedar);
                assert_eq!(is_conifer,matches!(clear,Tree::WhitePine|Tree::AtlasCedar));
                if bank=="johto_modern"{needles+=usize::from(is_conifer);count+=1;}
                assert!(screen("MnRochester",p,&s,4,true).is_none());
                assert!(screen("MnMoorhead",p,&s,2,true).is_none());
                s.metatile_id=0x9d;assert!(screen("MnMoorhead",p,&s,4,true).is_none());
            }
        }}
        assert_eq!((count,needles),(80,23));
    }
}
