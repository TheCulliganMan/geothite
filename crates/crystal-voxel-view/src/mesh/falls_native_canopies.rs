//! International Falls private 81 forest projects to the historical
//! forest05 giant crown. Preserve its complete source ownership/ground
//! but plant the actual civic painter's four local crown roots.
use super::*;
use super::new_bark::GroveRecipe;
use crystal_core::northstar::lake_groves;

const DONOR:[u16;16]=[0x0c,0x0d,0x0e,0x0f,0x1c,0x1d,0x1e,0x1f,
    0x2c,0x2d,0x2e,0x2f,0x3c,0x3d,0x3e,0x3f];

pub(super) fn split(map:&str,p:[i32;2],cells:&[&VisualTile],g:&GridGeometry,
    placement:TreePlacement,snow:bool)->Option<[GroveRecipe;4]>{
    let crowns=lake_groves::falls_stand(map,p)?;
    if placement.width!=4||placement.height!=4||placement.column+4>g.width||placement.row+4>g.height
        || !(0..16).all(|i|{
            let s=&cells[(placement.row+i/4)*g.width+placement.column+i%4].source;
            s.tileset_id.as_ref()=="forest"&&s.metatile_id==5&&s.subtile_row==i as u8/4
                &&s.subtile_column==i as u8%4&&s.tile_index==DONOR[i]
        }){return None;}
    Some(std::array::from_fn(|i|{
        let (dx,dy)=(i%2*2,i/2*2);
        let (w,_,n,_)=g.bounds(placement.column+dx,placement.row+dy);
        let (family,scale)=super::lake_native_canopies::family(crowns[i],snow);
        GroveRecipe{
            family,bounds:[w,w+2.*g.tile_width,n,n+2.*g.tile_height],
            base_height:placement.base_height,tile_height:g.tile_height*scale*0.75,
            coordinates:[p[0]+dx as i32,p[1]+dy as i32],
            // No synthetic extra understory. Each actual movement square
            // is its own complete root domain within the original 4x4.
            neighbors:[false;4],understory_bounds:None,coverage_fade:true,
        }
    }))
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]fn original_falls_giant_donor_splits_four_native_roots_only_inside_its_original_plot(){
    let g=GridGeometry{width:4,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let mut tiles:Vec<_>=(0..16).map(|i|VisualTile{
        column:(i%4)as u32,row:(i/4)as u32,
        source:VisualTileSource{tileset_id:"forest".into(),metatile_id:5,subtile_row:(i/4)as u8,
            subtile_column:(i%4)as u8,tile_index:DONOR[i]},
        texture:Default::default(),priority:false,animation_frames:None
    }).collect();
    let p=TreePlacement{column:0,row:0,width:4,height:4,base_height:3.25,ground_tile_index:5,ground_metatile_id:None,rounded:true,outline_mask:true,remove_all_ground:true,card_thickness:0.};
    let cells:Vec<_>=tiles.iter().collect();
    let clear=split("MnInternationalFalls",[0,0],&cells,&g,p,false).unwrap();
    let snow=split("MnInternationalFalls",[0,0],&cells,&g,p,true).unwrap();
    for i in 0..4{
        assert_eq!(clear[i].bounds,snow[i].bounds);
        assert_eq!(clear[i].base_height,3.25);
        assert_eq!(clear[i].base_height,snow[i].base_height);
        assert_eq!(clear[i].coordinates,[(i%2*2)as i32,(i/2*2)as i32]);
        assert_eq!(clear[i].bounds,[(i%2*16)as f32,((i%2+1)*16)as f32,(i/2*16)as f32,((i/2+1)*16)as f32]);
        assert_eq!(clear[i].tile_height,snow[i].tile_height);
        assert!(matches!((clear[i].family,snow[i].family),(crate::foliage::GroveFamily::Minnesota{tree:clear,..},crate::foliage::GroveFamily::Minnesota{tree:snow,..})if clear.winter_form()==snow));
    }
    assert!(split("MnEly",[0,0],&cells,&g,p,false).is_none());
    assert!(split("MnInternationalFalls",[0,0],&cells,&g,TreePlacement{width:2,..p},false).is_none());
    tiles[7].source.tile_index=0x00;
    assert!(split("MnInternationalFalls",[0,0],&tiles.iter().collect::<Vec<_>>(),&g,p,true).is_none());
 }
}
