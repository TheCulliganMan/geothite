//! Joined conservatory and aquatics building shells, on static exact
//! outside wall quadrants. Native hedge and buoy courses retain all rules.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;
use fixture::Fixture;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,roles:String}
fn plans()->&'static [Plan]{
    static P:OnceLock<Vec<Plan>>=OnceLock::new();
    P.get_or_init(||serde_json::from_str(include_str!("../../../../../planning/minnesota/revisions/1228-northern-gyms/plans.json")).expect("exact northern venue architecture"))
}
fn plan(frame:&VisualWorldFrame)->Option<(usize,&'static Plan)>{
    plans().iter().enumerate().find(|(_,p)|p.map==frame.map_id.as_ref()&&frame.source_map_size_core_tiles.is_some_and(|s|s.x as usize==p.width*2&&s.y as usize==p.height*2))
}
fn role(p:&Plan,x:usize,z:usize)->Option<(u16,u8)> {
    if x>=p.width*2||z>=p.height*2{return None;}
    Some((p.blocks[z/2*p.width+x/2],p.roles.as_bytes()[z*p.width*2+x]))
}
pub(in crate::mesh) fn shell(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool]){
    let Some((kind,p))=plan(frame) else{return;};
    for (i,tile) in cells.iter().enumerate() {
        let (col,row)=(i%g.width,i/g.width);
        if col+1>=g.width||row+1>=g.height{continue;}
        let (sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0||sx%2!=0||sz%2!=0{continue;}
        let (x,z)=(sx as usize/2,sz as usize/2);
        let Some((block,r @ (b'W'|b'R')))=role(p,x,z) else{continue;};
        let parts=[i,i+1,i+g.width,i+g.width+1];
        if parts.iter().enumerate().any(|(q,&j)|{
            let s=&cells[j].source;
            claimed[j]||mesh.authored_cells[j].is_some()||s.tileset_id.as_ref()!=p.bank||s.metatile_id!=block||
                usize::from(s.subtile_column)!=2*(x%2)+q%2||usize::from(s.subtile_row)!=2*(z%2)+q/2
        }){continue;}
        if tile.priority||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let start_s=mesh.solid.positions.len();let start_t=mesh.textured.positions.len();
        let mut f=Fixture::new(mesh,g,i,[x as i32,z as i32]);
        f.picture([0.,16.],[0.,0.],[0.,16.]);
        let (frame_color,sill,pane,shadow)=if kind==0{
            ([0.46,0.60,0.54],[0.34,0.36,0.23],[0.19,0.45,0.43],[0.07,0.22,0.24])
        }else{([0.33,0.48,0.54],[0.38,0.25,0.13],[0.17,0.36,0.46],[0.07,0.18,0.27])};
        let back=z<2;
        let h=if r==b'R'{3.2}else if back{if z==0{31.}else{28.}}else{if z>=p.height*2-5{5.8}else{10.2}};
        if back || r==b'R' {
            // Joined foundation and outer frame in original blocked cell,
            // actual rear door/canopy remains in the prior native mesh.
            f.block([0.,16.,0.,2.2,1.2,14.8],sill);
            f.block([0.,16.,2.2,3.0,0.9,15.1],frame_color);
            if r!=b'R'{
                f.block([0.,16.,3.,h-0.9,6.0,8.1],shadow);
                f.block([0.4,15.6,5.1,h-1.5,8.1,8.35],pane);
                for x in [0.4,7.7,15.0]{f.block([x,x+0.6,3.,h-0.8,5.8,8.7],frame_color);}
                for y in [4.1,13.5,h-1.6]{f.block([0.,16.,y,y+0.65,5.8,8.7],frame_color);}
                f.block([0.,16.,h-0.8,h,5.4,9.2],frame_color);
            }
        }else{
            // Vertical longitudinal glazing, with longer connected sash
            // courses and low foreground cutaway to keep the puzzle readable.
            let (l,r)=if x<3{(10.5,13.8)}else{(2.2,5.5)};
            f.block([l-0.3,r+0.3,0.,2.3,0.,16.],sill);
            f.block([l,r,2.3,h-0.7,0.,16.],shadow);
            f.block([l+0.3,r-0.3,3.0,h-1.2,0.25,15.75],pane);
            for z in [0.3,7.8,15.1]{f.block([l-0.1,r+0.1,2.5,h,z,z+0.55],frame_color);}
            f.block([l-0.3,r+0.3,h-0.7,h,0.,16.],frame_color);
        }
        mesh.solid.cutaway_ranges.push(start_s..mesh.solid.positions.len());
        if mesh.textured.positions.len()>start_t{mesh.textured.cutaway_ranges.push(start_t..mesh.textured.positions.len());}
        for j in parts{claimed[j]=true;mesh.authored_cells[j]=Some("northstar/gym/northern-venue");mesh.footing_heights[j]=0.;}
    }
}
pub(in crate::mesh) fn floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some((kind,p))=plan(frame) else{return;};
    for tile in frame.tiles.iter(){
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let(sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let(x,z)=(sx as usize/2,sz as usize/2);
        let Some((block,b'F'))=role(p,x,z) else{continue;};
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=block||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let i=row*g.width+col;
        if mesh.authored_cells[i].is_some()||mesh.footing_heights[i].abs()>0.045*g.tile_height{continue;}
        let(w,e,n,s)=g.bounds(col,row);
        let h=0.12*g.tile_height/SOURCE_TILE_HEIGHT;
        let special=z<=3&&if kind==0{x>=12}else{x>=6&&x<=10};
        let tint=if special{[0.24,0.48,0.43]}else if kind==0{[0.54,0.58,0.39]}else{[0.51,0.35,0.21]};
        let var=0.96+((x*7+z*11)%5)as f32*0.017;
        let color=[tint[0]*var,tint[1]*var,tint[2]*var,1.];
        let paint=[crate::scenery_finish::ATLAS_PAINT_UV;4];
        super::super::append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],paint,color);
        let joint=[tint[0]*0.69,tint[1]*0.69,tint[2]*0.69,1.];
        let yy=h+0.002*g.tile_height;
        if kind==0&&sx%2==0{let xx=w+(e-w)*0.022;super::super::append_quad(&mut mesh.solid,[[w,yy,n],[w,yy,s],[xx,yy,s],[xx,yy,n]],[0.,1.,0.],paint,joint);}
        let lines=if kind==0{if sz%2==0{vec![0.]}else{vec![]}}else{vec![0.,0.46]};
        for z in lines {let z0=n+(s-n)*z;let z1=z0+(s-n)*0.024;super::super::append_quad(&mut mesh.solid,[[w,yy,z0],[w,yy,z1],[e,yy,z1],[e,yy,z0]],[0.,1.,0.],paint,joint);}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn no_shell_or_floor_repaints_live_water_hedge_or_warp(){
        let a=&plans()[0];let b=&plans()[1];
        for &(x,z) in &[(4,19),(5,19),(4,17),(3,12),(7,6),(8,2)]{assert_eq!(role(a,x,z).unwrap().1,b'.');}
        for &(x,z) in &[(8,13),(9,13),(8,12),(5,4),(4,5),(10,5),(11,4)]{assert_eq!(role(b,x,z).unwrap().1,b'.');}
        for p in plans(){for y in 0..p.height*2{for x in 0..p.width*2{
            let (b,r)=role(p,x,y).unwrap();
            if matches!(r,b'W'|b'R'){assert_eq!(b,if p.map=="MnBemidjiGym"{5}else{0});}
        }}}
    }
}
