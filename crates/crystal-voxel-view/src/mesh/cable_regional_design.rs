//! Expanded Northstar Link Club's exact original Cable Club source
//! shells, refitted as an integrated clinic-grade network facility.
//! Keep sparse owner masks and legacy Kanto artwork unchanged.
use super::{SurfaceMeshData, append_quad, append_solid_quad, modeled_interiors::architecture_box};
use bevy::prelude::Vec3;
type Paint = [f32; 3];
const DARK: Paint = [0.045, 0.10, 0.15];
const PEARL: Paint = [0.84, 0.76, 0.58];
const METAL: Paint = [0.26, 0.35, 0.49];
const BRONZE: Paint = [0.70, 0.46, 0.20];
const BLUE: Paint = [0.115, 0.23, 0.42];
const GLASS: Paint = [0.13, 0.37, 0.46];
const SCREEN: Paint = [0.12, 0.43, 0.45];
const WHITE: Paint = [0.88, 0.86, 0.68];

/// Use the same absolute source-coordinate glaze as the authored Link Club
/// lobby floor finish. The original sparse network owns these floor cells.
pub(super) fn floor_cell(mesh: &mut SurfaceMeshData, [w,e,n,s]: [f32;4], world:[i32;2]) {
    let u=84050.+world[0] as f32*8.;
    let v=10000.+1024.*5.+world[1] as f32*8.;
    append_quad(mesh, [[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]], [0.,1.,0.],
        [[u,v],[u,v+8.],[u+8.,v+8.],[u+8.,v]], [1.;4]);
}
struct Volume<'a> {
    out: &'a mut SurfaceMeshData,
    origin: [f32; 2],
    scale: [f32; 3],
}
impl Volume<'_> {
    fn p(&self, v: [f32; 3]) -> [f32; 3] {
        [
            self.origin[0] + v[0] * self.scale[0],
            v[1] * self.scale[1],
            self.origin[1] + v[2] * self.scale[2],
        ]
    }
    fn box_(&mut self, b: [f32; 6], c: Paint) {
        let a = self.p([b[0], b[2], b[4]]);
        let d = self.p([b[1], b[3], b[5]]);
        architecture_box(self.out, [a[0], d[0], a[1], d[1], a[2], d[2]], c);
    }
    fn face(&mut self, q: [[f32; 3]; 4], c: Paint) {
        let q = q.map(|v| self.p(v));
        let normal = (Vec3::from_array(q[1]) - Vec3::from_array(q[0]))
            .cross(Vec3::from_array(q[2]) - Vec3::from_array(q[0]))
            .normalize()
            .to_array();
        append_solid_quad(self.out, q, normal, [c[0], c[1], c[2], 1.]);
    }
}
pub(super) fn partition(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    unit: f32,
    accent: Paint,
    short: bool,
) {
    // All normalized points stay inside the original 16x48/64 footprint.
    // A wide, low plinth communicates the blocked edge; slender insulated
    // metal wall rises from inside it instead of a thick rectangular block.
    let [w, e, n, s] = bounds;
    let d = if short { 48. } else { 64. };
    let mut h = Volume {
        out,
        origin: [w, n],
        scale: [(e - w) / 16., unit, (s - n) / d],
    };
    h.box_([0.55, 15.45, 0., 0.8, 0.4, d - 0.4], DARK);
    h.box_([1.2, 14.8, 0.8, 1.45, 0.65, d - 0.65], METAL);
    for side in [-1., 1.] {
        let x = 8. + side * 3.0;
        let q = [
            [8. + side * 6.1, 1.45, 0.8],
            [8. + side * 6.1, 1.45, d - 0.8],
            [x, 2.7, d - 0.8],
            [x, 2.7, 0.8],
        ];
        h.face(
            if side < 0. {
                q
            } else {
                [q[3], q[2], q[1], q[0]]
            },
            PEARL,
        );
    }
    h.box_([5., 11., 1.45, 10.2, 1.0, d - 1.0], BLUE);
    // Brass shoe rail and blue-steel uprights read like the original
    // colorful network bays, rather than blank hospital partitions.
    for x in [4.56,11.21] {
        h.box_([x,x+0.23,1.90,2.37,1.15,d-1.15],BRONZE);
        h.box_([x,x+0.23,9.22,9.55,1.15,d-1.15],BRONZE);
    }
    // Slightly raised insulated panel runs, with a complete clear upper
    // band of framed smoked glass. Panels differ by actual service colors.
    let n = (d / 16.) as usize;
    for i in 0..n {
        let a = 0.8 + (d - 1.6) * i as f32 / n as f32;
        let b = 0.8 + (d - 1.6) * (i + 1) as f32 / n as f32;
        for x in [4.75, 11.0] {
            h.box_([x, x + 0.25, 2.75, 9.55, a + 0.55, b - 0.45], DARK);
        }
        for x in [4.58, 11.25] {
            h.box_([x, x + 0.17, 3.15, 9.2, a + 0.95, b - 0.80], PEARL);
            h.box_([x, x + 0.17, 8.15, 8.73, a + 1.2, b - 1.05], accent);
        }
        h.box_([5.4, 10.6, 10.2, 10.55, a + 0.2, b - 0.2], DARK);
        h.box_([5.4, 10.6, 14.06, 14.45, a + 0.2, b - 0.2], DARK);
        // Real bevel on both glass edges, reflection band within metal.
        h.box_([6.15, 9.85, 10.55, 14.06, a + 0.65, b - 0.65], GLASS);
        for (x, offset) in [(6.13, -0.015), (9.85, 0.015)] {
            let q = [
                [x + offset, 10.75, a + 1.1],
                [x + offset, 10.75, a + 2.1],
                [x + offset, 13.65, b - 2.4],
                [x + offset, 13.65, b - 3.4],
            ];
            h.face(
                if offset < 0. {
                    q
                } else {
                    [q[3], q[2], q[1], q[0]]
                },
                [0.45, 0.62, 0.66],
            );
        }
        for z in [a, b - 0.6] {
            h.box_([5.10, 10.90, 2.5, 14.7, z, z + 0.6], METAL);
        }
    }
    h.box_([4.45, 11.55, 9.75, 10.27, 0.8, d - 0.8], METAL);
    h.box_([4.25, 11.75, 14.45, 15.1, 0.55, d - 0.55], METAL);
    h.box_([4.8, 11.2, 15.1, 15.68, 0.75, d - 0.75], PEARL);
    h.box_([5.15,10.85,15.68,15.87,1.10,d-1.10], BRONZE);
    for z in [0.7, d - 1.2] {
        h.box_([4.3, 11.7, 1.6, 15.12, z, z + 0.5], METAL);
        // Endplates face the player aisle, show purposeful service badge
        // and a stainless ventilation strip rather than an empty slab.
        h.box_([5.1, 10.9, 3.1, 9.4, z - 0.08, z + 0.58], DARK);
        h.box_([5.5, 10.5, 7.3, 9.0, z - 0.10, z + 0.60], accent);
        for y in [3.8, 4.7, 5.6] {
            h.box_([6.0, 10.0, y, y + 0.22, z - 0.13, z + 0.63], PEARL);
        }
    }
}
pub(super) fn console(out: &mut SurfaceMeshData, bounds: [f32; 4], unit: f32, accent: Paint) {
    let [w, e, n, s] = bounds;
    let mut h = Volume {
        out,
        origin: [w, n],
        scale: [(e - w) / 16., unit, (s - n) / 32.],
    };
    // The northwest eight pixels are real source negative space. Every
    // wide station volume starts at z>=8; only its right return reaches
    // toward native source row 2.
    h.box_([0.8, 15.2, 0., 1.3, 8.3, 31.7], DARK);
    h.box_([1.6, 14.4, 1.3, 2.1, 9.1, 31.1], METAL);
    h.box_([9.1, 14.8, 0., 9.0, 0.8, 10.1], DARK);
    h.box_([3.4, 12.6, 2.1, 10.3, 11.9, 28.5], BLUE);
    h.box_([4.1, 11.9, 3.0, 8.7, 28.5, 28.75], DARK);
    h.box_([4.65, 11.35, 3.8, 5.4, 28.75, 28.88], accent);
    h.box_([4.9, 11.1, 6.05, 6.85, 28.76, 29.04], METAL);
    // The reader tray belongs to the old counter, now with physical
    // control keys, inset card slot and an actual angled display.
    h.box_([0.9, 15.1, 10.25, 11.6, 12.4, 31.1], PEARL);
    h.box_([1.35,14.65,10.68,10.98,31.10,31.32], BRONZE);
    h.box_([1.60,14.40,10.98,11.27,31.10,31.36], accent);
    h.box_([2.1, 13.9, 11.6, 12.0, 24.0, 30.1], DARK);
    for i in 0..4 {
        let x = 3.2 + i as f32 * 2.4;
        h.box_(
            [x, x + 1.96, 12.0, 12.15, 25.0, 27.0],
            if i == 3 { accent } else { METAL },
        );
    }
    h.box_([4.1, 11.9, 12.1, 12.35, 28.1, 28.7], METAL);
    // Slanted clinical display with molded side cheeks, recessed glass,
    // narrow status line and source-specific colored service strip.
    h.box_([2.2, 13.8, 11.65, 19.1, 12.5, 16.4], DARK);
    h.box_([2.1, 13.9, 11.65, 13.2, 13.6, 23.0], DARK);
    let pt = |x: f32, t: f32, off: f32| [x, 13.2 + 6.0 * t, 23.0 - 6.25 * t + off];
    h.face(
        [
            pt(2.1, 0., 0.),
            pt(13.9, 0., 0.),
            pt(13.9, 1., 0.),
            pt(2.1, 1., 0.),
        ],
        METAL,
    );
    h.face(
        [
            pt(3.0, 0.11, 0.04),
            pt(13.0, 0.11, 0.04),
            pt(13.0, 0.91, 0.04),
            pt(3.0, 0.91, 0.04),
        ],
        DARK,
    );
    h.face(
        [
            pt(3.45, 0.19, 0.07),
            pt(12.55, 0.19, 0.07),
            pt(12.55, 0.85, 0.07),
            pt(3.45, 0.85, 0.07),
        ],
        SCREEN,
    );
    for i in 0..3 {
        let x = 4.05 + i as f32 * 2.8;
        h.face(
            [
                pt(x, 0.25, 0.09),
                pt(x + 1.95, 0.25, 0.09),
                pt(x + 1.95, 0.27 + 0.16 * (i as f32 + 1.), 0.09),
                pt(x, 0.27 + 0.16 * (i as f32 + 1.), 0.09),
            ],
            WHITE,
        );
    }
    h.face(
        [
            pt(3.45, 0.78, 0.10),
            pt(12.55, 0.78, 0.10),
            pt(12.55, 0.85, 0.10),
            pt(3.45, 0.85, 0.10),
        ],
        accent,
    );
    h.box_([2.2, 13.8, 19.1, 19.5, 12.4, 16.6], PEARL);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registered_glaze_keeps_true_floor_height_and_source_phase() {
        let mut mesh=SurfaceMeshData::default();
        floor_cell(&mut mesh,[12.,20.,24.,32.],[9,11]);
        assert_eq!(mesh.positions,vec![[12.,0.,24.],[12.,0.,32.],[20.,0.,32.],[20.,0.,24.]]);
        assert_eq!(mesh.uvs[0],[84050.+72.,10000.+5120.+88.]);
        assert_eq!(mesh.uvs[2],[84050.+80.,10000.+5120.+96.]);
    }
}
