//! Ground contact for the local traveller. Sample the soles that were actually
//! posed on this frame. No input, step prediction, timers or save data flow
//! back into the controller.

use std::collections::VecDeque;
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::{
    AlphaMode, Assets, Color, Commands, Entity, Handle, Local, Mat3, Mesh, Mesh3d, MeshMaterial3d,
    Quat, Query, Res, ResMut, StandardMaterial, Time, Transform, Vec2, Vec3, Vec3Swizzles,
    Visibility, With,
};
use crystal_render_api::{VisualActorId, VisualBattleFrame, VisualOutdoorWeather, VisualWorldFrame};

use super::{ModeledActor, ModeledActors};
use crate::footing::{resolved_footing_height, tile_at_visual_point};
use crate::mesh::{SurfaceMeshData, TrackSurface, track_surface};
use crate::{GuideOverviewCapture, ReducedMotion, TerrainRevisionCache, VOXEL_RENDER_LAYER};
use crate::{VoxelViewSettings, VoxelViewStatus, minnesota};

const LIMIT: usize = 30;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Print {
    Snow,
    Rain,
    Soil,
    Grass,
    Sand,
}

impl Print {
    fn pigment(self) -> [f32; 4] {
        match self {
            Self::Snow => [0.26, 0.40, 0.56, 0.68],
            Self::Rain => [0.031, 0.068, 0.079, 0.46],
            Self::Soil => [0.116, 0.066, 0.016, 0.34],
            Self::Grass => [0.021, 0.095, 0.018, 0.32],
            Self::Sand => [0.21, 0.116, 0.041, 0.47],
        }
    }

    fn duration(self) -> f32 {
        match self {
            Self::Snow => 12.,
            Self::Sand => 5.4,
            Self::Rain => 2.6,
            Self::Soil => 1.9,
            Self::Grass => 0.88,
        }
    }
}

struct Ground<'a> {
    frame: &'a VisualWorldFrame,
    footing: &'a [f32],
    wet: bool,
    origin: Vec2,
}

impl Ground<'_> {
    fn sample(&self, point: Vec2) -> Option<(f32, Print)> {
        let visual = (point + self.origin) * Vec2::new(1., -1.);
        let cell = tile_at_visual_point(self.frame, visual)?;
        let tile = self.frame.tiles.get((cell.y * self.frame.grid_size.x + cell.x) as usize)?;
        if tile.column != cell.x || tile.row != cell.y || tile.priority {
            return None;
        }
        let map = self.frame.source_map_at(cell.x, cell.y);
        let local = self.frame.source_grid_origin_at(cell.x, cell.y) + cell.as_ivec2();
        let base = track_surface(map, &tile.source)?;
        let snow = minnesota::frame_snow_cover(self.frame, map, local.as_vec2().to_array());
        let print = if snow > 0.55 && base != TrackSurface::Paving {
            Print::Snow
        } else if self.wet {
            Print::Rain
        } else {
            match base {
                TrackSurface::Dirt => Print::Soil,
                TrackSurface::Grass => Print::Grass,
                TrackSurface::Sand => Print::Sand,
                TrackSurface::Paving => return None,
            }
        };
        let y = resolved_footing_height(self.frame, visual, self.footing)?;
        Some((y, print))
    }

    fn placement(&self, back: Vec2, front: Vec2, width: f32) -> Option<(Transform, Print)> {
        let (h0, surface) = self.sample(back)?;
        let (h1, other) = self.sample(front)?;
        let axis = front - back;
        let center = back.lerp(front, 0.5);
        let across = Vec2::new(axis.y, -axis.x).try_normalize()? * width;
        let (left, a) = self.sample(center - across * 0.5)?;
        let (right, b) = self.sample(center + across * 0.5)?;
        if [other, a, b].iter().any(|p| *p != surface)
            || (left - right).abs() > width * 0.33
            || (h1 - h0).abs() > axis.length() * 0.33
            || (h1 + h0 - left - right).abs() > 0.08
        {
            return None;
        }
        let forward = Vec3::new(axis.x, h1 - h0, axis.y);
        let side = Vec3::new(across.x, right - left, across.y).normalize();
        let up = forward.cross(side).normalize();
        let z = forward.normalize();
        let rotation = Quat::from_mat3(&Mat3::from_cols(up.cross(z), up, z));
        let y = (h0 + h1 + left + right) * 0.25 + 0.046;
        Some((Transform {
            translation: Vec3::new(center.x, y, center.y),
            rotation,
            scale: Vec3::new(width, 1., forward.length()),
        }, surface))
    }
}

