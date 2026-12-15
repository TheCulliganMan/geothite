//! Keep the geography open. Older checkpoints can have a signed report
//! without Ellis, or a completed intake before a visit to Union Depot.

use anyhow::{Context, Result, ensure};

use super::{DATE, REED, RESCUED, RESTORED, SKETCH};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{put, script};
use crate::{CompiledGamePack, MapModule};

const JOINED: &str = "EVENT_MN_REED_JOINED_ICE";
const DELIVERED: &str = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL";
const MINE: &str = "EVENT_MN_REED_MINE_DEFEATED";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let maps = &mut pack.data.maps;
    clinic(maps.get_mut("MnRochesterPokecenter1F").context("Ivy")?)?;
    dispatch(
        maps.get_mut("MnMinneapolisDispatchOffice")
            .context("Ellis's cell")?,
    )?;
    let relay = maps.get_mut("MnIceRelayFloor").context("cell lock relay")?;
    conditional_page(
        relay,
        &["MN_NICE_RELAY_REED"],
        "MnNICEReedSeenText",
        MINE,
        "MnSurveyReedAgain",
        "iftrue",
    )?;
    let depot = maps
        .get_mut("MnStPaulUnionDepot")
        .context("Mina at Union Depot")?;
    // A late courier win can still lead to Reed. A refusal mustn't send
    // the player to the tape dialogue instead of the waiting challenge.
    let mina = script(depot, "MN_NSTP_MINA")?;
    mina.splice(
        0..0,
        [
            c("checkevent", &[REED]),
            c("iftrue", &["MnSurveyMinaReturn"]),
            c("checkevent", &["EVENT_MN_COURIER_DEFEATED"]),
            c("iftrue", &["MnArcSPChoice"]),
        ],
    );
    let visit = mina.split_off(4);
    mina.push(c("sjump", &["MnSurveyMinaReturn"]));
    put(depot, "MnSurveyMinaReturn", visit)?;
    script(depot, "MnFlowMinaOfferDate")?.splice(
        0..0,
        [
            c("checkevent", &[RESTORED]),
            c("iftrue", &["MnSurveyMinaLate"]),
        ],
    );
    put(
        depot,
        "MnSurveyMinaLate",
        vec![c("jumptext", &["MnSurveyMinaLateText"])],
    )?;
    missing_ellis(pack)
}

fn clinic(room: &mut MapModule) -> Result<()> {
    // An early visitor to Minneapolis has already seen Reed take the job.
    // His clinic actor is hidden by JOINED, so skip its approach tiles too.
    let entries: Vec<_> = room
        .scripts
        .keys()
        .filter(|label| label.starts_with("MnNativeCenterReedEntry"))
        .cloned()
        .collect();
    ensure!(!entries.is_empty(), "missing Rochester approach");
    for label in entries {
        script(room, &label)?.splice(
            0..0,
            [c("checkevent", &[JOINED]), c("iftrue", &["MnArcRCEnd"])],
        );
    }
    let receipt = script(room, "MN_ROCHESTER_RECIPIENT")?;
    let open = receipt
        .iter()
        .position(|op| op == &c("opentext", &[]))
        .context("clinic handoff")?;
    ensure!(receipt[..open].contains(&c("checkevent", &[DELIVERED])));
    receipt.splice(
        open..open,
        [
            c("checkevent", &[JOINED]),
            c("iftrue", &["MnSurveyLateIvy"]),
        ],
    );
    put(
        room,
        "MnSurveyLateIvy",
        vec![
            c("checkevent", &[RESCUED]),
            c("iftrue", &["MnSurveyIvySafe"]),
            c("opentext", &[]),
            c("writetext", &["MnSurveyLateIvyText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[DELIVERED]),
            c("end", &[]),
        ],
    )?;
    put(
        room,
        "MnSurveyIvySafe",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnSurveyIvySafeText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[DELIVERED]),
            c("sjump", &["MnRCDeliveryAfter"]),
        ],
    )
}

fn dispatch(room: &mut MapModule) -> Result<()> {
    let approaches = ["MnNICEJoin", "MnNICEJoinRight"];
    // Reed is waiting across from Voss on entry. The player walks up to
    // overhear the offer from either door. Only the stair exit removes him.
    for approach in approaches {
        let rows = script(room, approach)?;
        ensure!(rows.get(2) == Some(&c("appear", &["MN_NICE_REED"])));
        rows.remove(2);
    }
    conditional_page(
        room,
        &approaches,
        "MnNICEEllisObjectsText",
        DELIVERED,
        "MnSurveyEarlyLine",
        "iffalse",
    )?;
    conditional_page(
        room,
        &approaches,
        "MnNICECaptainOfferText",
        MINE,
        "MnSurveyLatePost",
        "iftrue",
    )?;
    conditional_page(
        room,
        &approaches,
        "MnNICEReedPlayerText",
        MINE,
        "MnSurveyLateReed",
        "iftrue",
    )?;
    conditional_page(
        room,
        &["MnMPCellLatch"],
        "MnFlowEllisAtDeskText",
        RESTORED,
        "MnSurveyLateSketch",
        "iftrue",
    )
}

