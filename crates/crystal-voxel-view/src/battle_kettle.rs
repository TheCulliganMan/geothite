//! Devil's Kettle native encounter stage. The exact map chooses this
//! original volcanic gorge, not the generic Lake Superior lighthouse.
//! Coordinates use the same existing camera-relative battle basis, with
//! the safe battler datum unchanged and all falls behind the fight zone.
use super::{BATTLE_LAYER, BattleViewStatus, SurfaceMeshData, triangle};
use crate::ReducedMotion;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

const RIGHT: Vec3 = Vec3::new(0.830, 0., -0.558);
const BACK: Vec3 = Vec3::new(-0.558, 0., -0.830);
const WATER: [f32; 4] = [0.038, 0.285, 0.325, 1.];
const CLIFF: [f32; 4] = [0.24, 0.31, 0.34, 1.];
const FALLS: [(f32, f32, f32); 2] = [(-4.5, 2.55, 6.4), (2.1, 4.60, 8.1)];
const EXTENT: f32 = 44.;
fn p(x: f32, d: f32, y: f32) -> Vec3 {
    RIGHT * x + BACK * d + Vec3::Y * y
}
fn hash(i: u32) -> f32 {
    let a = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((a ^ (a >> 13)).wrapping_mul(2_249_682_519) >> 8) as f32 / 16_777_216.
}
fn quad(m: &mut SurfaceMeshData, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: [f32; 4]) {
    triangle(m, a, b, c, col);
    triangle(m, a, c, d, col);
}
fn tint(base: [f32; 4], f: f32) -> [f32; 4] {
    [base[0] * f, base[1] * f, base[2] * f, base[3]]
}
fn ground_tri(m: &mut SurfaceMeshData, a: Vec3, b: Vec3, c: Vec3, col: [f32; 4]) {
    let start = m.uvs.len();
    triangle(m, a, b, c, col);
    for (uv, xyz) in m.uvs[start..].iter_mut().zip([a, b, c]) {
        *uv = [xyz.dot(RIGHT) * 0.18, xyz.dot(BACK) * 0.18];
    }
}
fn shore(x: f32) -> f32 {
    3.9 + 0.55 * (x * 0.49).sin() + 0.30 * (x * 1.31 + 0.4).cos()
}
fn cliff_depth(x: f32) -> f32 {
    // A sinuous, concave gorge: a central cleft and projecting shoulders.
    9.8 + 0.88 * (x * 0.27).cos() + 0.48 * (x * 1.14).sin() - (x.abs() - 7.).max(0.) * 0.32
}
fn cliff_top(x: f32) -> f32 {
    let ridge = 11.1 + 2.4 * (x * 0.19 + 0.8).sin() + 1.35 * (x * 0.47).cos();
    let mut top = ridge;
    for &(cx, w, h) in &FALLS {
        let q = ((x - cx).abs() / (w * 0.75)).clamp(0., 1.);
        let s = q * q * (3. - 2. * q);
        top = top.min((h - 0.10) * (1. - s) + ridge * s);
    }
    top
}
fn fall_depth(x: f32) -> f32 {
    // Plunge faces project in front of the solid rock and follow its lip.
    cliff_depth(x) - 1.15
}
fn shelf(ground: &mut SurfaceMeshData, m: &mut SurfaceMeshData) {
    // The playable datum is unchanged. Extend the natural bank beneath
    // every camera ray, beyond the old visibly finite rectangle.
    for i in 0..88 {
        let x = -EXTENT + i as f32;
        let xx = x + 1.;
        for j in 0..30 {
            let t = j as f32 / 30.;
            let q = (j + 1) as f32 / 30.;
            let d = -EXTENT + (shore(x) + EXTENT) * t;
            let dd = -EXTENT + (shore(x) + EXTENT) * q;
            let e = -EXTENT + (shore(xx) + EXTENT) * t;
            let ee = -EXTENT + (shore(xx) + EXTENT) * q;
            // Distinct charcoal bedrock slabs and fine shingle are carried
            // by the new shelf material. Keep broad vertex tint restrained
            // and let the actual shore darken, not the entire combat floor.
            let wet = ((d - shore(x) + 1.7) / 1.7).clamp(0., 1.);
            let moss = ((x * 0.53 + d * 0.42).sin() * 0.5
                + (x * 0.23 - d * 0.81).cos() * 0.5 + 0.18)
                .clamp(0., 1.) * wet;
            let mineral = 0.021 * (x * 0.37 - d * 0.61).sin();
            let color = tint([
                0.64 - wet * 0.10 - moss * 0.055 + mineral,
                0.65 - wet * 0.075 + moss * 0.035,
                0.62 - wet * 0.07 - moss * 0.045,
                1.,
            ],0.98 + 0.035 * hash(i * 29 + j));
            ground_tri(
                ground,
                p(x, d, 0.07),
                p(xx, e, 0.07),
                p(xx, ee, 0.07),
                color,
            );
            ground_tri(
                ground,
                p(x, d, 0.07),
                p(xx, ee, 0.07),
                p(x, dd, 0.07),
                color,
            );
        }
        quad(
            m,
            p(x, shore(x), -0.53),
            p(xx, shore(xx), -0.48),
            p(xx, shore(xx), 0.07),
            p(x, shore(x), 0.07),
            tint(CLIFF, 0.65),
        );
    }
}
fn basin(m: &mut SurfaceMeshData) {
    // The Brule River continues behind terrain and out of frame. Wet
    // turquoise shallows become a deep slate-green main channel.
    for i in 0..88 {
        let x = -EXTENT + i as f32;
        let xx = x + 1.;
        for j in 0..24 {
            let a = j as f32 / 24.;
            let b = (j + 1) as f32 / 24.;
            let z = shore(x) + (28. - shore(x)) * a;
            let zz = shore(x) + (28. - shore(x)) * b;
            let w = shore(xx) + (28. - shore(xx)) * a;
            let ww = shore(xx) + (28. - shore(xx)) * b;
            // Shared vertex color follows the real shallow-to-deep current.
            // No random opaque triangular turquoise plates on the water.
            let at = |x: f32, d: f32, t: f32| {
                let depth = ((d - shore(x)) / 7.).clamp(0., 1.);
                let wave = 0.11 * (x * 1.3 - d * 0.92).sin()
                    + 0.07 * (x * 0.35 + d * 1.6).cos();
                let a = tint(WATER, 1.14 - 0.28 * depth + wave * (1. - t * 0.5));
                (p(x,d,-0.10),Vec3::Y,a)
            };
            let (a,b,c,d)=(at(x,z,a),at(xx,w,a),at(xx,ww,b),at(x,zz,b));
            flowing_triangle(m,[a,b,c]);
            flowing_triangle(m,[a,c,d]);
        }
    }
    for i in 0..440 {
        // Curved current filaments, narrow and tapered, with restrained
        // reflection shades; unlike the old straight stippled dots.
        let x = (hash(i * 9 + 3) - 0.5) * 58.;
        let d = shore(x) + 0.25 + hash(i * 7 + 7) * 7.0;
        let l = 0.22 + hash(i * 13 + 19) * 1.52;
        let bend = 0.09 * (i as f32 * 0.9).sin();
        let width = 0.015 + hash(i * 17 + 81) * 0.045;
        let shade = 0.73 + hash(i + 379) * 0.35;
        let edge = tint(WATER,1.0);
        let glint = tint([0.17,0.42,0.445,1.],shade);
        let at = |t: f32, side: f32| {
            let sweep = t*(0.20 + 0.21 * (x * 0.3).sin()) + bend*(t*std::f32::consts::PI).sin();
            let ww = width * (t*std::f32::consts::PI).sin();
            (p(x+l*t,d+sweep+side*ww,-0.082),Vec3::Y,if side==0. {glint}else{edge})
        };
        for k in 0..3 {
            let a=k as f32/3.;let b=(k+1) as f32/3.;
            flowing_triangle(m,[at(a,0.),at(a,-1.),at(b,0.)]);
            flowing_triangle(m,[at(a,-1.),at(b,-1.),at(b,0.)]);
            flowing_triangle(m,[at(a,0.),at(b,0.),at(a,1.)]);
            flowing_triangle(m,[at(a,1.),at(b,0.),at(b,1.)]);
        }
    }
}
fn wall(m: &mut SurfaceMeshData, stone: &mut SurfaceMeshData) {
    // A continuous rough bedrock face, not disconnected pyramids or a
    // masonry grid. Continuous shared vertices prevent open seams.
    // Each stratum has variable thickness and weathering; the upper lip
    // climbs through fractured outcrops and moss into wooded shoulders.
    const BANDS: [f32; 9] = [0., 0.095, 0.23, 0.29, 0.46, 0.60, 0.76, 0.86, 1.];
    let rock = [
        [0.26, 0.29, 0.29, 1.],
        [0.45, 0.43, 0.39, 1.],
        [0.33, 0.36, 0.36, 1.],
        [0.47, 0.40, 0.33, 1.],
        [0.36, 0.42, 0.40, 1.],
        [0.49, 0.46, 0.38, 1.],
        [0.32, 0.43, 0.29, 1.],
        [0.42, 0.48, 0.29, 1.],
    ];
    let node = |i: u32, k: usize| {
        let nominal = -EXTENT + i as f32;
        let x = nominal + 0.24 * (hash(i * 997 + k as u32 * 63) - 0.5);
        let t = BANDS[k];
        let h = cliff_top(x);
        let y = -0.45 + t * (h + 0.45) + 0.43 * (x * 0.6 + k as f32).sin() * (4. * t * (1. - t));
        let mut d = cliff_depth(x)
            + 0.85 * t
            + 0.64 * (x * 0.88 + k as f32 * 1.6).sin()
            + 0.31 * (hash(i * 127 + k as u32 * 79) - 0.5);
        // The active waterfalls occupy eroded gullies, never hidden by
        // an accidental rock tooth. Their channels remain physically cut.
        for &(cx, w, h) in &FALLS {
            if (x - cx).abs() < w * 0.62 && y < h + 0.3 {
                d = d.max(fall_depth(cx) + 0.82);
            }
        }
        p(x, d, y)
    };
    for i in 0..88u32 {
        let x = -EXTENT + i as f32;
        for k in 0..8 {
            let a = node(i, k);
            let b = node(i + 1, k);
            let c = node(i + 1, k + 1);
            let d = node(i, k + 1);
            let f = 0.93 + 0.12 * hash(i * 29 + k as u32 * 127);
            let center =
                (a + b + c + d) * 0.25 - BACK * (0.01 + 0.035 * hash(i * 7 + k as u32 * 41));
            let col = tint(rock[k], f);
            // Four connected irregular facets, geology not flat triangles
            // sticking upright from the river.
            for (ii, (u, v)) in [(a, b), (b, c), (c, d), (d, a)].into_iter().enumerate() {
                triangle(
                    stone,
                    u,
                    v,
                    center,
                    tint(col, 0.96 + 0.08 * hash(i * 17 + k as u32 * 61 + ii as u32)),
                );
            }
            if (k == 3 || k == 6) && hash(i * 21 + k as u32) > 0.64 {
                // Sparse exposed erosion ledges: actual deep shelves,
                // never continuous repetitive parallel bright courses.
                let front = d - BACK * (0.26 + hash(i + 47) * 0.58);
                let mate = c - BACK * (0.15 + hash(i + 93) * 0.36);
                quad(stone, d, c, mate, front, tint(col, 1.17));
                quad(
                    stone,
                    front,
                    mate,
                    mate - Vec3::Y * 0.23,
                    front - Vec3::Y * 0.35,
                    tint(col, 0.61),
                );
            }
        }
        let a = node(i, 8);
        let b = node(i + 1, 8);
        let c = p(x + 1., 18.0, cliff_top(x + 1.) + 0.8);
        let d = p(x, 18.0, cliff_top(x) + 0.7);
        quad(
            stone,
            a,
            b,
            c,
            d,
            tint([0.23, 0.30, 0.22, 1.], 0.84 + 0.25 * hash(i + 433)),
        );
        quad(
            stone,
            d,
            c,
            p(x + 1., 29., cliff_top(x + 1.) + 3.0),
            p(x, 29., cliff_top(x) + 2.6),
            [0.18, 0.25, 0.21, 1.],
        );
        // Trees nested along the lip at varied depth, not an even row.
        if i % 2 == 0
            && hash(i * 11 + 28) > 0.17
            && !FALLS
                .iter()
                .any(|&(cx, w, _)| (x - cx).abs() < w * 0.7 + 0.6)
        {
            super::diorama::shore_tree(
                m,
                p(
                    x,
                    cliff_depth(x) + 2.4 + hash(i + 40) * 3.,
                    cliff_top(x) + 0.03,
                ),
                2.1 + hash(i + 17) * 2.0,
                i + 941,
            );
        }
    } // Project the mineral bed vertically onto the actual rock faces. The
    // more horizontal cap follows world depth instead, avoiding stretched
    // wall grain on flat surfaces.
    for ((uv, normal), xyz) in stone
        .uvs
        .iter_mut()
        .zip(&stone.normals)
        .zip(&stone.positions)
    {
        let q = Vec3::from_array(*xyz);
        *uv = [
            q.dot(RIGHT) * 0.26,
            if normal[1].abs() > 0.65 {
                q.dot(BACK) * 0.26
            } else {
                q.y * 0.24
            },
        ];
    }
}
fn flowing_triangle(m: &mut SurfaceMeshData, points: [(Vec3, Vec3, [f32; 4]); 3]) {
    let first = m.positions.len() as u32;
    for (p, n, c) in points {
        m.positions.push(p.to_array());
        m.normals.push(n.to_array());
        m.uvs.push([0., 0.]);
        m.colors.push(c);
    }
    m.indices.extend([first, first + 1, first + 2]);
}
fn waterfall(m: &mut SurfaceMeshData, falls: &mut SurfaceMeshData, x: f32, w: f32, h: f32) {
    // Convex wet water volumes, with fine vertical jets instead of broad
    // undulating fabric folds. Native collision, distinct source lips and
    // all existing stage/camera dimensions remain exactly where they were.
    let at = |u: f32, t: f32| {
        let spread = 1. + 0.23 * (1. - t).powi(3);
        let wave = 0.011 * (u * 98. + t * 10.).sin()
            + 0.019 * (u * 49. - t * 8.).cos()
            + 0.018 * (u * 137. + t * 19.).sin() * (1. - t).powi(2);
        p(x + (u - 0.5) * w * spread,
            fall_depth(x) + 0.15 * t - 0.85 * (1. - t).powi(3) + wave,
            -0.06 + h * t)
    };
    let vertex = |u: f32, t: f32| {
        let du = at(u + 0.0008, t) - at(u - 0.0008, t);
        let dt = at(u, t + 0.0008) - at(u, t - 0.0008);
        let surface = du.cross(dt).normalize_or_zero();
        // Water shading stays longitudinal, with only small roughness in
        // its actual surface normal. A separate anisotropic flow material
        // provides fine streaming striae instead of smooth cloth highlights.
        let normal = (-BACK * 0.79 + surface * 0.21).normalize_or_zero();
        let stream = (u * 114. + 0.65*(t*7.+u*4.).sin()).sin()*0.5+0.5;
        let shear = (u * 53. - t * 7.3).sin()*0.5+0.5;
        let foam = (0.43 + 0.20*stream + 0.17*shear + 0.31*(1.-t).powi(2)).clamp(0.35,1.);
        let color = [0.24+foam*0.70,0.50+foam*0.48,0.56+foam*0.43,1.];
        (at(u,t),normal,color,[u*(w/2.6), (1.-t)*(h/4.1)])
    };
    let mut face=|points:[(Vec3,Vec3,[f32;4],[f32;2]);3]| {
        let first=falls.positions.len() as u32;
        for (p,n,c,uv) in points {
            falls.positions.push(p.to_array());falls.normals.push(n.to_array());
            falls.colors.push(c);falls.uvs.push(uv);
        }
        falls.indices.extend([first,first+1,first+2]);
    };
    for i in 0..60 {
        let u=i as f32/60.;let v=(i+1) as f32/60.;
        for j in 0..38 {
            let t=j as f32/38.;let q=(j+1) as f32/38.;
            let (a,b,c,d)=(vertex(u,t),vertex(v,t),vertex(v,q),vertex(u,q));
            face([a,b,c]);face([a,c,d]);
        }
    }
    // Three crescent-shaped whitewater bars at each specific plunge foot.
    for i in 0..16 {
        let a = (i as f32 / 16.) * std::f32::consts::PI;
        let b = (i + 1) as f32 / 16. * std::f32::consts::PI;
        let r = 0.54 + 0.7 * hash(i + 78);
        let at = |t: f32, widen: f32| {
            p(
                x + t.cos() * (w * 0.62 + widen),
                fall_depth(x) - 0.9 - t.sin() * (r + widen),
                -0.075,
            )
        };
        quad(
            m,
            at(a, 0.),
            at(b, 0.),
            at(b, 0.12),
            at(a, 0.12),
            [0.77, 0.94, 0.94, 1.],
        );
    }
    // Whitewater is a clustered lacy plume. Small irregular aerated
    // crests are separated by the real teal water between them, varying
    // from pale turquoise at the rim to bright white at the plunge.
    for i in 0..92 {
        let reach=hash(i * 71 + 83).powi(2);
        let xx = x + (hash(i * 73 + 201) - 0.5) * w * (1.14 + 0.45*reach);
        let d = fall_depth(x) - 0.55 - reach * 2.5;
        let rx = 0.08 + hash(i * 31 + 12) * (0.42 + 0.25*reach);
        let rz = 0.04 + hash(i * 23 + 19) * 0.16;
        let height = 0.018 + hash(i * 63 + 33) * 0.048;
        let center = p(xx, d, -0.075 + height);
        let strength=0.58 + 0.39*hash(i*151+207)*(1.-reach*0.52);
        let inner = [strength*0.92, strength+0.08, strength+0.09,1.];
        let edge = [0.085+0.12*strength,0.32+0.16*strength,0.35+0.15*strength,1.];
        for k in 0..13 {
            let at = |k: u32| {
                let a = k as f32 * std::f32::consts::TAU / 13.;
                let r = 0.74 + 0.25 * hash(i * 19 + k % 13);
                (
                    p(xx + rx * a.cos() * r, d + rz * a.sin() * r, -0.072),
                    Vec3::Y,
                    edge,
                )
            };
            flowing_triangle(m, [(center, Vec3::Y, inner), at(k), at(k + 1)]);
        }
    }
}

