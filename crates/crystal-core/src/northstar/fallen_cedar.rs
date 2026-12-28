//! Exact source for the five explicitly drawn FallenCedar Preserve plots.
//! The taller plots retain their rear forest blocks. Only the 32-pixel
//! foreground rectangle occupied by the authentic trunk becomes a model.
#[derive(Clone,Copy,Debug)]
pub struct Site {
    pub map:&'static str,
    pub origin:[i32;2],
    pub span:[usize;2],
    pub blocks:&'static [u16],
}
pub const SITES:[Site;5]=[
    Site{map:"MnBoundarySafariC00R00",origin:[60,32],span:[12,8],blocks:&[0xd8,0x94,0xd9,0xd6,0xd4,0xd4]},
    Site{map:"MnBoundarySafariC00R01",origin:[60,80],span:[12,8],blocks:&[0x91,0xd6,0xd9,0x91,0x91,0x91]},
    Site{map:"MnBoundarySafariC01R00",origin:[92,88],span:[16,4],blocks:&[0x91,0x92,0xd5,0xd6]},
    Site{map:"MnBoundarySafariC01R01",origin:[20,4],span:[12,4],blocks:&[0x90,0xd5,0x96]},
    Site{map:"MnBoundarySafariC01R02",origin:[88,16],span:[12,4],blocks:&[0xd8,0x95,0xd7]},
];
impl Site {
    pub fn foreground(self)->[i32;2]{
        [self.origin[0],self.origin[1]+self.span[1] as i32-4]
    }
    pub fn expected(self,x:i32,y:i32)->Option<(u16,u16)>{
        let (u,v)=(usize::try_from(x-self.origin[0]).ok()?,usize::try_from(y-self.origin[1]).ok()?);
        if u>=self.span[0]||v>=self.span[1]{return None;}
        let b=*self.blocks.get(v/4*(self.span[0]/4)+u/4)?;
        Some((b,u16::from(recipe(b)?[(v%4)*4+u%4])))
    }
}
pub fn recipe(b:u16)->Option<[u8;16]>{Some(match b{
    0x90=>[254,253,254,252,251,250,251,250,251,250,251,250,249,248,249,248],
    0x91=>[254,252,254,253,251,250,251,250,251,250,251,250,249,248,249,248],
    0x92=>[254,253,254,252,251,250,251,250,239,238,251,250,237,236,249,248],
    0x94=>[254,252,254,253,251,250,251,250,239,238,251,250,237,236,249,248],
    0x95=>[254,252,254,253,251,250,251,250,251,250,239,238,249,248,237,236],
    0x96=>[254,253,254,252,251,250,251,250,251,250,239,238,249,248,237,236],
    0xd4=>[254,252,249,248,251,250,254,253,251,250,251,250,249,248,249,248],
    0xd5=>[254,253,249,248,251,250,254,252,251,250,251,250,249,248,249,248],
    0xd6=>[249,248,249,248,254,252,254,253,251,250,251,250,249,248,249,248],
    0xd7=>[249,248,249,248,254,253,254,252,251,250,251,250,249,248,249,248],
    0xd8=>[249,248,254,253,254,252,251,250,251,250,251,250,249,248,249,248],
    0xd9=>[249,248,254,252,254,253,251,250,251,250,251,250,249,248,249,248],
    _=>return None,
})}
pub fn capture(map:&str,bank:&str,x:i32,y:i32,b:u16,col:usize,row:usize,glyph:u16)->bool{
    bank=="mn_boundary_safari"&&col==x.rem_euclid(4)as usize&&row==y.rem_euclid(4)as usize
        &&SITES.iter().any(|s|s.map==map&&y>=s.foreground()[1]&&s.expected(x,y)==Some((b,glyph)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn all_five_native_woods_keep_the_rear_forest_and_exact_foreground(){
        let(mut full,mut captured)=(0,0);
        for s in SITES {
            for y in s.origin[1]..s.origin[1]+s.span[1] as i32 {
                for x in s.origin[0]..s.origin[0]+s.span[0] as i32 {
                    let (b,g)=s.expected(x,y).unwrap();
                    full+=1;
                    let (c,r)=(x.rem_euclid(4)as usize,y.rem_euclid(4)as usize);
                    let selected=capture(s.map,"mn_boundary_safari",x,y,b,c,r,g);
                    assert_eq!(selected,y>=s.foreground()[1]);captured+=usize::from(selected);
                    assert!(!capture(s.map,"mn_boundary_safari",x,y,b,c,r,g^1));
                    assert!(!capture(s.map,"johto",x,y,b,c,r,g));
                    assert!(!capture("MnBoundaryWaters","mn_boundary_safari",x,y,b,c,r,g));
                }
            }
        }
        assert_eq!((full,captured),(352,256));
    }
}
