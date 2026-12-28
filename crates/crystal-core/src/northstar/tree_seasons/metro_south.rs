//! Minneapolis south boundary actual $05 tree plots. The classic city
//! painter already has a shared two-crown white-pine/birch motif; the
//! same stable motif grain now drives its physical 2x4 source halves.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum CityTree{WhitePine,Birch}
pub fn motif_grain(x:i32,y:i32)->usize {
    let n=(x as u32).wrapping_mul(0x9e37_79b9)^(y as u32).wrapping_mul(0x85eb_ca6b);
    ((n^(n>>16)).wrapping_mul(0x7feb_352d)>>16)as usize
}
// Actual Minneapolis native modern $05 half-roots where the classic
// city painter selects forest rather than any roof, industrial park,
// sign, door or actor. Each bit is one full 2x4 source crown (both of its
// movement rows must qualify); exact native 40x32 city chart.
#[rustfmt::skip]
const METRO:[u128;32]=[
0xffc0000000fffc0fff,0xc0000fff,0x3f,0xf000000000000000003f,
0xf000000000000000003f,0xc000000000000000003f,0xc0000000000000000003,0xc000000000000000000f,
0xc0000000000000000003,0xc0000000000000000003,0xf000000000000000000f,0xf0000000000000000003,
0xf000000000000000000f,0xf000000000000000000f,0xf000000000000000000f,0xf0000000000000000003,
0xf0000000000000000003,0x3,0x3,0xc0000000000000000003,
0xf0000000000000000003,0xf0000000000000000003,0xf0000000000000000003,0xc0000000000000000003,
0xc000000000000000003f,0xc000000000000000003f,0xc000000000000000003f,0xc000000000000000000f,
0xc000000000000000000f,0xc0000000000000000003,0xc00000000000300fffff,0xfffffffffcc0ffffffff,
];

// St Paul's classic Rose Walk forest explicitly replaces authentic 0f
// Kanto tree squares and selected dry 13 rim stone drawings. The original
// rail curve, Fair gate, water-adjacent rocks and reserved events remain
// their actual owners. Each bit is one original 2x2 movement square; both
// movement rows in each listed raw block share the same exact mask.
#[rustfmt::skip]
const PAUL_TREE:[u128;34]=[
0x0,0xff3f00000000ff0000,0xfff3f000000c0000000,0x3f000300000000000000,
0x3f0003000000c0000000,0x3f000000000000000000,0x3f0000000000c0000000,0x3ffcc3ff0000c0000000,
0x3fff00c00000c0000000,0x3fff00c00000c0000000,0x3fffc0c00000c0000000,0x3fffc0c00000c0000000,
0x3fff00000000c0000000,0x3ff000000f0000000000,0x3ff00000000000000000,0x3ff00000000000000c00,
0x3ff00000000000000c00,0x3ff00000000000000000,0x3ff00000000000000000,0x3ff0000000000000000c,
0x3000000000000000000c,0x3000000000000000000c,0x3000000000000000000c,0x30000000000000000000,
0x30000000000000000000,0xfc,0xfc,0xfc,
0x300000000000000003c,0x300000000000000003c,0x300000000000000003c,0x0,
0x0,0x0,
];
#[rustfmt::skip]
const PAUL_RIM:[u128;34]=[
0x0,0x3,0x3,0x3,
0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,
0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,
0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,
0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,
0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,0xc0000000000000000003,
0xc0000000000000000000,0x3,0x3,0x3,
0x3,0x3,0x3,0x3,
0x3,0xffffffffffffffffff,
];

