//! Minneapolis south boundary actual $05 tree plots. The classic city
//! painter already has a shared two-crown white-pine/birch motif; the
//! same stable motif grain now drives its physical 2x4 source halves.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum CityTree{WhitePine,Birch}
pub fn motif_grain(x:i32,y:i32)->usize {
    let n=(x as u32).wrapping_mul(0x9e37_79b9)^(y as u32).wrapping_mul(0x85eb_ca6b);
    ((n^(n>>16)).wrapping_mul(0x7feb_352d)>>16)as usize
}
// Actual two southern rows of the 40x32 city, all $05 WALL source and
// no reserved actor, sign, warp or roof-lot drawing in any listed plot.
const PLOTS:[&[u8;40];2]=[
    b"TTTTTTTTTT....T........................T",
    b"TTTTTTTTTTTTTTTT...T.TTTTTTTTTTTTTTTTTTT",
];
pub fn half_at(map:&str,x:i32,y:i32)->Option<CityTree>{
    if map!="MnMinneapolis"||x<0||x%2!=0||!(120..128).contains(&y)||y%4!=0
        ||*PLOTS.get((y/4-30)as usize)?.get((x/4)as usize)?!=b'T'{return None;}
    let v=motif_grain(x/4,y/4);
    // Exact old city_trees::motif_column swaps whole halves when grain
    // is even. Only the original left birch crown of the mixed motif
    // loses its leaves in winter. Both white-pine halves stay evergreen.
    let mut c=x%4;
    if v%2==0{c^=2;}
    Some(if v%7==0&&c==0{CityTree::Birch}else{CityTree::WhitePine})
}
#[cfg(test)]mod tests{
 use super::*;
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
