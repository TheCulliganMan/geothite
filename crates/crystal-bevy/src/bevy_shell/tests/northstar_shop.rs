//! One stationary, isolated clerk fixture. No travel, saves or campaign setup.
use bevy::prelude::{App, Assets, Image, Sprite, With};
use crystal_core::input::GameButton;

use super::super::battle_panel::{GOLD, Ink, MINT};
use super::super::{
    BevyRuntimeShell, RenderedTilesetArt, SceneDialogMarker, VisibleShellController,
    mark_runtime_snapshot_dirty, visible_field_text_reveal_is_complete_for_text,
};
use super::{battle_render_regression_app, interior_life, save_live_menu_lcd_for_test, winona};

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
