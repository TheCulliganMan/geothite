//! The original Leech Lake island's one complete glacial erratic.
//! Mounted native mn_headwaters block $86, at movement (50,30), has
//! four WALL quadrants. Keep its exact 4x4 render phases/owner.
pub const ORIGIN:[i32;2]=[100,60];
pub const RECIPE:[u16;16]=[5,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xcb,0xcc,0xcd,0xce,0xcf,0xd0,0xd1,0xd2];

pub fn capture(map:&str,bank:&str,x:i32,y:i32,block:u16,col:usize,row:usize,glyph:u16)->bool {
    map=="MnLeechLake"&&bank=="mn_headwaters"&&block==0x86
        &&col<4&&row<4&&x==ORIGIN[0]+col as i32&&y==ORIGIN[1]+row as i32
        &&RECIPE[row*4+col]==glyph
}

#[cfg(test)]
mod tests{
    use super::*;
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