pub(super) fn append(
    ground: &mut SurfaceMeshData,
    m: &mut SurfaceMeshData,
    stone: &mut SurfaceMeshData,
    falls: &mut SurfaceMeshData,
) {
    shelf(ground, m);
    basin(m);
    wall(m, stone);
    for &(x, w, h) in &FALLS {
        waterfall(m, falls, x, w, h);
        // Physical upstream tongue joins the crest to the eroded bedrock.
        // Both waterfalls have a separate source, not ribbons stuck to stone.
        quad(
            m,
            p(x - w * 0.49, fall_depth(x) + 0.15, h - 0.06),
            p(x + w * 0.49, fall_depth(x) + 0.15, h - 0.06),
            p(x + w * 0.38, cliff_depth(x) + 3.3, h + 0.05),
            p(x - w * 0.42, cliff_depth(x) + 3.3, h + 0.05),
            [0.27, 0.56, 0.59, 1.],
        );
    }
}

#[derive(Component, Clone, Copy)]
pub(super) struct Runoff(f32);
impl Runoff {
    fn pose(self, t: f32) -> Transform {
        Transform::from_translation(Vec3::Y * (-((t * 1.7 + self.0).rem_euclid(0.62))))
    }
}
pub(super) fn populate(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    material: &Handle<StandardMaterial>,
    stage: Entity,
) {
    let mut mist = SurfaceMeshData::default();
    for &(x, w, _) in &FALLS {
        // Airborne spray gathers where a real plunge hits water, with
        // broad irregular translucent volumes formed from intersecting,
        // feathered elliptical sheets. No hard white discs.
        for i in 0..11 {
            let xx = x + (hash(i * 21 + 29) - 0.5) * w * 1.44;
            let depth = fall_depth(x) - 0.9 - hash(i * 11 + 87) * 1.6;
            let cy = 0.18 + hash(i * 151 + 3) * 0.65;
            let rx = 0.40 + hash(i * 31 + 23) * 0.68;
            let ry = 0.25 + hash(i * 81 + 4) * 0.56;
            let center = p(xx, depth, cy);
            for horizontal in [RIGHT, (RIGHT + BACK * 0.85).normalize()] {
                let at = |j: u32, r: f32, alpha: f32| {
                    let a = j as f32 * std::f32::consts::TAU / 14.;
                    let loosen = 0.83 + 0.17 * hash(i * 17 + j % 14);
                    (
                        center
                            + horizontal * (a.cos() * rx * r * loosen)
                            + Vec3::Y * (a.sin() * ry * r * loosen),
                        -BACK,
                        [0.85, 0.94, 0.94, alpha],
                    )
                };
                for j in 0..14 {
                    let c = (center, -BACK, [0.88, 0.96, 0.95, 0.30]);
                    flowing_triangle(&mut mist, [c, at(j, 0.48, 0.16), at(j + 1, 0.48, 0.16)]);
                    flowing_triangle(
                        &mut mist,
                        [at(j, 0.48, 0.16), at(j, 1., 0.), at(j + 1, 1., 0.)],
                    );
                    flowing_triangle(
                        &mut mist,
                        [at(j, 0.48, 0.16), at(j + 1, 1., 0.), at(j + 1, 0.48, 0.16)],
                    );
                }
            }
        }
    }
    let mist_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(mist.into_mesh())),
        MeshMaterial3d(mist_material),
        Transform::IDENTITY,
        Visibility::Inherited,
        ChildOf(stage),
        RenderLayers::layer(BATTLE_LAYER),
        NotShadowCaster,
    ));
    for (k, &(x, w, h)) in FALLS.iter().enumerate() {
        for phase in 0..3 {
            let mut m = SurfaceMeshData::default();
            for j in 1..5 {
                // Bright small white flow filaments traverse the real
                // falling surface, masked by leaving top/bottom margins.
                let y = 0.83 + j as f32 * (h - 1.68) / 6.;
                let a = x - w * 0.43 + hash((j + phase * 13 + k * 17) as u32) * w * 0.85;
                let d = fall_depth(x) - 0.10 + 0.15 * (y / h) - 0.85 * (1. - y / h).powi(3);
                quad(
                    &mut m,
                    p(a, d, y),
                    p(a + 0.025, d, y),
                    p(a + 0.045, d, y + 0.27),
                    p(a + 0.013, d, y + 0.27),
                    [0.86, 0.97, 0.97, 1.],
                );
            }
            let motion = Runoff((k + phase) as f32 * 0.21);
            commands.spawn((
                motion,
                Mesh3d(meshes.add(m.into_mesh())),
                MeshMaterial3d(material.clone()),
                motion.pose(0.),
                ChildOf(stage),
                RenderLayers::layer(BATTLE_LAYER),
                NotShadowCaster,
            ));
        }
    }
}
pub(super) fn drift(
    status: Res<BattleViewStatus>,
    reduced: Option<Res<ReducedMotion>>,
    time: Res<Time>,
    mut flows: Query<(&Runoff, &mut Transform, Option<&InheritedVisibility>)>,
) {
    if !status.active || reduced.is_some_and(|r| r.0) {
        return;
    }
    for (m, mut tr, visible) in &mut flows {
        if visible.is_none_or(|v| v.get()) {
            tr.set_if_neq(m.pose(time.elapsed_secs()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_kettle_map_selects_gorge_without_replacing_other_water_arenas() {
        use crystal_render_api::{VisualBattleEnvironment, VisualBattleFrame};
        let mut frame = VisualBattleFrame::default();
        frame.environment = VisualBattleEnvironment::Water;
        for map in [
            "MnDevilsKettle",
            "MnGrandMarais",
            "MnBoundaryWaters",
            "MnRainyRiverIcefields",
            "Route44",
        ] {
            frame.map_id = map.into();
            assert_eq!(super::super::kettle_arena(&frame), map == "MnDevilsKettle");
        }
        frame.map_id = "MnDevilsKettle".into();
        frame.environment = VisualBattleEnvironment::Cave;
        assert!(!super::super::kettle_arena(&frame));
    }
    #[test]
    fn devil_kettle_stage_has_two_distinct_falls_connected_basalt_and_clear_support_datum() {
        let mut g = SurfaceMeshData::default();
        let mut m = SurfaceMeshData::default();
        let mut stone = SurfaceMeshData::default();
        let mut falls = SurfaceMeshData::default();
        append(&mut g, &mut m, &mut stone, &mut falls);
        assert!(g.positions.len() > 4000 && m.positions.len() > 6000);
        assert!(g.positions.iter().all(|p| (p[1] - 0.07).abs() < 1e-6));
        assert!(g.positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
        assert_eq!(g.positions.len(), g.uvs.len());
        let limits = |basis: Vec3| {
            g.positions
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| {
                    let q = Vec3::from_array(*v).dot(basis);
                    (a.min(q), b.max(q))
                })
        };
        assert!(limits(RIGHT).0 < -43. && limits(RIGHT).1 > 43.);
        assert!(limits(BACK).0 < -43.);
        // Gorge cliff and canopy fill camera-facing skyline through
        // both lateral edges; no detached diorama stage.
        assert!(
            stone
                .positions
                .iter()
                .any(|v| v[1] > 12. && Vec3::from_array(*v).dot(RIGHT) > 27.)
        );
        assert!(
            stone
                .positions
                .iter()
                .any(|v| v[1] > 12. && Vec3::from_array(*v).dot(RIGHT) < -27.)
        );
        assert_eq!(m.positions.len(), m.uvs.len());
        assert_eq!(stone.positions.len(), stone.uvs.len());
        assert!(!stone.positions.is_empty() && stone.uvs.iter().any(|p| p[0] != 0.));
        for &(x, w, h) in &FALLS {
            let mut drop = SurfaceMeshData::default();
            let mut pool = SurfaceMeshData::default();
            waterfall(&mut pool, &mut drop, x, w, h);
            assert!(drop.positions.iter().any(|v| v[1] > h - 0.1));
            assert!(drop.positions.iter().any(|v| v[1] < 0.));
            assert!(drop.normals.iter().all(|n| n.iter().all(|v| v.is_finite())));
            // Streaming sheets are not billowing cloth. The textured UVs flow
            // continuously from the source lip to the pool, facing camera.
            assert_eq!(drop.positions.len(), drop.uvs.len());
            assert_eq!(drop.positions.len(), 60 * 38 * 6);
            assert!(drop.normals.iter().all(|n| Vec3::from_array(*n).dot(-BACK) > 0.85));
            assert!(drop.uvs.iter().any(|uv| uv[0] > w / 2.6 - 0.001));
            assert!(drop.uvs.iter().any(|uv| uv[1] > h / 4.1 - 0.001));
            for (vertex, uv) in drop.positions.iter().zip(&drop.uvs) {
                let height_fraction = (vertex[1] + 0.06) / h;
                assert!((uv[1] - (1. - height_fraction) * h / 4.1).abs() < 0.001);
            }
            assert!(drop.colors.iter().any(|c| c[0] > 0.80 && c[1] > 0.90));
            assert!(
                drop.positions
                    .iter()
                    .all(|v| Vec3::from_array(*v).dot(BACK) > 4.0)
            );
        }
        assert_ne!(
            Runoff(0.).pose(0.).translation,
            Runoff(0.).pose(0.1).translation
        );
    }
}
