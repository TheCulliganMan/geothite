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
fn salt(map_family:&str)->i32{(map_family.bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32}
// Actual native 24x24 city private e3..e8 05 complete all-WALL crown.
#[rustfmt::skip]
const BEMIDJI:[u32;24]=[
0xffefff,0xffafff,0xfc0e03,0xfc0c8b,0xfc0c8b,0xfc0c03,0xffec83,0xfce403,
0xcce003,0xcc019b,0x8e6003,0xce619b,0x0,0xc00007,0x7,0xf07,
0x2f0f,0xf0f,0x30f,0xf,0x607,0x27ff,0x2fff,0x6fff,
];
// Exact private all-WALL crown recipes 8c/8d/96/98/99/9a/9f/a2 on
// the two east Route14 source maps. Native projection proves complete
// drawings and aliases them to Johto05, not a new map/collision owner.
#[rustfmt::skip]
const EAST_NORTH:[u32;24]=[
0xffff,0xffff,0xf9ff,0xc17f,0xc0bf,0x8018,0x8000,0x8000,
0x8040,0x8123,0xc117,0xe127,0x8606,0x0,0x8037,0x9017,
0xf000,0xf001,0xf401,0xfe00,0xfe01,0xfde1,0xf803,0xf803,
];
#[rustfmt::skip]
const EAST_SOUTH:[u32;8]=[0x8003,0x8001,0x8081,0x8001,0x8001,0xc001,0x8201,0xffff];

pub fn half_at(map:&str,p:[i32;2])->Option<BorealTree>{
    if p[0].rem_euclid(2)!=0||p[1].rem_euclid(4)!=0{return None;}
    let (width,rows,chart,map_family):(i32,&[u32],[i32;2],&str)=match map{
        "MnBemidji"=>(24,&BEMIDJI,[0,0],"MnBemidji"),
        "MnR14C01R00"=>(16,&EAST_NORTH,[128,0],"MnR14"),
        "MnR14C01R01"=>(16,&EAST_SOUTH,[128,96],"MnR14"),
        _=>return None,
    };
    let(x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..width).contains(&x)&&(0..rows.len()as i32).contains(&y)&&rows[y as usize]&(1<<x)==0{return None;}
    // Classic regional canopies hash the continuous map-chart coordinate
    // in 16px movement squares, not a restarted seed at the map boundary.
    let(col,row)=((p[0]+chart[0]).div_euclid(2),(p[1]+chart[1]).div_euclid(2)+1);
    let salt=salt(map_family);
    Some(boreal_tree((hash(col+salt,row-salt)%9)as usize,hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt)%7))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn route14_east_private_tree_receipts_keep_continuous_chart_and_real_owners(){
    let mut counts=[0;2];
    for (i,map,rows,chart_y) in [(0,"MnR14C01R00",&EAST_NORTH[..],0),(1,"MnR14C01R01",&EAST_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..16{for side in [0,2]{
            let p=[x*4+side,y*4];
            if let Some(tree)=half_at(map,p) {
                assert_ne!(rows[y as usize]&(1<<x),0);
                let (col,row)=((p[0]+128)/2,(p[1]+chart_y)/2+1);let s=salt("MnR14");
                assert_eq!(tree,boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
                counts[i]+=1;
            }else{assert_eq!(rows[y as usize]&(1<<x),0);}
        }}}
    }
    assert_eq!(counts,[328,68]);
    // The true 05 forest border continues with identical chart seed.
    assert_eq!(half_at("MnR14C01R00",[0,96]),half_at("MnR14C01R01",[0,0]));
    assert!(half_at("MnR14C00R00",[0,0]).is_none());
 }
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
