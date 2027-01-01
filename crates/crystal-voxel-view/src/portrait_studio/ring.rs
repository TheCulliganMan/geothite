//! A private camera onto the State Fair. The shell owns every decision,
//! movement, mark and cue. This scene only animates that resolved state.
mod grounds;

use bevy::camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers};
use bevy::prelude::{
    AmbientLight, Camera, Camera3d, Color, Entity, Handle, Image, Mesh, Mesh3d, MeshMaterial3d,
    Msaa, PerspectiveProjection, PointLight, Projection, Quat, StandardMaterial, Transform, Vec3,
    Visibility,
};
use bevy::render::view::Tonemapping;
use crystal_render_api::{PlayerStyle, VisualPokemonModelPalette};
use std::f32::consts::{PI, TAU};

use super::{PortraitStudio, Subject, spawn_subject};
use crate::new_bark_actors::{ModeledActor, character_meshes::CharacterKind};
use crate::northstar_people::Model;
use crate::open_people;
use crate::open_people_skin::Person;
use crate::regional_mesh::finish;
use crate::regional_species::{self, Gait};
use crate::species_rig::{Clip, Playback};

const LAYER: usize = 25;

/// Camera cues for the shared ring. Grid coordinates increase east and south.
#[derive(Clone, Copy)]
pub enum Shot {
    Entrance,
    Inspection,
    Course {
        handler: (i32, i32),
        partner: (i32, i32),
        mark: (i32, i32),
        facing: u8,
    },
    Routine {
        effect: usize,
        score: u8,
        ovation: bool,
    },
    Award,
}

/// Current contestant, appearance and show clock in seconds.
pub struct RingFrame<'a> {
    pub species: &'a str,
    pub palette: Option<VisualPokemonModelPalette>,
    pub handler: &'static str,
    pub style: Option<PlayerStyle>,
    pub accessory: u8,
    pub shot: Shot,
    pub elapsed: f32,
    pub time: f32,
    pub glyph: fn(char) -> [u8; 7],
}

struct Human {
    name: &'static str,
    root: Entity,
    person: Person,
    width: f32,
}

pub(super) struct Arena {
    pub(super) root: Entity,
    camera: Entity,
    target: Handle<Image>,
    cast: Vec<Human>,
    subject: Option<Subject>,
    props: Vec<Entity>,
    shapes: Vec<Handle<Mesh>>,
    used: usize,
    mover: Vec3,
    follower: Vec3,
    walking: bool,
    stride: f32,
}

fn grid((x, z): (i32, i32)) -> Vec3 {
    Vec3::new(x as f32 * 1.17, 0., z as f32 * 1.17)
}

impl PortraitStudio<'_, '_> {
    fn ring_person(
        &mut self,
        root: Entity,
        name: &'static str,
        style: Option<PlayerStyle>,
    ) -> Option<Human> {
        let model = Model::find(name)?;
        let base = model.look().base;
        let rig = open_people::get(base)?;
        let human = self
            .commands
            .spawn((Transform::IDENTITY, Visibility::Inherited, ModeledActor))
            .id();
        self.commands.entity(root).add_child(human);
        let person = self.people.people_gpu.spawn_on_layer(
            base,
            CharacterKind::Northstar(model),
            rig.clone(),
            human,
            false,
            false,
            None,
            style,
            LAYER,
            self.paint.presentation(),
            &mut self.commands,
            &mut self.meshes,
            &mut self.materials,
            &mut self.images,
            &mut self.binds,
        );
        Some(Human {
            name,
            root: human,
            person,
            width: model.look().width,
        })
    }

