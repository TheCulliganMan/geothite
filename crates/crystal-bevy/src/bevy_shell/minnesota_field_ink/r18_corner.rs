 //! Two native diagonal lake-edge masks live in the dry FLOOR quadrant.
 //! Retain that collision and the original wet/dry silhouette when the
 //! adjacent genuine seasonal basin freezes.
const A0:[u8;16]=[20,20,20,20,20,20,105,106,20,105,107,6,105,108,6,6];
const A3:[u8;16]=[107,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6];
// Exact mask in shore-watch-v01/route-terrain.json for glyph $6b.
// It includes three wet pixels whose animated native index can be zero.
const ROWS:[u8;8]=[255,254,252,248,240,224,192,128];
pub(super) fn wet(x:usize,y:usize)->bool {ROWS[y]&(0x80>>x)!=0}
pub(super) fn authentic(map:&str,bank:&str,[u,v]:[i32;2],block:u16,art:&[u8],g:u8,roles:&[String],palette:u8)->bool {
    if map!="MnR18C00R00"||bank!="mn_r18_shore"||g!=0x6b||palette!=3{return false;}
    match ([u,v],block) {
        ([114,66],0xa0)=>art==A0 && roles.iter().map(String::as_str).eq(["WATER","WATER","WATER","FLOOR"]),
        ([112,68],0xa3)=>art==A3 && roles.iter().map(String::as_str).eq(["FLOOR";4]),
        _=>false,
    }
}
pub(super) fn indices([gx,gy]:[i32;2],ice:impl Fn(i32,i32)->u8)->[u8;64] {
    std::array::from_fn(|i|{
        let(x,y)=(i%8,i/8);
        if !wet(x,y){return 0;}
        let(wx,wy)=(gx+x as i32,gy+y as i32);
        let lip=(x<7 && !wet(x+1,y)) || (y<7 && !wet(x,y+1));
        if lip && (wx+wy).rem_euclid(4)!=0 {3}
        else {match ice(wx,wy){0=>1,1=>3,_=>2}}
    })
}
#[cfg(test)]mod tests {
    use super::*;
    #[test]fn exact_diagonal_wet_mask_keeps_each_dry_pixel_and_source_role() {
        for (p,b,a,roles) in [([114,66],0xa0,A0,["WATER","WATER","WATER","FLOOR"]),([112,68],0xa3,A3,["FLOOR";4])] {
            let roles=roles.map(str::to_owned);
            assert!(authentic("MnR18C00R00","mn_r18_shore",p,b,&a,0x6b,&roles,3));
            assert!(!authentic("MnR18C01R00","mn_r18_shore",p,b,&a,0x6b,&roles,3));
            let mut wrong=a;wrong[0]^=1;assert!(!authentic("MnR18C00R00","mn_r18_shore",p,b,&wrong,0x6b,&roles,3));
            let ink=indices(p.map(|v|v*8),|x,y|((x+y).rem_euclid(3))as u8);
            assert_eq!(ink.iter().filter(|&&i|i!=0).count(),36);
            assert_eq!(ink.iter().filter(|&&i|i==0).count(),28);
            for(i,&c)in ink.iter().enumerate(){assert_eq!(c!=0,wet(i%8,i/8));}
            assert!(ink.contains(&1)&&ink.contains(&2)&&ink.contains(&3));
        }
    }
}
