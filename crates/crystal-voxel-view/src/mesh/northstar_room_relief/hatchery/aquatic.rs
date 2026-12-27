//! Decorative native freshwater fish silhouettes, aquarium substrate and
//! true alpha-blended glazing. These are scenery meshes, never world actors
//! or encounter entries. The exact two hatchery equipment lots contain them.
use super::*;
use crate::mesh::SurfaceMeshData;
use crate::scenery_surfaces::{ScenerySurface, SceneryTexture};

pub(super) fn ellipsoid(m: &mut Model, c: [f32; 3], r: [f32; 3], paint: Paint, facets: usize) {
    for i in 0..5 {
        // Rounded, capped latitudes avoid degenerate pole triangles.
        let a =
            (-std::f32::consts::FRAC_PI_2 + 0.025) + (std::f32::consts::PI - 0.05) * i as f32 / 5.;
        let b = (-std::f32::consts::FRAC_PI_2 + 0.025)
            + (std::f32::consts::PI - 0.05) * (i + 1) as f32 / 5.;
        for j in 0..facets {
            let t = std::f32::consts::TAU * j as f32 / facets as f32;
            let u = std::f32::consts::TAU * (j + 1) as f32 / facets as f32;
            let p = |a: f32, t: f32| {
                [
                    c[0] + r[0] * a.cos() * t.cos(),
                    c[1] + r[1] * a.sin(),
                    c[2] + r[2] * a.cos() * t.sin(),
                ]
            };
            m.face([p(a, t), p(b, t), p(b, u), p(a, u)], paint);
        }
    }
}

