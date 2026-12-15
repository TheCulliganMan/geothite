//! Six optional observations. Jo responds to each discovery once, in any order.

use anyhow::{Context, Result, ensure};

use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{put, script};
use crate::{CompiledGamePack, northstar_lair_authoring};

pub(super) const ROOMS: [(&str, &str); 6] = [
    ("MnIceCargoBasement", "Cargo"),
    ("MnIceOperations", "Operations"),
    ("MnIceRecords", "Records"),
    ("MnIceMaintenance", "Maintenance"),
    ("MnIceTransfer", "Transfer"),
    ("MnIceRelayFloor", "Relay"),
];
pub(super) const SHARED: &str = "EVENT_MN_ICE_CLUES_SHARED";
pub(super) const HOME: &str = "MnMinneapolisDispatcherHouse";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    northstar_lair_authoring::flag(pack, SHARED)?;
    let mut listen = vec![c("checkevent", &[SHARED]), c("iftrue", &["MnJoResume"])];
    let mut finish = Vec::new();
    for (id, place) in ROOMS {
        let suffix = place.to_ascii_uppercase();
        let found = format!("EVENT_MN_ICE_CLUE_{suffix}");
        let told = format!("EVENT_MN_ICE_TOLD_{suffix}");
        northstar_lair_authoring::flag(pack, &found)?;
        northstar_lair_authoring::flag(pack, &told)?;
        let room = pack.data.maps.get_mut(id).context(id)?;
        let label = format!("MnIceEvidence{place}");
        let text = format!("{label}Text");
        let inspect = script(room, &label)?;
        ensure!(
            *inspect == [c("jumptext", &[&text])],
            "unexpected inspection {label}"
        );
        *inspect = vec![
            c("opentext", &[]),
            c("writetext", &[&text]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[&found]),
            c("end", &[]),
        ];
        // Each call returns to the loop, including a clue already discussed.
        let home = pack.data.maps.get_mut(HOME).context(HOME)?;
        let reply = format!("MnJo{place}");
        listen.push(c("scall", &[&reply]));
        put(
            home,
            &reply,
            vec![
                c("checkevent", &[&found]),
                c("iffalse", &["MnJoNext"]),
                c("checkevent", &[&told]),
                c("iftrue", &["MnJoNext"]),
                c("opentext", &[]),
                c("writetext", &[&format!("{reply}Text")]),
                c("waitbutton", &[]),
                c("closetext", &[]),
                c("setevent", &[&told]),
                c("end", &[]),
            ],
        )?;
        finish.extend([c("checkevent", &[&told]), c("iffalse", &["MnJoResume"])]);
    }
    let home = pack.data.maps.get_mut(HOME).context(HOME)?;
    listen.extend(finish);
    listen.extend([
        c("opentext", &[]),
        c("writetext", &["MnJoCallsText"]),
        c("waitbutton", &[]),
        c("closetext", &[]),
        c("setevent", &[SHARED]),
        c("sjump", &["MnJoResume"]),
    ]);
    put(home, "MnJoNext", vec![c("end", &[])])?;
    put(home, "MnJoListen", listen)?;
    // Retain the pre-rescue branch, sketch handoff and all later tape choices.
    let partner = script(home, "MN_MP_DISPATCHER_PARTNER")?;
    ensure!(partner.starts_with(&[
        c("checkevent", &["EVENT_MN_ICE_CAPTIVE_RESCUED"]),
        c("iffalse", &["MnSurveyJoWaiting"]),
        c("checkevent", &["EVENT_MN_DISPATCH_NOTE"]),
    ]));
    let resume = partner.split_off(2);
    partner.extend([c("faceplayer", &[]), c("sjump", &["MnJoListen"])]);
    put(home, "MnJoResume", resume)
}
