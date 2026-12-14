//! Stationary cave entrances and Escape Rope returns.
use std::path::PathBuf;

use bevy::prelude::{Assets, Image, Mut};
use crystal_core::input::GameButton;
use crystal_core::systems::time::GameDate;
use image::{RgbaImage, imageops};

use super::super::{
    BevyRuntimeShell, FieldPackAction, FieldPackPocket, VisibleShellController,
    mark_runtime_snapshot_dirty, selected_field_pack_item_id, visible_selected_pack_item_actions,
    visible_start_menu_entries,
};
use super::badge_trails::load;
use super::interior_life::{collision, fixture, fixture_at_tile, target_name, walk};
use super::r10_gallery::{continue_save, map, press, tile};
use super::winona::travel;
use super::{
    RenderedViewport, pokemon_overworld_context_canvas_scaled, tile_animation_app, winona,
};

// Read the warp from the final LCD before enlarging the optional review image.
fn render_warp(
    mut controller: VisibleShellController,
    (x, y): (i16, i16),
    hour: u8,
    output: Option<PathBuf>,
) -> RgbaImage {
    let clock = controller
        .shell
        .shell
        .update_clock_from_datetime(GameDate::new(2000, 1, 1), hour, 0, 0)
        .expect("fixed cave fixture clock");
    assert_eq!(clock.hour, hour);
    mark_runtime_snapshot_dirty(&mut controller.shell);
    let mut app = tile_animation_app(controller.shell);
    app.update();
    assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
    let view = app.world().resource::<RenderedViewport>();
    let (left, top) = view.viewport_origin.expect("cave viewport");
    let col = u32::try_from(2 * x - left).expect("warp to right of camera edge");
    let row = u32::try_from(2 * y - top).expect("warp below camera edge");
    let canvas = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 4)
        });
    if let Some(path) = output {
        imageops::resize(&canvas, 960, 864, imageops::FilterType::Nearest)
            .save(path)
            .expect("cave review");
    }
    imageops::crop_imm(&canvas, col * 8, row * 8, 16, 16).to_image()
}

fn has_sunlight(tile: &RgbaImage) -> bool {
    tile.pixels().any(|pixel| {
        let [r, g, b, _] = pixel.0;
        r >= 250 && g >= 244 && b >= 205
    })
}

