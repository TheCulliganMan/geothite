//! Original Boreal regional native painter species, shared by the exact
//! Bemidji private e3 woodland's projected modern front-half roots.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum BorealTree{Tamarack,Aspen,Birch,Cedar,Spruce,WhitePine,Fir,JackPine}
pub fn boreal_tree(pick:usize,broad:u32)->BorealTree {
    use BorealTree::*;
    if broad<2&&pick<5{[Tamarack,Aspen,Birch,Tamarack,Cedar][pick]}
    else{[Spruce,WhitePine,Tamarack,Fir,Cedar,JackPine,Spruce,WhitePine,Cedar][pick%9]}
}
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt()->i32{("MnBemidji".bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32}
// Actual native 24x24 city private e3..e8 05 complete all-WALL crown.
#[rustfmt::skip]
const BEMIDJI:[u32;24]=[
0xffefff,0xffafff,0xfc0e03,0xfc0c8b,0xfc0c8b,0xfc0c03,0xffec83,0xfce403,
0xcce003,0xcc019b,0x8e6003,0xce619b,0x0,0xc00007,0x7,0xf07,
0x2f0f,0xf0f,0x30f,0xf,0x607,0x27ff,0x2fff,0x6fff,
];
pub fn half_at(map:&str,p:[i32;2])->Option<BorealTree>{
    if map!="MnBemidji"||p[0].rem_euclid(2)!=0||p[1].rem_euclid(4)!=0{return None;}
    let(x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..24).contains(&x)&&(0..24).contains(&y)&&BEMIDJI[y as usize]&(1<<x)==0{return None;}
    let(col,row)=(p[0].div_euclid(2),p[1].div_euclid(2)+1);
    let salt=salt();
    Some(boreal_tree((hash(col+salt,row-salt)%9)as usize,hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt)%7))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn actual_bemidji_stock_crown_front_matches_original_boreal_species(){
    let mut counts=[0;8];
    for y in 0..24{for x in 0..24{for side in [0,2]{
        if let Some(kind)=half_at("MnBemidji",[x*4+side,y*4]){
            assert_ne!(BEMIDJI[y as usize]&(1<<x),0);counts[kind as usize]+=1;
        }else{assert_eq!(BEMIDJI[y as usize]&(1<<x),0);}
    }}}
    assert_eq!(counts.iter().sum::<usize>(),488);
    assert!(counts.iter().all(|n|*n>0),"{counts:?}");
    assert!(half_at("MnBemidjiNorthwoods",[0,0]).is_none());
    assert!(half_at("MnBemidji",[1,0]).is_none());
    use BorealTree::*;
    for broad in 0..7{for pick in 0..9{
        assert_eq!(boreal_tree(pick,broad),if broad<2&&pick<5{[Tamarack,Aspen,Birch,Tamarack,Cedar][pick]}else{[Spruce,WhitePine,Tamarack,Fir,Cedar,JackPine,Spruce,WhitePine,Cedar][pick]});
    }}
 }
}
