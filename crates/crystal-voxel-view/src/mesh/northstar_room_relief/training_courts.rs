//! Distinct nautical, mineral, conditioning and civic practice-space
//! relief. Exact renderer ownership is tied to dd083 map quadrants.
use super::*;
const DARK:Paint=[0.09,0.15,0.18];
const STEEL:Paint=[0.31,0.43,0.47];
const BRASS:Paint=[0.74,0.51,0.20];
const WHITE:Paint=[0.76,0.78,0.69];
fn index(p:&Plan)->Option<usize>{["MnDuluthMaritimeCoop3F","MnDuluthQuarryPractice","MnDuluthTrainingAnnex","MnStPaulWestsideArena"].iter().position(|&name|p.map==name)}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool {
    let Some(i)=index(p) else{return false;};
    let rear=k.plot.z<=2;
    let height=if rear{if k.plot.z==1{27.}else{23.}}else if k.plot.z>=10{2.4}else{5.0};
    let body=[[0.36,0.47,0.48],[0.52,0.46,0.36],[0.37,0.26,0.18],[0.40,0.35,0.32]][i];
    k.block([0.,16.,0.,height-0.7,0.2,15.6],body);
    k.block([0.,16.,height-0.7,height,0.,16.],STEEL);
    if rear {
        k.block([0.5,15.5,6.0,21.,15.6,15.88],DARK);
        k.front([1.,15.,7.,20.,15.90]);
        k.block([0.,16.,5.6,6.2,15.5,15.99],BRASS);
    }else{k.block([0.,16.,1.4,2.0,15.6,15.9],BRASS);}
    true
}
pub(super) fn model(k:&mut Kit<'_>,p:&Plan)->bool {
    let Some(i)=index(p) else{return false;};
    if k.plot.role!=b'M'{return false;}
    let start=k.mesh.solid.positions.len();
    let x=k.plot.x;
    k.block([0.35,15.65,0.,5.1,0.5,15.5],DARK);
    k.block([0.,16.,5.1,5.8,0.1,15.9],STEEL);
    match i {
        0=>{
            // Alternate a deck-cleat/two bollards with a rescue-ring rack
            // and a raised deck chart mounted on the exact rear wall.
            if x%2==0 {
                for x in [4.,12.] {k.ring([x,8.],&[(1.8,5.8,DARK),(1.55,6.1,STEEL),(1.0,8.3,STEEL),(1.8,8.5,BRASS),(1.8,8.8,BRASS),(0.,8.8,STEEL)]);}
                k.block([2.1,13.9,7.7,8.4,7.5,8.5],BRASS);
                for j in 0..3 {let h=5.9+j as f32*0.44;k.ring([8.,8.],&[(4.1,h,WHITE),(4.1,h+0.22,BRASS),(3.4,h+0.4,WHITE),(2.,h+0.4,DARK),(2.,h,DARK)]);}
            } else {
                k.block([1.8,14.2,5.8,13.2,2.5,4.2],STEEL);
                k.block([2.1,13.9,6.4,12.7,4.2,4.6],DARK);
                // Three-dimensional ring rather than a painted circle:
                // eight eased segments, all on the blocked back wall.
                for j in 0..16 {let a=j as f32*std::f32::consts::TAU/16.;let xx=8.+a.cos()*4.;let yy=9.5+a.sin()*3.;let c=if j%4<2{WHITE}else{BRASS};k.block([xx-0.8,xx+0.8,yy-0.7,yy+0.7,4.6,5.6],c);}
            }
        }
        1=>{
            // Rough quarry mineral samples, varied stepped crystal
            // shoulders on real original book/display solid footprints.
            for (xx,zz,r,h,c) in [(4.3,8.2,3.5,4.4,[0.53,0.51,0.48]),(11.3,8.7,2.6,5.6,[0.53,0.38,0.32])]{
                k.ring([xx,zz],&[(r,5.8,DARK),(r,6.2,c),(r*0.87,6.4+h*0.45,c),(r*0.55,6.1+h*0.88,WHITE),(0.,6.1+h,c)]);
            }
            k.block([1.8,13.5,5.8,6.1,13.0,15.0],BRASS);
        }
        2=>{
            // Practice conditioning rack: vertical padded target and
            // medicine-ball set. Never occupies either practice lane.
            if x%3==0 {
                k.block([1.2,14.8,5.8,14.0,1.1,4.0],STEEL);
                k.block([2.,14.,6.2,13.5,4.0,5.2],[0.50,0.20,0.15]);
                k.block([4.,12.,7.5,12.4,5.2,5.45],BRASS);
                k.block([6.,10.,8.7,11.3,5.45,5.75],DARK);
            }else{
                for xx in [4.3,11.7] {
                    k.ring([xx,7.8],&[(0.,5.8,DARK),(2.0,6.2,DARK),(2.9,7.65,[0.40,0.25,0.20]),(2.6,9.3,[0.57,0.36,0.22]),(1.45,10.4,[0.69,0.49,0.31]),(0.,10.7,BRASS)]);
                }
            }
        }
        _=>{
            // Westside actual bench footprint: low spectator seat, back
            // rim and a deliberate paired armrest, rather than pillars.
            k.block([0.8,15.2,5.8,7.3,2.,14.0],[0.51,0.20,0.17]);
            k.block([0.8,15.2,7.0,11.1,1.8,3.4],[0.47,0.18,0.17]);
            for x in [0.8,14.5]{k.block([x,x+0.7,7.0,8.9,3.2,11.5],STEEL);}
        }
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
/// Smooth court surface, not the original raster square. Uses the same
/// measured pixel coordinates as the source ink design.
pub(super) fn floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some(p)=plans().iter().find(|p|p.map==frame.map_id.as_ref()) else{return;};
    let Some(kind)=index(p) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==16&&s.y==12){return;}
    for tile in frame.tiles.iter() {
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let (sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let (x,z)=(sx as usize/2,sz as usize/2);
        let Some((block,b'F'))=p.cell(x,z) else{continue;};
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=block||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let i=row*g.width+col;
        if !matches!(mesh.authored_cells[i],None|Some("special-room:surface-timber"|"special-room:surface-ceramic"|"special-room:surface-stone"|"special-room:surface-live-inlay"))||mesh.footing_heights[i].abs()>0.05*g.tile_height{continue;}
        let (w,e,n,s)=g.bounds(col,row);
        let h=0.12*g.tile_height/8.;
        let (u,v)=(sx as f32*8.,sz as f32*8.);
        let uv=|x,y|[88100.+x,51000.+kind as f32*512.+y];
        append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],[uv(u,v),uv(u,v+8.),uv(u+8.,v+8.),uv(u+8.,v)],[1.;4]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_training_courts_preserve_all_actual_actor_and_warp_footprints() {
        let rooms:Vec<_>=plans().iter().filter(|p|index(p).is_some()).collect();
        assert_eq!(rooms.len(),4);
        for p in rooms {
            assert_eq!((p.width,p.height),(16,12));
            for (x,z) in match index(p).unwrap(){0=>vec![(3,2),(3,3),(5,5),(6,5),(10,7)],1=>vec![(8,10),(8,11),(9,11),(5,5),(10,5)],2=>vec![(8,9),(8,11),(9,11),(5,5),(10,5)],_=>vec![(2,11),(3,11),(3,10),(5,3),(9,7)]}{
                assert!(matches!(p.role(x,z),b'.'|b'F'));
            }
            assert!((0..p.height).flat_map(|z|(0..p.width).map(move|x|p.role(x,z))).filter(|&r|r==b'F').count()>50);
        }
    }
}
