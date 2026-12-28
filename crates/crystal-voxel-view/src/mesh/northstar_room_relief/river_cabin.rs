//! Grand Rapids fisher's actual home: four source-authenticated furnishings.
//! The tank is intentionally empty: its existing sign records their release.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.13,0.07,0.05];
const OAK:Paint=[0.44,0.25,0.13];
const HONEY:Paint=[0.72,0.48,0.23];
const PALE:Paint=[0.86,0.70,0.48];
const WATER:Paint=[0.29,0.56,0.52];
const JADE:Paint=[0.10,0.34,0.31];
const GLASS:Paint=[0.53,0.79,0.72];
const GRAVEL:Paint=[0.32,0.39,0.32];
const RED:Paint=[0.55,0.13,0.12];
const THREAD:Paint=[0.96,0.73,0.53];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.09,0.,16.],DARK);
    for z in 0..4 {
        let v=z as f32*4.;
        let wood=if z%2==0 {[0.72,0.43,0.21]} else {[0.67,0.39,0.19]};
        k.block([0.06,15.94,0.09,0.13,v+0.06,v+3.94],wood);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn tank(k:&mut Kit<'_>) {
    k.block([0.75,15.25,0.13,6.2,2.0,14.2],OAK);
    k.block([0.55,15.45,6.2,6.8,1.65,14.55],HONEY);
    for x in [1.35,8.15] {
        k.block([x,x+6.35,1.1,5.45,14.2,14.55],DARK);
        k.block([x+0.27,x+6.08,1.38,5.16,14.55,14.78],HONEY);
        k.block([x+2.65,x+3.65,3.0,3.32,14.78,15.10],PALE);
    }
    k.block([1.0,15.,6.8,7.15,2.1,14.1],JADE);
    k.block([1.5,14.5,7.15,7.45,2.6,13.6],GRAVEL);
    // Dimensional clear tank lip and edges. Do not fabricate fish where
    // the native text explicitly says the Pokémon were returned.
    k.block([1.25,14.75,7.45,13.85,2.25,2.68],WATER);
    for x in [1.22,14.35] {k.block([x,x+0.43,7.45,13.85,2.68,13.65],GLASS);}
    for x in [1.17,14.38] {for z in [2.2,13.55] {
        k.block([x,x+0.45,7.15,14.2,z,z+0.45],JADE);
    }}
    k.block([1.68,14.32,8.0,8.11,2.68,13.55],WATER);
    for z in [2.10,13.65] {k.block([1.,15.,13.85,14.3,z,z+0.48],GLASS);}
    for x in [1.,14.5] {k.block([x,x+0.5,13.85,14.3,2.1,14.13],GLASS);}
    k.block([1.65,14.35,7.2,7.56,13.6,13.92],GLASS);
    for (x,z) in [(3.2,4.0),(5.4,11.7),(10.1,5.0),(12.6,10.2)] {
        k.ring([x,z],&[(0.48,7.45,GRAVEL),(0.57,7.61,GRAVEL),(0.22,7.78,PALE),(0.01,7.79,PALE)]);
    }
}
fn bench(k:&mut Kit<'_>) {
    for x in [1.1,13.4] {for z in [2.3,12.85] {k.block([x,x+1.3,0.13,4.8,z,z+1.25],OAK);}}
    k.block([0.75,15.25,4.6,5.48,1.5,14.5],HONEY);
    k.block([1.0,15.0,5.48,11.3,1.55,2.65],OAK);
    k.block([0.8,15.2,11.3,11.75,1.35,2.85],HONEY);
    for x in [0.9,14.05] {
        k.block([x,x+1.05,5.48,8.35,2.65,13.85],OAK);
        k.block([x-0.08,x+1.12,8.35,8.72,2.48,14.0],HONEY);
    }
    k.block([2.1,13.95,5.48,6.1,3.1,13.7],PALE);
    k.block([8.1,12.65,6.1,6.48,4.0,13.7],RED);
    k.block([8.1,12.65,4.9,6.48,13.7,14.1],RED);
    for x in [8.65,10.2,11.75] {
        k.block([x,x+0.22,6.48,6.53,4.1,13.75],THREAD);
        k.block([x,x+0.22,4.95,6.53,14.1,14.16],THREAD);
    }
    for z in [5.05,8.4,11.75] {k.block([8.1,12.65,6.53,6.58,z,z+0.2],THREAD);}
}
fn chest(k:&mut Kit<'_>) {
    k.block([1.,15.,0.13,7.4,2.0,14.2],OAK);
    k.block([0.65,15.35,7.4,7.95,1.65,14.55],HONEY);
    for y in [1.05,4.25] {
        k.block([1.8,14.2,y,y+2.7,14.2,14.55],DARK);
        k.block([2.1,13.9,y+0.25,y+2.45,14.55,14.78],HONEY);
        k.block([7.05,8.95,y+1.15,y+1.45,14.78,15.12],PALE);
    }
    k.ring([4.2,5.0],&[(1.38,7.95,OAK),(1.45,8.15,HONEY),(0.37,8.38,HONEY),(0.25,12.25,OAK)]);
    k.ring([4.2,5.0],&[(2.35,11.3,DARK),(2.3,11.5,PALE),(1.25,14.5,PALE),(1.15,14.7,HONEY),(0.01,14.7,HONEY)]);
    k.block([9.1,13.55,7.95,9.65,4.15,8.05],JADE);
    k.block([8.88,13.77,9.65,10.0,3.93,8.27],GLASS);
    k.block([11.1,11.53,8.45,8.97,8.05,8.36],PALE);
    k.ring([10.5,11.5],&[(0.83,7.95,DARK),(0.85,8.1,HONEY),(0.58,8.2,THREAD),(0.58,9.35,THREAD),(0.85,9.45,HONEY),(0.04,9.46,DARK)]);
}
fn oars(k:&mut Kit<'_>) {
    for x in [1.1,13.4] {for z in [2.0,12.8] {k.block([x,x+1.35,0.13,4.3,z,z+1.4],OAK);}}
    k.block([0.75,15.25,4.1,4.65,1.5,14.6],HONEY);
    // Low open rack retains the recognizable pair of paddle shafts/blades.
    for z in [2.5,12.4] {k.block([1.4,14.6,4.65,5.35,z,z+0.7],OAK);}
    for (x,z) in [(3.1,7.0),(6.1,3.9)] {
        let u:[f32;2]=[0.76,0.65];let n=[-u[1],u[0]];
        let p=|t:f32,w:f32,y:f32|[x+u[0]*t+n[0]*w,y,z+u[1]*t+n[1]*w];
        let profile=[(-1.0,0.65),(0.0,1.05),(2.1,1.05),(3.45,0.27),(10.6,0.27),(10.95,0.43)];
        for i in 0..profile.len()-1 {
            let (a,aw)=profile[i];let (b,bw)=profile[i+1];
            k.face([p(a,-aw,5.7),p(b,-bw,5.7),p(b,bw,5.7),p(a,aw,5.7)],HONEY);
            k.face([p(a,-aw,5.42),p(a,-aw,5.7),p(b,-bw,5.7),p(b,-bw,5.42)],OAK);
            k.face([p(b,bw,5.42),p(b,bw,5.7),p(a,aw,5.7),p(a,aw,5.42)],OAK);
            k.face([p(a,0.,5.71),p(b,0.,5.71),p(b,0.09,5.71),p(a,0.09,5.71)],PALE);
        }
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnGrandRapidsRiverCabin" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind{
        Kind::RiverTank=>tank(k),Kind::RiverBench=>bench(k),Kind::RiverChest=>chest(k),Kind::RiverOars=>oars(k),_=>return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
// Exact source sequence: timber, trout plaque, paddle, west curtain,
// pane A/B, east curtain, lantern, clock, timber. Distinct teal palette
// reflects the fisher's house rather than the Falls wool-room palette.
pub(super) fn rear_role(x:usize,z:usize)->Option<u8> {
    if x>=10 || z>=2 {return None;}
    Some(match (x,z) {(1|2,0)=>b'D',(8,0)=>b'A',_=>b'W'})
}
fn rear_course(k:&mut Kit<'_>,x:usize,z:usize) {
    if z==1 {
        k.block([0.,16.,0.,1.05,0.,16.],DARK);
        k.block([0.,16.,1.05,7.5,0.,15.65],OAK);
        for y in [2.15,4.5,6.75] {k.block([0.,16.,y,y+0.38,15.65,15.98],HONEY);}
        if (3..=6).contains(&x) {
            k.block([0.,16.,7.5,8.15,0.,16.],PALE);
            k.block([0.,16.,7.95,8.28,14.85,16.],HONEY);
        } else {k.block([0.,16.,7.5,8.08,0.,16.],HONEY);}
        return;
    }
    // Actual two-course timber structure, upper wall slim enough for
    // household decor, lower sill doesn't swallow the whole upper wall.
    k.block([0.,16.,0.,1.0,7.0,15.6],DARK);
    k.block([0.,16.,1.0,27.0,8.0,14.5],OAK);
    for i in 0..10 {
        let y=1.0+i as f32*2.6;
        k.block([0.03,15.97,y,y+2.38,14.5,15.0],if i%2==0 {HONEY}else{[0.61,0.36,0.17]});
        k.block([0.05,15.95,y+2.12,y+2.30,15.0,15.08],PALE);
    }
    k.block([0.,16.,27.,27.65,7.7,15.2],DARK);
    k.block([0.,16.,27.65,28.1,7.5,15.35],HONEY);
    match x {
        1=>trout_plaque(k),
        2=>paddle_plaque(k),
        3|6=>curtain(k,x==3),
        4|5=>window_pane(k,x==4),
        7=>wall_lantern(k),
        8=>wall_clock(k),
        _=>{},
    }
}
fn plaque(k:&mut Kit<'_>,mat:Paint,edge:Paint) {
    k.block([1.2,14.8,11.4,25.05,15.07,15.25],DARK);
    k.block([1.85,14.15,12.1,24.35,15.25,15.38],mat);
    for x in [1.2,14.1] {k.block([x,x+0.7,11.4,25.05,15.38,15.85],edge);}
    for y in [11.4,24.35] {k.block([1.2,14.8,y,y+0.70,15.38,15.85],edge);}
}
fn trout_plaque(k:&mut Kit<'_>) {
    plaque(k,JADE,OAK);
    // The existing displaytrout motif is a carved wall plaque, not a
    // spawned real fish. Sculpted wood silhouette and inlaid fin/eye.
    let z=15.55;
    let p=[[3.8,18.8,z],[6.1,21.0,z],[9.65,20.8,z],[12.4,18.8,z],[9.65,16.9,z],[6.0,16.8,z]];
    for i in 0..p.len() {
        let j=(i+1)%p.len();
        k.face([[8.,19.,z],p[j],p[i],[8.,19.,z]],PALE);
    }
    k.face([[4.4,18.8,z],[2.8,21.0,z],[2.8,16.6,z],[4.4,18.8,z]],HONEY);
    k.face([[7.0,20.8,z+0.02],[8.2,22.15,z+0.02],[9.4,20.8,z+0.02],[7.,20.8,z+0.02]],HONEY);
    k.face([[7.9,17.0,z+0.02],[9.0,15.75,z+0.02],[10.0,17.2,z+0.02],[7.9,17.0,z+0.02]],HONEY);
    k.block([11.0,11.4,19.05,19.45,z+0.03,z+0.12],DARK);
    k.block([6.0,9.5,18.45,18.62,z+0.03,z+0.1],OAK);
}
fn paddle_plaque(k:&mut Kit<'_>) {
    plaque(k,OAK,HONEY);
    // Existing diagonal paddle display in native classic art; carved
    // blade and turned shaft, thin raised relief above the frame.
    let x=4.2;let y=14.0;let z=15.55;
    let u:[f32;2]=[0.62,0.78];let n=[-u[1],u[0]];
    let p=|t:f32,w:f32,depth:f32|[x+t*u[0]+w*n[0],y+t*u[1]+w*n[1],depth];
    let profile=[(-0.2,0.85),(0.6,1.25),(2.6,1.25),(4.1,0.3),(11.6,0.23),(12.0,0.45)];
    for q in profile.windows(2) {
        let (a,w)=q[0];let (b,v)=q[1];
        k.face([p(a,-w,z),p(b,-v,z),p(b,v,z),p(a,w,z)],HONEY);
        k.face([p(a,-w,z-0.18),p(a,-w,z),p(b,-v,z),p(b,-v,z-0.18)],DARK);
    }
    k.face([p(0.7,-0.08,z+0.02),p(3.1,-0.08,z+0.02),p(3.1,0.08,z+0.02),p(0.7,0.08,z+0.02)],PALE);
}
fn curtain(k:&mut Kit<'_>,west:bool) {
    let (l,r)=if west {(7.9,15.45)}else{(0.55,8.1)};
    k.block([l-0.4,r+0.4,24.8,25.35,15.05,15.88],HONEY);
    for i in 0..4 {
        let a=l+i as f32*(r-l)/4.;let b=a+(r-l)/4.;
        let edge=if west{0.32*i as f32}else{0.32*(3-i)as f32};
        let color=if i%2==0{WATER}else{JADE};
        k.face([[a,24.8,15.75],[a+edge,14.6,15.95],[b-edge*0.2,14.6,15.95],[b,24.8,15.75]],color);
        k.face([[a+edge,14.6,15.95],[a,10.4,15.78],[b,10.4,15.78],[b-edge*0.2,14.6,15.95]],color);
    }
    k.block([l+0.15,r-0.15,14.18,14.92,15.52,15.95],PALE);
}
fn window_pane(k:&mut Kit<'_>,left:bool) {
    // Original native 2D lake-pane is cool teal; a real recessed jamb
    // holds the glazing and its simple shoreline silhouette.
    k.block([0.25,15.75,10.0,25.0,14.92,15.16],DARK);
    k.block([1.0,15.0,10.78,24.24,15.16,15.27],GLASS);
    k.block([1.0,15.0,10.78,14.25,15.28,15.36],WATER);
    for x in [0.35,14.75] {k.block([x,x+0.9,10.0,25.0,15.25,15.85],HONEY);}
    for y in [10.0,24.15] {k.block([0.25,15.75,y,y+0.85,15.24,15.87],PALE);}
    k.block([7.7,8.3,10.78,24.24,15.28,15.68],HONEY);
    let x=if left{4.5}else{11.5};
    k.block([x-0.4,x+0.4,14.1,19.2,15.28,15.36],JADE);
    for (y,w) in [(16.0,2.4),(17.8,1.85),(19.4,1.25)] {
        k.face([[x-w,y,15.37],[x+w,y,15.37],[x,y+3.1,15.37],[x,y+3.1,15.37]],JADE);
    }
    for (x,y) in [(3.3,12.7),(10.4,13.2)] {k.block([x,x+2.14,y,y+0.16,15.37,15.41],PALE);}
    k.block([0.05,15.95,9.45,10.1,15.12,15.96],HONEY);
}
fn wall_lantern(k:&mut Kit<'_>) {
    const BRASS:Paint=[0.83,0.50,0.13];
    const FLAME:Paint=[0.95,0.70,0.23];
    // Actual amber lantern frame in original wall motif, cage and glow
    // behind bars. Does not simulate a new gameplay light source.
    plaque(k,OAK,HONEY);
    k.block([5.1,10.9,13.6,14.6,15.38,15.91],BRASS);
    k.block([5.7,10.3,14.6,21.4,15.44,15.77],FLAME);
    k.block([5.1,10.9,21.4,22.4,15.38,15.91],BRASS);
    for x in [5.0,7.8,10.5] {k.block([x,x+0.36,14.55,21.45,15.77,15.96],DARK);}
    k.block([6.4,9.6,22.4,23.55,15.54,15.91],DARK);
    k.block([7.5,8.5,23.55,24.4,15.57,15.88],BRASS);
}
fn disc_face(k:&mut Kit<'_>,x:f32,y:f32,z:f32,r:f32,c:Paint) {
    for i in 0..16 {
        let a=std::f32::consts::TAU*i as f32/16.;let b=std::f32::consts::TAU*(i+1)as f32/16.;
        k.face([[x,y,z],[x+r*a.cos(),y+r*a.sin(),z],[x+r*b.cos(),y+r*b.sin(),z],[x,y,z]],c);
    }
}
fn wall_clock(k:&mut Kit<'_>) {
    let (x,y)=(8.0,18.6);
    disc_face(k,x,y,15.12,6.5,DARK);
    disc_face(k,x,y,15.25,6.05,HONEY);
    disc_face(k,x,y,15.39,5.15,PALE);
    for i in 0..12 {
        let a=std::f32::consts::TAU*i as f32/12.;
        let xx=x+4.37*a.cos();let yy=y+4.37*a.sin();
        k.block([xx-0.19,xx+0.19,yy-0.22,yy+0.22,15.4,15.49],DARK);
    }
    k.block([x-0.25,x+0.25,y,y+3.32,15.49,15.57],DARK);
    k.block([x-2.4,x,y-0.24,y+0.24,15.49,15.57],DARK);
    disc_face(k,x,y,15.62,0.43,DARK);
}
pub(super) fn back_wall(k:&mut Kit<'_>,role:u8)->bool {
    let p=&plans()[k.plot.plan];
    if p.map!="MnGrandRapidsRiverCabin" || p.width!=10 || p.height!=10 {return false;}
    let (x,z)=(k.plot.x,k.plot.z);
    if rear_role(x,z)!=Some(role) || p.cell(x,z)!=Some((0x0a,role)) {return false;}
    let start=k.mesh.solid.positions.len();
    rear_course(k,x,z);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
