//! Mille Lacs learning observatory: actual bathymetric model, acoustic
//! station, field chart and survey console, on four source-held footprints.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.085,0.13,0.19];const STEEL:Paint=[0.33,0.43,0.50];
const SILVER:Paint=[0.69,0.78,0.79];const CREAM:Paint=[0.86,0.84,0.70];
const TOP:Paint=[0.36,0.57,0.64];const SHOAL:Paint=[0.39,0.70,0.76];
const NEAR:Paint=[0.17,0.52,0.65];const MID:Paint=[0.11,0.33,0.48];
const DEEP:Paint=[0.045,0.13,0.26];const AMBER:Paint=[0.81,0.49,0.22];
const LIME:Paint=[0.42,0.82,0.54];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for x in 0..2 {for z in 0..2 {
        let (x,z)=(x as f32*8.,z as f32*8.);
        k.block([x+0.09,x+7.91,0.08,0.12,z+0.09,z+7.91],[0.48,0.50,0.49]);
        k.block([x+0.15,x+0.27,0.12,0.135,z+0.15,z+7.75],SILVER);
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn model(k:&mut Kit<'_>) {
    // A physically shallow rim and successively deeper lake-bed sections,
    // matching the irregular basin authored in the classic projection.
    for x in [0.7,14.0] {for z in [1.0,13.6] {k.block([x,x+1.3,0.13,3.5,z,z+1.2],DARK);}}
    k.block([0.4,15.6,3.3,4.4,0.4,15.6],STEEL);
    k.block([0.2,15.8,4.4,4.75,0.2,15.8],SILVER);
    // Four structural side rails surround the recessed basin, without
    // covering the center with a single flat texture.
    for x in [0.35,14.7] {
        k.block([x,x+0.95,4.75,6.4,0.35,15.65],TOP);
        k.block([x,x+0.95,6.4,6.63,0.35,15.65],SILVER);
    }
    for z in [0.35,14.7] {
        k.block([1.3,14.7,4.75,6.4,z,z+0.95],TOP);
        k.block([1.3,14.7,6.4,6.63,z,z+0.95],SILVER);
    }
    let edge:[[f32;2];12]=[[1.8,2.0],[4.4,1.8],[6.7,2.1],[9.5,1.8],[13.6,2.35],[14.1,6.0],[13.6,10.1],[11.7,13.9],[7.,14.1],[4.1,13.0],[1.9,11.8],[1.8,6.0]];
    let outer:[[f32;2];12]=[[1.3,1.3],[4.4,1.3],[6.7,1.3],[9.5,1.3],[14.7,1.3],[14.7,6.0],[14.7,10.1],[14.7,14.7],[7.,14.7],[4.1,14.7],[1.3,14.7],[1.3,6.0]];
    for i in 0..edge.len() {
        let j=(i+1)%edge.len();
        let p=|a:[f32;2]|[a[0],6.38,a[1]];
        // Connect every irregular shore segment to the surrounding plinth.
        k.face([p(edge[i]),p(edge[j]),p(outer[j]),p(outer[j])],TOP);
        k.face([p(edge[i]),p(outer[j]),p(outer[i]),p(outer[i])],TOP);
    }
    let centre=[8.0,8.0];
    // In a cutaway, recess the very deepest section, leaving a visible
    // horizontal shelf and vertical depth risers. No collision changes.
    let layers=[(1.0,6.38,TOP),(0.83,6.38,SHOAL),(0.83,5.78,SHOAL),
        (0.66,5.78,NEAR),(0.66,5.19,NEAR),(0.47,5.19,MID),(0.47,4.82,MID),
        (0.32,4.82,DEEP)];
    let point=|i:usize,scale:f32,y:f32| {
        let p=edge[i%edge.len()];[centre[0]+(p[0]-centre[0])*scale,y,centre[1]+(p[1]-centre[1])*scale]
    };
    for pair in layers.windows(2) {
        let (a,y,col)=pair[0];let (b,h,_)=pair[1];
        for i in 0..edge.len() {
            k.face([point(i,b,h),point(i+1,b,h),point(i+1,a,y),point(i,a,y)],col);
        }
    }
    for i in 0..edge.len() {
        k.face([[8.0,4.82,8.0],point(i+1,0.32,4.82),point(i,0.32,4.82),[8.0,4.82,8.0]],DEEP);
    }
    // Two existing exhibit points become tiny physical island samples.
    for (x,z,y,r) in [(6.0,5.2,5.20,0.42),(10.8,8.9,5.22,0.36)] {
        k.ring([x,z],&[(r,y,SHOAL),(r*0.84,y+0.37,CREAM),(r*0.42,y+0.58,[0.31,0.55,0.38]),(0.01,y+0.59,[0.31,0.55,0.38])]);
    }
    // Actual depth legend is inlaid on the source front, not a floating HUD.
    for (i,col) in [SHOAL,NEAR,MID,DEEP].into_iter().enumerate() {
        let x=2.1+i as f32*3.0;k.block([x,x+2.45,4.93,5.43,15.65,15.72],col);
    }
}
fn sonar(k:&mut Kit<'_>) {
    for x in [1.4,13.2] {for z in [2.0,13.0] {k.block([x,x+1.3,0.13,6.1,z,z+1.25],STEEL);}}
    k.block([0.7,15.3,5.9,6.65,1.2,14.65],SILVER);
    k.block([2.1,12.7,6.65,7.55,2.6,8.6],DARK);
    k.block([2.9,11.9,7.55,14.0,2.75,5.7],STEEL);
    k.block([3.35,11.45,8.0,13.55,5.7,5.85],DARK);
    // Green pulse trace and time divisions are genuine recessed screen parts.
    for i in 0..4 {
        let x=4.0+i as f32*1.7;k.block([x,x+0.07,8.4,13.1,5.85,5.91],[0.12,0.23,0.27]);
    }
    for (x,y) in [(4.,10.0),(5.,10.),(6.,11.6),(7.,9.6),(8.,10.),(9.,10.6),(10.,10.)] {
        k.block([x,x+0.85,y,y+0.14,5.91,5.96],LIME);
    }
    for x in [3.,5.,7.,9.,11.] {k.block([x,x+0.66,7.55,7.74,10.0,10.85],DARK);}
    k.ring([13.2,10.8],&[(0.8,6.65,STEEL),(0.92,6.85,DARK),(0.92,8.1,STEEL),(0.56,8.25,SILVER),(0.02,8.27,DARK)]);
}
fn charts(k:&mut Kit<'_>) {
    for x in [1.0,13.9] {for z in [2.,13.] {k.block([x,x+1.15,0.13,5.7,z,z+1.1],DARK);}}
    k.block([0.8,15.2,5.6,6.15,1.2,14.8],STEEL);
    let panel=[[1.05,11.8,2.0],[14.95,11.8,2.0],[14.95,6.6,14.2],[1.05,6.6,14.2]];
    k.face([panel[3],panel[2],panel[1],panel[0]],SILVER);
    for x in [1.65,8.25] {
        let height=|z:f32|11.8-(z-2.0)*5.2/12.2+0.04;
        k.face([[x,height(13.0),13.0],[x+6.05,height(13.0),13.0],[x+6.05,height(2.8),2.8],[x,height(2.8),2.8]],CREAM);
        for (i,w) in [(0,4.7),(1,3.5),(2,2.4),(3,1.7)] {
            let z=4.0+i as f32*2.1;let y=height(z)+0.025;
            k.face([[x+0.6,height(z+0.14)+0.025,z+0.14],[x+0.6+w,height(z+0.14)+0.025,z+0.14],[x+0.6+w,y,z],[x+0.6,y,z]],NEAR);
        }
    }
}
fn console(k:&mut Kit<'_>) {
    k.block([0.95,15.05,0.13,7.65,1.5,14.75],STEEL);
    k.block([0.65,15.35,7.65,8.3,1.15,15.1],AMBER);
    for x in [2.,8.25] {
        k.block([x,x+5.65,1.3,6.4,14.75,15.01],DARK);
        k.block([x+0.35,x+5.3,1.58,6.12,15.01,15.25],STEEL);
    }
    k.block([4.2,11.8,8.3,9.15,3.5,10.2],DARK);
    k.block([4.8,11.2,9.15,13.2,3.7,6.05],STEEL);
    k.block([5.15,10.85,9.56,12.78,6.05,6.2],DARK);
    k.block([5.62,10.38,10.02,12.31,6.2,6.24],MID);
    for i in 0..3 {
        let x=6.2+i as f32*1.35;k.block([x,x+0.75,10.4,10.62,6.24,6.28],LIME);
    }
    for x in [5.3,6.6,7.9,9.2,10.5] {k.block([x,x+0.72,9.15,9.32,8.0,8.75],SILVER);}
    k.block([1.75,3.3,8.3,8.62,11.0,13.9],CREAM);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnWcnMilleLacsObservatory" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::MilleModel=>model(k),Kind::MilleSonar=>sonar(k),Kind::MilleCharts=>charts(k),Kind::MilleConsole=>console(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
