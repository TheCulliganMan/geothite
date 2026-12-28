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
fn salt(map_family:&str)->i32 {
    (map_family.bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32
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
// Devil's Kettle original forest, the same twelve exact North Shore
// recipes but its own classic Shore map salt; separate rock/water rim omitted.
#[rustfmt::skip]
const KETTLE:[u64;18]=[
0xfffff,0xfff07,0xff803,0xff003,0xfe003,0xfc003,0xfc003,0xdc003,0xe0003,0xd8003,
0xb0003,0x80003,0x8001f,0x8001f,0x8007f,0x81fff,0xe1fff,0xfffff,
];
// Route11 native North Shore complete WALL crowns. Twelve exact original
// 94/95/96/dc..e4 recipes, all f0..fe. Excludes mixed understory, rocks,
// water and the entirely crown-less east middle sheets.
#[rustfmt::skip]
const R11_W0:[u64;24]=[
0xffdfffff,0xffc73fff,0xfd0c3fff,0x54080fff,0x241cff,0x3dce09ff,0x708801ff,0x160ff,
0x80e07f,0x860ff,0x8060ff,0x80c077,0x818587,0x3010181,0x6001801,0x60023c3,
0x6016f81,0x601afc7,0x4e7,0x43d003,0x30003,0x84000f,0xe01fbf,0x3c0e03f,
];
#[rustfmt::skip]
const R11_W1:[u64;24]=[
0xf0803f,0x200203f,0x33,0x63,0x7903,0x6001,0x18000f1,0x60600f1,
0xc068001,0xc0000001,0x86860b01,0x3f828b11,0xf82b101,0x1c68181,0x1f03,0x401c07,
0x1c03,0x1,0x780001,0x37f0001,0x1703801,0x201f01,0x7b9f,0x787f,
];
#[rustfmt::skip]
const R11_W2:[u64;24]=[
0x8707f,0xc7007,0xc6003,0xbc003,0x420001,0x402101,0x5eb01,0x101,
0xbc00303,0x3,0x3,0x3800003,0x2800067,0x81,0x370d013,0x18000e0,
0x3000315,0x80007,0xb804d67,0xcce17c7f,0x8000fcff,0xf3b9fc7f,0xef1fbff,0xf8f87f,
];
#[rustfmt::skip]
const R11_W3:[u64;24]=[
0x80807f,0x140203f,0xa07f,0xa0907f,0xe0003f,0x807f,0x620c0ff,0x60101ff,
0x30677ff,0x7fff,0x1d473fff,0x11803fff,0x10801fff,0x308003ff,0xe00003ff,0x2007ff,
0x64003ff,0x7ff,0x703a07ff,0x787a03ff,0x18281fff,0x1ffff,0x1e37ffff,0x1c7fffff,
];
#[rustfmt::skip]
const R11_E0:[u64;24]=[0xf,0xf,0xf,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
#[rustfmt::skip]
const R11_E3:[u64;24]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,8,4,1,0,0,0,0,0,0];
// North Route13 uses the distinct native winter-stairs bank. Its
// 8f/90/9b..a0 complete all-WALL crown recipes use d0..df, not c8..d7.
#[rustfmt::skip]
const ROUTE13_NORTH:[u64;24]=[
0xfffe7fff,0xffff3803,0xfffe6001,0xfc0140fd,0xf0780703,0xe0780403,0xf0580403,0xf0017c03,
0xe0037c03,0xe0017c03,0xe0026e03,0xf802c207,0xf800c00f,0xf800000f,0xfc00e00f,0xf80aefdf,
0xf000dfff,0xf2100187,0xff001087,0xffc01007,0xf0221007,0xf02c1907,0xc03c1907,0xc03c1907,
];
// Original North Shore private 8f/90/a2..a7 full all-WALL crown
// recipes, all 16 glyphs in the original c8..d7 classic source run.
#[rustfmt::skip]
const ROUTE13_MIDDLE:[u64;24]=[
0xc00c0907,0xc00f0007,0xc00de003,0xc0000001,0x80016001,0x80003001,0x80002001,0x80002003,
0x8000400f,0x8000c003,0x80100079,0xe0700183,0xe0780e03,0xfff00e07,0xc2c00607,0xc0000e07,
0xc0000607,0xc3000787,0xc3000007,0xe1000007,0xe300f007,0xe300c007,0xe200f01f,0xe200ffff,
];
#[rustfmt::skip]
const ROUTE13_SOUTH:[u64;16]=[
0xffe07fff,0xfff073fb,0xffe001f3,0xe1307d61,0xe039f001,0xc01de001,0xc009f041,0x8001f841,
0xc0019801,0x8001bc03,0xe0003c07,0xf808fef7,0xfed07fff,0xff9cffff,0xfffcffff,0xfffdffff,
];
pub fn half_at(map:&str,p:[i32;2])->Option<ShoreTree> {
    if p[0]%2!=0||p[1]%4!=0{return None;}
    let (width,rows,chart,map_family):(i32,&[u64],[i32;2],&str)=match map{
        "MnDevilsKettle"=>(20,&KETTLE,[0,0],"MnDevilsKettle"),
        "MnDuluth"=>(64,&DULUTH,[0,0],"MnDuluth"),
        "MnR11C00R00"=>(32,&R11_W0,[0,0],"MnR11"),
        "MnR11C00R01"=>(32,&R11_W1,[0,96],"MnR11"),
        "MnR11C00R02"=>(32,&R11_W2,[0,192],"MnR11"),
        "MnR11C00R03"=>(32,&R11_W3,[0,288],"MnR11"),
        "MnR11C01R00"=>(4,&R11_E0,[128,0],"MnR11"),
        "MnR11C01R03"=>(24,&R11_E3,[128,288],"MnR11"),
        "MnR13C00R00"=>(32,&ROUTE13_NORTH,[0,0],"MnR13"),
        "MnR13C00R01"=>(32,&ROUTE13_MIDDLE,[0,96],"MnR13"),
        "MnR13C00R02"=>(32,&ROUTE13_SOUTH,[0,192],"MnR13"),
        _=>return None,
    };
    let (x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..width).contains(&x)&&(0..rows.len()as i32).contains(&y)&&rows[y as usize]&(1<<x)==0{return None;}
    // Real stock 05 border extends out of the map. The existing classic
    // regional stand picks per 16px anchor; choose its southern/front
    // movement root for the single physical two-by-four native object.
    let (col,row)=((p[0]+chart[0]).div_euclid(2),(p[1]+chart[1]).div_euclid(2)+1);
    let salt=salt(map_family);
    let local=hash(col+salt,row-salt);
    let cluster=hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt);
    Some(shore_tree((local%9)as usize,cluster%7))
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]fn kettle_complete_original_shore_woodland_excludes_water_and_rock_rim(){
    let mut count=0;
    for y in 0..18{for x in 0..20{for side in [0,2]{
        let p=[x*4+side,y*4];let owned=KETTLE[y as usize]&(1<<x)!=0;
        let (col,row)=(p[0]/2,p[1]/2+1);let s=salt("MnDevilsKettle");
        let expected=owned.then(||shore_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
        assert_eq!(half_at("MnDevilsKettle",p),expected);count+=usize::from(owned);
    }}}
    assert_eq!(count,354);
 }

 #[test]fn route11_complete_native_shore_crowns_share_the_true_chart_all_sections(){
    let mut counts=[0;6];
    for(i,map,w,rows,chart)in[(0,"MnR11C00R00",32,&R11_W0,[0,0]),(1,"MnR11C00R01",32,&R11_W1,[0,96]),
        (2,"MnR11C00R02",32,&R11_W2,[0,192]),(3,"MnR11C00R03",32,&R11_W3,[0,288]),
        (4,"MnR11C01R00",4,&R11_E0,[128,0]),(5,"MnR11C01R03",24,&R11_E3,[128,288])]{
        for y in 0..24{for x in 0..w{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let(col,row)=((p[0]+chart[0])/2,(p[1]+chart[1])/2+1);let s=salt("MnR11");
            let expected=owned.then(||shore_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[608,358,432,702,28,8]);
    assert_eq!(half_at("MnR11C00R00",[128,0]),half_at("MnR11C01R00",[0,0]));
    assert!(half_at("MnR11C01R01",[0,0]).is_none());assert!(half_at("MnR11C01R02",[0,0]).is_none());
 }

 #[test]fn actual_private_north_shore_route_keeps_continuous_classic_front_anchors(){
    let mut counts=[0;3];
    for (i,map,rows,chart_y) in [(0,"MnR13C00R00",&ROUTE13_NORTH[..],0),(1,"MnR13C00R01",&ROUTE13_MIDDLE[..],96),(2,"MnR13C00R02",&ROUTE13_SOUTH[..],192)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=(p[0]/2,(p[1]+chart_y)/2+1);let s=salt("MnR13");
            let expected=owned.then(||shore_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[666,420,568]);
    assert_eq!(half_at("MnR13C00R01",[0,96]),half_at("MnR13C00R02",[0,0]));
    assert_eq!(half_at("MnR13C00R00",[124,96]),half_at("MnR13C00R01",[124,0]));
    assert!(half_at("MnR13Cave1F",[0,0]).is_none());
 }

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
