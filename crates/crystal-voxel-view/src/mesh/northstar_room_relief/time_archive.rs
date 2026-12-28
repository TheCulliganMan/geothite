//! Original Time Archive ring, analog timing cabinet and waveform reader.
//! Physical device and records fixture remain on their exact existing solid
//! native expansion rectangle. Its walkable cable inlay is not a solid prop.
use super::*;
pub(super) fn source(p:&Plan,x:usize,z:usize)->bool{
    p.map=="TimeCapsule"&&p.width==22&&p.height==14&&(x,z)==(12,2)&&
      (2..6).all(|z|(12..20).all(|x|p.cell(x,z)==Some((3,b'i'))))
}
const NAVY:Paint=[0.075,0.14,0.29];const BLUE:Paint=[0.15,0.27,0.49];
const BRIGHT:Paint=[0.30,0.45,0.69];const PURPLE:Paint=[0.28,0.21,0.49];
const INK:Paint=[0.055,0.065,0.17];const GOLD:Paint=[0.88,0.57,0.19];
const LIGHT:Paint=[1.0,0.80,0.42];const WHITE:Paint=[0.87,0.89,0.81];
const RED:Paint=[0.75,0.20,0.28];const PINK:Paint=[0.98,0.47,0.48];
const SCREEN:Paint=[0.10,0.37,0.45];const CYAN:Paint=[0.54,0.91,0.93];
fn arc(k:&mut Kit<'_>,c:[f32;2],r:[f32;2],inner:f32,depth:[f32;2],paint:Paint){
    let at=|i:usize,s:f32,z:f32|{let a=std::f32::consts::TAU*i as f32/32.;[c[0]+r[0]*s*a.cos(),c[1]+r[1]*s*a.sin(),z]};
    for i in 0..32 {
        let o=[at(i,1.,depth[1]),at(i+1,1.,depth[1]),at(i+1,inner,depth[1]),at(i,inner,depth[1])];
        k.face(o,paint);
        k.face([at(i+1,1.,depth[0]),at(i,1.,depth[0]),o[0],o[1]],paint);
        if inner>0.{k.face([at(i,inner,depth[0]),at(i+1,inner,depth[0]),o[2],o[3]],paint);}
    }
}
fn timing(k:&mut Kit<'_>,x:f32,right:bool){
    k.block([x,x+2.85,0.2,1.45,1.,15.2],NAVY);
    k.block([x+0.18,x+2.67,1.45,15.6,1.4,13.9],BLUE);
    k.block([x,x+2.85,15.6,16.0,1.05,14.2],BRIGHT);
    // Readable physical drawer and a cream faceplate for each station.
    for y in [3.0,7.25]{k.block([x+0.15,x+2.7,y,y+3.35,13.91,14.15],NAVY);k.block([x+0.28,x+2.57,y+0.26,y+3.09,14.16,14.32],WHITE);k.block([x+0.9,x+1.95,y+1.9,y+2.35,14.33,14.49],BRIGHT);}
    k.block([x+0.12,x+2.73,10.9,15.55,14.02,14.35],WHITE);
    if right {
        k.block([x+0.34,x+2.51,11.24,15.16,14.36,14.58],INK);
        k.block([x+0.46,x+2.39,11.51,14.89,14.59,14.7],SCREEN);
        let pts=[(0.55,12.6),(0.84,13.45),(1.15,12.5),(1.43,14.32),(1.78,12.22),(2.10,13.04),(2.32,13.48)];
        for pair in pts.windows(2){let(a,b)=(pair[0],pair[1]);k.face([[x+a.0,a.1-0.12,14.72],[x+b.0,b.1-0.12,14.72],[x+b.0,b.1+0.12,14.72],[x+a.0,a.1+0.12,14.72]],CYAN);}
    } else {
        arc(k,[x+1.42,13.3],[0.86,1.85],0.,[14.35,14.62],BLUE);
        arc(k,[x+1.42,13.3],[0.72,1.55],0.,[14.62,14.69],WHITE);
        k.block([x+1.37,x+1.47,13.26,14.45,14.7,14.76],INK);
        k.block([x+1.40,x+2.01,13.2,13.4,14.7,14.76],INK);
    }
    // Red-backed actual upper power lamp with small brass housing.
    k.block([x+0.18,x+2.67,16.0,22.0,1.6,5.4],RED);
    k.block([x+0.65,x+2.2,19.5,21.7,5.41,5.64],PINK);
    k.block([x+1.15,x+1.7,17.1,19.9,5.65,6.20],GOLD);
    k.block([x+0.94,x+1.91,18.2,19.65,6.21,6.48],LIGHT);
}
pub(super) fn machine(k:&mut Kit<'_>){
    // Inset mechanical ring, NOT a dark face on a giant pale cube.
    k.block([3.24,12.76,0.05,2.0,1.0,15.35],NAVY);
    k.block([3.52,12.48,2.0,3.0,1.5,14.95],BLUE);
    k.block([4.12,11.88,3.0,5.1,2.0,14.4],INK);
    k.block([4.45,11.55,3.4,4.8,14.41,14.63],GOLD);
    for x in [5.2,8.0,10.8] {k.block([x-0.31,x+0.31,3.72,4.5,14.64,14.8],LIGHT);}
    // Deep dark blue rounded casing and visible purple concentric opening.
    arc(k,[8.,12.65],[5.15,9.0],0.,[3.,10.95],NAVY);
    arc(k,[8.,12.65],[4.99,8.8],0.76,[10.95,12.85],BLUE);
    arc(k,[8.,12.65],[4.84,8.5],0.79,[12.85,13.55],GOLD);
    arc(k,[8.,12.65],[4.67,8.12],0.94,[13.55,13.70],LIGHT);
    arc(k,[8.,12.65],[3.82,6.71],0.,[10.95,12.98],PURPLE);
    arc(k,[8.,12.65],[3.38,5.87],0.94,[12.99,13.10],BRIGHT);
    arc(k,[8.,12.65],[1.62,2.75],0.,[13.11,13.24],INK);
    arc(k,[8.,12.65],[1.38,2.37],0.76,[13.24,13.34],WHITE);
    for i in 0..4 {let a=i as f32*std::f32::consts::FRAC_PI_2;let (x,y)=(8.+1.72*a.cos(),12.65+2.9*a.sin());k.block([x-0.23,x+0.23,y-0.38,y+0.38,13.35,13.53],CYAN);}
    for x in [0.45,12.70] {timing(k,x,x>5.);}
    for x in [3.08,12.53] {k.block([x,x+0.38,2.0,15.35,10.0,12.3],BRIGHT);}
}
fn archive_plant(k:&mut Kit<'_>,cx:f32,cz:f32,base:f32) {
    let pot=[0.73,0.72,0.60];
    let leaf=[0.16,0.45,0.22];
    let lit=[0.34,0.62,0.31];
    k.block([cx-0.56,cx+0.56,base,base+1.45,cz-0.70,cz+0.70],pot);
    k.block([cx-0.67,cx+0.67,base+1.45,base+1.66,cz-0.88,cz+0.88],WHITE);
    k.block([cx-0.53,cx+0.53,base+1.66,base+1.72,cz-0.69,cz+0.69],[0.21,0.18,0.11]);
    for (i,a) in [0.1_f32,1.30,2.55,3.82,5.0].into_iter().enumerate(){
        let (u,v)=a.sin_cos();
        let root=[cx,base+1.65,cz];
        let middle=[cx+0.48*u,base+2.65+(i%2)as f32*0.45,cz+0.65*v];
        let tip=[cx+0.86*u,base+3.30+(i%2)as f32*0.45,cz+1.18*v];
        let left=[middle[0]-0.15*v,middle[1],middle[2]+0.28*u];
        let right=[middle[0]+0.15*v,middle[1],middle[2]-0.28*u];
        k.face([root,left,tip,middle],leaf);
        k.face([root,middle,tip,right],lit);
        k.face([middle,tip,left,root],leaf);
        k.face([right,tip,middle,root],lit);
    }
}
fn archive_books(k:&mut Kit<'_>,x:f32,h:f32) {
    for (j,c) in [NAVY,BLUE,RED,WHITE,BRIGHT].into_iter().enumerate(){
        let xx=x+j as f32*0.36;
        let y=h+1.95+(j%3)as f32*0.58;
        k.block([xx,xx+0.31,h,y,2.4,5.3],c);
        k.block([xx+0.05,xx+0.26,h+0.33,h+0.54,5.3,5.39],WHITE);
    }
}
pub(super) fn records(k:&mut Kit<'_>){
    // Actual northstar Time Archive six-unit fore counter: books, red
    // reader, brass lamp, ivory drawer records, books and planted pot.
    // Reduce the otherwise huge generic white counter foreground: a
    // shallow planted cabinet, six separate faces and low blocked
    // base sill that preserves the existing native footprint.
    let h=6.25;
    k.block([0.2,15.8,0.08,0.48,0.6,14.95],NAVY);
    k.block([0.38,15.62,0.48,0.84,1.1,13.6],BLUE);
    k.block([0.42,15.58,0.84,1.22,1.45,11.45],INK);
    for i in 0..6 {
        let x=0.50+i as f32*2.53;
        let w=2.42;
        k.block([x,x+w,1.22,5.6,1.7,9.7],RED);
        k.block([x-0.03,x+w+0.03,5.6,h,1.25,10.1],WHITE);
        k.block([x+0.15,x+w-0.15,1.6,5.28,9.7,9.94],NAVY);
        k.block([x+0.28,x+w-0.28,1.85,5.05,9.94,10.08],RED);
        for y in [2.18,4.65]{k.block([x+0.35,x+w-0.35,y,y+0.19,10.08,10.23],LIGHT);}
        k.block([x+0.9,x+1.52,4.18,4.5,10.09,10.32],WHITE);
    }
    archive_books(k,0.83,h);
    // Closed red original archive reader, angled panel with status light.
    let x=3.1;
    k.block([x,x+2.15,h,h+0.34,1.7,7.8],INK);
    k.block([x+0.08,x+2.07,h+0.34,h+3.0,1.9,6.3],RED);
    k.block([x+0.22,x+1.93,h+0.85,h+2.55,6.3,6.5],INK);
    k.block([x+0.38,x+1.77,h+1.08,h+2.31,6.51,6.63],SCREEN);
    k.block([x+0.4,x+1.75,h+1.25,h+1.43,6.64,6.70],CYAN);
    k.block([x+0.28,x+1.87,h+0.44,h+0.64,6.5,7.7],LIGHT);
    // The source lamp is an actual gold/brass post and warm shade.
    let x=6.7;
    k.block([x-0.78,x+0.78,h,h+0.25,3.6,7.5],GOLD);
    k.block([x-0.15,x+0.15,h+0.25,h+2.7,5.0,5.55],GOLD);
    k.block([x-0.7,x+0.7,h+2.4,h+3.19,4.1,6.5],LIGHT);
    k.block([x-0.52,x+0.52,h+3.19,h+3.46,4.4,6.2],GOLD);
    // Ivory archival drawer tower, not a repeated computer.
    let x=8.15;
    k.block([x,x+2.18,h,h+3.4,2.1,6.7],BLUE);
    for y in [h+0.25,h+1.8]{
        k.block([x+0.12,x+2.06,y,y+1.3,6.70,6.84],WHITE);
        k.block([x+0.35,x+1.83,y+0.55,y+0.77,6.84,6.91],NAVY);
        k.block([x+1.7,x+1.88,y+0.95,y+1.12,6.84,6.92],RED);
    }
    archive_books(k,10.96,h);
    archive_plant(k,14.4,5.2,h);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_time_archive_has_one_exact_nonwalkable_machine_slot(){
        let p=plans().iter().find(|p|p.map=="TimeCapsule").unwrap();
        assert!(source(p,12,2));
        assert!(!source(p,12,10));
        let q=plans().iter().find(|p|p.map=="TradeCenter").unwrap();
        assert!(!source(q,12,2));
        assert!((10..12).all(|z|(12..18).all(|x|p.cell(x,z)==Some((3,b'j')))));
    }
    #[test]
    fn native_archive_counter_has_shallow_six_unit_physical_furnishings(){
        let plan=plans().iter().position(|p|p.map=="TimeCapsule").unwrap();
        let p=&plans()[plan];
        assert!((10..12).all(|z|(12..18).all(|x|p.cell(x,z)==Some((3,b'j')))));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut mesh=TerrainMeshData::default();
        let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:12,z:10,role:b'j',plan},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};
        records(&mut k);
        assert!(k.mesh.solid.positions.iter().all(|v|v.iter().all(|n|n.is_finite())&&(0.0..=16.).contains(&v[0])&&(0.0..=16.).contains(&v[2])&&(0.0..=10.2).contains(&v[1])));
        assert!(k.mesh.solid.positions.iter().filter(|v|v[2]>11.5).all(|v|v[1]<1.3));
        for i in 0..6 {let x=0.50+i as f32*2.53;assert!(k.mesh.solid.positions.iter().any(|v|v[0]>x&&v[0]<x+2.42&&v[1]>7.5));}
        assert!(k.mesh.authored_cells.is_empty()&&k.mesh.footing_heights.is_empty());
    }
}