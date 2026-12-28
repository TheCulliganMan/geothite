//! Bare southern hardwoods in winter: distinct pale forked birch and broad
//! oak silhouettes. Branches occupy the original tree plot only; the open
//! crowns never introduce collision or change a native tree interaction.
use super::{Canopy, Tree, branch, radial};
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use std::f32::consts::TAU;

fn frosted(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, radius: f32, bark: Vec3) {
    let first = mesh.positions.len();
    branch(mesh, a, b, radius, bark);
    let frost = Vec3::new(0.83, 0.92, 1.);
    // Only upper branch facets bear snow, not entire stems or dangling twigs.
    for i in first..mesh.positions.len() {
        let amount = (mesh.normals[i][1] - 0.20).max(0.) * 0.93;
        let c = &mut mesh.colors[i];
        let rgb = Vec3::new(c[0], c[1], c[2]).lerp(frost, amount.min(0.76));
        c[0] = rgb.x;
        c[1] = rgb.y;
        c[2] = rgb.z;
    }
}

impl Canopy {
    pub(super) fn winter_hardwood(&self, mesh: &mut SurfaceMeshData, spacing: f32, species: Tree) {
        let birch=matches!(species,Tree::Birch|Tree::AtlasAspen);
        let willow=species==Tree::Willow;
        let crabapple=species==Tree::Crabapple;
        let maple=matches!(species,Tree::Maple|Tree::AtlasMaple);
        let elm=species==Tree::AtlasElm;
        let bark = if birch {
            Vec3::new(0.69, 0.65, 0.57)
        } else if willow { Vec3::new(0.24,0.17,0.11) }
        else if maple { Vec3::new(0.33,0.24,0.18) }
        else { Vec3::new(0.30, 0.22, 0.17) };
        let root = self.root;
        let h = self.height;
        let w = self.width;
        if birch {
            self.birch_trunk(mesh, spacing);
        } else {
            branch(mesh, root, root + Vec3::Y * h * 0.69, spacing * 0.106, bark);
        }
        // The lowest limbs are shorter; adult crown spreads unevenly and
        // forks into upward twigs, rather than a spokes-and-cones silhouette.
        for i in 0..9 {
            let a = self.phase + i as f32 * TAU * 0.381966;
            let tier = (i as f32) / 8.;
            let sweep = radial(a);
            let breadth=if willow {0.94} else if birch {0.64} else if crabapple {0.81}
                else if elm {0.74} else if maple {0.82} else {0.79};
            let spread=(0.88+0.12*(a*3.).sin())*breadth;
            let low=if willow {0.32} else if crabapple {0.29} else {0.36};
            let at=root+Vec3::Y*h*(low+0.32*tier);
            let elbow=at+sweep*w*spread*0.49+Vec3::Y*h*(0.11+0.04*(a*2.).cos());
            let lift=if willow {0.025-0.05*tier} else if elm {0.28-0.035*tier}
                else if crabapple {0.18-0.05*tier} else {0.23-0.055*tier};
            let tip=at+sweep*w*spread+Vec3::Y*h*lift;
            let r = spacing * (0.042 - 0.019 * tier);
            frosted(mesh, at, elbow, r, bark);
            frosted(mesh, elbow, tip, r * 0.67, bark);
            for (dir, sz) in [(-1., 0.92), (1., 1.0)] {
                let twig_start = elbow.lerp(tip, 0.29 + 0.12 * dir);
                let twig = twig_start
                    + radial(a + dir * 0.66) * w * 0.28 * sz
                    + Vec3::Y * h * (if willow {-0.13} else {0.13}+0.021*dir);
                frosted(mesh, twig_start, twig, r * 0.34, bark);
                let fork = twig + radial(a + dir * 1.10) * w * 0.12
                    + Vec3::Y * h * if willow {-0.07}else{0.06};
                frosted(mesh, twig, fork, r * 0.16, bark);
            }
        }
        // Irregular, two-leader top. Birch trunks taper to pale paper bark.
        let upper = root + Vec3::Y * h * 0.64;
        let crown = root + Vec3::Y * h * 0.98 + radial(self.phase + 0.6) * w * 0.23;
        frosted(mesh, upper, crown, spacing * 0.031, bark);
        frosted(
            mesh,
            upper + Vec3::Y * h * 0.07,
            root + Vec3::Y * h * 0.92 + radial(self.phase + 2.7) * w * 0.31,
            spacing * 0.023,
            bark,
        );
    }

    /// Tamarack is a deciduous conifer: its narrow rooted larch form
    /// retains branches but drops needles, rather than becoming a spruce.
    pub(super) fn winter_tamarack(&self,mesh:&mut SurfaceMeshData,spacing:f32) {
        let root=self.root;
        let h=self.height;
        let w=self.width;
        let bark=Vec3::new(0.29,0.19,0.12);
        frosted(mesh,root,root+Vec3::Y*h*0.98,spacing*0.083,bark);
        for layer in 0..6 {
            let t=layer as f32/5.;
            let y=0.24+0.63*t;
            let reach=w*(0.68-0.49*t);
            for j in 0..4 {
                let a=self.phase+layer as f32*0.73+j as f32*TAU/4.;
                let branch_root=root+Vec3::Y*h*y;
                let elbow=branch_root+radial(a)*reach*0.55+Vec3::Y*h*0.035;
                let tip=branch_root+radial(a)*reach+Vec3::Y*h*0.084;
                let r=spacing*(0.024-0.014*t);
                frosted(mesh,branch_root,elbow,r,bark);
                frosted(mesh,elbow,tip,r*0.61,bark);
                let side=if j%2==0{-1.}else{1.};
                let twig=elbow+radial(a+side*0.64)*reach*0.32+Vec3::Y*h*0.07;
                frosted(mesh,elbow,twig,r*0.36,bark);
            }
        }
    }
}
