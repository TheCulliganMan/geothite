//! Reserve unchosen starter adoptions for the return from Ely.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::ely_league_scripts::CHAMPION;
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_current, northstar_story_revision};

const WINONA: &str = "MnWinonaFieldStation";
const MARAIS: &str = "MnGrandMaraisFieldStation";

/// Keeps the original choice, research receipts and outstanding supplies intact.
///
/// # Errors
/// Returns an error for missing stations, unexpected adoption scripts or invalid dialogue.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    for id in [WINONA, MARAIS] {
        let mut room = pack.data.maps.get(id).context(id)?.clone();
        northstar_current::dialogue(&mut room, &story["postgame_starter_dialogue"])?;
        if id == WINONA {
            winona(&mut room)?;
        } else {
            grand_marais(&mut room)?;
        }
        northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn winona(room: &mut MapModule) -> Result<()> {
    // The aide has already handled supplies and Pokédex rewards. Keep the
    // clinic directions until delivery, then gate the menu and single offers.
    let entry = northstar_current::script(room, "MnEarlyPartners")?;
    let delivery = [
        command("checkevent", &["EVENT_MN_DELIVERED_ROCHESTER_PARCEL"]),
        command("iffalse", &["MnEarlyPartnerWait"]),
    ];
    ensure!(
        entry.starts_with(&delivery)
            && entry.last() == Some(&command("sjump", &["MnEarlyPartnerPOUCHID"])),
        "unexpected Winona research choices"
    );
    let at = delivery.len();
    entry.splice(
        at..at,
        [
            command("checkevent", &[CHAMPION]),
            command("iffalse", &["MnResearchAwaitTitle"]),
        ],
    );
    northstar_current::put(
        room,
        "MnResearchAwaitTitle",
        vec![command("jumptext", &["MnResearchAwaitTitleText"])],
    )
}

fn grand_marais(room: &mut MapModule) -> Result<()> {
    // The lighthouse part is handed out before this script. Return visits
    // from players who already took Birchit must still honor their receipts.
    let entry = northstar_current::script(room, "MnRewardMachinePartOriginal")?;
    let receipts = [
        command("checkevent", &["EVENT_MN_MARAIS_SUPPLIES_OPEN"]),
        command("iftrue", &["MnMaraisSupplyReturn"]),
        command("checkevent", &["EVENT_MN_GRAND_MARAIS_STARTER"]),
        command("iftrue", &["MnGrandMaraisWelcomeAfter"]),
    ];
    ensure!(
        entry.starts_with(&receipts)
            && entry.get(receipts.len())
                == Some(&command("checkevent", &["EVENT_MN_GRAND_MARAIS_SIGNAL"])),
        "unexpected Grand Marais partner offer"
    );
    // Both versions of Gale's invitation share this entrance. The original
    // choice flag identifies Birchit even after evolution or a PC deposit.
    let invitation = entry.split_off(receipts.len());
    entry.extend([
        command("checkevent", &[CHAMPION]),
        command("iftrue", &["MnMaraisInviteBirchit"]),
        command("checkevent", &["EVENT_MN_WINONA_TOTODILE"]),
        command("iftrue", &["MnMaraisInviteBirchit"]),
        command("checkevent", &["EVENT_MN_GRAND_MARAIS_SIGNAL"]),
        command("iffalse", &["MnGrandMaraisWelcomeAfter"]),
        command("jumptextfaceplayer", &["MnMaraisWatchText"]),
    ]);
    northstar_current::put(room, "MnMaraisInviteBirchit", invitation)
}
