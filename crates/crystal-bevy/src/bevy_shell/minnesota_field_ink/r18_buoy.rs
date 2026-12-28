//! Exact decorative half of the native Route18 lake's BUOY stone bank.
//! BUOY stays BUOY; this changes only its winter stone/water pixels.
use super::{BattleTransitionTile,landscape::Light,dynamic_ice,winter};
const RECIPE:[u8;16]=[61,20,20,20,61,20,20,20,61,20,20,20,61,20,20,20];
const fn stone_pattern()->[u8;64] {
    let rows=["20202122","12021212","12202122","12220221","11212121","12121221","12212122","22121212"];
    let mut out=[0;64];let mut y=0;while y<8{let mut x=0;while x<8{out[y*8+x]=rows[y].as_bytes()[x]-b'0'+1;x+=1;}y+=1;}out
}
const STONE:[u8;64]=stone_pattern();
pub(super) fn authentic(map:&str,bank:&str,layout:&[u8],palette:&[u8],block:u16,glyph:u8,x:usize,y:usize)->bool {
    matches!(map,"MnR18C00R00"|"MnR18C01R00") && bank=="mn_r18_shore" && block==0x8a && x<2 && y<4
        && layout.get(0x8a0..0x8b0)==Some(RECIPE.as_slice()) && RECIPE[y*4+x]==glyph
        && palette.get(0x14)==Some(&3) && palette.get(0x3d)==Some(&5)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,[u,v]:[i32;2],time:&str,[cx,cy]:[i32;2])->bool {
    if tile.priority_from_row.is_some(){return false;}
    let Some(light)=Light::for_time(time) else{return false;};
    if glyph==0x3d {
        let day:[[u8;3];3]=[[222,165,82],[173,107,66],[82,57,57]];
        let night=[[99,74,123],[66,33,41],[0,0,0]];
        let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
        if tile.indices!=STONE || ![day,night,morning].iter().any(|p|tile.palette[1..]==p[..]){return false;}
        tile.palette=light.illuminate(winter::ROCK);return true;
    }
    if glyph!=0x14{return false;}
    let night=time=="night"||time=="nite";
    tile.palette=dynamic_ice::palette(night);
    for i in 0..64 {let x=i as i32%8;let y=i as i32/8;let gx=(u+cx)*8+x;let gy=(v+cy)*8+y;
        // Real ice world phase continues the fracture field right across
        // this visible narrow strip; a rough frost lip meets solid stone.
        tile.indices[i]=if x==0 || x==1 && gy.rem_euclid(11)<6{1}else{dynamic_ice::ink(gx,gy)};
    }true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_buoy_recipe_owns_stone_and_decorative_water_not_its_collision() {
        let mut layout=vec![0;0x8b0];layout[0x8a0..0x8b0].copy_from_slice(&RECIPE);
        let mut palette=[0;256];palette[0x14]=3;palette[0x3d]=5;
        assert!(authentic("MnR18C00R00","mn_r18_shore",&layout,&palette,0x8a,0x3d,0,0));
        assert!(authentic("MnR18C00R00","mn_r18_shore",&layout,&palette,0x8a,0x14,1,0));
        assert!(!authentic("MnR18C00R00","mn_r18_shore",&layout,&palette,0x8a,0x14,2,0));
        assert!(!authentic("MnMilleLacs","mn_r18_shore",&layout,&palette,0x8a,0x14,1,0));
        layout[0x8a0]=0x14;assert!(!authentic("MnR18C00R00","mn_r18_shore",&layout,&palette,0x8a,0x14,1,0));
        let mut rock=BattleTransitionTile{priority_from_row:None,indices:STONE,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]};
        assert!(paint(&mut rock,0x3d,[36,40],"day",[0,0]));assert_eq!(rock.indices,STONE);
        let mut water=rock.clone();assert!(paint(&mut water,0x14,[37,40],"day",[0,0]));assert_eq!(water.palette,dynamic_ice::palette(false));
        assert!(water.indices.iter().any(|&q|q==0));assert!((0..8).all(|y|water.indices[y*8]==1));
    }
}
