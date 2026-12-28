//! The River Park's original raised brick parterres. Their dormant rose
//! beds already receive powder, but the opaque summer rim stays amber.
//! Frost the exact brick cap/return and separate wooden pool bollards,
//! never the rose or water.
use super::{BattleTransitionTile,Palette,landscape::Light};
fn recipe(block:u16)->Option<[u8;16]>{
    Some(match block{
        0x1c=>[55,56,56,56,71,3,1,3,71,3,3,1,71,3,3,3],
        0x1d=>[56,56,56,56,3,3,1,3,3,1,3,1,1,3,3,3],
        0x1e=>[56,56,56,57,1,3,3,73,3,1,3,73,3,3,1,73],
        0x20=>[71,1,3,1,71,3,1,3,71,3,3,1,71,3,1,3],
        0x22=>[3,3,3,73,1,3,3,73,3,3,3,73,1,3,3,73],
        0x24=>[71,1,3,1,71,3,1,3,71,3,3,3,87,88,88,88],
        0x25=>[3,3,3,3,1,3,1,3,3,1,3,3,88,88,88,88],
        0x26=>[3,3,3,73,1,3,1,73,3,1,3,73,88,88,88,89],
        // Native paired timber bollards beside the public pool crossings.
        0x40=>[35,36,35,36,51,52,51,52,0,22,0,22,6,0,6,0],
        0x43=>[0,22,0,22,6,0,6,0,35,36,35,36,51,52,51,52],
        0x46=>[20,20,20,20,20,20,20,20,35,36,35,36,51,52,51,52],
        0x47=>[35,36,35,36,51,52,51,52,20,20,20,20,20,20,20,20],
        _=>return None,
    })
}
fn indices(glyph:u8)->Option<[u8;64]> {
    Some(match glyph{
        0x37=>*b"0000000003333333330111123013333331333333313323233132121231312101",
        0x38=>*b"0000000033333333011111122333333333333333232323231212121201010101",
        0x39=>*b"0000000033333330011110332333310333333313232323131212131301010313",
        0x47=>*b"3132100031310101313220103131010031321010313101213132101031310100",
        0x49=>*b"1010131301210313101023130001031310101313010103130000131300010313",
        0x57=>*b"3013333332011111322222233322222331333333321311113323122213333333",
        0x58=>*b"3333333301111111122222231222222333333333111311112223122233333333",
        0x59=>*b"3333310301111023122222231222223333333323111312232223223333333331",
        0x23=>*b"0000003300003300000310330031030010303010213031211030301000313000",
        0x24=>*b"3300000000330000330230000031230010131310010313010003131010232300",
        0x33=>*b"0012210103333330311111133111111331222223312222230333333000000000",
        0x34=>*b"0101210003333330311111133111111331222223312222230333333300000000",
        _=>return None,
    }.map(|q|q-b'0'))
}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    name=="MnR04C00R00"&&bank=="mn_river_park"&&role==Some("WALL")&&palette==5&&x<4&&y<4&&indices(glyph).is_some()&&recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light)->bool{
    let Some(mask)=indices(glyph)else{return false;};
    const DAY:Palette=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];
    const NIGHT:Palette=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let morning=DAY.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if tile.indices!=mask||tile.priority_from_row.is_some()||![DAY,NIGHT,morning].iter().any(|p|(0..4).all(|i|!mask.contains(&(i as u8))||tile.palette[i]==p[i])){return false;}
    // The cap becomes clean powder above a damp clay/stone band. Preserve
    // the brick joints and muted exposed warm material on vertical faces.
    tile.palette=light.illuminate(if matches!(glyph,0x23|0x24|0x33|0x34){
        // Bedding powder around the exposed rounded timber. Do not paint
        // the adjacent seasonal WATER/ICE glyphs or obscure the bollard.
        [[232,244,250],[206,189,160],[150,120,103],[84,78,87]]
    }else{[[236,247,254],[207,213,208],[176,150,127],[92,87,92]]});
    true
}
#[cfg(test)]mod tests{use super::*;
    #[test]fn native_parterre_rim_keeps_original_brick_mask_and_wall_role(){
        let mut c=0;
        for b in [0x1c,0x1d,0x1e,0x20,0x22,0x24,0x25,0x26]{let a=recipe(b).unwrap();for i in 0..16{
            let g=a[i];let Some(m)=indices(g)else{continue;};
            assert!(authentic("MnR04C00R00","mn_river_park",b,&a,g,i%4,i/4,Some("WALL"),5));
            assert!(!authentic("MnR04C00R00","mn_river_park",b,&a,g,i%4,i/4,Some("FLOOR"),5));
            assert!(!authentic("MnR04C00R00","mn_river_park",b,&a,g,i%4,i/4,Some("WATER"),5));
            let mut t=BattleTransitionTile{indices:m,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,m);assert!(!paint(&mut t,g,Light::Day));c+=1;
        }}
        assert!(c>=30);
    }
}

#[cfg(test)]
#[test]
fn native_park_bollard_return_keeps_original_round_wood_and_water_separate(){
    for b in [0x40,0x43,0x46,0x47]{let a=recipe(b).unwrap();for i in 0..16{
        let g=a[i];let Some(mask)=indices(g)else{continue;};
        assert!(authentic("MnR04C00R00","mn_river_park",b,&a,g,i%4,i/4,Some("WALL"),5));
        assert!(!authentic("MnR04C00R00","mn_river_park",b,&a,g,i%4,i/4,Some("WATER"),5));
        let mut t=BattleTransitionTile{indices:mask,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};
        assert!(paint(&mut t,g,Light::Day));assert_eq!(t.indices,mask);assert_eq!(t.palette[0],[232,244,250]);assert_ne!(t.palette[0],t.palette[3]);
    }}
}
