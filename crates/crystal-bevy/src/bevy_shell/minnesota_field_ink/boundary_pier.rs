//! Original Boundary Waters' public ice-lake pier and survey boardwalk.
//! Only still-warm source planks receive snow; already-coated rails and
//! actual water, props, encounter tiles and native collision are separate.
use super::{BattleTransitionTile,landscape::Light};
fn recipe(block:u16)->Option<[u8;16]>{Some(match block{
    0x85=>[205, 204, 204, 204, 200, 201, 202, 203, 208, 209, 208, 209, 207, 206, 206, 206],
    0x86=>[204, 204, 204, 204, 200, 201, 202, 203, 208, 209, 208, 209, 206, 206, 206, 206],
    0xc8=>[6, 6, 200, 201, 6, 6, 208, 209, 6, 6, 200, 201, 6, 6, 208, 209],
    0xc9=>[6, 6, 6, 6, 6, 6, 6, 6, 202, 203, 6, 6, 208, 209, 6, 6],
    0xcc=>[78, 79, 200, 201, 94, 95, 208, 209, 6, 6, 200, 201, 6, 6, 208, 209],
    0xce=>[205, 204, 200, 201, 200, 201, 208, 209, 208, 209, 208, 209, 207, 206, 206, 206],
    0xcf=>[202, 203, 204, 204, 208, 209, 202, 203, 208, 209, 208, 209, 206, 206, 206, 206],
    0xea=>[202, 203, 5, 5, 208, 209, 6, 5, 202, 203, 5, 5, 208, 209, 6, 5],
    _=>return None,
})}
const fn shape(rows:[&str;8])->[u8;64]{let mut out=[0;64];let mut y=0;while y<8{let mut x=0;while x<8{out[y*8+x]=rows[y].as_bytes()[x]-b'0';x+=1;}y+=1;}out}
fn original(glyph:u8)->Option<[u8;64]>{Some(match glyph{
    0xc8=>shape(["21111113","31211213","21111113","21121113","21111113","21111123","21111213","21111113"]),
    0xc9=>shape(["21111113","21121113","21111113","21221113","21111113","21111213","21111113","31111213"]),
    0xca=>shape(["21111113","21111123","21121113","21111113","21111113","21112113","21111113","21111113"]),
    0xcb=>shape(["21112113","21111113","21111113","21111213","21111113","21121113","21111123","21111113"]),
    0xcc=>shape(["33333333","11111111","12111111","22222222","33333333","11111113","21111113","21112113"]),
    0xcd=>shape(["23333332","21111123","21221123","21211123","21222123","22222223","33333333","21111113"]),
    0xce=>shape(["21121113","21111113","21111113","33333333","11111111","22222222","33333333","33333333"]),
    0xcf=>shape(["21111113","23333332","21111123","21221123","21211123","22222223","33333333","33333333"]),
    0xd0=>shape(["21111113","21111113","22222223","22222223","33333333","21111113","21111113","21211113"]),
    0xd1=>shape(["21111113","21111113","22222223","22222223","33333333","21112113","21111113","21111113"]),
    _=>return None,
})}
pub(super) fn authentic(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->bool {
    name=="MnBoundaryWaters"&&bank=="mn_boundary_safari"&&role==Some("FLOOR")&&palette==13&&x<4&&y<4
        &&recipe(block).is_some_and(|r|r==art&&r[y*4+x]==glyph)&&original(glyph).is_some()
}
/// Detroit Lakes' exposed pier imports the same timber bitmap shapes eight
/// slots later. Only the wholly timber middle blocks miss the mixed-water
/// winter painter; leave the already cold shore end and rails alone.
pub(super) fn detroit_alias(name:&str,bank:&str,block:u16,art:&[u8],glyph:u8,x:usize,y:usize,role:Option<&str>,palette:u8)->Option<u8>{
    const DECK:[u8;16]=[212,212,212,212,208,209,210,211,216,217,216,217,210,211,208,209];
    if name!="MnDetroitLakes"||bank!="mn_detroit_lakes_glacier_rail"||block!=0x8b||art!=DECK||role!=Some("FLOOR")||palette!=13||x>=4||y>=4||DECK[y*4+x]!=glyph||!matches!(glyph,0xd0..=0xd3|0xd8|0xd9){return None;}
    Some(glyph-8)
}
pub(super) fn paint(tile:&mut BattleTransitionTile,glyph:u8,light:Light,[u,v]:[i32;2])->bool {
    let Some(old)=original(glyph)else{return false;};
    if tile.indices!=old||tile.priority_from_row.is_some(){return false;}
    let day:[[u8;3];3]=[[222,165,82],[173,107,66],[82,57,57]];let night=[[99,74,123],[66,33,41],[0,0,0]];
    let morning=day.map(|[r,g,b]|[(r>>3).saturating_add(1).min(31),(g>>3).saturating_sub(1),(b>>3).saturating_sub(1)].map(|q|(q<<3)|(q>>2)));
    if ![day,night,morning].iter().any(|p|tile.palette[1..]==p[..]){return false;}
    // Match the existing partially coated native edge boards. Preserve
    // every structural dark ink and the original wood grain; only the
    // broad face accumulates powder. Continuous irregular drift/scuffs
    // flow across original joints, not independent little white keys.
    tile.palette[0]=light.illuminate([[224,238,246];4])[0];
    tile.palette[1..].copy_from_slice(match light{Light::Night=>&[[98,95,168],[73,67,117],[29,36,75]],Light::Day=>&[[211,198,172],[164,148,140],[88,89,103]],Light::Morning=>&[[217,198,167],[169,149,137],[91,87,99]]});
    for i in 0..64 {let x=u*8+i as i32%8;let y=v*8+i as i32/8;let drift=super::snow_meadow::field(x,y,49,27,0x4b7a91c3);let dust=super::snow_meadow::hash(x,y,0x7c096e51);
        let edge=matches!(glyph,0xcc..=0xcf);
        if old[i]==1 && (if edge {drift>154&&dust<210}else{drift>119||drift>84&&dust<112})&&dust>6 {tile.indices[i]=0;}
    }true
}
#[cfg(test)]mod tests{use super::*;#[test]fn winter_dock_retains_every_original_dark_join_and_rejects_other_roles(){
    let mut variants=std::collections::BTreeSet::new();let mut powder=0;let mut exposed=0;
    for b in [0x85,0x86,0xc8,0xc9,0xcc,0xce,0xcf,0xea] {let a=recipe(b).unwrap();for i in 0..16 {let g=a[i];let Some(indices)=original(g)else{continue;};assert!(authentic("MnBoundaryWaters","mn_boundary_safari",b,&a,g,i%4,i/4,Some("FLOOR"),13));assert!(!authentic("MnBoundaryWaters","mn_boundary_safari",b,&a,g,i%4,i/4,Some("BRIDGE_NS_DECK"),13));assert!(!authentic("MnBoundarySafariC00R00","mn_boundary_safari",b,&a,g,i%4,i/4,Some("FLOOR"),13));let mut t=BattleTransitionTile{indices,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};assert!(paint(&mut t,g,Light::Day,[i as i32+24,b as i32%17+32]));for k in 0..64{if indices[k]>=2{assert_eq!(t.indices[k],indices[k]);}else if t.indices[k]==0{powder+=1;}else{exposed+=1;}}variants.insert(t.indices);assert!(!paint(&mut t,g,Light::Day,[0,0]));}}assert!(powder>500&&exposed>500&&variants.len()>30,"powder={powder}, exposed={exposed}, motifs={}",variants.len());
}}

#[cfg(test)]
#[test]
fn detroit_middle_pier_alias_matches_real_timber_and_rejects_other_roles(){
    let deck=[212,212,212,212,208,209,210,211,216,217,216,217,210,211,208,209];
    for i in 0..16{
        let g=deck[i];
        let get=|role|detroit_alias("MnDetroitLakes","mn_detroit_lakes_glacier_rail",0x8b,&deck,g,i%4,i/4,Some(role),13);
        assert_eq!(get("FLOOR"),if g==212{None}else{Some(g-8)});
        assert_eq!(get("WATER"),None);
        assert_eq!(get("BRIDGE_NS_DECK"),None);
        if let Some(alias)=get("FLOOR"){
            let indices=original(alias).unwrap();
            let mut tile=BattleTransitionTile{indices,palette:[[255,222,148],[222,165,82],[173,107,66],[82,57,57]],priority_from_row:None};
            assert!(paint(&mut tile,alias,Light::Day,[34+i as i32%4,56+i as i32/4]));
            for n in 0..64{if indices[n]>=2{assert_eq!(indices[n],tile.indices[n]);}}
        }
    }
}
