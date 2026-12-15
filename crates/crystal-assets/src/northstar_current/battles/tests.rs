use std::collections::BTreeSet;
use std::env;
use std::path::Path;

use anyhow::{Context, Result};

use crate::northstar_battle_balance;
use crate::northstar_regional_roster::RegionalRoster;

#[test]
fn guards_use_different_pairs_and_the_final_two_bosses_reward_different_answers() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let teams = super::plans(&root)?;
    let roster = RegionalRoster::current()?;
    let mut guards = BTreeSet::new();
    let mut sentries = BTreeSet::new();
    for (id, party) in &teams {
        let species: BTreeSet<_> = party.iter().map(|m| &m.species).collect();
        assert_eq!(species.len(), party.len(), "repeated partner on {id}");
        for member in party {
            assert!(roster.allowed.contains(&member.species), "{id}");
            assert_eq!(
                member.moves.iter().collect::<BTreeSet<_>>().len(),
                4,
                "{id}"
            );
        }
        if id.starts_with("MN_ICE_HQ_")
            || matches!(id.as_str(), "MN_ICE_RELAY_GUARD" | "MN_ICE_CARGO_GUARD")
        {
            assert_eq!(party.len(), 2, "{id}");
            assert!(party.iter().all(|m| (18..=21).contains(&m.level)), "{id}");
            sentries.extend(species.iter().copied());
            assert!(guards.insert(species), "repeated guard pair for {id}");
        }
    }
    assert_eq!(guards.len(), 14);
    assert!(sentries.len() >= 14);
    assert!(
        teams["MN_ICE_ENFORCER"]
            .iter()
            .any(|m| m.species == "PUCKLET" && m.moves.iter().any(|name| name == "ICE_SHARD")),
        "the park witness warns about Pucklet's Ice Shard"
    );
    for (prefix, count, floor, ceiling) in [
        ("MN_R11_", 10, 43, 45),
        ("MN_R12_", 10, 44, 46),
        ("MN_R13_", 7, 46, 48),
    ] {
        let mut peaks = Vec::new();
        for (id, team) in &teams {
            if id.starts_with(prefix) {
                peaks.push(
                    team.iter()
                        .map(|p| p.level)
                        .max()
                        .context("empty road party")?,
                );
            }
        }
        assert_eq!(peaks.len(), count);
        assert_eq!(peaks.iter().min(), Some(&floor));
        assert_eq!(peaks.iter().max(), Some(&ceiling));
    }
    let hale = &teams["MN_LODE_CHIEF"];
    let reed = &teams["MN_REED_BOUNDARY"];
    assert_eq!(hale[0].species, "PUPUMP");
    assert!(hale[0].moves.iter().any(|m| m == "RAIN_DANCE"));
    assert!(hale[2].moves.iter().any(|m| m == "THUNDER"));
    assert_eq!(
        (hale[3].species.as_str(), hale[3].level),
        ("WRECKQUIEM", 47)
    );
    assert_eq!(
        reed.iter().map(|m| m.species.as_str()).collect::<Vec<_>>(),
        ["CROOKVEIL", "SILOHAWK", "HAULGEIST", "PUPUMP"]
    );
    assert_eq!(reed[3].level, 48);
    assert!(
        hale[0]
            .moves
            .iter()
            .filter(|m| reed[3].moves.contains(m))
            .count()
            <= 1
    );
    Ok(())
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn all_returning_current_teams_materialize_and_scale_inside_the_curated_roster() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let mut pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )?;
    let roster = RegionalRoster::current()?;
    assert_eq!(pack.data.trainers.trainers["MN_ICE_ENFORCER"].name, "VOSS");
    assert_eq!(pack.data.trainers.trainers["MN_LODE_CHIEF"].name, "HALE");
    let witness = &pack.data.maps["MnMinneapolis"].scripts["MN_MP_PARK_WITNESSText"];
    assert!(witness.to_string().contains("ICE SHARD"));
    pack.data.minnesota_trainer_scaling = true;
    for (id, team) in super::plans(&root)? {
        let trainer = pack
            .data
            .trainers
            .get(&id)
            .context("missing named battle")?;
        assert_eq!(trainer.party.len(), team.len(), "{id}");
        for (slot, plan) in trainer.party.iter().zip(&team) {
            let expected = northstar_battle_balance::build_member(&pack, &roster, plan, slot.dvs)?;
            assert_eq!(*slot, expected, "{id}");
        }
        let peak = team.iter().map(|a| a.level).max().context("team peak")?;
        for level in peak..=100 {
            let scaled = pack.data.rematch_trainer_at_ace(trainer, level)?;
            for slot in scaled.party {
                assert_eq!(
                    roster.target(&pack, &slot.species, Some(slot.level))?,
                    slot.species,
                    "{id} at {level}"
                );
            }
        }
    }
    Ok(())
}
