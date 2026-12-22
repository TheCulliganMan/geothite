//! Resolve each dispatch cue from a stationary map snapshot.
use std::path::PathBuf;

use anyhow::{Context, Result};
use bevy::ecs::world::CommandQueue;
use bevy::prelude::{Assets, Commands, Image, World};

use super::super::{interior_life, render_pc_audit_canvas, winona};
use crate::bevy_shell::{
    RenderedTilesetArt, VisibleFieldTextReveal, northstar_cast::Illustration, spawn_scene_dialog,
    visible_field_dialog_pages,
};

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK and MN_LEAGUE_RENDER_DIR"]
fn dispatch_recruitment_and_breaker_pages() -> Result<()> {
    let out = PathBuf::from(std::env::var("MN_LEAGUE_RENDER_DIR")?);
    std::fs::create_dir_all(&out)?;
    let (root, runtime) = winona::load();
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt {
        selected_window_frame_id: 1,
        ..Default::default()
    };
    cache.northstar_windows.active = true;
    let mut transcript = String::new();
    for label in [
        "MN_MP_DISPATCH_SIGNText",
        "MN_MP_PARK_WITNESSText",
        "MnNICECaptainOfferText",
        "MnSurveyLatePostText",
        "MnNICEReedQuestionText",
        "MnNICEEllisObjectsText",
        "MnSurveyEarlyLineText",
        "MnNICECaptainAnswerText",
        "MnNICEReedAcceptText",
        "MnNICECaptainBadgeText",
        "MnNICEReedPlayerText",
        "MnSurveyLateReedText",
        "MnNICEEllisCallText",
        "MnMPICESeenText",
        "MnMPICEWonText",
        "MnMPICEAfterText",
        "MnNICEPowerLockedText",
        "MnMPCellReadyText",
        "MnMPCellReleaseText",
        "MnFlowEllisAtDeskText",
        "MnNICEReedSeenText",
        "MnNICEHoldingDoneText",
        "MnNICEBreakerText",
        "MnNICEBreakerDoneText",
        "MnNICEBreakerAfterText",
    ] {
        let (place, tile) = if label.starts_with("MN_MP_") {
            ("MnMinneapolis", (25, 34))
        } else if matches!(label, "MnNICEReedSeenText" | "MnNICEHoldingDoneText") {
            ("MnIceRelayFloor", (21, 5))
        } else if label.starts_with("MnNICEBreaker") {
            ("MnIceCargoBasement", (24, 17))
        } else {
            ("MnMinneapolisDispatchOffice", (11, 8))
        };
        let mut shell = interior_life::fixture(&root, &runtime, place, tile).shell;
        let mut snapshot = shell.shell.presentation_snapshot()?;
        snapshot.ui.text_window_open = true;
        snapshot.ui.text = Some(shell.shell.text_snapshot(label)?);
        let pages = visible_field_dialog_pages(&snapshot, &shell).context("dispatch pages")?;
        transcript.push_str(&format!("{label}\n{}\n\n", pages.join("\n---\n")));
        for (page_index, page) in pages.iter().enumerate() {
            shell.field_text_reveal = Some(VisibleFieldTextReveal {
                text: pages.join("\u{1e}"),
                page_index,
                visible_chars: page.chars().count(),
                frames_until_next_char: 0,
            });
            let mut world = World::new();
            let mut queue = CommandQueue::default();
            spawn_scene_dialog(
                &mut Commands::new(&mut queue, &world),
                &snapshot,
                &shell,
                &mut cache,
                &shell.asset_root,
                &mut images,
            )?;
            queue.apply(&mut world);
            if page_index == 0 && label == "MnNICECaptainOfferText" {
                assert!(matches!(
                    Illustration::visible(&snapshot, &shell),
                    Some(Illustration::Visitor("VOSS", ..))
                ));
            }
            let frame = render_pc_audit_canvas(&mut world, &images, label);
            frame.save(out.join(format!("{label}-{page_index}.png")))?;
        }
    }
    std::fs::write(out.join("native-transcript.txt"), transcript)?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK and MN_LEAGUE_RENDER_DIR"]
fn dispatch_street_cast_and_lake_fisher() -> Result<()> {
    use crate::bevy_shell::{
        northstar_field, northstar_models, resolve_visible_object_sprite_asset_id,
    };
    use image::{RgbaImage, imageops};

    let out = PathBuf::from(std::env::var("MN_LEAGUE_RENDER_DIR")?);
    std::fs::create_dir_all(&out)?;
    let (root, runtime) = winona::load();
    let map = "MnMinneapolis";
    let room = &runtime.data().maps[map];
    let mut shell = interior_life::fixture(&root, &runtime, map, (13, 36)).shell;
    // The pack parent is only the bootstrap path. Use the same verified
    // sprite bank as the field renderer after shell initialization.
    let root = shell.asset_root.clone();
    let mut s = shell.shell.presentation_snapshot()?;
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    cache.northstar_windows.active = true;
    let mut inventory = String::from("script,x,y,sprite,palette,source,field,skin,coat\n");
    let mut prompts = std::collections::BTreeSet::new();
    let mut fisher = RgbaImage::new(64, 32);
    let mut night = RgbaImage::new(64, 32);
    for actor in &room.objects {
        let id = actor.script.as_str();
        let bitmap = resolve_visible_object_sprite_asset_id(
            &root,
            &actor.sprite,
            &s.script_events.variable_sprites,
            &s.presentation.menu_icons,
        );
        let field = northstar_models::field(
            &runtime,
            map,
            actor,
            &actor.sprite,
            &bitmap,
            &s.script_events.variable_sprites,
            &s.presentation.menu_icons,
        );
        let look = northstar_field::Look::for_actor(field.design, actor, map, &s.trainer);
        let detail = match look {
            Some(northstar_field::Look::Person { design, .. }) => {
                format!("{},{:06x},{:06x}", design.source, design.skin, design.top)
            }
            Some(northstar_field::Look::Pickup) => "pickup,,".into(),
            _ => "pack,,".into(),
        };
        inventory.push_str(&format!(
            "{id},{},{},{},{},{},{detail}\n",
            actor.x, actor.y, actor.sprite, actor.pal, field.model
        ));
        if id.starts_with("MN_EXTRA_MPLS_CYCLE_") {
            assert_eq!(actor.radius, 0);
            let ask = &room.scripts[&format!("MnCityAsk_{id}")];
            assert_eq!(ask[3]["command"], "yesorno");
            let label = ask[2]["args"][0].as_str().context("invitation")?;
            s.ui.text_window_open = true;
            s.ui.text = Some(shell.shell.text_snapshot(label)?);
            let prompt = visible_field_dialog_pages(&s, &shell)
                .context("question")?
                .join(" ");
            assert!(prompts.insert(prompt));
        }
        if id != "MN_MP_LAKE_FISHER" {
            continue;
        }
        for (time, sheet) in [("day", &mut fisher), ("night", &mut night)] {
            let art = northstar_field::art(
                &mut cache,
                &root,
                &bitmap,
                look,
                actor.pal,
                time,
                &mut images,
            )
            .context("lake fisher art")?;
            for (index, direction) in [
                &art.views.down,
                &art.views.up,
                &art.views.left,
                &art.views.right,
            ]
            .into_iter()
            .enumerate()
            {
                for (row, step) in [false, true].into_iter().enumerate() {
                    let pixels = super::pixels(&images, &direction.frame(step));
                    imageops::replace(sheet, &pixels, 16 * index as i64, 16 * row as i64);
                }
            }
        }
    }
    std::fs::write(out.join("street-cast.csv"), inventory)?;
    assert_eq!(prompts.len(), 18);
    fisher.save(out.join("fisher.png"))?;
    night.save(out.join("fisher-night.png"))?;
    assert_eq!(
        night, fisher,
        "same field kit before environmental lighting"
    );
    imageops::resize(&fisher, 512, 256, imageops::FilterType::Nearest)
        .save(out.join("fisher-8x.png"))?;
    for label in [
        "MN_MP_LAKE_FISHERText",
        "MN_MP_LAKE_FISHERJourneyAftermathText",
    ] {
        s.ui.text_window_open = true;
        s.ui.text = Some(shell.shell.text_snapshot(label)?);
        let pages = visible_field_dialog_pages(&s, &shell).context("lake fisher")?;
        for (page_index, page) in pages.iter().enumerate() {
            shell.field_text_reveal = Some(VisibleFieldTextReveal {
                text: pages.join("\u{1e}"),
                page_index,
                visible_chars: page.chars().count(),
                frames_until_next_char: 0,
            });
            let mut world = World::new();
            let mut queue = CommandQueue::default();
            spawn_scene_dialog(
                &mut Commands::new(&mut queue, &world),
                &s,
                &shell,
                &mut cache,
                &root,
                &mut images,
            )?;
            queue.apply(&mut world);
            render_pc_audit_canvas(&mut world, &images, label)
                .save(out.join(format!("{label}-{page_index}.png")))?;
        }
    }
    Ok(())
}
