//! Warm the battle compositor, source objects and linear HUD together.
//! The live overlay can be inactive while the first field is loading.
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::TextureFormat;
use bevy::sprite_render::{Material2d, MeshMaterial2d};

use super::BattleWarmup;

const LAYER: usize = 22;

#[derive(Component)]
struct LoadingOverlay;

pub(super) fn register(app: &mut App) {
    app.add_systems(
        PostUpdate,
        sync.before(bevy::camera::CameraUpdateSystems)
            .before(bevy::transform::TransformSystems::Propagate),
    );
}

/// Include the first existing HUD mesh with material `M` in the private
/// native battle warmup. The live entity, target and visibility never change.
pub fn warm_battle_overlay<M: Material2d>(app: &mut App) {
    if app.get_sub_app(RenderApp).is_some() {
        app.add_systems(
            PostUpdate,
            mirror::<M>.after(sync).before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

fn sync(
    mut commands: Commands,
    warmup: Res<BattleWarmup>,
    mut images: ResMut<Assets<Image>>,
    mut temporary: Local<Option<Entity>>,
) {
    if warmup.request().is_none() {
        if let Some(entity) = temporary.take() {
            commands.entity(entity).despawn();
        }
        return;
    }
    if temporary.is_some() {
        return;
    }
    let image = images.add(Image::new_target_texture(1, 1, TextureFormat::Rgba8UnormSrgb, None));
    let camera = commands.spawn((
        LoadingOverlay,
        Camera2d,
        Camera { order: -10, ..default() },
        Msaa::Off,
        RenderTarget::Image(image.into()),
        RenderLayers::layer(LAYER),
    )).id();
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::ONE),
        RenderLayers::layer(LAYER),
        ChildOf(camera),
    ));
    *temporary = Some(camera);
}

fn mirror<M: Material2d>(
    mut commands: Commands,
    cameras: Query<Entity, Added<LoadingOverlay>>,
    sources: Query<(&Mesh2d, &MeshMaterial2d<M>), Without<ChildOf>>,
) {
    let Ok(camera) = cameras.single() else { return };
    let Some((mesh, material)) = sources.iter().next() else { return };
    commands.spawn((
        Mesh2d(mesh.0.clone()),
        MeshMaterial2d(material.0.clone()),
        RenderLayers::layer(LAYER),
        ChildOf(camera),
    ));
}
