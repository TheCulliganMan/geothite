//! Place the volunteer in the field alongside the scripted rescue actors.
//! The temporary sprite belongs to the renderer, so it cannot block a crew
//! member's path, become a talk target or survive in a save.

pub(super) mod ascent;
#[cfg(feature = "voxel-view")]
pub(super) mod signal;

use std::sync::Arc;

use crystal_core::map::ObjectEvent;
use crystal_core::world::map::TilePosition;
use crystal_runtime::RuntimeShellSnapshot;

use super::{BevyRuntimeShell, visible_pokemon_is_shiny};

struct Pose {
    x: u16,
    y: u16,
    facing: &'static str,
}

const IVER: &str = "MN_RESCUE_IVER";

pub(super) fn stages_partner(snapshot: &RuntimeShellSnapshot) -> bool {
    snapshot.ui.text_window_open && pose(snapshot).is_some()
}

fn pose(snapshot: &RuntimeShellSnapshot) -> Option<Pose> {
    let text = snapshot.ui.text.as_ref()?.label.as_str();
    let helping = |prefix: &str| {
        text.strip_prefix(prefix).is_some_and(|suffix| {
            !matches!(suffix, "AskText" | "ChooseText" | "RestText" | "AloneText")
        })
    };
    // Keep the helper in the shot for the response, but only when this
    // scene actually earned the partner flag. Leave the exit lane clear.
    let flags = &snapshot.progression.active_event_flags;
    let player = snapshot.overworld.tile;
    let (x, y, facing) = match snapshot.overworld.map_name.as_str() {
        "MnMinneapolisDispatchOffice"
            if helping("MnAssistCell")
                || (text == "MnMPCellReleaseText" && flags.contains("EVENT_MN_PARTNER_CELL")) =>
        {
            (
                11,
                if player.y == 7 { 6 } else { 7 },
                "SPRITEMOVEDATA_STANDING_RIGHT",
            )
        }
        "MnIronDrillCore"
            if helping("MnAssistLadder")
                || (matches!(text, "MnFinnLadderText" | "MnNDrillPowerDoneText")
                    && flags.contains("EVENT_MN_PARTNER_LADDER")) =>
        {
            let facing = if text == "MnNDrillPowerDoneText" {
                "SPRITEMOVEDATA_STANDING_RIGHT"
            } else {
                "SPRITEMOVEDATA_STANDING_DOWN"
            };
            (16, 9, facing)
        }
        "MnBoundaryIntake"
            if helping("MnAssistRope")
                || (text.starts_with("MnLife") && flags.contains("EVENT_MN_PARTNER_ROPE")) =>
        {
            (12, 15, "SPRITEMOVEDATA_STANDING_LEFT")
        }
        "MnLakeItasca"
            if helping("MnAssistBank")
                || (text == "MnSurveyBankText" && flags.contains("EVENT_MN_PARTNER_BANK")) =>
        {
            // Both gauges are readable. The water east of the second one
            // starts at x=22. The strip between them is dry on both banks.
            let x = if player.x >= 21 { 21 } else { 20 };
            if player.y == 22 {
                (x, 20, "SPRITEMOVEDATA_STANDING_DOWN")
            } else {
                (x, 22, "SPRITEMOVEDATA_STANDING_UP")
            }
        }
        _ => return None,
    };
    Some(Pose { x, y, facing })
}

// Follow the three landings in Ivy's dialogue. The whistle and boot branches
// both end at the same step before Finn takes Iver's weight on the landing.
fn iver(snapshot: &RuntimeShellSnapshot, page: usize) -> Option<Pose> {
    if snapshot.overworld.map_name != "MnBoundaryIntake" {
        return None;
    }
    let y = match snapshot.ui.text.as_ref()?.label.as_str() {
        "MnLifeHelpText" | "MnLifeHaulText" if page > 0 => 16,
        label if label.starts_with("MnLife") || label.starts_with("MnAssistRope") => 17,
        "MnBlueStairsNamesText" | "MnBlueStairsNumbersText" => 16,
        "MnArcIntakeCrewText" if page < 2 => 16,
        "MnArcIntakeCrewText"
        | "MnCrewRopeText"
        | "MnCrewLadderText"
        | "MnArcIntakeReedExitText"
        | "MnArcIntakeDoneText" => 15,
        _ => return None,
    };
    let facing = if y == 15 {
        "SPRITEMOVEDATA_STANDING_RIGHT"
    } else {
        "SPRITEMOVEDATA_STANDING_UP"
    };
    Some(Pose { x: 10, y, facing })
}

/// Append to the same view used for classic sprites and regional models.
/// Return the sprite index only if it needs the alternate palette.
pub(super) fn stage(
    view: &mut Arc<RuntimeShellSnapshot>,
    shell: &BevyRuntimeShell,
) -> Option<usize> {
    if !view.ui.text_window_open || view.battle.is_some() {
        return None;
    }
    let page = shell
        .field_text_reveal
        .as_ref()
        .map_or(0, |reveal| reveal.page_index);
    let slot = shell.shell.session().overworld().objects.len();
    if let Some(worker) = iver(view, page) {
        place(view, slot, worker, IVER.into(), "SPRITE_SAILOR".into());
    }
    let pose = pose(view)?;
    // Earlier packs never set a slot and use the first fit partner.
    let selected = shell
        .shell
        .session()
        .state()
        .script_runtime
        .variables
        .get("VAR_MN_HELP_SLOT")
        .and_then(|s| s.parse::<usize>().ok());
    let partner = &view
        .party
        .slots
        .iter()
        .find(|slot| {
            selected.is_none_or(|index| slot.index == index)
                && !slot.pokemon.is_egg
                && slot.pokemon.hp > 0
        })?
        .pokemon;
    let species = &partner.species.id;
    if !shell
        .runtime
        .data()
        .minnesota_dex_members()
        .any(|id| id == species)
    {
        return None;
    }
    let shiny = visible_pokemon_is_shiny(partner);
    let id = view
        .ui
        .text
        .as_ref()
        .map(|message| message.label.as_str())
        .filter(|label| label.starts_with("MnAssist"))
        .unwrap_or("MN_RESCUE_PARTNER")
        .to_owned();
    let sprite = species.clone();
    let index = place(view, slot + 1, pose, id, sprite)?;
    shiny.then_some(index)
}

fn place(
    view: &mut Arc<RuntimeShellSnapshot>,
    slot: usize,
    pose: Pose,
    id: String,
    sprite: String,
) -> Option<usize> {
    let tile = TilePosition::new(pose.x as i16, pose.y as i16);
    if view.overworld.tile == tile
        || view
            .visible_object_runtime_tiles
            .values()
            .any(|t| *t == tile)
    {
        return None;
    }
    let actor = ObjectEvent {
        sprite,
        sprite_has_facings: true,
        x: pose.x,
        y: pose.y,
        spritemovedata: pose.facing.into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: "-1".into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(id),
        sightline_direction_override: None,
    };
    let view = Arc::make_mut(view);
    let index = view.visible_objects.len();
    view.visible_object_slots.push(slot);
    view.visible_objects.push(actor);
    Some(index)
}