    fn open_ring(&mut self, f: &RingFrame<'_>) -> Arena {
        let root = self
            .commands
            .spawn((Transform::IDENTITY, Visibility::Inherited))
            .id();
        let mut image = super::target();
        image.resize(bevy::render::render_resource::Extent3d {
            width: 960,
            height: 864,
            depth_or_array_layers: 1,
        });
        let target = self.images.add(image);
        let camera = self
            .commands
            .spawn((
                Camera3d::default(),
                Camera {
                    order: -6,
                    clear_color: ClearColorConfig::Custom(Color::srgb(0.53, 0.81, 0.93)),
                    ..Default::default()
                },
                RenderTarget::Image(target.clone().into()),
                Projection::Perspective(PerspectiveProjection {
                    fov: 1.016,
                    near: 0.08,
                    far: 65.,
                    ..Default::default()
                }),
                Transform::from_xyz(0., 1.9, 6.).looking_at(Vec3::Y, Vec3::Y),
                AmbientLight {
                    color: Color::srgb(0.99, 0.97, 1.),
                    brightness: 2850.,
                    ..Default::default()
                },
                bevy::camera::Exposure { ev100: 12. },
                Msaa::Sample4,
                Tonemapping::AcesFitted,
                RenderLayers::layer(LAYER),
                ModeledActor,
            ))
            .id();
        self.commands.entity(root).add_child(camera);
        for (x, y, z, power, rgb) in [
            (-4., 7., 5., 8_700_000., [1., 0.94, 0.77]),
            (5., 5., 1., 4_600_000., [0.76, 0.9, 1.]),
            (0., 6., -6., 6_600_000., [1., 0.83, 0.58]),
        ] {
            let id = self
                .commands
                .spawn((
                    PointLight {
                        color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                        intensity: power,
                        range: 24.,
                        radius: 1.35,
                        shadow_maps_enabled: false,
                        ..Default::default()
                    },
                    Transform::from_xyz(x, y, z),
                    RenderLayers::layer(LAYER),
                ))
                .id();
            self.commands.entity(root).add_child(id);
        }
        let paint = self.materials.add(StandardMaterial {
            cull_mode: None,
            perceptual_roughness: 0.91,
            ..Default::default()
        });
        let field = self
            .commands
            .spawn((
                Mesh3d(self.meshes.add(grounds::oval(f.glyph))),
                MeshMaterial3d(paint.clone()),
                Transform::IDENTITY,
                RenderLayers::layer(LAYER),
            ))
            .id();
        self.commands.entity(root).add_child(field);
        let mut cast = Vec::new();
        for (i, name) in [
            f.handler,
            "mn_resident_teacher_wardrobe_red",
            "mn_resident_gentleman_wardrobe_gray",
            "mn_resident_teacher_wardrobe_gold",
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(actor) = self.ring_person(root, name, if i == 0 { f.style } else { None }) {
                cast.push(actor);
            }
        }
        let shapes: Vec<_> = (0..=32)
            .map(|i| self.meshes.add(grounds::prop(i, f.glyph)))
            .collect();
        let mut props = Vec::new();
        for _ in 0..62 {
            let id = self
                .commands
                .spawn((
                    Mesh3d(shapes[0].clone()),
                    MeshMaterial3d(paint.clone()),
                    Transform::IDENTITY,
                    ModeledActor,
                    Visibility::Hidden,
                    RenderLayers::layer(LAYER),
                ))
                .id();
            self.commands.entity(root).add_child(id);
            props.push(id);
        }
        Arena {
            root,
            camera,
            target,
            cast,
            subject: None,
            props,
            shapes,
            used: 0,
            mover: Vec3::ZERO,
            follower: Vec3::ZERO,
            walking: false,
            stride: 0.,
        }
    }

    /// Render the current entrant with the same bones, palette and movement
    /// curves as the field. Returns None when no regional rig has loaded.
    pub fn show_ring(&mut self, f: RingFrame<'_>) -> Option<Handle<Image>> {
        let rig = regional_species::rig(f.species)?;
        let mut ring = self.state.ring.take().unwrap_or_else(|| self.open_ring(&f));
        if let Some(actor) = ring.cast.first_mut()
            && actor.name != f.handler
            && let Some(new) = self.ring_person(ring.root, f.handler, f.style)
        {
            self.commands.entity(actor.root).despawn();
            *actor = new;
        }
        if ring
            .subject
            .as_ref()
            .is_none_or(|s| s.rig.species != rig.species || s.palette != f.palette)
        {
            if let Some(old) = ring.subject.take() {
                self.commands.entity(old.root).despawn();
            }
            let chart = self
                .state
                .chart
                .get_or_insert_with(|| self.images.add(finish::chart()))
                .clone();
            let material = self.materials.add(finish::material(chart));
            let (lo, hi) = rig.neutral_bounds;
            let pivot = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
            let scale = 1.95 / (hi - lo).max_element().max(0.01);
            ring.subject = Some(spawn_subject(
                &mut self.commands,
                &mut self.meshes,
                &mut self.binds,
                ring.root,
                LAYER,
                rig,
                f.palette,
                material,
                Transform::IDENTITY,
                false,
                pivot,
                scale,
            ));
        }
        self.pose_ring(&mut ring, &f);
        let image = ring.target.clone();
        self.state.ring = Some(ring);
        Some(image)
    }

