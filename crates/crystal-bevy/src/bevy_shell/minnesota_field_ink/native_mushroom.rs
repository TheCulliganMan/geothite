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
// The Gunflint alias uses this very same mushroom glyph at c5, but has
// six exact source plots: four on an integrated wall/berry understory and
// two exposed adjacent FLOOR/TALL_GRASS beds. Never replace those roles.
pub(super) fn gunflint_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,pos:[i32;2],palette:u8,roles:&[String])->Option<bool>{
    let [u,v]=pos;
    if name!="MnR12C00R00"||bank!="mn_winter_gunflint"||glyph!=0xc5||palette!=8{return None;}
    let (want,recipe,role,wall)=match (u.div_euclid(4),v.div_euclid(4)){
        (15,7)=>(0x5e,[217,216,217,216,213,212,213,212,197,196,209,208,195,194,205,204],"WALL",true),
        (4,11)|(9,13)=>(0x61,[217,216,215,214,213,212,211,210,197,196,207,206,195,194,203,202],"WALL",true),
        (1,15)=>(0x63,[227,227,227,227,227,227,227,227,197,196,227,227,195,194,227,227],"TALL_GRASS",false),
        (2,15)=>(0x64,[197,196,224,224,195,194,225,225,224,225,225,225,226,225,225,224],"FLOOR",false),
        (28,19)=>(0x69,[217,216,217,216,213,212,213,212,209,208,197,196,205,204,195,194],"WALL",true),
        _=>return None,
    };
    (block==want&&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
        &&roles.iter().map(String::as_str).eq([role;4])).then_some(wall)
}

pub(super) fn paint_gunflint(tile:&mut BattleTransitionTile,light:Light,wall:bool)->bool{
    if tile.indices!=SOURCE.map(|q|q-b'0')||tile.priority_from_row.is_some(){return false;}
    let powder=[236,247,254];
    let expected=if wall {light.illuminate([powder,[251,141,89],[179,56,64],powder])}
        else {match light {
            Light::Night=>[[123,115,198],[141,90,119],[114,34,63],[62,19,54]],
            Light::Day=>[[222,255,222],[255,199,133],[205,76,71],[112,43,60]],
            Light::Morning=>[[231,255,132],[255,199,133],[205,76,71],[112,43,60]],
        }};
    if tile.palette!=expected{return false;}
    if !wall {
        let frost=light.illuminate([powder,[195,224,239],[78,137,145],[35,72,94]]);
        tile.palette[0]=frost[0];tile.palette[3]=frost[3];
    }
    // Only the upper original highlight pixels collect powder; lower red
    // cap ink and all darker undersides remain exact. The wall variant's
    // original snow backing is intentionally unchanged.
    for(x,y)in[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)]{
        let i=y*8+x;if tile.indices[i]==1{tile.indices[i]=0;}
    }
    true
}

