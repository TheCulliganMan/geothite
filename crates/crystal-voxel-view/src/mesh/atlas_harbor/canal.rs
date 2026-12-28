//! Two detached piers flank the Duluth ship canal. All dimensions are in
//! movement squares from the lift bridge, with zero at the lake surface.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

use super::{GridGeometry, SurfaceMeshData, atlas_art};
use crate::mesh::modeled_interiors::architecture_box;
use crate::scenery_finish::ATLAS_PAINT_UV;

pub(super) const QUAY_HEIGHT: f32 = 0.44;

pub(super) fn append(surface: &mut SurfaceMeshData, [x, y, z]: [f32; 3], grid: &GridGeometry,snow:bool) {
    let u = grid.tile_width * 2.;
    let v = grid.tile_height * 2.;
    for side in [-1., 1.] {
        let outer = if side < 0. { 9.25 } else { 8.48 };
        let start = surface.positions.len();
        let mut stone = |a: f32, b: f32, lo: f32, hi: f32, n: f32, s: f32, color| {
            let left = x + side * a * u;
            let right = x + side * b * u;
            architecture_box(
                surface,
                [
                    left.min(right),
                    left.max(right),
                    y + v * lo,
                    y + v * hi,
                    z + n * v,
                    z + s * v,
                ],
                color,
            );
        };
        // Dark wet basalt below the joints, warm granite coping above.
        // Leave the towers' gold shoes and entire lower truss exposed.
        stone(4.94, outer, -0.3, 0.36, -5.76, 3.76, [0.105, 0.13, 0.16]);
        for i in 0..8 {
            let n = -5.8 + 1.2 * i as f32;
            let tone = [1., 0.91, 1.05, 0.95, 0.87][i % 5];
            stone(
                4.88,
                outer + 0.04,
                0.052,
                0.342,
                n,
                n + 1.18,
                [0.39 * tone, 0.32 * tone, 0.25 * tone],
            );
        }
        stone(
            4.84,
            outer + 0.08,
            0.344,
            QUAY_HEIGHT,
            -5.85,
            3.85,
            [0.59, 0.5, 0.39],
        );
        if snow {
            // Thin real drift over the dry granite coping, inset from the
            // dripping edges. The wet basalt, fenders and waterline stay bare.
            stone(4.9,outer+0.02,QUAY_HEIGHT,QUAY_HEIGHT+0.022,-5.81,3.81,[0.88,0.94,0.98]);
        }
        for [n, s] in [[-5.78, -1.32], [1.32, 3.78]] {
            stone(4.94, 6.19, 0.437, 0.468, n, s, [0.18, 0.36, 0.105]);
            if snow { stone(4.96,6.17,0.468,0.486,n+0.03,s-0.03,[0.92,0.96,0.99]); }
            for i in 0..2 {
                let d = n + 0.42 + i as f32 * (s - n - 0.84);
                // Creosoted buffers with iron straps fend off passing hulls.
                stone(4.73, 4.92, -0.1, 0.33, d, d + 0.14, [0.16, 0.072, 0.03]);
                stone(
                    4.72,
                    4.93,
                    0.24,
                    0.29,
                    d - 0.01,
                    d + 0.15,
                    [0.055, 0.068, 0.074],
                );
            }
        }
        surface.uvs[start..].fill(ATLAS_PAINT_UV);
        let mut prop = |key, offset: f32, d: f32, size: f32, yaw| {
            let first=surface.positions.len();
            atlas_art::append(
                surface,
                key,
                [x + side * offset * u, y + 0.467 * v, z + d * v],
                [u * size, v * size, v * size],
                yaw,
            );
            if snow { powder_on_prop(surface,first,y+0.467*v,v); }
        };
        for d in [-5.16, -1.84, 3.25] {
            // Turn a flat glass pane towards town for the native lamp pass.
            prop("lamp", 5.22, d, 0.81, FRAC_PI_6);
        }
        prop("bench", 5.82, -3.55, 1., -side * FRAC_PI_2);
        prop("fence", 5.05, -3.51, 1.22, FRAC_PI_2);
        for d in [-5.3, -2.34, 1.97, 2.52] {
            if !snow { prop("flowers", 5.78, d, 0.79, d); }
        }
        if snow {
            // The same four planter anchors retain small dry stems instead
            // of summer blossoms. No plants or objects move into the canal.
            for d in [-5.3,-2.34,1.97,2.52] {
                let cx=x+side*5.78*u;let cz=z+d*v;
                for (dx,dz,h) in [(-0.11,-0.06,0.13),(0.01,0.08,0.18),(0.12,-0.025,0.105)] {
                    let px=cx+dx*u;let pz=cz+dz*v;let first=surface.positions.len();
                    architecture_box(surface,[px-0.012*u,px+0.012*u,y+0.486*v,y+(0.486+h)*v,pz-0.012*v,pz+0.012*v],[0.43,0.30,0.17]);
                    surface.uvs[first..].fill(ATLAS_PAINT_UV);
                }
            }
        }
    }
}

