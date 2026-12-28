//! Exact native Route 15 round hardwood halves. The released clear art and
//! the neighboring evergreen, logs, bridges, and root fragments stay native.
use crystal_core::northstar::tree_seasons::shiner;
use crate::bevy_shell::{BattleTransitionTile,ResolvedRenderSource,tileset_collision_tokens};
use super::landscape::Light;

pub(super) struct Art<'a> { blocks:&'a [u16],layout:&'a [u8],verified:Vec<bool>,width:usize,light:Light }
impl<'a> Art<'a> {
    pub(super) fn new(source:&ResolvedRenderSource<'a>,layout:&'a [u8],snow:bool)->Option<Self> {
        let name=source.map.map_name.as_str();let bank=source.tileset.tileset_id.as_str();
        if !snow || name!="MnR15C00R00" || bank!="mn_shiner_narrows" {return None;}
        let light=Light::for_time(source.art_key.time_of_day.as_str())?;
        let verified=layout.as_chunks::<16>().0.iter().enumerate().map(|(i,art)|{
            shiner::exact_recipe(bank,i as u16,art) && tileset_collision_tokens(source.tileset,i as u16)
                .is_some_and(|roles|roles.iter().map(String::as_str).eq(["WALL";4]))
        }).collect();
        Some(Self{blocks:&source.map.blocks,layout,verified,width:usize::from(source.map.attributes.width),light})
    }
    pub(super) fn draw(&self,[x,y]:[i32;2],block:u16,glyph:u8,t:&mut BattleTransitionTile)->bool {
        if x<0 || y<0 || x as usize/4>=self.width || x%4>=2 {return false;}
        let bx=x as usize/4;let by=y as usize/4;
        if self.blocks.get(by*self.width+bx)!=Some(&block) || !self.verified.get(block as usize).copied().unwrap_or(false)
            || self.layout.get(block as usize*16+(y%4*4+x%4) as usize)!=Some(&glyph) {return false;}
        let Some(h)=shiner::half_at("MnR15C00R00",x/4*4,y/4*4) else{return false;};
        if !h.hardwood || h.raw_block!=block {return false;}
        let top=if h.short{1}else{0};let row=y%4;
        // The original low root/brush glyphs and the upper fragment of an
        // offset crown are not the broad leaves; retain those authored pixels.
        if row<top || row==3 {return false;}
        let height=if h.short{16}else{24};let woody=branches(height);
        for py in 0..8 {for px in 0..8 {
            t.indices[py*8+px]=woody[((row-top) as usize*8+py)*16+(x%4) as usize*8+px];
        }}
        t.palette=self.light.illuminate([[236,247,254],[185,218,231],[92,127,142],[40,74,91]]);
        true // preserve original priority metadata and collision
    }
}
fn branches(height:i32)->[u8;24*16] {
    let mut pixels=[0;24*16];
    let sy=|y:i32|(y*(height-1)+11)/23;
    // Draw rooted branching oak silhouette at the donor's actual height.
    // The clear source crown is round, not a conifer; the winter tree has
    // an ascending fork, off-center trunk, and a few fine outward twigs.
    fn line(p:&mut [u8;24*16],a:(i32,i32),b:(i32,i32),ink:u8) {
        let (mut x,mut y)=a;let (tx,ty)=b;
        let dx=(tx-x).abs();let sx=if x<tx{1}else{-1};
        let dy=-(ty-y).abs();let sy=if y<ty{1}else{-1};let mut err=dx+dy;
        loop {p[y as usize*16+x as usize]=ink;if (x,y)==b{break;}
            let e=2*err;if e>=dy{err+=dy;x+=sx;}if e<=dx{err+=dx;y+=sy;}}
    }
    let mut stroke=|a:(i32,i32),b:(i32,i32),ink| line(&mut pixels,(a.0,sy(a.1)),(b.0,sy(b.1)),ink);
    // Same fixed bottom center as the actual native full half-crown.
    for (a,b) in [((7,23),(7,14)),((8,23),(8,14)),((7,14),(8,8)),((8,8),(7,1)),
        ((7,16),(4,11)),((4,11),(2,8)),((4,11),(3,5)),((4,11),(5,7)),
        ((8,13),(11,8)),((11,8),(14,5)),((11,8),(11,3)),((11,8),(13,9)),
        ((8,8),(5,4)),((5,4),(4,1)),((8,8),(9,3)),((9,3),(10,1)),
        ((7,15),(3,14)),((3,14),(1,11)),((8,16),(12,13)),((12,13),(14,11))] {stroke(a,b,3);}
    stroke((8,23),(8,17),2);
    // Frost on short upward-facing bark ledges, not hanging leaf blobs.
    for (x,y) in [(4,10),(11,7),(5,3),(3,13),(12,12)] {pixels[sy(y) as usize*16+x as usize]=1;}
    pixels
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_full_hardwood_source_never_repaints_the_neighbor_or_root() {
        let (x,y)=(0..72).step_by(4).flat_map(|y|(0..128).step_by(4).map(move |x|(x,y)))
            .find(|&(x,y)|shiner::half_at("MnR15C00R00",x,y).is_some_and(|h|h.raw_block==0xbb)).unwrap();
        let mut blocks=vec![0;32*18];blocks[(y/4*32+x/4) as usize]=0xbb;
        let mut layout=vec![0;0xbc*16];layout[0xbb*16..0xbc*16].copy_from_slice(&[0xfe,0xfd,0xfc,0xfb,0xfa,0xf9,0xf8,0xf7,0xf6,0xf5,0xf8,0xf7,0xf4,0xf3,0xf2,0xf1]);
        let mut verified=vec![false;0xbc];verified[0xbb]=true;
        let art=Art{blocks:&blocks,layout:&layout,verified,width:32,light:Light::Day};
        let mut tile=BattleTransitionTile{indices:[1;64],palette:[[0;3];4],priority_from_row:Some(3)};
        assert!(art.draw([x,y],0xbb,0xfe,&mut tile));assert_eq!(tile.priority_from_row,Some(3));
        let before=tile.clone();
        assert!(!art.draw([x+2,y],0xbb,0xfc,&mut tile));
        assert!(!art.draw([x,y+3],0xbb,0xf4,&mut tile));
        assert!(!art.draw([x,y],0xbb,0xfa,&mut tile));
        assert_eq!(tile.indices,before.indices);assert_eq!(tile.palette,before.palette);
    }
    #[test]
    fn leafless_ink_is_a_real_connected_tree_in_both_native_height_phases() {
        for h in [16,24] {
            let p=branches(h);assert_eq!(p[(h as usize-1)*16+7],3);assert_ne!(p[(h as usize-1)*16+8],0);
            assert!(p[..h as usize*16].iter().filter(|&&v|v==3).count()>17);
            assert!(p[..h as usize*16].iter().filter(|&&v|v==0).count()>140);
            assert!(p[h as usize*16..].iter().all(|v|*v==0));
            assert!(p[..16*3].iter().any(|&v|v==3));
            let mut visited=std::collections::BTreeSet::new();let mut queue=vec![(7,h-1)];
            while let Some((x,y))=queue.pop() {
                if !visited.insert((x,y)){continue;}
                for dy in -1..=1 {for dx in -1..=1 {
                    let (nx,ny)=(x+dx,y+dy);
                    if (0..16).contains(&nx)&&(0..h).contains(&ny)&&p[(ny*16+nx) as usize]!=0&&!visited.contains(&(nx,ny)) {queue.push((nx,ny));}
                }}
            }
            assert_eq!(visited.len(),p.iter().filter(|&&v|v!=0).count());
        }
    }
}