// Three exact Shiner Narrows mixed pine plots contain the same original
// mushroom cap as the Johto f7 donor, at its private native eb address.
pub(super) fn shiner_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],palette:u8,roles:&[String])->bool {
    if name!="MnR15C00R00"||bank!="mn_shiner_narrows"||glyph!=0xeb||palette!=8
        ||!roles.iter().map(String::as_str).eq(["WALL";4]){return false;}
    let (expected,recipe)=match (u.div_euclid(4),v.div_euclid(4)) {
        (8,4)=>(0xc5,[252,251,252,240,248,247,248,247,235,234,248,247,233,232,242,241]),
        (2,10)=>(0xcd,[254,253,252,251,250,249,248,247,235,234,248,247,233,232,242,241]),
        (14,12)=>(0xd1,[252,240,252,251,248,247,248,247,235,234,248,247,233,232,242,241]),
        _=>return false,
    };
    block==expected&&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
}
// Northern Route19's original private forest palette carries the same cap
// at 7f. The southern Johto grove now owns a different visible native crown
// composition; never restore raw mushrooms where the clear render has none.
pub(super) fn r19_north_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],palette:u8,roles:&[String])->bool {
    if name!="MnR19C00R00"||bank!="mn_outdoor_johto_stairs"||glyph!=0x7f||palette!=0
        ||!roles.iter().map(String::as_str).eq(["WALL";4]){return false;}
    let(expected,recipe)=match (u.div_euclid(4),v.div_euclid(4)){
        (24,4)=>(0xab,[203,201,203,202,200,159,200,159,127,126,200,159,125,124,158,157]),
        (25,4)=>(0xa9,[203,202,203,201,200,159,200,159,127,126,127,126,125,124,125,124]),
        (29,5)|(26,8)|(22,9)=>(0xaa,[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157]),
        (22,7)=>(0xae,[203,201,203,202,200,159,200,159,127,126,127,126,125,124,125,124]),
        (7,17)=>(0xa8,[203,201,203,202,200,159,200,159,200,159,127,126,158,157,125,124]),
        _=>return false,
    };
    block==expected&&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
}
// Seven real Brainerd woodland cells carry nine visible caps in the
// installed native scene. Two other raw donor plots are obscured by authored
// building elevations and must never be repainted as foreground mushrooms.
pub(super) fn brainerd_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],palette:u8,roles:&[String])->bool {
    if name!="MnBrainerd"||bank!="mn_outdoor_johto_stairs"||glyph!=0x7f||palette!=0
        ||!roles.iter().map(String::as_str).eq(["WALL";4]){return false;}
    let(expected,recipe)=match(u.div_euclid(4),v.div_euclid(4)){
        (18,3)|(14,15)|(20,21)=>(0xaa,[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157]),
        (6,4)=>(0xab,[203,201,203,202,200,159,200,159,127,126,200,159,125,124,158,157]),
        (2,6)|(18,22)=>(0xa9,[203,202,203,201,200,159,200,159,127,126,127,126,125,124,125,124]),
        (8,8)=>(0xa8,[203,201,203,202,200,159,200,159,200,159,127,126,158,157,125,124]),
        _=>return false,
    };
    block==expected&&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
}
// Former Shores uses this exact cap at ee in two visible native
// woodland blocks. The adjacent db recipe's 9d/7f plant is a different
// original species/mask and must stay untouched.
pub(super) fn former_shores_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],palette:u8,roles:&[String])->bool {
    let recipe=[254,253,254,253,250,249,250,249,238,237,246,245,236,235,242,241];
    name=="MnFormerShores"&&bank=="mn_prairie_headwaters"&&block==0xd6&&glyph==0xee&&palette==8
        &&matches!((u.div_euclid(4),v.div_euclid(4)),(6,0)|(3,9))
        &&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
        &&roles.iter().map(String::as_str).eq(["WALL";4])
}

