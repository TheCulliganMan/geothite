//! Read a palette-independent studio model once, on first sight of the
//! corresponding species in a verified Minnesota game content bank.

use bevy::prelude::{Mat4, Quat, Transform, Vec3};
use gltf::animation::{Interpolation, util::ReadOutputs};
use serde::Deserialize;

use super::{Bounds, Focus, Performance, Take, Track, curvature, locomotion};
use crate::mesh::SurfaceMeshData;
use crate::model_storage::{self, Source};
use crate::regional_mesh::finish;
use crate::regional_species;
use crate::species_rig::{self, Anatomy, Clip, Joint, Species, SpeciesClip, SpeciesRig};

type Extent = [[f32; 3]; 2];

#[derive(Deserialize)]
struct Sweeps {
    idle: Extent,
    travel: Extent,
    attack: Extent,
    hit: Extent,
    portrait: [[f32; 2]; 2],
    regions: Vec<Extent>,
    parts: Vec<finish::StudioPart>,
    #[serde(default)]
    supports: Vec<usize>,
    #[serde(default)]
    spray: Option<[usize; 6]>,
}

fn bounds([lo, hi]: Extent) -> Result<Bounds, String> {
    let low = Vec3::from_array(lo);
    let high = Vec3::from_array(hi);
    if !low.is_finite() || !high.is_finite() || !low.cmple(high).all() {
        return Err("invalid figure extent".into());
    }
    Ok((low, high))
}

