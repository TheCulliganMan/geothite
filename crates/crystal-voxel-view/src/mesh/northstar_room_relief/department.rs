//! Five floor department store: physical purpose-specific products and
//! continuous original counter runs. Every stock case is on an exact
//! native WALL/MART_SHELF/COUNTER footprint; no walkable prop or new stair.
use super::*;
const DARK:Paint=[0.09,0.14,0.19];
const WOOD:Paint=[0.45,0.25,0.12];
const BRASS:Paint=[0.75,0.50,0.18];
const STEEL:Paint=[0.35,0.49,0.54];
const IVORY:Paint=[0.80,0.79,0.63];
const GLASS:Paint=[0.19,0.39,0.45];
fn index(p:&Plan)->Option<usize>{(1..=5).find(|i|p.map==format!("MnMinneapolisDepartmentStore{i}F")).map(|i|i-1)}
fn palette(i:usize)->(Paint,Paint){[([0.42,0.28,0.16],[0.27,0.48,0.55]),([0.50,0.67,0.67],[0.20,0.47,0.52]),([0.47,0.31,0.15],[0.43,0.30,0.54]),([0.38,0.48,0.27],[0.58,0.68,0.34]),([0.38,0.49,0.55],[0.12,0.36,0.52])][i]}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool{
    let Some(i)=index(p) else{return false;};
    if k.plot.role!=b'W'{return false;}
    let (body,trim)=palette(i);
    let rear=k.plot.z<2;
    let front=k.plot.z+2>=p.height;
    let h=if rear{if k.plot.z==0{28.}else{25.}}else if front{2.5}else{5.4};
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,1.4,0.,16.],DARK);
    k.block([0.,16.,1.4,h-0.65,0.35,15.65],body);
    k.block([0.,16.,h-0.65,h,0.,16.],trim);
    if rear{
        // The actual native sign, shelf or window picture stays readable
        // on the rear-facing wall, with a proper raised brass sill.
        k.block([0.6,15.4,7.3,23.1,15.65,15.85],DARK);
        if k.plot.z==1 && k.plot.row>=2 && p.role(k.plot.x,0)==b'W' {
            let (u0,_,v0,_)=k.grid.uv(k.plot.column,k.plot.row-2);
            let (_,u1,_,v1)=k.grid.uv(k.plot.column+1,k.plot.row+1);
            let pts=[[1.,8.,15.87],[15.,8.,15.87],[15.,22.5,15.87],[1.,22.5,15.87]].map(|v|k.point(v));
            append_quad(&mut k.mesh.textured,pts,[0.,0.,1.],[[u0,v1],[u1,v1],[u1,v0],[u0,v0]],[1.;4]);
        }else{k.front([1.,15.,8.0,22.5,15.87]);}
        for x in [0.2,15.0]{k.block([x,x+0.65,6.8,23.55,15.65,15.99],BRASS);}
        k.block([0.,16.,6.8,7.4,15.6,15.99],IVORY);
    }else{
        k.block([0.,16.,1.8,2.4,15.66,15.96],BRASS);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
pub(super) fn floor(k:&mut Kit<'_>,p:&Plan)->bool{
    if index(p).is_none()||!matches!(k.plot.role,b'C'|b'D'|b'S'){return false;}
    // A complete case run gets its real display below. The source artwork
    // remains as fallback if a camera crops a whole fixture's extent.
    k.top(0.025);
    true
}
#[derive(Clone,Copy)]
struct Group {rect:[usize;4],role:u8}
fn groups(p:&Plan)->Vec<Group>{
    if index(p).is_none(){return vec![];}
    let mut used=vec![false;p.width*p.height];let mut out=Vec::new();
    for z in 0..p.height{for x in 0..p.width{
        let role=p.role(x,z);if used[z*p.width+x]||!matches!(role,b'C'|b'D'|b'S'){continue;}
        let xlimit=if role==b'C'{4}else{2};
        let mut w=1;
        while w<xlimit&&x+w<p.width&&!used[z*p.width+x+w]&&p.role(x+w,z)==role{w+=1;}
        let mut h=1;
        while h<2&&z+h<p.height&&(x..x+w).all(|xx|!used[(z+h)*p.width+xx]&&p.role(xx,z+h)==role){h+=1;}
        for zz in z..z+h{for xx in x..x+w{used[zz*p.width+xx]=true;}}
        out.push(Group{rect:[x,z,w,h],role});
    }}
    out
}
fn cabinet(k:&mut Kit<'_>,body:Paint,trim:Paint,height:f32){
    for x in [0.6,13.9]{for z in [0.8,13.5]{k.block([x,x+1.3,0.,height-0.7,z,z+1.2],DARK);}}
    k.block([0.65,15.35,0.8,height-0.65,0.8,15.2],body);
    k.block([0.25,15.75,height-0.65,height,0.3,15.7],trim);
    for x in [1.,8.2]{
        k.block([x,x+6.6,1.1,height-1.2,15.2,15.45],DARK);
        k.block([x+0.35,x+6.25,1.45,height-1.55,15.45,15.58],body);
        k.block([x+2.4,x+4.2,height-2.2,height-1.9,15.58,15.73],BRASS);
    }
}
fn product(k:&mut Kit<'_>,kind:usize,x:f32,z:f32,h:f32,which:usize){
    match kind{
        0=>{
            if which%2==0{
                // Poké Ball: real sphere with separate equatorial seam/tiny catch.
                k.ring([x,z],&[(0.,h,DARK),(1.2,h+0.25,DARK),(1.9,h+1.0,IVORY),(2.0,h+1.7,IVORY),(2.04,h+1.83,DARK),(2.04,h+2.02,DARK),(1.93,h+2.24,[0.68,0.14,0.13]),(1.45,h+3.04,[0.70,0.19,0.13]),(0.,h+3.48,[0.80,0.26,0.18])]);
                k.block([x-0.36,x+0.36,h+1.58,h+2.26,z+1.9,z+2.1],IVORY);
            }else{
                k.block([x-2.1,x+2.1,h,h+2.7,z-1.6,z+1.6],WOOD);
                k.block([x-1.65,x+1.65,h+2.7,h+3.1,z-1.1,z+1.1],BRASS);
                k.block([x-1.3,x+1.3,h+0.9,h+1.3,z+1.6,z+1.81],IVORY);
            }
        }
        1=>{
            // Medicine: sealed spray bottle / wrapped treatment kit.
            if which%2==0 {
                k.ring([x,z],&[(1.3,h,IVORY),(1.4,h+0.4,IVORY),(1.4,h+2.4,[0.23,0.63,0.63]),(0.65,h+3.0,IVORY),(0.65,h+3.6,DARK),(0.,h+3.6,DARK)]);
                k.block([x-0.7,x+0.7,h+0.9,h+2.1,z+1.35,z+1.46],IVORY);
            }else{
                k.block([x-2.0,x+2.0,h,h+2.6,z-1.75,z+1.75],IVORY);
                k.block([x-2.,x+2.,h+2.6,h+2.92,z-1.75,z+1.75],STEEL);
                k.block([x-0.8,x+0.8,h+2.92,h+3.0,z-0.25,z+0.25],[0.64,0.17,0.17]);
                k.block([x-0.25,x+0.25,h+2.92,h+3.0,z-0.8,z+0.8],[0.64,0.17,0.17]);
            }
        }
        2=>{
            // Held item gear: real horseshoe magnet and seed sample tray.
            if which%2==0{
                k.block([x-1.8,x+1.8,h,h+0.6,z-1.8,z-0.9],STEEL);
                for xx in [x-1.5,x+0.8]{k.block([xx,xx+0.7,h,h+0.8,z-1.7,z+1.1],[0.56,0.15,0.14]);k.block([xx,xx+0.7,h,h+0.9,z+1.1,z+1.8],IVORY);}
            }else{
                k.block([x-2.0,x+2.0,h,h+0.65,z-1.7,z+1.7],WOOD);
                for dx in [-1.,0.,1.]{k.ring([x+dx,z],&[(0.5,h+0.65,[0.37,0.46,0.15]),(0.57,h+1.05,[0.63,0.64,0.21]),(0.,h+1.4,[0.56,0.54,0.18])]);}
            }
        }
        3=>{
            // Distinct nutrition tubs, calibrated scales and sealed cap.
            let c=if which%2==0{[0.42,0.63,0.32]}else{[0.63,0.51,0.22]};
            k.ring([x,z],&[(1.45,h,IVORY),(1.6,h+0.3,IVORY),(1.6,h+2.2,c),(1.45,h+2.5,IVORY),(1.6,h+2.58,DARK),(1.6,h+2.9,DARK),(0.,h+2.95,DARK)]);
            k.block([x-0.85,x+0.85,h+1.0,h+2.0,z+1.53,z+1.61],IVORY);
        }
        _=>{
            // TM discs sit in a real reading cradle with raised display.
            k.block([x-2.1,x+2.1,h,h+0.7,z-1.8,z+1.8],DARK);
            k.ring([x,z],&[(1.65,h+0.7,STEEL),(1.65,h+0.94,[0.48,0.78,0.81]),(0.39,h+0.95,STEEL),(0.,h+0.95,DARK)]);
            k.block([x-1.95,x+1.95,h+0.9,h+2.4,z-1.7,z-1.1],STEEL);
            k.block([x-1.65,x+1.65,h+1.25,h+2.15,z-1.1,z-0.99],GLASS);
        }
    }
}
fn furnish(k:&mut Kit<'_>,p:&Plan,g:Group){
    let i=index(p).unwrap();let(body,trim)=palette(i);
    let height=if g.role==b'C'{7.1}else if g.role==b'S'{13.2}else{7.9};
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.18,0.,16.],DARK);
    cabinet(k,body,trim,height);
    if g.role==b'C' {
        // Actual cashier line, never inside the attendant's center of the
        // U-shaped TM kiosk. A register appears only on a sufficiently
        // wide native counter run, not on each endcap.
        if g.rect[2]>=2{
            k.block([5.,11.,height,height+2.05,3.2,10.6],DARK);
            k.block([5.5,10.5,height+1.8,height+2.2,3.5,6.0],GLASS);
            for x in [6.,8.,10.]{k.block([x,x+0.6,height+2.2,height+2.35,7.0,8.1],IVORY);}
        }
    }else{
        let vertical=g.rect[3]>g.rect[2];
        let points=if vertical{[(8.,3.2),(8.,8.),(8.,12.8)]}else{[(3.2,8.),(8.,8.),(12.8,8.)]};
        for (j,(x,z)) in points.into_iter().enumerate(){product(k,i,x,z,height,j+g.rect[0]+g.rect[1]);}
        if g.role==b'S'{
            // Tall retail gondola shelf has a real vertical cabinet face.
            k.block([0.7,15.3,3.0,height,0.65,1.4],trim);
            k.block([0.8,15.2,height-4.4,height-3.8,1.4,15.0],IVORY);
        }
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]){
    let Some(p)=plots.first().map(|p|&plans()[p.plan]) else{return;};
    for f in groups(p){
        let Some(pp)=link::group(mesh,g,plots,f.role,f.rect) else{continue;};
        let start=mesh.solid.positions.len();
        let mut k=link::model(mesh,g,&pp,finish(&p.style));
        furnish(&mut k,p,f);
        k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
    }
}
/// Same axial wing wayfinding floor on all departments, on the actual
/// $04 walking surface. 5F's existing classic listening-bay runner is
/// retained and this dimensional surface adopts its source position.
pub(super) fn runner_floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some(p)=plans().iter().find(|p|p.map==frame.map_id.as_ref()) else{return;};
    let Some(kind)=index(p) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==28&&s.y==12){return;}
    let(_,trim)=palette(kind);
    for tile in frame.tiles.iter(){
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let(sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let(x,z)=(sx as usize/2,sz as usize/2);
        if !matches!(x,16|17)||!(2..=7).contains(&z)||p.cell(x,z)!=Some((4,b'.')){continue;}
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=4||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let i=row*g.width+col;
        if mesh.authored_cells[i].is_some()||mesh.footing_heights[i].abs()>0.05*g.tile_height{continue;}
        let(w,e,n,s)=g.bounds(col,row);
        let h=0.12*g.tile_height/8.;
        let paint=[crate::scenery_finish::ATLAS_PAINT_UV;4];
        let color=[trim[0],trim[1],trim[2],1.];
        append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],paint,color);
        if sx%4==0||sx%4==3{
            let (a,b)=if sx%4==0{(w+(e-w)*0.12,w+(e-w)*0.22)}else{(e-(e-w)*0.22,e-(e-w)*0.12)};
            let hh=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[a,hh,n],[a,hh,s],[b,hh,s],[b,hh,n]],[0.,1.,0.],paint,[BRASS[0],BRASS[1],BRASS[2],1.]);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn all_department_cases_cover_exact_non_floor_native_preimages(){
        let stores:Vec<_>=plans().iter().filter(|p|index(p).is_some()).collect();
        assert_eq!(stores.len(),5);
        for p in stores{
            let mut claim=vec![false;336];
            for group in groups(p){let [x,z,w,h]=group.rect;
                for zz in z..z+h{for xx in x..x+w{
                    let j=zz*p.width+xx;
                    assert!(!claim[j]);assert_eq!(p.role(xx,zz),group.role);claim[j]=true;
                }}
            }
            for z in 0..p.height{for x in 0..p.width{
                assert_eq!(claim[z*p.width+x],matches!(p.role(x,z),b'C'|b'D'|b'S'));
            }}
            for(x,z)in[(2,0),(10,3),(24,8)]{assert!(!claim[z*p.width+x]);}
        }
    }
}