#[test]
#[ignore = "requires Minnesota caves in CRYSTAL_WINONA_TEST_PACK"]
fn cave_mouths_render_both_sides() {
    let (root, runtime) = winona::load();
    let maps = &runtime.data().maps;
    let review = std::env::var_os("CRYSTAL_CAVE_REVIEW").map(PathBuf::from);
    if let Some(dir) = &review {
        std::fs::create_dir_all(dir).expect("create cave review directory");
    }
    let mut pairs = 0;
    let mut night_checked = false;
    for (cave, room) in maps {
        if !cave.starts_with("Mn") || room.attributes.environment.as_deref() != Some("CAVE") {
            continue;
        }
        for exit in &room.events.warps {
            let inside = (exit.x as i16, exit.y as i16);
            // Arrival-only floor markers can be a few squares from the exit.
            if !matches!(
                collision(&runtime, room, inside),
                Some("LADDER" | "WARP_CARPET_DOWN")
            ) {
                continue;
            }
            let road = target_name(&runtime, &exit.target_map_constant);
            let outside = &maps[&road];
            if !matches!(
                outside.attributes.environment.as_deref(),
                Some("ROUTE" | "TOWN")
            ) {
                let controller = fixture(&root, &runtime, cave, (inside.0, inside.1 - 1));
                let ladder = render_warp(controller, inside, 12, None);
                assert!(
                    !has_sunlight(&ladder),
                    "{cave} internal ladder at {inside:?}"
                );
                if room.attributes.tileset_name == "cave" {
                    assert!(
                        ladder.pixels().any(|p| p.0[..3] == [255, 196, 87]),
                        "{cave} missing brass rail at {inside:?}"
                    );
                }
                continue;
            }
            let arrival = outside
                .events
                .warps
                .iter()
                .find(|warp| i32::from(warp.index) == i32::from(exit.target_warp_id))
                .expect("outdoor arrival");
            let x = arrival.x as i16;
            let mut y = arrival.y as i16;
            if collision(&runtime, outside, (x, y)) == Some("FLOOR") {
                y -= 1;
            }
            assert_eq!(
                collision(&runtime, outside, (x, y)),
                Some("CAVE"),
                "{road} {x},{y}"
            );
            let output = |side: &str| {
                review
                    .as_ref()
                    .map(|dir| dir.join(format!("{road}-{x}-{y}-{cave}-{side}.png")))
            };
            let controller = fixture(&root, &runtime, cave, (inside.0, inside.1 - 1));
            let light = render_warp(controller, inside, 12, output("inside"));
            assert!(has_sunlight(&light), "{cave} unlit exit at {inside:?}");
            // Two caves land beside the exit. Check the real entry point
            // independently of the position used to see the whole fitting.
            let entrance = outside
                .events
                .warps
                .iter()
                .find(|warp| (warp.x as i16, warp.y as i16) == (x, y))
                .expect("outdoor cave trigger");
            assert_eq!(target_name(&runtime, &entrance.target_map_constant), *cave);
            let landing = room
                .events
                .warps
                .iter()
                .find(|warp| i32::from(warp.index) == i32::from(entrance.target_warp_id))
                .expect("interior arrival");
            if let Some(path) = output("arrival") {
                let position = (landing.x as i16, landing.y as i16);
                let controller = fixture_at_tile(&root, &runtime, cave, position);
                render_warp(controller, inside, 12, Some(path));
            }
            for (hour, label, red, green) in
                [(12, "outside", 160, 135), (22, "outside-night", 95, 85)]
            {
                if hour == 22 {
                    if road != "MnR01C00R00" || night_checked {
                        continue;
                    }
                    night_checked = true;
                }
                let controller = fixture(&root, &runtime, &road, (x, y + 1));
                let mouth = render_warp(controller, (x, y), hour, output(label));
                let mut shadow = false;
                let mut sill = false;
                for (_, row, pixel) in mouth.enumerate_pixels() {
                    let [r, g, b, _] = pixel.0;
                    shadow |= row < 11 && r <= 32 && g <= 32 && b <= 32;
                    sill |= row >= 11 && r >= red && g >= green;
                }
                assert!(
                    shadow,
                    "{road} missing cave shadow at {x},{y} at hour {hour}"
                );
                assert!(
                    sill,
                    "{road} missing entrance sill at {x},{y} at hour {hour}"
                );
            }
            pairs += 1;
        }
    }
    assert_eq!(pairs, 14, "regional cave entrances");
    assert!(night_checked, "missing Route 1 night entrance");
}

fn use_rope(c: &mut VisibleShellController) {
    press(c, GameButton::Start);
    for _ in 0..9 {
        if visible_start_menu_entries(&c.shell)
            .expect("Start entries")
            .iter()
            .any(|s| s == ">PACK")
        {
            break;
        }
        press(c, GameButton::Down);
    }
    press(c, GameButton::A);
    assert_eq!(c.shell.field_pack_pocket, Some(FieldPackPocket::Items));
    press(c, GameButton::A);
    assert_eq!(
        selected_field_pack_item_id(&mut c.shell).expect("selected item"),
        "ESCAPE_ROPE"
    );
    let snapshot = c.snapshot().expect("rope actions");
    let choices =
        visible_selected_pack_item_actions(&snapshot, &c.shell, &FieldPackPocket::Items, false)
            .expect("visible rope actions");
    assert_eq!(
        choices[c
            .shell
            .field_pack_action_cursor
            .as_ref()
            .expect("action cursor")
            .option_index],
        FieldPackAction::Use
    );
    press(c, GameButton::A);
}

