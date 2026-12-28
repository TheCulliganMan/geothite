//! Moorhead native grain-quality exhibits. Preserve the original sorter
//! sign used by Wet Seed Lot; paired west/east trays provide its visual clue.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.11,0.08,0.055];const WOOD:Paint=[0.52,0.30,0.18];
const OAK:Paint=[0.71,0.48,0.26];const STEEL:Paint=[0.34,0.42,0.47];
const LIGHT:Paint=[0.64,0.70,0.73];const BRASS:Paint=[0.78,0.56,0.24];
const GRAIN:Paint=[0.88,0.70,0.33];const WET:Paint=[0.42,0.28,0.14];
const CANVAS:Paint=[0.76,0.60,0.37];const PAPER:Paint=[0.88,0.84,0.66];
const HUMUS:Paint=[0.15,0.095,0.058];const LOAM:Paint=[0.38,0.21,0.12];
const SUBSOIL:Paint=[0.61,0.38,0.19];const LEAF:Paint=[0.25,0.53,0.20];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..2 {for x in 0..2 {
        let (x,z)=(x as f32*8.,z as f32*8.);
        k.block([x+0.08,x+7.92,0.08,0.12,z+0.08,z+7.92],[0.49,0.47,0.42]);
        k.block([x+0.18,x+0.3,0.12,0.14,z+0.2,z+7.7],LIGHT);
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn table(k:&mut Kit<'_>,h:f32) {
    for x in [0.8,14.0] {for z in [1.1,13.3] {
        k.block([x,x+1.1,0.13,h-0.4,z,z+1.2],WOOD);
    }}
    k.block([0.5,15.5,h-0.6,h,0.65,15.35],OAK);
    k.block([0.95,15.05,h-1.4,h-0.62,13.8,15.0],WOOD);
}
fn sorter(k:&mut Kit<'_>) {
    table(k,5.8);
    // West grain pours freely, east remains a distinctly wet/clumped
    // sample, matching the existing optional quest's explicit physical clue.
    for (i,x) in [4.3,11.7].into_iter().enumerate() {
        let c=if i==0 {GRAIN}else{WET};
        for dx in [-2.2,2.2] {k.block([x+dx-0.21,x+dx+0.21,5.8,17.25,2.0,2.72],STEEL);}
        k.block([x-2.55,x+2.55,17.0,17.65,1.8,2.95],LIGHT);
        // Real funnel profile with open mouth, grain surface, collar, and
        // separate output chute. Scale-lot geometry stays on original case.
        k.ring([x,5.5],&[(0.64,8.65,STEEL),(0.64,10.0,STEEL),(1.1,10.45,BRASS),
            (2.65,15.85,LIGHT),(2.65,16.28,STEEL),(2.42,16.45,LIGHT),
            (2.14,16.2,STEEL),(2.06,15.7,c),(0.02,15.55,c)]);
        k.block([x-0.54,x+0.54,7.85,8.65,5.0,6.05],DARK);
        k.block([x-2.8,x+2.8,5.8,6.15,8.2,13.85],STEEL);
        for xx in [x-2.8,x+2.37] {k.block([xx,xx+0.43,6.15,7.65,8.2,13.85],LIGHT);}
        for z in [8.2,13.42] {k.block([x-2.37,x+2.37,6.15,7.64,z,z+0.43],LIGHT);}
        k.block([x-2.32,x+2.32,6.15,6.48,8.66,13.35],c);
        if i==0 {
            for j in 0..9 {let xx=x-1.8+(j%3)as f32*1.35;let zz=9.05+(j/3)as f32*1.25;
                k.ring([xx,zz],&[(0.14,6.48,GRAIN),(0.20,6.58,BRASS),(0.04,6.71,GRAIN)]);}
            for j in 0..5 {let yy=6.6+j as f32*0.25;
                k.block([x-0.09,x+0.09,yy,yy+0.12,6.2+j as f32*0.43,6.37+j as f32*0.43],GRAIN);}
        } else {
            for (xx,zz,r) in [(x-1.30,9.8,0.67),(x+0.35,11.7,0.78),(x+1.28,9.9,0.53)] {
                k.ring([xx,zz],&[(r*0.8,6.48,WET),(r,6.74,WET),(r*0.74,7.13,LOAM),(r*0.32,7.29,WET),(0.01,7.30,WET)]);
            }
        }
    }
    k.block([7.7,8.3,5.8,17.1,2.05,2.7],STEEL);
    k.block([7.53,8.47,17.1,17.5,1.94,2.81],BRASS);
}
fn soil(k:&mut Kit<'_>) {
    table(k,6.2);
    for x in [4.2,11.8] {
        let (l,r)=(x-3.25,x+3.25);
        // A true cross-section of Red River black loam, layer bands and
        // visible exposed root structure inside the open demonstrator.
        k.block([l,r,6.2,7.05,2.4,13.9],STEEL);
        k.block([l+0.3,r-0.3,7.05,8.35,2.65,13.55],SUBSOIL);
        k.block([l+0.3,r-0.3,8.35,9.35,2.65,13.55],LOAM);
        k.block([l+0.3,r-0.3,9.35,10.65,2.65,13.55],HUMUS);
        for xx in [l,r-0.25] {k.block([xx,xx+0.25,6.2,11.0,2.2,13.95],LIGHT);}
        k.block([l,r,10.65,11.0,2.2,2.48],LIGHT);
        k.block([l,r,6.5,7.0,13.55,14.02],LIGHT);
        for delta in [-1.65,0.15,1.65] {
            let xx=x+delta;
            k.block([xx-0.09,xx+0.09,10.65,14.2,12.0,12.19],LEAF);
            // Broad paired foliage; actual root descending down front face.
            k.face([[xx,12.8,12.12],[xx-0.85,13.48,12.0],[xx-1.17,14.1,12.04],[xx-0.23,13.96,12.15]],LEAF);
            k.face([[xx,13.15,12.12],[xx+0.31,14.05,12.14],[xx+1.1,14.45,12.18],[xx+0.78,13.51,12.22]],LEAF);
            let z=13.57;
            for (a,b,y) in [(0.0,0.16,10.65),(0.16,-0.12,9.71),(-0.12,0.22,8.77)] {
                k.face([[xx+a-0.055,y,z],[xx+a+0.055,y,z],[xx+b+0.055,y-0.94,z],[xx+b-0.055,y-0.94,z]],PAPER);
            }
        }
        for dx in [-2.2,-0.8,1.5] {k.block([x+dx,x+dx+0.45,7.36,7.52,13.56,13.61],LOAM);}
    }
}
fn desk(k:&mut Kit<'_>) {
    table(k,7.0);
    k.block([1.7,8.7,7.0,8.0,3.1,11.8],STEEL);
    k.ring([5.2,6.4],&[(2.55,8.0,IRON_PAINT),(2.70,8.3,STEEL),(2.2,8.45,LIGHT),(0.01,8.45,LIGHT)]);
    k.block([5.0,5.38,8.45,12.15,3.1,3.7],STEEL);
    k.block([3.15,7.2,12.15,13.7,2.4,4.3],DARK);
    k.block([3.55,6.8,12.4,13.45,4.3,4.45],LIGHT);
    k.block([4.05,6.35,12.6,12.74,4.45,4.49],DARK);
    k.block([10.0,14.0,7.0,7.22,3.35,12.7],PAPER);
    for z in [5.0,7.0,9.0,11.0] {k.block([10.5,13.5,7.22,7.27,z,z+0.11],DARK);}
}
const IRON_PAINT:Paint=[0.19,0.25,0.29];
fn cabinet(k:&mut Kit<'_>) {
    // Low specimen chest, with all four jars visible from actual overhead
    // camera rather than disappearing under an opaque upper shelf.
    k.block([1.0,15.0,0.13,6.65,1.2,14.7],WOOD);
    k.block([0.7,15.3,6.65,7.15,0.85,15.05],OAK);
    for x in [1.5,8.0] {
        k.block([x,x+6.1,1.2,5.65,14.7,14.95],DARK);
        k.block([x+0.27,x+5.83,1.47,5.38,14.95,15.12],OAK);
        k.block([x+2.5,x+3.6,3.1,3.42,15.12,15.38],BRASS);
    }
    for (x,z,col) in [(4.4,4.4,GRAIN),(11.4,4.4,WET),(4.4,11.1,BRASS),(11.4,11.1,CANVAS)] {
        let y=7.15;
        k.ring([x,z],&[(1.92,y,LIGHT),(2.05,y+0.25,LIGHT),(2.05,y+3.5,col),(1.85,y+4.0,LIGHT),(1.85,y+4.5,DARK),(2.08,y+4.65,BRASS),(0.01,y+4.66,BRASS)]);
        k.block([x-1.25,x+1.25,y+1.3,y+2.85,z+1.98,z+2.12],PAPER);
    }
}
fn sacks(k:&mut Kit<'_>) {
    table(k,4.3);
    for (i,(x,col)) in [(3.0,CANVAS),(8.0,CANVAS),(13.0,[0.67,0.48,0.25])].into_iter().enumerate() {
        let h=if i==1 {1.0}else{0.0};
        k.ring([x,7.2],&[(1.2,4.3,WOOD),(1.73,4.7,col),(2.01,7.0,col),
            (1.91,13.15-h,col),(1.35,14.9-h,col),(0.89,15.3-h,WOOD),
            (1.30,15.6-h,col),(0.86,15.79-h,GRAIN),(0.01,15.75-h,GRAIN)]);
        k.block([x-0.72,x+0.72,9.3,10.65,9.05,9.20],PAPER);
        k.block([x-0.42,x+0.42,9.83,10.02,9.20,9.24],DARK);
        k.block([x-0.74,x+0.74,15.05-h,15.29-h,8.1,8.33],BRASS);
    }
}
fn samples(k:&mut Kit<'_>) {
    table(k,6.25);
    for (i,col) in [GRAIN,BRASS,WET,CANVAS].into_iter().enumerate() {
        let x=1.1+i as f32*3.75;
        k.block([x,x+3.4,6.25,6.65,2.2,13.1],DARK);
        k.block([x+0.24,x+3.16,6.65,6.91,2.5,12.7],col);
        for xx in [x,x+3.14] {k.block([xx,xx+0.26,6.65,7.45,2.2,13.1],OAK);}
        for z in [2.2,12.84] {k.block([x+0.26,x+3.14,6.65,7.45,z,z+0.26],OAK);}
        for j in 0..12 {
            let xx=x+0.6+(j%3)as f32*0.94;let z=3.2+(j/3)as f32*2.2;
            k.ring([xx,z],&[(0.13,6.91,col),(0.2,7.02,if i%2==0{BRASS}else{GRAIN}),(0.04,7.1,col)]);
        }
        k.block([x+0.2,x+3.2,6.25,6.48,13.6,14.7],PAPER);
        k.block([x+0.65,x+2.7,6.48,6.52,14.0,14.11],DARK);
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnWcnMoorheadGrainExchange" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::MoorSorter=>sorter(k),Kind::MoorSoil=>soil(k),Kind::MoorDesk=>desk(k),Kind::MoorCabinet=>cabinet(k),Kind::MoorSacks=>sacks(k),Kind::MoorSamples=>samples(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
