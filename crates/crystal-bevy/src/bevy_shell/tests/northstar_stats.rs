//! Isolated party and storage summaries from the regional pack.
use anyhow::Result;
use bevy::ecs::world::CommandQueue;
use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, With, World};
use crystal_core::models::{Dv, LearnedMove};

use super::keepsakes_phone;
use crate::bevy_shell::northstar_dex_art::PAPER;
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, NIGHT};
use crate::bevy_shell::{
    self as ui, RenderedTilesetArt, VisiblePcPokemonLocation, VisiblePcPokemonSummary,
    VisibleShellController, ball_art, menu_pokemon,
};

fn screen(c: &VisibleShellController, name: &str) -> Result<String> {
    let shell = &c.shell;
    let snapshot = shell.shell.presentation_snapshot()?;
    let mut rows = Vec::new();
    let spawn = if shell.bill_pc_pokemon_summary.is_some() {
        ui::push_visible_storage_dialog_entries(&mut rows, &snapshot, shell)?;
        ui::spawn_field_storage_screen
    } else {
        rows = ui::visible_party_summary_entries(&snapshot, shell)?;
        ui::spawn_field_party_summary_screen
    };
    for modeled in [false, true] {
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let mut art = RenderedTilesetArt::default();
        art.portraits.enabled = modeled;
        let mut images = Assets::<Image>::default();
        spawn(
            &mut Commands::new(&mut queue, &world),
            &snapshot,
            shell,
            &mut art,
            &shell.asset_root,
            &mut images,
        )?;
        queue.apply(&mut world);
        world.insert_resource(art);
        world.insert_resource(images);
        let lcd = super::retained_fullscreen_surface(&mut world);
        let (sprite, portrait) = world
            .query_filtered::<(&Sprite, &Transform), With<menu_pokemon::Portrait>>()
            .single(&world)
            .expect("one partner portrait");
        let panel = world.get::<Transform>(lcd.entity).expect("Stats panel");
        assert!(portrait.translation.z > panel.translation.z);
        let images = world.resource::<Assets<Image>>();
        let front = images.get(&sprite.image).expect("Stats portrait");
        let rgba = front
            .data
            .as_deref()
            .expect("portrait pixels")
            .as_chunks::<4>()
            .0;
        assert!(rgba.iter().any(|p| p[3] == 0), "{name} opaque backing");
        assert!(rgba.iter().any(|p| p[3] == 255), "{name} missing portrait");
        let image = images.get(&lcd.texture).expect("Stats texture");
        let pixels = image
            .data
            .as_deref()
            .expect("CPU pixels")
            .as_chunks::<4>()
            .0;
        assert!(pixels.iter().all(|p| p[3] == 255), "{name} leaks the field");
        for ink in [NIGHT, GOLD] {
            assert!(
                pixels[..160 * 15].iter().any(|px| px[..3] == ink),
                "{name} header"
            );
        }
        if shell.party_menu_open {
            assert_eq!(
                pixels[55 * 160 + 87],
                ball_art::shell_pixel("FROST_BALL", 8, 4),
                "{name}"
            );
        }
        if rows.iter().any(|r| r.contains("DISARMING VOICE")) {
            for y in 87..94 {
                assert!(
                    pixels[160 * y + 105..160 * y + 109]
                        .iter()
                        .all(|px| px[..3] == PAPER),
                    "{name} move name touches its PP"
                );
            }
        }
        assert!(
            pixels[160 * 74..160 * 129]
                .iter()
                .any(|px| px[..3] == PAPER || px[..3] == CREAM),
            "{name} missing the field guide paper"
        );
        let view = if modeled { "3d" } else { "classic" };
        super::save_live_menu_lcd_for_test(&mut world, &format!("stats-{name}-{view}.png"));
    }
    Ok(rows.join("\n"))
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn northstar_stats_party_and_pc_keep_long_labels_and_hide_egg_identity() -> Result<()> {
    let mut c = keepsakes_phone::setup()?;
    let data = c.shell.runtime.data();
    let mut partner = data.create_pokemon("BUTTERMUSE", 100, Dv::from_non_hp(10, 10, 10, 10))?;
    partner.nickname = "WINTERSTAR".into();
    partner.original_trainer_name = "CHRIS".into();
    partner.original_trainer_id = u16::MAX;
    partner.capture_ball_id = Some("FROST_BALL".into());
    partner.item = Some("BERRY".into());
    partner.hp = 1;
    partner.moves = vec![LearnedMove {
        name: "DISARMING_VOICE".into(),
        current_pp: 1,
        pp_ups: 0,
    }];
    let mut egg = data.create_pokemon("KINDLIT", 5, Dv::default())?;
    egg.is_egg = true;
    egg.happiness = 4;
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.pc_boxes[0].add_pokemon(partner.clone()));
    assert!(state.storage.party.add_pokemon(partner));
    assert!(state.storage.pc_boxes[0].add_pokemon(egg));
    state.sync_party_from_storage();
    ui::mark_runtime_snapshot_dirty(&mut c.shell);
    c.shell.party_menu_open = true;
    c.shell.party_summary_open = true;
    for (page, label) in [(1, "100"), (2, "DISARMING VOICE"), (3, "65535")] {
        c.shell.party_summary_page = page;
        let text = screen(&c, &format!("party-{page}"))?;
        assert!(
            text.contains("WINTERSTAR") && text.contains(label),
            "{text}"
        );
    }
    c.shell.party_menu_open = false;
    c.shell.party_summary_open = false;
    c.shell.storage_cursor = Some(ui::MenuCursor {
        surface_id: ui::storage_cursor_surface_id(0),
        option_index: 0,
    });
    c.shell.bill_pc_pokemon_summary = Some(VisiblePcPokemonSummary {
        location: VisiblePcPokemonLocation::Box {
            box_index: 0,
            box_slot: 0,
        },
        page: 2,
    });
    let text = screen(&c, "pc-moves")?;
    assert!(
        text.contains("WINTERSTAR") && text.contains("DISARMING VOICE"),
        "{text}"
    );
    c.shell.bill_pc_pokemon_summary = Some(VisiblePcPokemonSummary {
        location: VisiblePcPokemonLocation::Box {
            box_index: 0,
            box_slot: 1,
        },
        page: 3,
    });
    let text = screen(&c, "pc-egg")?;
    assert!(
        text.contains("EGG") && text.contains("hatch soon"),
        "{text}"
    );
    assert!(
        !text.contains("KINDLIT") && !text.contains("SPCL.ATK"),
        "{text}"
    );
    Ok(())
}
