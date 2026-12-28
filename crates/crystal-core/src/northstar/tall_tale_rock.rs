//! One original Tall Tale Trail $80 composite: 12 grass glyphs, SE
//! 2x2 authored rock, with only that southeast quadrant WALL.
pub const ORIGIN:[i32;2]=[44,56];
pub const RECIPE:[u16;16]=[5,5,5,5,5,5,5,5,5,5,0xc0,0xc1,5,5,0xc2,0xc3];
pub fn capture(map:&str,bank:&str,x:i32,y:i32,block:u16,col:usize,row:usize,glyph:u16)->bool {
    map=="MnTallTaleTrail"&&bank=="johto"&&block==0x80&&col<4&&row<4
        &&x==ORIGIN[0]+col as i32&&y==ORIGIN[1]+row as i32&&RECIPE[row*4+col]==glyph
}
pub fn rock(col:usize,row:usize)->bool {(2..4).contains(&col)&&(2..4).contains(&row)}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exact_source_plot_contains_only_four_native_rock_cells(){
        let mut n=0;
        for (i,&g) in RECIPE.iter().enumerate(){
            let(col,row)=(i%4,i/4);let [x,y]=[44+col as i32,56+row as i32];
            assert!(capture("MnTallTaleTrail","johto",x,y,0x80,col,row,g));
            assert!(!capture("MnBemidji","johto",x,y,0x80,col,row,g));
            assert!(!capture("MnTallTaleTrail","johto",x+4,y,0x80,col,row,g));
            assert!(!capture("MnTallTaleTrail","johto",x,y,0x80,col,row,g^1));
            if rock(col,row){assert!(g>=0xc0);n+=1;}else{assert_eq!(g,5);}
        }
        assert_eq!(n,4);
    }
}
