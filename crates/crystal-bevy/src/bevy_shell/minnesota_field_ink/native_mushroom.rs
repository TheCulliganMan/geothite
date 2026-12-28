//! Authentic Johto northern mixed pine / red mushroom compositions.
//! The physical 3D mushroom already keeps its red cap and a winter-white
//! crown. Match that snow only on the real visible 2D red cap, not the
//! saved forest donor or the deliberately different magical groves.
use super::{BattleTransitionTile,landscape::Light};
const SOURCE:[u8;64]=*b"3333333333333333333113333310123333212233333233113133310132333212";
fn recipe(block:u16)->Option<[u8;16]>{Some(match block{
    0xe7|0xf2=>[254,253,254,252,251,250,251,250,251,250,247,246,249,248,245,244],
    0xe9=>[254,252,254,253,251,250,251,250,247,246,247,246,245,244,245,244],
    0xea=>[254,253,254,252,251,250,251,250,247,246,251,250,245,244,249,248],
    0xec=>[254,252,254,253,251,250,251,250,247,246,251,250,245,244,249,248],
    0xef=>[254,253,254,252,251,250,251,250,247,246,247,246,245,244,245,244],
    _=>return None,
})}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,palette:u8)->bool {
    let native=matches!(name,"MnDetroitLakesApproach"|"MnLayeredFen"|"MnMankato"|
        "MnMississippiConfluenceC01R00"|"MnMississippiConfluenceC02R00"|
        "MnMississippiLowerWoodsC00R00"|"MnMississippiLowerWoodsC00R01"|"MnMississippiLowerWoodsC00R02"|
        "MnMississippiLowerWoodsC01R00"|"MnMississippiLowerWoodsC01R01"|"MnMississippiLowerWoodsC01R02"|
        "MnMississippiUpstreamWoodsC00R00"|"MnMississippiUpstreamWoodsC00R01"|"MnMississippiUpstreamWoodsC00R02"|
        "MnMississippiUpstreamWoodsC01R00"|"MnMississippiUpstreamWoodsC01R01"|"MnMississippiUpstreamWoodsC01R02"|
        "MnMississippiWinonaMouth"|"MnPreservePineEntry"|"MnR19C00R01");
    native&&bank=="johto"&&glyph==0xf7&&palette==8&&x<4&&y<4
        &&recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,light:Light)->bool {
    let indices=SOURCE.map(|q|q-b'0');
    if tile.indices!=indices||tile.priority_from_row.is_some(){return false;}
    let day=[[255,199,133],[205,76,71],[112,43,60]];
    let night=[[173,140,160],[125,78,109],[24,41,82]];
    if ![day,night].iter().any(|p|tile.palette[1..]==p[..]){return false;}
    let (powder,shade)=match light{
        Light::Day=>([236,247,254],[35,72,94]),
        Light::Morning=>([244,237,235],[43,69,85]),
        Light::Night=>([150,177,212],[21,42,90]),
    };
    // The two pale ink-zero highlights plus the highest seven cap pixels
    // catch snow. Preserve every red underside, stem and source silhouette.
    tile.palette[0]=powder;
    tile.palette[3]=shade;
    for (x,y) in [(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)] {
        let i=y*8+x;
        if tile.indices[i]==1{tile.indices[i]=0;}
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn red_mushroom_caps_follow_actual_native_source_and_keep_undersides(){
        for b in [0xe7,0xe9,0xea,0xec,0xef,0xf2] {
            let r=recipe(b).unwrap();
            for i in 0..16 {
                let g=r[i];
                assert_eq!(authentic("MnMississippiLowerWoodsC00R00","johto",b,&r,g,i%4,i/4,8),g==0xf7);
                assert!(!authentic("MnTallTaleTrail","johto",b,&r,g,i%4,i/4,8));
                assert!(!authentic("MnMississippiLowerWoodsC00R00","mn_headwaters",b,&r,g,i%4,i/4,8));
            }
        }
        let old=SOURCE.map(|q|q-b'0');
        for (light,palette) in [(Light::Day,[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]),
            (Light::Night,[[123,115,198],[173,140,160],[125,78,109],[24,41,82]])] {
            let mut tile=BattleTransitionTile{indices:old,palette,priority_from_row:None};
            assert!(paint(&mut tile,light));
            assert_eq!(tile.palette[1..3],palette[1..3]);
            for i in 0..64{if old[i]>=2{assert_eq!(tile.indices[i],old[i]);}}
            assert!(tile.indices.iter().filter(|&&x|x==0).count()>=8);
            assert!(!paint(&mut tile,light));
        }
        let mut fake=BattleTransitionTile{indices:old,palette:[[0;3];4],priority_from_row:None};
        assert!(!paint(&mut fake,Light::Day));
    }
}
