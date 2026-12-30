//! Compact spruce and cedar windbreaks for exact native source pine
//! plots. Closed serrated needle fans build genuine overlapping branches,
//! not stacked round tier volumes. Snow paints the same needle geometry.
use super::{Canopy, branch, caps, radial, vertex, native_crown::Cluster};
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use std::f32::consts::TAU;

// Main spruce spray has a jagged, pointed outline; cedar carries flatter
// branching fans with a forked terminal. Both are closed three-dimensional
// shells, with two raised/lowered poles and the same LOD contract as the
// authored branch sprays. The branches do not become cards in winter.
pub(super) const SPRUCE:[(f32,f32,f32);12]=[
    (0.,0.,0.),(0.25,-0.94,-0.18),(0.45,-0.48,0.12),(0.61,-1.05,-0.24),
    (0.57,-0.30,0.10),(0.88,-0.48,-0.21),(0.74,-0.14,0.06),(1.,0.,-0.05),
    (0.71,0.27,0.16),(0.85,0.83,-0.24),(0.42,0.54,0.10),(0.32,1.03,-0.18),
];
pub(super) const CEDAR:[(f32,f32,f32);12]=[
    (0.,0.,0.),(0.22,-0.71,-0.08),(0.42,-0.96,-0.12),(0.54,-0.52,0.07),
    (0.80,-0.87,-0.15),(0.72,-0.22,0.10),(1.,-0.10,-0.02),(0.79,0.31,0.03),
    (0.92,0.64,-0.09),(0.53,0.56,0.14),(0.48,1.03,-0.11),(0.24,0.79,-0.14),
];
const LATERAL:[(f32,f32,f32);8]=[
    (0.,0.,0.),(0.36,-0.95,-0.12),(0.73,-0.74,-0.19),(0.63,-0.22,0.13),
    (1.,0.,-0.05),(0.64,0.32,0.14),(0.78,0.91,-0.18),(0.32,0.82,-0.13),
];

pub(super) fn needles(mesh:&mut SurfaceMeshData,base:Vec3,tip:Vec3,width:f32,depth:f32,
           outline:&[(f32,f32,f32)],green:Vec3,snow:bool,phase:f32) {
    let axis=(tip-base).normalize();
    let side=Vec3::Y.cross(axis).normalize_or(Vec3::X);
    let up=axis.cross(side);
    let rib=base.lerp(tip,0.43);
    let pitch=side.x*0.11+side.z*0.095;
    let first=mesh.positions.len()as u32;
    vertex(mesh,rib-up*depth*0.74,-up,green*Vec3::new(0.41,0.48,0.48));
    for &(t,x,y) in outline {
        let p=base.lerp(tip,t)+side*(x*width)+up*(depth*(y+pitch*x));
        let n=(side*x+up*(0.25+y)+axis*((t-0.43)*2.)).normalize();
        let dry=green*(0.64+0.54*t+0.20*y+0.07*(t*9.+phase).sin());
        let frost=if snow {
            // The serrated ends and dark undersides retain real needles.
            // Snow is thick on the raised midrib and only catches some
            // upper margins; it never changes their shape or footprint.
            ((n.y-0.18)*1.1).clamp(0.,0.68)*(0.45+0.40*(t*8.+phase).sin().powi(2))
        }else{0.};
        vertex(mesh,p,n,dry.lerp(Vec3::new(0.82,0.91,0.98),frost));
    }
    let up_ink=green*1.28+Vec3::new(0.043,0.052,0.012);
    let frost=if snow {((up.y-0.08)*1.05).clamp(0.,0.92)*(0.78+0.17*phase.cos().powi(2))}else{0.};
    let last=mesh.positions.len()as u32;
    vertex(mesh,rib+up*depth,up,up_ink.lerp(Vec3::new(0.87,0.95,1.),frost));
    caps(mesh,first,last,outline.len()as u32);
}

