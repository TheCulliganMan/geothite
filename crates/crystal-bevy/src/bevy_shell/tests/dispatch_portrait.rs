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
        "MnNICEBreakerText",
        "MnNICEBreakerDoneText",
        "MnNICEBreakerAfterText",
    ] {
        let (place, tile) = if label.starts_with("MnNICEBreaker") {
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
