//! Follow the public square to both League doors, then take the path behind the lodge.

use std::path::Path;

use bevy::prelude::{Assets, Image, Mut, PostUpdate};
use crystal_core::input::GameButton::{Down, Up};
use crystal_core::systems::time::GameDate;
use crystal_core::world::map::Direction;
use image::imageops;

use super::{LOBBY, load};
use crate::bevy_shell::tests::interior_life::{fixture, walk};
use crate::bevy_shell::tests::winona::{at, travel};
use crate::bevy_shell::tests::{menu_render_test_app, pokemon_overworld_context_canvas_scaled};
use crate::bevy_shell::{
    BevyRuntimeShell, NativeRtcSource, RenderedViewport, RuntimeRtcSample, VisibleShellController,
    mark_runtime_snapshot_dirty, minnesota_field_ink,
};

const ELY: &str = "MnEly";

fn picture(
    mut c: VisibleShellController,
    dir: &Path,
    label: &str,
    hour: u8,
    facing: Direction,
) -> VisibleShellController {
    c.wait_frames(16).expect("finish the last step");
    let date = GameDate::new(2000, 1, 1);
    c.shell
        .shell
        .update_clock_from_datetime(date, hour, 0, 0)
        .expect("fixed field clock");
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
        Some(ELY)
    );
    let player = &shell.shell.session().overworld().player;
    assert_eq!(player.facing, facing);
    println!(
        "{label} at {:?} facing {facing:?} at {hour}:00",
        player.tile
    );
    let frame = world.resource_scope(|world, images: Mut<Assets<Image>>| {
        pokemon_overworld_context_canvas_scaled(world, &images, 1)
    });
    assert_eq!(frame.dimensions(), (640, 576));
    frame
        .save(dir.join(format!("{label}-4x.png")))
        .expect("player-scale exterior");
    imageops::resize(&frame, 160, 144, imageops::FilterType::Nearest)
        .save(dir.join(format!("{label}.png")))
        .expect("native exterior");
    VisibleShellController {
        shell: world.remove_resource().expect("resume the same walk"),
    }
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn plaza_to_league_and_back() {
    let (root, r, dir) = load();
    for (lane, hour, light) in [(0, 12, "day"), (1, 22, "night")] {
        let x = 25 + lane;
        let mut c = fixture(root, r, ELY, (x, 17));
        travel(&mut c, Up, ELY, (x, 16));
        c = picture(c, dir, &format!("approach-{light}"), hour, Direction::Up);
        travel(&mut c, Up, ELY, (x, 14));
        c = picture(c, dir, &format!("threshold-{light}"), hour, Direction::Up);
        travel(&mut c, Up, LOBBY, (11 + lane, 17));
        travel(&mut c, Up, LOBBY, (11 + lane, 16));
        travel(&mut c, Down, ELY, (x, 14));
        travel(&mut c, Down, ELY, (x, 17));

        // The roof crest is beyond the top of the normal LCD at the doors.
        // Reach the northern path on foot without crossing a wall or warp.
        walk(&mut c, r, (26, 6));
        travel(&mut c, Down, ELY, (26, 7));
        c = picture(c, dir, &format!("roofline-{light}"), hour, Direction::Down);
        at(&mut c, ELY, (26, 7));
    }
}
