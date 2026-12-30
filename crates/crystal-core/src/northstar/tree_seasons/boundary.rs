//! Authenticated BWCA basecamp two-conifer source plots. The private
//! mn_boundary_safari tile art has two evergreen crowns per complete
//! all-WALL block, with alternating short source phases. Projection folds
//! them to stock Johto $05, so retain the source owner and exact chart here.
use super::WindbreakTree;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Half { pub raw_block:u16, pub tree:WindbreakTree, pub short:bool }
const RECIPES:[(u16,[u8;16]);8]=[
    (0x90,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0x91,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd4,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd5,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd6,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd7,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd8,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    (0xd9,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
];
const PORTAGE: [[u8; 32]; 24] =
    include!("../../../../../planning/minnesota/regions/arrowhead/waters.rs");
// Exact western 32x24 native block positions, "." means not a complete crown.
const PLOTS:[&[u8;32];24]=[
    b"7170522551462144.432504730702002",
    b"6254...5..235753.214050270654052",
    b"5...........1120.554334566304156",
    b"56...........2.....1257347250372",
    b"6............7.....0534202534226",
    b"2............0.....2223256224633",
    b"7............730.15.4.5041721505",
    b"36.............3.660252554523570",
    b"22................32....05701566",
    b"52...............3.5.....61.1640",
    b"613........2...7...35....136.242",
    b"25.......440.2.3.4..3......7..04",
    b".........50364..................",
    b"43302.....6261.4....626.....0..0",
    b"23................4.34...6..1663",
    b"5346623......02..1335....1043223",
    b"0136635.............2....5275024",
    b"3005521175.61..1.3.05....5372372",
    b"0416232334615.......4.....420460",
    b"644671726645.1.....25...40226340",
    b"61621462374304.....2015407260264",
    b"551313575055612...5.406011152630",
    b"050120264154742...05516711576213",
    b"2524443442304350.336344046701307",
];

/// Forest growing out of the rock, from low juniper to exposed white pine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cover {
    Juniper,
    Pine,
    Snag,
}

/// Upper left movement square of a solid granite shoulder. The aspect
/// points downhill towards the water. Rise is measured in source pixels.
#[derive(Clone, Copy, Debug)]
pub struct Outcrop {
    pub at: [i32; 2],
    pub aspect: [i32; 2],
    pub rise: u8,
    pub cover: Cover,
}

const fn ledge(at: [i32; 2], aspect: [i32; 2], rise: u8, cover: Cover) -> Outcrop {
    Outcrop { at, aspect, rise, cover }
}

/// The two landings, the island and the ridges around the south carry.
/// Keep the old footpaths, berry bushes, cedars, survey cabin and all
/// channels intact. Both views use the same two-by-two wall footprints.
pub const OUTCROPS: &[Outcrop] = {
    use Cover::{Juniper, Pine, Snag};
    &[
        // West bay. A run of three slabs descends into the north channel.
        ledge([2, 6], [1, 1], 11, Juniper),
        ledge([0, 12], [1, 0], 18, Pine),
        ledge([2, 14], [1, 0], 9, Juniper),
        ledge([2, 18], [1, 0], 13, Snag),
        ledge([4, 20], [1, -1], 8, Juniper),
        ledge([6, 2], [1, 1], 16, Pine),
        ledge([20, 2], [0, 1], 17, Pine),
        ledge([22, 2], [0, 1], 12, Juniper),
        ledge([24, 4], [-1, 1], 8, Juniper),
        ledge([26, 6], [-1, 0], 14, Snag),
        ledge([26, 10], [-1, 0], 9, Juniper),
        ledge([26, 12], [-1, 1], 16, Pine),
        // A low flank of stone behind the survey cabin and the trail.
        ledge([38, 18], [-1, 1], 12, Juniper),
        ledge([38, 20], [-1, 0], 8, Pine),
        ledge([50, 20], [-1, 1], 11, Juniper),
        ledge([54, 22], [0, 1], 13, Pine),
        // East lake. Leave the back and center of the island wooded.
        ledge([70, 10], [1, 1], 12, Snag),
        ledge([76, 2], [0, 1], 14, Juniper),
        ledge([78, 2], [0, 1], 20, Pine),
        ledge([80, 12], [-1, 1], 10, Juniper),
        ledge([82, 12], [1, 1], 15, Pine),
        ledge([84, 10], [0, 1], 10, Juniper),
        ledge([86, 10], [1, 0], 7, Snag),
        ledge([72, 20], [1, -1], 11, Pine),
        ledge([88, 20], [0, -1], 15, Juniper),
        // The tilted outcrop below the portage, facing the smaller lake.
        ledge([94, 24], [0, 1], 11, Juniper),
        ledge([96, 24], [1, 1], 21, Pine),
        ledge([98, 26], [1, 1], 9, Juniper),
        ledge([92, 28], [1, 1], 12, Snag),
    ]
};

/// Find a rock only on a complete, authored forest block. Coordinates
/// are in each map's own 8-pixel source grid, including on a joined map.
pub fn outcrop(map: &str, x: i32, y: i32) -> Option<Outcrop> {
    if x % 4 != 0 || y % 4 != 0 {
        return None;
    }
    half_at(map, x, y)?;
    OUTCROPS.iter().copied().find(|plot| plot.at == [x / 2, y / 2])
}

/// This exact private recipe is legal only on an already-proved all-WALL
/// forest block. Mixed shrubs, logs, water and landmark ink cannot qualify.
pub fn recipe(raw:u16,layout:&[u8])->bool {
    RECIPES.iter().any(|(b,g)| *b==raw && layout==g)
}
/// Real 2x4 physical source halves, in the map's own 8px glyph chart.
pub fn half_at(map:&str,x:i32,y:i32)->Option<Half>{
    if map!="MnBoundaryWaters" || x<0 || y<0 || x%2!=0 || y%4!=0 {return None;}
    let (raw,g) = if x >= 128 {
        let block = *PORTAGE.get((y/4) as usize)?.get((x/4-32) as usize)?;
        RECIPES.iter().find(|(raw,_)| *raw == u16::from(block))?
    } else {
        let id=*PLOTS.get((y/4)as usize)?.get((x/4)as usize)?;
        RECIPES.get(id.checked_sub(b'0')? as usize)?
    };
    let col=(x%4)as usize;
    // Native Fe/Fd round evergreen vs Fe/Fc tapered evergreen. A short
    // half begins with old base F9/F8 and the crown starts one row lower.
    let short=g[col]==0xf9;
    let crown=col+usize::from(short)*4;
    let tree=match (g[crown],g[crown+1]){
        (0xfe,0xfd)=>WindbreakTree::Cedar,
        (0xfe,0xfc)=>WindbreakTree::Spruce,
        _=>return None,
    };
    Some(Half{raw_block:*raw,tree,short})
}
/// The classic short-tree painter uses actual 16px movement anchors;
/// both vertical halves of the same 32px source tree retain one family.
pub fn movement(map:&str,bank:&str,x:i32,y:i32,raw:u16,layout:&[u8])->Option<WindbreakTree>{
    if bank!="mn_boundary_safari"||!recipe(raw,layout){return None;}
    let h=half_at(map,x*2,y.div_euclid(2)*4)?;
    (h.raw_block==raw).then_some(h.tree)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_native_bwca_two_evergreen_families_remain_in_both_source_rows(){
        let(mut total,mut round,mut narrow,mut short)=(0,0,0,0);
        for y in (0..96).step_by(4) {for x in (0..256).step_by(2) {
            let Some(h)=half_at("MnBoundaryWaters",x,y) else{continue;};
            let (_,g)=RECIPES.iter().find(|(b,_)|*b==h.raw_block).unwrap();
            total+=1; short+=usize::from(h.short);
            match h.tree {WindbreakTree::Cedar=>round+=1,WindbreakTree::Spruce=>narrow+=1,_=>panic!("native evergreen")}
            assert_eq!(movement("MnBoundaryWaters","mn_boundary_safari",x/2,y/2,h.raw_block,g),Some(h.tree));
            assert_eq!(movement("MnBoundaryWaters","mn_boundary_safari",x/2,y/2+1,h.raw_block,g),Some(h.tree));
            assert!(movement("MnBoundaryWaters","mn_boundary_safari",x/2,y/2,h.raw_block,&[0;16]).is_none());
            assert!(movement("MnBoundarySafariC00R00","mn_boundary_safari",x/2,y/2,h.raw_block,g).is_none());
            assert!(movement("MnBoundaryWaters","mn_headwaters",x/2,y/2,h.raw_block,g).is_none());
        }}
        assert_eq!(total,1418);assert_eq!(round,narrow);assert!(short>200);
    }
}
