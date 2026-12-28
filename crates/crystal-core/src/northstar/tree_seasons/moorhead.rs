//! Exact Moorhead native modern-tree chart, plus the existing classic
//! prairie mixed-woodland selector. A physical 2x4 source half uses its
//! front classic movement anchor; the far-side smaller crown is not an
//! extra trunk. No tree or weather choice can invent a new source plot.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum PrairieTree { Oak,Aspen,Maple,Birch,Willow,JackPine,Cedar,WhitePine }
pub fn prairie_tree(pick:usize,broad:u32)->PrairieTree {
    use PrairieTree::*;
    if broad<4 {[Oak,Aspen,Maple,Oak,Aspen,Birch,Oak,Willow,Maple][pick%9]}
    else {[JackPine,Cedar,WhitePine,Oak,Aspen,JackPine,Birch,Maple,WhitePine][pick%9]}
}
// Native 16x12 johto_modern $05 all-WALL receipt from actual source pack.
const PLOTS:[&[u8;16];12]=[
    b".....TTTTTTTTTTT",
    b".............TTT",
    b"...............T",
    b"..............TT",
    b"...............T",
    b"...............T",
    b"................",
    b"...............T",
    b"..............TT",
    b"..............TT",
    b"..........TTT.TT",
    b".....TTTTTTTTTTT",
];
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt()->i32{
    ("MnMoorhead".bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32
}
pub fn half_at(map:&str,x:i32,y:i32)->Option<PrairieTree>{
    if map!="MnMoorhead"||x<0||y<0||x%2!=0||y%4!=0||
        *PLOTS.get((y/4)as usize)?.get((x/4)as usize)?!=b'T'{return None;}
    let(col,row)=(x/2,y/2+1);
    Some(prairie_tree(hash(col+salt(),row-salt())as usize,
        hash(col.div_euclid(5)+salt(),row.div_euclid(6)-salt())%7))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_moorhead_source_preserves_dense_mixed_prairie_and_actual_conifer_row(){
        use PrairieTree::*;
        let(mut total,mut evergreens)=(0,0);
        for y in (0..48).step_by(4){for x in (0..64).step_by(2){
            let Some(t)=half_at("MnMoorhead",x,y)else{continue;};total+=1;
            evergreens+=usize::from(matches!(t,JackPine|WhitePine|Cedar));
            assert!(half_at("MnRochester",x,y).is_none());
            assert!(half_at("MnMoorhead",x+1,y).is_none());
        }}
        assert_eq!((total,evergreens),(80,23));
        let exact=[JackPine,JackPine,JackPine,JackPine,Cedar,Birch];
        for (i,t) in exact.into_iter().enumerate(){
            assert_eq!(half_at("MnMoorhead",40+i as i32*2,40),Some(t));
        }
    }
}
