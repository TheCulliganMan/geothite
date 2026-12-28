//! Ely portage outfitter: native-authenticated chart, paddle repair station,
//! harness fitting bench, expedition packs and counter. No path mutations.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.13,0.08,0.046];const OAK:Paint=[0.46,0.27,0.15];
const HONEY:Paint=[0.70,0.45,0.24];const PALE:Paint=[0.87,0.72,0.51];
const CANVAS:Paint=[0.24,0.48,0.37];const CANVAS_LIGHT:Paint=[0.40,0.59,0.44];
const KHAKI:Paint=[0.60,0.47,0.29];const LEATHER:Paint=[0.29,0.18,0.10];
const STEEL:Paint=[0.35,0.42,0.42];const BRASS:Paint=[0.80,0.58,0.26];
const PAPER:Paint=[0.87,0.89,0.81];const WATER:Paint=[0.24,0.56,0.70];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..4 {let v=z as f32*4.;
        k.block([0.08,15.92,0.08,0.12,v+0.08,v+3.92],if z%2==0{HONEY}else{[0.66,0.42,0.20]});
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn table(k:&mut Kit<'_>,height:f32) {
    for x in [0.85,14.0] {for z in [1.5,13.25] {
        k.block([x,x+1.15,0.13,height-0.4,z,z+1.2],OAK);
    }}
    k.block([0.55,15.45,height-0.55,height,0.85,15.15],HONEY);
    k.block([1.1,14.9,height-1.7,height-0.6,13.15,14.85],OAK);
}
fn charts(k:&mut Kit<'_>) {
    table(k,5.8);
    // Large folded map, lakes and carry routes shown on actual sloped paper.
    let h=|z:f32|11.8-(z-2.0)*5.0/12.0;
    k.face([[0.7,h(14.0),14.0],[15.3,h(14.0),14.0],[15.3,h(2.0),2.0],[0.7,h(2.0),2.0]],OAK);
    let page=|x:f32,z:f32,dy:f32|[x,h(z)+dy,z];
    for (l,r) in [(1.0,7.9),(8.1,15.0)] {
        k.face([page(l,13.3,0.06),page(r,13.3,0.06),page(r,2.7,0.06),page(l,2.7,0.06)],PAPER);
    }
    for (x,z,rx,rz) in [(3.0,6.1,1.2,2.4),(7.1,9.6,1.45,2.0),(12.45,6.9,1.55,2.65)] {
        for i in 0..10 {
            let a=std::f32::consts::TAU*i as f32/10.;
            let b=std::f32::consts::TAU*(i+1) as f32/10.;
            let q=|a:f32|page(x+rx*a.cos(),z+rz*a.sin()*(1.+0.10*(3.*a).cos()),0.085);
            k.face([page(x,z,0.085),q(b),q(a),page(x,z,0.085)],WATER);
        }
    }
    for (x,z) in [(4.15,7.3),(4.75,7.7),(5.4,8.2),(5.95,8.6),(8.5,9.4),(9.1,9.15),(9.7,8.9),(10.3,8.5),(10.9,8.2)] {
        k.face([page(x-0.11,z+0.16,0.10),page(x+0.11,z+0.16,0.10),page(x+0.11,z-0.16,0.10),page(x-0.11,z-0.16,0.10)],DARK);
    }
    // Raised wooden map clamp and real small brass chart weight.
    k.block([0.6,15.4,11.8,12.15,1.7,2.3],HONEY);
    k.ring([13.6,13.2],&[(0.53,6.8,OAK),(0.62,6.92,BRASS),(0.40,7.1,BRASS),(0.01,7.11,BRASS)]);
}
fn paddle(k:&mut Kit<'_>,x:f32,z:f32) {
    // Continuous shaft ends in a shaped blade with curved wood shoulder,
    // not a flat side profile pasted on the wall.
    let profile=[(6.4,0.32),(7.2,0.76),(9.5,0.82),(11.2,0.54),(12.1,0.16),(20.2,0.16),(20.38,0.42),(20.85,0.35)];
    for pair in profile.windows(2) {
        let (a,r)=pair[0];let (b,s)=pair[1];
        let pt=|h:f32,w:f32,d:f32|[x+w,h,z+d];
        k.face([pt(a,-r,0.27),pt(a,r,0.27),pt(b,s,0.27),pt(b,-s,0.27)],HONEY);
        k.face([pt(a,r,0.27),pt(a,r,-0.27),pt(b,s,-0.27),pt(b,s,0.27)],OAK);
        k.face([pt(a,-r,-0.27),pt(a,-r,0.27),pt(b,-s,0.27),pt(b,-s,-0.27)],OAK);
        k.face([pt(a,r,-0.27),pt(a,-r,-0.27),pt(b,-s,-0.27),pt(b,s,-0.27)],OAK);
    }
    k.block([x-0.10,x+0.10,7.45,10.6,z+0.27,z+0.31],PALE);
}
fn tools(k:&mut Kit<'_>) {
    table(k,5.8);
    for x in [1.0,14.1] {k.block([x,x+0.9,5.8,21.2,1.6,2.8],OAK);}
    for y in [7.1,16.6,20.85] {k.block([0.7,15.3,y,y+0.5,1.6,2.8],HONEY);}
    for x in [3.0,6.7,10.2] {
        paddle(k,x,3.5);
        k.block([x-0.38,x+0.38,16.25,17.15,2.8,3.22],LEATHER);
    }
    // Physical bench clamp and hand tools within same repair plot.
    k.block([11.6,14.7,5.8,6.7,8.5,13.8],STEEL);
    k.block([12.0,12.6,6.7,9.6,9.0,13.2],DARK);
    k.block([13.7,14.3,6.7,9.6,9.0,13.2],DARK);
    k.block([12.1,14.2,8.3,8.65,13.2,13.65],BRASS);
    k.block([13.0,13.32,7.25,9.6,13.65,14.0],STEEL);
    k.block([2.1,6.15,5.8,6.05,11.2,12.0],PALE);
    k.block([5.8,7.0,5.8,6.7,10.7,12.5],LEATHER);
    k.block([8.15,9.1,5.8,8.0,10.6,11.3],STEEL);
}
// Canvas body cross-section has front and back facets, rounded top
// shoulder with padded straps, actual stitched pocket and belt.
fn pack(k:&mut Kit<'_>,x:f32,y:f32,z:f32,w:f32,h:f32,depth:f32,c:Paint) {
    let ring=[(-0.5,0.10),(-0.36,0.),(0.36,0.),(0.5,0.10),(0.5,0.78),(0.32,0.98),(-0.32,0.98),(-0.5,0.78)];
    let pt=|i:usize,d:f32|[x+ring[i%8].0*w,y+ring[i%8].1*h,z+d];
    for i in 0..8 {
        k.face([pt(i,-depth*0.5),pt(i+1,-depth*0.5),pt(i+1,depth*0.5),pt(i,depth*0.5)],c);
        k.face([[x,y+h*0.5,z+depth*0.5],pt(i,depth*0.5),pt(i+1,depth*0.5),[x,y+h*0.5,z+depth*0.5]],c);
        k.face([[x,y+h*0.5,z-depth*0.5],pt(i+1,-depth*0.5),pt(i,-depth*0.5),[x,y+h*0.5,z-depth*0.5]],c);
    }
    k.block([x-w*0.37,x+w*0.37,y+h*0.73,y+h*0.91,z+depth*0.5,z+depth*0.59],CANVAS_LIGHT);
    k.block([x-w*0.26,x+w*0.26,y+h*0.20,y+h*0.49,z+depth*0.50,z+depth*0.68],CANVAS_LIGHT);
    for side in [-1.0,1.0] {
        let sx=x+side*w*0.27;let a=w*0.08;
        k.block([sx-a,sx+a,y+h*0.10,y+h*0.87,z+depth*0.59,z+depth*0.64],LEATHER);
        k.block([sx-a*1.15,sx+a*1.15,y+h*0.49,y+h*0.55,z+depth*0.64,z+depth*0.70],BRASS);
    }
    k.block([x-w*0.40,x+w*0.40,y+h*0.16,y+h*0.23,z+depth*0.50,z+depth*0.61],LEATHER);
    k.block([x-w*0.12,x+w*0.12,y+h*0.92,y+h*1.06,z-depth*0.12,z+depth*0.12],LEATHER);
}
fn harness(k:&mut Kit<'_>) {
    table(k,6.0);
    pack(k,3.2,6.0,7.4,4.7,10.1,5.8,CANVAS);
    pack(k,12.9,6.0,7.2,4.4,9.3,5.2,KHAKI);
    // The central fitting sample exposes shoulder padding, adjustment
    // straps and hip belt, as the native sign describes.
    k.block([6.5,9.7,6.0,15.4,5.2,6.2],DARK);
    for x in [6.8,8.9] {
        k.block([x,x+0.66,10.1,14.5,6.2,6.86],KHAKI);
        k.block([x,x+0.66,8.4,10.1,6.86,7.3],KHAKI);
        k.block([x+0.14,x+0.51,7.6,10.25,7.3,7.52],LEATHER);
    }
    k.block([5.7,10.5,6.7,8.25,6.2,7.55],KHAKI);
    k.block([7.55,8.65,7.0,7.9,7.55,7.83],BRASS);
    k.block([7.9,8.3,7.25,7.65,7.83,7.9],DARK);
}
fn packs(k:&mut Kit<'_>) {
    table(k,4.0);
    pack(k,4.1,4.0,7.0,6.7,12.0,6.2,CANVAS);
    pack(k,11.6,4.0,7.0,5.9,10.5,6.8,KHAKI);
}
fn counter(k:&mut Kit<'_>) {
    table(k,7.0);
    k.ring([4.55,6.0],&[(2.07,7.,DARK),(2.15,7.26,BRASS),(1.72,7.42,BRASS),(1.58,7.48,PAPER),(0.04,7.49,PAPER)]);
    // Compass needle, physical paper field log and a coiled tie-down.
    k.face([[4.2,7.52,6.75],[4.55,7.52,4.73],[4.85,7.52,6.75],[4.55,7.52,6.55]],LEATHER);
    k.block([9.0,13.7,7.0,7.28,3.3,9.4],LEATHER);
    k.block([9.2,13.5,7.28,7.48,3.5,9.2],PAPER);
    for z in [4.5,6.0,7.5] {k.block([9.75,12.8,7.48,7.52,z,z+0.10],DARK);}
    k.ring([7.5,12.15],&[(1.75,7.,LEATHER),(1.75,7.32,KHAKI),(1.22,7.52,LEATHER),(0.78,7.54,KHAKI),(0.72,7.25,LEATHER)]);
    k.block([8.8,11.4,7.03,7.30,12.05,12.5],LEATHER);
    k.block([10.65,11.45,7.30,7.54,11.9,12.65],BRASS);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnWcnElyPortageWorkshop" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::ElyCharts=>charts(k),Kind::ElyTools=>tools(k),Kind::ElyHarness=>harness(k),Kind::ElyPacks=>packs(k),Kind::ElyCounter=>counter(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
