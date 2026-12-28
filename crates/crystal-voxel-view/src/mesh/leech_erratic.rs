//! Exact physical owner of the Leech Lake island's original glacial erratic.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::leech_erratic as source;
#[path="leech_erratic_art.rs"]
mod art;
const LABEL:&str="northstar/leech-island-erratic";

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool]){
    let local=|t:&VisualTile|frame.scenery_grid_origin_at(t.column,t.row)+IVec2::new(t.column as i32,t.row as i32);
    let Some(tile)=cells.iter().find(|t|frame.scenery_map_at(t.column,t.row)=="MnLeechLake"&&local(t).to_array()==source::ORIGIN)else{return;};
    let (l,t)=(tile.column as usize,tile.row as usize);
    if l+4>g.width||t+4>g.height{return;}
    let base=mesh.footing_heights[t*g.width+l];
    for y in 0..4{for x in 0..4{
        let i=(t+y)*g.width+l+x;let a=cells[i];let s=&a.source;let q=local(a);
        if claimed[i]||mesh.authored_cells[i].is_some()
            ||(mesh.footing_heights[i]-base).abs()>0.001
            ||!source::capture(frame.scenery_map_at(a.column,a.row),&s.tileset_id,q.x,q.y,s.metatile_id,
                usize::from(s.subtile_column),usize::from(s.subtile_row),s.tile_index)
        {return;}
    }}
    let (west,_,north,_)=g.bounds(l,t);
    let snow=crate::minnesota::frame_snow_cover(frame,"MnLeechLake",[102.,62.])>=0.5;
    for y in 0..4{for x in 0..4{
        // Existing dry forest/lawn backing receives its own seasonal
        // substrate instead of the entire original flat rock picture.
        let (w,e,n,s)=g.bounds(l+x,t+y);
        let k=0.95+0.02*((x*3+y*5)%4)as f32;
        let c=if snow{[0.78*k,0.87*k,0.93*k,1.]}else{[0.28*k,0.43*k,0.17*k,1.]};
        append_solid_quad(&mut mesh.solid,[[w,base,n],[w,base,s],[e,base,s],[e,base,n]],[0.,1.,0.],c);
    }}
    for (q,c) in art::faces(snow){
        let a=q.map(|[x,y,z]|Vec3::new(west+x*g.tile_width,base+y*g.tile_height,north+z*g.tile_height));
        let normal=(a[1]-a[0]).cross(a[2]-a[0]).normalize_or_zero();
        if normal.length_squared()>0.5{append_solid_quad(&mut mesh.solid,a.map(|p|p.to_array()),normal.to_array(),c);}
    }
    for y in t..t+4{claimed[y*g.width+l..y*g.width+l+4].fill(true);}
    mark_authored_rect(mesh,g,[l,t,4,4],LABEL);
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn authentic_rock_claims_only_its_16_native_cells_and_keeps_footing(){
        use crate::mesh::tests as fixture;
        let src=source::RECIPE.into_iter().enumerate().map(|(i,g)|{
            let mut s=fixture::source_with_tile(0x86,(i%4)as u8,(i/4)as u8,g);
            s.tileset_id="mn_headwaters".into();s
        }).collect();
        let mut f=fixture::frame(4,4,src);f.map_id="MnLeechLake".into();f.grid_origin=IVec2::new(100,60);
        let g=GridGeometry{width:4,height:4,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        let build=|f:&VisualWorldFrame|{
            let mut mesh=TerrainMeshData{authored_cells:vec![None;16],footing_heights:vec![0.;16],..Default::default()};
            let mut claimed=vec![false;16];
            append(&mut mesh,f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claimed);
            (mesh,claimed)
        };
        f.snow_ground=Some(false);let (clear,claims)=build(&f);assert!(claims.iter().all(|v|*v));
        f.snow_ground=Some(true);let (snow,claims)=build(&f);assert!(claims.iter().all(|v|*v));
        assert_eq!(clear.footing_heights,snow.footing_heights);assert_eq!(snow.footing_heights,[0.;16]);
        assert!(snow.solid.positions.len()>clear.solid.positions.len());
        assert!(snow.solid.colors.contains(&art::SNOW));
        assert!(snow.authored_cells.iter().all(|v|*v==Some(LABEL)));
        f.tiles[9].source.tile_index=5;
        let (wrong,claims)=build(&f);assert!(claims.iter().all(|v|!*v));assert!(wrong.solid.positions.is_empty());
    }
}
