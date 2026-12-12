//! Small visitors to the flower beds, reed banks and woodland clearings.
//! The daylight wings and twilight glow share the same patch locations.
//! A terrain publication owns their anchors, the world clock owns visibility.
use super::{Emitters, VOXEL_RENDER_LAYER};
use crate::{VoxelViewSettings, VoxelViewStatus, terrain_transform};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_render_api::{VisualWorldClock, VisualWorldFrame, VisualWorldLighting};
use std::f32::consts::TAU;

const FLIGHTS: usize = 7;
const SPARKS: usize = 19;
const RADIUS: f32 = 166.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Site {
    Bloom,
    Bank,
    Meadow,
}
#[derive(Clone, Copy)]
struct Patch {
    p: Vec3,
    seed: u32,
    site: Site,
}

#[derive(Default)]
pub(super) struct Patches {
    sources: Vec<Patch>,
    flights: [Option<Patch>; FLIGHTS],
    sparks: [Option<Patch>; SPARKS],
}

impl Patches {
    pub(super) fn clear(&mut self) {
        self.sources.clear();
        self.flights.fill(None);
        self.sparks.fill(None);
    }
    pub(super) fn plant(&mut self, p: Vec3, x: i32, z: i32, site: Site) {
        // Stable locations on both sides of a connection, including during a
        // coordinate rebase. Sparse banks do not compete with the whole lake.
        let mut hash = (x as u32).wrapping_mul(0x91e10da5) ^ (z as u32).wrapping_mul(0xca01f9dd);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(0x7feb352d);
        hash ^= hash >> 15;
        if site == Site::Bloom || hash & 3 == 0 {
            self.sources.push(Patch {
                p,
                seed: hash,
                site,
            });
        }
    }

    pub(super) fn refresh(&mut self, offset: Vec3) {
        // Retain nearby sources. A disappearing patch can be replaced only
        // beyond the transparent edge. Tie breaks are independent of tile order.
        let inside = |a: Patch| (a.p + offset).xz().length_squared() < RADIUS * RADIUS;
        for slot in self.flights.iter_mut().chain(self.sparks.iter_mut()) {
            if slot.is_some_and(|p| !inside(p)) {
                *slot = None;
            }
        }
        let mut flights = self.flights;
        let mut sparks = self.sparks;
        for patch in &self.sources {
            if !inside(*patch) {
                continue;
            }
            let index = patch.seed as usize % SPARKS;
            if self.sparks[index].is_none() && sparks[index].is_none_or(|p| patch.seed < p.seed) {
                sparks[index] = Some(*patch);
            }
            if patch.site == Site::Bank {
                continue;
            }
            let index = patch.seed as usize % FLIGHTS;
            if self.flights[index].is_none()
                && flights[index].is_none_or(|p| {
                    (patch.site != Site::Bloom, patch.seed) < (p.site != Site::Bloom, p.seed)
                })
            {
                flights[index] = Some(*patch);
            }
        }
        self.flights = flights;
        self.sparks = sparks;
    }
}

#[derive(Component)]
pub(super) enum Visitor {
    Wing { slot: usize, side: f32 },
    Glow(usize),
}

// A segmented forewing and hindwing share a hinge along the abdomen.
// Inset cells are bounded by dark veins. The geometry is mirrored, never
// negatively scaled, so grazing views retain their face orientation.
fn wing(side: f32, blue: bool) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut triangles = Vec::new();
    let mut add = |points: &[[f32; 2]], y: f32, c: [u8; 3]| {
        let base = positions.len() as u32;
        let paint = Color::srgb_u8(c[0], c[1], c[2]).to_linear().to_f32_array();
        for &[x, z] in points {
            positions.push([side * x, y + x * x * 0.09, z]);
            colors.push(paint);
        }
        for i in 2..points.len() as u32 {
            let mut tri = [base, base + i, base + i - 1];
            if side < 0. {
                tri.swap(1, 2);
            }
            triangles.extend(tri);
        }
    };
    let rim = [
        [0.072, -0.49],
        [0.527, -0.799],
        [1.086, -0.975],
        [1.362, -0.862],
        [1.318, -0.411],
        [1.073, -0.056],
        [0.886, 0.119],
        [1.01, 0.388],
        [0.87, 0.676],
        [0.499, 0.83],
        [0.212, 0.655],
        [0.072, 0.42],
    ];
    let ink = [34, 30, 52];
    let body = [
        [-0.063, -0.602],
        [0.071, -0.612],
        [0.081, 0.062],
        [0.021, 0.621],
        [-0.056, 0.221],
    ];
    add(&body, 0.014, ink);
    for (i, pair) in rim.windows(2).enumerate() {
        let root = Vec2::new(0.06, if i < 6 { -0.187 } else { 0.062 });
        let a = Vec2::from_array(pair[0]);
        let b = Vec2::from_array(pair[1]);
        add(&[root.to_array(), a.to_array(), b.to_array()], 0., ink);
        let fill = if blue {
            if i % 3 == 0 {
                [196, 251, 255]
            } else {
                [66, 178, 241]
            }
        } else if i % 3 == 0 {
            [255, 190, 37]
        } else {
            [250, 103, 23]
        };
        for lift in [-0.016, 0.016] {
            let inset = |p: Vec2| root.lerp(p, 0.803).to_array();
            add(
                &[
                    root.lerp((a + b) * 0.5, 0.126).to_array(),
                    inset(a.lerp(b, 0.073)),
                    inset(a.lerp(b, 0.927)),
                ],
                lift,
                fill,
            );
            let dot = root.lerp((a + b) * 0.5, 0.917);
            let [x, z] = dot.to_array();
            add(
                &[
                    [x - 0.051, z],
                    [x, z - 0.049],
                    [x + 0.051, z],
                    [x, z + 0.049],
                ],
                lift,
                [255, 244, 209],
            );
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(triangles));
    mesh.compute_smooth_normals();
    mesh
}

