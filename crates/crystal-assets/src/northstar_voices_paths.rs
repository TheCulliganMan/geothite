//! Route discoveries that work from the visible clues in any order.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, northstar_rival_arc, northstar_story_revision};

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut gallery = northstar_rival_arc::map(pack, "MnDriftlessLampGallery")?;
    light_field_kit(&mut gallery)?;
    northstar_story_revision::publish(pack, gallery)?;

    let mut mire = northstar_rival_arc::map(pack, "MnR08C00R00")?;
    follow_tracks(&mut mire)?;
    northstar_story_revision::publish(pack, mire)?;

    let mut field = northstar_rival_arc::map(pack, "MnFieldMargin")?;
    let mut road = northstar_rival_arc::map(pack, "MnR16C01R00")?;
    investigate_furrows(&mut field, &mut road)?;
    northstar_story_revision::publish(pack, field)?;
    northstar_story_revision::publish(pack, road)
}

fn script<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing path script {label}"))
}

// The fossil can point out the kit, but reading it is optional. Keep the
// original collected check, inventory failure, receipt and disappearance.
fn light_field_kit(room: &mut MapModule) -> Result<()> {
    let objects = script(room, "MnLampObjects")?;
    ensure!(
        objects.starts_with(&[
            command("checkevent", &["EVENT_MN_LAMP_GALLERY_CACHE"]),
            command("iftrue", &["MnLampHide"]),
            command("checkevent", &["EVENT_MN_LAMP_GALLERY_READ"]),
            command("iffalse", &["MnLampHide"]),
            command("appear", &["MN_LAMP_GALLERY_CACHE"]),
        ]),
        "expected the fossil to control field kit visibility"
    );
    objects.drain(2..4);
    let kit = script(room, "MN_LAMP_GALLERY_CACHE")?;
    ensure!(
        kit.starts_with(&[
            command("checkevent", &["EVENT_MN_LAMP_GALLERY_CACHE"]),
            command("iftrue", &["MnLampCacheEnd"]),
            command("checkevent", &["EVENT_MN_LAMP_GALLERY_READ"]),
            command("iffalse", &["MnLampTooDark"]),
        ]),
        "expected the fossil check before opening the kit"
    );
    kit[2] = command("checkflag", &["STATUSFLAGS_FLASH"]);
    Ok(())
}

// Either version of the walker's directions and each individual track
// lead to the same one-time reveal. The optional battle stays separate.
fn follow_tracks(room: &mut MapModule) -> Result<()> {
    let reveal = script(room, "MnAncientCheckTracks")?;
    ensure!(
        reveal.starts_with(&[
            command("checkevent", &["EVENT_MN_ANCIENT_MIRE_TRACKS_READ"]),
            command("iftrue", &["MnAncientEnd"]),
            command("checkevent", &["EVENT_MN_ANCIENT_MIRE_TIMBER"]),
            command("iffalse", &["MnAncientEnd"]),
            command("checkevent", &["EVENT_MN_ANCIENT_MIRE_FOOTPRINT"]),
            command("iffalse", &["MnAncientEnd"]),
            command("checkevent", &["EVENT_MN_ANCIENT_MIRE_MOSS"]),
            command("iffalse", &["MnAncientEnd"]),
        ]),
        "expected the mire's three track checks"
    );
    reveal.drain(2..8);
    for (branch, text) in [
        ("MN_R08_BIRCH_WALKER", "MnDiscoveryR08ClueText"),
        ("MnDiscoveryR08After", "MN_R08_BIRCH_WALKERText"),
    ] {
        let walker = script(room, branch)?;
        ensure!(
            walker.last() == Some(&command("jumptextfaceplayer", &[text])),
            "unexpected walker directions in {branch}"
        );
        walker.pop();
        walker.extend([
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("writetext", &[text]),
            command("waitbutton", &[]),
            command("closetext", &[]),
            command("sjump", &["MnAncientCheckTracks"]),
        ]);
    }
    Ok(())
}

// Let the player see the grit move while watching the grooves. The caretaker
// still needs the soil, edge, grooves and boundary, even if the boundary was
// the first thing the player examined.
fn investigate_furrows(field: &mut MapModule, road: &mut MapModule) -> Result<()> {
    let grooves = script(field, "MnKensigardGroovesFirst")?;
    ensure!(
        grooves.ends_with(&[
            command("setevent", &["EVENT_MN_KENSIGARD_GROOVES_FIRST_READ"]),
            command("end", &[]),
        ]),
        "expected first groove observation"
    );
    grooves.pop();
    grooves.extend([
        command("setevent", &["EVENT_MN_KENSIGARD_GROOVES_REVISIT_READY"]),
        command("sjump", &["MnKensigardGroovesChanged"]),
    ]);
    let boundary = script(field, "MnKensigardBoundary")?;
    ensure!(
        boundary.starts_with(&[
            command(
                "checkevent",
                &["EVENT_MN_KENSIGARD_DIRECTIONS_ACKNOWLEDGED"]
            ),
            command("iffalse", &["MnKensigardEarly"]),
        ]),
        "expected the caretaker's directions before reading the boundary"
    );
    boundary.drain(..2);
    let caretaker = script(road, "MnKensigardCaretaker")?;
    ensure!(
        caretaker.starts_with(&[
            command("faceplayer", &[]),
            command("checkevent", &["EVENT_MN_KENSIGARD_NOTICE_CORRECTED"]),
            command("iftrue", &["MnKensigardCaretakerAfter"]),
            command("checkevent", &["EVENT_MN_KENSIGARD_BOUNDARY_LOCATED"]),
            command("iftrue", &["MnKensigardReport"]),
            command("checkevent", &["EVENT_MN_KENSIGARD_CARETAKER_READ"]),
            command("iffalse", &["MnKensigardCaretakerWaiting"]),
            command("checkevent", &["EVENT_MN_KENSIGARD_SOIL_READ"]),
            command("iffalse", &["MnKensigardCaretakerWaiting"]),
            command("checkevent", &["EVENT_MN_KENSIGARD_BURIED_EDGE_READ"]),
            command("iffalse", &["MnKensigardCaretakerWaiting"]),
            command("checkevent", &["EVENT_MN_KENSIGARD_CHANGING_GROOVES_READ"]),
            command("iffalse", &["MnKensigardCaretakerWaiting"]),
        ]),
        "expected the original boundary and caretaker checks"
    );
    // The first conversation can be the report. Check the earlier evidence
    // before admitting that report, instead of gating it on prior dialogue.
    caretaker.drain(5..7);
    caretaker[3..11].rotate_left(2);
    Ok(())
}
