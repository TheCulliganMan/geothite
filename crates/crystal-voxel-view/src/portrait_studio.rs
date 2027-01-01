//! Transparent render target for the active Northstar menu portrait.
//! Reuse the field rig and its skinned idle clip without starting a second
//! world, interacting with combat or allocating a camera per species.

mod human;
pub mod ring;

pub use human::TrainerPortrait;

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers};
use bevy::ecs::system::SystemParam;
use bevy::image::ImageSampler;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::{
    AmbientLight, Assets, Camera, Camera3d, Color, Commands, DetectChangesMut, Entity, Handle,
    Image, Local, Mesh, Mesh3d, MeshMaterial3d, Msaa, PerspectiveProjection, PointLight,
    Projection, Quat, Query, Res, ResMut, StandardMaterial, Time, Transform, Vec3, Visibility,
    With,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::Tonemapping;
use crystal_render_api::VisualPokemonModelPalette;

use crate::new_bark_actors::{ModeledActor, ModeledActors};
use crate::regional_mesh::finish;
use crate::species_rig::{Clip, Playback, SpeciesRig};
use crate::{ReducedMotion, kettlurk_flow, pokemon_appearance, regional_species};

const LAYER: usize = 24;
const RESOLUTION: u32 = 256;
const EYE: f32 = 6.;
const HALF_FRAME: f32 = 1.12;
const ARC: f32 = 0.17;

struct Subject {
    root: Entity,
    rig: &'static SpeciesRig,
    palette: Option<VisualPokemonModelPalette>,
    material: Handle<StandardMaterial>,
    joints: Vec<Entity>,
    pose: Vec<Transform>,
    back: bool,
    pivot: Vec3,
    scale: f32,
    seconds: f32,
}

fn orientation(rig: &SpeciesRig, back: bool, turn: f32) -> Quat {
    let [yaw, pitch] = match &rig.studio {
        Some(studio) => studio.portrait[usize::from(back)],
        None => [if back { PI - 0.38 } else { -0.38 }, 0.12],
    };
    Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw + turn)
}

// Fit the projected swept body, including long tails and raised wing tips.
// Retain this fit throughout the clip so a blink or breath cannot pump zoom.
fn framing(rig: &SpeciesRig, back: bool) -> (Vec3, f32) {
    let ((low, high), boxes) = rig.idle_view_boxes();
    let center = (low + high) * 0.5;
    let rest = orientation(rig, back, 0.);
    // A wing, antler or prop on one side can pull the 3D bounding box
    // well away from the center of the visible silhouette. Balance the
    // projected edges, including the near side's perspective magnification.
    let mut lower = Vec3::splat(f32::INFINITY);
    let mut upper = Vec3::splat(f32::NEG_INFINITY);
    let mut corners = Vec::with_capacity(boxes.len() * 8);
    for (lo, hi) in boxes {
        for x in [lo.x, hi.x] {
            for y in [lo.y, hi.y] {
                for z in [lo.z, hi.z] {
                    let point = Vec3::new(x, y, z);
                    let p = rest * (point - center);
                    let depth = Vec3::splat(p.z / EYE);
                    lower = lower.min(p - depth);
                    upper = upper.max(p + depth);
                    corners.push(point);
                }
            }
        }
    }
    let offset = (lower + upper) * 0.5;
    let pivot = center + rest.inverse() * Vec3::new(offset.x, offset.y, 0.);
    let mut radius = 0.01_f32;
    for turn in [-ARC, -0.5 * ARC, 0., 0.5 * ARC, ARC] {
        let rotation = orientation(rig, back, turn);
        for &point in &corners {
            let p = rotation * (point - pivot);
            radius = radius.max(p.x.abs().max(p.y.abs()) + p.z / EYE);
        }
    }
    (pivot, radius.recip())
}

