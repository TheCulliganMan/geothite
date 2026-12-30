//! Live Pokémon, a freshwater planting bed and translucent tank glazing.
use crate::regional_mesh::nursery::Swimmer;
use super::*;
use crate::mesh::SurfaceMeshData;
use crate::scenery_surfaces::{ScenerySurface, SceneryTexture};

/// Small closed pearls off the two inlet stones. All vertices in a bubble
/// travel together and the complete column stays below the water surface.
fn aeration(m: &mut Model) {
    for (n, x) in [9., m.width - 10.].into_iter().enumerate() {
        for j in 0..5 {
            let phase = 0.05 + j as f32 * 0.2 + n as f32 * 0.07;
            let center = Vec3::from_array(m.point([
                x + (j % 3) as f32 * 0.45,
                5.81 + 9.6 * phase,
                7.5 + (j % 2) as f32,
            ]));
            let radius = Vec3::from_array(m.scale) * (0.18 + (j % 3) as f32 * 0.05);
            let uv = [86_726. + phase, -m.scale[1]];
            let batch = &mut m.mesh.solid;
            let base = batch.positions.len() as u32;
            const SIDES: u32 = 7;
            for row in 0..6 {
                let (y, r) = (std::f32::consts::PI * (row as f32 * 0.2 - 0.5)).sin_cos();
                for k in 0..SIDES {
                    let (z, x) = (std::f32::consts::TAU * k as f32 / SIDES as f32).sin_cos();
                    let normal = Vec3::new(x * r, y, z * r);
                    let p = center + radius * normal * Vec3::new(1., 1.12, 1.);
                    batch.positions.push(p.to_array());
                    batch.normals.push(normal.to_array());
                    batch.uvs.push(uv);
                    batch.colors.push(if row >= 4 {
                        [0.79, 1., 1., 1.]
                    } else {
                        [0.24, 0.61, 0.68, 1.]
                    });
                    if row == 0 {
                        continue;
                    }
                    let a = base + (row - 1) * SIDES + k;
                    let b = base + (row - 1) * SIDES + (k + 1) % SIDES;
                    if row < 5 {
                        batch.indices.extend([a, a + SIDES, b + SIDES]);
                    }
                    if row > 1 {
                        batch.indices.extend([a, b + SIDES, b]);
                    }
                }
            }
        }
    }
}

fn swimmer(m: &mut Model, species: Swimmer, c: [f32; 3], len: f32, heading: f32) {
    let [cx, cy, cz] = m.point(c);
    let lane = [
        (len * 0.19).min(3.4) * m.scale[0],
        (len * 0.11).min(1.9) * m.scale[2],
    ];
    let phase = (c[0] * 0.49 + c[2] * 0.28).rem_euclid(std::f32::consts::TAU);
    let mesh = species.fit(len * m.scale[0], 6. * m.scale[1], phase);
    let rate = match species {
        Swimmer::Pikeling => 0.62,
        Swimmer::Jiglet => 0.52,
        Swimmer::Keypout => 0.43,
        Swimmer::Rillbow => 0.59,
    };
    m.mesh
        .hatchery_swimmers
        .push(crate::hatchery_swimmers::Specimen {
            mesh,
            support: None,
            swim: crate::hatchery_swimmers::Swim {
                mode: crate::hatchery_swimmers::Mode::Swim,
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
pub(super) fn small_display(m: &mut Model, stock: super::Display) {
    let center = Vec3::from_array(m.point([16., 0., 16.]));
    let frame = Vec3::from_array(m.scale) * Vec3::new(0.5, 1., 1.);
    // The floating herb bed already supplies its own supports, roots and floor.
    if !matches!(stock, super::Display::Herbs) {
        for (suite, part) in [(Suite::Aquarium, "Nursery"), (Suite::Riverbed, "Riffle")] {
            suite.attach(&mut m.mesh.solid, part, center, frame, bevy::math::Quat::IDENTITY);
        }
    }
    match stock {
        super::Display::Creel => swimmer(m, Swimmer::Rillbow, [16., 11.43, 16.68], 16., 0.24),
        super::Display::Herbs => swimmer(m, Swimmer::Jiglet, [18.7, 11.5, 21.3], 12., 0.43),
        super::Display::Falls => {
            swimmer(m, Swimmer::Pikeling, [10.7, 11.6, 11.6], 11.5, 0.31);
            swimmer(m, Swimmer::Jiglet, [21.1, 10.6, 20.1], 9.5, 2.79);
        }
    }
    glaze(m);
}

pub(super) fn aquarium(m: &mut Model) {
    let (w, d) = (m.width, m.depth);
    let big = w > 70.;
    let first = m.mesh.solid.uvs.len();
    m.install(Suite::Riverbed, if big { "Pool" } else { "Riffle" });
    m.mesh.solid.uvs[first..].fill([86_725., 85_000.]);
    if big {
        swimmer(m, Swimmer::Pikeling, [w * 0.28, 11.5, d * 0.30], 18., 0.38);
        swimmer(m, Swimmer::Jiglet, [w * 0.56, 11.7, d * 0.52], 15., 2.90);
        swimmer(m, Swimmer::Rillbow, [w * 0.75, 11.4, d * 0.28], 15., 2.46);
        swimmer(m, Swimmer::Keypout, [w * 0.28, 9.0, d * 0.658], 13., -0.22);
        swimmer(m, Swimmer::Rillbow, [w * 0.71, 9.0, d * 0.697], 11., 0.48);
    } else {
        swimmer(m, Swimmer::Pikeling, [w * 0.30, 11.3, d * 0.36], 9.5, 0.16);
        swimmer(m, Swimmer::Keypout, [w * 0.67, 9.5, d * 0.66], 10., 2.69);
        swimmer(m, Swimmer::Jiglet, [w * 0.70, 12.0, d * 0.24], 8.0, 0.85);
    }
    glaze(m);
}

fn glaze(m: &mut Model) {
    let (w, d) = (m.width, m.depth);
    let big = w > 70.;
    aeration(m);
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
    // Sparse continuous glints on the surface, separated from the Pokémon.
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
pub(super) fn incubator_lid(m: &mut Model) {
    let (w, d) = (m.width, m.depth);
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
