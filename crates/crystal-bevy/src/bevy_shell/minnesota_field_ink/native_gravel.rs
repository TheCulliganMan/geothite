 //! Needle Camp and Pine Country gravel contain two native speckled
 //! variants whose summer sand survives inside the snowy gravel path.
//! Boundary Preserve uses the byte-identical alias in three sections.
use super::{BattleTransitionTile, Palette, landscape::Light};

fn recipe(block: u16) -> Option<[u8;16]> {
    Some(match block {
        0xcf => [60,229,228,229,229,229,229,229,229,227,229,229,229,229,60,229],
        0xd1 => [229,60,229,229,229,229,229,227,229,229,60,229,228,229,229,229],
        0xd2 => [229,229,60,229,229,228,229,229,60,229,229,227,229,229,229,60],
        0xe7 => [195,60,195,195,195,195,195,195,195,195,60,195,159,195,195,195],
        0xe8 => [195,195,60,195,195,159,195,195,60,195,195,195,195,195,195,60],
        0xe9 => [60,195,159,195,195,195,195,195,195,195,195,195,195,195,60,195],
        _ => return None,
    })
}
fn original(glyph:u8) -> Option<[u8;64]> {
    Some(match glyph {
        0xe3 => *b"1112111111111111111110111111122111111111101111111121111111111111",
        0xe4 | 0x9f => *b"1111111111111111111001111101121111222111111111111111121111111111",
        _ => return None,
    }.map(|n|n-b'0'))
}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,roles:&[String],palette:u8)->bool {
    let authorized= (matches!(name,"MnR06C00R01"|"MnR07C00R01") && bank=="mn_headwaters" && matches!(block,0xcf|0xd1|0xd2) && matches!(glyph,0xe3|0xe4))
        || (matches!(name,"MnBoundarySafariC00R01"|"MnBoundarySafariC01R00"|"MnBoundarySafariC01R01") && bank=="mn_boundary_safari" && matches!(block,0xe7..=0xe9) && glyph==0x9f);
    authorized && roles.iter().map(String::as_str).eq(["FLOOR";4])
        && palette==13 && x<4 && y<4 && original(glyph).is_some()
        && recipe(block).is_some_and(|r|r==art && r[y*4+x]==glyph)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(indices)=original(glyph)else{return false;};
    const DAY:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];
    const NIGHT:Palette=[[123,115,198],[99,74,123],[66,33,41],[33,24,41]];
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if tile.indices!=indices || tile.priority_from_row.is_some() ||
        ![DAY,NIGHT,morning].iter().any(|p|(0..4).all(|i|!indices.contains(&(i as u8)) || tile.palette[i]==p[i])) {
        return false;
    }
    // Match the physically adjacent native e5 gravel ramp: actual day
    // [192,199,197]/[153,164,177], and actual night [91,98,178]/[71,79,147].
    // Highlights are frosted grains, not large new flat white patches.
    const SNOW:Palette=[[228,237,238],[192,199,197],[153,164,177],[99,115,133]];
    tile.palette=match light {
        Light::Day=>SNOW,
        Light::Night=>[[114,126,205],[91,98,178],[71,79,147],[43,56,112]],
        Light::Morning=>light.illuminate(SNOW),
    };
    true
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn exact_preserve_alias_requires_native_bank_and_complete_floor_recipe() {
        for b in [0xe7,0xe8,0xe9] {
            let a=recipe(b).unwrap(); let i=a.iter().position(|&g|g==0x9f).unwrap();
            let roles=["FLOOR";4].map(str::to_owned);
            for map in ["MnBoundarySafariC00R01","MnBoundarySafariC01R00","MnBoundarySafariC01R01"] {
                assert!(authentic(map,"mn_boundary_safari",b,&a,0x9f,i%4,i/4,&roles,13));
                assert!(!authentic(map,"mn_headwaters",b,&a,0x9f,i%4,i/4,&roles,13));
            }
            assert!(!authentic("MnBoundaryWaters","mn_boundary_safari",b,&a,0x9f,i%4,i/4,&roles,13));
            assert_eq!(original(0x9f),original(0xe4));
        }
    }
    #[test] fn authentic_gravel_preserves_native_fleck_shapes_and_matches_snow_neighbors() {
        for b in [0xcf,0xd1,0xd2] {
            let art=recipe(b).unwrap();
            let roles=["FLOOR";4].map(str::to_owned);
            for (i,&g) in art.iter().enumerate(){
                let Some(indices)=original(g)else{continue;};
                for map in ["MnR06C00R01","MnR07C00R01"]{
                    assert!(authentic(map,"mn_headwaters",b,&art,g,i%4,i/4,&roles,13));
                }
                assert!(!authentic("MnLeechLake","mn_headwaters",b,&art,g,i%4,i/4,&roles,13));
                assert!(!authentic("MnR07C00R01","mn_headwaters",b,&art,g,i%4,i/4,&["WATER";4].map(str::to_owned),13));
                for (light,palette,expected) in [
                   (Light::Day,[[255,222,148],[222,165,82],[173,107,66],[0;3]],[[192,199,197],[153,164,177]]),
                   (Light::Night,[[123,115,198],[99,74,123],[66,33,41],[0;3]],[[91,98,178],[71,79,147]])
                ] {
                    let mut t=BattleTransitionTile{indices,palette,priority_from_row:None};
                    assert!(paint(&mut t,g,light));
                    assert_eq!(t.indices,indices);
                    assert_eq!([t.palette[1],t.palette[2]],expected);
                    assert!(!paint(&mut t,g,light));
                }
            }
        }
    }
}