fn crown(x:i32,y:i32)->CityTree {
    let v=motif_grain(x.div_euclid(4),y.div_euclid(4));
    let mut c=x.rem_euclid(4);
    if v%2==0{c^=2;}
    if v%7==0&&c==0{CityTree::Birch}else{CityTree::WhitePine}
}
pub fn half_at(map:&str,x:i32,y:i32)->Option<CityTree>{
    if map!="MnMinneapolis"||!(0..160).contains(&x)||!(0..128).contains(&y)||x%2!=0||y%4!=0
        ||METRO[(y/4)as usize]&(1<<(x/2))==0{return None;}
    Some(crown(x,y))
}
pub fn paul_at(map:&str,x:i32,y:i32,raw:u16)->Option<CityTree>{
    if map!="MnStPaul"||!(0..160).contains(&x)||!(0..136).contains(&y)||x%2!=0||y%2!=0{return None;}
    let rows=match raw{0x0f=>&PAUL_TREE,0x13=>&PAUL_RIM,_=>return None};
    (rows[(y/4)as usize]&(1<<(x/2))!=0).then(||crown(x,y))
}
/// Existing 2D tree overdraw of a selected authentic 13 dry rim quarter:
/// authorize the exact projected Kanto tree geometry without changing the
/// original 2D raw drawing, terrain, or WALL movement role.
pub fn paul_rim_donor(map:&str,bank:&str,x:i32,y:i32,raw:u16,c:usize,r:usize,glyph:u16)->Option<u16>{
    if bank!="kanto_glacier_rail"||raw!=0x13||c>=4||r>=4
        ||c!=x.rem_euclid(4)as usize||r!=y.rem_euclid(4)as usize
        ||glyph!=[0x2a,0x3a][r%2]+(c%2)as u16{return None;}
    paul_at(map,x.div_euclid(2)*2,y.div_euclid(2)*2,raw)?;
    Some([0x40,0x50][r%2]+(c%2)as u16)
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exact_metro_perimeter_and_paul_dry_ring_never_steal_roof_or_rail(){
    let mut m=0;
    for y in (0..128).step_by(4){for x in (0..160).step_by(2){
        if let Some(kind)=half_at("MnMinneapolis",x,y){assert_eq!(kind,crown(x,y));m+=1;}
    }}
    assert_eq!(m,318);
    assert!(half_at("MnMinneapolis",24,0).is_none()); // roof lot
    assert!(half_at("MnMinneapolis",76,0).is_none()); // industrial revetment
    let mut native=0;let mut rim=0;
    for y in (0..136).step_by(2){for x in (0..160).step_by(2){
        if paul_at("MnStPaul",x,y,0x0f).is_some(){native+=1;assert!(paul_at("MnStPaul",x,y,0x13).is_none());}
        if paul_at("MnStPaul",x,y,0x13).is_some(){
            rim+=1;
            for dy in 0..2{for dx in 0..2{
                let (px,py)=(x+dx,y+dy);
                assert_eq!(paul_rim_donor("MnStPaul","kanto_glacier_rail",px,py,0x13,(px%4)as usize,(py%4)as usize,
                    [0x2a,0x3a][dy as usize]+dx as u16),Some([0x40,0x50][dy as usize]+dx as u16));
                assert!(paul_rim_donor("MnStPaul","kanto_glacier_rail",px,py,0x13,(px%4)as usize,(py%4)as usize,0xff).is_none());
            }}
        }
    }}
    assert_eq!((native,rim),(648,352));
    assert!(paul_at("MnStPaul",156,4,0x13).is_none()); // rail curve
    assert!(paul_at("MnStPaul",0,0,0x13).is_none()); // north rail
    assert!(paul_rim_donor("MnMoorhead","kanto_glacier_rail",0,4,0x13,0,0,0x2a).is_none());
 }
 #[test]fn south_city_native_motif_preserves_its_actual_mixed_four_glyph_halves(){
    let(mut pine,mut birch)=(0,0);
    for y in [120,124]{for x in (0..160).step_by(2){
        let Some(t)=half_at("MnMinneapolis",x,y)else{continue;};
        match t{CityTree::WhitePine=>pine+=1,CityTree::Birch=>birch+=1}
        let v=motif_grain(x/4,y/4);let c=(x%4)^if v%2==0{2}else{0};
        assert_eq!(t==CityTree::Birch,v%7==0&&c==0);
        assert!(half_at("MnR03C00R00",x,y).is_none());assert!(half_at("MnMinneapolis",x+1,y).is_none());
    }}
    assert_eq!((pine,birch),(88,8));
 }
}