impl Canopy {
    pub(super) fn dense_screen(&mut self,mesh:&mut SurfaceMeshData,cedar:bool,snow:bool) {
        let h=self.height;let w=self.width;let root=self.root;
        let bark=if cedar {Vec3::new(0.205,0.119,0.071)}else{Vec3::new(0.178,0.092,0.046)};
        branch(mesh,root,root+Vec3::Y*h*0.96,w*0.057,bark);
        // Preserve the exact compact source crown envelope and height.
        // The lower boughs overlap; upper leaders narrow and lift instead
        // of forming disconnected solid discs. Cedar has fewer, broader
        // flatter fans; spruce has clustered pointed terminal sprays.
        let tiers:&[(f32,f32,f32,usize)]=if cedar {
            &[(0.21,0.45,0.055,8),(0.32,0.46,0.052,8),(0.44,0.41,0.048,7),
                (0.57,0.34,0.045,6),(0.70,0.27,0.039,6),(0.82,0.17,0.030,5)]
        }else{
            &[(0.20,0.51,0.063,8),(0.31,0.50,0.060,7),(0.42,0.45,0.054,7),
                (0.53,0.39,0.050,6),(0.65,0.31,0.043,6),(0.76,0.21,0.035,5),
                (0.87,0.12,0.025,4)]
        };
        let foliage=if cedar {Vec3::new(0.061,0.255,0.122)}else{Vec3::new(0.034,0.211,0.111)};
        let profile=if cedar{&CEDAR[..]}else{&SPRUCE[..]};
        for (k,&(level,radius_ratio,thick,count)) in tiers.iter().enumerate(){
            let radius=w*radius_ratio;
            for j in 0..count{
                let a=self.phase+k as f32*2.39+j as f32*TAU/count as f32;
                let axis=radial(a);let side=Vec3::Y.cross(axis);
                let fork=(a*3.17+self.phase).sin();
                let lift=if cedar{0.018+0.036*level}else{-0.055+0.095*level};
                let base=root+Vec3::Y*h*(level+0.015*fork)+axis*w*0.018;
                let span=axis*radius*(0.94+0.055*fork)+Vec3::Y*h*(lift+0.019*fork);
                let tip=base+span;
                let green=foliage*(0.86+level*0.45+0.09*fork);
                branch(mesh,base,base+span*0.78,w*0.012,bark*0.83);
                self.detail.mark(mesh,Cluster::Spray);
                needles(mesh,base,tip,radius*if cedar{0.40}else{0.34},h*thick,profile,green,snow,a);
                for sign in [-1.,1.] {
                    let end=base+axis*radius*(0.67+0.045*sign*fork)
                        +side*sign*radius*(0.37+if cedar{0.07}else{0.0})
                        +Vec3::Y*h*(lift*0.65-0.014+0.016*sign*fork);
                    self.detail.mark(mesh,Cluster::Lateral);
                    needles(mesh,base+span*0.27,end,radius*if cedar{0.19}else{0.16},
                        h*thick*0.72,&LATERAL,green*(0.92+sign*0.09),snow,a+sign);
                }
            }
            // Three shorter, rising live shoots fill the gaps toward the
            // leader. Their overlapping serrated shells hide a bare pole
            // in the middle without rebuilding a blunt circular tier.
            for j in 0..3 {
                let a=self.phase+k as f32*2.39+(j as f32+0.41)*TAU/3.;
                let base=root+Vec3::Y*h*(level-0.025);
                let tip=base+radial(a)*radius*0.48+Vec3::Y*h*(0.067+0.018*(a*3.).sin());
                self.detail.mark(mesh,Cluster::Spray);
                needles(mesh,base,tip,radius*0.27,h*(thick*0.84),profile,
                    foliage*(0.81+0.42*level),snow,a);
            }
        }
        // Tall, true narrow leader and two shorter live terminal forks.
        // Retain the original one-height top datum, no oversized crown.
        let leader=root+Vec3::Y*h*0.80;
        for j in 0..3 {
            let a=self.phase+j as f32*TAU/3.;
            let tip=root+Vec3::Y*h*(1.-j as f32*0.017)+radial(a)*w*(0.018+j as f32*0.018);
            self.detail.mark(mesh,Cluster::Spray);
            needles(mesh,leader,tip,w*0.053,h*0.026,profile,foliage*1.37,snow,a);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::foliage::{GroveFamily, Tree};
    #[test]
    fn serrated_source_needles_are_closed_and_outward_wound() {
        for profile in [&SPRUCE[..],&CEDAR[..],&LATERAL[..]] {
            for tip in [Vec3::new(0.7,-0.1,0.1),Vec3::new(-0.4,0.12,0.6),Vec3::new(0.03,0.7,0.03)] {
                let mut m=SurfaceMeshData::default();
                needles(&mut m,Vec3::ZERO,tip,0.2,0.15,profile,Vec3::new(0.05,0.22,0.12),true,0.3);
                for tri in m.indices.chunks_exact(3) {
                    let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|Vec3::from_array(m.positions[i as usize]));
                    let n=Vec3::from_array(m.normals[tri[0]as usize]);
                    assert!((b-a).cross(c-a).dot(n)>0.);
                }
            }
        }
    }

    #[test]
    fn both_source_conifers_keep_real_closed_fans_and_bounded_lod_in_both_seasons(){
        use super::super::native_crown::NativeCrown;
        let bounds=|m:&SurfaceMeshData|m.positions.iter().fold(
            (Vec3::splat(f32::INFINITY),Vec3::splat(f32::NEG_INFINITY)),
            |(lo,hi),p|(lo.min(Vec3::from_array(*p)),hi.max(Vec3::from_array(*p))));
        for cedar in [false,true] {
            let make=||Canopy{root:Vec3::ZERO,width:1.84,height:3.4,phase:0.7,detail:NativeCrown::default()};
            let mut dry=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();
            let mut a=make();let mut b=make();
            a.dense_screen(&mut dry,cedar,false);b.dense_screen(&mut snow,cedar,true);
            assert_eq!(dry.positions,snow.positions);assert_eq!(dry.indices,snow.indices);
            assert_eq!(dry.normals,snow.normals);
            assert!(dry.positions.len()<2900);
            assert!(snow.colors.iter().filter(|c|c[1]>c[0]*1.25&&c[1]>c[2]*1.16).count()>dry.positions.len()/4);
            assert!(snow.colors.iter().filter(|c|c[0]>0.45&&c[2]>0.60).count()>32);
            let (lo,hi)=bounds(&dry);assert!((hi-lo).x>1.30&&(hi-lo).z>1.30);
            assert!(dry.positions.iter().all(|p|p[1]>=0.&&p[1]<=3.45&&p[0].hypot(p[2])<=1.84*0.53));
            let n=dry.positions.len();dry.cutaway_ranges.push(0..n);
            let distant=a.detail.distant(&dry);
            assert_eq!(bounds(&distant),bounds(&dry));assert!(distant.positions.len()+100<dry.positions.len());
        }
    }

    #[test]
    fn source_screen_geometry_dense_low_snow_and_plain_share_anchors() {
        let mut dry = SurfaceMeshData::default();
        let mut snow = SurfaceMeshData::default();
        // Compare the actual new crown model rather than a seasonal
        // understory/root shelf which intentionally may change at ground.
        let canopy = || Canopy {
            root: Vec3::ZERO,
            width: 2.,
            height: 3.4,
            phase: 0.5,
            detail: Default::default(),
        };
        canopy().dense_screen(&mut dry, false, false);
        canopy().dense_screen(&mut snow, false, true);
        assert_eq!(dry.positions, snow.positions);
        assert_eq!(dry.indices, snow.indices);
        assert_ne!(dry.colors, snow.colors);
        let max = dry.positions.iter().map(|p| p[1]).fold(0.0_f32, f32::max);
        assert!(max < 4.4 && max > 2.5);
        assert!(
            dry.positions
                .iter()
                .filter(|p| p[1] > max * 0.2 && p[1] < max * 0.45)
                .map(|p| p[0].abs())
                .fold(0.0_f32, f32::max)
                > 0.65
        );
        assert!(dry.positions.len() < 3000);
        assert_eq!(
            GroveFamily::from_code(
                GroveFamily::Minnesota {
                    tree: Tree::ScreenSpruce,
                    kanto: false
                }
                .code()
            ),
            Some(GroveFamily::Minnesota {
                tree: Tree::ScreenSpruce,
                kanto: false
            })
        );
    }
}