// Shallow pressure ridges run around the heel and toe, with an open instep.
// A narrow pair of opposed chevrons marks each turn of the rear bicycle tire.
fn tread(wheel: bool) -> Mesh {
    let mut model = SurfaceMeshData::default();
    let mut row = |a: f32, b: f32, half: f32, cut: f32, shear: f32, shade: f32| {
        let base = model.positions.len() as u32;
        for (x, edge) in [(-half, cut), (0., 0.), (half, cut)] {
            for (z, alpha) in [(a + edge, 0.64), (b - edge, 1.)] {
                model.positions.push([x, 0., z + x.abs() * shear]);
                model.normals.push([0., 1., 0.]);
                model.colors.push([shade, shade, shade, alpha]);
                model.uvs.push([0.; 2]);
            }
        }
        for i in [base, base + 2] {
            model.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
        }
    };
    if wheel {
        for j in 0..4 {
            let z = j as f32 * 0.25 - 0.50;
            row(z, z + 0.19, 0.50, 0.018, 0.10, 0.73);
        }
    } else {
        row(-0.50, -0.36, 0.36, 0.047, 0., 0.84);
        row(-0.34, -0.20, 0.41, 0.011, 0., 0.57);
        row(-0.18, -0.06, 0.28, 0.026, 0., 1.06);
        row(0.015, 0.15, 0.48, 0.031, 0., 0.77);
        row(0.18, 0.32, 0.50, 0.014, 0., 0.51);
        row(0.34, 0.49, 0.42, 0.057, 0., 0.88);
    }
    model.into_mesh()
}

struct Mark {
    entity: Entity,
    paint: Handle<StandardMaterial>,
    surface: Print,
    age: f32,
    opacity: u8,
}

#[derive(Default)]
pub(crate) struct Trail {
    basis: VisualWorldFrame,
    root: Option<Entity>,
    shift: Vec2,
    offset: Option<Vec2>,
    last: Option<Vec2>,
    planted: [Option<Vec2>; 2],
    wheel: Option<Vec2>,
    marks: VecDeque<Mark>,
    meshes: [Option<Handle<Mesh>>; 2],
}

impl Trail {
    fn reset(&mut self, commands: &mut Commands) {
        if let Some(root) = self.root.take() {
            commands.entity(root).despawn();
        }
        self.last = None;
        self.wheel = None;
        self.planted = [None; 2];
        self.marks.clear();
        self.shift = Vec2::ZERO;
        self.offset = None;
        self.basis = VisualWorldFrame::default();
    }

    fn anchor(&mut self, frame: &VisualWorldFrame, commands: &mut Commands) -> Vec2 {
        if self.basis.map_id != frame.map_id || self.basis.tile_size != frame.tile_size
            || self.basis.snow_ground != frame.snow_ground
        {
            if let Some(shift) = self.basis.connected_source_shift(frame)
                && self.basis.tile_size == frame.tile_size
                && self.basis.snow_ground == frame.snow_ground
            {
                self.shift += shift.as_vec2() * frame.tile_size;
            } else {
                self.reset(commands);
            }
            self.basis.map_id = Arc::clone(&frame.map_id);
            self.basis.source_regions = Arc::clone(&frame.source_regions);
            self.basis.tile_size = frame.tile_size;
            self.basis.snow_ground = frame.snow_ground;
        }
        let center = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
        let offset = frame.center * Vec2::new(1., -1.) - center * frame.tile_size + self.shift;
        if self.offset != Some(offset)
            && let Some(root) = self.root
        {
            commands.entity(root).insert(Transform::from_xyz(offset.x, 0., offset.y));
        }
        self.offset = Some(offset);
        offset
    }

    fn age(&mut self, dt: f32, commands: &mut Commands, materials: &mut Assets<StandardMaterial>) {
        self.marks.retain_mut(|mark| {
            mark.age += dt;
            let life = 1. - mark.age / mark.surface.duration();
            if life <= 0. {
                commands.entity(mark.entity).despawn();
                return false;
            }
            let alpha = ((life * 3.).min(1.) * 16.).round() as u8;
            if alpha != mark.opacity {
                mark.opacity = alpha;
                if let Some(mut mat) = materials.get_mut(&mark.paint) {
                    let [r, g, b, a] = mark.surface.pigment();
                    mat.base_color = Color::linear_rgba(r, g, b, a * f32::from(alpha) / 16.);
                }
            }
            true
        });
    }

