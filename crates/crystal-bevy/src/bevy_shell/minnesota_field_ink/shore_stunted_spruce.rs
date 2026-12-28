 //! Five small native spruce crowns on the North Shore cliff routes.
 //! The old special cold palette was static even in July and at night.
 //! Keep the original evergreen geometry and four complete unique glyphs.
use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile,Palette,ResolvedRenderSource,landscape::Light};
const NINE_E:[u8;16]=[247,246,247,246,245,244,225,224,243,242,207,206,241,240,205,204];
const C6:[u8;16]=[254,253,254,252,251,250,225,224,251,250,207,206,249,248,205,204];
const GLYPHS:[u8;4]=[0xcf,0xce,0xcd,0xcc];
fn site(map:&str)->Option<(usize,usize,u16)>{
    Some(match map{
        "MnDevilsKettle"=>(16,13,0x9e),
        "MnR11C00R00"=>(12,3,0x9e),
        "MnR11C00R01"=>(9,4,0x9e),
        "MnR11C00R02"=>(26,21,0xc6),
        "MnR11C00R03"=>(23,10,0x9e),
        _=>return None,
    })
}
fn original(g:u8)->Option<[u8;64]>{
    Some(match g {
        0xcf=>*b"3333222233333333333330003333011133331111333321123333322233300000",
        0xce=>*b"2223333333333333000003331111223312222233222222332222233300003333",
        0xcd=>*b"3301111130111111311111113211111232211222332222223222222233333333",
        0xcc=>*b"1111233311122233122222232222222322222223222222332222222333333333",
        _=>return None,
    }.map(|v|v-b'0'))
}
fn recipe(block:u16)->Option<[u8;16]>{Some(match block{0x9e=>NINE_E,0xc6=>C6,_=>return None})}
fn palette(light:Light,snow:bool)->Palette{
    // These are the actual palette samples of the adjacent source spruce,
    // not a new pine substitution. In summer its original tier silhouette
    // returns to green; in snow the same tier tops accumulate white powder.
    light.illuminate(if snow{
        [[236,247,254],[195,224,239],[78,137,145],[35,72,94]]
    }else{
        [[181,239,132],[148,207,110],[52,142,92],[24,78,64]]
    })
}
pub(super) struct Art{bx:usize,by:usize,block:u16,light:Light,snow:bool}
impl Art{
    pub(super) fn new(source:&ResolvedRenderSource<'_>,tiles:&[BattleTransitionTile],layout:&[u8],snow:bool)->Option<Self>{
        if source.tileset.tileset_id!="mn_north_shore" {return None;}
        let (bx,by,block)=site(&source.map.map_name)?;
        let (w,h)=(usize::from(source.map.attributes.width),usize::from(source.map.attributes.height));
        if bx>=w || by>=h || source.map.blocks.get(by*w+bx)!=Some(&block)
           || layout.get(usize::from(block)*16..usize::from(block)*16+16)!=Some(recipe(block)?.as_slice())
           || !tileset_collision_tokens(source.tileset,block)?.iter().map(String::as_str).eq(["WALL";4])
           || !GLYPHS.iter().all(|&g|source.tileset.palette_map.get(g as usize)==Some(&8)
               && tiles.get(g as usize).is_some_and(|t|t.priority_from_row.is_none()&&original(g)==Some(t.indices)))
        {return None;}
        Some(Self{bx,by,block,light:Light::for_time(&source.art_key.time_of_day)?,snow})
    }
    pub(super) fn draw(&self,[u,v]:[i32;2],block:u16,g:u8,t:&mut BattleTransitionTile)->bool{
        if u<0||v<0||u.div_euclid(4) as usize!=self.bx||v.div_euclid(4) as usize!=self.by||block!=self.block
            ||u.rem_euclid(4)<2||v.rem_euclid(4)<2|| recipe(block).is_none_or(|r|r[(v.rem_euclid(4)*4+u.rem_euclid(4))as usize]!=g)
            || original(g)!=Some(t.indices)||t.priority_from_row.is_some(){return false;}
        t.palette=palette(self.light,self.snow);
        true
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn same_native_small_spruce_indices_and_ground_anchor_across_four_climates(){
        for name in ["MnDevilsKettle","MnR11C00R00","MnR11C00R01","MnR11C00R02","MnR11C00R03"]{
            let(bx,by,block)=site(name).unwrap();let a=recipe(block).unwrap();
            for (light,snow) in [(Light::Day,false),(Light::Night,false),(Light::Day,true),(Light::Night,true)]{
                let art=Art{bx,by,block,light,snow};
                for(i,&g)in a.iter().enumerate(){
                    let Some(indices)=original(g)else{continue;};
                    let p=[bx as i32*4+i as i32%4,by as i32*4+i as i32/4];
                    let mut tile=BattleTransitionTile{indices,priority_from_row:None,palette:[[0;3];4]};
                    assert!(art.draw(p,block,g,&mut tile));assert_eq!(tile.indices,indices);assert_eq!(tile.palette,palette(light,snow));
                    assert!(!art.draw([p[0]-2,p[1]],block,g,&mut tile));
                }
            }
        }
        assert_ne!(palette(Light::Day,false),palette(Light::Day,true));
        assert_ne!(palette(Light::Night,false),palette(Light::Night,true));
    }
}