    fn pose_ring(&mut self, a: &mut Arena, f: &RingFrame<'_>) {
        let reduced = self.reduced.as_deref().is_some_and(|m| m.0);
        let t = f.time;
        let age = f.elapsed;
        let dt = self.time.delta_secs().min(0.12);
        let walk = matches!(f.shot, Shot::Course { .. });
        let award = matches!(f.shot, Shot::Award);
        let act = matches!(f.shot, Shot::Routine { .. });
        let mut human = Vec3::new(-1.63, 0., -0.42);
        let mut mon = Vec3::new(0.48, 0., 0.08);
        let mut yaw = -0.31;
        let mut handler_yaw = 0.7;
        let mut speed = 0.;
        let focus = Vec3::new(0., 1.23, 0.);
        let mut eye = Vec3::new(0.2, 1.97, 5.6);
        let mut aim = focus;
        let previous = a.used;
        a.used = 0;
        let mut prop = |kind: usize, at: Vec3, scale: Vec3, rot: Quat| {
            let Some(&id) = a.props.get(a.used) else {
                return;
            };
            self.commands.entity(id).insert((
                Mesh3d(a.shapes[kind].clone()),
                Visibility::Inherited,
                Transform {
                    translation: at,
                    scale,
                    rotation: rot,
                },
            ));
            a.used += 1;
        };
        let plain = Quat::IDENTITY;
        match f.shot {
            Shot::Entrance => {
                let approach = if reduced {
                    0.
                } else {
                    (1. - age / 1.6).max(0.)
                };
                eye.z += 2. * approach;
                human.z -= 1.5 * approach;
                mon.z -= 1.5 * approach;
                speed = if approach > 0. { 1. } else { 0. };
            }
            Shot::Inspection => {
                eye = Vec3::new(0.9 * (t * 0.55).sin(), 1.49, 4.5);
                aim = Vec3::new(0.17, 1.08, 0.);
                yaw += 0.33 * (t * 1.7).sin();
            }
            Shot::Course {
                handler,
                partner,
                mark,
                facing,
            } => {
                let h = grid(handler);
                let p = grid(partner);
                if !a.walking || reduced {
                    a.mover = h;
                    a.follower = p;
                }
                let distance = a.mover.distance(h);
                let step = (dt * 7.).min(distance);
                a.mover += (h - a.mover).normalize_or_zero() * step;
                a.follower +=
                    (p - a.follower).normalize_or_zero() * (dt * 8.5).min(p.distance(a.follower));
                a.stride += step * 4.5;
                human = a.mover;
                mon = a.follower;
                speed = (distance * 3.).min(1.);
                handler_yaw = [0., PI, -PI * 0.5, PI * 0.5][usize::from(facing)];
                yaw = handler_yaw;
                eye = Vec3::new(0., 10.7, 8.27);
                aim = Vec3::new(0., 0., -0.45);
                prop(28, Vec3::ZERO, Vec3::ONE, plain);
                prop(
                    0,
                    grid(mark),
                    Vec3::splat(1. + 0.09 * (t * 6.).sin()),
                    plain,
                );
                for x in [-2, 2] {
                    prop(1, grid((x, 0)), Vec3::ONE, plain);
                }
            }
            Shot::Routine {
                effect,
                score,
                ovation,
            } => {
                eye = Vec3::new(-0.69 + 1.35 * (age * 0.85).min(1.), 1.49, 4.57);
                aim = Vec3::new(0.15, 1.12, 0.);
                let progress = (age / 1.5).clamp(0., 1.);
                let arc = (PI * progress).sin();
                yaw += match effect {
                    0 | 12 => TAU * progress,
                    3 => -arc * 1.2,
                    _ => arc * 0.32,
                };
                mon.x += match effect {
                    10 | 12 | 14 => (age * 7.).sin() * 0.52,
                    _ => 0.,
                };
                mon.y += match effect {
                    3 | 9 => 0.,
                    10 | 12 => 0.27 * (age * 8.).sin().abs(),
                    _ => 0.28 * arc,
                };
                if effect == 12 {
                    human.y = mon.y;
                }
                for n in 0..32 {
                    let u = n as f32 / 32.;
                    let angle = TAU * u * 3. + age * 2.;
                    let wave = (age * 0.62 + u).fract();
                    let (kind, x, y, z, r) = match effect {
                        8 | 11 => (
                            20,
                            (u * 97.).sin() * (0.6 + wave),
                            0.1 + wave * (1. - wave) * 8.8,
                            (u * 73.).cos() * 0.6,
                            0.068,
                        ),
                        10 | 14 => (
                            if effect == 10 { 20 } else { 23 },
                            (u - 0.5) * 3.,
                            0.08 + (n % 2) as f32 * 0.065,
                            (u * 12.).sin() * 0.65,
                            0.068,
                        ),
                        13 | 1 => (
                            22,
                            angle.sin() * (1. - wave),
                            wave * 2.5,
                            angle.cos() * (1. - wave),
                            0.098 * (1. - wave) + 0.018,
                        ),
                        2 => (
                            21,
                            angle.sin() * 1.3,
                            8. * wave * (1. - wave),
                            angle.cos() * 0.86,
                            0.055,
                        ),
                        9 => (
                            20,
                            1. + angle.sin() * 0.36,
                            0.08 + u * 1.4,
                            angle.cos() * 0.31,
                            0.13,
                        ),
                        _ => (
                            if n % 2 == 0 { 23 } else { 20 },
                            angle.cos() * 1.16,
                            1.1 + angle.sin() * 0.92,
                            (u * 42.).sin() * 0.65,
                            0.045,
                        ),
                    };
                    prop(kind, Vec3::new(x + mon.x, y, z), Vec3::splat(r), plain);
                }
                for i in 0..3 {
                    prop(
                        9 + usize::from(score),
                        Vec3::new((i as f32 - 1.) * 1.48, 0.73, -2.93),
                        Vec3::ONE,
                        plain,
                    );
                }
                if ovation {
                    eye.z += 0.8;
                    for n in 0..16 {
                        let phase = t * 6. + n as f32;
                        prop(
                            29 + n % 2,
                            Vec3::new(n as f32 * 0.8 - 6.35, 1.86 + 0.17 * phase.cos(), -5.95),
                            Vec3::ONE,
                            Quat::from_rotation_z(phase.sin() * 0.54),
                        );
                    }
                }
            }
            Shot::Award => {
                eye = Vec3::new(-0.35, 1.92, 5.48);
                aim = Vec3::new(0., 1.29, 0.);
                mon = Vec3::new(0.27, 0.63, 0.);
                human = Vec3::new(-1.24, 0.63, -0.2);
                prop(2, Vec3::ZERO, Vec3::ONE, plain);
                let display = Vec3::new(1.45, 0.63, 0.28);
                prop(26, display, Vec3::ONE, plain);
                prop(
                    3 + usize::from(f.accessory),
                    display + Vec3::new(0., 1.18, 0.135),
                    Vec3::splat(if f.accessory == 5 { 1.0 } else { 0.85 }),
                    Quat::from_rotation_y(-0.18) * Quat::from_rotation_z(0.028 * (t * 2.6).sin()),
                );
                for i in 0..40 {
                    let k = i as f32;
                    let y = (k * 0.273 - t * 0.39).rem_euclid(1.);
                    prop(
                        24 + i % 2,
                        Vec3::new(2.68 * (k * 7.3).sin(), y * 3.3, (k * 77.).cos() * 0.96),
                        Vec3::new(0.075, 0.139, 0.018),
                        Quat::from_rotation_z(k * 43. + t * 3.),
                    );
                }
            }
        }
        a.walking = walk;
        // Frame the course and stage a little above the controls.
        let forward = (aim - eye).normalize();
        let up = forward.cross(Vec3::Y).normalize().cross(forward);
        aim -= up * eye.distance(aim) * if walk { 0.098 } else { 0.062 };
        if let Ok(mut camera) = self.transforms.get_mut(a.camera) {
            *camera = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
        }
        let gait = regional_species::gait(f.species);
        let size = if walk {
            0.57
        } else if award {
            0.83
        } else {
            1.
        };
        let base = if award { 0.636 } else { 0.018 };
        let shadow = if matches!(gait, Some(Gait::Swim)) {
            27
        } else {
            3
        };
        prop(
            shadow,
            Vec3::new(mon.x, base, mon.z),
            Vec3::splat(size * 0.78),
            plain,
        );
        prop(
            3,
            Vec3::new(human.x, base, human.z),
            Vec3::splat(if walk { 0.41 } else { 0.61 }),
            plain,
        );
        if matches!(gait, Some(Gait::Wing | Gait::Hover)) {
            mon.y += 0.23 * size;
        }
        if f.accessory > 0 {
            let angle = Quat::from_rotation_y(handler_yaw);
            prop(
                if f.accessory < 6 {
                    3 + usize::from(f.accessory)
                } else {
                    25 + usize::from(f.accessory)
                },
                human + angle * Vec3::new(-0.088, 1.255, 0.27) * size,
                Vec3::splat(size * 0.235),
                angle,
            );
        }
        for &id in a.props.iter().take(previous).skip(a.used) {
            self.commands.entity(id).insert(Visibility::Hidden);
        }
        for (i, actor) in a.cast.iter_mut().enumerate() {
            let (position, angle, k) = if i == 0 {
                (human, handler_yaw, 0.60 * size)
            } else {
                let j = i as f32 - 2.;
                let mut pos = Vec3::new(j * 1.48, 0., -4.02);
                if i == 1 && award {
                    pos = Vec3::new(2.46, 0., -0.3);
                }
                if i == 2 && matches!(f.shot, Shot::Inspection) {
                    pos = Vec3::new(1.8, -0.01, -1.1);
                }
                (pos, if pos.z > -3. { -0.9 } else { -j * 0.18 }, 0.565)
            };
            if let Ok(mut root) = self.transforms.get_mut(actor.root) {
                *root = Transform {
                    translation: position,
                    rotation: Quat::from_rotation_y(angle),
                    scale: Vec3::new(actor.width, 1., 1.) * k,
                };
            }
            if i == 0 && (award || act) && !reduced {
                actor
                    .person
                    .trainer_pose
                    .get_or_insert_default()
                    .converse(true, dt);
            } else {
                actor.person.trainer_pose = None;
            }
            actor.person.update(
                if walk { a.stride } else { age * 7. },
                if i == 0 { speed } else { 0. },
                t,
                &mut self.transforms,
            );
        }
        if let Some(s) = &mut a.subject {
            let mut rotation = Quat::from_rotation_y(yaw);
            if let Some(studio) = &s.rig.studio {
                rotation *= Quat::from_rotation_y(studio.portrait[0][0] + 0.38);
            }
            let scale = s.scale * size;
            if let Ok(mut root) = self.transforms.get_mut(s.root) {
                *root = Transform {
                    translation: mon - rotation * s.pivot * scale,
                    rotation,
                    scale: Vec3::splat(scale),
                };
            }
            if act || award {
                let _ = s.rig.sample_into(
                    Clip::Attack,
                    age.min(1.) * s.rig.clip(Clip::Attack).duration,
                    Playback::Clamp,
                    &mut s.pose,
                );
            } else {
                s.rig.sample_locomotion(
                    t,
                    if walk { a.stride } else { t * 8. },
                    speed,
                    &mut s.pose,
                );
            }
            for (&id, &pose) in s.joints.iter().zip(&s.pose) {
                if let Ok(mut bone) = self.transforms.get_mut(id) {
                    *bone = pose;
                }
            }
        }
    }
}
