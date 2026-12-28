//! Winona's authentic urban woodland chart. The source $89 drawing is
//! two distinct evergreen crowns; ordinary stock $05 has the existing
//! classic civic mixed stand. Retain a representative front anchor per
//! physical 2x4 source half, and never turn a canal conifer into hardwood.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum CivicTree { Oak, Aspen, Maple, WhitePine, Cedar, Birch, Spruce }
/// Existing classic Civic order, shared with the 3D representative front
/// anchor. No classic clear tree is changed by moving this selector here.
pub fn civic_tree(pick:usize)->CivicTree {
    use CivicTree::*;
    [Oak,Aspen,Maple,WhitePine,Cedar,Birch,Maple,Oak,Aspen][pick%9]
}
const PLOTS:[&[u8;16];14]=[
    b"...............S",
    b"SCSCS..SSC..S..S",
    b"SS.............C",
    b"SS..............",
    b"SC..............",
    b"S...............",
    b"S..............C",
    b"S..............S",
    b"SC.............C",
    b"................",
    b"S...............",
    b"SS..............",
    b"SS.........S...C",
    b"SSSCSCSCSSSCSCSS",
];
// Existing classic northern floor hash and regional map salt, sampled at
// the visible (front) movement anchor of the existing physical half.
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt(map:&str)->i32 {
    (map.bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32
}
// Actual St Cloud 24x18 complete modern $05 forest, painted by the
// identical existing civic stand (not the distinct river bank vegetation).
#[rustfmt::skip]
const ST_CLOUD:[u32;18]=[
0x6fff,0xc3efff,0xc3ee03,0xc0c803,0xc0e803,0xc0c003,0x800003,0x800000,
0x0,0x0,0x0,0xff,0x703,0xe305,0x3,0x380007,0x38c00b,0x3fefff,
];
// Exact c782 hosted Rochester $05 modern all-WALL forest. The eighty
// previously authenticated western evergreen halves remain owned by the
// shared windbreak selector; only the surviving ordinary stock halves use
// the already-painted classic Civic front crown, identical to Winona.
#[rustfmt::skip]
const ROCHESTER:[u32;16]=[
0xfffff,0xff903,0xe0003,0x80001,0x80003,0xc0001,0xc0003,0xc0003,
0xc0003,0x00000,0x80067,0xc0067,0x80067,0x80007,0x8000f,0xfffff,
];
pub fn half_at(map:&str,x:i32,y:i32)->Option<(u16,CivicTree)> {
    if map=="MnRochester" {
        if x<0||y<0||x%2!=0||y%4!=0{return None;}
        let (bx,by)=(x/4,y/4);
        if bx>=20||by>=16||ROCHESTER[by as usize]&(1<<bx)==0
            ||super::native_windbreak(map,[x,y]).is_some(){return None;}
        return Some((5,civic_tree(hash(x/2+salt(map),y/2+1-salt(map))as usize)));
    }

    if map=="MnStCloud" {
        if x.rem_euclid(2)!=0||y.rem_euclid(4)!=0{return None;}
        let (bx,by)=(x.div_euclid(4),y.div_euclid(4));
        if (0..24).contains(&bx)&&(0..18).contains(&by)&&ST_CLOUD[by as usize]&(1<<bx)==0{return None;}
        return Some((5,civic_tree(hash(x.div_euclid(2)+salt(map),y.div_euclid(2)+1-salt(map))as usize)));
    }
    if map!="MnWinona"||x<0||y<0||x%2!=0||y%4!=0{return None;}
    match *PLOTS.get((y/4)as usize)?.get((x/4)as usize)? {
        b'C'=>Some((0x89,if x%4==0 {CivicTree::Spruce}else{CivicTree::Cedar})),
        b'S'=>Some((5,civic_tree(hash(x/2+salt(map),y/2+1-salt(map))as usize))),
        _=>None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn rochester_native_remaining_civic_crowns_do_not_replace_west_evergreen_screen(){
        let mut count=[0;7];let mut excluded=0;
        for y in 0..16 {for x in 0..20 {for side in [0,2] {
            let p=[x*4+side,y*4];let native=ROCHESTER[y as usize]&(1<<x)!=0;
            let west=super::super::native_windbreak("MnRochester",p).is_some();
            let found=half_at("MnRochester",p[0],p[1]);
            assert_eq!(found.is_some(),native&&!west);
            if west {assert!(native);excluded+=1;}
            if let Some((raw,t))=found {assert_eq!(raw,5);assert_eq!(t,civic_tree(hash(p[0]/2+salt("MnRochester"),p[1]/2+1-salt("MnRochester"))as usize));count[t as usize]+=1;}
            assert!(half_at("MnRochester",p[0]+1,p[1]).is_none());
        }}}
        assert_eq!(excluded,80);assert_eq!(count.iter().sum::<usize>(),130);
        assert!(count[..6].iter().all(|n|*n>0),"{count:?}");
        assert!(half_at("MnRochester",80,60).is_none());assert!(half_at("MnRochester",20,64).is_none());
    }
    #[test]fn st_cloud_actual_modern_stock_keeps_the_exact_existing_civic_front_tree(){
        let mut counts=[0;7];
        for y in 0..18{for x in 0..24{for side in [0,2]{
            if let Some((raw,kind))=half_at("MnStCloud",x*4+side,y*4){
                assert_eq!(raw,5);assert_ne!(ST_CLOUD[y as usize]&(1<<x),0);counts[kind as usize]+=1;
            }else{assert_eq!(ST_CLOUD[y as usize]&(1<<x),0);}
        }}}
        assert_eq!(counts.iter().sum::<usize>(),254);
        assert!(counts[..6].iter().all(|n|*n>0),"{counts:?}");
    }
    #[test] fn urban_source_retains_canal_evergreens_and_civic_front_choices(){
        let(mut canal,mut stock)=(0,0);
        let mut mixed=std::collections::HashSet::new();
        for y in (0..56).step_by(4){for x in (0..64).step_by(2) {
            let Some((b,t))=half_at("MnWinona",x,y) else{continue;};
            if b==0x89 {assert_eq!(t,if x%4==0{CivicTree::Spruce}else{CivicTree::Cedar});canal+=1;}
            else {stock+=1;mixed.insert(t as u8);}
            assert!(half_at("MnRedWing",x,y).is_none());
            assert!(half_at("MnWinona",x+1,y).is_none());
        }}
        assert_eq!((canal,stock),(28,70));assert_eq!(mixed.len(),6);
    }
}
