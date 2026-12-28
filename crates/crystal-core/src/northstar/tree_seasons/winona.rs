//! Winona's authentic urban woodland chart. The source $89 drawing is
//! two distinct evergreen crowns; ordinary stock $05 has the existing
//! classic civic mixed stand. Retain a representative front anchor per
//! physical 2x4 source half, and never turn a canal conifer into hardwood.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum CivicTree { Oak, Aspen, Maple, WhitePine, Cedar, Birch, Spruce }
/// Existing classic Civic order, shared with the 3D representative front
/// anchor. No classic clear tree is changed by moving this selector here.
pub fn civic_tree(pick:usize)->CivicTree {
    use CivicTree::*;
    [Oak,Aspen,Maple,WhitePine,Cedar,Birch,Maple,Oak,Aspen][pick%9]
}
const PLOTS:[&[u8;16];14]=[
    b"...............S",
    b"SCSCS..SSC..S..S",
    b"SS.............C",
    b"SS..............",
    b"SC..............",
    b"S...............",
    b"S..............C",
    b"S..............S",
    b"SC.............C",
    b"................",
    b"S...............",
    b"SS..............",
    b"SS.........S...C",
    b"SSSCSCSCSSSCSCSS",
];
// Existing classic northern floor hash and regional map salt, sampled at
// the visible (front) movement anchor of the existing physical half.
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt()->i32 {
    ("MnWinona".bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32
}
pub fn half_at(map:&str,x:i32,y:i32)->Option<(u16,CivicTree)> {
    if map!="MnWinona"||x<0||y<0||x%2!=0||y%4!=0{return None;}
    match *PLOTS.get((y/4)as usize)?.get((x/4)as usize)? {
        b'C'=>Some((0x89,if x%4==0 {CivicTree::Spruce}else{CivicTree::Cedar})),
        b'S'=>Some((5,civic_tree(hash(x/2+salt(),y/2+1-salt())as usize))),
        _=>None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn urban_source_retains_canal_evergreens_and_civic_front_choices(){
        let(mut canal,mut stock)=(0,0);
        let mut mixed=std::collections::HashSet::new();
        for y in (0..56).step_by(4){for x in (0..64).step_by(2) {
            let Some((b,t))=half_at("MnWinona",x,y) else{continue;};
            if b==0x89 {assert_eq!(t,if x%4==0{CivicTree::Spruce}else{CivicTree::Cedar});canal+=1;}
            else {stock+=1;mixed.insert(t as u8);}
            assert!(half_at("MnRedWing",x,y).is_none());
            assert!(half_at("MnWinona",x+1,y).is_none());
        }}
        assert_eq!((canal,stock),(28,70));assert_eq!(mixed.len(),6);
    }
}
