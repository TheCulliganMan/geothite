//! Local geology drawn on the original immutable lower-cave source. The
//! native puzzle pillars, stairs and dynamic gate are never owned by this pass.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,roles:String}
fn plans()->&'static [Plan]{
    static P:OnceLock<Vec<Plan>>=OnceLock::new();
    P.get_or_init(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-lower-geology/plans.json")).expect("exact source geological plans"))
}
pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some((kind,p))=plans().iter().enumerate().find(|(_,p)|p.map==frame.map_id.as_ref()) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x as usize==p.width*2&&s.y as usize==p.height*2){return;}
    for tile in frame.tiles.iter(){
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let (sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let (x,z)=(sx as usize/4,sz as usize/4);
        if x>=p.width||z>=p.height{continue;}
        let at=z*p.width+x;
        let role=p.roles.as_bytes()[at];
        if role==b'.'{continue;}
        let source=&tile.source;
        if source.tileset_id.as_ref()!=p.bank||source.metatile_id!=p.blocks[at]||usize::from(source.subtile_column)!=sx as usize%4||usize::from(source.subtile_row)!=sz as usize%4{continue;}
        let (w,e,n,s)=g.bounds(col,row);
        let unit=g.tile_height/8.;
        // Ice has a continuous mineral surface and a frosted rim shared by
        // sliding and dry cells. Only the spillway needs a sediment layer.
        if role == b'S' && p.map == "MnR13CaveB1F" {
            let i=row*g.width+col;
            if frame.boundary_warps.iter().any(|v|v.x==sx/2&&v.y==sz/2)||mesh.footing_heights[i].abs()>0.06*g.tile_height{continue;}
            let h=unit*0.12;
            let (u,v)=(sx as f32*8.,sz as f32*8.);
            let uv = |x, y| [88300. + x, 55000. + y];
            append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],[uv(u,v),uv(u,v+8.),uv(u+8.,v+8.),uv(u+8.,v)],[1.;4]);
        }
        if role==b'W'&&sx%4==1&&sz%4==1{
            // Explicit wall sites only; the three isolated puzzle rock
            // stops have no W role and retain their original proportions.
            // Stack irregular beveled mineral plates atop the native
            // existing sixteen-pixel wall, well inside blocked cell.
            let cx=(w+e)*0.5;let cz=(n+s)*0.5;
            let (base,vein)=match kind{
                0=>([0.19,0.27,0.36],[0.50,0.73,0.74]),
                1=>([0.27,0.34,0.49],[0.64,0.73,0.88]),
                _=>([0.18,0.31,0.27],[0.51,0.68,0.54]),
            };
            let h=16.*unit;
            let start=mesh.solid.positions.len();
            let r=(e-w)*0.43;
            for j in 0..if kind==0{3}else if kind==1{5}else{2}{
                let k=j as f32;
                let dx=(k-1.)*r*0.55;let dz=(1.-k)*r*0.28;
                let hh=unit*(2.0+((x*7+z*3+j)%5) as f32);
                // Triangular shoulders are continuous solid face volumes,
                // not image cards or added collision.
                let a=[cx+dx-r*0.55,h,cz+dz-r*0.55];
                let b=[cx+dx+r*0.55,h,cz+dz-r*0.45];
                let c=[cx+dx+r*0.30,h,cz+dz+r*0.58];
                let d=[cx+dx-r*0.50,h,cz+dz+r*0.56];
                let tip=[cx+dx-r*0.14,h+hh,cz+dz+r*0.10];
                for (u,v,color) in [(a,b,base),(b,c,vein),(c,d,base),(d,a,vein)]{
                    let q=[u,v,tip];
                    let Some(normal)=(Vec3::from_array(v)-Vec3::from_array(u)).cross(Vec3::from_array(tip)-Vec3::from_array(u)).try_normalize() else{continue;};
                    let first=mesh.solid.positions.len() as u32;
                    mesh.solid.positions.extend(q);mesh.solid.normals.extend([normal.to_array();3]);mesh.solid.uvs.extend([crate::scenery_finish::ATLAS_PAINT_UV;3]);mesh.solid.colors.extend([[color[0],color[1],color[2],1.];3]);mesh.solid.indices.extend([first,first+1,first+2]);
                }
            }
            mesh.solid.cutaway_ranges.push(start..mesh.solid.positions.len());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_ladder_cache_or_puzzle_boulder_is_claimed(){
        for p in plans(){for (i,&b) in p.blocks.iter().enumerate(){
            let role=p.roles.as_bytes()[i];
            if matches!(b,7|72|80|96|15){assert_eq!(role,b'.');}
            if role==b'I'{assert_eq!(b,31);}
            if role==b'S'{assert!(matches!(b,2|111|112|113));}
        }}
    }
}
