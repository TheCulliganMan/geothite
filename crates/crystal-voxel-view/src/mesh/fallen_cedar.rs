//! Exact physical FallenCedar owner. Source preimages are the existing
//! blocked plots beneath the real classic landmark, not generic forest.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::fallen_cedar as source;
#[path="fallen_cedar_art.rs"]
mod art;
pub(super) const LABEL: &str = "northstar/preserve-fallen-cedar";

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],
    g:&GridGeometry,claimed:&mut[bool]){
    for s in source::SITES {
        append_site(mesh,frame,cells,g,claimed,s);
    }
}
fn append_site(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],
    g:&GridGeometry,claimed:&mut[bool],site:source::Site){
    let local=|a:&VisualTile|frame.scenery_grid_origin_at(a.column,a.row)+IVec2::new(a.column as i32,a.row as i32);
    let origin=site.foreground();
    let Some(tile)=cells.iter().find(|a|frame.scenery_map_at(a.column,a.row)==site.map&&local(a).to_array()==origin)else{return;};
    let (l,t)=(tile.column as usize,tile.row as usize);
    let w=site.span[0];
    if l+w>g.width||t+4>g.height{return;}
    let base=mesh.footing_heights[t*g.width+l];
    for y in 0..4{for x in 0..w{
        let i=(t+y)*g.width+l+x;let a=cells[i];let s=&a.source;let p=local(a);
        if claimed[i]||mesh.authored_cells[i].is_some()
            ||(mesh.footing_heights[i]-base).abs()>0.001
            ||!source::capture(frame.scenery_map_at(a.column,a.row),&s.tileset_id,p.x,p.y,s.metatile_id,
                usize::from(s.subtile_column),usize::from(s.subtile_row),s.tile_index){return;}
    }}
    let winter=crate::minnesota::frame_snow_cover(frame,site.map,[origin[0]as f32+w as f32/2.,origin[1]as f32+2.])>=0.5;
    let (west,_,north,_)=g.bounds(l,t);
    // Use the surrounding forest floor under the trunk, even at the
    // chart seam. Keep the solid backing for isolated or snowbound plots.
    let soil = cells.iter().find(|tile| {
        !winter
            && tile.source.tileset_id.as_ref() == "johto"
            && tile.source.metatile_id == 2
            && tile.source.tile_index == 5
            && frame.scenery_map_at(tile.column, tile.row) == site.map
    });
    for y in 0..4{for x in 0..w{
        let (a,b,c,d)=g.bounds(l+x,t+y);
        if let Some(tile) = soil {
            let uv = g.uv(tile.column as usize, tile.row as usize);
            append_top(&mut mesh.textured, [a, b, c, d], base, uv);
            continue;
        }
        let f=0.95+0.02*((x*7+y*5)%5)as f32;
        let color=if winter{[0.78*f,0.87*f,0.92*f,1.]}else{[0.22*f,0.36*f,0.15*f,1.]};
        append_solid_quad(&mut mesh.solid,[[a,base,c],[a,base,d],[b,base,d],[b,base,c]],[0.,1.,0.],color);
    }}
    for (q,color) in art::faces(w as f32,winter){
        let p=q.map(|[x,y,z]|Vec3::new(west+x*g.tile_width,base+y*g.tile_height,north+z*g.tile_height));
        let n=(p[1]-p[0]).cross(p[2]-p[0]).normalize_or_zero();
        if n.length_squared()>0.5{append_solid_quad(&mut mesh.solid,p.map(|v|v.to_array()),n.to_array(),color);}
    }
    for y in t..t+4{claimed[y*g.width+l..y*g.width+l+w].fill(true);}
    mark_authored_rect(mesh,g,[l,t,w,4],LABEL);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn all_five_fallen_woods_keep_rear_trees_footing_and_exact_model_owner(){
        use crate::mesh::tests as fixture;
        let mut n=0;
        for site in source::SITES {
            let [w,h]=site.span;
            let mut native=Vec::new();
            for y in 0..h{for x in 0..w{
                let (b,g)=site.expected(site.origin[0]+x as i32,site.origin[1]+y as i32).unwrap();
                let mut s=fixture::source_with_tile(b,(x%4)as u8,(y%4)as u8,g);
                s.tileset_id="mn_boundary_safari".into();
                // Back row remains projected stock forest in production;
                // a donor is not evidence that the actual front is cedar.
                if y<h-4{s=fixture::source_with_tile(5,(x%4)as u8,(y%4)as u8,0x1e);}
                native.push(s);
            }}
            let mut f=fixture::frame(w.try_into().unwrap(),h.try_into().unwrap(),native);
            f.map_id=site.map.into();f.grid_origin=IVec2::from_array(site.origin);
            let g=GridGeometry{width:w,height:h,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
            let build=|f:&VisualWorldFrame|{
                let mut mesh=TerrainMeshData{authored_cells:vec![None;w*h],footing_heights:vec![0.;w*h],..Default::default()};
                let mut claim=vec![false;w*h];
                append(&mut mesh,f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claim);(mesh,claim)
            };
            f.snow_ground=Some(false);let (a,ac)=build(&f);
            f.snow_ground=Some(true);let (b,bc)=build(&f);
            assert_eq!(ac,bc);
            for i in 0..w*h{let expected=i/w>=h-4;assert_eq!(bc[i],expected);assert_eq!(b.authored_cells[i],expected.then_some(LABEL));n+=usize::from(expected);}
            assert_eq!(a.footing_heights,b.footing_heights);assert!(b.footing_heights.iter().all(|v|*v==0.));
            assert!(a.solid.positions.len()>1000&&b.solid.positions.len()>a.solid.positions.len());
            // Production inserts the unchanged footing first and the clear
            // timber/endgrain/branches as an identical prefix. Every snow
            // face uses deliberately modulated SNOW (.87..=.998); no face
            // is the unshaded constant. Verify the *entire* elevated
            // seasonal suffix rather than an impossible flat-color match.
            let clear_vertices=a.solid.positions.len();
            let ground_vertices=w*4*4;
            assert_eq!(a.solid.positions,b.solid.positions[..clear_vertices]);
            assert_eq!(a.solid.colors[ground_vertices..],b.solid.colors[ground_vertices..clear_vertices]);
            assert!(a.solid.colors[ground_vertices..].iter().all(|c|c[0]<0.91 || c[2]<0.70),
                "clear timber cannot own icy powder");
            let clear_faces=art::faces(w as f32,false);
            let winter_faces=art::faces(w as f32,true);
            assert_eq!(clear_faces,winter_faces[..clear_faces.len()]);
            let (west,_,north,_)=g.bounds(0,h-4);
            let mut expected_pos=Vec::new();
            let mut expected_color=Vec::new();
            for &(quad,color) in &winter_faces[clear_faces.len()..] {
                let p=quad.map(|[x,y,z]|Vec3::new(west+x*g.tile_width,y*g.tile_height,north+z*g.tile_height));
                let normal=(p[1]-p[0]).cross(p[2]-p[0]).normalize_or_zero();
                if normal.length_squared()<=0.5 {continue;}
                let ratio=color[0]/art::SNOW[0];
                assert!((0.869..=0.999).contains(&ratio));
                assert!(color[..3].iter().zip(art::SNOW).all(|(&a,b)|(a-b*ratio).abs()<0.00001));
                assert_eq!(color[3],1.);
                assert!(p.iter().all(|v|v.y>0.8));
                expected_pos.extend(p.map(|v|v.to_array()));
                expected_color.extend([color;4]);
            }
            assert!(expected_pos.len()>120);
            assert_eq!(b.solid.positions[clear_vertices..],expected_pos);
            assert_eq!(b.solid.colors[clear_vertices..],expected_color);
            f.tiles[(h-1)*w+1].source.tile_index^=1;
            let (c,cc)=build(&f);assert!(cc.iter().all(|v|!*v)&&c.solid.positions.is_empty());
        }
        assert_eq!(n,256);
    }
}
