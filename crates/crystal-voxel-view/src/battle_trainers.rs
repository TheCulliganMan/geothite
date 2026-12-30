//! Battle humans reuse the field's weighted rigs, paintings and preload queue.
use crate::battle_layout::{BattleBody, BattleSceneLayout, WORLD_UNITS_PER_METER};
use crate::human_idle::battle_portrait::BattlePortrait;
use crate::new_bark_actors::character_meshes::CharacterKind;
use crate::new_bark_actors::trainer_motion::TrainerPose;
use crate::new_bark_actors::{ModeledActor, ModeledActors, character_meshes, regional_people};
use crate::open_people_skin::Person;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use crystal_render_api::{
    PlayerStyle, VisualBattleFrame, VisualBattleSide, VisualPlayerAppearance,
};

/// Explicit battle-art aliases for classes whose field costume has another name.
pub(crate) fn kind(source: &str) -> Option<CharacterKind> {
    use CharacterKind::*;
    if let Some(model) = crate::northstar_people::Model::find(source) {
        return Some(Northstar(model));
    }
    character_meshes::SOURCE_KINDS
        .iter()
        .find_map(|&(id, kind)| (id == source).then_some(kind))
        .or_else(|| regional_people::costume(source).map(|look| look.kind))
        .or_else(|| {
            Some(match source {
                "outdoorsman" | "hiker" => Outdoorsman,
                "rival1" | "rival2" => Rival,
                "lt_surge" => Surge,
                "champion" => Lance,
                "skier" => CooltrainerF,
                "pokefanm" | "pokemaniac" => PokefanM,
                "pokefanf" => PokefanF,
                "fisherman" => Fisher,
                "bird_keeper" | "boarder" | "juggler" | "psychic_t" => CooltrainerM,
                "firebreather" => PokefanM,
                "medium" => Granny,
                "schoolboy" => Youngster,
                "picnicker" => Lass,
                "camper" => BugCatcher,
                "guitarist" => Rocker,
                "burglar" => Biker,
                "grunts_m" | "grunt_m" | "executive_m" => Rocket,
                "grunts_f" | "grunt_f" | "executive_f" => RocketGirl,
                "swimmer_m" => SwimmerGuy,
                "swimmer_f" => SwimmerGirl,
                "pokefan_m" => PokefanM,
                "pokefan_f" => PokefanF,
                "twins" => Twin,
                "blackbelt_t" => BlackBelt,
                "pokemon_prof" => Oak,
                "mysticalman" => CooltrainerM,
                _ => return None,
            })
        })
}

/// A real human supplies the layout contact before a Pokémon is selected.
pub(super) fn body(source: &str) -> Option<BattleBody> {
    let look = crate::npc_appearance::look(kind(source)?);
    Some(BattleBody::modeled(
        "TRAINER",
        Vec3::new(-0.45, 0., -0.45),
        Vec3::new(0.45, look.height, 0.45),
        WORLD_UNITS_PER_METER,
    ))
}

/// Reserve trainer height throughout the encounter so narration cannot refit
/// the camera when a trainer replaces a Pokémon at the same checked contact.
pub(super) fn reserve(mut body: BattleBody, source: &str) -> BattleBody {
    let Some(kind) = kind(source) else {
        return body;
    };
    let look = crate::npc_appearance::look(kind);
    // A picture-bank stand-in accompanied by an authenticated human can
    // use human-vs-small regional perspective, never a guessed creature scale.
    // Existing real species remain exactly their own species.
    if !body.modeled { body.human = true; }
    // Reserve the outstretched arm in the camera envelope, keeping the
    // trainer's support and the shared opponent contact point unchanged.
    let thrower = source == "chris" || source == "kris" || source.starts_with("mn_player");
    let radius = if thrower {
        (0.55 * look.width.max(1.) * look.height).max(0.45)
    } else if BattlePortrait::for_kind(kind).is_some() {
        (0.46 * look.width.max(1.) * look.height).max(0.45)
    } else {
        0.45
    } * WORLD_UNITS_PER_METER;
    let min = Vec3::new(
        -radius / body.scale.x,
        body.support_y,
        -radius / body.scale.z,
    );
    let max = Vec3::new(
        radius / body.scale.x,
        body.support_y + look.height * (if thrower { 1.13 } else { 1. }) * WORLD_UNITS_PER_METER / body.scale.y,
        radius / body.scale.z,
    );
    let (old_min, old_max) = body.visual_bounds.unwrap_or((body.min, body.max));
    body.visual_bounds = Some((old_min.min(min), old_max.max(max)));
    // The trainer must be visible to the same static-sight proof as the Pokémon.
    let (old_min, old_max) = body.source_bank_bounds.unwrap_or((body.min, body.max));
    body.source_bank_bounds = Some((old_min.min(min), old_max.max(max)));
    body
}

