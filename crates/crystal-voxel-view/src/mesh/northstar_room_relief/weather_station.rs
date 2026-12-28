//! Authentic four Minnesota Falls weather stations. Each full fixture
//! uses only its own native 0x0a solid movement footprint. No raster
//! instrument is placed on the room floor, no interaction is altered.
use super::super::*;
use super::Kind;
const INK:Paint=[0.055,0.12,0.20];
const BLUE:Paint=[0.21,0.37,0.49];
const STEEL:Paint=[0.43,0.58,0.65];
const WHITE:Paint=[0.83,0.91,0.93];
const GLASS:Paint=[0.15,0.43,0.58];
const ICE:Paint=[0.65,0.88,0.95];
const WATER:Paint=[0.10,0.32,0.50];
const RED:Paint=[0.79,0.12,0.13];
const AMBER:Paint=[0.91,0.62,0.24];

pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.09,0.,16.],[0.52,0.64,0.69]);
    for x in [0.,8.] {for z in [0.,8.] {
        k.block([x+0.12,x+7.88,0.09,0.13,z+0.12,z+7.88],[0.82,0.88,0.88]);
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

fn bench(k:&mut Kit<'_>,rear:bool) {
    k.block([0.6,15.4,0.15,1.0,0.75,15.25],INK);
    k.block([0.8,15.2,1.0,6.35,1.,15.0],BLUE);
    for x in [1.1,6.1,11.1] {for y in [1.5,3.9] {
        k.block([x,x+3.8,y,y+1.75,15.0,15.16],STEEL);
        k.block([x+1.1,x+2.7,y+0.85,y+1.03,15.16,15.28],INK);
    }}
    k.block([0.55,15.45,6.35,7.0,0.62,15.38],STEEL);
    k.block([0.7,15.3,7.0,7.25,0.75,15.25],WHITE);
    if rear {
        k.block([0.75,15.25,7.25,16.6,0.85,3.4],BLUE);
        k.block([0.75,15.25,16.6,17.15,0.85,3.4],STEEL);
    }
}

// A little horizontal bar has closed sides and a real width. Used for
// probes, the wind-cup spokes and the map-table accessories.
fn bar(k:&mut Kit<'_>,a:[f32;2],b:[f32;2],y:f32,w:f32,h:f32,c:Paint) {
    let dx=b[0]-a[0];let dz=b[1]-a[1];
    let len=(dx*dx+dz*dz).sqrt();
    if len<0.0001 {return;}
    let p=[-dz*w/(2.*len),dx*w/(2.*len)];
    let q=[[a[0]+p[0],a[1]+p[1]],[b[0]+p[0],b[1]+p[1]],[b[0]-p[0],b[1]-p[1]],[a[0]-p[0],a[1]-p[1]]];
    k.face(q.map(|v|[v[0],y+h,v[1]]),c);
    k.face([q[3],q[2],q[1],q[0]].map(|v|[v[0],y,v[1]]),c);
    for i in 0..4 {let j=(i+1)%4;k.face([[q[i][0],y,q[i][1]],[q[j][0],y,q[j][1]],[q[j][0],y+h,q[j][1]],[q[i][0],y+h,q[i][1]]],c);}
}

fn front_dial(k:&mut Kit<'_>,cx:f32,cy:f32,z:f32) {
    // Group width is four native tiles: horizontally compress the physical
    // circle to compensate for its twice-depth scale.
    let p=|i:usize,r:f32,d:f32| {let t=std::f32::consts::TAU*i as f32/16.;[cx+0.63*r*t.cos(),cy+2.5*r*t.sin(),d]};
    for i in 0..16 {
        k.face([p(i,1.,z),p(i+1,1.,z),p(i+1,0.82,z+0.20),p(i,0.82,z+0.20)],STEEL);
        k.face([p(i,0.82,z+0.20),p(i+1,0.82,z+0.20),p(i+1,0.035,z+0.22),p(i,0.035,z+0.22)],WHITE);
        k.face([p(i,1.,z-0.28),p(i+1,1.,z-0.28),p(i+1,1.,z),p(i,1.,z)],INK);
    }
    for (x,y) in [(cx,cy+1.76),(cx,cy-1.76),(cx-0.44,cy),(cx+0.44,cy)] {
        k.block([x-0.035,x+0.035,y-0.08,y+0.08,z+0.22,z+0.30],INK);
    }
    k.face([[cx-0.06,cy-0.05,z+0.32],[cx+0.48,cy+1.38,z+0.32],[cx+0.53,cy+1.36,z+0.32],[cx+0.04,cy-0.09,z+0.32]],RED);
    k.block([cx-0.085,cx+0.085,cy-0.1,cy+0.1,z+0.28,z+0.37],INK);
}

fn gauge(k:&mut Kit<'_>) {
    bench(k,true);
    // Actual thermometer, scale, and raised wind chill analog face.
    k.block([1.15,5.6,7.6,16.35,3.42,3.8],INK);
    k.block([1.35,5.4,7.8,16.15,3.8,3.9],WHITE);
    k.block([2.1,2.72,8.4,15.6,3.92,4.10],STEEL);
    k.block([2.31,2.52,8.95,14.7,4.10,4.25],RED);
    k.ring([2.42,4.17],&[(0.16,8.55,RED),(0.33,8.75,RED),(0.33,8.99,RED),(0.16,9.2,RED),(0.01,9.32,RED)]);
    for y in [9.4,10.0,10.6,11.2,11.8,12.4,13.0,13.6,14.2,14.8,15.4] {
        k.block([2.9,3.45,y,y+0.12,3.92,4.04],INK);
    }
    k.block([6.05,10.0,7.7,16.35,3.42,3.78],INK);
    k.block([6.20,9.85,7.9,16.15,3.78,3.9],BLUE);
    front_dial(k,8.0,12.35,3.91);
    // The working display anemometer has a spindle, three actual spokes
    // and concave cup rings, rather than a painted weather logo.
    k.ring([12.8,7.0],&[(0.60,7.25,INK),(0.60,7.48,STEEL),(0.24,7.7,BLUE),(0.18,7.76,STEEL)]);
    k.block([12.68,12.92,7.7,14.8,6.82,7.18],STEEL);
    for i in 0..3 {
        let a=std::f32::consts::TAU*i as f32/3.;
        let cup=[12.8+1.15*a.cos(),7.0+2.15*a.sin()];
        bar(k,[12.8,7.0],cup,14.8,0.13,0.20,STEEL);
        k.ring(cup,&[(0.30,14.7,INK),(0.44,15.0,BLUE),(0.48,15.35,STEEL),(0.35,15.43,BLUE),(0.26,15.06,INK)]);
    }
    k.block([1.5,4.3,7.25,7.55,10.0,13.7],STEEL);
    k.block([1.9,3.9,7.55,7.72,10.3,13.3],WHITE);
    for z in [10.7,11.4,12.1,12.8] {k.block([2.15,3.6,7.72,7.76,z,z+0.04],BLUE);}
    k.block([4.8,5.6,7.25,7.82,8.8,13.1],BLUE);
    k.block([4.93,5.47,7.82,8.9,9.25,11.8],STEEL);
    k.block([5.05,5.35,8.90,9.2,9.4,11.65],INK);
    for i in 0..3 {k.block([6.4+i as f32,6.8+i as f32,7.25,7.72,11.0,11.6],if i==1{AMBER}else{BLUE});}
}

fn chart(k:&mut Kit<'_>) {
    bench(k,true);
    // Thickness cutaway: open display tank with blue water, actual raised
    // segmented white ice cap, and a fixed graduated depth probe.
    k.block([1.25,8.1,7.25,7.78,4.3,11.6],INK);
    k.block([1.45,7.90,7.78,10.85,4.55,11.25],WATER);
    k.block([1.3,8.04,7.78,10.78,11.25,11.38],GLASS);
    for x in [1.28,8.0] {k.block([x,x+0.14,7.75,11.42,4.42,11.42],STEEL);}
    for z in [4.42,11.28] {k.block([1.28,8.04,10.93,11.21,z,z+0.14],STEEL);}
    k.block([1.58,4.12,10.82,11.36,4.65,11.18],ICE);
    k.block([4.2,7.86,10.82,11.05,4.65,7.65],ICE);
    k.face([[4.2,11.06,7.65],[4.2,11.06,10.8],[7.86,11.06,10.8],[7.86,11.06,7.65]],WATER);
    k.block([6.85,7.06,7.9,12.55,8.05,8.3],WHITE);
    for y in [8.5,9.1,9.7,10.3,10.9,11.5,12.1] {k.block([6.78,7.14,y,y+0.09,8.31,8.4],INK);}
    // Actual rear trend board is framed and recessed, with physical traces.
    k.block([9.,14.9,7.75,16.35,3.4,3.85],INK);
    k.block([9.2,14.7,8.0,16.05,3.85,3.98],WHITE);
    for x in [10.0,11.3,12.6,13.9] {k.block([x,x+0.032,8.25,15.65,3.99,4.01],STEEL);}
    for y in [9.0,10.8,12.6,14.4] {k.block([9.5,14.4,y,y+0.035,3.99,4.02],STEEL);}
    let pts=[[9.6,9.4],[10.6,10.8],[11.8,10.1],[12.7,14.4],[13.6,12.5],[14.4,15.2]];
    for ab in pts.windows(2) {
        let [a,b]=[ab[0],ab[1]];
        k.face([[a[0],a[1]-0.09,4.03],[b[0],b[1]-0.09,4.03],[b[0],b[1]+0.09,4.03],[a[0],a[1]+0.09,4.03]],WATER);
    }
    k.ring([9.3,7.9],&[(0.4,7.25,INK),(0.4,7.65,STEEL),(0.30,8.0,BLUE),(0.30,10.0,BLUE),(0.36,10.18,WHITE),(0.02,10.24,STEEL)]);
    bar(k,[9.3,8.0],[8.0,8.0],9.4,0.18,0.2,STEEL);
    k.block([10.0,14.1,7.25,7.4,10.1,13.1],WHITE);
    bar(k,[12.8,12.5],[14.3,10.7],7.43,0.10,0.15,AMBER);
}

fn radio(k:&mut Kit<'_>) {
    bench(k,false);
    k.block([2.0,13.7,7.25,8.1,2.8,10.9],INK);
    k.block([2.2,13.5,8.1,11.7,3.0,10.7],BLUE);
    k.block([2.3,13.4,11.7,12.15,3.1,10.6],STEEL);
    k.block([2.9,7.4,9.0,11.0,10.72,10.82],INK);
    k.block([3.12,7.18,9.22,10.78,10.82,10.88],GLASS);
    for x in [3.6,4.4,5.2,6.0] {k.block([x,x+0.24,10.,10.36,10.89,10.96],ICE);}
    for x in [9.4,11.9] {
        k.block([x-0.48,x+0.48,9.1,10.36,10.72,11.12],INK);
        k.block([x-0.35,x+0.35,9.22,10.24,11.12,11.29],STEEL);
        k.block([x-0.035,x+0.035,9.88,10.22,11.29,11.36],WHITE);
    }
    for x in (3..13).step_by(2) {let x=x as f32;k.block([x,x+0.65,8.45,8.69,10.71,10.92],INK);}
    for z in [4.0,4.65,5.3,5.95] {k.block([3.0,8.5,12.15,12.19,z,z+0.13],INK);}
    k.block([9.5,9.8,12.15,12.8,5.6,7.1],BLUE);
    k.block([12.1,12.4,12.15,12.8,5.6,7.1],BLUE);
    k.block([9.5,12.4,12.8,13.03,6.0,6.65],INK);
    k.block([12.92,13.13,12.15,16.8,3.42,3.64],STEEL);
    k.block([12.94,13.11,16.8,17.05,3.4,3.66],AMBER);
    k.block([2.3,5.45,7.25,7.78,11.3,13.8],INK);
    k.block([2.45,5.3,7.78,8.15,11.55,13.55],BLUE);
    for j in 0..5 {let z=11.8+j as f32*0.45;k.block([3.0,4.6,8.15,8.22,z,z+0.13],INK);}
    for (a,b) in [([5.45,12.5],[6.3,13.3]),([6.3,13.3],[7.2,12.8]),([7.2,12.8],[8.2,13.4]),([8.2,13.4],[9.2,11.0])] {bar(k,a,b,7.29,0.13,0.10,INK);}
}

fn survey(k:&mut Kit<'_>) {
    bench(k,false);
    // Actual horizontal map sheet over a shallow drawing board, not a
    // desk-sized billboard. Layered papers, folded corner and lake shape.
    k.block([1.65,14.2,7.25,7.63,2.1,12.6],INK);
    k.block([2.0,13.7,7.63,7.79,2.45,12.18],WHITE);
    k.block([2.45,12.9,7.79,7.87,2.7,11.8],[0.92,0.89,0.73]);
    k.face([[10.8,7.89,2.7],[12.9,7.89,4.3],[12.9,7.89,3.9],[11.15,7.89,2.7]],WHITE);
    let shore=[[4.1,4.7],[4.5,6.4],[5.0,7.5],[4.7,8.5],[5.6,9.45],[6.6,9.2],[7.1,8.2],[8.1,9.0],[9.1,8.0],[8.5,6.6],[7.4,5.9],[7.0,4.4],[5.8,3.75],[5.1,4.3]];
    let pt=|i:usize|{let a=shore[i%shore.len()];[a[0],7.92,a[1]]};
    for i in (0..shore.len()).step_by(2) {k.face([[6.45,7.92,6.65],pt(i),pt(i+1),pt(i+2)],WATER);}
    for i in 0..shore.len() {bar(k,shore[i],shore[(i+1)%shore.len()],7.93,0.045,0.018,GLASS);}
    for (a,b) in [([3.4,4.2],[3.9,5.6]),([9.3,5.0],[10.1,6.0]),([10.0,8.1],[9.5,9.3])] {bar(k,a,b,7.89,0.045,0.025,STEEL);}
    for (a,b) in [([3.4,10.1],[4.5,9.3]),([4.5,9.3],[6.2,10.7]),([6.2,10.7],[9.6,10.2]),([9.6,10.2],[10.6,8.0])] {bar(k,a,b,7.94,0.08,0.03,BLUE);}
    k.ring([11.4,8.65],&[(0.94,7.92,INK),(0.94,8.17,STEEL),(0.74,8.23,STEEL),(0.72,8.04,INK)]);
    bar(k,[12.0,9.15],[13.25,10.78],7.92,0.32,0.14,INK);
    bar(k,[2.0,13.5],[6.2,13.1],7.28,0.16,0.13,AMBER);
    k.block([10.3,13.4,7.25,7.53,13.0,14.6],STEEL);
}

pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnInternationalFallsWeatherStation" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {
        Kind::WeatherGauge=>gauge(k),
        Kind::WeatherIceChart=>chart(k),
        Kind::WeatherRadio=>radio(k),
        Kind::WeatherSurveyMap=>survey(k),
        _=>return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
