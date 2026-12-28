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
