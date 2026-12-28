//! Native merch, shelving and checkout furniture, all tied to verified
//! original collision and exact shop source signatures.
use super::*;
const DARK:Paint=[0.07,0.11,0.15];
const METAL:Paint=[0.31,0.40,0.44];
const CREAM:Paint=[0.76,0.72,0.57];
fn index(p:&Plan)->Option<usize>{["MnDuluthDockSupplies","MnDuluthHillSupplies","MnDuluthLakeOutfitter","MnDuluthPointOutfitter","MnDuluthToolExchange"].iter().position(|&m|p.map==m)}
fn colors(i:usize)->(Paint,Paint) {
    [([0.39,0.23,0.13],[0.16,0.48,0.48]),([0.44,0.49,0.29],[0.64,0.35,0.14]),([0.32,0.50,0.53],[0.77,0.46,0.13]),([0.54,0.36,0.20],[0.14,0.44,0.62]),([0.36,0.40,0.41],[0.74,0.36,0.14])][i]
}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool {
    let Some(i)=index(p) else{return false;};
    let (body,accent)=colors(i);
    let rear=k.plot.z<3;
    let h=if rear {if k.plot.z<2 {26.}else{22.}} else if k.plot.z>=10 {2.5}else{4.5};
    k.block([0.,16.,0.,h-0.6,0.5,15.5],body);
    k.block([0.,16.,h-0.6,h,0.,16.],accent);
    if rear && k.plot.z==2 && k.plot.x>1 && k.plot.x<12 {
        // Rear source pictures are retained on actual vertical glazing/sign
        // bays; 3D glass face and sill instead of a stamp on a floor square.
        k.block([0.3,15.7,8.,20.7,15.5,15.84],DARK);
        k.front([0.9,15.1,9.,20.,15.86]);
        for x in [0.2,15.1] {k.block([x,x+0.6,8.,20.8,15.5,15.95],accent);}
        k.block([0.3,15.7,8.,8.65,15.4,15.95],CREAM);
    }
    true
}
pub(super) fn fixture(k:&mut Kit<'_>,p:&Plan)->bool {
    let Some(i)=index(p) else{return false;};
    if !matches!(k.plot.role,b'S'|b'C'){return false;}
    let (body,accent)=colors(i);
    let y=if k.plot.role==b'C'{5.7}else{6.9};
    let start=k.mesh.solid.positions.len();
    k.block([0.35,15.65,0.,y,0.4,15.6],body);
    k.block([0.,16.,y,y+0.7,0.,16.],accent);
    for x in [1.,8.2] {k.block([x,x+6.7,0.65,y-0.6,15.6,15.75],METAL);}
    if k.plot.role==b'C' {
        if k.plot.z==5 {
            k.block([3.,12.7,y+0.7,y+3.1,2.0,9.2],DARK);
            k.block([4.,11.7,y+2.8,y+3.2,3.0,5.8],[0.33,0.66,0.59]);
            for x in [4.,6.,8.,10.] {k.block([x,x+1.,y+3.2,y+3.4,7.,8.],CREAM);}
        }
    } else {
        let shelf=(k.plot.x+k.plot.z)%3;
        if shelf==0{
            for x in [1.,8.0]{k.block([x,x+6.5,y+0.7,y+3.7,2.,13.8],DARK);k.block([x+0.4,x+6.1,y+2.7,y+3.8,2.5,13.3],accent);}
        } else { match i {
            0=>for x in [4.4,11.6]{
                // Real rope coil, layered rings with central hole.
                for j in 0..4 {let h=y+0.9+j as f32*0.5;k.ring([x,7.9],&[(3.0,h,CREAM),(3.1,h+0.22,body),(2.25,h+0.40,CREAM),(1.35,h+0.40,DARK),(1.35,h,DARK)]);}
            },
            1=>for x in [1.4,8.0]{
                k.block([x,x+6.5,y+0.7,y+6.3,3.0,12.8],accent);
                k.block([x+0.35,x+6.15,y+1.5,y+3.2,12.8,13.7],body);
                for xx in [x+1.1,x+4.6]{k.block([xx,xx+0.6,y+3.2,y+5.9,12.7,13.1],CREAM);}
            },
            2=>for x in [1.0,8.]{
                k.block([x,x+6.8,y+0.7,y+2.9,1.2,14.2],DARK);
                k.block([x+0.4,x+6.4,y+2.7,y+3.1,1.7,13.7],accent);
                for z in [3.0,8.4] {k.block([x+1.1,x+5.7,y+3.1,y+3.55,z,z+2.0],CREAM);}
            },
            3=>for x in [1.9,8.3]{
                // Life jackets, two flotation panels and central clasp.
                k.block([x,x+5.8,y+0.7,y+4.8,3.2,13.7],accent);
                k.block([x+0.25,x+2.6,y+4.8,y+5.1,3.7,13.2],CREAM);
                k.block([x+3.2,x+5.55,y+4.8,y+5.1,3.7,13.2],CREAM);
                k.block([x+2.5,x+3.3,y+4.9,y+5.2,8.,9.5],DARK);
            },
            _=>{
                k.block([2.,14.,y+0.7,y+2.6,3.,13.],METAL);
                k.block([4.,8.,y+2.6,y+5.7,5.,11.],accent);
                k.block([8.,12.,y+3.5,y+4.5,6.4,9.6],DARK);
                k.block([1.,8.,y+4.35,y+4.9,7.4,8.],CREAM);
            }
        }}
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
pub(super) fn floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some(p)=plans().iter().find(|p|p.map==frame.map_id.as_ref()) else{return;};
    let Some(kind)=index(p) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==14&&s.y==12){return;}
    for tile in frame.tiles.iter() {
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let (sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let (x,z)=(sx as usize/2,sz as usize/2);
        let Some((b,b'.'))=p.cell(x,z) else{continue;};
        // Explicit native floor quadrants from dd083. No exit block or
        // counter quadrant can enter the new level finish.
        let floor=match b {43|72=>true,34|73=>x%2==1 && b==34 || x%2==0 && b==73,41=>x%2!=0||z%2!=0,_=>false};
        if !floor||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=b||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4{continue;}
        let i=row*g.width+col;
        if mesh.authored_cells[i].is_some()||mesh.footing_heights[i].abs()>0.05*g.tile_height{continue;}
        let (w,e,n,s)=g.bounds(col,row);
        let (body,accent)=colors(kind);
        let c=if kind==1 && (x+z)%2==0 {CREAM}else if x==6||x==7 {if z==8||z==9 {accent}else{body}}else{body};
        let gain=0.94+((x*7+z*11)%5) as f32*0.018;
        let h=0.11*g.tile_height/8.;
        let tint=[c[0]*gain,c[1]*gain,c[2]*gain,1.];
        // Thin, physically planar micro-grout or plank join. Same actual
        // footing and shader's opaque paint response, no surface collision.
        append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],tint);
        if sx%2==0 && (kind==2||kind==4||kind==3) {
            let xx=w+(e-w)*0.025;let yy=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[w,yy,n],[w,yy,s],[xx,yy,s],[xx,yy,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],[c[0]*0.72,c[1]*0.72,c[2]*0.72,1.]);
        }
        if sz%2==0 && kind!=3 {
            let zz=n+(s-n)*0.025;let yy=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[w,yy,n],[w,yy,zz],[e,yy,zz],[e,yy,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],[c[0]*0.72,c[1]*0.72,c[2]*0.72,1.]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_native_stores_reserve_only_non_walkable_source_footprints(){
        let shops:Vec<_>=plans().iter().filter(|p|index(p).is_some()).collect();
        assert_eq!(shops.len(),5);
        for p in shops {
            assert_eq!((p.width,p.height),(14,12));
            for (x,z) in [(3,5),(5,5),(6,10),(7,10),(6,11),(7,11),(8,7),(6,4)]{assert_eq!(p.role(x,z),b'.');}
            assert_eq!(p.role(4,5),b'C');
            assert_eq!(p.cell(2,3),Some((66,b'S')));
            assert_eq!(p.cell(11,6),Some((73,b'S')));
        }
    }
}
