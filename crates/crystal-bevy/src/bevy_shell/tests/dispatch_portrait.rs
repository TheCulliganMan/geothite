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
        let actual=pages.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        let required:&[&str]=match label {
            "MnNICECaptainOfferText"=>&["Anyone who might warn the shore goes on my list", "Take his key, REED"],
            "MnMPICEWonText"=>&["Freight is gone", "ELLIS stays locked", "east wall"],
            _=>&[],
        };
        for phrase in required {assert!(actual.contains(phrase),"{label}: actual native portrait transcript missing {phrase:?}: {actual}");}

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
            Some(northstar_field::Look::Pickup(prop)) => format!("{},,", prop.source()),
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

/// One actual trainer greeting at a time, not a campaign run. The renderer
/// must resolve the displayed speaking actor to the exact installed trainer.
#[test]
#[ignore = "requires current verified archive in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_generic_trainer_talking_portrait_uses_bound_native_pose() -> Result<()> {
    use crystal_core::{input::GameButton, world::map::Direction};
    let (root, runtime) = winona::load();
    let mut bound = std::collections::BTreeSet::new();
    let mut all = std::collections::BTreeSet::new();
    for room in runtime
        .data()
        .maps
        .values()
        .filter(|room| room.id.starts_with("Mn"))
    {
        for request in room
            .trainer_scripts
            .values()
            .filter(|request| !request.seen_text.is_empty())
        {
            all.insert(&request.trainer_id);
            if runtime
                .trainer_portrait(&request.trainer_id, &request.trainer_class)
                .starts_with("mn_")
            {
                bound.insert(&request.trainer_id);
            }
        }
    }
    assert!(
        all.len() > 100 && bound.len() * 100 / all.len() >= 90,
        "native conversation art coverage {}/{}",
        bound.len(),
        all.len()
    );
    let researchers = [
        ("MN_R03_T11", "mn_var_fossil_researcher"),
        ("MN_R11_T14", "mn_var_fossil_researcher_copper"),
        ("MN_R14_T06", "mn_var_fossil_researcher_silver"),
        ("MN_R19_T04", "mn_var_fossil_researcher"),
        ("MN_RIVER_FUN_LOWER_BEAU", "mn_var_fossil_researcher_copper"),
        ("MN_RIVER_FUN_UPSTREAM_KIP", "mn_var_fossil_researcher_silver"),
    ];
    for (id, expected) in researchers {
        let trainer = &runtime.data().trainers.trainers[id];
        assert_eq!(trainer.trainer_class, "MN_VAR_FOSSIL_RESEARCHER");
        assert_eq!(runtime.trainer_portrait(id, &trainer.trainer_class), expected);
        let actual = runtime.data().maps.values().flat_map(|m| &m.objects)
            .find(|o| o.script == id || o.object_identifier.as_deref() == Some(id))
            .context("actual researcher actor")?;
        assert_eq!(actual.sprite, format!("SPRITE_{}", expected.to_ascii_uppercase()));
    }
    for id in ["MN_R01_T01", "MN_R05_T03", "MN_R18_T01", "MN_R11_T14", "MN_R14_T06", "MN_RIVER_FUN_LOWER_BEAU", "MN_RIVER_FUN_UPSTREAM_KIP"] {
        let (name, room, object) = runtime
            .data()
            .maps
            .iter()
            .find_map(|(name, room)| {
                let actor = room.objects.iter().find(|actor| actor.script == id)?;
                Some((name, room, actor))
            })
            .context("installed trainer")?;
        let (x, y) = (object.x as i16, object.y as i16);
        let (at, direction) = [
            ((x, y + 1), Direction::Up),
            ((x - 1, y), Direction::Right),
            ((x + 1, y), Direction::Left),
            ((x, y - 1), Direction::Down),
        ]
        .into_iter()
        .find(|(at, _)| {
            interior_life::collision(&runtime, room, *at) == Some("FLOOR")
                && !room.objects.iter().any(|o| (o.x as i16, o.y as i16) == *at)
                && !room
                    .events
                    .warps
                    .iter()
                    .any(|w| (w.x as i16, w.y as i16) == *at)
                && !room
                    .events
                    .coord_events
                    .iter()
                    .any(|e| (e.x as i16, e.y as i16) == *at)
        })
        .context("ordinary floor approach")?;
        let mut c = interior_life::fixture(&root, &runtime, name, at);
        c.shell
            .shell
            .session_mut()
            .overworld_mut()
            .set_player_facing(direction);
        crate::bevy_shell::mark_runtime_snapshot_dirty(&mut c.shell);
        c.press(GameButton::A)?;
        let mut matched = None;
        for _ in 0..180 {
            let snapshot = c.snapshot()?;
            if let Some(Illustration::Trainer(index, _, _)) =
                Illustration::visible(&snapshot, &c.shell)
            {
                assert_eq!(snapshot.trainers[index].trainer_id, id);
                matched = Some(snapshot);
                break;
            }
            c.wait_frames(1)?;
        }
        let snapshot = matched.context("ordinary native speech must select the bound trainer")?;
        let pages = visible_field_dialog_pages(&snapshot, &c.shell).context("trainer greeting")?;
        c.shell.field_text_reveal = Some(VisibleFieldTextReveal {
            text: pages.join("\u{1e}"),
            page_index: 0,
            visible_chars: pages[0].chars().count(),
            frames_until_next_char: 0,
        });
        let mut images = Assets::<Image>::default();
        let mut cache = RenderedTilesetArt {
            selected_window_frame_id: 1,
            ..Default::default()
        };
        cache.northstar_windows.active = true;
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        spawn_scene_dialog(
            &mut Commands::new(&mut queue, &world),
            &snapshot,
            &c.shell,
            &mut cache,
            &c.shell.asset_root,
            &mut images,
        )?;
        queue.apply(&mut world);
        let (_, _, sprite, _) = cache.northstar_windows.trainer_talk[0]
            .as_ref()
            .context("native art was not drawn")?;
        let texture = images
            .get(&sprite.image)
            .context("joined portrait texture")?;
        assert_eq!(
            texture.height(),
            74,
            "speaker plaque must fit above the field text box"
        );
        assert!((62..=132).contains(&texture.width()));
        assert_eq!(
            world
                .query::<&Illustration>()
                .iter(&world)
                .filter(|subject| matches!(subject, Illustration::Trainer(..)))
                .count(),
            1,
            "portrait and nameplate must be one native illustration, not two floating elements"
        );
        if let Some(out) = std::env::var_os("MN_LEAGUE_RENDER_DIR") {
            let out = PathBuf::from(out);
            std::fs::create_dir_all(&out)?;
            render_pc_audit_canvas(&mut world, &images, id)
                .save(out.join(format!("talk-{id}.png")))?;
        }
        // Closing the actual box, or opening a system notice, removes the
        // speaker immediately; no stale portrait follows the next scene.
        let mut closed = snapshot.clone();
        closed.ui.text_window_open = false;
        c.shell.field_notice = None;
        assert!(Illustration::visible(&closed, &c.shell).is_none());
        c.shell.pending_trainer_intro = None;
        c.shell.field_notice = Some("The bag is full.".into());
        assert!(Illustration::visible(&closed, &c.shell).is_none());
    }
    eprintln!(
        "Bound ordinary trainer speakers: {}/{}",
        bound.len(),
        all.len()
    );
    Ok(())
}