fn target() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: RESOLUTION,
            height: RESOLUTION,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::all(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

struct Stage {
    root: Entity,
    target: Handle<Image>,
    subject: Option<Subject>,
    alternate: Option<Subject>,
    trainer: Option<human::Actor>,
}

impl Stage {
    fn open(commands: &mut Commands, images: &mut Assets<Image>) -> Self {
        let target = images.add(target());
        let root = commands
            .spawn((Transform::IDENTITY, Visibility::default()))
            .id();
        let camera = commands
            .spawn((
                Camera3d::default(),
                Camera {
                    order: -5,
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    ..Default::default()
                },
                RenderTarget::Image(target.clone().into()),
                Projection::Perspective(PerspectiveProjection {
                    fov: 2. * (HALF_FRAME / EYE).atan(),
                    near: 0.1,
                    far: 20.,
                    ..Default::default()
                }),
                Transform::from_xyz(0., 0., EYE),
                AmbientLight {
                    color: Color::srgb(0.93, 0.96, 1.),
                    brightness: 2550.,
                    ..Default::default()
                },
                bevy::camera::Exposure { ev100: 12. },
                Msaa::Sample4,
                Tonemapping::AcesFitted,
                RenderLayers::layer(LAYER),
            ))
            .id();
        commands.entity(root).add_child(camera);
        // Broad studio lamps with a cool back edge. Local, shadowless points
        // do not consume a world or battle directional-light cascade.
        for (from, color, intensity) in [
            ([-2.7, 3.6, 3.7], [1., 0.94, 0.83], 3_000_000.),
            ([3.1, 0.8, 2.2], [0.81, 0.92, 1.], 620_000.),
            ([1.4, 2.1, -2.9], [0.75, 0.93, 1.], 1_450_000.),
        ] {
            let light = commands
                .spawn((
                    PointLight {
                        color: Color::srgb(color[0], color[1], color[2]),
                        intensity,
                        range: 13.,
                        radius: 0.86,
                        shadow_maps_enabled: false,
                        ..Default::default()
                    },
                    Transform::from_translation(Vec3::from_array(from)),
                    RenderLayers::layer(LAYER),
                ))
                .id();
            commands.entity(root).add_child(light);
        }
        Self {
            root,
            target,
            subject: None,
            alternate: None,
            trainer: None,
        }
    }
}

#[derive(Default)]
struct Studio {
    ring: Option<ring::Arena>,
    stage: Option<Stage>,
    chart: Option<Handle<Image>>,
    currents: Option<kettlurk_flow::Surface>,
}

/// A single live 3D viewport shared by local menus and dialogue.
/// Call [`Self::show`] or [`Self::show_trainer`] while a portrait is visible
/// and [`Self::close`] on exit.
#[derive(SystemParam)]
pub struct PortraitStudio<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    reduced: Option<Res<'w, ReducedMotion>>,
    images: ResMut<'w, Assets<Image>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    binds: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    people: ResMut<'w, ModeledActors>,
    paint: crate::open_people_skin::StudioPaint<'w, 's>,
    transforms: Query<'w, 's, &'static mut Transform, With<ModeledActor>>,
    state: Local<'s, Studio>,
}

impl PortraitStudio<'_, '_> {
    /// Width and height of the square target, in physical texels.
    pub const SIDE: u32 = RESOLUTION;

    /// Release the camera, lights, model, skin and target when the page closes.
    pub fn close(&mut self) {
        if let Some(arena) = self.state.ring.take() {
            self.commands.entity(arena.root).despawn();
        }
        if let Some(stage) = self.state.stage.take() {
            self.commands.entity(stage.root).despawn();
        }
    }