// Atlas props are quads, sometimes a padded triangle. Lift only existing
// dry upward nonemissive faces; real window UV tags are never copied.
fn powder_on_prop(surface:&mut SurfaceMeshData,first:usize,base:f32,v:f32){
    let end=surface.positions.len();
    for i in (first..end).step_by(4){
        if i+4>end||surface.normals[i][1]<0.80||surface.positions[i..i+4].iter().any(|p|p[1]<base+0.075*v)
            ||surface.uvs[i..i+4].iter().any(|uv|*uv!=ATLAS_PAINT_UV){continue;}
        let mut points:[[f32;3];4]=surface.positions[i..i+4].try_into().unwrap();
        let normal=surface.normals[i];
        for p in &mut points {p[1]+=0.014*v;}
        let grain=((points[0][0]/v*0.37+points[0][2]/v*0.59).sin()+1.)*0.5;
        super::super::append_quad_colors(surface,points,normal,[ATLAS_PAINT_UV;4],[[0.87+grain*0.05,0.93+grain*0.035,0.97,1.];4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposed_canal_snow_caps_are_above_water_and_leave_shipping_lane_and_lamps_intact(){
        let grid=GridGeometry{width:64,height:64,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let center=[119.*16.,-2.,98.*16.];
        let mut clear=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();
        append(&mut clear,center,&grid,false);append(&mut snow,center,&grid,true);
        // The first wet base and all original coping panels are unchanged.
        assert_eq!(&clear.positions[..240],&snow.positions[..240]);
        let is_powder=|c:&[f32;4]|c[0]>0.85&&c[1]>0.92&&c[2]>0.95;
        assert!(snow.colors.iter().zip(&snow.positions).any(|(c,p)|is_powder(c)&&p[1]>center[1]+QUAY_HEIGHT*16.));
        assert!(snow.positions.iter().all(|p|(p[0]/16.-119.).abs()>=4.71&&p[2]>92.*16.));
        let lower=|m:&SurfaceMeshData|m.positions.iter().zip(&m.colors).filter(|(p,_)|p[1]<=center[1]).map(|(p,c)|(*p,*c)).collect::<Vec<_>>();
        assert_eq!(lower(&clear),lower(&snow));
        let lamp_positions=|m:&SurfaceMeshData|{
            let mut lamps=crate::city_lights::collect(m).iter().map(|l|l.position.to_array().map(f32::to_bits)).collect::<Vec<_>>();
            lamps.sort_unstable();lamps
        };
        assert_eq!(lamp_positions(&clear),lamp_positions(&snow));
    }
    #[test]
    fn canal_leaves_a_clear_shipping_lane_and_lights_both_piers() {
        let mut mesh = SurfaceMeshData::default();
        let grid = GridGeometry {
            width: 64,
            height: 64,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        append(&mut mesh, [119. * 16., -2., 98. * 16.], &grid,false);
        assert!(mesh.positions.len() < 80_000);
        for &[x, _, z] in &mesh.positions {
            assert!((x / 16. - 119.).abs() >= 4.71);
            assert!(z > 92. * 16.);
        }
        let lights = crate::city_lights::collect(&mesh);
        for side in [-1., 1.] {
            assert!(
                lights
                    .iter()
                    .any(|light| (light.position.x - 119. * 16.) * side > 0.)
            );
        }
    }
}
