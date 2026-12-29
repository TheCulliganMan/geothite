 //! Native lakeside scree on the original Route 13 south trail.
 //! Keep actual mineral shapes and walkable FLOOR, never the frozen lake.
use super::{BattleTransitionTile,Palette,landscape::Light};

fn recipe(block:u16)->Option<[u8;16]> {
    Some(match block {
        0x8c=>[224,225,224,224,225,224,225,225,224,225,225,225,226,225,225,223],
        0x8d=>[224,225,224,224,225,222,221,220,224,219,218,217,226,225,225,216],
        _=>return None,
    })
}
fn original(glyph:u8)->Option<[u8;64]> {
    Some(match glyph{
        0xd8=>*b"0000000000000000000222000020112002011120001222200002330000000000",
        0xd9=>*b"2222000011222200222230003333000000000000000000000000000000000000",
        0xda=>*b"1100111211112222222211221112222222223333033300000000000000000000",
        0xdb=>*b"0222222203222111003211120003332200000033000000000000000000000000",
        0xdc=>*b"0000000000000000200000001220000022200000222200002212000012220000",
        0xdd=>*b"0000000000000000000000220022220122100011000111221112221122211001",
        0xde=>*b"0000000000000000000000000000000000000002000002210002211100221112",
        0xdf=>*b"0000000000000000001200000212000000220010000002200000000000000000",
        _=>return None,
    }.map(|v|v-b'0'))
}
pub(super) fn authentic(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],glyph:u8,roles:&[String],palette:u8)->bool {
    let expected=match (u.div_euclid(4),v.div_euclid(4)) {
        (23,5)|(26,6)|(27,9)|(24|25,10)=>0x8c,
        (27,7)=>0x8d,
        _=>return false,
    };
    let i=(v.rem_euclid(4)*4+u.rem_euclid(4))as usize;
    // The current late-route trail materializer overlays only the two upper
    // quadrants at (24,10)/(25,10) with native path glyph06. Its new metatile
    // number is dynamically allocated; authenticate the complete generated
    // recipe rather than guessing the old 8c ID or changing any path ink.
    const TRAIL_SCALED:[u8;16]=[6,6,6,6,6,6,6,6,224,225,225,225,226,225,225,223];
    let installed=block==expected && recipe(block).is_some_and(|r|r==art&&r[i]==glyph)
        || matches!((u.div_euclid(4),v.div_euclid(4)),(24|25,10))
            && art==TRAIL_SCALED && TRAIL_SCALED[i]==glyph;
    map=="MnR13C00R02" && bank=="mn_winter_north_shore" && installed
        && roles.iter().map(String::as_str).eq(["FLOOR";4]) && palette==8 && original(glyph).is_some()
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(indices)=original(glyph)else{return false;};
    const DAY:Palette=[[222,255,222],[173,173,173],[107,107,107],[57,57,57]];
    const NIGHT:Palette=[[123,115,198],[90,90,156],[57,57,99],[0;3]];
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if tile.indices!=indices || tile.priority_from_row.is_some()
       || ![DAY,NIGHT,morning].iter().any(|p|(0..4).all(|i|!indices.contains(&(i as u8))||tile.palette[i]==p[i]))
    {return false;}
    // Fresh powder continues around the small stones. The existing light
    // faces collect snow, while lower mineral strata and the original
    // darkest silhouette remain visible rather than becoming white blobs.
    tile.palette=light.illuminate([[236,247,254],[222,238,245],[129,148,162],[57,73,91]]);
    true
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn actual_scree_retains_every_original_rock_ink_and_floor_role() {
        let roles=["FLOOR";4].map(str::to_owned);
        let mut accepted=0;
        for (bx,by,b) in [(23,5,0x8c),(26,6,0x8c),(27,9,0x8c),(24,10,0x8c),(25,10,0x8c),(27,7,0x8d)] {
            let a=recipe(b).unwrap();
            for i in 0..16 {
                let g=a[i];let Some(indices)=original(g)else{continue;};
                let p=[bx*4+i as i32%4,by*4+i as i32/4];
                assert!(authentic("MnR13C00R02","mn_winter_north_shore",p,b,&a,g,&roles,8));
                assert!(!authentic("MnR13C00R02","mn_winter_north_shore",p,b,&a,g,&["WATER";4].map(str::to_owned),8));
                assert!(!authentic("MnR13C00R01","mn_winter_north_shore",p,b,&a,g,&roles,8));
                let mut t=BattleTransitionTile{indices,priority_from_row:None,palette:[[222,255,222],[173,173,173],[107,107,107],[57,57,57]]};
                assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,indices);
                assert!(!paint(&mut t,g,Light::Day));accepted+=1;
            }
        }
        assert_eq!(accepted,12);
        let trail=[6,6,6,6,6,6,6,6,224,225,225,225,226,225,225,223];
        for bx in [24,25] {
            let p=[bx*4+3,10*4+3];
            assert!(authentic("MnR13C00R02","mn_winter_north_shore",p,0xef,&trail,0xdf,&roles,8));
            assert!(!authentic("MnR13C00R02","mn_winter_north_shore",[p[0],p[1]-3],0xef,&trail,6,&roles,8));
            let mut bad=trail;bad[0]=7;
            assert!(!authentic("MnR13C00R02","mn_winter_north_shore",p,0xef,&bad,0xdf,&roles,8));
        }
    }
}