    /// Draw a previously prepared Minnesota species. Returns `None` when the
    /// requested skin is unavailable, allowing the caller to retain its art.
    pub fn show(
        &mut self,
        species: &str,
        palette: Option<VisualPokemonModelPalette>,
        back: bool,
    ) -> Option<Handle<Image>> {
        let rig = regional_species::rig(species)?;
        let state = &mut *self.state;
        let stage = state
            .stage
            .get_or_insert_with(|| Stage::open(&mut self.commands, &mut self.images));
        if let Some(trainer) = stage.trainer.take() {
            self.commands.entity(trainer.root).despawn();
        }
        let still = self.reduced.as_deref().is_some_and(|motion| motion.0);
        let matches =
            |s: &Subject| s.rig.species == rig.species && s.palette == palette && s.back == back;
        // Evolution swaps two silhouettes every four frames. Retain the pair
        // for this page so that the flash never reuploads a mesh or skeleton.
        if !stage.subject.as_ref().is_some_and(matches) {
            if let Some(old) = stage.subject.take() {
                self.commands.entity(old.root).insert(Visibility::Hidden);
                if let Some(alternate) = stage.alternate.replace(old) {
                    if matches(&alternate) {
                        self.commands
                            .entity(alternate.root)
                            .insert(Visibility::Inherited);
                        stage.subject = Some(alternate);
                    } else {
                        self.commands.entity(alternate.root).despawn();
                    }
                }
            }
        }
        if stage.subject.is_none() {
            let (pivot, scale) = framing(rig, back);
            let rotation = orientation(rig, back, 0.);
            let pose = Transform {
                translation: -(rotation * pivot) * scale,
                rotation,
                scale: Vec3::splat(scale),
            };
            let material = if finish::uses_chart(rig) {
                let chart = state
                    .chart
                    .get_or_insert_with(|| self.images.add(finish::chart()));
                finish::material(chart.clone())
            } else {
                let flow = state
                    .currents
                    .get_or_insert_with(|| kettlurk_flow::Surface::new(&mut self.images));
                let mut material = StandardMaterial::default();
                flow.apply(&mut material, true, true, kettlurk_flow::phase(0., still));
                material.emissive = flow.glow(true, true, 0., palette);
                material
            };
            let material = self.materials.add(material);
            stage.subject = Some(spawn_subject(
                &mut self.commands,
                &mut self.meshes,
                &mut self.binds,
                stage.root,
                LAYER,
                rig,
                palette,
                material,
                pose,
                back,
                pivot,
                scale,
            ));
        } else if let Some(s) = &mut stage.subject {
            let t = if still {
                0.
            } else {
                s.seconds + self.time.delta_secs().min(0.1)
            };
            if t != s.seconds {
                s.seconds = t;
                let turn = (TAU * t / 8.).sin() * ARC;
                let rotation = orientation(rig, back, turn);
                if let Ok(mut root) = self.transforms.get_mut(s.root) {
                    root.rotation = rotation;
                    root.translation = -(rotation * s.pivot) * s.scale;
                }
                if rig
                    .sample_into(Clip::Idle, t, Playback::Loop, &mut s.pose)
                    .is_ok()
                {
                    for (&entity, &pose) in s.joints.iter().zip(&s.pose) {
                        if let Ok(mut joint) = self.transforms.get_mut(entity) {
                            joint.set_if_neq(pose);
                        }
                    }
                }
                if !finish::uses_chart(rig)
                    && let Some(flow) = &state.currents
                    && let Some(mut m) = self.materials.get_mut(&s.material)
                {
                    flow.apply(&mut m, true, true, kettlurk_flow::phase(t, still));
                }
            }
        }
        Some(stage.target.clone())
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_subject(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    binds: &mut Assets<SkinnedMeshInverseBindposes>,
    parent_root: Entity,
    layer: usize,
    rig: &'static SpeciesRig,
    palette: Option<VisualPokemonModelPalette>,
    material: Handle<StandardMaterial>,
    pose: Transform,
    back: bool,
    pivot: Vec3,
    scale: f32,
) -> Subject {
    let data = palette.map_or_else(
        || rig.neutral.clone(),
        |palette| pokemon_appearance::mesh(&rig.neutral, palette, Some(rig)),
    );
    let mut mesh = data.into_mesh();
    rig.upload_skin(&mut mesh);
    let root = commands
        .spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            pose,
            ModeledActor,
            RenderLayers::layer(layer),
        ))
        .id();
    commands.entity(parent_root).add_child(root);
    let mut joints = Vec::with_capacity(rig.joints.len());
    for joint in &rig.joints {
        let child = commands
            .spawn((joint.bind, Visibility::default(), ModeledActor))
            .id();
        let parent = joint.parent.map_or(root, |i| joints[i]);
        commands.entity(parent).add_child(child);
        joints.push(child);
    }
    let inverses: Vec<_> = rig.joints.iter().map(|j| j.inverse_bind).collect();
    commands.entity(root).insert(SkinnedMesh {
        inverse_bindposes: binds.add(SkinnedMeshInverseBindposes::from(inverses)),
        joints: joints.clone(),
    });
    Subject {
        root,
        rig,
        palette,
        material,
        joints,
        back,
        pivot,
        scale,
        seconds: 0.,
        pose: rig.joints.iter().map(|joint| joint.bind).collect(),
    }
}
