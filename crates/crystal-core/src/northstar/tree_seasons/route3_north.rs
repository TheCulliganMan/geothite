//! Exact complete native Route3 north-half source receipts, including the
//! previously omitted northern 64 glyph rows. Twelve full-WALL native
//! recipes contain two complete source crowns; mixed shrub/log/house/rock
//! blocks are excluded. Existing southern windbreak anchors have priority.
use super::{Windbreak,WindbreakTree};
const RECIPES:[(u16,[u8;16]);12]=[
    (0xc4,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xc5,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xc6,[0xf7,0xf6,0xfe,0xfd,0xf5,0xf4,0xfb,0xfa,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    (0xe6,[0xf7,0xf6,0xf9,0xf8,0xf5,0xf4,0xfe,0xfd,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    (0xe7,[0xf1,0xf0,0xf9,0xf8,0xf7,0xf6,0xfe,0xfd,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    (0xe8,[0xf1,0xf0,0xfe,0xfd,0xf7,0xf6,0xfb,0xfa,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    (0xea,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xec,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xee,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xef,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xf0,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xf4,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
];
const PLOTS:[&[u8;24];24]=[
    b"892432...3.2910B0344508A",
    b"A13354..................",
    b"2.609...................",
    b"2.......................",
    b"4...........113.........",
    b"A.............9....50442",
    b"77..........7.9....05254",
    b"3..7...............9A445",
    b"2.3.........33.....50334",
    b"5..5.......4......5A0223",
    b"9........512......2A7772",
    b"5B..............4282161A",
    b"25..74..........2253.A74",
    b"334792...........4...A21",
    b"344..............5.55346",
    b"4B...................531",
    b"15....................49",
    b"1B......4.............7B",
    b"6.......A.............6A",
    b"3.......6.............93",
    b"3.......4.............2B",
    b"2.......8............119",
    b"AB......5............367",
    b"7790032423......A0...193",
];
pub fn known_recipe(raw:u16)->bool {RECIPES.iter().any(|(id,_)|*id==raw)}
pub fn exact_recipe(raw:u16,layout:&[u8])->bool {
    RECIPES.iter().any(|(id,glyphs)|*id==raw&&layout==glyphs)
}
pub fn half_at(p:[i32;2])->Option<Windbreak>{
    let [x,y]=p;
    if x<0||y<0||x%2!=0||y%4!=0{return None;}
    let id=*PLOTS.get((y/4)as usize)?.get((x/4)as usize)?;
    let ix=b"0123456789AB".iter().position(|&v|v==id)?;
    let (raw,g)=RECIPES[ix];let col=(x%4)as usize;
    let hardwood=col==0&&matches!(raw,0xc6|0xe6|0xe7|0xe8);
    let tree=if hardwood{
        if (x/2+y/4)%3==0{WindbreakTree::Maple}else{WindbreakTree::Oak}
    }else{
        let crown=(0..4).map(|r|r*4+col).find(|&i|g[i]==0xfe)?;
        match g[crown+1]{0xfd=>WindbreakTree::Cedar,0xfc=>WindbreakTree::Spruce,_=>return None}
    };
    Some(Windbreak{raw_block:raw,tree})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn all_complete_native_north_route_crowns_are_present_without_mixed_decor(){
        for (raw,glyphs) in RECIPES{
            assert!(known_recipe(raw)&&exact_recipe(raw,&glyphs));
            let mut stale=glyphs;stale[0]^=1;assert!(!exact_recipe(raw,&stale));
        }
        let(mut conifer,mut hardwood)=(0,0);let mut old=0;
        for y in (0..96).step_by(4){for x in (0..96).step_by(2){
            let p=[x,y];let Some(h)=half_at(p)else{continue;};
            let current=super::super::native_windbreak("MnR03C00R00",p).unwrap();
            assert_eq!(h.raw_block,current.raw_block);
            let is_hardwood=|v:WindbreakTree|matches!(v,WindbreakTree::Oak|WindbreakTree::Maple);
            assert_eq!(is_hardwood(h.tree),is_hardwood(current.tree));
            if is_hardwood(h.tree){hardwood+=1;}else{conifer+=1;}
            old+=usize::from(y>=64);
            for row in [y/2,y/2+1] {
                assert_eq!(super::super::movement_windbreak("MnR03C00R00","mn_outdoor_headwaters_stairs",x/2,row,h.raw_block),Some(current.tree));
                assert!(super::super::movement_windbreak("MnR03C00R00","mn_outdoor_headwaters_stairs",x/2,row,h.raw_block^1).is_none());
            }
        }}
        assert_eq!((conifer,hardwood,old),(261,95,94));
        // Actual north bridge threshold and willow-grove grass remain open.
        assert!(half_at([40,0]).is_none());assert!(half_at([28,56]).is_none());
    }
}
