//! Low weathered glacial stone. The original island drawing is an
//! irregular oval with one low shoulder and a pale fractured upper facet.
//! Both seasons share every stone surface; snow is a thin physical skin.
pub(super) type Face=([[f32;3];4],[f32;4]);
pub(super) const SNOW:[f32;4]=[0.83,0.91,0.97,1.];
const OUTLINE:[[f32;2];12]=[
    [3.62,1.82],[3.58,2.52],[3.27,3.13],[2.65,3.55],
    [1.74,3.65],[0.89,3.31],[0.38,2.76],[0.30,2.03],
    [0.71,1.34],[1.25,0.83],[2.10,0.49],[3.05,0.97],
];
const SHELL:[[f32;4];4]=[
    [0.26,0.25,0.23,1.],[0.34,0.33,0.30,1.],
    [0.44,0.39,0.30,1.],[0.52,0.47,0.36,1.],
];
fn point(i:usize,band:usize)->[f32;3]{
    let [x,z]=OUTLINE[i];let (scale,h)=match band{
        0=>(0.79,0.04),1=>(1.0,0.48),2=>(0.81,1.12),_=>(0.48,1.62),
    };
    let step=if band==0{0.}else{[0.02,-0.06,0.01,-0.08,0.06,0.08,-0.04,0.07,-0.05,0.02,0.09,-0.02][i]};
    [1.98+(x-1.98)*scale,h+step,1.98+(z-1.98)*scale]
}
fn lifted(p:[f32;3],h:f32)->[f32;3]{[p[0],p[1]+h,p[2]]}
pub(super) fn faces(snow:bool)->Vec<Face>{
    let mut out=Vec::new();
    let center=[1.93,1.73,1.95];
    for i in 0..OUTLINE.len(){
        let j=(i+1)%OUTLINE.len();
        for band in 0..3{
            let mut pigment=SHELL[band];
            let shade=[0.98,0.88,1.03,0.91,1.06,0.97,0.90,1.0,0.92,1.1,0.97,1.02][i];
            for c in &mut pigment[..3]{*c*=shade;}
            out.push(([point(i,band),point(i,band+1),point(j,band+1),point(j,band)],pigment));
        }
        // The broad, fractured top facets close the stone.
        out.push(([center,point(j,3),point(i,3),center],SHELL[3]));
    }
    if snow{
        // The lower body keeps every mineral face. The shallow upper cap
        // settles on the existing shoulder and crown without changing width.
        for i in 0..OUTLINE.len(){
            let j=(i+1)%OUTLINE.len();
            let edge=|k:usize|0.035+0.004*(k%4)as f32;
            let a=point(i,2);let b=point(j,2);
            let mut cold=SNOW;cold[0]*=0.93;cold[1]*=0.95;cold[2]*=0.96;
            out.push(([a,lifted(a,edge(i)),lifted(b,edge(j)),b],cold));
            out.push(([lifted(a,edge(i)),lifted(point(i,3),0.065),lifted(point(j,3),0.065),lifted(b,edge(j))],SNOW));
            out.push(([lifted(center,0.065),lifted(point(j,3),0.065),lifted(point(i,3),0.065),lifted(center,0.065)],SNOW));
        }
    }
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn winter_keeps_original_stone_and_adds_only_shallow_cap(){
        let a=faces(false);let b=faces(true);
        assert_eq!(a.len(),48);assert_eq!(b.len(),84);assert_eq!(b[..a.len()],a);
        assert!(b.iter().flat_map(|f|f.0).all(|p|p[0]>0.&&p[0]<4.&&p[2]>0.&&p[2]<4.&&p[1]>=0.&&p[1]<1.82));
        assert!(b[a.len()..].iter().all(|(q,c)|q.iter().all(|p|p[1]>1.0)&&c[0]>0.75));
    }
}