fn union(a: Bounds, b: Bounds) -> Bounds {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The rest of the native species engine uses floor-centered, unit-height
/// coordinates. Studio reduction can move the exact crown and sole by many
/// percent relative to the artist's original one-unit scene. Normalize the
/// entire coordinate system once, not only the surface (which would detach
/// its animation from the skeleton). Uniform scaling preserves silhouette,
/// longitudinal physical dimensions, and every artist-authored rotation.
#[derive(Clone, Copy)]
struct StandingSpace {
    scale: f32,
    shift: Vec3,
}

impl StandingSpace {
    fn new((lo, hi): Bounds) -> Result<Self, String> {
        let height = hi.y - lo.y;
        if !height.is_finite() || height <= 0.0001 || !lo.is_finite() || !hi.is_finite() {
            return Err("figure has no finite standing height".into());
        }
        let scale = height.recip();
        Ok(Self { scale, shift: Vec3::Y * (-lo.y * scale) })
    }

    fn point(self, p: Vec3) -> Vec3 { p * self.scale + self.shift }

    fn box_bounds(self, (lo, hi): Bounds) -> Bounds { (self.point(lo), self.point(hi)) }

    fn local_translation(self, parent: Option<usize>, p: Vec3) -> Vec3 {
        // Root is the runtime placement/contact/swimming pivot. Keep it
        // identity; every direct root child receives the common floor shift.
        p * self.scale + if parent == Some(0) { self.shift } else { Vec3::ZERO }
    }

    fn joints(self, joints: &mut [Joint]) -> Result<(), String> {
        let root = joints.first().ok_or("missing figure root")?;
        if root.parent.is_some() || !root.bind.to_matrix().abs_diff_eq(Mat4::IDENTITY, 0.00001)
            || !root.inverse_bind.abs_diff_eq(Mat4::IDENTITY, 0.00001) {
            return Err("figure requires identity placement root".into());
        }
        let scale = Mat4::from_scale(Vec3::splat(self.scale));
        let unscale = Mat4::from_scale(Vec3::splat(self.scale.recip()));
        let unshift = Mat4::from_translation(-self.shift);
        for joint in &mut joints[1..] {
            joint.bind.translation = self.local_translation(joint.parent, joint.bind.translation);
            // If G is the original joint's global matrix, new G is
            // T_shift S G S^-1. Its inverse is S G^-1 S^-1 T_-shift.
            joint.inverse_bind = scale * joint.inverse_bind * unscale * unshift;
        }
        Ok(())
    }

    fn take(self, mut take: Take, joints: &[Joint]) -> Take {
        for (track, joint) in take.tracks.iter_mut().zip(joints).skip(1) {
            for p in &mut track.positions {
                *p = self.local_translation(joint.parent, *p);
            }
        }
        take
    }
}

fn skeleton(skin: &gltf::Skin<'_>, bytes: &[u8]) -> Result<(Vec<Joint>, Focus), String> {
    let count = skin.joints().len();
    if !(2..=256).contains(&count) {
        return Err("figure joint count outside GPU range".into());
    }
    let matrices = skin
        .reader(|_| Some(bytes))
        .read_inverse_bind_matrices()
        .ok_or("missing figure inverse bind matrices")?;
    if matrices.len() != count {
        return Err("figure bind count disagrees with skeleton".into());
    }
    let mut parents = vec![None; count];
    let mut joints = Vec::with_capacity(count);
    let mut head = None;
    let mut neck = None;
    let mut body = None;
    let mut balance = None;
    for (i, (node, inverse)) in skin.joints().zip(matrices).enumerate() {
        if node.index() != i || (i != 0 && parents[i].is_none()) {
            return Err("figure requires parent-first joints".into());
        }
        for child in node.children() {
            let j = child.index();
            if j <= i || j >= count || parents[j].replace(i).is_some() {
                return Err("invalid figure hierarchy".into());
            }
        }
        let name = node.name().ok_or("unnamed figure control")?;
        match name.split('/').nth(1) {
            Some("head" | "face") => head = Some(i),
            Some("neck") => neck = Some(i),
            Some("body") => body = Some(i),
            Some("balance") => balance = Some(i),
            _ => {}
        }
        let (translation, rotation, scale) = node.transform().decomposed();
        let bind = Transform {
            translation: Vec3::from_array(translation),
            rotation: Quat::from_array(rotation).normalize(),
            scale: Vec3::from_array(scale),
        };
        let inverse_bind = Mat4::from_cols_array_2d(&inverse);
        if !inverse_bind.is_finite() || !bind.rotation.is_finite()
            || !bind.translation.is_finite() || !bind.scale.is_finite()
        {
            return Err("invalid figure bind transform".into());
        }
        joints.push(Joint {
            name: name.to_owned(),
            parent: parents[i],
            bind,
            inverse_bind,
        });
    }
    let body = body.or(balance).unwrap_or(1);
    let head = head.or(neck).filter(|&pivot| pivot != body);
    let height = head.map_or(0.68, |pivot| {
        joints[pivot].inverse_bind.inverse().w_axis.y.clamp(0.25, 0.95)
    });
    Ok((joints, Focus { body, head, height }))
}

fn take(
    document: &gltf::Gltf,
    bytes: &[u8],
    name: &str,
    count: usize,
    last: usize,
) -> Result<Take, String> {
    let animation = document
        .animations()
        .find(|clip| clip.name() == Some(name))
        .ok_or_else(|| format!("missing {name} performance"))?;
    let mut tracks = vec![Track::default(); count];
    let mut time_index = None;
    for channel in animation.channels() {
        let target = channel.target().node().index();
        if target == 0
            || target >= count
            || channel.sampler().interpolation() != Interpolation::Linear
        {
            return Err("invalid figure channel".into());
        }
        let reader = channel.reader(|_| Some(bytes));
        let index = channel.sampler().input().index();
        if time_index != Some(index) {
            let times = reader.read_inputs().ok_or("missing figure clock")?;
            if times.len() != last + 1
                || times
                    .enumerate()
                    .any(|(i, t)| !t.is_finite() || (t - i as f32 / 24.).abs() > 0.00001)
            {
                return Err("figure requires a uniform 24 fps take".into());
            }
            time_index = Some(index);
        }
        let track = &mut tracks[target];
        let samples = match reader.read_outputs().ok_or("missing figure samples")? {
            ReadOutputs::Translations(keys) => {
                track.positions = keys.map(Vec3::from_array).collect();
                if track.positions.iter().any(|p| !p.is_finite()) {
                    return Err("invalid figure translation".into());
                }
                track.positions.len()
            }
            ReadOutputs::Rotations(keys) => {
                track.rotations = keys.into_f32().map(Quat::from_array).collect();
                for rotation in &mut track.rotations {
                    if !rotation.is_finite() || rotation.length_squared() < 0.00001 {
                        return Err("invalid figure rotation".into());
                    }
                    *rotation = rotation.normalize();
                }
                track.rotations.len()
            }
            ReadOutputs::Scales(keys) => {
                track.scales = keys.map(Vec3::from_array).collect();
                if track.scales.iter().any(|s| !s.is_finite()) {
                    return Err("invalid figure scale".into());
                }
                track.scales.len()
            }
            ReadOutputs::MorphTargetWeights(_) => return Err("unexpected figure morph stream".into()),
        };
        if samples != last + 1 {
            return Err("figure channel length disagrees with clock".into());
        }
    }
    Ok(Take { last, tracks })
}

fn cue(clip: Clip) -> SpeciesClip {
    // The studio's anticipation, strike and follow-through fit the existing
    // impact windows. Changing their duration here would change move timing.
    SpeciesClip {
        name: clip.suffix().to_owned(),
        duration: match clip {
            Clip::Idle => 2.,
            Clip::Attack => 0.58,
            Clip::Hit => 0.38,
        },
        loop_suggested: clip == Clip::Idle,
        cue_relative: clip != Clip::Idle,
        extras: String::new(),
        times: Vec::new(),
        rotations: Vec::new(),
        offsets: Vec::new(),
    }
}

/// Decode the single skinned primitive and its artist-authored takes.
/// Returns an error before publication if the embedded model is malformed.
pub(crate) fn figure(name: &'static str, source: Source<'_>) -> Result<SpeciesRig, String> {
    let data = model_storage::decode_bytes(source)?;
    let document = gltf::Gltf::from_slice(&data).map_err(|err| err.to_string())?;
    let bytes = document.blob.as_deref().ok_or("figure requires a binary buffer")?;
    let skin = document.skins().next().ok_or("missing figure skin")?;
    if !skin.name().is_some_and(|label| label.eq_ignore_ascii_case(name)) {
        return Err(format!("incorrect figure for {name}"));
    }
    let (mut joints, mut focus) = skeleton(&skin, bytes)?;
    let count = joints.len();
    let sweeps: Sweeps = species_rig::read_extras(skin.extras())?;
    // The artist places a camera around the upright sculpt. The menu
    // holds its camera still and rotates the character in the opposite yaw.
    if sweeps.portrait.iter().any(|&[bearing, elevation]| {
        !(-180.0..=180.0).contains(&bearing) || !(-90.0..=90.0).contains(&elevation)
    }) {
        return Err("invalid figure portrait angles".into());
    }
    let portrait = sweeps.portrait.map(|[bearing, elevation]| {
        [-bearing.to_radians(), elevation.to_radians()]
    });
    let mesh = document.meshes().next().ok_or("missing figure mesh")?;
    let primitive = mesh.primitives().next().ok_or("missing figure surface")?;
    let reader = primitive.reader(|_| Some(bytes));
    let mut neutral = SurfaceMeshData {
        positions: reader.read_positions().ok_or("missing figure positions")?.collect(),
        normals: reader.read_normals().ok_or("missing figure normals")?.collect(),
        uvs: reader.read_tex_coords(0).ok_or("missing figure finish")?.into_f32().collect(),
        colors: reader.read_colors(0).ok_or("missing figure pigment")?.into_rgba_f32().collect(),
        indices: reader.read_indices().ok_or("missing figure faces")?.into_u32().collect(),
        ..Default::default()
    };
    let mut joint_indices: Vec<_> = reader.read_joints(0).ok_or("missing figure joints")?.into_u16().collect();
    let mut joint_weights: Vec<_> = reader.read_weights(0).ok_or("missing figure weights")?.into_f32().collect();
    let vertices = neutral.positions.len();
    let covered = sweeps
        .parts
        .iter()
        .try_fold(0_usize, |n, part| n.checked_add(part.vertices));
    if vertices == 0 || neutral.indices.is_empty() || !neutral.indices.len().is_multiple_of(3)
        || neutral.indices.iter().any(|&i| i as usize >= vertices)
        || neutral.normals.len() != vertices || neutral.uvs.len() != vertices
        || neutral.colors.len() != vertices || joint_indices.len() != vertices
        || joint_weights.len() != vertices
        || joint_indices.iter().flatten().any(|&id| usize::from(id) >= count)
        || sweeps.spray.is_some_and(|ids| ids.iter().any(|&i| i >= vertices))
        || (name == "kettlurk") != sweeps.spray.is_some()
        || sweeps.parts.iter().any(|part| part.vertices == 0)
        || covered != Some(vertices)
    {
        return Err("inconsistent figure mesh streams".into());
    }
    let gait = regional_species::gait(name).ok_or("figure outside regional roster")?;
    if neutral.positions.iter().chain(&neutral.normals).flatten().any(|v| !v.is_finite()) {
        return Err("non-finite figure surface".into());
    }
    let source_bounds =
        species_rig::point_bounds(neutral.positions.iter().copied().map(Vec3::from_array));
    let space = StandingSpace::new(source_bounds)?;
    for p in &mut neutral.positions { *p = space.point(Vec3::from_array(*p)).to_array(); }
    space.joints(&mut joints)?;
    focus.height = focus.head.map_or(0.68, |pivot| {
        joints[pivot].inverse_bind.inverse().w_axis.y.clamp(0.25, 0.95)
    });
    let neutral_bounds =
        species_rig::point_bounds(neutral.positions.iter().copied().map(Vec3::from_array));
    let idle = union(neutral_bounds, space.box_bounds(bounds(sweeps.idle)?));
    let regions: Vec<_> = sweeps.regions.into_iter().map(|r| bounds(r).map(|b| space.box_bounds(b)))
        .collect::<Result<_, _>>()?;
    if regions.is_empty() || regions.len() > 27 {
        return Err("figure needs idle camera regions".into());
    }
    let animated_bounds = union(idle, union(space.box_bounds(bounds(sweeps.attack)?), space.box_bounds(bounds(sweeps.hit)?)));
    // Keep a swept sphere around the idle/stride union for additional gaze
    // and banking rotations. The camera uses the tighter per-region boxes.
    let envelope = union(idle, space.box_bounds(bounds(sweeps.travel)?));
    let hover_clearance = locomotion::clearance(gait, envelope);
    let radius = envelope.0.abs().max(envelope.1.abs()).length() + 0.2;
    let mut supports = Vec::new();
    let mut ink_widths = Vec::with_capacity(vertices);
    for (i, part) in sweeps.parts.iter().enumerate() {
        let first = ink_widths.len();
        ink_widths.extend(std::iter::repeat_n(part.ink, part.vertices));
        if i == 0 || sweeps.supports.contains(&i) {
            supports.push(first..first + part.vertices);
        }
    }
    finish::studio(&mut neutral, name, gait, &sweeps.parts);
    curvature::refine(
        &mut neutral,
        &mut joint_indices,
        &mut joint_weights,
        &mut ink_widths,
        &mut supports,
        neutral_bounds,
    );
    let ground_vertices = if hover_clearance == 0. {
        locomotion::contacts(&neutral.positions, neutral_bounds)
    } else {
        Vec::new()
    };
    let (paws, contact_groups) =
        locomotion::paws(&joints, &focus, &ground_vertices, &joint_indices, &joint_weights);
    let stride = space.take(take(&document, bytes, "travel", count, 32)?, &joints);
    let footfalls = if gait == regional_species::Gait::Bound {
        super::footfalls::Footfalls::from_skin(
            &joints,
            focus.body,
            &paws,
            &stride,
            &neutral.positions,
            &joint_indices,
            &joint_weights,
        )
    } else {
        None
    };
    let performance = Performance {
        gait,
        paws,
        contact_groups,
        supports,
        cues: [
            space.take(take(&document, bytes, "idle", count, 48)?, &joints),
            space.take(take(&document, bytes, "attack", count, 44)?, &joints),
            space.take(take(&document, bytes, "hit", count, 20)?, &joints),
        ],
        stride,
        footfalls,
        focus,
        portrait,
        idle,
        regions,
        moving: (Vec3::splat(-radius), Vec3::splat(radius) + Vec3::Y * hover_clearance),
        spray: sweeps.spray,
        ink_widths,
    };
    let anatomy = vec![Anatomy {
        name: name.to_owned(),
        vertices: 0..neutral.positions.len(),
        indices: 0..neutral.indices.len(),
        material: 0,
    }];
    Ok(SpeciesRig {
        species: Species::Procedural(name),
        relief: Default::default(),
        studio: Some(Box::new(performance)),
        anatomy,
        source_normals: neutral.normals.clone(),
        neutral,
        neutral_bounds,
        animated_bounds,
        joint_indices,
        joint_weights,
        joints,
        clips: Clip::ALL.map(cue),
        materials: Vec::new(),
        hover_clearance,
        motion_limbs: Vec::new(),
        crawl_segments: Vec::new(),
        walk_legs: Vec::new(),
        walk_cycle: locomotion::stride(gait),
        ground_vertices,
        flop_folds: Vec::new(),
    })
}

#[cfg(test)]
#[path = "normalization_tests.rs"]
mod normalization_tests;
