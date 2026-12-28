use super::*;
const WOOD:Paint=[0.58,0.40,0.21];const DARK:Paint=[0.09,0.15,0.08];
const SOIL:Paint=[0.20,0.14,0.075];const GREEN:Paint=[0.18,0.40,0.12];
const LEAF:Paint=[0.26,0.55,0.16];const YOUNG:Paint=[0.47,0.67,0.23];
const CERAMIC:Paint=[0.38,0.55,0.20];const CREAM:Paint=[0.83,0.72,0.38];
const RED:Paint=[0.83,0.31,0.27];const PINK:Paint=[0.77,0.46,0.64];
const PALE:Paint=[0.94,0.82,0.73];
fn kind(p:&Plan,x:usize,z:usize)->Option<u8>{
    if p.map!="MnMankatoSeedHouse" || p.bank!="mn_home_house_minneapolisgardenflat" || (p.width,p.height)!=(8,8){return None;}
    let (id,role,k)=match (x,z){
        (2,1)=>(0x32,b'P',0),(3,1)=>(0x32,b'P',1),(6,1)=>(0x41,b'P',0),(7,1)=>(0x41,b'P',2),
        (0,2)=>(0x30,b'P',0),(6,2)=>(0x2f,b'P',1),(7,2)=>(0x2f,b'P',0),
        (0,3)=>(0x30,b'P',2),(7,3)=>(0x2f,b'P',0),
        (0,4)=>(0x30,b'P',0),(6,4)=>(0x2c,b'P',1),(7,4)=>(0x2c,b'P',0),
        (0,5)=>(0x30,b'P',2),(6,5)=>(0x2c,b'P',1),(7,5)=>(0x2c,b'P',0),
        (0,6)=>(0x06,b'P',2),(7,6)=>(0x44,b'P',0),
        (0,7)=>(0x06,b'D',3),(7,7)=>(0x44,b'D',4),
        _=>return None,
    };
    (p.cell(x,z)==Some((id,role))).then_some(k)
}
fn vessel(k:&mut Kit<'_>){
    k.ring([8.,8.],&[(3.0,0.08,DARK),(3.9,0.42,CERAMIC),(4.1,1.35,CERAMIC),(5.0,4.9,CERAMIC),(5.2,5.15,YOUNG),(5.2,5.55,GREEN),(4.7,5.80,YOUNG),(4.3,5.76,SOIL),(0.,5.76,SOIL)]);
    k.ring([8.,8.],&[(3.92,1.25,GREEN),(4.20,1.48,YOUNG),(4.26,1.72,CERAMIC)]);
}
fn foliage(k:&mut Kit<'_>,cx:f32,cz:f32,h:f32,scale:f32,a:f32) {
    let (u,v)=a.sin_cos();
    let base=[cx,5.75,cz];
    let mid=[cx+1.5*u*scale,h-0.85,cz+1.5*v*scale];
    let tip=[cx+3.05*u*scale,h,cz+3.05*v*scale];
    let l=[mid[0]-0.82*v*scale,mid[1]-0.2,mid[2]+0.82*u*scale];
    let r=[mid[0]+0.82*v*scale,mid[1]-0.2,mid[2]-0.82*u*scale];
    k.face([base,l,tip,mid],LEAF);k.face([base,mid,tip,r],YOUNG);
    k.face([mid,tip,l,base],GREEN);k.face([r,tip,mid,base],LEAF);
}
fn blooms(k:&mut Kit<'_>,pink:bool){
    vessel(k);
    for (i,a) in [0.2_f32,1.6,2.8,4.0,5.2].into_iter().enumerate(){
        foliage(k,8.,8.,8.8+(i%2)as f32*0.8,1.28,a);
    }
    // Three source flower heads, dark rooted leaves and individual petals.
    for (cx,cz,h,r) in [(5.8,7.4,10.7,1.6),(9.9,7.2,10.9,1.65),(8.0,10.45,9.9,1.44)]{
        k.block([cx-0.12,cx+0.12,5.7,h-0.1,cz-0.12,cz+0.12],GREEN);
        let petal=if pink{PINK}else{RED};
        for i in 0..6{
            let a=std::f32::consts::TAU*i as f32/6.;
            let (c,s)=(a.cos(),a.sin());
            k.ring([cx+c*r*0.62,cz+s*r*0.62],&[(0.53,h-0.12,petal),(0.69,h+0.13,petal),(0.53,h+0.39,PALE),(0.,h+0.45,petal)]);
        }
        k.ring([cx,cz],&[(0.44,h+0.18,GOLD_COLOR),(0.53,h+0.39,CREAM),(0.,h+0.47,CREAM)]);
    }
}
const GOLD_COLOR:Paint=[0.73,0.49,0.18];
fn seedlings(k:&mut Kit<'_>){
    vessel(k);
    for (i,a) in [0.12_f32,1.12,2.0,3.15,4.1,5.2].into_iter().enumerate(){
        foliage(k,8.,8.,10.0+(i%3)as f32*1.15,1.35,a);
    }
    k.block([7.85,8.15,5.75,13.1,7.85,8.15],GREEN);
    for a in [0.3,2.4,4.5]{foliage(k,8.,8.,12.5,0.74,a);}
}
fn plaque(k:&mut Kit<'_>){
    // Actual framed cream flower plaque on the lower left blocked slot.
    k.block([1.0,15.,0.0,1.1,1.1,14.9],DARK);
    k.block([1.45,14.55,1.1,7.2,2.0,14.0],WOOD);
    k.block([1.0,15.0,7.2,7.75,1.6,14.4],CREAM);
    k.block([2.0,14.0,2.0,6.8,14.0,14.35],DARK);
    for (a,b) in [(6.1,9.9),(7.3,8.7)]{k.block([a,b,4.2,4.75,14.36,14.65],PALE);}
    k.block([7.45,8.55,3.0,6.0,14.36,14.65],PALE);
    k.block([7.5,8.5,4.35,4.95,14.65,14.79],GOLD_COLOR);
}
fn case(k:&mut Kit<'_>){
    // Lower right native orange seed drawer display.
    k.block([0.85,15.15,0.0,1.2,1.05,14.95],DARK);
    k.block([1.2,14.8,1.2,8.6,1.4,14.5],WOOD);
    k.block([0.85,15.15,8.6,9.05,1.0,14.9],GOLD_COLOR);
    for y in [2.0,5.2]{
        k.block([1.65,14.35,y,y+2.85,14.5,14.65],DARK);
        k.block([2.05,13.95,y+0.2,y+2.64,14.65,14.80],GOLD_COLOR);
        k.block([5.4,10.6,y+1.65,y+2.0,14.81,14.99],CREAM);
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,p:&Plan)->bool{
    let Some(kind)=kind(p,k.plot.x,k.plot.z)else{return false;};
    k.block([0.,16.,0.,0.10,0.,16.],WOOD);
    // Exact source pot location; floor artwork outside its WALL footprint
    // and the native seed mat remain untouched.
    match kind{0=>blooms(k,false),1=>blooms(k,true),2=>seedlings(k),3=>plaque(k),_=>case(k)}
    true
}
#[cfg(test)]mod tests{use super::*;#[test]fn actual_seed_house_replaces_retired_larger_plan(){
    let p=plans().iter().find(|p|p.map=="MnMankatoSeedHouse").unwrap();
    assert_eq!((p.width,p.height),(8,8));
    assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|kind(p,x,z).is_some()).count(),19);
    assert!(kind(p,4,4).is_none()&&kind(p,2,7).is_none()&&kind(p,3,7).is_none());
}}