struct Instance {
    root: Entity,
    kind: CharacterKind,
    uniform: Option<[u8; 3]>,
    player_style: Option<PlayerStyle>,
    person: Person,
    visible_seconds: f32,
    release_ball: Option<Entity>,
    ball_launch: Option<Vec3>,
}
#[derive(Resource, Default)]
pub(super) struct BattleTrainers {
    instances: [Option<Instance>; 2],
    pub ready: bool,
    release_mesh: Option<Handle<Mesh>>,
    release_material: Option<Handle<StandardMaterial>>,
}

/// Reduced motion freezes a signature stance at the start of the command.
/// The player and other opponents retain their ordinary stationary pose.
fn command(kind: CharacterKind, side: VisualBattleSide, reduced: bool) -> Option<TrainerPose> {
    (!reduced || side == VisualBattleSide::Enemy && BattlePortrait::for_kind(kind).is_some())
        .then(|| TrainerPose::battle(side))
}

pub(super) fn prepare(
    frame: Res<VisualBattleFrame>,
    mut people: Option<ResMut<ModeledActors>>,
    mut state: ResMut<BattleTrainers>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let kinds = frame
        .trainers
        .iter()
        .flatten()
        .filter_map(|trainer| kind(&trainer.source_id))
        .collect::<Vec<_>>();
    state.ready = kinds.is_empty();
    if !frame.active || kinds.is_empty() {
        return;
    }
    let Some(people) = people.as_deref_mut() else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    if people.synchronous_battle_people() {
        for &kind in &kinds {
            let base = crate::npc_appearance::look(kind).base;
            if !people.people_gpu.0.contains_key(&(base, kind)) {
                let rig = crate::open_people::get(base).expect("required battle character rig");
                let appearance = crate::open_people_skin::prepare_appearance(rig, kind);
                people
                    .people_gpu
                    .2
                    .lock()
                    .expect("prepared actor lock")
                    .insert((base, kind), appearance);
            }
        }
    }
    // CPU work shares the field worker queue; publish at most one appearance
    // per update while the encounter remains hidden by its entry transition.
    state.ready = people.people_gpu.upload_next_prepared(
        &kinds,
        &mut meshes,
        &mut materials,
        &mut images,
        &mut binds,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    frame: Res<VisualBattleFrame>,
    status: Res<super::BattleViewStatus>,
    layout: Res<BattleSceneLayout>,
    mut paint: crate::open_people_skin::StudioPaint,
    mut state: ResMut<BattleTrainers>,
    mut people: Option<ResMut<ModeledActors>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    time: Res<Time>,
    reduced: Option<Res<crate::ReducedMotion>>,
    appearance: Option<Res<VisualPlayerAppearance>>,
    mut transforms: Query<&mut Transform, With<ModeledActor>>,
) {
    let reduced = reduced.is_some_and(|r| r.0);
    if !reduced && frame.active && frame.trainers[0].as_ref().is_some_and(|t| t.release_progress.is_some()) {
        if state.release_mesh.is_none() {
            state.release_mesh = Some(meshes.add(super::capture_ball_mesh().into_mesh()));
            state.release_material = Some(materials.add(StandardMaterial {
                base_color: Color::WHITE, perceptual_roughness: 0.36, metallic: 0.12, ..default()
            }));
        }
    }
    let release_mesh = state.release_mesh.clone();
    let release_material = state.release_material.clone();
    for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
        let index = side.index();
        let trainer = frame.trainers[index].as_ref().filter(|_| frame.active);
        let kind = trainer.and_then(|trainer| kind(&trainer.source_id));
        let uniform = trainer
            .and_then(|trainer| regional_people::costume(&trainer.source_id))
            .map(|look| look.color);
        let player_style = appearance
            .as_ref()
            .filter(|_| side == VisualBattleSide::Player)
            .and_then(|design| design.0);
        if state.instances[index].as_ref().is_some_and(|instance| {
            Some(instance.kind) != kind
                || instance.uniform != uniform
                || instance.player_style != player_style
        }) {
            let old = state.instances[index]
                .take()
                .expect("existing battle trainer");
            commands.entity(old.root).despawn();
            if let Some(ball) = old.release_ball { commands.entity(ball).despawn(); }
        }
        let Some(kind) = kind else {
            continue;
        };
        // Preparation renders to the hidden battle image, warming the real
        // skin/material pipelines before the field wipe exposes this camera.
        let visible =
            (status.active || status.prepared) && trainer.is_some_and(|trainer| trainer.visible);
        let look = crate::npc_appearance::look(kind);
        let origin = layout.origins[index];
        let direction = layout.origins[1 - index] - origin;
        let rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
        let rig = if let Some(instance) = &state.instances[index] {
            instance.person.rig.clone()
        } else {
            if !state.ready {
                continue;
            }
            crate::open_people::get(look.base)
                .expect("preloaded battle character rig")
                .clone()
        };
        let scale = WORLD_UNITS_PER_METER * look.height / rig.height;
        let pose = Transform::from_translation(origin)
            .with_rotation(rotation)
            .with_scale(Vec3::new(scale * look.width, scale, scale));
        let visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(instance) = &mut state.instances[index] {
            commands.entity(instance.root).insert((pose, visibility));
            // A hidden preload consumes none of the command. Track real
            // visibility even under reduced motion so enabling animation
            // later cannot replay a command from earlier in the battle.
            if visible && status.active {
                instance.visible_seconds += time.delta_secs().min(0.25);
            } else {
                instance.visible_seconds = 0.;
            }
            if visible {
                let release = trainer.and_then(|t| t.release_progress).filter(|_| !reduced && status.active);
                instance.person.trainer_pose = release.map(TrainerPose::throwing).or_else(|| command(kind, side, reduced));
                let seconds = if reduced {
                    0.
                } else {
                    instance.visible_seconds
                };
                instance.person.still_face = reduced;
                instance.person.update(0., 0., seconds, &mut transforms);
                if let (Some(p), Some(mesh), Some(material), Some(palm)) =
                    (release, release_mesh.as_ref(), release_material.as_ref(), instance.person.palm_center(1)) {
                    let hand = pose.transform_point(palm);
                    let position = if p < crate::new_bark_actors::trainer_motion::THROW_RELEASE {
                        instance.ball_launch = None;
                        hand
                    } else {
                        let start = *instance.ball_launch.get_or_insert(hand);
                        release_flight(start, origin, direction.normalize_or_zero(), p)
                    };
                    let radius = 0.045 * WORLD_UNITS_PER_METER;
                    let ball_pose = Transform::from_translation(position)
                        .with_rotation(Quat::from_rotation_x(p * std::f32::consts::TAU * 1.4))
                        .with_scale(Vec3::splat(radius / 0.19));
                    let entity = *instance.release_ball.get_or_insert_with(|| commands.spawn((
                        Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()),
                        bevy::camera::visibility::RenderLayers::layer(super::BATTLE_LAYER), Visibility::Hidden,
                    )).id());
                    commands.entity(entity).insert((ball_pose, if p < 0.97 { Visibility::Inherited } else { Visibility::Hidden }));
                } else {
                    instance.ball_launch = None;
                    if let Some(ball) = instance.release_ball { commands.entity(ball).insert(Visibility::Hidden); }
                }
            } else {
                instance.ball_launch = None;
                if let Some(ball) = instance.release_ball { commands.entity(ball).insert(Visibility::Hidden); }
            }
        } else if let Some(people) = people.as_deref_mut() {
            let root = commands.spawn((pose, visibility, ModeledActor)).id();
            let person = people.people_gpu.spawn_on_layer(
                look.base,
                kind,
                rig,
                root,
                false,
                false,
                uniform,
                player_style,
                super::BATTLE_LAYER,
                paint.presentation(),
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut binds,
            );
            state.instances[index] = Some(Instance {
                root,
                kind,
                uniform,
                player_style,
                person,
                visible_seconds: 0.,
                release_ball: None,
                ball_launch: None,
            });
        }
    }
}

