//! Compare the same tractor, field and foreground actors on both clock palettes.
use std::path::PathBuf;

use bevy::input::InputPlugin;
use bevy::prelude::{Assets, Image, IntoScheduleConfigs, Mut, Update};
use crystal_core::models::Dv;
use crystal_core::systems::time::GameDate;

use crate::bevy_shell::tests::{
    badge_trails::load, interior_life::fixture_at_tile, menu_render_test_app,
    pokemon_overworld_context_canvas_scaled,
};
use crate::bevy_shell::{
    BevyRuntimeShell, NativeRtcSource, RuntimeRtcSample, mark_runtime_snapshot_dirty,
    party_follower, render_playfield,
    sync_visible_object_sprites, sync_visible_player_sprite,
};

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and PRAIRIE_LIGHT_DIR"]
fn prairie_tractor_clock_frames() {
    let out = PathBuf::from(std::env::var_os("PRAIRIE_LIGHT_DIR").expect("image directory"));
    std::fs::create_dir_all(&out).expect("review directory");
    let (root, runtime) = load();
    for (hour, label) in [(12, "day"), (22, "night")] {
        let mut c = fixture_at_tile(&root, &runtime, "MnR02C00R00", (52, 23));
        let state = c.shell.shell.session_mut().state_mut();
        let lead = runtime
            .data()
            .create_pokemon("KINDLIT", 12, Dv::default())
            .expect("lead");
        assert!(state.storage.party.add_pokemon(lead));
        state.sync_party_from_storage();
        let date = GameDate::new(2000, 1, 1);
        c.shell.shell
            .update_clock_from_datetime(date, hour, 0, 0)
            .expect("fixed farm clock");
        mark_runtime_snapshot_dirty(&mut c.shell);
        let mut app = menu_render_test_app(c.shell);
        app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
            date,
            hour,
            minute: 0,
            second: 0,
        }));
        app.add_plugins(InputPlugin).add_systems(
            Update,
            party_follower::draw
                .after(render_playfield)
                .after(sync_visible_player_sprite)
                .after(sync_visible_object_sprites),
        );
        app.update();
        app.update();
        assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
        let frame = app.world_mut().resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 1)
        });
        frame.save(out.join(format!("{label}.png"))).expect("farm LCD");
    }
}
