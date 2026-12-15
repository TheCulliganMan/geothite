//! Alternative ways to open three courts. Only battles light trainer lamps.

use anyhow::{Context, Result, ensure};

use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{choice, put, script};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring};

const BELVA: &str = "EVENT_MN_GYM_4_TRAINER_1_DEFEATED";
const ORVEN: &str = "EVENT_MN_GYM_4_TRAINER_2_DEFEATED";
const MOON: &str = "EVENT_MN_GYM_4_MOON_SOLVED";
const STAR: &str = "EVENT_MN_GYM_4_STAR_SOLVED";
const LORLA: &str = "EVENT_MN_GYM_6_TRAINER_1_DEFEATED";
const BRAVEL: &str = "EVENT_MN_GYM_6_TRAINER_2_DEFEATED";
const FLOAT: &str = "EVENT_MN_GYM_6_FLOAT_FOUND";
const MOSLEN: &str = "EVENT_MN_GYM_7_TRAINER_1_DEFEATED";
const ELVREN: &str = "EVENT_MN_GYM_7_TRAINER_2_DEFEATED";
const GARDEN: &str = "EVENT_MN_GYM_7_GARDEN_SOLVED";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for flag in [MOON, STAR, GARDEN] {
        northstar_lair_authoring::flag(pack, flag)?;
    }
    // Give the harder paths a mechanical identity without exceeding the next
    // leader's level or changing an existing party's membership and order.
    let roster = RegionalRoster::current()?;
    for (id, species, item) in [
        ("MN_GYM_4_TRAINER_2", "SKATUFF", "NEVERMELTICE"),
        ("MN_GYM_6_TRAINER_2", "LEECHURGE", "MYSTIC_WATER"),
        ("MN_GYM_7_TRAINER_3", "STEMBOLT", "SCOPE_LENS"),
    ] {
        let team = pack.data.trainers.get(id).context("hall trainer")?;
        for p in &team.party {
            ensure!(roster.target(pack, &p.species, Some(p.level))? == p.species);
        }
        ensure!(pack.data.item(item)?.held_effect != "HELD_NONE");
        let member = pack
            .data
            .trainers
            .trainers
            .get_mut(id)
            .context("hall team")?
            .party
            .iter_mut()
            .find(|p| p.species == species)
            .context("hall partner")?;
        ensure!(member.item.replace(item.into()).is_none());
    }
    let maps = &mut pack.data.maps;
    capitol(maps.get_mut("MnStPaulGym").context("Capitol")?)?;
    beach(maps.get_mut("MnBrainerdGym").context("beach")?)?;
    garden(maps.get_mut("MnBemidjiGym").context("garden")?)
}

// The first real win determines Brannic's lead. The other wing can award
// its vote for solving its wall puzzle, even if that trainer is still waiting.
fn capitol(room: &mut MapModule) -> Result<()> {
    let accepted = "MnStPaulGymV2QualifyAccepted";
    let denied = "MnStPaulGymV2QualifyDenied";
    let gates = script(room, "MnStPaulGymV2Qualify")?;
    gates.truncate(2); // Preserve the badge override for returning players.
    gates.extend([
        c("checkevent", &[BELVA]),
        c("iftrue", &["MnArchiveWon"]),
        c("checkevent", &[ORVEN]),
        c("iffalse", &[denied]),
        c("checkevent", &[MOON]),
        c("iftrue", &[accepted]),
        c("sjump", &[denied]),
    ]);
    put(
        room,
        "MnArchiveWon",
        vec![
            c("checkevent", &[ORVEN]),
            c("iftrue", &[accepted]),
            c("checkevent", &[STAR]),
            c("iftrue", &[accepted]),
            c("sjump", &[denied]),
        ],
    )?;
    lesson(
        room,
        "Moon",
        &[ORVEN],
        MOON,
        &[
            ("THREE LIFTS", "MnMoonMiss"),
            ("FOUR LIFTS", "MnMoonPass"),
            ("FIVE LIFTS", "MnMoonMiss"),
        ],
    )?;
    lesson(
        room,
        "Star",
        &[BELVA],
        STAR,
        &[
            ("LEFT RAIL", "MnStarMiss"),
            ("MIDDLE RAIL", "MnStarMiss"),
            ("RIGHT RAIL", "MnStarPass"),
        ],
    )
}