#[test]
#[ignore = "requires a Minnesota pack in MN_BADGE_TRAILS_PACK"]
fn cave_escape_trip_remembers_the_actual_mouth_through_continue() {
    let (root, runtime) = load();
    // Enter all fourteen outdoor cave mouths, including both ends of each
    // through cave and the postgame basin. The first Driftless trip also
    // descends to the fossil gallery before saving and unpacking the rope.
    for (road, bank, cave, inside, gallery) in [
        ("MnR01C00R00", (18, 18), "MnR01Cave1F", (9, 11), true),
        ("MnR01C00R00", (36, 20), "MnR01Cave1F", (31, 13), false),
        ("MnR05C00R00", (30, 28), "MnR05RockCut", (11, 5), false),
        ("MnR05C00R01", (16, 30), "MnR05RockCut", (5, 17), false),
        ("MnR20C00R00", (62, 32), "MnR20Cave1F", (5, 21), false),
        ("MnR20C01R00", (12, 32), "MnR20Cave1F", (23, 19), false),
        ("MnR03C00R00", (8, 38), "MnR03Cave1F", (7, 9), false),
        ("MnR09C00R00", (40, 42), "MnR09Cave1F", (13, 19), false),
        ("MnR10C00R00", (36, 18), "MnR10Cave1F", (3, 13), false),
        ("MnR12C00R00", (40, 16), "MnR12Cave1F", (17, 23), false),
        ("MnR13C00R01", (14, 6), "MnR13Cave1F", (7, 15), false),
        ("MnR17C00R00", (10, 44), "MnR17Cave1F", (9, 13), false),
        ("MnR20C01R00", (6, 34), "MnVoyageursIce1F", (5, 19), false),
        ("MnFormerShores", (18, 24), "MnInnerBasin", (2, 25), false),
    ] {
        let mut c = fixture(&root, &runtime, road, bank);
        let rope = &runtime.data().items["ESCAPE_ROPE"];
        let state = c.shell.shell.session_mut().state_mut();
        state
            .flags
            .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
            .expect("isolate the return trip from encounters");
        assert!(state.bag.add_item(rope, 2).expect("two ropes"));
        travel(&mut c, GameButton::Up, cave, inside);
        if gallery {
            walk(&mut c, &runtime, (10, 9));
            travel(
                &mut c,
                GameButton::Right,
                "MnDriftlessLampGallery",
                (18, 17),
            );
        }
        let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
        let state = c.shell.shell.session().state();
        let mouth = (bank.0, bank.1 - 1);
        let door = runtime.data().maps[road]
            .events
            .warps
            .iter()
            .find(|w| (w.x as i16, w.y as i16) == mouth)
            .expect("actual exterior cave mouth");
        assert_eq!(state.dig_warp_map_name.as_deref(), Some(road));
        assert_eq!(state.dig_warp_index, Some(door.index));
        use_rope(&mut c);
        for _ in 0..48 {
            if map(&mut c) == road {
                break;
            }
            press(&mut c, GameButton::A);
        }
        assert_eq!(map(&mut c), road, "rope from {cave} via {mouth:?}");
        assert_eq!(
            tile(&mut c),
            bank,
            "step out onto the bank below the original mouth"
        );
        assert_eq!(c.shell.shell.session().state().bag.quantity(rope), 1);
        travel(&mut c, GameButton::Down, road, (bank.0, bank.1 + 1));
        travel(&mut c, GameButton::Up, road, bank);
        travel(&mut c, GameButton::Up, cave, inside);
    }
}

#[test]
#[ignore = "requires the Duluth dock stock in MN_BADGE_TRAILS_PACK"]
fn cave_escape_trip_buys_supplies_across_the_duluth_counter() {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, "MnDuluth", (12, 78));
    c.shell.shell.session_mut().state_mut().money = 850;
    travel(&mut c, GameButton::Up, "MnDuluthDockSupplies", (6, 9));
    walk(&mut c, &runtime, (5, 5));
    for id in ["ESCAPE_ROPE", "POTION"] {
        press(&mut c, GameButton::Left);
        press(&mut c, GameButton::A);
        super::rochester_earned::checkout(&mut c, &runtime, id, 1);
    }
    let mut c = continue_save(root, runtime.clone(), &mut c);
    let state = c.shell.shell.session().state();
    assert_eq!(state.money, 0);
    for id in ["ESCAPE_ROPE", "POTION"] {
        assert_eq!(state.bag.quantity(&runtime.data().items[id]), 1);
    }
    walk(&mut c, &runtime, (6, 9));
    travel(&mut c, GameButton::Down, "MnDuluth", (12, 78));
}
