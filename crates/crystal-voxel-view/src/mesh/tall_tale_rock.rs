//! Native partial-block owner; never claims the three walkable quarters.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::tall_tale_rock as source;
#[path="tall_tale_rock_art.rs"]
mod art;
const LABEL:&str="northstar/tall-tale-trail-rock";

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool]){
    let local=|t:&VisualTile|frame.scenery_grid_origin_at(t.column,t.row)+IVec2::new(t.column as i32,t.row as i32);
    let Some(tile)=cells.iter().find(|t|frame.scenery_map_at(t.column,t.row)=="MnTallTaleTrail"&&local(t).to_array()==source::ORIGIN)else{return;};
    let (l,t)=(tile.column as usize,tile.row as usize);
    if l+4>g.width||t+4>g.height{return;}
    let base=mesh.footing_heights[(t+2)*g.width+l+2];
    for y in 0..4{for x in 0..4{
        let i=(t+y)*g.width+l+x;let a=cells[i];let s=&a.source;let p=local(a);
        if !source::capture(frame.scenery_map_at(a.column,a.row),&s.tileset_id,p.x,p.y,s.metatile_id,
                usize::from(s.subtile_column),usize::from(s.subtile_row),s.tile_index)
            ||source::rock(x,y)&&(claimed[i]||mesh.authored_cells[i].is_some()||(mesh.footing_heights[i]-base).abs()>0.001)
        {return;}
    }}
    let (west,_,north,_)=g.bounds(l+2,t+2);
    let snow=crate::minnesota::frame_snow_cover(frame,"MnTallTaleTrail",[47.,59.])>=0.5;
    for y in 2..4{for x in 2..4{
        let (w,e,n,s)=g.bounds(l+x,t+y);
        let k=0.96+0.02*((x*3+y*5)%3)as f32;
        let c=if snow{[0.79*k,0.88*k,0.94*k,1.]}else{[0.29*k,0.45*k,0.17*k,1.]};
        append_solid_quad(&mut mesh.solid,[[w,base,n],[w,base,s],[e,base,s],[e,base,n]],[0.,1.,0.],c);
    }}
    for(q,c)in art::faces(snow){
        let p=q.map(|[x,y,z]|Vec3::new(west+x*g.tile_width,base+y*g.tile_height,north+z*g.tile_height));
        let n=(p[1]-p[0]).cross(p[2]-p[0]).normalize_or_zero();
        if n.length_squared()>0.5{append_solid_quad(&mut mesh.solid,p.map(|v|v.to_array()),n.to_array(),c);}
    }
    for y in t+2..t+4{claimed[y*g.width+l+2..y*g.width+l+4].fill(true);}
    mark_authored_rect(mesh,g,[l+2,t+2,2,2],LABEL);
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn authentic_mixed_block_claims_only_four_wall_cells_and_keeps_actor_footing(){
        use crate::mesh::tests as fixture;
        let src=source::RECIPE.into_iter().enumerate().map(|(i,g)|fixture::source_with_tile(0x80,(i%4)as u8,(i/4)as u8,g)).collect();
        let mut f=fixture::frame(4,4,src);f.map_id="MnTallTaleTrail".into();f.grid_origin=IVec2::new(44,56);
        let g=GridGeometry{width:4,height:4,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        let build=|f:&VisualWorldFrame|{
            let mut mesh=TerrainMeshData{authored_cells:vec![None;16],footing_heights:vec![0.;16],..Default::default()};
            let mut claimed=vec![false;16];append(&mut mesh,f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claimed);
            (mesh,claimed)
        };
        f.snow_ground=Some(false);let(clear,c)=build(&f);
        f.snow_ground=Some(true);let(snow,s)=build(&f);
        assert_eq!(c,s);assert_eq!(s.iter().filter(|&&v|v).count(),4);
        for i in 0..16{assert_eq!(s[i],source::rock(i%4,i/4));assert_eq!(snow.authored_cells[i],s[i].then_some(LABEL));}
        assert_eq!(clear.footing_heights,snow.footing_heights);assert_eq!(snow.footing_heights,[0.;16]);
        assert!(snow.solid.colors.contains(&art::SNOW));assert!(snow.solid.positions.len()>clear.solid.positions.len());
        f.tiles[0].source.tile_index=6;
        let(wrong,s)=build(&f);assert!(s.iter().all(|v|!*v));assert!(wrong.solid.positions.is_empty());
    }
}
