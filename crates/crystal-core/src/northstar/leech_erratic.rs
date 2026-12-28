//! The four native glacial erratics: Leech Lake's compiled island source
//! and the three Itasca sites installed by the authenticated paired-station
//! runtime strips. All are complete mn_headwaters $86 WALL blocks. Keep
//! their exact 4x4 glyph phases and owning map.
pub const ORIGIN:[i32;2]=[100,60];
/// Actual Itasca runtime materialization replaces native strips at
/// metatiles (7,6), (14,10), (7,18). Before that edit they are 05/02/02
/// and cannot pass the actual block86 source guard.
pub const ITASCA_ORIGINS:[[i32;2];3]=[[28,24],[56,40],[28,72]];
pub const SITES:[(&str,[i32;2]);4]=[
    ("MnLeechLake",ORIGIN),("MnLakeItasca",ITASCA_ORIGINS[0]),
    ("MnLakeItasca",ITASCA_ORIGINS[1]),("MnLakeItasca",ITASCA_ORIGINS[2]),
];
pub const RECIPE:[u16;16]=[5,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xcb,0xcc,0xcd,0xce,0xcf,0xd0,0xd1,0xd2];

pub fn capture(map:&str,bank:&str,x:i32,y:i32,block:u16,col:usize,row:usize,glyph:u16)->bool {
    bank=="mn_headwaters"&&block==0x86&&col<4&&row<4
        &&SITES.iter().any(|&(owner,[u,v])|owner==map&&x==u+col as i32&&y==v+row as i32)
        &&RECIPE[row*4+col]==glyph
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn three_materialized_itasca_erratics_use_the_same_exact_native_recipe(){
        for [u,v] in ITASCA_ORIGINS {for (i,&glyph) in RECIPE.iter().enumerate(){
            let (col,row)=(i%4,i/4);let [x,y]=[u+col as i32,v+row as i32];
            assert!(capture("MnLakeItasca","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x02,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x05,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x+4,y,0x86,col,row,glyph));
        }}
    }
    #[test]fn whole_source_is_only_the_original_island_rock(){
        for (i,&glyph) in RECIPE.iter().enumerate(){
            let (col,row)=(i%4,i/4);let [x,y]=[100+col as i32,60+row as i32];
            assert!(capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLakeItasca","mn_headwaters",x,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x+4,y,0x86,col,row,glyph));
            assert!(!capture("MnLeechLake","mn_headwaters",x,y,0x86,col,row,glyph^1));
        }
    }
}
