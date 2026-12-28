//! The original 16px stone drawing has two adjacent angled masses,
//! a small flat northwestern stone and a taller fractured southeast stone.
pub(super) type Face=([[f32;3];4],[f32;4]);
pub(super) const SNOW:[f32;4]=[0.83,0.91,0.96,1.];
const MOSSLESS_STONE:[[f32;4];3]=[
    [0.27,0.29,0.29,1.],[0.40,0.42,0.42,1.],[0.50,0.52,0.51,1.],
];
const OUTLINES:[[[f32;2];8];2]=[
    [[1.16,0.55],[1.24,0.85],[0.91,1.20],[0.44,1.12],
     [0.15,0.80],[0.10,0.42],[0.48,0.18],[0.96,0.28]],
    [[1.84,1.02],[1.89,1.43],[1.62,1.83],[1.13,1.89],
     [0.73,1.58],[0.65,1.15],[0.87,0.67],[1.45,0.52]],
];
const CENTERS:[[f32;2];2]=[[0.67,0.68],[1.24,1.2]];
const HEIGHTS:[f32;2]=[0.52,0.80];
fn point(rock:usize,i:usize,band:usize)->[f32;3]{
    let [x,z]=OUTLINES[rock][i];let [cx,cz]=CENTERS[rock];
    let (radius,y)=match band {0=>(0.85,0.025),1=>(1.,HEIGHTS[rock]*0.42),_=>(0.67,HEIGHTS[rock]*0.91)};
    let facet=if band==0 {0.}else{[0.02,-0.05,0.03,0.01,-0.04,0.04,0.06,-0.02][i]};
    [cx+(x-cx)*radius,y+facet,cz+(z-cz)*radius]
}
fn up(p:[f32;3],h:f32)->[f32;3]{[p[0],p[1]+h,p[2]]}
pub(super) fn faces(snow:bool)->Vec<Face>{
    let mut out=Vec::new();
    for rock in 0..2{
        let [cx,cz]=CENTERS[rock];let center=[cx-0.04,HEIGHTS[rock],cz-0.03];
        for i in 0..8 {
            let j=(i+1)%8;
            for b in 0..2{
                let mut k=MOSSLESS_STONE[b];
                let shade=[0.93,1.03,0.87,0.97,0.89,1.0,1.06,0.95][(i+rock*2)%8];
                for c in &mut k[..3]{*c*=shade;}
                out.push(([point(rock,i,b),point(rock,i,b+1),point(rock,j,b+1),point(rock,j,b)],k));
            }
            out.push(([center,point(rock,j,2),point(rock,i,2),center],MOSSLESS_STONE[2]));
        }
    }
    if snow{
        for rock in 0..2{
            let [cx,cz]=CENTERS[rock];let center=[cx-0.04,HEIGHTS[rock],cz-0.03];
            for i in 0..8 {
                let j=(i+1)%8;let a=point(rock,i,2);let b=point(rock,j,2);
                // Cap is a thin physical lid with its exposed side above the
                // same stone. Preserve the two distinct silhouettes.
                out.push(([a,up(a,0.026),up(b,0.026),b],[0.74,0.84,0.91,1.]));
                out.push(([up(center,0.045),up(b,0.026),up(a,0.026),up(center,0.045)],SNOW));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn separate_original_masses_gain_snow_only_above_their_crowns(){
        let a=faces(false);let b=faces(true);assert_eq!(a.len(),48);assert_eq!(b.len(),80);assert_eq!(a,b[..48]);
        assert!(b.iter().flat_map(|f|f.0).all(|p|p[0]>0.&&p[0]<2.&&p[2]>0.&&p[2]<2.&&p[1]>=0.&&p[1]<0.9));
        assert!(b[48..].iter().all(|(q,_)|q.iter().all(|p|p[1]>0.4)));
    }
}