// Keep the original movement, turn, acknowledgement and rewards exactly
// once. Only the line spoken inside the open text window depends on order.
fn conditional_page(
    room: &mut MapModule,
    callers: &[&str],
    old: &str,
    event: &str,
    alternate: &str,
    condition: &str,
) -> Result<()> {
    let label = format!("{alternate}Check");
    for caller in callers {
        let line = script(room, caller)?
            .iter_mut()
            .find(|op| **op == c("writetext", &[old]))
            .with_context(|| format!("missing {caller}/{old}"))?;
        *line = c("scall", &[&label]);
    }
    put(
        room,
        &label,
        vec![
            c("checkevent", &[event]),
            c(condition, &[alternate]),
            c("writetext", &[old]),
            c("end", &[]),
        ],
    )?;
    put(
        room,
        alternate,
        vec![
            c("writetext", &[&format!("{alternate}Text")]),
            c("end", &[]),
        ],
    )
}

fn missing_ellis(pack: &mut CompiledGamePack) -> Result<()> {
    let maps = &mut pack.data.maps;
    for (id, caller, label) in [
        (
            "MnBoundaryWatersSurveyShelter",
            "MnBoundarySurveyReceiverAlready",
            "MnSurveyMissingEllis",
        ),
        (
            "MnBoundaryIntake",
            "MnFlowFinnRestored",
            "MnSurveyFinnMissing",
        ),
    ] {
        let room = maps.get_mut(id).context(id)?;
        script(room, caller)?.splice(0..0, [c("checkevent", &[RESCUED]), c("iffalse", &[label])]);
        put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    for (id, caller, pending) in [
        (
            "MnMinneapolisGym",
            "MnMinneapolisGymRematchBeforeChampion",
            "MnBadgeAvrinDispatch",
        ),
        ("MnMinneapolis", "MnWayEllisOut", "MnWayEllisWitness"),
    ] {
        let room = maps.get_mut(id).context(id)?;
        script(room, caller)?.splice(
            0..0,
            [c("checkevent", &[RESCUED]), c("iffalse", &[pending])],
        );
    }
    let home = maps
        .get_mut("MnMinneapolisDispatcherHouse")
        .context("Jo's house")?;
    // Older rescues did not issue the sketch at the cell latch. Let Ellis
    // draw it at home, even if the intake or tape was completed first.
    let ellis = script(home, "MN_MP_RESCUED_DISPATCHER")?;
    let give = ellis
        .iter()
        .position(|op| op == &c("opentext", &[]))
        .context("Ellis draws the stamp")?;
    let offer = ellis.split_off(give);
    *ellis = vec![
        c("checkevent", &[RESCUED]),
        c("iffalse", &["MnNICEHomeEnd"]),
        c("faceplayer", &[]),
        c("checkevent", &[SKETCH]),
        c("iffalse", &["MnSurveyDrawStamp"]),
        c("checkevent", &[RESTORED]),
        c("iftrue", &["MN_MP_RESCUED_DISPATCHERArcReturn"]),
        c("checkevent", &[DATE]),
        c("iftrue", &["MnNICEEllisAfter"]),
        c("checkevent", &["EVENT_MN_COURIER_DEFEATED"]),
        c("iftrue", &["MnSurveyEllisMina"]),
        c("sjump", &["MnNICEEllisAfter"]),
    ];
    put(home, "MnSurveyDrawStamp", offer)?;
    // Keep the personal pay-slip replies. For saves without that choice,
    // a held shipment should never prompt another visit to the courier.
    let after = script(home, "MnNICEEllisAfter")?;
    let fallback = after.pop().context("Ellis without the pay slip")?;
    ensure!(fallback == c("jumptext", &["MnNICEEllisAfterText"]));
    after.extend([
        c("checkevent", &[DATE]),
        c("iftrue", &["MnSurveyEllisDone"]),
        fallback,
    ]);
    for label in ["MnSurveyEllisMina", "MnSurveyEllisDone", "MnSurveyJoSketch"] {
        put(
            home,
            label,
            vec![c("jumptextfaceplayer", &[&format!("{label}Text")])],
        )?;
    }
    *script(home, "MN_MP_DISPATCHER_PARTNER")? = vec![
        c("checkevent", &[RESCUED]),
        c("iffalse", &["MnSurveyJoWaiting"]),
        c("checkevent", &[SKETCH]),
        c("iffalse", &["MnSurveyJoSketch"]),
        c("checkevent", &[RESTORED]),
        c("iftrue", &["MN_MP_DISPATCHER_PARTNERArcReturn"]),
        c("sjump", &["MN_MP_DISPATCHER_PARTNERAfter"]),
    ];
    put(
        home,
        "MnSurveyJoWaiting",
        vec![c("jumptextfaceplayer", &["MN_MP_DISPATCHER_PARTNERText"])],
    )
}