// Mille Lacs exposes fourteen original private e7 cap glyphs in nine
// woodland blocks. The original B1 beneath the observatory door at (8,3)
// was replaced by the public civic building and is deliberately excluded.
pub(super) fn mille_lacs_source(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,[u,v]:[i32;2],palette:u8,roles:&[String])->bool {
    if name!="MnMilleLacs"||bank!="mn_headwaters"||glyph!=0xe7||palette!=8
        ||!roles.iter().map(String::as_str).eq(["WALL";4]){return false;}
    let(expected,recipe)=match (u.div_euclid(4),v.div_euclid(4)){
        (5,4)|(3,9)|(3,17)=>(0xb1,[254,253,254,252,251,250,251,250,231,230,231,230,233,232,233,232]),
        (11,3)|(5,5)|(2,12)|(2,15)=>(0xb2,[254,253,254,252,251,250,251,250,231,230,251,250,233,232,249,248]),
        (1,7)|(4,11)=>(0xb7,[247,246,254,253,245,244,251,250,231,230,231,230,233,232,233,232]),
        _=>return false,
    };
    block==expected&&art==recipe&&recipe[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]==glyph
}
pub(super) fn paint_private_stock(tile:&mut BattleTransitionTile,light:Light)->bool {
    let expected=match light{
        Light::Day=>[[222,255,222],[255,199,133],[205,76,71],[112,43,60]],
        Light::Morning=>[[231,255,132],[255,199,133],[205,76,71],[112,43,60]],
        Light::Night=>[[123,115,198],[173,140,160],[125,78,109],[24,41,82]],
    };
    tile.palette==expected&&paint(tile,light)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn former_shores_two_visible_caps_exclude_different_native_plants(){
        let recipe=[254,253,254,253,250,249,250,249,238,237,246,245,236,235,242,241];
        let other=[254,253,254,253,250,249,250,249,246,245,157,127,242,241,126,125];
        let roles=vec!["WALL".to_owned();4];let mut count=0;
        for (bx,by,b,recipe) in [(6,0,0xd6,recipe),(3,9,0xd6,recipe),(2,3,0xdb,other)] {
            for(i,&g)in recipe.iter().enumerate(){
                let p=[bx*4+i as i32%4,by*4+i as i32/4];
                let found=former_shores_source("MnFormerShores","mn_prairie_headwaters",b,&recipe,g,p,8,&roles);
                assert_eq!(found,b==0xd6&&g==0xee);
                assert!(!former_shores_source("MnFormerShores","johto",b,&recipe,g,p,8,&roles));
                assert!(!former_shores_source("MnFormerShores","mn_prairie_headwaters",b,&recipe,g,p,8,&vec!["FLOOR".to_owned();4]));
                if found{count+=1;}
            }
        }
        assert_eq!(count,2);
}

    #[test]fn mille_lacs_fourteen_caps_exclude_observatory_source_donors(){
        let b1=[254,253,254,252,251,250,251,250,231,230,231,230,233,232,233,232];
        let b2=[254,253,254,252,251,250,251,250,231,230,251,250,233,232,249,248];
        let b7=[247,246,254,253,245,244,251,250,231,230,231,230,233,232,233,232];
        let roles=vec!["WALL".to_owned();4];let mut count=0;
        for(bx,by,b,recipe,visible)in[(5,4,0xb1,b1,true),(3,9,0xb1,b1,true),(3,17,0xb1,b1,true),
            (11,3,0xb2,b2,true),(5,5,0xb2,b2,true),(2,12,0xb2,b2,true),(2,15,0xb2,b2,true),
            (1,7,0xb7,b7,true),(4,11,0xb7,b7,true),(8,3,0xb1,b1,false)] {
            for(i,&g)in recipe.iter().enumerate(){let p=[bx*4+i as i32%4,by*4+i as i32/4];
                let found=mille_lacs_source("MnMilleLacs","mn_headwaters",b,&recipe,g,p,8,&roles);
                assert_eq!(found,visible&&g==0xe7);
                assert!(!mille_lacs_source("MnMilleLacs","johto",b,&recipe,g,p,8,&roles));
                assert!(!mille_lacs_source("MnMilleLacs","mn_headwaters",b,&recipe,g,p,8,&vec!["FLOOR".to_owned();4]));
                if found{count+=1;}
            }
        }
        assert_eq!(count,14);
    }
    #[test]fn nine_brainerd_caps_leave_four_hidden_building_donors_untouched(){
        let aa=[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157];
        let ab=[203,201,203,202,200,159,200,159,127,126,200,159,125,124,158,157];
        let a9=[203,202,203,201,200,159,200,159,127,126,127,126,125,124,125,124];
        let ae=[203,201,203,202,200,159,200,159,127,126,127,126,125,124,125,124];
        let a8=[203,201,203,202,200,159,200,159,200,159,127,126,158,157,125,124];
        let roles=vec!["WALL".to_owned();4];let mut count=0;let mut excluded=0;
        for(x,y,b,recipe,visible)in[(18,3,0xaa,aa,true),(14,15,0xaa,aa,true),(20,21,0xaa,aa,true),(6,4,0xab,ab,true),
            (2,6,0xa9,a9,true),(18,22,0xa9,a9,true),(8,8,0xa8,a8,true),(9,5,0xa9,a9,false),(19,16,0xae,ae,false)] {
            for(i,&g)in recipe.iter().enumerate(){let p=[x*4+i as i32%4,y*4+i as i32/4];
                assert_eq!(brainerd_source("MnBrainerd","mn_outdoor_johto_stairs",b,&recipe,g,p,0,&roles),visible&&g==0x7f);
                assert!(!brainerd_source("MnBrainerd","johto",b,&recipe,g,p,0,&roles));
                if g==0x7f {if visible{count+=1;}else{excluded+=1;}}
            }
        }assert_eq!((count,excluded),(9,4));
    }
    #[test]fn nine_route19_northern_caps_only_retain_real_visible_source(){
        let cases=[(24,4,0xab,[203,201,203,202,200,159,200,159,127,126,200,159,125,124,158,157]),
        (25,4,0xa9,[203,202,203,201,200,159,200,159,127,126,127,126,125,124,125,124]),
        (29,5,0xaa,[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157]),
        (26,8,0xaa,[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157]),
        (22,9,0xaa,[203,202,203,201,200,159,200,159,127,126,200,159,125,124,158,157]),
        (22,7,0xae,[203,201,203,202,200,159,200,159,127,126,127,126,125,124,125,124]),
        (7,17,0xa8,[203,201,203,202,200,159,200,159,200,159,127,126,158,157,125,124])];
        let roles=vec!["WALL".to_owned();4];let mut count=0;
        for(x,y,b,recipe)in cases{for(i,&g)in recipe.iter().enumerate(){let p=[x*4+i as i32%4,y*4+i as i32/4];
            assert_eq!(r19_north_source("MnR19C00R00","mn_outdoor_johto_stairs",b,&recipe,g,p,0,&roles),g==0x7f);
            assert!(!r19_north_source("MnR19C00R01","johto",b,&recipe,g,p,0,&roles));
            if g==0x7f{count+=1;}
        }}assert_eq!(count,9);
    }
    #[test]fn three_shiner_caps_preserve_native_source(){
        let cases=[(8,4,0xc5,[252,251,252,240,248,247,248,247,235,234,248,247,233,232,242,241]),
        (2,10,0xcd,[254,253,252,251,250,249,248,247,235,234,248,247,233,232,242,241]),
        (14,12,0xd1,[252,240,252,251,248,247,248,247,235,234,248,247,233,232,242,241])];
        let roles=vec!["WALL".to_owned();4];
        for (x,y,b,recipe) in cases {
            let p=[x*4,y*4+2];
            assert!(shiner_source("MnR15C00R00","mn_shiner_narrows",b,&recipe,0xeb,p,8,&roles));
            assert!(!shiner_source("MnR15C00R00","mn_shiner_narrows",b,&recipe,0xeb,[p[0]+1,p[1]],8,&roles));
            assert!(!shiner_source("MnR15C00R00","mn_shiner_narrows",b,&recipe,0xeb,p,8,&vec!["FLOOR".to_owned();4]));
            for (light,palette) in [(Light::Day,[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]),(Light::Night,[[123,115,198],[173,140,160],[125,78,109],[24,41,82]])] {
                let indices=SOURCE.map(|q|q-b'0');let mut tile=BattleTransitionTile{indices,palette,priority_from_row:None};
                assert!(paint_private_stock(&mut tile,light));assert_eq!(tile.palette[1..3],palette[1..3]);
                for i in 0..64{if indices[i]>=2{assert_eq!(tile.indices[i],indices[i]);}}
                assert!(tile.indices.iter().filter(|&&i|i==0).count()>=8);
            }
        }
    }
    #[test]fn six_gunflint_mushrooms_keep_source_roles_and_snow_only_top_highlights(){
        let cases=[
            (15,7,0x5e,[217,216,217,216,213,212,213,212,197,196,209,208,195,194,205,204],"WALL",true,8),
            (4,11,0x61,[217,216,215,214,213,212,211,210,197,196,207,206,195,194,203,202],"WALL",true,8),
            (9,13,0x61,[217,216,215,214,213,212,211,210,197,196,207,206,195,194,203,202],"WALL",true,8),
            (1,15,0x63,[227,227,227,227,227,227,227,227,197,196,227,227,195,194,227,227],"TALL_GRASS",false,8),
            (2,15,0x64,[197,196,224,224,195,194,225,225,224,225,225,225,226,225,225,224],"FLOOR",false,0),
            (28,19,0x69,[217,216,217,216,213,212,213,212,209,208,197,196,205,204,195,194],"WALL",true,10),
        ];
        for(x,y,b,recipe,role,wall,i)in cases{
            let p=[x*4+i%4,y*4+i/4];let roles=vec![role.to_owned();4];
            assert_eq!(gunflint_source("MnR12C00R00","mn_winter_gunflint",b,&recipe,0xc5,p,8,&roles),Some(wall));
            assert!(gunflint_source("MnR12C00R00","mn_winter_gunflint",b,&recipe,0xc5,[p[0]+1,p[1]],8,&roles).is_none());
            assert!(gunflint_source("MnR12C00R00","mn_winter_gunflint",b,&recipe,0xc5,p,8,&vec!["WATER".to_owned();4]).is_none());
            for light in [Light::Day,Light::Night] {
                let palette=if wall{light.illuminate([[236,247,254],[251,141,89],[179,56,64],[236,247,254]])}
                    else if matches!(light,Light::Night){[[123,115,198],[141,90,119],[114,34,63],[62,19,54]]}
                    else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
                let old=SOURCE.map(|q|q-b'0');let mut tile=BattleTransitionTile{indices:old,palette,priority_from_row:None};
                assert!(paint_gunflint(&mut tile,light,wall));
                assert_eq!(tile.palette[1..3],palette[1..3]);if wall{assert_eq!(tile.palette[3],palette[3]);}
                for i in 0..64{if old[i]>=2{assert_eq!(tile.indices[i],old[i]);}}
                assert!(tile.indices.iter().filter(|&&n|n==0).count()>=8);
            }
        }
    }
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
