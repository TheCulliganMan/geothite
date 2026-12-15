//! Stationary shop and clerk fixtures. No travel, saves or campaign setup.
use std::path::PathBuf;

use bevy::prelude::{App, Assets, Image, Mut, Sprite, With};
use crystal_core::input::GameButton;

use super::super::battle_panel::{GOLD, Ink, MINT};
use super::super::{
    BevyRuntimeShell, RenderedTilesetArt, SceneDialogMarker, VisibleShellController,
    mark_runtime_snapshot_dirty, visible_field_text_reveal_is_complete_for_text,
};
use super::{
    CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, RenderedViewport,
    battle_render_regression_app, interior_life, pokemon_overworld_context_canvas_scaled,
    save_live_menu_lcd_for_test, tile_animation_app, winona,
};

#[test]
#[ignore = "requires Minnesota stores in CRYSTAL_WINONA_TEST_PACK"]
fn store_worktops_stop_at_the_clerks_passage() {
    let (root, runtime) = winona::load();
    for (map, player, register, rail) in [
        ("MnElyMart", (3, 3), (2, 2), true),
        ("MnRochesterMart", (3, 3), (2, 2), true),
        ("MnStPaulFairFoodHall", (3, 3), (2, 2), true),
        ("MnGrandMaraisMart", (3, 3), (2, 2), true),
        ("MnDuluthLakeOutfitter", (5, 5), (4, 4), true),
        ("MnBemidjiMart", (3, 3), (2, 2), false),
        ("MnMinneapolisDepartmentStore2F", (11, 5), (13, 4), false),
    ] {
        let controller = interior_life::fixture(&root, &runtime, map, player);
        let mut app = tile_animation_app(controller.shell);
        app.update();
        assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
        let view = app.world().resource::<RenderedViewport>();
        let (left, top) = view.viewport_origin.expect("shop viewport");
        let tile = |x: i16, y: i16| {
            let col = (x - left + CLASSIC_SCROLL_HALO_TILES) as usize;
            let row = (y - top + CLASSIC_SCROLL_HALO_TILES) as usize;
            &view.transition_tiles[row * CLASSIC_SCROLL_TILES_X as usize + col]
        };
        let (x, y) = register;
        let source = &runtime.data().maps[map];
        let width = usize::from(source.attributes.width);
        let layout = format!(
            "data/tilesets/{}_metatiles.bin",
            source.attributes.tileset_name
        );
        let room = crystal_assets::timber_interiors::resolve(
            map,
            &source.attributes.tileset_name,
            width,
            &source.blocks,
            runtime.runtime_file(&layout).expect("store metatiles"),
        )
        .expect("store drawings")
        .expect("matching plan");
        let till = room.cells[y as usize * width * 2 + x as usize].expect("till");
        assert!(matches!(till.name, "storeTill" | "storeRegister"));
        for (q, glyph) in till.glyphs().iter().enumerate() {
            let key = tile(2 * x + (q as i16 % 2), 2 * y + (q as i16 / 2));
            assert_eq!(key.indices, glyph.indices, "{map} register");
        }
        // The department clerk stands below a horizontal counter. In the
        // general stores the clerk stands to the left of the till.
        let clerk_x = if till.name == "storeRegister" {
            x
        } else {
            x - 1
        };
        for col in 2 * clerk_x..2 * clerk_x + 2 {
            let edge = tile(col, 2 * y + 3);
            assert_eq!(edge.priority_from_row.is_some(), rail, "{map}");
            if rail {
                assert_eq!(&edge.indices[..40], &[0; 40], "{map} clerk");
                assert!(!edge.indices[40..].contains(&0), "{map} woodwork");
            }
        }
        if let Some(dir) = std::env::var_os("CRYSTAL_STORE_REVIEW") {
            let canvas = app
                .world_mut()
                .resource_scope(|world, images: Mut<Assets<Image>>| {
                    pokemon_overworld_context_canvas_scaled(world, &images, 4)
                });
            image::imageops::resize(&canvas, 960, 864, image::imageops::FilterType::Nearest)
                .save(PathBuf::from(dir).join(format!("{map}.png")))
                .expect("store review");
        }
    }
}

fn input(app: &mut App, buttons: &[GameButton]) {
    let mut c = VisibleShellController {
        shell: app
            .world_mut()
            .remove_resource::<BevyRuntimeShell>()
            .expect("clerk shell"),
    };
    for &button in buttons {
        winona::press(&mut c, button);
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    app.insert_resource(c.shell);
    app.update();
}

fn frame(app: &mut App, name: &str) -> Vec<u8> {
    app.update();
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None, "rendering {name}");
    let texture = world
        .resource::<RenderedTilesetArt>()
        .battle_panels
        .shop
        .clone()
        .expect("regional counter panel");
    let mut sprites = world.query_filtered::<&Sprite, With<SceneDialogMarker>>();
    assert_eq!(
        sprites.iter(world).filter(|s| s.image == texture).count(),
        1,
        "{name}"
    );
    let image = world
        .resource::<Assets<Image>>()
        .get(&texture)
        .expect("shop pixels");
    assert_eq!((image.width(), image.height()), (160, 144));
    let pixels = image.data.clone().expect("shop RGBA");
    assert!(
        pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255),
        "{name}"
    );
    save_live_menu_lcd_for_test(world, &format!("shop-{name}.png"));
    pixels
}

