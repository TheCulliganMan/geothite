use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::northstar::frontier::{GOLD_STREAK, SILVER_STREAK, Tour, Venue};
use crystal_runtime::CrystalRuntime;

use super::{BOTTOM, BOUTS, depths, entry_problem, field_trainer, loadouts, shift, stations};

#[test]
fn every_shift_descends_and_reaches_the_stope_once() {
    let mut routes = BTreeSet::new();
    for seed in 0..512 {
        let route = depths(seed);
        assert!(route[0] > 0 && route[BOUTS - 1] == BOTTOM);
        assert!(route.windows(2).all(|w| w[0] < w[1]));
        let deck = stations(seed);
        let names = deck.map(|s| s.name).into_iter().collect::<BTreeSet<_>>();
        assert_eq!(names.len(), BOUTS);
        assert_eq!(deck[BOUTS - 1].name, "MONTANA STOPE");
        routes.insert(route);
    }
    assert!(routes.len() > 400);
    assert!(field_trainer("MN_R09_T04"));
    assert!(!field_trainer("MN_R09_T04_REMATCH"));
    assert!(!field_trainer("MN_RIVAL_REED"));
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_INTERIOR_PACK"]
fn deals_distinct_legal_teams_and_replays_the_remaining_draw() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").context("Minnesota pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let data = runtime.data();
    for start in [0, 7, 14, 20, 28, 42, 48, 70, 700] {
        let mut tour = Tour {
            venue: Venue::Mine,
            seed: start + 901,
            wins: 0,
            team: vec![], // The player's registration cannot influence a deal.
            swapped: false,
        };
        let rounds = shift(data, &tour, start)?;
        assert_eq!(rounds.len(), BOUTS);
        let mut species = BTreeSet::new();
        let mut trainers = BTreeSet::new();
        for (i, round) in rounds.iter().enumerate() {
            let stop = round.stop.context("mine destination")?;
            let win = start + i as u32 + 1;
            assert_eq!((stop.index, stop.win), (i, win));
            assert_eq!(round.boss, i + 1 == BOUTS);
            assert_eq!(round.boss, stop.depth() == BOTTOM);
            assert!(trainers.insert(&round.name));
            assert_eq!(
                round.trainer_id == "MN_LEAGUE_2",
                matches!(win, SILVER_STREAK | GOLD_STREAK)
            );
            assert_eq!(round.team.len(), 3);
            assert_eq!(entry_problem(&round.team), None);
            for mon in &round.team {
                assert!(species.insert(&mon.species.id));
                assert!(data.minnesota_dex_members().any(|id| id == mon.species.id));
                assert_eq!((mon.level, mon.hp), (50, mon.max_hp));
                assert!(mon.item.is_some());
                let moves = loadouts::legal_moves(data, &mon.species)?;
                let names = mon.moves.iter().map(|m| &m.name).collect::<BTreeSet<_>>();
                assert_eq!(names.len(), 4);
                assert!(mon.moves.iter().all(|m| {
                    moves.iter().any(|base| base.name == m.name && base.pp == m.current_pp)
                }));
                assert!(mon.moves.iter().any(|m| data.moves[&m.name].power > 1));
            }
        }
        let mut duplicate = rounds[0].team.clone();
        duplicate[2] = duplicate[0].clone();
        assert_eq!(entry_problem(&duplicate), Some("CHOOSE DIFFERENT SPECIES"));
        let mut items = rounds[0].team.clone();
        items[2].item = items[1].item.clone();
        assert_eq!(entry_problem(&items), Some("REPEATED HELD ITEM"));
        for mon in &mut items {
            mon.item = None;
        }
        assert_eq!(entry_problem(&items), None);

        tour.wins = 3;
        let later = shift(data, &tour, start + 3)?;
        assert_eq!(later.len(), BOUTS - 3);
        for (before, resumed) in rounds.iter().skip(3).zip(&later) {
            assert_eq!(before.stop, resumed.stop);
            assert_eq!(before.trainer_id, resumed.trainer_id);
            assert_eq!(before.team, resumed.team);
        }
    }
    Ok(())
}
