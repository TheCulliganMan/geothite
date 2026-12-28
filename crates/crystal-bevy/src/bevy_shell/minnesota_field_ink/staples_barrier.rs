//! Exact Staples depot trackside barrier: powder on the exposed timber shoulders,
 //! retaining the original steel footing, fence gaps and tree backdrop.
use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile,ResolvedRenderSource,landscape::Light};
const RECIPE:[u8;16]=[226,202,226,225,210,209,210,209,193,192,191,209,190,189,188,203];
const MASKS:[(u8,&[u8;64]);6]=[
    (0xc1,b"3333333333113333331233333312333311111111222222223322333333223333"),
    (0xc0,b"3333333311333311123333121233331211111111222222222233332222333322"),
    (0xbf,b"3333333333331133333312333333123311111111222222223333223333332233"),
    (0xbe,b"3310333333123333111111112222222233223333332233333332333333333333"),
    (0xbd,b"1033331012333312111111112222222222333322223333223233333233333333"),
    (0xbc,b"3333103333331233111111112222222233332233333322333333323333333333"),
];
fn original(g:u8)->Option<[u8;64]>{Some(MASKS.iter().find(|(k,_)|*k==g)?.1.map(|i|i-b'0'))}
fn paint(g:u8,tile:&mut BattleTransitionTile,light:Light)->bool{
    if original(g)!=Some(tile.indices)||tile.priority_from_row.is_some(){return false;}
    if matches!(g,0xbf..=0xc1){
        // This source's upper wooden glyphs have no original index 0.
        // Its 3 bright exposed post tops and uninterrupted horizontal rail
        // collect snow; the vertical post and lower wood stay native.
        tile.palette=light.illuminate([[238,246,250],[219,178,146],[152,96,85],[81,57,59]]);
        for row in [1usize,4] {for x in 0..8 {
            if tile.indices[row*8+x]==1{tile.indices[row*8+x]=0;}
        }}
    }else{
        // Below the wooden cap the existing steel is sheltered. Four genuine
        // background holes now reveal the matching packed snow instead of grass.
        tile.palette=light.illuminate([[213,228,239],[135,153,163],[78,94,114],[48,53,72]]);
    }
    true
}
pub(super) struct Art{light:Light}
impl Art{
    pub(super) fn new(source:&ResolvedRenderSource<'_>,tiles:&[BattleTransitionTile],layout:&[u8],snow:bool)->Option<Self>{
        if !snow||source.map.map_name!="MnStaplesRailJunction"||source.tileset.tileset_id!="johto_modern"
        ||source.map.attributes.width!=16||source.map.attributes.height!=10
        ||source.map.blocks.get(3*16+4)!=Some(&0xa0)
        ||layout.get(0xa00..0xa10)!=Some(RECIPE.as_slice())
        ||!tileset_collision_tokens(source.tileset,0xa0)?.iter().map(String::as_str).eq(["WALL";4])
        ||!MASKS.iter().all(|(g,_)|source.tileset.palette_map.get(*g as usize)==Some(&8)
            &&tiles.get(*g as usize).is_some_and(|t|t.priority_from_row.is_none()&&original(*g)==Some(t.indices)))
        {return None;}
        Some(Self{light:Light::for_time(&source.art_key.time_of_day)?})
    }
    pub(super) fn draw(&self,[u,v]:[i32;2],block:u16,g:u8,tile:&mut BattleTransitionTile)->bool{
        if block!=0xa0||!(16..19).contains(&u)||!(14..16).contains(&v)
          ||RECIPE[((v-12)*4+u-16)as usize]!=g{return false;}
        paint(g,tile,self.light)
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn original_barrier_preserves_all_vertical_wood_steel_and_footprint(){
        let mut caps=0; let mut grounds=0;
        for light in [Light::Day,Light::Night]{
            let art=Art{light};
            for (i,&g)in RECIPE.iter().enumerate(){
                let Some(initial)=original(g)else{continue;};
                let mut t=BattleTransitionTile{indices:initial,priority_from_row:None,palette:[[0;3];4]};
                let pos=[16+i as i32%4,12+i as i32/4];
                assert!(art.draw(pos,0xa0,g,&mut t));
                assert!(!art.draw([pos[0],pos[1]-2],0xa0,g,&mut t));
                for (k,(a,b)) in initial.iter().zip(t.indices).enumerate(){
                    if *a!=b{assert!(matches!(g,0xbf..=0xc1)&&matches!(k/8,1|4)&&*a==1&&b==0);caps+=1;}
                    if matches!(g,0xbc..=0xbe)&&b==0{grounds+=1;}
                }
                if matches!(g,0xbc..=0xbe){assert_eq!(t.indices,initial);}
            }
        }
        assert_eq!(caps,64);
        assert_eq!(grounds,8);
    }
}
