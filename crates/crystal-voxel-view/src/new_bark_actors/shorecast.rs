//! The field controller owns the duration and outcome of each cast. The
//! temporary rod drawing carries the checked water cell through the same
//! retained scene that supplies the rider, boat and battle handoff.

mod geometry;
mod stroke;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::{
    Assets, Commands, Component, DetectChangesMut, Entity, Handle, IVec2, Local, Mesh, Mesh3d,
    MeshMaterial3d, Or, Query, Res, ResMut, StandardMaterial, Transform, Vec2, Vec3, Visibility, With,
};
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use super::{ModeledActor, ModeledActors, PLAYER_PRESENTATION_SCALE, source_at};
use crate::footing::{resolved_footing_height, visual_point_to_voxel};
use crate::model_storage::{include_model, pieces};
use crate::{TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelViewStatus};

pub(crate) use stroke::Pose;

/// Finish of the rod the player used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rod {
    /// Old Rod with a hand-wound line.
    Cane,
    /// Good Rod with a lake-green drum.
    Glass,
    /// Super Rod with a red wide-arbor reel.
    Lacquer,
}

/// One already displayed controller beat. No result is exposed before the bite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Elapsed cast frames, including the wait for a bite.
    Cast(u8),
    /// Elapsed hook frames.
    Hook(u8),
    /// The alert above the trainer.
    Alert,
    /// Hold the final pose until the field notice is dismissed.
    Hold {
        /// Whether the line stays under tension.
        bite: bool,
    },
}

/// Attached to the original rod sprite for exactly its lifetime.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastDrawing {
    /// The validated core water tile, including for unsuccessful casts.
    pub water: IVec2,
    /// The actual equipment tier.
    pub rod: Rod,
    /// Presentation state from the existing animation.
    pub stage: Stage,
}

/// Marks the classic exclamation. It stays visible until a modeled one replaces it.
#[derive(Component)]
pub struct StrikeAlert;

#[derive(Clone, Copy, PartialEq)]
struct Placement {
    pose: Pose,
    water: Vec3,
    through_ice: bool,
    alert: bool,
}

impl Placement {
    fn locate(
        frame: &VisualWorldFrame,
        heights: &[f32],
        pose: Pose,
        root: Transform,
        first_person: bool,
    ) -> Option<Self> {
        // A runtime tile spans two render cells on each axis. This location
        // must not follow camera drift or the player's sub-tile displacement.
        let cell = pose.water * 2 - frame.grid_origin;
        if cell.cmplt(IVec2::ZERO).any()
            || (cell + IVec2::ONE).cmpge(frame.grid_size.as_ivec2()).any()
        {
            return None;
        }
        let through_ice = source_at(frame, cell.as_uvec2())?.tileset_id.as_ref()
            == "mn_live_ice_hole";
        let relative = (cell + IVec2::ONE).as_vec2() - frame.grid_size.as_vec2() * 0.5;
        let center = frame.center + relative * frame.tile_size * Vec2::new(1., -1.);
        let height = resolved_footing_height(frame, center, heights)?;
        let target = visual_point_to_voxel(center, height);
        let mut water = root.rotation.inverse() * (target - root.translation) / root.scale;
        if pose.aboard && !through_ice {
            // Reach beyond the tapered bow. Leave the float and its first
            // wash inside the checked tile, even with a continuous stop.
            water.x += if water.x < -0.08 { -0.282 } else { 0.282 };
            water.z += 0.211;
        }
        Some(Self {
            pose,
            water,
            through_ice,
            alert: pose.alert && !first_person,
        })
    }
}

#[derive(Default)]
pub(crate) struct Tackle {
    kit: Option<pieces::Collection>,
    finish: Option<Handle<StandardMaterial>>,
    current: Option<(Entity, Placement, Transform)>,
}

impl Tackle {
    fn show(
        &mut self,
        root: Transform,
        placement: Placement,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Option<()> {
        if let Some((entity, last, transform)) = &mut self.current
            && placement == *last
        {
            if root != *transform {
                commands.entity(*entity).insert(root);
                *transform = root;
            }
            return Some(());
        }
        if self.kit.is_none() {
            self.kit = pieces::read(
                include_model!("models/northstar_furnishings/shorecast.glb"),
                42_000,
            );
        }
        let mesh = Mesh3d(meshes.add(geometry::model(self.kit.as_ref()?, placement)?.into_mesh()));
        if let Some((entity, previous, transform)) = &mut self.current {
            *transform = root;
            commands.entity(*entity).insert((root, mesh));
            *previous = placement;
        } else {
            let finish = self.finish.get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    perceptual_roughness: 0.54,
                    reflectance: 0.34,
                    ..Default::default()
                })
            });
            let entity = commands.spawn((
                mesh,
                MeshMaterial3d(finish.clone()),
                root,
                NotShadowCaster,
                RenderLayers::layer(VOXEL_RENDER_LAYER),
            )).id();
            self.current = Some((entity, placement, root));
        }
        Some(())
    }
}

pub(crate) fn draw(
    mut commands: Commands,
    mut tackle: Local<Tackle>,
    frame: Res<VisualWorldFrame>,
    status: Res<VoxelViewStatus>,
    settings: Res<VoxelViewSettings>,
    heights: Res<TerrainRevisionCache>,
    people: Res<ModeledActors>,
    bodies: Query<&Transform, With<ModeledActor>>,
    mut drawings: Query<
        (Option<&CastDrawing>, &mut Visibility),
        Or<(With<CastDrawing>, With<StrikeAlert>)>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if drawings.is_empty() && tackle.current.is_none() {
        return;
    }
    let shown = (|| {
        if !settings.enabled || !frame.active || !status.active || status.scene_held {
            return None;
        }
        let player = people.instances.get(&VisualActorId::Player)?;
        let pose = player.person.cast?;
        let source = drawings.iter().find_map(|(d, _)| d)?;
        if source.water != pose.water || source.rod != pose.rod {
            return None;
        }
        let size = frame.tile_size.y * 2. * PLAYER_PRESENTATION_SCALE;
        let root = (*bodies.get(player.entity).ok()?).with_scale(Vec3::splat(size));
        let placement = Placement::locate(
            &frame, &heights.footing_heights, pose, root, settings.camera.first_person,
        )?;
        tackle.show(root, placement, &mut commands, &mut meshes, &mut materials)?;
        Some(placement)
    })();
    if shown.is_none() && let Some((entity, _, _)) = tackle.current.take() {
        commands.entity(entity).despawn();
    }
    for (rod, mut visibility) in &mut drawings {
        let modeled = shown.is_some_and(|place| rod.is_some() || place.alert);
        visibility.set_if_neq(if modeled { Visibility::Hidden } else { Visibility::Inherited });
    }
}
