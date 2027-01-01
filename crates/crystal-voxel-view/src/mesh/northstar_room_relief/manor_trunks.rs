//! The attic's dusty original travel trunks sit on their actual cargo cabinets.
//! Other display drawers and the story toy steamer remain independent.
use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Kind { Pair, Web }
pub(super) fn source(p:&Plan,x:usize,z:usize)->Option<Kind>{
    if p.map!="MnDuluthManorAttic"||p.width!=26||p.height!=20||!(z..z+2).all(|zz|(x..x+2).all(|xx|p.cell(xx,zz)==Some((0x0a,b'o')))){return None;}
    match (x,z) {
        (22,2)|(4,6)|(18,6)|(22,10)|(4,12)=>Some(Kind::Pair),
        (22,4)|(2,10)|(22,16)=>Some(Kind::Web),
        _=>None,
    }
}
const DARK:Paint=[0.12,0.09,0.12];const WALNUT:Paint=[0.29,0.20,0.19];
const TRIM:Paint=[0.56,0.41,0.27];const BRASS:Paint=[0.83,0.61,0.28];
const LEATHER:Paint=[0.67,0.42,0.20];const GOLD:Paint=[0.78,0.57,0.33];
const DUST:Paint=[0.61,0.62,0.69];
fn trunk(k:&mut Kit<'_>,x:f32,z:f32,c:Paint){
    k.block([x,x+6.0,8.25,11.05,z,z+5.75],c);
    // Rounded lid's crown and sloping sides are a continuous solid.
    let a=[[x,11.05,z],[x+6.,11.05,z],[x+6.,11.05,z+5.75],[x,11.05,z+5.75]];
    let b=[[x+0.36,12.15,z+0.45],[x+5.64,12.15,z+0.45],[x+5.64,12.15,z+5.30],[x+0.36,12.15,z+5.30]];
    for i in 0..4 {let j=(i+1)%4;k.face([a[i],b[i],b[j],a[j]],c);}
    k.face([b[0],b[3],b[2],b[1]],c);
    for r in [x+0.52,x+4.88] {
        k.block([r,r+0.6,8.3,11.02,z+5.76,z+5.92],TRIM);
        k.block([r,r+0.6,12.16,12.21,z+0.46,z+5.29],TRIM);
        k.block([r,r+0.6,11.1,11.4,z+5.52,z+5.78],BRASS);
    }
    k.block([x+2.6,x+3.4,10.67,11.63,z+5.71,z+5.94],BRASS);
    k.block([x+2.87,x+3.13,10.90,11.24,z+5.95,z+6.02],DARK);
    k.block([x+2.,x+4.,9.45,9.72,z+5.78,z+6.1],DARK);
    for x in [x+0.05,x+5.54] {k.block([x,x+0.4,8.32,8.82,z+5.65,z+5.94],BRASS);}
}
fn web(k:&mut Kit<'_>){
    // Fine narrow ribbons are strands of a cobweb across the empty left
    // side of the dusty original cargo stand, not a new obstruction.
    let center=[1.2,12.0,4.1];let ends=[[1.2,8.4,13.3],[3.1,8.4,12.8],[5.6,8.4,11.0],[7.2,8.4,7.0],[7.2,9.1,3.8]];
    let strand=|k:&mut Kit<'_>,a:[f32;3],b:[f32;3]|{let d=0.045;k.face([[a[0]-d,a[1],a[2]],[b[0]-d,b[1],b[2]],[b[0]+d,b[1],b[2]],[a[0]+d,a[1],a[2]]],DUST);};
    for end in ends {strand(k,center,end);}
    for t in [0.24,0.44,0.67,0.89] {for pair in ends.windows(2){let p=|v:[f32;3]|std::array::from_fn(|i|center[i]+(v[i]-center[i])*t);strand(k,p(pair[0]),p(pair[1]));}}
    k.block([1.0,1.4,8.26,12.0,3.95,4.25],WALNUT);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind){
    for x in [1.15,13.65] {for z in [1.30,13.2]{k.block([x,x+1.0,0.,1.60,z,z+1.0],DARK);}}
    k.block([0.8,15.2,1.6,2.25,0.8,15.1],TRIM);
    k.block([1.05,14.95,2.25,7.65,1.0,14.75],WALNUT);
    k.block([0.65,15.35,7.65,8.25,0.65,15.20],TRIM);
    for x in [1.5,8.15] {
        k.block([x,x+6.35,2.65,7.2,14.76,14.92],DARK);
        k.block([x+0.32,x+6.03,3.,6.85,14.93,15.02],WALNUT);
        k.block([x+2.47,x+3.88,4.8,5.18,15.03,15.23],BRASS);
    }
    match kind {Kind::Pair=>{trunk(k,1.2,4.7,LEATHER);trunk(k,8.2,2.2,GOLD);},Kind::Web=>{trunk(k,8.2,4.0,LEATHER);web(k);}}
}
#[cfg(test)]mod tests{use super::*;#[test]fn exact_attic_cargo_trunks_are_distinct_from_toys_and_drawers(){let p=plans().iter().find(|p|p.map=="MnDuluthManorAttic").unwrap();let all:Vec<_>=(0..20).step_by(2).flat_map(|z|(0..26).step_by(2).filter_map(move |x|source(p,x,z).map(|kind|(x,z,kind)))).collect();assert_eq!(all.len(),8);assert_eq!(all.iter().filter(|v|v.2==Kind::Web).count(),3);assert_eq!(source(p,12,8),None);assert_eq!(source(p,18,6),Some(Kind::Pair));assert_eq!(source(p,20,12),None);}}
