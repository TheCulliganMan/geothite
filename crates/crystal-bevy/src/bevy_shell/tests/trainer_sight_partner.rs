//! A single corner by Tess, then an independent two-step approach by Amy.

use std::path::PathBuf;

use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::{
    App, Assets, Image, IntoScheduleConfigs, Or, Sprite, Transform, Update, Visibility, With, World,
};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_core::world::map::{Direction, TilePosition};

use super::super::{
    BevyRuntimeShell, PLAYFIELD_HEIGHT, PLAYFIELD_LEFT, PLAYFIELD_TOP, PLAYFIELD_WIDTH,
    PlayerMarker, VisibleObjectSprite, VisibleShellController, mark_runtime_snapshot_dirty,
    party_follower, render_playfield, sync_visible_object_sprites, sync_visible_player_sprite,
};
use super::badge_trails::load;
use super::interior_life::fixture;
use super::rochester_earned::try_battle;
use super::shore_watch_bank_walk::keyboard_event;
use super::{menu_render_test_app, render_pc_audit_canvas};

fn step(app: &mut App, direction: Direction, target: TilePosition) {
    keyboard_event(app, direction, ButtonState::Pressed);
    for _ in 0..60 {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        if shell.shell.session().overworld().player.tile == target {
            keyboard_event(app, direction, ButtonState::Released);
            app.update();
            return;
        }
    }
    panic!("did not reach {target:?}");
}

fn partner(app: &mut App, id: &str, phase: &str) -> bool {
    let world = app.world_mut();
    let count = world
        .query_filtered::<(&Sprite, &Visibility), With<party_follower::Companion>>()
        .iter(world)
        .filter(|(_, visibility)| **visibility != Visibility::Hidden)
        .count();
    assert!(count <= 1);
    eprintln!("{id} {phase}: {count} walking partners");
    if let Some(path) = std::env::var_os("MN_PARTNER_FRAMES") {
        let path = PathBuf::from(path);
        std::fs::create_dir_all(&path).expect("capture directory");
        let mut actors = World::new();
        let mut query = world.query_filtered::<(&Sprite, &Transform, &Visibility), Or<(
            With<party_follower::Companion>,
            With<PlayerMarker>,
            With<VisibleObjectSprite>,
        )>>();
        for (sprite, transform, visibility) in query.iter(world) {
            let Some(size) = sprite.custom_size else {
                continue;
            };
            let x = transform.translation.x - PLAYFIELD_LEFT;
            let y = PLAYFIELD_TOP - transform.translation.y;
            if *visibility != Visibility::Hidden
                && x >= size.x / 2.
                && y >= size.y / 2.
                && x + size.x / 2. <= PLAYFIELD_WIDTH
                && y + size.y / 2. <= PLAYFIELD_HEIGHT
            {
                actors.spawn((sprite.clone(), *transform));
            }
        }
        render_pc_audit_canvas(&mut actors, world.resource::<Assets<Image>>(), phase)
            .save(path.join(format!("{id}-{phase}.png")))
            .expect("actor layer");
    }
    count == 1
}

#[test]
#[ignore = "requires the Headwaters archive in MN_BADGE_TRAILS_PACK"]
fn trainer_sight_keeps_walking_partner() {
    let (root, runtime) = load();
    let mut missing = Vec::new();
    for (id, start, first, corner, second, contact) in [
        (
            "MN_R02_T01",
            (51, 20),
            Direction::Left,
            (50, 20),
            Direction::Down,
            (50, 21),
        ),
        (
            "MN_R02_T03",
            (41, 27),
            Direction::Right,
            (42, 27),
            Direction::Right,
            (43, 27),
        ),
    ] {
        let mut c = fixture(&root, &runtime, "MnR02C00R00", start);
        let state = c.shell.shell.session_mut().state_mut();
        let lead = runtime
            .data()
            .create_pokemon("KINDLIT", 22, Dv::default())
            .expect("lead");
        assert!(state.storage.party.add_pokemon(lead));
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
        let mut app = menu_render_test_app(c.shell);
        app.add_plugins(InputPlugin).add_systems(
            Update,
            party_follower::draw
                .after(render_playfield)
                .after(sync_visible_player_sprite)
                .after(sync_visible_object_sprites),
        );
        app.update();
        app.update();
        step(&mut app, first, TilePosition::new(corner.0, corner.1));
        for _ in 0..14 {
            app.update();
        }
        assert!(partner(&mut app, id, "before"));
        step(&mut app, second, TilePosition::new(contact.0, contact.1));
        let mut alert = false;
        let mut approach = false;
        for _ in 0..120 {
            app.update();
            let shell = app.world().resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error, None);
            let phase = if let Some(sight) = &shell.pending_trainer_sight {
                assert_eq!(sight.object_id, id);
                if !alert && shell.visible_overworld_emote.is_some() {
                    alert = true;
                    "alert"
                } else if !approach && shell.trainer_walk_from.is_some() {
                    approach = true;
                    "approach"
                } else {
                    continue;
                }
            } else if let Some(intro) = &shell.pending_trainer_intro {
                assert_eq!(intro.source_script, id);
                if id == "MN_R02_T01" {
                    let text = shell.field_notice.as_deref().expect("Tess's seen text");
                    assert!(text.contains("I put a dent") && text.contains("in the barn with"));
                }
                "dialogue"
            } else {
                continue;
            };
            if !partner(&mut app, id, phase) {
                missing.push((id, phase));
            }
            if phase == "dialogue" {
                break;
            }
        }
        assert!(alert);
        assert_eq!(approach, id == "MN_R02_T03");
        let take = |app: &mut App| VisibleShellController {
            shell: app
                .world_mut()
                .remove_resource::<BevyRuntimeShell>()
                .expect("native shell"),
        };
        let mut c = take(&mut app);
        assert!(c.shell.pending_trainer_intro.is_some());
        if id == "MN_R02_T03" {
            continue;
        }
        for _ in 0..16 {
            if c.shell.shell.has_active_battle() {
                break;
            }
            c.press(GameButton::A).expect("advance challenge text");
        }
        assert!(c.shell.shell.has_active_battle());
        app.insert_resource(c.shell);
        app.update();
        assert!(!partner(&mut app, id, "battle"));
        let mut c = take(&mut app);
        assert!(try_battle(&mut c, &runtime, id, "EVENT_MN_R02_TRAINER_01"));
        app.insert_resource(c.shell);
        for _ in 0..12 {
            app.update();
        }
        assert!(partner(&mut app, id, "return"));
    }
    assert!(missing.is_empty(), "missing walking partner at {missing:?}");
}
