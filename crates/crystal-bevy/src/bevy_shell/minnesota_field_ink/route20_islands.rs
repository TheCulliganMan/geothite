//! Source-complete Route 20 rock islands: two related but distinct local materials.
use super::{BattleTransitionTile,ResolvedRenderSource,landscape::Light};
use super::super::tileset_collision_tokens;
use crystal_render_api::route20_islands::{self as art,Island};
pub(super) struct Art<'a> {map:&'a str,snow:bool,light:Light}
impl<'a> Art<'a> {
    pub(super) fn new(source:&ResolvedRenderSource<'a>,layout:&[u8],snow:bool)->Option<Self>{
        let map=source.map.map_name.as_str();
        art::island(map)?;
        if (source.map.attributes.width,source.map.attributes.height)!=(32,24){return None;}
        let light=Light::for_time(&source.art_key.time_of_day)?;
        let mut verified=0;
        for z in 0..96 {for x in 0..128 {
            let Some(p)=art::phase(map,[x,z]) else{continue;};
            let i=(z.rem_euclid(4)*4+x.rem_euclid(4)) as usize;
            let q=i/8*2+i%4/2;
            if p.raw_bank!=source.tileset.tileset_id
                || source.map.blocks.get((z/4*32+x/4) as usize)!=Some(&p.block)
                || layout.get(usize::from(p.block)*16+i)!=Some(&p.glyph)
                || !tileset_collision_tokens(source.tileset,p.block).is_some_and(|r|r.get(q).map(String::as_str)==Some(p.role)) {
                return None;
            }
            verified+=1;
        }}
        (verified==272).then_some(Self{map,snow,light})
    }
    pub(super) fn draw(&self,[x,z]:[i32;2],block:u16,glyph:u8,t:&mut BattleTransitionTile)->bool {
        let Some(p)=art::phase(self.map,[x,z]) else{return false;};
        if (p.block,p.glyph)!=(block,glyph){return false;}
        if p.floor {
            if t.priority_from_row.is_some(){return false;}
            t.indices=std::array::from_fn(|i|{
                art::ink_index(art::top_ink(p.island,[x*8+i as i32%8,z*8+i as i32/8]))
            });
            t.palette=self.light.illuminate(art::palette(p.island,self.snow));
        } else {
            // Only replace mineral pigments, never the original cliff-edge,
            // vertical gap or priority silhouette. Snow still coats the tops;
            // the shaded visible rock face retains the island's own geology.
            let face=match (p.island,self.snow) {
                (Island::WestGranite,false)=>[[204,183,138],[173,146,104],[121,99,76],[64,55,48]],
                (Island::EastSlate,false)=>[[181,193,194],[131,145,153],[79,96,113],[41,56,72]],
                (Island::WestGranite,true)=>[[215,231,236],[171,185,183],[123,141,148],[75,91,105]],
                (Island::EastSlate,true)=>[[194,218,232],[154,182,201],[95,129,157],[52,77,103]],
            };
            let target=self.light.illuminate(face);
            for (old,new) in t.palette.iter_mut().zip(target) {
                for k in 0..3 {old[k]=((u16::from(old[k])+3*u16::from(new[k]))/4) as u8;}
            }
        }
        true
    }
}
