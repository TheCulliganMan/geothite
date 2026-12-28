//! Four authentic mossy glacial erratics in the mounted lake maps. Retain its source
//! silhouette and mosaic, but replace the green baked backing and summer
//! mineral cap with actual settled snow. No change to the adjacent forest.
use super::{BattleTransitionTile,landscape::Light,Palette};

const RECIPE:[u8;16]=[0x05,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xcb,0xcc,0xcd,0xce,0xcf,0xd0,0xd1,0xd2];
const GLYPHS:[(u8,&str);10]=[
    (0xc5,"0000000000000000000000000000000033333330222222232111112211111112"),
    (0xc8,"0032111103321111332111113211111121111111111111111111111111111111"),
    (0xc9,"0000010000101111021101111112211111011111111111111111111111111112"),
    (0xca,"1223000012230000002230001122230011122300111223001122223021222230"),
    (0xcb,"0003211100032111003211110032111100332100003321110003323300033322"),
    (0xcc,"1111111112111111211111111111111111121111111222221222221222222222"),
    (0xcd,"1111122112222112211111221111222211222221222111122222222222222222"),
    (0xce,"1222223022122330212223302122233012223330222233302223330033333300"),
    (0xd0,"1222222233322222333333230003333300000030000000000000000000000000"),
    (0xd1,"2222223323333333333333333333330000000000000000300000000000000000"),
];
fn original(glyph:u8)->Option<[u8;64]> {
    let row=GLYPHS.iter().find(|&&(g,_)|g==glyph)?.1.as_bytes();
    Some(std::array::from_fn(|i|row[i]-b'0'))
}
pub(super) fn authentic(map:&str,bank:&str,block:u16,art:&[u8],glyph:u8,u:i32,v:i32,role:Option<&str>,palette:u8)->bool {
    art==RECIPE&&role==Some("WALL")&&palette==8&&original(glyph).is_some()
        &&crystal_core::northstar::leech_erratic::capture(map,bank,u,v,block,
            u.rem_euclid(4)as usize,v.rem_euclid(4)as usize,glyph.into())
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool {
    let Some(original)=original(glyph)else{return false;};
    if tile.indices!=original||tile.priority_from_row.is_some(){return false;}
    let powder=[236,247,254];
    // North-facing upper stone is snow-covered; the lower exposed mineral
    // and its dark edge are the same original boulder shapes.
    let inks:Palette=match glyph {
        0xc5|0xc8=>[powder,[221,234,240],[156,177,188],[59,84,101]],
        0xc9=>[[247,251,254],[223,234,242],[161,182,194],[75,100,118]],
        0xca=>[powder,[175,193,203],[120,143,157],[59,81,100]],
        0xcc|0xcd=>[[233,241,247],[158,177,187],[110,131,145],[61,83,99]],
        _=>[powder,[153,173,183],[102,127,143],[54,77,93]],
    };
    tile.palette=light.illuminate(inks);true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn mounted_itasca_reuses_ten_rock_glyphs_per_exact_site(){
        let mut n=0;
        for [x,y] in crystal_core::northstar::leech_erratic::ITASCA_ORIGINS {
            for (i,&g) in RECIPE.iter().enumerate(){
                let u=x+i as i32%4;let v=y+i as i32/4;
                if original(g).is_none(){continue;}
                assert!(authentic("MnLakeItasca","mn_headwaters",0x86,&RECIPE,g,u,v,Some("WALL"),8));
                assert!(!authentic("MnLakeItasca","mn_headwaters",0x86,&RECIPE,g,u,v,Some("FLOOR"),8));
                assert!(!authentic("MnLakeItasca","mn_headwaters",0x02,&RECIPE,g,u,v,Some("WALL"),8));
                n+=1;
            }
        }
        assert_eq!(n,30);
    }
    #[test]fn exact_island_erratic_reinks_ten_glyphs_without_changing_any_shape(){
        let mut n=0;
        for (i,&g) in RECIPE.iter().enumerate(){
            let u=100+i as i32%4;let v=60+i as i32/4;
            let Some(indices)=original(g)else{
                assert!(!authentic("MnLeechLake","mn_headwaters",0x86,&RECIPE,g,u,v,Some("WALL"),8));continue;
            };
            assert!(authentic("MnLeechLake","mn_headwaters",0x86,&RECIPE,g,u,v,Some("WALL"),8));
            assert!(!authentic("MnLakeItasca","mn_headwaters",0x86,&RECIPE,g,u,v,Some("WALL"),8));
            assert!(!authentic("MnLeechLake","mn_headwaters",0x86,&RECIPE,g,u,v,Some("FLOOR"),8));
            assert!(!authentic("MnLeechLake","mn_headwaters",0x86,&RECIPE,g,u+4,v,Some("WALL"),8));
            for light in [Light::Day,Light::Night,Light::Morning]{
                let mut t=BattleTransitionTile{indices,palette:[[181,255,82],[173,173,173],[107,107,107],[57,57,57]],priority_from_row:None};
                assert!(paint(&mut t,g,light));assert_eq!(t.indices,indices);
                assert!(!t.palette.contains(&[181,255,82]));
            }
            n+=1;
        }
        assert_eq!(n,10);
    }
}
