//! The five authentic downed cedars: one horizontal tapered trunk, exposed
//! endgrain, broken branch stubs, knots and weathered cedar bark. Snow is
//! a separate physical skin on the upper grain, never over the cut end.
use std::f32::consts::TAU;
type Point=[f32;3];
pub(super) type Face=([Point;4],[f32;4]);
pub(super) const SNOW:[f32;4]=[0.84,0.92,0.97,1.];
const BARK:[[f32;4];5]=[
    [0.24,0.115,0.053,1.],[0.34,0.17,0.082,1.],
    [0.43,0.23,0.109,1.],[0.37,0.18,0.081,1.],
    [0.52,0.29,0.14,1.],
];
const WOOD:[[f32;4];4]=[[0.64,0.38,0.16,1.],[0.79,0.52,0.24,1.],
    [0.58,0.31,0.13,1.],[0.88,0.66,0.36,1.]];
fn add(a:Point,b:Point)->Point{std::array::from_fn(|i|a[i]+b[i])}
fn mul(a:Point,b:f32)->Point{a.map(|v|v*b)}
fn sub(a:Point,b:Point)->Point{add(a,mul(b,-1.))}
fn lerp(a:Point,b:Point,k:f32)->Point{add(mul(a,1.-k),mul(b,k))}
fn cross(a:Point,b:Point)->Point{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn unit(a:Point)->Point{let l=a.iter().map(|v|v*v).sum::<f32>().sqrt();mul(a,1./l.max(0.00001))}
fn shade(mut p:[f32;4],s:f32)->[f32;4]{for i in 0..3{p[i]*=s;}p}

struct Tube {
    a:Point,b:Point,side:Point,up:Point,
    radii:[f32;2],seed:usize,sides:usize,segments:usize,
}
impl Tube {
    fn new(a:Point,b:Point,radii:[f32;2],seed:usize,sides:usize,segments:usize)->Self{
        let axis=unit(sub(b,a));let side=unit(cross(axis,[0.,1.,0.]));
        let up=unit(cross(side,axis));Self{a,b,side,up,radii,seed,sides,segments}
    }
    fn center(&self,j:usize)->Point{
        let t=j as f32/self.segments as f32;
        let mut p=lerp(self.a,self.b,t);
        if j>0&&j<self.segments{p[1]+=0.035*((j*7+self.seed)%5)as f32-0.07;}
        p
    }
    fn angle(&self,i:usize)->f32{TAU*(i%self.sides)as f32/self.sides as f32}
    fn radial(&self,j:usize,i:usize)->f32{
        let t=j as f32/self.segments as f32;
        let s=(i%self.sides*13+j*5+self.seed*3)%11;
        (self.radii[0]*(1.-t)+self.radii[1]*t)*(0.94+0.012*s as f32)
    }
    fn point(&self,j:usize,i:usize,scale:f32,lift:f32)->Point{
        let a=self.angle(i);let r=self.radial(j,i)*scale;let mut p=add(self.center(j),
            add(mul(self.up,a.sin()*r),mul(self.side,a.cos()*r)));
        // The downed trunk rests against its actual terrain datum.
        p[1]=p[1].max(0.)+lift;p
    }
    fn cut(&self,out:&mut Vec<Face>,j:usize,grain:bool){
        let rings=if grain{vec![1.,0.86,0.70,0.57,0.41,0.27,0.13,0.]}else{vec![1.,0.70,0.29,0.]};
        let offset=mul(unit(sub(self.b,self.a)),if j==0{-0.012}else{0.012});
        for r in 0..rings.len()-1{for i in 0..self.sides{
            let k=(i+1)%self.sides;
            let mut q=[self.point(j,i,rings[r],0.),self.point(j,k,rings[r],0.),
                self.point(j,k,rings[r+1],0.),self.point(j,i,rings[r+1],0.)].map(|p|add(p,offset));
            if j!=0{q.reverse();}
            let color=if grain{shade(WOOD[r%4],0.9+0.025*((i*3+self.seed)%7)as f32)}
                else{shade(BARK[(r+2)%5],1.06)};
            out.push((q,color));
        }}
    }
    fn bark(&self,out:&mut Vec<Face>,moss:bool){
        for j in 0..self.segments{for i in 0..self.sides{
            let k=(i+1)%self.sides;
            let q=[self.point(j,i,1.,0.),self.point(j+1,i,1.,0.),
                self.point(j+1,k,1.,0.),self.point(j,k,1.,0.)];
            let index=(i*3+self.seed+(j/2)*2)%5;
            let color=if moss&&(i*7+j*3+self.seed)%9<3&&self.angle(i).sin()>0.54&&self.angle(k).sin()>0.54{
                [[0.19,0.29,0.10,1.],[0.31,0.42,0.14,1.],[0.26,0.36,0.11,1.]][(j+i)%3]
            }else{shade(BARK[index],0.96+0.02*((j+i)%4)as f32)};
            out.push((q,color));
            // Thin longitudinal bark fissures and irregular raised ridges,
            // anchored to the real taper rather than flat strip decals.
            // Leave the broad cut disks and moss pads unscarred.
            if moss&&((i*7+j*3+self.seed)%5!=0) {
                let u=0.16+0.06*((i*17+j/3)%6)as f32;
                let width=0.075+0.012*((i+j)%4)as f32;
                let a=lerp(self.point(j,i,1.006,0.),self.point(j,k,1.006,0.),u);
                let b=lerp(self.point(j+1,i,1.006,0.),self.point(j+1,k,1.006,0.),u+0.055);
                let c=lerp(self.point(j+1,i,1.006,0.),self.point(j+1,k,1.006,0.),u+width+0.055);
                let d=lerp(self.point(j,i,1.006,0.),self.point(j,k,1.006,0.),u+width);
                let start=0.01+0.05*((i+j)%3)as f32;
                let end=0.01+0.06*((i*2+j)%3)as f32;
                out.push(([lerp(a,b,start),lerp(a,b,1.-end),lerp(d,c,1.-end),lerp(d,c,start)],
                    shade(color,0.64+0.05*((j+i)%3)as f32)));
            }
        }}
    }
    fn cap(&self,out:&mut Vec<Face>,depth:f32){
        let lifted=|j,i|self.point(j,i,1.,depth*(0.75+0.05*((j*7+i*3+self.seed)%5)as f32));
        let clear=|j,i|self.point(j,i,1.,0.);
        let mid=|i|self.angle(i).sin()>0.39&&self.angle(i+1).sin()>0.39;
        for j in 0..self.segments{for i in 0..self.sides{
            if !mid(i){continue;}
            let k=(i+1)%self.sides;
            // Preserve the cut end's concentric rings: the overlying cap
            // is slightly inset from each longitudinal end.
            let start=if j==0{0.045}else{0.};
            let end=if j+1==self.segments{0.045}else{0.};
            let ends=|i|[lerp(lifted(j,i),lifted(j+1,i),start),lerp(lifted(j,i),lifted(j+1,i),1.-end)];
            let [a,b]=ends(i);let [d,c]=ends(k);
            out.push(([a,b,c,d],shade(SNOW,0.95+0.012*((j*7+i)%5)as f32)));
            if start>0. {
                let lo=lerp(clear(j,i),clear(j+1,i),start);
                let hi=lerp(clear(j,k),clear(j+1,k),start);
                out.push(([lo,a,d,hi],shade(SNOW,0.90)));
            }
            if end>0. {
                let lo=lerp(clear(j,i),clear(j+1,i),1.-end);
                let hi=lerp(clear(j,k),clear(j+1,k),1.-end);
                out.push(([hi,c,b,lo],shade(SNOW,0.89)));
            }
            if !mid((i+self.sides-1)%self.sides){
                out.push(([clear(j,i),clear(j+1,i),b,a],shade(SNOW,0.87)));
            }
            if !mid(k){
                out.push(([d,c,clear(j+1,k),clear(j,k)],shade(SNOW,0.88)));
            }
        }}
    }
}
pub(super) fn faces(width:f32,snow:bool)->Vec<Face>{
    let mut out=Vec::new();
    // The front-facing cut at the west end is recognizable in the actual
    // native projection. All original log roots and branches fit inside
    // the blocked four-glyph strip, rather than leaking onto the trail.
    let trunk=Tube::new([1.0,0.87,2.43],[width-1.0,0.69,1.61],[0.81,0.56],31,20,9);
    trunk.bark(&mut out,true);
    trunk.cut(&mut out,0,true);
    trunk.cut(&mut out,trunk.segments,false);
    let branches=[
        (0.27,[0.50,0.78,-0.72],0.19,0.072),
        (0.43,[-0.62,1.01,-0.53],0.23,0.083),
        (0.64,[0.75,0.58,0.72],0.20,0.068),
        (0.82,[-0.28,0.66,-0.55],0.17,0.062),
    ].map(|(t,offset,r0,r1)|{
        let mut a=lerp(trunk.a,trunk.b,t);a[1]+=0.34;
        Tube::new(a,add(a,offset),[r0,r1],(t*100.)as usize,12,3)
    });
    for b in &branches{b.bark(&mut out,false);b.cut(&mut out,b.segments,true);}
    if snow{
        trunk.cap(&mut out,0.095);
        for b in &branches{b.cap(&mut out,0.050);}
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn horizontal_trunk_is_closed_cedar_wood_with_inset_physical_winter_skin(){
        for width in [12.,16.]{
            let a=faces(width,false);let b=faces(width,true);
            assert!(a.len()>600);assert!(b.len()>a.len()+30);assert_eq!(a,b[..a.len()]);
            assert!(b.iter().flat_map(|f|f.0).all(|p|p[0]>0.&&p[0]<width&&p[1]>=0.&&p[1]<2.4&&p[2]>0.&&p[2]<4.));
            assert!(b[a.len()..].iter().all(|(q,c)|q.iter().all(|p|p[1]>0.8)&&c[0]>0.7));
            assert!(a.iter().any(|(q,c)|q.iter().all(|p|p[0]<1.12)&&c[0]>0.68&&c[2]<0.40),"exposed left-end annual rings");
        }
    }
}


