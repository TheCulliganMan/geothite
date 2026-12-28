//! Six independent fixtures on the Falls tackle shop's original solid
//! 0x0a cells. Match classic tackle art while keeping all paths and stock.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.055,0.15,0.14];
const GREEN:Paint=[0.18,0.36,0.31];
const JADE:Paint=[0.34,0.56,0.45];
const PALE:Paint=[0.86,0.88,0.68];
const CREAM:Paint=[0.68,0.63,0.42];
const METAL:Paint=[0.31,0.38,0.38];
const WATER:Paint=[0.10,0.34,0.52];
const CYAN:Paint=[0.49,0.77,0.81];
const OCHRE:Paint=[0.69,0.36,0.11];
const GOLD:Paint=[0.92,0.61,0.19];
const RED:Paint=[0.65,0.12,0.15];

pub(super) fn floor(k:&mut Kit<'_>){
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.09,0.,16.],[0.56,0.65,0.55]);
    k.block([0.15,15.85,0.09,0.13,0.15,15.85],PALE);
    k.block([4.3,11.7,0.13,0.15,4.3,11.7],[0.67,0.72,0.58]);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

fn cabinet(k:&mut Kit<'_>,h:f32) {
    k.block([0.63,15.37,0.15,0.95,0.85,15.25],DARK);
    k.block([0.8,15.2,0.95,h-0.6,1.0,15.0],GREEN);
    for x in [1.2,8.3] {
        k.block([x,x+6.45,1.4,h-1.1,15.0,15.14],JADE);
        k.block([x+2.2,x+4.4,2.05,2.24,15.14,15.27],DARK);
    }
    k.block([0.6,15.4,h-0.6,h,0.75,15.3],JADE);
}
fn bar(k:&mut Kit<'_>,a:[f32;2],b:[f32;2],y:f32,w:f32,h:f32,c:Paint) {
    let dx=b[0]-a[0]; let dz=b[1]-a[1];let l=(dx*dx+dz*dz).sqrt();
    if l<0.0001{return;}
    let n=[-dz*w/(2.*l),dx*w/(2.*l)];
    let q=[[a[0]+n[0],a[1]+n[1]],[b[0]+n[0],b[1]+n[1]],[b[0]-n[0],b[1]-n[1]],[a[0]-n[0],a[1]-n[1]]];
    k.face(q.map(|p|[p[0],y+h,p[1]]),c);
    k.face([q[3],q[2],q[1],q[0]].map(|p|[p[0],y,p[1]]),c);
    for i in 0..4 {let j=(i+1)%4;k.face([[q[i][0],y,q[i][1]],[q[j][0],y,q[j][1]],[q[j][0],y+h,q[j][1]],[q[i][0],y+h,q[i][1]]],c);}
}
fn tank(k:&mut Kit<'_>){
    cabinet(k,5.6);
    // Real four-corner aquarium shell, pale top rim and colored interior.
    // Keep its front transparent by modeling only the frame and reflections,
    // not a solid blue billboard obscuring its native fish-shaped displays.
    k.block([1.1,14.9,5.6,6.05,1.65,14.3],DARK);
    k.block([1.35,14.65,6.05,6.6,1.86,14.1],CREAM);
    k.block([1.45,14.55,6.60,6.72,1.95,14.0],WATER);
    for z in [3.4,5.8,8.2,10.6,12.8] {
        k.block([2.0,5.4,6.72,6.75,z,z+0.1],CYAN);
    }
    k.block([1.35,14.65,6.6,13.8,1.85,2.05],WATER);
    k.block([1.16,1.32,6.72,12.8,2.05,14.09],WATER);
    k.block([14.67,14.82,6.72,12.8,2.05,14.09],WATER);
    for x in [1.1,14.7] {for z in [1.65,14.1] {
        k.block([x,x+0.20,6.05,14.1,z,z+0.20],DARK);
    }}
    for z in [1.65,14.1] {k.block([1.1,14.9,13.8,14.1,z,z+0.21],JADE);}
    for x in [1.1,14.7] {k.block([x,x+0.2,13.8,14.1,1.65,14.31],JADE);}
    // A narrow water glint leaves the display specimens legible from
    // above, instead of a solid opaque cyan lid.
    k.block([1.35,14.65,13.6,13.72,1.90,2.18],CYAN);
    for z in [4.4,10.8]{k.block([2.1,4.5,13.48,13.57,z,z+0.12],CYAN);}
    for x in [2.6,11.9] {
        for z in [4.2,9.3] {k.block([x,x+0.15,6.7,8.6,z,z+0.15],GREEN);}
    }
    for (x,y,z) in [(5.4,9.5,5.9),(10.7,8.9,10.1)] {
        let rings=[(-1.45,0.08),(-0.95,0.52),(0.05,0.68),(1.0,0.40),(1.34,0.06)];
        let p=|q:(f32,f32),i:usize|{let a=std::f32::consts::TAU*i as f32/8.;
            [x+q.0,y+q.1*a.cos(),z+q.1*0.62*a.sin()]};
        for ab in rings.windows(2){for i in 0..8{
            k.face([p(ab[0],i),p(ab[1],i),p(ab[1],i+1),p(ab[0],i+1)],if i<2||i>6{CYAN}else{WATER});
        }}
        k.face([[x-1.28,y,z+0.06],[x-2.1,y-0.65,z+0.12],[x-2.0,y,z+0.12],[x-1.28,y+0.05,z+0.06]],CYAN);
        k.face([[x-1.28,y+0.05,z+0.06],[x-2.0,y,z+0.12],[x-2.1,y+0.65,z+0.12],[x-1.28,y+0.1,z+0.06]],WATER);
        k.block([x+0.82,x+1.0,y+0.13,y+0.27,z+0.25,z+0.39],PALE);
    }
    k.face([[2.1,7.1,14.15],[3.05,7.1,14.15],[7.0,12.7,14.15],[6.1,12.7,14.15]],CYAN);
}
fn rack(k:&mut Kit<'_>){
    cabinet(k,5.6);
    k.block([1.3,14.7,5.6,17.1,2.1,2.65],GREEN);
    k.block([1.1,14.9,17.1,17.5,1.8,2.83],JADE);
    k.block([1.3,14.7,5.6,6.25,7.0,12.2],DARK);
    // Four distinct rods with actual narrow shafts, line guides and reels.
    for (i,x) in [3.,6.3,9.7,13.].into_iter().enumerate(){
        let top=22.1-i as f32*0.82;
        k.block([x-0.16,x+0.16,6.25,9.2,9.1,9.45],OCHRE);
        k.block([x-0.11,x+0.11,9.2,top,9.17,9.39],if i%2==0{METAL}else{OCHRE});
        k.block([x-0.15,x+0.15,top-0.5,top,9.14,9.42],GOLD);
        for y in [11.0,14.0,17.0,20.0] {if y<top{k.ring([x,9.48],&[(0.43,y,JADE),(0.43,y+0.13,JADE),(0.28,y+0.17,DARK)]);}}
        k.ring([x,9.58],&[(0.66,7.55,METAL),(0.66,8.1,DARK),(0.52,8.25,JADE),(0.33,8.26,METAL),(0.015,8.27,DARK)]);
        k.block([x+0.51,x+0.83,8.0,8.23,9.55,10.1],METAL);
    }
}
fn nets(k:&mut Kit<'_>){
    cabinet(k,6.1);
    k.block([1.25,14.75,6.1,15.1,1.5,2.0],GREEN);
    k.block([1.05,14.95,15.1,15.5,1.3,2.2],JADE);
    // Landing-net rim in the vertical plane and physical stitched grid.
    let q=|i:usize,r:f32,z:f32|{let a=std::f32::consts::TAU*i as f32/16.;[5.0+2.6*r*a.cos(),10.9+3.05*r*a.sin(),z]};
    for i in 0..16{
        k.face([q(i,1.,3.2),q(i+1,1.,3.2),q(i+1,0.88,3.25),q(i,0.88,3.25)],CREAM);
    }
    for x in [3.4,4.4,5.6,6.6] {
        k.block([x,x+0.06,9.2,12.64,3.35,3.42],JADE);
    }
    for y in [9.4,10.5,11.6,12.5] {
        k.block([3.3,6.7,y,y+0.06,3.37,3.44],JADE);
    }
    k.block([4.77,5.19,6.1,8.55,3.0,3.45],OCHRE);
    for x in [10.0,13.0] {
        k.ring([x,7.0],&[(1.03,6.1,DARK),(1.05,6.4,JADE),(1.05,9.0,JADE),(1.10,9.2,CREAM),(1.10,9.36,DARK),(0.02,9.39,JADE)]);
        for z in [6.35,7.0]{k.block([x-0.8,x+0.8,7.0,7.22,z,z+0.22],PALE);}
    }
    for x in [9.0,12.0]{
        k.block([x,x+2.1,6.1,6.48,10.2,12.9],PALE);
        k.block([x+0.22,x+1.88,6.48,6.54,11.1,11.6],RED);
    }
}
fn oars(k:&mut Kit<'_>){
    cabinet(k,5.8);
    // Two paddles lie on the actual top rather than floating in a poster.
    for (a,b) in [([3.2,3.3],[12.2,11.3]),([5.2,2.1],[14.0,9.6])] {
        let d:[f32;2]=[b[0]-a[0],b[1]-a[1]];let l=(d[0]*d[0]+d[1]*d[1]).sqrt();let n=[-d[1]/l,d[0]/l];
        let head=[a[0]+d[0]*0.34,a[1]+d[1]*0.34];
        bar(k,head,b,5.87,0.32,0.25,OCHRE);
        let sections=[(0.0,0.28),(0.13,0.84),(0.68,0.94),(1.0,0.23)];
        let point=|t:f32,v:f32,y:f32|[a[0]+(head[0]-a[0])*t+n[0]*v,y,a[1]+(head[1]-a[1])*t+n[1]*v];
        for w in sections.windows(2) {
            let (s,sw)=w[0];let (t,tw)=w[1];
            k.face([point(s,sw,6.19),point(t,tw,6.19),point(t,-tw,6.19),point(s,-sw,6.19)],GOLD);
            for sign in [-1.,1.] {k.face([point(s,sw*sign,5.87),point(t,tw*sign,5.87),point(t,tw*sign,6.19),point(s,sw*sign,6.19)],OCHRE);}
        }
        bar(k,[a[0]+n[0]*0.24,a[1]+n[1]*0.24],[head[0]+n[0]*0.15,head[1]+n[1]*0.15],6.19,0.12,0.03,OCHRE);
        bar(k,[b[0]-d[0]*0.12,b[1]-d[1]*0.12],b,5.86,0.55,0.34,METAL);
    }
}
fn lures(k:&mut Kit<'_>){
    cabinet(k,5.8);
    // Three-by-three open tackle tray: actual spoons, bait bobbers and
    // curled hook heads, no duplicate standing rod rack.
    k.block([1.15,14.85,5.8,6.1,1.3,14.7],DARK);
    for x in [1.15,5.66,10.17,14.67]{k.block([x,x+0.15,6.1,6.65,1.3,14.7],OCHRE);}
    for z in [1.3,5.7,10.1,14.5]{k.block([1.15,14.85,6.1,6.65,z,z+0.15],OCHRE);}
    for (i,x) in [3.4,8.0,12.5].into_iter().enumerate(){
        let c=[GOLD,RED,CYAN][i];
        k.ring([x,3.5],&[(0.65,6.12,METAL),(0.95,6.34,c),(0.62,6.50,PALE),(0.02,6.51,c)]);
        k.ring([x,8.0],&[(0.38,6.12,DARK),(0.64,6.55,c),(0.36,6.92,PALE),(0.03,6.94,PALE)]);
        k.ring([x,12.2],&[(0.61,6.12,METAL),(0.65,6.22,METAL),(0.48,6.29,DARK)]);
        bar(k,[x+0.54,12.2],[x+0.95,13.3],6.15,0.14,0.10,METAL);
    }
}
fn counter(k:&mut Kit<'_>){
    cabinet(k,6.4);
    // Two spinning reels on the counter, with spool, axle, handle and
    // mounting foot. Packets and bait jars stay on the same display.
    for x in [4.6,10.9] {
        k.block([x-1.5,x+1.5,6.4,6.75,3.4,7.8],DARK);
        k.ring([x,5.6],&[(0.82,6.75,METAL),(1.12,7.05,METAL),(1.20,7.6,JADE),(0.98,7.72,DARK),(0.95,8.3,CREAM),(1.15,8.4,METAL),(0.72,8.55,METAL),(0.43,8.57,DARK),(0.03,8.58,CREAM)]);
        k.block([x+1.0,x+2.2,7.6,7.85,5.4,5.85],METAL);
        k.block([x+1.92,x+2.18,7.8,8.35,5.53,6.3],METAL);
        k.block([x+1.65,x+2.42,8.35,8.67,6.0,6.9],DARK);
        k.block([x-0.92,x-0.66,7.1,8.24,6.5,7.33],JADE);
    }
    k.block([2.2,6.65,6.4,6.65,10.0,13.8],CREAM);
    for z in [10.9,12.3] {k.block([2.65,6.2,6.65,6.70,z,z+0.17],GREEN);}
    k.ring([11.5,11.5],&[(1.0,6.4,DARK),(1.0,6.65,JADE),(0.93,8.12,JADE),(1.07,8.18,CREAM),(1.07,8.36,DARK),(0.02,8.37,CREAM)]);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnInternationalFallsTackleShop"{return false;}
    let start=k.mesh.solid.positions.len();
    match kind {
        Kind::TackleTank=>tank(k),
        Kind::TackleRodRack=>rack(k),
        Kind::TackleNets=>nets(k),
        Kind::TackleOars=>oars(k),
        Kind::TackleLures=>lures(k),
        Kind::TackleCounter=>counter(k),
        _=>return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
