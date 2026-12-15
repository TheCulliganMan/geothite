//! Keep the first title run intact. Only the Champion return invitations
//! branch to the new parties, using the same doors, run counter and rewards.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::grand_marais_modpack::authoring::command;
use crate::northstar_battle_balance::{self, AuthoredMember};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, northstar_current};

pub(super) fn install(pack: &mut CompiledGamePack, roster: &RegionalRoster) -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../planning/minnesota/revisions/polish-v01/battles.json");
    let mut teams: BTreeMap<String, Vec<AuthoredMember>> =
        serde_json::from_slice(&std::fs::read(path)?)?;
    // Halden already has distinct first and return trainer records.
    for (id, room) in [
        ("MN_GYM_1_TRAINER_1", None),
        ("MN_REED_STPAUL", None),
        ("MN_LEAGUE_4", None),
        ("MN_LEAGUE_1", Some("MnLeagueRoom1")),
        ("MN_LEAGUE_2", Some("MnLeagueRoom2")),
        ("MN_LEAGUE_3", Some("MnLeagueRoom3")),
        ("MN_CHAMPION", Some("MnLeagueChampion")),
    ] {
        let target = if room.is_some() {
            format!("{id}_REMATCH")
        } else {
            id.to_owned()
        };
        let plan = teams
            .remove(&target)
            .with_context(|| format!("missing {target}"))?;
        let previous = pack.data.trainers.get(id).context("original trainer")?;
        ensure!(
            plan.len() == previous.party.len(),
            "unexpected party size on {target}"
        );
        let party = plan
            .iter()
            .zip(&previous.party)
            .map(|(member, old)| {
                northstar_battle_balance::build_member(pack, roster, member, old.dvs)
                    .with_context(|| format!("{target}/{}", member.species))
            })
            .collect::<Result<Vec<_>>>()?;
        if let Some(name) = room {
            let mut rematch = previous.clone();
            rematch.trainer_id = target;
            rematch.party = party;
            let room = pack.data.maps.get_mut(name).context("League room")?;
            let original = format!("{name}BattleStart");
            let battle = format!("{name}RematchStart");
            let mut rows = northstar_current::script(room, &original)?.clone();
            let load = rows.get_mut(1).context("League trainer load")?;
            ensure!(
                *load == command("loadtrainer", &[&rematch.trainer_class, id]),
                "unexpected {name} trainer"
            );
            *load = command(
                "loadtrainer",
                &[&rematch.trainer_class, &rematch.trainer_id],
            );
            northstar_current::put(room, &battle, rows)?;
            let invite = northstar_current::script(room, &format!("{name}RematchIntro"))?;
            let start = invite.last_mut().context("rematch invitation")?;
            ensure!(
                *start == command("sjump", &[&original]),
                "unexpected invitation {name}"
            );
            *start = command("sjump", &[&battle]);
            pack.data.trainers.insert(rematch)?;
        } else {
            pack.data
                .trainers
                .trainers
                .get_mut(id)
                .context("returning trainer")?
                .party = party;
        }
    }
    ensure!(teams.is_empty(), "unused battle plan");
    briefing(pack)
}

fn briefing(pack: &mut CompiledGamePack) -> Result<()> {
    // Keep the yes/no, run counter and blackout destination in MnElyRegister.
    let lobby = pack
        .data
        .maps
        .get_mut("MnLeagueLobby")
        .context("League lobby")?;
    let registration = northstar_current::script(lobby, "MnElyRegister")?;
    let first = command("writetext", &["MnElyRegistrationText"]);
    let prompt = registration
        .iter_mut()
        .find(|op| **op == first)
        .context("registration prompt")?;
    *prompt = command("scall", &["MnElyBriefing"]);
    northstar_current::put(
        lobby,
        "MnElyBriefing",
        vec![
            command("checkevent", &["EVENT_MN_LEAGUE_CHAMPION"]),
            command("iftrue", &["MnElyDefendTitle"]),
            first,
            command("end", &[]),
        ],
    )?;
    northstar_current::put(
        lobby,
        "MnElyDefendTitle",
        vec![
            command("writetext", &["MnElyDefendTitleText"]),
            command("end", &[]),
        ],
    )
}