fn beach(room: &mut MapModule) -> Result<()> {
    let accepted = "MnBrainerdGymV2QualifyAccepted";
    let denied = "MnBrainerdGymV2QualifyDenied";
    let gates = script(room, "MnBrainerdGymV2Qualify")?;
    gates.truncate(2);
    gates.extend([
        c("checkevent", &[LORLA]),
        c("iftrue", &["MnWestShoreWon"]),
        c("checkevent", &[BRAVEL]),
        c("iffalse", &[denied]),
        c("sjump", &["MnCheckFloat"]),
    ]);
    put(
        room,
        "MnWestShoreWon",
        vec![
            c("checkevent", &[BRAVEL]),
            c("iftrue", &[accepted]),
            c("sjump", &["MnCheckFloat"]),
        ],
    )?;
    put(
        room,
        "MnCheckFloat",
        vec![
            c("checkevent", &[FLOAT]),
            c("iftrue", &[accepted]),
            c("sjump", &[denied]),
        ],
    )?;
    // Activate both inspections after either win. Leave the two-victory
    // treatment at the front desk and the actual lighting circuits intact.
    for label in ["MnFloatWest", "MnFloatEast"] {
        let read = format!("{label}Read");
        let buoy = script(room, label)?;
        ensure!(
            buoy.get(4..8)
                == Some(
                    [
                        c("checkevent", &[LORLA]),
                        c("iffalse", &["MnFloatDark"]),
                        c("checkevent", &[BRAVEL]),
                        c("iffalse", &["MnFloatDark"]),
                    ]
                    .as_slice()
                )
        );
        let notes = buoy.split_off(8);
        buoy[5] = c("iftrue", &[&read]);
        buoy.push(c("sjump", &[&read]));
        put(room, &read, notes)?;
    }
    let success = script(room, "MnFloatFound")?;
    ensure!(success.pop() == Some(c("sjump", &["MnFloatMagnet"])));
    success.extend([
        c("scall", &["MnBrainerdGymRefreshGates"]),
        c("sjump", &["MnFloatMagnet"]),
    ]);
    let guide = script(room, "MnBrainerdGymCircuitBeforeChampion")?;
    guide.splice(
        2..2,
        [
            c("checkevent", &[FLOAT]),
            c("iftrue", &["MnShoreFloatBack"]),
        ],
    );
    put(
        room,
        "MnShoreFloatBack",
        vec![
            c("checkevent", &[LORLA]),
            c("iffalse", &["MnShoreFloatOnly"]),
            c("checkevent", &[BRAVEL]),
            c("iftrue", &["MnBrainerdShoreCare"]),
            c("sjump", &["MnShoreFloatOnly"]),
        ],
    )?;
    put(
        room,
        "MnShoreFloatOnly",
        vec![c("jumptextfaceplayer", &["MnShoreFloatOnlyText"])],
    )
}

fn garden(room: &mut MapModule) -> Result<()> {
    let gates = script(room, "MnBemidjiGymV2Qualify")?;
    ensure!(gates.get(6) == Some(&c("checkevent", &["EVENT_MN_GYM_7_TRAINER_3_DEFEATED"])));
    gates.splice(
        6..6,
        [
            c("checkevent", &[GARDEN]),
            c("iftrue", &["MnBemidjiGymV2QualifyAccepted"]),
        ],
    );
    // Only Brindel's win can open the bramble link between clearings.
    let guide = script(room, "MnGardenLeader")?;
    guide.splice(
        0..2,
        [
            c("checkevent", &["EVENT_MN_GYM_7_COURT_OPEN"]),
            c("iffalse", &["MnGardenBrindel"]),
        ],
    );
    lesson(
        room,
        "Sun",
        &[MOSLEN, ELVREN],
        GARDEN,
        &[
            ("WATER IT", "MnSunMiss"),
            ("FEEL THE SOIL", "MnCheckSoil"),
            ("MOVE INTO SUN", "MnSunMiss"),
        ],
    )?;
    choice(
        room,
        "MnCheckSoil",
        "MnCheckSoilText",
        &[
            ("DRAIN THE POT", "MnSunPass"),
            ("ADD MORE WATER", "MnSunMiss"),
            ("PLUG THE HOLE", "MnSunMiss"),
        ],
        "MnSunLeave",
    )
}

/// A wall keeps its original inscription. After the qualifying win, the
/// player can take its lesson until the court opens. B leaves it available.
fn lesson(
    room: &mut MapModule,
    mark: &str,
    wins: &[&str],
    flag: &str,
    options: &[(&str, &str)],
) -> Result<()> {
    let plaque = format!("{}{mark}", room.id);
    let text = format!("{plaque}Text");
    let original = format!("Mn{mark}Inscription");
    let ask = format!("Mn{mark}Question");
    let leave = format!("Mn{mark}Leave");
    let refresh = format!("{}RefreshGates", room.id);
    let open = match mark {
        "Moon" | "Star" => "EVENT_MN_GYM_4_COURT_OPEN",
        "Sun" => "EVENT_MN_GYM_7_COURT_OPEN",
        _ => anyhow::bail!("unknown wall mark {mark}"),
    };
    let sign = script(room, &plaque)?;
    ensure!(*sign == [c("jumptext", &[&text])]);
    let inscription = std::mem::take(sign);
    sign.extend([c("checkevent", &[open]), c("iftrue", &[&original])]);
    for win in wins {
        sign.extend([c("checkevent", &[win]), c("iffalse", &[&original])]);
    }
    sign.extend([
        c("opentext", &[]),
        c("writetext", &[&text]),
        c("waitbutton", &[]),
        c("sjump", &[&ask]),
    ]);
    put(room, &original, inscription)?;
    choice(room, &ask, &format!("{ask}Text"), options, &leave)?;
    let miss = format!("Mn{mark}Miss");
    put(
        room,
        &miss,
        vec![
            c("writetext", &[&format!("{miss}Text")]),
            c("waitbutton", &[]),
            c("sjump", &[&leave]),
        ],
    )?;
    put(room, &leave, vec![c("closetext", &[]), c("end", &[])])?;
    let pass = format!("Mn{mark}Pass");
    put(
        room,
        &pass,
        vec![
            c("writetext", &[&format!("{pass}Text")]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[flag]),
            c("scall", &[&refresh]),
            c("end", &[]),
        ],
    )
}
