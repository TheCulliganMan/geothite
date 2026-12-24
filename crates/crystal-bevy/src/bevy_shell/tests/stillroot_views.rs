//! Stationary Guide and player-camera views from disposable field states.

use std::path::{Path, PathBuf};

use anyhow::Result;
use bevy::prelude::{Assets, Image, Mut, PostUpdate};
use crystal_core::systems::time::GameDate;
use crystal_core::world::map::Direction;
use image::imageops;

use super::{
    badge_trails, menu_render_test_app, overworld_explorer, pokemon_overworld_context_canvas_scaled,
};
use crate::bevy_shell::{
    BevyRuntimeShell, NativeRtcSource, RenderedViewport, RuntimeRtcSample, VisibleShellController,
    mark_runtime_snapshot_dirty, minnesota_field_ink,
};

const ROUTE: &str = "MnR08C00R00";
const GROVE: &str = "MnStillrootGrove";
const VERGLOOM: &str = "MN_ANCIENT_MIRE_VERGLOOM";

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_GROVE_DIR"]
fn grove_pictures() -> Result<()> {
    let out = PathBuf::from(std::env::var("NORTHSTAR_GROVE_DIR")?);
    let (root, runtime) = badge_trails::load();
    let mut views = vec!["route-8"];
    let mut cameras = vec![
        (ROUTE, "route-8", (59, 24), false),
        (ROUTE, "trailhead", (58, 22), false),
    ];
    // A release pack from before the move can supply the same Route 8 view.
    if runtime.data().maps.contains_key(GROVE) {
        views.push("room-mnstillrootgrove");
        cameras.push((GROVE, "stillroot-arrival", (16, 28), false));
        cameras.push((GROVE, "stillroot", (16, 13), true));
    }
    overworld_explorer::review_views(&root, &runtime, &out, &views)?;
    for (map, label, at, tracks_read) in cameras {
        for (period, hour) in [("day", 12), ("night", 22)] {
            let mut c = overworld_explorer::field_fixture(&root, &runtime, map, at)?;
            let (state, field) = c.shell.shell.session_mut().state_and_overworld_mut();
            if map == GROVE {
                state
                    .flags
                    .set_event_flag("EVENT_MN_LEAGUE_CHAMPION", true)?;
                if tracks_read {
                    state
                        .flags
                        .set_event_flag("EVENT_MN_ANCIENT_MIRE_TRACKS_READ", true)?;
                }
            }
            runtime
                .data()
                .apply_map_setup_callbacks(state, field, map, "MAPSETUP_WARP")?;
            field.set_player_facing(Direction::Up);
            camera(
                c,
                &out,
                &format!("{label}-{period}"),
                map,
                hour,
                tracks_read,
            )?;
        }
    }
    Ok(())
}

fn camera(
    mut c: VisibleShellController,
    out: &Path,
    label: &str,
    map: &str,
    hour: u8,
    tracks_read: bool,
) -> Result<()> {
    let at = c.shell.shell.session().overworld().player.tile;
    let date = GameDate::new(2000, 1, 1);
    c.shell.shell.update_clock_from_datetime(date, hour, 0, 0)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut app = menu_render_test_app(c.shell);
    app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
        date,
        hour,
        minute: 0,
        second: 0,
    }));
    app.add_systems(PostUpdate, minnesota_field_ink::animate);
    app.update();
    app.update();
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None, "{label}");
    assert_eq!(shell.shell.session().state().time.registers.hours, hour);
    assert_eq!(
        world.resource::<RenderedViewport>().map_name.as_deref(),
        Some(map)
    );
    let snapshot = shell.shell.snapshot()?;
    assert!(
        !snapshot.overworld_player_hidden,
        "player hidden in {label}"
    );
    assert_eq!(snapshot.overworld.tile, at, "stationary camera in {label}");
    assert_eq!(snapshot.overworld.facing, Direction::Up);
    let visible = snapshot
        .visible_objects
        .iter()
        .any(|o| o.object_identifier.as_deref() == Some(VERGLOOM));
    assert_eq!(visible, tracks_read, "Vergloom visibility in {label}");
    let frame = world.resource_scope(|world, images: Mut<Assets<Image>>| {
        pokemon_overworld_context_canvas_scaled(world, &images, 1)
    });
    assert_eq!(frame.dimensions(), (640, 576));
    frame.save(out.join(format!("{label}-4x.png")))?;
    imageops::resize(&frame, 160, 144, imageops::FilterType::Nearest)
        .save(out.join(format!("{label}.png")))?;
    Ok(())
}