    fn place(
        &mut self,
        ground: &Ground<'_>,
        pair: [Vec2; 2],
        wheel: bool,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let unit = ground.frame.tile_size.y;
        let width = if wheel { 0.102 * unit } else { pair[0].distance(pair[1]) * 0.43 };
        let Some((pose, surface)) = ground.placement(pair[0], pair[1], width) else { return };
        let root = *self.root.get_or_insert_with(|| {
            let offset = ground.origin;
            commands.spawn((
                Transform::from_xyz(offset.x, 0., offset.y),
                Visibility::Inherited,
            )).id()
        });
        while self.marks.len() >= LIMIT {
            if let Some(old) = self.marks.pop_front() {
                commands.entity(old.entity).despawn();
            }
        }
        let model = self.meshes[usize::from(wheel)].get_or_insert_with(|| meshes.add(tread(wheel)));
        let [r, g, b, a] = surface.pigment();
        let paint = materials.add(StandardMaterial {
            base_color: Color::linear_rgba(r, g, b, a),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: if surface == Print::Rain { 0.22 } else { 0.96 },
            reflectance: 0.21,
            ..Default::default()
        });
        let entity = commands.spawn((
            Mesh3d(model.clone()),
            MeshMaterial3d(paint.clone()),
            pose,
            NotShadowCaster,
            NotShadowReceiver,
            RenderLayers::layer(VOXEL_RENDER_LAYER),
        )).id();
        commands.entity(root).add_child(entity);
        self.marks.push_back(Mark { entity, paint, surface, age: 0., opacity: 16 });
    }
}

pub(crate) fn update(
    mut commands: Commands,
    frame: Res<VisualWorldFrame>,
    actors: Res<ModeledActors>,
    cache: Res<TerrainRevisionCache>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    weather: Option<Res<VisualOutdoorWeather>>,
    battle: Option<Res<VisualBattleFrame>>,
    overview: Option<Res<GuideOverviewCapture>>,
    reduced: Option<Res<ReducedMotion>>,
    time: Res<Time>,
    roots: Query<&Transform, With<ModeledActor>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut trail: Local<Trail>,
) {
    let enabled = frame.active && settings.enabled && status.active && overview.is_none()
        && !reduced.is_some_and(|value| value.0)
        && !battle.is_some_and(|battle| battle.active)
        && minnesota::outdoors(&frame.map_id)
        && frame.tile_size.min_element() > 0.;
    let Some(player) = actors.instances.get(&VisualActorId::Player).filter(|_| enabled) else {
        if trail.last.is_some() || trail.root.is_some() {
            trail.reset(&mut commands);
        }
        return;
    };
    let Ok(root) = roots.get(player.entity) else { return };
    let origin = trail.anchor(&frame, &mut commands);
    trail.age(time.delta_secs(), &mut commands, &mut materials);
    let point = root.translation.xz() - origin;
    let Some(last) = trail.last.replace(point) else { return };
    let unit = frame.tile_size.y;
    let distance = last.distance(point);
    if !distance.is_finite() || distance > unit * 3. {
        trail.reset(&mut commands);
        return;
    }
    let person = &player.person;
    if person.surfing || person.canoe.is_some() || person.hop_step.is_some()
        || person.sitting.weight > 0.
    {
        trail.planted = [None; 2];
        trail.wheel = None;
        return;
    }
    if distance < 0.001 * unit {
        return;
    }
    let ground = Ground {
        frame: &frame,
        footing: &cache.footing_heights,
        origin,
        wet: weather.and_then(|v| v.intensity).is_some_and(|v| v.x > 0.12),
    };
    if person.bicycle.is_some() {
        trail.planted = [None; 2];
        let Some(bike) = actors.props.get(&VisualActorId::Player)
            .and_then(|p| roots.get(p.entity).ok()) else { return };
        let contact = bike.transform_point(Vec3::Z * crate::bicycle::REAR_AXLE).xz() - origin;
        let start = *trail.wheel.get_or_insert(contact);
        let length = start.distance(contact) / unit;
        if length > 2.5 {
            trail.wheel = Some(contact);
        } else if length > 0.41 {
            trail.place(&ground, [start, contact], true, &mut commands, &mut meshes, &mut materials);
            trail.wheel = Some(contact);
        }
        return;
    }
    trail.wheel = None;
    for side in 0..2 {
        let shoe = person.shoe(side).map(|p| root.transform_point(p));
        let lift = shoe[0].y.max(shoe[1].y) - root.translation.y;
        let [heel, toe] = shoe.map(|p| p.xz() - origin);
        let contact = heel.lerp(toe, 0.5);
        if lift > unit * 0.085 || heel.distance(toe) < unit * 0.12
            || trail.planted[side].is_some_and(|p| p.distance(contact) < unit * 0.73)
        {
            continue;
        }
        trail.planted[side] = Some(contact);
        trail.place(&ground, [heel, toe], false, &mut commands, &mut meshes, &mut materials);
    }
}