fn highlighted(pixels: &[u8], y: usize, accent: Ink) {
    let start = (160 * y + 90) * 4;
    assert_eq!(&pixels[start..start + 3], &accent, "selected row at y={y}");
}

#[test]
#[ignore = "requires the regional pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_shop_machine_fit_checks_six_slots_without_buying() -> anyhow::Result<()> {
    use crystal_core::models::{Dv, LearnedMove};
    use crystal_core::state::ScriptShopRequest;

    use super::super::{MenuCursor, northstar_shop, shop_cursor_surface_id};

    let (root, runtime) = winona::load();
    let mut c =
        interior_life::fixture_at_tile(&root, &runtime, "MnMinneapolisDepartmentStore5F", (8, 3));
    let data = runtime.data();
    let mart_id = "MART_MN_MP_DEPT_5_CLERK";
    let shop = ScriptShopRequest {
        mart_type: "MARTTYPE_STANDARD".into(),
        mart_id: mart_id.into(),
        inventory: data.marts.0[mart_id].clone(),
        source_script: "MN_MP_DEPT_5_CLERK".into(),
        command_index: 0,
    };
    let selected = shop
        .inventory
        .iter()
        .position(|id| id == "TM_DIG")
        .expect("Dig counter");
    let eligible = |can_learn| {
        data.minnesota_dex_members()
            .find(|id| data.pokemon[*id].tmhm_learnset.iter().any(|m| m == "DIG") == can_learn)
            .expect("representative species for Dig")
    };
    let moves = |ids: &[&str]| {
        ids.iter()
            .map(|&id| LearnedMove {
                name: id.into(),
                current_pp: data.moves[id].pp,
                pp_ups: 0,
            })
            .collect()
    };
    let state = c.shell.shell.session_mut().state_mut();
    state.storage.party = Default::default();
    for (i, name) in ["READY", "DIGGER", "UNABLE", "LOCKED", "EGG", "FULL"]
        .into_iter()
        .enumerate()
    {
        let mut mon = data.create_pokemon(eligible(i != 2), 30, Dv::default())?;
        mon.nickname = name.into();
        mon.is_egg = i == 4;
        mon.moves = match i {
            1 => moves(&["DIG"]),
            3 => moves(&["SURF", "CUT", "FLASH", "FLY"]),
            5 => moves(&["SURF", "CUT", "FLASH", "TACKLE"]),
            _ => moves(&["TACKLE"]),
        };
        assert!(state.storage.party.add_pokemon(mon));
    }
    state.sync_party_from_storage();
    c.shell.shop_welcome_seen = true;
    c.shell.shop_top_cursor = None;
    c.shell.menu_cursor = Some(MenuCursor {
        surface_id: shop_cursor_surface_id(&shop),
        option_index: selected,
    });
    mark_runtime_snapshot_dirty(&mut c.shell);
    let before = c.snapshot()?;
    let rows = northstar_shop::machine_lines(&before, &c.shell, "TM_DIG");
    assert_eq!(
        rows,
        [
            "READY CAN LEARN",
            "DIGGER KNOWS",
            "UNABLE UNABLE",
            "LOCKED UNABLE",
            "EGG UNABLE",
            "FULL CAN LEARN",
        ]
    );
    assert!(northstar_shop::machine_lines(&before, &c.shell, "POTION").is_empty());
    let board = northstar_shop::render(&before, &c.shell, &shop)?;
    assert_eq!(board.pixels.len(), 160 * 144 * 4);
    for (index, ink) in [
        MINT,
        GOLD,
        [150, 208, 245],
        [150, 208, 245],
        [150, 208, 245],
        MINT,
    ]
    .iter()
    .enumerate()
    {
        let first = 4 * ((107 + 8 * (index / 2)) * 160 + 5 + (index % 2) * 78);
        assert!(
            board.pixels[first..first + 7 * 160 * 4]
                .as_chunks::<{ 160 * 4 }>()
                .0
                .iter()
                .any(|row| row[..5 * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| &p[..3] == ink)),
            "missing compatibility marker for party member {index}"
        );
    }
    let after = c.snapshot()?;
    assert_eq!(before.party, after.party);
    assert_eq!(before.bag, after.bag);
    assert_eq!(before.trainer.money, after.trainer.money);
    Ok(())
}

