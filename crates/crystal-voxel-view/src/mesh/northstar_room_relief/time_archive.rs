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
pub(super) fn records(k:&mut Kit<'_>){
    // Actual front red/ivory low counter with books, reader, and small plant.
    service_counter(k,true);
}
#[cfg(test)]mod tests{use super::*;#[test]fn native_time_archive_has_one_exact_nonwalkable_machine_slot(){let p=plans().iter().find(|p|p.map=="TimeCapsule").unwrap();assert!(source(p,12,2));assert!(!source(p,12,10));let q=plans().iter().find(|p|p.map=="TradeCenter").unwrap();assert!(!source(q,12,2));assert!((10..12).all(|z|(12..18).all(|x|p.cell(x,z)==Some((3,b'j')))));}}
