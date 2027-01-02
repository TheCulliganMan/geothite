//! Battle humans reuse the field's weighted rigs, paintings and preload queue.
#[path = "battle_trainers/release.rs"]
pub(crate) mod release;

use crate::battle_layout::{BattleBody, BattleSceneLayout, WORLD_UNITS_PER_METER};
use crate::human_idle::battle_portrait::BattlePortrait;
use crate::new_bark_actors::character_meshes::CharacterKind;
use crate::new_bark_actors::trainer_motion::TrainerPose;
use crate::new_bark_actors::{ModeledActor, ModeledActors, character_meshes, regional_people};
use crate::open_people_skin::Person;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use crystal_render_api::{
    PlayerStyle, VisualBattleCueKind, VisualBattleFrame, VisualBattleSide, VisualPlayerAppearance,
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

/// Reserve the full release gesture, including the follow-through.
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
    let thrower = source == "chris" || source == "kris" || source.starts_with("mn_");
    let radius = if thrower {
        release::arm_reach(look.width.max(1.) * look.height)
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

/// The 2D portrait exits before the throw. Keep the 3D formation through
/// the dialogue and the reveal so the shot does not refit mid-flight.
pub(super) fn present(frame: &VisualBattleFrame, index: usize) -> bool {
    let Some(trainer) = &frame.trainers[index] else {
        return false;
    };
    if trainer.visible || trainer.release_progress.is_some() {
        return true;
    }
    frame.map_id.starts_with("Mn")
        && frame.doubles.is_none()
        && (frame.trainers[0].as_ref().is_some_and(|player| player.visible)
            || frame.cues.iter().any(|cue| cue.kind == VisualBattleCueKind::SendOut))
}

fn rear_axis(layout: &BattleSceneLayout, index: usize) -> Vec3 {
    let lane = layout.origins[index] - layout.origins[1 - index];
    (lane * Vec3::new(1., 0., 1.)).normalize_or_zero()
}

/// Reserve space behind the actual partner, independent of its picture bank
/// and current animation tick. For doubles the farther rear edge wins.
pub(super) fn allow_partner_space(
    layout: &mut BattleSceneLayout,
    index: usize,
    mut partner: BattleBody,
    pose: Transform,
) {
    if !partner.modeled || partner.human {
        return;
    }
    let axis = rear_axis(layout, index);
    let origin = layout.origins[index];
    let rear = |body: BattleBody| {
        body.corners(pose)
            .into_iter()
            .map(|p| (p - origin).dot(axis))
            .fold(0., f32::max)
    };
    // Give a tall or broad silhouette an additional half stride per metre
    // above one metre. Keep short partners at their usual mark.
    let extent = (partner.max - partner.min) * pose.scale.abs();
    let size = extent.max_element() / WORLD_UNITS_PER_METER;
    let extra = ((size - 1.) * 0.5).clamp(0., 0.9);
    partner.visual_bounds = None;
    let resting = rear(partner) + (0.9 + extra) * WORLD_UNITS_PER_METER;
    partner.visual_bounds = partner.native_motion_bounds;
    let moving = rear(partner) + 0.5 * WORLD_UNITS_PER_METER;
    layout.trainer_setback[index] = layout.trainer_setback[index]
        .max(resting)
        .max(moving)
        .max((1.55 + extra) * WORLD_UNITS_PER_METER);
}

/// Stagger the coaches when looking down the attack lane. Increase the
/// stagger for big partners so the extra separation reads from behind too.
pub(super) fn station(layout: &BattleSceneLayout, index: usize) -> Vec3 {
    let axis = rear_axis(layout, index);
    let across = axis.cross(Vec3::Y);
    let setback = layout.trainer_setback[index];
    let stagger = 0.78 * WORLD_UNITS_PER_METER
        + 0.5 * (setback - 1.55 * WORLD_UNITS_PER_METER).max(0.);
    let sign = if index == 0 { -1. } else { 1. };
    let offset = sign * across.dot(layout.trainer_right) * stagger;
    layout.origins[index] + axis * setback + across * offset
}

/// Establish the fallback view and fixed marks from the complete formation.
pub(super) fn compose(
    layout: &mut BattleSceneLayout,
    frame: &VisualBattleFrame,
    bodies: [Option<BattleBody>; 2],
) {
    let mut points = Vec::with_capacity(32);
    layout.trainer_right = *layout.camera.right();
    for index in 0..2 {
        if let (Some(partner), Some(pose)) = (bodies[index], layout.body_poses[index]) {
            points.extend(partner.corners(pose));
            allow_partner_space(layout, index, partner, pose);
        }
        if let Some(trainer) = &frame.trainers[index]
            && let Some(human) = body(&trainer.source_id)
        {
            let pose = Transform::from_translation(station(layout,index)).with_scale(human.scale);
            points.extend(reserve(human, &trainer.source_id).corners(pose));
        }
    }
    layout.fit_trainer_formation(&points);
}

/// Only search on an establishment change. A retained shot must keep both
/// coaches on the ground and in sight, including during the release.
pub(super) fn retained_shot(
    base: &BattleSceneLayout,
    frame: &VisualBattleFrame,
    bodies: [Option<BattleBody>; 2],
    scenery: &mut crate::encounter_terrain::EncounterTerrain,
    viewport: Vec2,
) -> Option<BattleSceneLayout> {
    let humans = frame.trainers.each_ref().map(|t| {
        t.as_ref().and_then(|trainer| body(&trainer.source_id))
    });
    let mut try_shot = |mut candidate: BattleSceneLayout| {
        compose(&mut candidate, frame, bodies);
        for (index, human) in humans.iter().enumerate() {
            if let Some(human) = human
                && !scenery.trainer_clear(candidate.camera, *human, station(&candidate, index))
            {
                return None;
            }
        }
        scenery.constrain_camera(&mut candidate, bodies, viewport).then_some(candidate)
    };
    if let Some(shot) = try_shot(base.clone()) {
        return Some(shot);
    }
    // Retain the action axis and the original actor anchors. Look down
    // the lane from a slightly higher angle before leaving the field.
    for yaw in [65_f32, 115., 45., 135.] {
        if let Some(candidate) = base.battle_shot(bodies, yaw.to_radians(), 17_f32.to_radians())
            && let Some(shot) = try_shot(candidate)
        {
            return Some(shot);
        }
    }
    None
}

struct Instance {
    root: Entity,
    kind: CharacterKind,
    uniform: Option<[u8; 3]>,
    player_style: Option<PlayerStyle>,
    person: Person,
    visible_seconds: f32,
    release_ball: Option<Entity>,
    flight: release::Flight,
}
#[derive(Resource, Default)]
pub(super) struct BattleTrainers {
    instances: [Option<Instance>; 2],
    pub ready: bool,
    ball: Option<release::Ball>,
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
    let _trace = crate::loading_trace::span("battle.trainers_prepare", || serde_json::json!({}));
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
    let _trace = crate::loading_trace::span("battle.trainers_sync", || serde_json::json!({}));
    let reduced = reduced.is_some_and(|r| r.0);
    let ball = (!reduced && frame.active && frame.trainers.iter().flatten()
        .any(|trainer| trainer.release_progress.is_some()))
        .then(|| state.ball.get_or_insert_with(|| release::Ball::new(&mut meshes, &mut materials)).clone());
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
        }
        let Some(kind) = kind else {
            continue;
        };
        // Preparation renders to the hidden battle image, warming the real
        // skin/material pipelines before the field wipe exposes this camera.
        let visible = (status.active || status.prepared) && present(&frame, index);
        let look = crate::npc_appearance::look(kind);
        let staged = frame.map_id.starts_with("Mn");
        let origin = if staged { station(&layout, index) } else { layout.origins[index] };
        let direction = layout.origins[if staged { index } else { 1-index }] - origin;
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
        // Continue the trainer's stance clock through a cutaway. A close-up
        // must not show a cropped shoe, or restart a gesture on the next cut.
        let visibility = if visible && layout.portrait_subject.is_none() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let release = trainer.and_then(|t| t.release_progress).filter(|_| !reduced && status.active);
        let stance = release
            .map(|progress| TrainerPose::battle(side).with_throw(progress))
            .or_else(|| command(kind, side, reduced));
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
                instance.person.trainer_pose = stance;
                let seconds = if reduced {
                    0.
                } else {
                    instance.visible_seconds
                };
                instance.person.still_face = reduced;
                instance.person.update(0., 0., seconds, &mut transforms);
                if let Some((p, paint)) = release.zip(ball.as_ref())
                    && let Some(transform) = instance.flight.sample(
                        &instance.person,
                        p,
                        Some(direction.x.hypot(direction.z) / WORLD_UNITS_PER_METER),
                        staged,
                    )
                {
                    let entity = *instance.release_ball.get_or_insert_with(|| {
                        paint.spawn(&mut commands, instance.root, super::BATTLE_LAYER)
                    });
                    commands.entity(entity).insert((transform, Visibility::Inherited));
                    continue;
                }
            }
            instance.flight = release::Flight::default();
            if let Some(ball) = instance.release_ball {
                commands.entity(ball).insert(Visibility::Hidden);
            }
        } else if let Some(people) = people.as_deref_mut() {
            let root = commands.spawn((pose, visibility, ModeledActor)).id();
            let mut person = people.people_gpu.spawn_on_layer(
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
            person.trainer_pose = stance;
            person.still_face = reduced;
            state.instances[index] = Some(Instance {
                root,
                kind,
                uniform,
                player_style,
                person,
                visible_seconds: 0.,
                release_ball: None,
                flight: release::Flight::default(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kettlurk_has_room_behind_its_back_on_either_team() {
        let rig = crate::regional_species::tests::fixture("kettlurk");
        let (min, max) = rig.neutral_bounds;
        let scale = crate::battle_layout::model_scale("KETTLURK", Some(2.1336), min, max)
            .expect("Kettlurk has authored dimensions");
        let partner = BattleBody::modeled("KETTLURK", min, max, scale);
        let mut layout = BattleSceneLayout::default();
        for side in 0..2 {
            let axis = rear_axis(&layout, side);
            let heading = (-axis.x).atan2(-axis.z);
            let pose = Transform::from_translation(layout.origins[side])
                .with_rotation(Quat::from_rotation_y(partner.yaw_towards(heading)))
                .with_scale(partner.scale);
            let initial = station(&layout, side);
            allow_partner_space(&mut layout, side, partner, pose);
            let mark = station(&layout, side);
            assert!((mark - initial).dot(axis) > 0.5 * WORLD_UNITS_PER_METER);
            for corner in partner.corners(pose) {
                assert!((mark - corner).dot(axis) > 1.4 * WORLD_UNITS_PER_METER);
            }
            // A second, smaller teammate cannot pull the coach forward.
            allow_partner_space(&mut layout, side, partner, pose.with_scale(partner.scale * 0.2));
            assert_eq!(station(&layout, side), mark);
        }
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
