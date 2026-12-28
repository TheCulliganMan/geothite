//! Exact native North Shore crown taxonomy shared by classic and 3D.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum ShoreTree { Aspen, JackPine, Cedar, WhitePine, Fir, Spruce, Tamarack }

pub fn shore_tree(pick:usize,broad:u32)->ShoreTree {
    if broad==0 && pick<4 {return ShoreTree::Aspen;}
    use ShoreTree::*;
    [JackPine,Cedar,JackPine,WhitePine,Cedar,Fir,Spruce,JackPine,Tamarack][pick%9]
}

fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt()->i32 {
    ("MnDuluth".bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32
}

// Actual native 64x46 Duluth source, stock MODERN $05 all-WALL crown
// blocks from the source pack. No buildings, mixed tree/prop, rail, water,
// or painted slope recipe is admitted by a neighboring tree glyph alone.
#[rustfmt::skip]
const DULUTH:[u64;46]=[
0xfffffffcffffffff,0xff80f800c0000000,0xf8000000c0003fc0,0xf800000000003fc0,
0xf800000000000980,0xc000000000000000,0xf800000000000000,0xfc00000000000003,
0x3c0c0001e0000003,0x300f0001e0000003,0x100f0000e000fe03,0x1803fffcff7ffeff,
0x780fffe7f7fc001,0x780fffe6003fe01,0x7c0fff2604bfe01,0x7c0f8f0604bfe01,
0xf80fb80606b400f,0x380c3fe200b000f,0xf87ee03b000f,0xf846e63b000f,
0xf800e003000f,0xfc00000b0007,0x7cfef8000000,0xfc1fff0001,
0x19c71e01,0x3c001c71e01,0xf8001c71e01,0x70601,
0xc0007070001,0xc0006030001,0xf00080000030001,0xf00000000000001,
0xf00000000000003,0x700000000000000,0x0,0x0,
0x0,0x1c00c0000000000,0x1c00c0000000000,0x100000000000000,
0x0,0x0,0x0,0x0,0x0,0x0,
];
pub fn half_at(map:&str,p:[i32;2])->Option<ShoreTree> {
    if map!="MnDuluth"||p[0]%2!=0||p[1]%4!=0{return None;}
    let (x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..64).contains(&x)&&(0..46).contains(&y)&&DULUTH[y as usize]&(1<<x)==0{return None;}
    // Real stock 05 border extends out of the map. The existing classic
    // regional stand picks per 16px anchor; choose its southern/front
    // movement root for the single physical two-by-four native object.
    let (col,row)=(p[0].div_euclid(2),p[1].div_euclid(2)+1);
    let salt=salt();
    let local=hash(col+salt,row-salt);
    let cluster=hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt);
    Some(shore_tree((local%9)as usize,cluster%7))
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]fn actual_duluth_stock_and_classic_shore_method_share_the_front_anchor(){
    let mut counts=[0;7];
    for y in 0..46{for x in 0..64{for side in [0,2]{
        let p=[x*4+side,y*4];
        if let Some(t)=half_at("MnDuluth",p){
            assert_ne!(DULUTH[y as usize]&(1<<x),0);
            counts[t as usize]+=1;
        }else{assert_eq!(DULUTH[y as usize]&(1<<x),0);}
    }}}
    assert_eq!(counts.iter().sum::<usize>(),1198);
    assert!(counts.iter().all(|n|*n>0),"{counts:?}");
    assert!(half_at("MnDuluth",[1,0]).is_none());
    assert!(half_at("MnGrandMarais",[0,0]).is_none());
    use ShoreTree::*;
    let original=[JackPine,Cedar,JackPine,WhitePine,Cedar,Fir,Spruce,JackPine,Tamarack];
    for broad in 0..7{for pick in 0..9{assert_eq!(shore_tree(pick,broad),if broad==0&&pick<4{Aspen}else{original[pick]});}}
 }
}