#[derive(Clone, Copy)]
enum Fish {
    Pikeling,
    Jiglet,
    Keypout,
    Rillbow,
}
fn specimen(f: Fish) -> &'static crate::interior_models::Model {
    use crate::{interior_models::Model, model_storage::include_model};
    use std::sync::OnceLock;
    static PIKE: OnceLock<Model> = OnceLock::new();
    static JIG: OnceLock<Model> = OnceLock::new();
    static POUT: OnceLock<Model> = OnceLock::new();
    static RILL: OnceLock<Model> = OnceLock::new();
    match f {
        Fish::Pikeling => PIKE.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/hatchery_pikeling.mesh.json"
            ))
            .expect("original Pikeling specimen")
        }),
        Fish::Jiglet => JIG.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/hatchery_jiglet.mesh.json"
            ))
            .expect("original Jiglet specimen")
        }),
        Fish::Keypout => POUT.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/hatchery_keypout.mesh.json"
            ))
            .expect("original Keypout specimen")
        }),
        Fish::Rillbow => RILL.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/hatchery_rillbow.mesh.json"
            ))
            .expect("original Rillbow specimen")
        }),
    }
}
fn underwater_bed() -> &'static crate::interior_models::Model {
    static BED: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    BED.get_or_init(|| {
        crate::interior_models::Model::parse(crate::model_storage::include_model!(
            "models/northstar_landmarks/hatchery_reef.mesh.json"
        ))
        .expect("original freshwater nursery substrate")
    })
}
/// Real Blender-authored fish forms from the verified Northstar indexed
/// palette and sprite anatomy, decorative only. The fitted specimen stays
/// below water and inside the existing blocked aquarium footprint.
fn fish(m: &mut Model, f: Fish, c: [f32; 3], len: f32, heading: f32) {
    let [cx, cy, cz] = m.point(c);
    let height = (match f {
        Fish::Pikeling => 0.34,
        Fish::Jiglet => 0.43,
        Fish::Keypout => 0.28,
        Fish::Rillbow => 0.43,
    } * len)
        .min(6.0)
        * m.scale[1];
    let half_w = len * 0.5 * m.scale[0];
    let half_d =
        len * match f {
            Fish::Jiglet => 0.24,
            _ => 0.165,
        } * m.scale[2];
    let mut mesh = SurfaceMeshData::default();
    specimen(f).append_fitted(
        &mut mesh,
        [-half_w, half_w, -half_d, half_d],
        -height * 0.5,
        height,
    );
    mesh.uvs.fill(ATLAS_PAINT_UV);
    // Authored center is always inside this exact native blocked tank.
    // Bounded virtual swim lane keeps the entire fish away from glazing.
    let lane = [
        (len * 0.19).min(3.4) * m.scale[0],
        (len * 0.11).min(1.9) * m.scale[2],
    ];
    let phase = (c[0] * 0.49 + c[2] * 0.28).rem_euclid(std::f32::consts::TAU);
    let rate = match f {
        Fish::Pikeling => 0.62,
        Fish::Jiglet => 0.52,
        Fish::Keypout => 0.43,
        Fish::Rillbow => 0.59,
    };
    m.mesh
        .hatchery_swimmers
        .push(crate::hatchery_swimmers::Specimen {
            mesh,
            support: None,
            swim: crate::hatchery_swimmers::Swim {
                mode: crate::hatchery_swimmers::Mode::Fish,
                center: [cx, cy, cz],
                heading,
                lane,
                phase,
                rate,
                bob: 0.33 * m.scale[1],
            },
        });
}
fn transparent(m: &Model, mesh: &mut SurfaceMeshData, p: [[f32; 3]; 4], color: [f32; 4]) {
    let v = p.map(|x| m.point(x));
    let [a, b, c, _] = v.map(Vec3::from_array);
    let Some(n) = (b - a).cross(c - a).try_normalize() else {
        return;
    };
    append_quad(
        mesh,
        v,
        n.to_array(),
        [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
        color,
    );
}
fn publish(m: &mut Model, part: SurfaceMeshData) {
    if !part.indices.is_empty() {
        m.mesh.scenery.push(ScenerySurface {
            mesh: part,
            texture: SceneryTexture::glass_panel(),
        });
    }
}
pub(super) fn aquarium(m: &mut Model) {
    let (w, d) = (m.width, m.depth);
    let big = w > 70.;
    // Bright freshwater river gravel, original submerged basalt and
    // driftwood/ribbon-leaf relief. A dense physical bed replaces the
    // featureless dark sheet; all vegetation stays below fish/water.
    m.block([1.3, w - 1.3, 4.75, 5.1, 1.3, d - 1.3], [0.36, 0.40, 0.29]);
    let a = m.point([2.1, 5.12, 2.1]);
    let b = m.point([w - 2.1, 5.12, d - 2.1]);
    let start = m.mesh.solid.positions.len();
    underwater_bed().append_fitted(
        &mut m.mesh.solid,
        [a[0], b[0], a[2], b[2]],
        a[1],
        4.0 * m.scale[1],
    );
    m.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    if big {
        fish(m, Fish::Pikeling, [w * 0.28, 11.5, d * 0.30], 18., 0.38);
        fish(m, Fish::Jiglet, [w * 0.56, 11.7, d * 0.52], 15., 2.90);
        fish(m, Fish::Rillbow, [w * 0.75, 11.4, d * 0.28], 15., 2.46);
        fish(m, Fish::Keypout, [w * 0.28, 9.0, d * 0.73], 13., -0.22);
        fish(m, Fish::Rillbow, [w * 0.71, 9.0, d * 0.76], 11., 0.48);
    } else {
        fish(m, Fish::Pikeling, [w * 0.30, 11.3, d * 0.36], 9.5, 0.16);
        fish(m, Fish::Keypout, [w * 0.67, 9.5, d * 0.66], 10., 2.69);
        fish(m, Fish::Jiglet, [w * 0.70, 12.0, d * 0.24], 8.0, 0.85);
    }
    // Oxygen columns consist of small real rounded translucent-looking
    // highlights, not repeated sprite bubbles pasted on top of water.
    for x in [9., w - 10.] {
        for i in 0..5 {
            let y = 6.2 + i as f32 * 1.85;
            let z = 7.5 + (i % 2) as f32;
            ellipsoid(
                m,
                [x + (i % 3) as f32 * 0.45, y, z],
                [0.25, 0.33, 0.25],
                [0.54, 0.76, 0.80],
                7,
            );
        }
    }
    // Transparent vertical sides use the existing scenery blend renderer.
    // Separate plane groups sort as real glass instead of an opaque box.
    let alpha = [0.50, 0.76, 0.78, 0.085];
    for p in [
        [
            [1.2, 5.1, 1.2],
            [w - 1.2, 5.1, 1.2],
            [w - 1.2, 17.0, 1.2],
            [1.2, 17.0, 1.2],
        ],
        [
            [w - 1.2, 5.1, d - 1.2],
            [1.2, 5.1, d - 1.2],
            [1.2, 17.0, d - 1.2],
            [w - 1.2, 17.0, d - 1.2],
        ],
        [
            [1.2, 5.1, d - 1.2],
            [1.2, 5.1, 1.2],
            [1.2, 17.0, 1.2],
            [1.2, 17.0, d - 1.2],
        ],
        [
            [w - 1.2, 5.1, 1.2],
            [w - 1.2, 5.1, d - 1.2],
            [w - 1.2, 17.0, d - 1.2],
            [w - 1.2, 17.0, 1.2],
        ],
    ] {
        let mut mesh = SurfaceMeshData::default();
        let mut p = p;
        p.reverse();
        transparent(m, &mut mesh, p, alpha);
        publish(m, mesh);
    }
    let mut water = SurfaceMeshData::default();
    transparent(
        m,
        &mut water,
        [
            [1.4, 15.95, d - 1.4],
            [w - 1.4, 15.95, d - 1.4],
            [w - 1.4, 15.95, 1.4],
            [1.4, 15.95, 1.4],
        ],
        [0.20, 0.58, 0.65, 0.115],
    );
    // Sparse continuous glints on the surface, separated from submerged fish.
    for i in 0..(if big { 18 } else { 11 }) {
        let x = 4.0 + (i * 19 % ((w - 12.) as usize)) as f32;
        let z = 4.0 + (i * 11 % ((d - 9.) as usize)) as f32;
        let len = 2.5 + (i % 3) as f32 * 0.9;
        transparent(
            m,
            &mut water,
            [
                [x, 15.99, z + 0.15],
                [x + len, 15.99, z + 0.15],
                [x + len - 0.25, 15.99, z],
                [x + 0.15, 15.99, z],
            ],
            [0.73, 0.92, 0.91, 0.14],
        );
    }
    publish(m, water);
}
pub(super) fn incubator_lid(m: &mut Model, w: f32, d: f32) {
    let mut mesh = SurfaceMeshData::default();
    transparent(
        m,
        &mut mesh,
        [
            [2.5, 21.1, d - 2.5],
            [w - 2.5, 21.1, d - 2.5],
            [w - 2.5, 21.1, 2.5],
            [2.5, 21.1, 2.5],
        ],
        [0.48, 0.67, 0.68, 0.10],
    );
    publish(m, mesh);
}
