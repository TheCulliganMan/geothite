//! One source-anchored woodland painter across the actual Route 2/Rochester
//! connection. Species remain native to each side. No path or other source
//! role can acquire a tree. At the outer band the original anchor recipe
//! resumes; the same world anchor paints both clipped halves at the join.
use super::{BattleTransitionTile,Tree,OAK,grove_species,stamp,cluster,bare_woodland_floor,regional,landscape};
use super::super::{ResolvedRenderSource,regional_meadows,northern_floor::hash};
use crate::bevy_shell::tileset_collision_tokens;
use crystal_core::northstar::tree_seasons::{native_windbreak,WindbreakTree,rochester_seam_weight};
use landscape::Light;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(in crate::bevy_shell::minnesota_field_ink) enum Side { Orchard, Rochester }
const ORCHARD_EDGE:[u16;22]=[0x92,0x95,0x86,0x92,0x95,0x93,0x96,0x31,0x95,0x92,0x98,0x93,0x95,0x93,0x96,0x92,0x95,0x93,0x96,0x95,0x85,0x94];
const ROCHESTER_EDGE:[u16;16]=[5,5,5,5,5,5,5,5,5,1,5,5,5,5,5,5];
const ORCHARD_RECIPES:&[(u16,[u8;16])]=&[
    (0x85,[0xfe,0xfd,0xfe,0xfd,0xfc,0xfb,0xfc,0xfb,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    (0x86,[0xfe,0xfd,0xf6,0xf5,0xfc,0xfb,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    (0x92,[0xf8,0xf7,0xf8,0xf7,0xfe,0xfd,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    (0x93,[0xfe,0xfd,0xf8,0xf7,0xfc,0xfb,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    (0x94,[0xf8,0xf7,0xfe,0xfd,0xfe,0xfd,0xfc,0xfb,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    (0x95,[0xf8,0xf7,0xf0,0xef,0xfe,0xfd,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    (0x96,[0xf8,0xf7,0xf6,0xf5,0xfe,0xfd,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    (0x98,[0xfe,0xfd,0xf0,0xef,0xfc,0xfb,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
];
const MODERN:[u8;16]=[0x1e,0x1f,0x1e,0x1f,0x13,0x15,0x13,0x15,0x13,0x15,0x13,0x15,0x3e,0x3f,0x3e,0x3f];
/// A changed source edge or changed reciprocal connection disables the seam
/// painter, rather than borrowing trees across an unrelated map mouth.
pub(in crate::bevy_shell::minnesota_field_ink) fn valid(source:&ResolvedRenderSource<'_>,layout:&[u8],side:Side)->bool {
    let a=&source.map.attributes;
    let (name,bank,w,h,col,target,dir,offset,edge)=match side {
        Side::Orchard=>("MnR02C00R00","mn_prairie_kanto",30,22,29,"MnRochester","east",-2,&ORCHARD_EDGE[..]),
        Side::Rochester=>("MnRochester","johto_modern",20,16,0,"MnR02C00R00","west",2,&ROCHESTER_EDGE[..]),
    };
    if source.map.map_name!=name || source.tileset.tileset_id!=bank || usize::from(a.width)!=w
        || usize::from(a.height)!=h || !a.connections.iter().any(|c|c.target_map==target&&c.direction.eq_ignore_ascii_case(dir)&&c.offset==offset) {return false;}
    for (y,&raw) in edge.iter().enumerate() {
        if source.map.blocks.get(y*w+col)!=Some(&raw){return false;}
        let Some(roles)=tileset_collision_tokens(source.tileset,raw) else{return false;};
        let road=match side {Side::Orchard=>raw==0x31,Side::Rochester=>raw==1};
        if road {if !roles.iter().map(String::as_str).eq(["FLOOR";4]){return false;}continue;}
        if !roles.iter().map(String::as_str).eq(["WALL";4]){return false;}
        let art=layout.get(raw as usize*16..raw as usize*16+16);
        if match side {Side::Orchard=>!ORCHARD_RECIPES.iter().any(|(b,a)|*b==raw&&art==Some(&a[..])),
            Side::Rochester=>raw!=5||art!=Some(&MODERN[..])} {return false;}
    }
    true
}
fn world(side:Side,x:i32,y:i32)->[i32;2] {
    match side {Side::Orchard=>[x,y],Side::Rochester=>[x+120,y-8]}
}
fn local(side:Side,col:i32,row:i32)->[i32;2] {
    match side {Side::Orchard=>[col,row],Side::Rochester=>[col-60,row+4]}
}
fn owner(col:i32)->Side {if col<60 {Side::Orchard}else{Side::Rochester}}
fn adjacent(col:i32,row:i32)->bool {
    // Exact neighbor edge receipts. The respective road rows 14/15 in
    // world movement coordinates stay open on BOTH sides, including offset.
    if (58..60).contains(&col) && (0..44).contains(&row) {
        return ORCHARD_EDGE[(row/2) as usize]!=0x31;
    }
    if (60..62).contains(&col) && (-4..28).contains(&row) {
        return ROCHESTER_EDGE[((row+4)/2) as usize]==5;
    }
    false
}
fn style_weight(x:i32,y:i32)->i32 {
    let distance=(x-120).abs();let vertical=if y<0 {-y}else{(y-56).max(0)};
    (16-(distance-2).max(0)*2-vertical*2).clamp(0,16)
}
fn lerp(a:i32,b:i32,w:i32)->i32 {(a*(16-w)+b*w+8)/16}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Anchor {seed:usize,dx:i32,dy:i32,size:i32}
fn anchor(col:i32,row:i32,f:impl Fn(i32,i32)->bool,snow:bool)->Anchor {
    let side=owner(col);let [lx,ly]=local(side,col,row);
    let salt=regional_meadows::salt("MnRochester");
    let seed=landscape::variation(col,row);
    let native=if side==Side::Orchard {seed}else{hash(lx+salt,ly-salt) as usize};
    let (north,west,east,south,corner)=(f(col,row-1),f(col-1,row),f(col+1,row),f(col,row+1),f(col-1,row-1));
    let common_shift=if west&&(!north||corner){(seed%5) as i32+if row%2!=0&&east{5}else{0}}else{0};
    let common_rise=if north{((seed>>4)%8) as i32}else{0};
    let (native_shift,native_rise)=if side==Side::Orchard {(common_shift,common_rise)}else{
        (if west&&(!north||corner){(native%7) as i32+if ly%2!=0&&east{3}else{0}}else{0},if north{((native>>5)%8)as i32}else{0})
    };
    let w=style_weight(col*2,row*2);
    // Dense interior clear crowns use a coherent secondary stand seed,
    // not another repeated alternating grid. Size variation is confined
    // to existing neighbors, so perimeter roots and path widths stay exact.
    // Keep the already-approved winter geometry unchanged.
    let pocket=hash(col.div_euclid(3),row.div_euclid(4));
    let detail=hash(col+17,row-29);
    let (common_shift,common_rise)=if !snow&&north&&west&&east&&south&&corner{
        ((common_shift+(detail%4)as i32).min(8),(common_rise+((detail>>5)%4)as i32).min(8))
    }else{(common_shift,common_rise)};
    let common_size=if !snow&&north&&west&&east&&south&&corner{
        (17+(pocket%4)as i32+((detail>>12)%3)as i32).min(22)
            .min(16+common_shift.min(common_rise)+2)
    }else{16+common_shift.min(common_rise)};
    let shift=lerp(native_shift,common_shift,w);let rise=lerp(native_rise,common_rise,w);
    let native_size=16+if side==Side::Orchard {native_shift.min(native_rise)}else{native_shift.min(native_rise).min(5)};
    let size=lerp(native_size,common_size,w);
    Anchor{seed:if w>=8{seed}else{native},dx:if east{shift}else{size-16},dy:if south{rise}else{size-16},size}
}
fn tree_at_anchor(side:Side,col:i32,row:i32,native:impl Fn(i32,i32)->Option<WindbreakTree>)->(&'static Tree,[u8;4]) {
    if col<60 {return (grove_species(true,col,row),[0,u8::from(!cluster(col,row)),2,3]);}
    let [x,y]=local(Side::Rochester,col,row);
    let salt=regional_meadows::salt("MnRochester");
    let h=if side==Side::Rochester{native(x,y)}else{
        native_windbreak("MnRochester",[x*2,y.div_euclid(2)*4]).map(|r|r.tree)
    };
    if let Some(t)=h {return (regional::native_tree(t),[1,1,2,3]);}
    regional::species(regional::Stand::Civic,hash(x+salt,y-salt),hash(x.div_euclid(5)+salt,y.div_euclid(6)-salt))
}
/// Called only inside the already proved owning tree quad; outside the
/// narrow core, the original painter remains untouched. At a core border
/// anchors have already tapered to the exact native stagger recipe.
pub(in crate::bevy_shell::minnesota_field_ink) fn redraw(tile:&mut BattleTransitionTile,snow:bool,side:Side,x:i32,y:i32,
    tree:impl Fn(i32,i32)->bool,native:impl Fn(i32,i32)->Option<WindbreakTree>)->bool {
    let [wx,wy]=world(side,x,y);
    if (wx-120).abs()>12 || !(-4..60).contains(&wy){return false;}
    let f=|col,row| {
        if owner(col)==side {let [a,b]=local(side,col,row);tree(a,b)}else{adjacent(col,row)}
    };
    let (gx,gy)=(wx.div_euclid(2),wy.div_euclid(2));
    if !f(gx,gy) {return false;}
    let (u,v)=(wx.rem_euclid(2)*8,wy.rem_euclid(2)*8);
    let (cx,cy)=(gx+wx.rem_euclid(2),gy+wy.rem_euclid(2));
    let interior = super::junction(cx, cy, &f);
    let w=style_weight(wx,wy);
    let salt=regional_meadows::salt("MnRochester");
    // Ground uses the owner's old lattice at the outside of the band.
    if snow {
        bare_woodland_floor(tile, x, y, interior);
    } else {
        let ink = if side == Side::Orchard { 2 } else { 3 };
        super::leafy_floor(tile, [wx, wy], ink, &f);
    }
    let floor = tile.indices;
    if side==Side::Rochester {
        let [lx,ly]=local(side,gx,gy);
        stamp(tile,[-u,-v],regional::understory(snow),16,hash(lx+salt,ly-salt)as usize,if snow{[0,1,2,3]}else{[1,2,2,3]});
    }
    if !interior&&!f(gx,gy+1) {for (i,ink) in tile.indices.iter_mut().enumerate(){
        let a=u+(i%8)as i32;let b=v+(i/8)as i32;
        if b>=13&&(2*a-15).abs()<=12-(b-14).abs()*3 {*ink=if snow{1}else{2};}
    }}
    let old=tile.indices;
    if snow {bare_woodland_floor(tile,wx,wy,interior);}else{
        for (i,ink) in tile.indices.iter_mut().enumerate(){
            let px=wx*8+(i%8)as i32;let py=wy*8+(i/8)as i32;
            let grain=landscape::variation(px.div_euclid(2),py.div_euclid(2))%19;
            *ink=if floor[i] != 0 {if grain<3{3}else if grain==18{1}else{2}}
                else if v+(i/8)as i32>=13&&grain<6{2}else{0};
        }
    }
    for (i,ink) in tile.indices.iter_mut().enumerate() {
        let px=wx*8+(i%8)as i32;let py=wy*8+(i/8)as i32;
        if landscape::variation(px,py)%16>=w as usize {*ink=old[i];}
    }
    // Interior understory crowns draw with the exact same anchor on either
    // side. They do not invent an additional source placement.
    let common_j=landscape::variation(cx,cy);let [lx,ly]=local(Side::Rochester,cx,cy);
    let native_j=if owner(cx)==Side::Orchard{common_j}else{hash(lx+salt,ly-salt)as usize};
    let aw=style_weight(cx*2,cy*2);
    let j=if aw>=8{common_j}else{native_j};
    if interior&&j%(if aw>=8||owner(cx)==Side::Orchard{5}else{4})==0 {
        let (t,mut inks)=tree_at_anchor(side,cx,cy,&native);
        let t=if aw==0&&owner(cx)==Side::Orchard{&OAK}else{t};
        inks[0]=1;
        if aw==0&&owner(cx)==Side::Orchard {inks=[1,2,2,3];}
        let size=if aw==0&&owner(cx)==Side::Rochester {12}else{13};
        stamp(tile,[(cx-gx)*16-u-8,(cy-gy)*16-v-8],regional::regional_season(t,snow),size+(j%4)as i32,j,inks);
    }
    for row in gy..=gy+1 {for col in gx..=gx+1 {
        if !f(col,row){continue;}let a=anchor(col,row,&f,snow);
        let (t,mut inks)=tree_at_anchor(side,col,row,&native);
        if owner(col)==Side::Orchard&&snow{inks=[u8::from(cluster(col,row)),1,2,3];}
        if !snow&&owner(col)==Side::Orchard&&cluster(col,row){
            // Old orchard gold remains away from the join. Within its
            // woodland transition, taper bright crown ink by coherent
            // crown group rather than painting a sharp gold stripe.
            let green_bias=style_weight(col*2,row*2);
            let group=hash(col.div_euclid(3)+9,row.div_euclid(4)-7)%16;
            if group<green_bias as u32{inks[1]=1;}
        }
        if owner(col)==Side::Rochester&&interior{inks[0]=1;}
        stamp(tile,[(col-gx)*16-u-a.dx,(row-gy)*16-v-a.dy],regional::regional_season(t,snow),a.size,a.seed,inks);
    }}
    true
}
pub(in crate::bevy_shell::minnesota_field_ink) fn blend_palette(tile:&mut BattleTransitionTile,light:Light,snow:bool,side:Side,x:i32,y:i32) {
    let [wx,wy]=world(side,x,y);
    let weight=(rochester_seam_weight(wx as f32+0.5,wy as f32+0.5)*256.).round()as u16;
    if weight==0{return;}
    let common=light.illuminate(if snow {[[236,247,254],[191,217,229],[90,132,142],[39,75,94]]}
        else {[[185,212,127],[151,190,103],[78,139,78],[37,80,54]]});
    for (old,target) in tile.palette.iter_mut().zip(common) {for (a,b) in old.iter_mut().zip(target) {
        *a=((u16::from(*a)*(256-weight)+u16::from(b)*weight+128)/256)as u8;
    }}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connected_chart_preserves_exact_road_mouth_and_same_anchor_stagger() {
        assert_eq!(world(Side::Orchard,119,44),[119,44]);
        assert_eq!(world(Side::Rochester,0,52),[120,44]);
        for col in 58..62 {assert!(!adjacent(col,14));assert!(!adjacent(col,15));assert!(adjacent(col,16));}
        for y in 0..28 {for x in [59,60] {
            let a=anchor(x,y,adjacent,false);
            // The same world anchor is reconstructed from either side's local chart.
            let [u,v]=local(Side::Orchard,x,y);let [xo,yo]=world(Side::Orchard,u*2,v*2);
            let [u,v]=local(Side::Rochester,x,y);let [xr,yr]=world(Side::Rochester,u*2,v*2);
            assert_eq!(a,anchor(xo/2,yo/2,adjacent,false));assert_eq!(a,anchor(xr/2,yr/2,adjacent,false));
        }}
    }
    #[test]
    fn shared_cross_owner_crown_fragments_are_identical_in_actual_seam_core() {
        for snowy in [false,true] {for y in 40..44 {for x in 118..=122 {
            let mut a=BattleTransitionTile{indices:[0;64],palette:[[0;3];4],priority_from_row:None};
            let mut b=a.clone();
            let forest=|x,y|adjacent(x,y);
            let right_native=|u:i32,v:i32|native_windbreak("MnRochester",[u*2,v.div_euclid(2)*4]).map(|r|r.tree);
            assert!(redraw(&mut a,snowy,Side::Orchard,x,y,forest,|_,_|None));
            assert!(redraw(&mut b,snowy,Side::Rochester,x-120,y+8,|u,v|forest(u+60,v-4),right_native));
            assert_eq!(a.indices,b.indices,"same world glyph cannot be clipped differently by the map owner");
        }}}
    }
    #[test]
    fn clear_woodland_stagger_varies_within_only_the_verified_neighbor_plot(){
        let interior=|_,_|true;
        let mut sizes=std::collections::BTreeSet::new();
        let mut changed=0;
        for row in 12..26{for col in 57..64{
            let clear=anchor(col,row,interior,false);let snow=anchor(col,row,interior,true);
            sizes.insert(clear.size);
            assert!((16..=24).contains(&clear.size));
            assert!((0..=9).contains(&clear.dx));assert!((0..=8).contains(&clear.dy));
            changed+=usize::from(clear!=snow);
        }}
        assert!(sizes.len()>=4&&changed>40);
        // No change at exposed single-tree perimeter or outside edit band.
        let isolated=|x,y|(x,y)==(59,19);
        assert_eq!(anchor(59,19,isolated,false),anchor(59,19,isolated,true));
        assert_eq!(anchor(50,19,interior,false),anchor(50,19,interior,true));
    }
    #[test]
    fn both_palettes_meet_without_replacing_source_tree_ink() {
        for light in [Light::Day,Light::Night] {for snow in [false,true] {
            let mut a=BattleTransitionTile{indices:[2;64],palette:[[60,40,10];4],priority_from_row:None};
            let mut b=BattleTransitionTile{indices:[3;64],palette:[[10,90,70];4],priority_from_row:None};
            blend_palette(&mut a,light,snow,Side::Orchard,119,44);
            blend_palette(&mut b,light,snow,Side::Rochester,0,52);
            assert_eq!(a.indices,[2;64]);assert_eq!(b.indices,[3;64]);
            assert!(a.palette.iter().flatten().zip(b.palette.iter().flatten()).all(|(a,b)|a.abs_diff(*b)<=1));
        }}
    }
}