#[test]
#[ignore = "requires the regional pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_shop_buy_and_sell() {
    use GameButton::{A, B, Down, Left, Right, Up};
    let (root, runtime) = winona::load();
    let mut controller = interior_life::fixture(&root, &runtime, "MnBemidjiMart", (3, 3));
    let item = &runtime.data().items["HYPER_POTION"];
    let price = u32::from(item.price);
    let cash = 3 * price;
    let state = controller.shell.shell.session_mut().state_mut();
    state.money = cash;
    assert!(
        state
            .bag
            .add_item(&runtime.data().items["POKE_BALL"], 4)
            .expect("seed ball stack")
    );
    assert!(
        state
            .bag
            .add_item(&runtime.data().items["TM_STEEL_WING"], 1)
            .expect("seed machine")
    );
    mark_runtime_snapshot_dirty(&mut controller.shell);
    winona::press(&mut controller, Left);
    for _ in 0..10 {
        winona::press(&mut controller, A);
        if controller.snapshot().expect("clerk").pending_shop.is_some() {
            break;
        }
    }
    let shop = controller
        .snapshot()
        .expect("clerk")
        .pending_shop
        .expect("Bemidji stock");
    assert_eq!(shop.inventory[1], "HYPER_POTION");
    assert!(!controller.shell.shop_welcome_seen);
    assert!(visible_field_text_reveal_is_complete_for_text(
        &controller.shell,
        "Welcome! How may I\nhelp you?"
    ));
    let mut app = battle_render_regression_app(controller.shell);
    let welcome = frame(&mut app, "welcome");
    input(&mut app, &[A]);
    assert!(welcome != frame(&mut app, "menu"));
    input(&mut app, &[A]);
    highlighted(&frame(&mut app, "buy"), 30, MINT);
    input(&mut app, &[Down]);
    highlighted(&frame(&mut app, "buy-medicine"), 43, MINT);
    input(&mut app, &[A, Right]);
    frame(&mut app, "over-budget");
    input(&mut app, &[A, A]);
    frame(&mut app, "insufficient");
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell.shop_notice.as_deref(),
        Some("You don't have\nenough money.")
    );
    assert_eq!(shell.shell.session().state().money, cash);

    input(&mut app, &[A, A, Up]);
    let quantity = frame(&mut app, "quantity");
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell
            .shop_quantity
            .as_ref()
            .expect("purchase quantity")
            .quantity,
        2
    );
    input(&mut app, &[A]);
    let yes = frame(&mut app, "confirm");
    assert!(quantity != yes);
    highlighted(&yes, 94, MINT);
    input(&mut app, &[Down]);
    highlighted(&frame(&mut app, "decline"), 112, MINT);
    input(&mut app, &[A]);
    let state = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .session()
        .state();
    assert_eq!((state.money, state.bag.quantity(item)), (cash, 0));
    input(&mut app, &[A, Up, A, A]);
    frame(&mut app, "bought");
    let state = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .session()
        .state();
    assert_eq!(
        (state.money, state.bag.quantity(item)),
        (cash - price * 2, 2)
    );

    input(&mut app, &[A]);
    let selection = |app: &App| {
        app.world()
            .resource::<BevyRuntimeShell>()
            .menu_cursor
            .as_ref()
            .expect("shop cursor")
            .option_index
    };
    let remaining = shop.inventory.len() - selection(&app);
    input(&mut app, &vec![Down; remaining]);
    assert_eq!(selection(&app), shop.inventory.len());
    highlighted(&frame(&mut app, "cancel"), 82, MINT);
    input(&mut app, &[A, A, Down, A]);
    highlighted(&frame(&mut app, "sell"), 30, GOLD);
    input(&mut app, &[Down]);
    highlighted(&frame(&mut app, "sell-ball"), 43, GOLD);
    input(&mut app, &[Down]);
    highlighted(&frame(&mut app, "sell-tm"), 56, GOLD);
    input(&mut app, &[Up, Up, A]);
    frame(&mut app, "sell-quantity");
    input(&mut app, &[A]);
    frame(&mut app, "sell-confirm");
    input(&mut app, &[A]);
    frame(&mut app, "sold");
    let state = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .session()
        .state();
    assert_eq!(
        (state.money, state.bag.quantity(item)),
        (cash - price * 2 + price / 2, 1)
    );
    eprintln!(
        "After buying two and selling one Hyper Potion, wallet went from {cash} to {} and bag contains {}",
        state.money,
        state.bag.quantity(item)
    );
    input(&mut app, &[A, B, A, B]);
    frame(&mut app, "goodbye");
    input(&mut app, &[A]);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(
        shell
            .shell
            .session()
            .state()
            .script_runtime
            .pending_shop
            .is_none()
    );
}