fn glow_pixels() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(32 * 32 * 4);
    for z in 0..32 {
        for x in 0..32 {
            let p = Vec2::new(x as f32 - 15.5, z as f32 - 15.5) / 15.5;
            let r = p.length();
            let core = (1. - r * 6.8).max(0.);
            let haze = (1. - r).max(0.).powi(4);
            let alpha = (core * 1.97 + haze * 0.34).min(1.);
            pixels.extend_from_slice(&[
                255,
                (200. + 55. * haze) as u8,
                (61. + 171. * core) as u8,
                (255. * alpha).round() as u8,
            ]);
        }
    }
    pixels
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let pigment = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for side in [1., -1.] {
        let orange = meshes.add(wing(side, false));
        let blue = meshes.add(wing(side, true));
        for slot in 0..FLIGHTS {
            let mesh = if slot % 3 == 1 { &blue } else { &orange };
            commands.spawn((
                Visitor::Wing { side, slot },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(pigment.clone()),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(VOXEL_RENDER_LAYER),
                NotShadowCaster,
                NotShadowReceiver,
            ));
        }
    }
    let quad = meshes.add(Rectangle::new(1., 1.));
    let glow = images.add(Image::new(
        Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        glow_pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let light = materials.add(StandardMaterial {
        base_color_texture: Some(glow),
        base_color: Color::linear_rgb(2.7, 2.84, 1.69),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for i in 0..SPARKS {
        commands.spawn((
            Visitor::Glow(i),
            Mesh3d(quad.clone()),
            MeshMaterial3d(light.clone()),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(VOXEL_RENDER_LAYER),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

fn dusk(second: u32) -> f32 {
    let hour = (second % 86400) as f32 / 3600.;
    let t = ((hour - 12.).abs() - 5.16).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Visitor {
    fn pose(
        &self,
        patches: &Patches,
        offset: Vec3,
        clock: f32,
        night: f32,
        camera: Quat,
    ) -> Option<Transform> {
        let a = match *self {
            Visitor::Wing { slot, .. } => patches.flights[slot]?,
            Visitor::Glow(i) => patches.sparks[i]?,
        };
        let seed = (a.seed % 65536) as f32 * TAU / 65536.;
        let anchor = a.p + offset;
        let fade = ((RADIUS - anchor.xz().length()) / 43.).clamp(0., 1.);
        if fade == 0. {
            return None;
        }
        let t = clock * (0.78 + 0.17 * seed.sin()) + seed;
        let mut transform = Transform::from_translation(anchor);
        let scale = match *self {
            Visitor::Wing { side, .. } => {
                let phase = t * 0.939;
                let (s, c) = phase.sin_cos();
                let (sin2, cos2) = (2. * phase + seed).sin_cos();
                let lift = (0.5 + 0.5 * (phase * 0.526).sin()).powi(2);
                transform.translation += Vec3::new(
                    6.35 * s,
                    3.93 + 6.32 * lift + 0.756 * (phase * 4.6).sin(),
                    3.67 * sin2,
                );
                let yaw = (-c * 6.35).atan2(-cos2 * 7.34);
                let stroke = 0.485 + (0.387 + lift * 0.433) * (t * 24.).sin();
                transform.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x((phase * 2.74).sin() * 0.279)
                    * Quat::from_rotation_z(side * stroke + 0.196 * sin2);
                (1. - night) * (0.94 + 0.161 * seed.cos())
            }
            Visitor::Glow(i) => {
                let pulse = (0.5 + 0.5 * (t * 2.65 + i as f32 * 2.99).cos()).powi(3);
                transform.translation += Vec3::new(
                    7.91 * t.cos(),
                    3.05 + 3.19 * (0.55 + 0.45 * (t * 1.46).sin()),
                    5.31 * (t * 1.15).sin(),
                );
                transform.rotation = camera;
                (6.42 + 5.07 * pulse) * (0.18 + pulse * 0.82) * night
            }
        } * fade;
        if scale < 0.034 {
            return None;
        }
        transform.scale = Vec3::splat(scale);
        Some(transform)
    }
}

// Bevy injects each resource independently so the system can run
// alongside read-only atmosphere and scenery updates.
#[allow(clippy::too_many_arguments)]
pub(super) fn animate(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    time: Res<Time>,
    emitters: Res<Emitters>,
    clock: Option<Res<VisualWorldClock>>,
    lighting: Option<Res<VisualWorldLighting>>,
    reduced: Option<Res<crate::ReducedMotion>>,
    mut visitors: Query<(&Visitor, &mut Transform, &mut Visibility)>,
    mut was_active: Local<bool>,
) {
    let active = frame.active
        && settings.enabled
        && status.active
        && !status.scene_held
        && !reduced.as_deref().is_some_and(|r| r.0)
        && crate::minnesota::outdoors(&frame.map_id);
    if !active && !*was_active {
        return;
    }
    *was_active = active;
    let night = clock
        .as_deref()
        .and_then(|c| c.seconds_of_day())
        .map(dusk)
        .unwrap_or_else(|| {
            if lighting.as_deref() == Some(&VisualWorldLighting::Night) {
                1.
            } else {
                0.
            }
        });
    let offset = terrain_transform(&frame).translation;
    let player = frame
        .actors
        .iter()
        .find(|a| a.id == crystal_render_api::VisualActorId::Player)
        .map(|actor| crate::footing::actor_ground_point(&frame, actor) * Vec2::new(1., -1.));
    let camera = settings
        .camera
        .pose(frame.viewport_size)
        .transform()
        .rotation;
    for (v, mut transform, mut visible) in &mut visitors {
        let pose = if active {
            v.pose(
                &emitters.patches,
                offset,
                time.elapsed_secs(),
                night,
                camera,
            )
        } else {
            None
        };
        let pose = pose.and_then(|mut t| {
            if let Some(p) = player {
                let distance = t.translation.xz().distance(p);
                t.scale *= ((distance - 8.) / 9.).clamp(0., 1.);
            }
            (t.scale.x > 0.032).then_some(t)
        });
        if let Some(pose) = pose {
            *transform = pose;
        }
        let next = if pose.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visible != next {
            *visible = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twilight_exchanges_visitors_without_a_jump_at_midnight() {
        assert_eq!(dusk(0), dusk(86400));
        assert_eq!(dusk(12 * 3600), 0.);
        assert_eq!(dusk(22 * 3600), 1.);
        for i in 1..86400 {
            assert!((dusk(i) - dusk(i - 1)).abs() < 0.001);
        }
    }
    #[test]
    fn paired_wings_share_a_hinge_and_disappear_after_sunset() {
        let mut patches = Patches::default();
        patches.plant(Vec3::ZERO, 0, 0, Site::Bloom);
        patches.refresh(Vec3::ZERO);
        let sample = |side, night| {
            Visitor::Wing { slot: 0, side }.pose(&patches, Vec3::ZERO, 4., night, Quat::IDENTITY)
        };
        let l = sample(-1., 0.).expect("daylight");
        let r = sample(1., 0.).expect("daylight");
        assert_eq!(l.translation, r.translation);
        assert_ne!(l.rotation, r.rotation);
        assert!(sample(1., 1.).is_none());
        assert!(
            Visitor::Glow(0)
                .pose(&patches, Vec3::ZERO, 4., 1., Quat::IDENTITY)
                .is_some()
        );
        patches.refresh(Vec3::X * 250.);
        assert!(patches.flights.iter().all(Option::is_none));
        assert!(patches.sparks.iter().all(Option::is_none));
    }
    #[test]
    fn geometry_and_halos_have_clean_edges() {
        for side in [-1., 1.] {
            let mesh = wing(side, false);
            assert!(mesh.count_vertices() > 100);
        }
        let p = glow_pixels();
        for i in 0..32 {
            for j in [i, 31 * 32 + i, i * 32, i * 32 + 31] {
                assert_eq!(p[j * 4 + 3], 0);
            }
        }
    }
}
