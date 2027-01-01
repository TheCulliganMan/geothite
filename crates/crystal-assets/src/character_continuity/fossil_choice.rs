//! Route 1's first specimen offer, shared by fresh and already compiled packs.
use anyhow::{Context, Result, ensure};

use crate::MapModule;
use crate::runtime_script_authoring::{choice, command as c, put, scene_text};

const HUNTER: &str = "MnFossilBluff";
const MENU: &str = "MnFossilMenu";

pub(crate) fn install(room: &mut MapModule) -> Result<()> {
    scene_text(room, "MnFossilOfferText")?;
    if room.scripts.contains_key(MENU) {
        return Ok(());
    }

    let entry = if let Some(original) = room.scripts.get_mut(HUNTER) {
        // A save can own a page or prompt in the middle of the old offer.
        // Redirect only new conversations, keeping its command offsets and
        // original page text available to finish those checkpoints.
        let first = original
            .as_array_mut()
            .and_then(|rows| rows.first_mut())
            .context("Route 1 fossil hunter")?;
        ensure!(
            *first == c("faceplayer", &[]),
            "unexpected fossil hunter entry"
        );
        *first = c("sjump", &["MnFossilOffer"]);
        scene_text(room, "MnFossilSlabText")?;
        "MnFossilOffer"
    } else {
        HUNTER
    };
    put(
        room,
        entry,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &["EVENT_MN_FOSSIL_CHOSEN"]),
            c("iftrue", &["MnFossilExchange"]),
            c("opentext", &[]),
            c("sjump", &[MENU]),
        ],
    )?;
    choice(
        room,
        MENU,
        "MnFossilOfferText",
        &[("SPIRE", "MnFossilTakeSpire"), ("LENS", "MnFossilTakeLens")],
        "MnFossilClose",
    )?;
    put(
        room,
        "MnFossilTakeSpire",
        vec![
            c("giveitem", &["SPIRE_FOSSIL", "1"]),
            c("iffalse", &["MnFossilBagFull"]),
            c("sjump", &["MnFossilChoiceDone"]),
        ],
    )?;
    put(
        room,
        "MnFossilTakeLens",
        vec![
            c("giveitem", &["LENS_FOSSIL", "1"]),
            c("iffalse", &["MnFossilBagFull"]),
            c("setevent", &["EVENT_MN_FOSSIL_CHOSE_LENS"]),
            c("sjump", &["MnFossilChoiceDone"]),
        ],
    )
}