// A short post-release arc meets the existing controller-owned send-out
// contact. The native poof begins immediately after the last trainer frame.
fn release_flight(start: Vec3, origin: Vec3, forward: Vec3, progress: f32) -> Vec3 {
    let release = crate::new_bark_actors::trainer_motion::THROW_RELEASE;
    let t = ((progress - release) / (1. - release)).clamp(0., 1.);
    let target = origin + Vec3::Y * 0.32 * WORLD_UNITS_PER_METER;
    let arch = 4. * t * (1. - t);
    start.lerp(target, t) + (forward * 0.22 + Vec3::Y * 0.26) * WORLD_UNITS_PER_METER * arch
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_arc_is_anchored_to_native_hand_and_sendout_contact() {
        let start = Vec3::new(0.3, 1.2, 0.25);
        let origin = Vec3::ZERO;
        let release = crate::new_bark_actors::trainer_motion::THROW_RELEASE;
        assert_eq!(release_flight(start, origin, Vec3::Z, release), start);
        let target = Vec3::Y * 0.32 * WORLD_UNITS_PER_METER;
        assert!(release_flight(start, origin, Vec3::Z, 1.).distance(target) < 1e-6);
        let middle = release_flight(start, origin, Vec3::Z, (release+1.)*0.5);
        assert!(middle.y > (start.y+target.y)*0.5 && middle.z > start.z*0.5);
    }


    #[test]
    fn a_motionless_challenge_preserves_only_the_regional_opponent_stance() {
        let leader = kind("mn_leader_varel").expect("Varel has a Northstar model");
        let player = kind("mn_player_f").expect("regional player");
        let enemy = VisualBattleSide::Enemy;
        assert!(command(leader, enemy, true).is_some_and(TrainerPose::is_opponent));
        assert!(command(leader, VisualBattleSide::Player, true).is_none());
        assert!(command(player, VisualBattleSide::Player, true).is_none());
        assert!(command(CharacterKind::Outdoorsman, enemy, true).is_none());
        assert!(command(CharacterKind::Outdoorsman, enemy, false).is_some());
        assert!(command(player, VisualBattleSide::Player, false).is_some());
    }

    #[test]
    fn battle_classes_resolve_field_costumes_without_sprite_cards() {
        for source in [
            "chris",
            "kris",
            "outdoorsman",
            "falkner",
            "hiker",
            "bird_keeper",
            "rival1",
            "rival2",
            "grunt_m",
            "grunt_f",
            "swimmer_m",
            "swimmer_f",
            "blackbelt_t",
            "medium",
            "schoolboy",
            "twins",
            "pokemon_prof",
        ] {
            assert!(
                kind(source).is_some(),
                "missing battle costume for {source}"
            );
        }
        assert_eq!(kind("hiker"), Some(CharacterKind::Outdoorsman));
        assert_eq!(kind("kris"), Some(CharacterKind::TrainerFemale));
        assert_eq!(kind("UNKNOWN"), None);
    }

    #[test]
    fn trainers_expand_only_the_visibility_envelope() {
        let body = BattleBody::modeled("CYNDAQUIL", Vec3::ZERO, Vec3::ONE, 0.5);
        let next = reserve(body, "falkner");
        assert_eq!(
            (body.min, body.max, body.scale, body.support_y),
            (next.min, next.max, next.scale, next.support_y)
        );
        assert!(
            next.visual_bounds.expect("trainer envelope").1.y * body.scale.y
                >= 1.38 * WORLD_UNITS_PER_METER
        );
        assert_eq!(reserve(next, "falkner"), next);
    }
    #[test]
    fn battle_humans_preload_hidden_and_keep_weighted_meshes_on_the_battle_layer() {
        use bevy::camera::visibility::RenderLayers;
        use crystal_render_api::VisualBattleTrainer;
        let mut app = super::super::tests::headless_battle_app();
        app.init_resource::<ModeledActors>();
        let look = crate::npc_appearance::look(CharacterKind::TrainerFemale);
        let rig = crate::open_people::get(look.base).expect("production rig");
        let appearance =
            crate::open_people_skin::prepare_appearance(rig, CharacterKind::TrainerFemale);
        app.world_mut()
            .resource_mut::<ModeledActors>()
            .people_gpu
            .2
            .lock()
            .expect("prepared actor lock")
            .insert((look.base, CharacterKind::TrainerFemale), appearance);
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.preparing = true;
            frame.battlers[0] = None;
            frame.trainers[0] = Some(VisualBattleTrainer {
                source_id: "kris".into(),
                release_progress: None,
                visible: true,
            });
        }
        app.update();
        let root = app.world().resource::<BattleTrainers>().instances[0]
            .as_ref()
            .expect("preloaded trainer")
            .root;
        assert_eq!(
            *app.world().get::<Visibility>(root).expect("visibility"),
            Visibility::Inherited
        );
        let mut composites = app
            .world_mut()
            .query_filtered::<&Visibility, With<super::super::BattleCompositeSprite>>();
        assert!(
            composites
                .iter(app.world())
                .all(|visibility| *visibility == Visibility::Hidden),
            "preloaded trainer pipelines must not expose the battle over the retained field"
        );
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .preparing = false;
        app.update();
        assert!(
            app.world()
                .resource::<super::super::BattleViewStatus>()
                .active
        );
        assert_eq!(
            *app.world().get::<Visibility>(root).expect("visibility"),
            Visibility::Inherited
        );
        let mut meshes = app
            .world_mut()
            .query_filtered::<&RenderLayers, (With<Mesh3d>, With<ModeledActor>)>();
        let layers = meshes.iter(app.world()).collect::<Vec<_>>();
        assert!(
            layers.len() >= 2,
            "weighted body and costume/accessories must be present"
        );
        assert!(
            layers
                .into_iter()
                .all(|layers| *layers == RenderLayers::layer(super::super::BATTLE_LAYER))
        );
        app.world_mut().resource_mut::<VisualBattleFrame>().trainers[0]
            .as_mut()
            .expect("trainer")
            .visible = false;
        app.update();
        assert_eq!(
            app.world().resource::<BattleTrainers>().instances[0]
                .as_ref()
                .expect("retained trainer")
                .root,
            root
        );
        assert_eq!(
            *app.world().get::<Visibility>(root).expect("visibility"),
            Visibility::Hidden
        );
    }
    #[test]
    fn replacement_selection_retains_the_uploaded_pokemon_and_3d_scene() {
        use crystal_render_api::VisualBattleTrainer;
        let mut app = super::super::tests::headless_battle_app();
        app.init_resource::<ModeledActors>();
        let look = crate::npc_appearance::look(CharacterKind::Trainer);
        let rig = crate::open_people::get(look.base).expect("production rig");
        let appearance = crate::open_people_skin::prepare_appearance(rig, CharacterKind::Trainer);
        app.world_mut()
            .resource_mut::<ModeledActors>()
            .people_gpu
            .2
            .lock()
            .expect("prepared actor lock")
            .insert((look.base, CharacterKind::Trainer), appearance);
        app.world_mut().resource_mut::<VisualBattleFrame>().trainers[0] =
            Some(VisualBattleTrainer {
                source_id: "chris".into(),
                release_progress: None,
                visible: false,
            });
        app.update();
        let entity = app.world().resource::<super::super::BattleScene>().actors[0]
            .as_ref()
            .expect("uploaded Pokemon")
            .entity;
        let pokemon = app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0].take();
        for _ in 0..3 {
            app.update();
            assert!(
                app.world()
                    .resource::<super::super::BattleViewStatus>()
                    .active
            );
            assert_eq!(
                *app.world().get::<Visibility>(entity).expect("retained rig"),
                Visibility::Hidden
            );
            assert_eq!(
                app.world().resource::<super::super::BattleScene>().actors[0]
                    .as_ref()
                    .expect("retained Pokemon")
                    .entity,
                entity
            );
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0] = pokemon;
        app.update();
        assert!(
            app.world()
                .resource::<super::super::BattleViewStatus>()
                .active
        );
        assert_eq!(
            app.world().resource::<super::super::BattleScene>().actors[0]
                .as_ref()
                .expect("same Pokemon")
                .entity,
            entity
        );
        assert_eq!(
            *app.world().get::<Visibility>(entity).expect("visible rig"),
            Visibility::Visible
        );
    }
}
