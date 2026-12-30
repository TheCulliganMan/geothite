use super::*;

#[test]
fn modeled_actors_never_gain_a_card_while_warming() {
    let mut app = App::new();
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<ActorIdCache>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<VoxelMaterial>>()
        .add_systems(Update, test_cards);
    // Deliberately missing textures and footing: model preparation may still
    // be running. No modeled person or item can acquire a temporary billboard.
    for source in [
        "mn_player_m",
        "mn_player_f_bike",
        "mn_player_f_canoe",
        "poke_ball",
        "chris",
        "kris",
        "falkner",
        "youngster",
        "rocket",
        "swimmer_guy",
    ] {
        app.world_mut().resource_mut::<VisualWorldFrame>().actors = vec![VisualActor {
            id: VisualActorId::Player,
            source_id: source.into(),
            texture: Handle::default(),
            center: Vec2::ZERO,
            size: Vec2::splat(16.),
            flip_x: false,
            above_priority: false,
            facing: None,
            model_palette: None,
        }];
        app.update();
        assert!(
            app.world().resource::<ActorIdCache>().entities.is_empty(),
            "{source}"
        );
    }
}

#[allow(clippy::type_complexity)]
fn test_cards(
    frame: Res<VisualWorldFrame>,
    mut commands: Commands,
    mut cache: ResMut<ActorIdCache>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<VoxelMaterial>>,
    mut entities: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut MeshMaterial3d<VoxelMaterial>,
        ),
        (
            With<VoxelActorCard>,
            Without<VoxelActorSilhouette>,
            Without<VoxelWorldCamera>,
            Without<VoxelTerrain>,
        ),
    >,
) {
    assert!(
        sync_actor_cards(
            &frame,
            &[],
            camera_pose(Vec2::splat(160.)),
            false,
            None,
            &Handle::default(),
            &mut commands,
            &mut cache,
            &images,
            &mut materials,
            &mut entities
        )
        .is_ok()
    );
}
