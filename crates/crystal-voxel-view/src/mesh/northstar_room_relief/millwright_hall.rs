//! Grand Rapids wheelwright's actual seized-wheel and sluice service model.
//! Art and dimensional geometry only: the existing repair/service scripts
//! own all progression, event state and move-teaching behavior.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.11,0.08,0.055];const WOOD:Paint=[0.48,0.28,0.15];
const OAK:Paint=[0.71,0.46,0.22];const PALE:Paint=[0.84,0.68,0.42];
const IRON:Paint=[0.18,0.24,0.28];const STEEL:Paint=[0.38,0.46,0.50];
const SILVER:Paint=[0.66,0.74,0.75];const BRASS:Paint=[0.78,0.56,0.24];
const WATER:Paint=[0.19,0.52,0.71];const CYAN:Paint=[0.52,0.77,0.83];
const PAPER:Paint=[0.86,0.83,0.69];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..4 {let v=z as f32*4.;
        k.block([0.08,15.92,0.08,0.12,v+0.08,v+3.92],if z%2==0{[0.66,0.39,0.20]}else{[0.59,0.34,0.17]});
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn table(k:&mut Kit<'_>,h:f32) {
    for x in [0.8,14.0] {for z in [1.2,13.4] {k.block([x,x+1.15,0.13,h-0.36,z,z+1.15],WOOD);}}
    k.block([0.5,15.5,h-0.55,h,0.65,15.35],OAK);
    k.block([1.0,15.0,h-1.45,h-0.63,13.9,15.0],WOOD);
}
// Vertical wheel cylinder and connected spokes, oriented across a real
// east-west open trough, with shaft through its bearing supports.
fn model(k:&mut Kit<'_>) {
    table(k,4.3);
    k.block([0.5,15.5,4.3,4.75,2.1,14.1],IRON);
    k.block([0.75,15.25,4.75,5.1,2.42,13.8],WATER);
    for z in [2.1,13.78] {
        k.block([0.5,15.5,4.75,6.45,z,z+0.33],STEEL);
        k.block([0.5,15.5,6.45,6.68,z-0.08,z+0.41],SILVER);
    }
    for x in [0.8,8.1,10.0,13.7] {k.block([x,x+0.53,5.1,5.15,10.1,10.27],CYAN);}
    let (x,y)=(4.3,10.2);
    let p=|a:f32,r:f32,z:f32|[x+r*3.13*a.cos(),y+r*5.0*a.sin(),z];
    for i in 0..12 {
        let a=std::f32::consts::TAU*i as f32/12.;
        let b=std::f32::consts::TAU*(i+1)as f32/12.;
        for z in [4.8,11.2] {
            k.face([p(a,1.0,z),p(b,1.0,z),p(b,0.75,z),p(a,0.75,z)],OAK);
            k.face([p(a,0.75,z+0.1),p(b,0.75,z+0.1),p(b,1.0,z+0.1),p(a,1.0,z+0.1)],WOOD);
        }
        // Twelve wooden paddles with visibly raised blade edges.
        let e=a+0.115;
        k.face([p(a,0.72,4.9),p(a,1.0,4.9),p(a,1.0,11.1),p(a,0.72,11.1)],PALE);
        k.face([p(e,0.72,11.1),p(e,1.0,11.1),p(e,1.0,4.9),p(e,0.72,4.9)],WOOD);
        k.face([p(a,1.0,4.9),p(e,1.0,4.9),p(e,1.0,11.1),p(a,1.0,11.1)],OAK);
        if i%2==0 {
            // Six spokes reach from central bearing to wooden rim.
            for z in [4.65,11.35] {
                let e=a+0.10;let d=a-0.10;
                k.face([p(d,0.18,z),p(d,0.77,z),p(e,0.77,z),p(e,0.18,z)],OAK);
                k.face([p(e,0.18,z+0.07),p(e,0.77,z+0.07),p(d,0.77,z+0.07),p(d,0.18,z+0.07)],WOOD);
            }
        }
    }
    // Axle and structural bearing saddles at both sides of channel.
    for z in [1.25,13.05] {
        k.block([3.45,5.15,4.3,9.65,z,z+1.55],WOOD);
        k.block([3.2,5.40,9.65,10.8,z,z+1.55],IRON);
        k.block([3.62,4.98,10.8,11.05,z,z+1.55],BRASS);
    }
    k.block([3.95,4.65,9.68,10.72,1.0,15.0],STEEL);
    for z in [4.5,11.25] {k.block([3.55,5.05,9.1,11.28,z,z+0.40],BRASS);}
    // Downstream gate physically spans the same open model flume. Gate
    // plate held above waterline depicts the original flow-direction clue.
    for z in [2.25,12.8] {
        k.block([11.25,12.1,4.3,16.35,z,z+0.92],IRON);
        k.block([11.13,12.22,16.35,16.78,z-0.12,z+1.04],SILVER);
    }
    k.block([11.1,12.25,16.35,16.90,2.05,13.94],IRON);
    k.block([11.45,11.9,8.05,12.2,3.17,12.78],STEEL);
    for z in [3.55,7.75,11.85] {k.block([11.2,11.45,8.05,12.2,z,z+0.35],SILVER);}
    k.ring([11.68,8.0],&[(0.35,12.2,BRASS),(0.29,16.82,STEEL),
        (0.92,16.93,IRON),(0.92,17.25,BRASS),(0.35,17.28,IRON),(0.01,17.29,IRON)]);
    k.block([9.15,10.75,5.1,5.16,10.8,11.02],CYAN);
    k.face([[10.74,5.17,10.48],[10.74,5.17,11.35],[11.25,5.17,10.92],[11.25,5.17,10.92]],CYAN);
}
fn gauge(k:&mut Kit<'_>) {
    table(k,6.0);
    k.block([2.0,13.0,6.0,6.55,6.1,10.2],IRON);
    k.block([3.4,4.1,6.55,12.9,7.4,8.1],BRASS);
    k.block([11.0,11.7,6.55,10.85,7.4,8.1],STEEL);
    // Vertical gauge dial with octagonal housing and actual needle.
    let (x,y,z)=(4.0,14.6,8.15);
    let p=|a:f32,r:f32,depth:f32|[x+r*a.cos(),y+r*a.sin(),z+depth];
    for i in 0..16 {
        let a=std::f32::consts::TAU*i as f32/16.;let b=std::f32::consts::TAU*(i+1)as f32/16.;
        k.face([p(a,2.7,0.),p(b,2.7,0.),p(b,2.7,0.65),p(a,2.7,0.65)],IRON);
        k.face([[x,y,z+0.65],p(a,2.5,0.65),p(b,2.5,0.65),[x,y,z+0.65]],PAPER);
        k.face([p(a,2.7,0.65),p(b,2.7,0.65),p(b,2.5,0.65),p(a,2.5,0.65)],STEEL);
        if i%2==0 {k.face([p(a-0.025,2.2,0.66),p(a+0.025,2.2,0.66),p(a+0.025,1.85,0.66),p(a-0.025,1.85,0.66)],DARK);}
    }
    k.face([[x-0.16,y-0.12,z+0.68],[x+0.16,y+0.12,z+0.68],[x+1.55,y+1.30,z+0.68],[x+1.52,y+1.25,z+0.68]],DARK);
    k.ring([11.35,7.77],&[(1.2,10.85,STEEL),(1.3,11.05,BRASS),(0.7,11.28,IRON),(0.01,11.30,IRON)]);
    k.block([11.17,11.53,11.30,12.45,7.59,7.95],STEEL);
    k.block([1.2,13.7,6.55,7.15,7.35,8.2],BRASS);
}
fn bench(k:&mut Kit<'_>) {
    table(k,7.0);
    // Bench vice and a real oil can match the existing repair instruction.
    k.block([1.6,8.1,7.0,8.0,3.0,10.9],IRON);
    for x in [2.2,6.3] {k.block([x,x+1.2,8.0,11.25,3.6,9.95],STEEL);k.block([x-0.13,x+1.33,11.25,11.6,3.4,10.15],SILVER);}
    k.block([2.45,7.9,9.5,9.9,10.0,10.5],STEEL);
    k.block([7.8,8.12,8.28,11.6,10.36,10.68],STEEL);
    k.ring([12.4,7.3],&[(1.55,7.0,IRON),(1.65,7.25,BRASS),(1.55,9.75,BRASS),(0.63,10.1,IRON),(0.32,10.5,STEEL),(0.29,11.65,BRASS),(0.02,11.67,BRASS)]);
    k.block([12.35,12.6,11.35,11.67,4.3,7.3],BRASS);
    k.block([12.35,12.6,11.0,11.67,4.1,4.45],BRASS);
    k.block([11.8,13.0,9.0,9.32,8.65,9.15],PALE);
    k.block([2.2,7.1,7.0,7.26,12.0,12.65],STEEL);
    k.block([2.2,3.5,7.0,7.75,11.62,13.03],IRON);
}
fn spares(k:&mut Kit<'_>) {
    table(k,6.1);
    for (x,z,r) in [(4.5,6.0,2.75),(11.5,6.85,2.15)] {
        k.ring([x,z],&[(r-0.38,6.1,IRON),(r-0.25,6.40,STEEL),(r-0.25,7.15,SILVER),
            (r-0.75,7.3,IRON),(r*0.36,7.3,STEEL),(r*0.32,6.10,IRON)]);
        for i in 0..8 {
            let a=std::f32::consts::TAU*i as f32/8.;
            let xx=x+(r-0.27)*a.cos();let zz=z+(r-0.27)*a.sin();
            k.block([xx-0.34,xx+0.34,6.24,7.18,zz-0.34,zz+0.34],STEEL);
        }
    }
    for x in [2.3,5.4,8.6,11.8] {
        k.ring([x,12.0],&[(0.73,6.1,IRON),(0.77,6.32,STEEL),(0.57,6.56,SILVER),(0.31,6.56,IRON),(0.29,6.13,IRON)]);
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnGrandRapidsMillwrightHall" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::MillwrightModel=>model(k),Kind::MillwrightGauge=>gauge(k),Kind::MillwrightBench=>bench(k),Kind::MillwrightSpares=>spares(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
