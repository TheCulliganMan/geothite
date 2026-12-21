//! One disposable mill-court visit, without a campaign or player save.
use anyhow::{Context, Result};
use crystal_assets::RuntimeMutationCommand;
use crystal_core::input::GameButton::{A, B, Up};
use crystal_core::models::Dv;

use super::{fixture, press, walk};
use crate::bevy_shell::tests::{minneapolis, winona};
use crate::bevy_shell::{VisibleShellController, mark_runtime_snapshot_dirty};

const CITY: &str = "MnMinneapolis";
const MILL: &str = "MnMinneapolisMillPokecenter1F";
const CONSTANT: &str = "MN_MINNEAPOLIS_MILL_POKECENTER_1F";
const FIRST: &str = "MN_MINNEAPOLIS_POKECENTER_1F";

fn capture(c: VisibleShellController, name: &str) -> Result<VisibleShellController> {
    minneapolis::capture(c, "MN_MILL_CLINIC_DIR", name)
}

#[test]
#[ignore = "requires a Headwaters CRYSTAL_WINONA_TEST_PACK"]
fn mill_clinic_counter_pc_return_and_blackout() -> Result<()> {
    let (root, r) = winona::load();
    let city = &r.data().maps[CITY];
    assert_eq!(city.events.warps[0].target_map, FIRST);
    assert_eq!(r.data().maps["MnMinneapolisPokecenter1F"].events.warps[0].target_warp_id, 2);
    let mut c = fixture(&root, &r, CITY, (50, 44));
    let mut partner = r.data().create_pokemon("BIRCHIT", 12, Dv::default())?;
    partner.hp = 1;
    partner.status = Some("PARALYSIS".into());
    for m in &mut partner.moves {
        m.current_pp = 0;
    }
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    state.last_spawn_map_constant = Some(FIRST.into());
    state.money = 1200;
    let bag = state.bag.clone();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c = capture(c, "door")?;
    walk(&mut c, &r, (50, 43));
    winona::at(&mut c, MILL, (3, 5));
    assert_eq!(c.shell.shell.session().state().last_spawn_map_constant.as_deref(), Some(FIRST));
    walk(&mut c, &r, (3, 3));
    press(&mut c, Up);
    c = capture(c, "counter")?;
    press(&mut c, A);
    for _ in 0..128 {
        let s = c.snapshot()?;
        if s.party.slots[0].pokemon.hp > 1 && !s.ui.text_window_open && !c.has_pending_script_work() {
            break;
        }
        press(&mut c, A);
    }
    let state = c.shell.shell.session().state();
    let p = state.storage.party.pokemon[0].as_ref().context("healed starter")?;
    assert_eq!(p.hp, p.max_hp);
    assert!(p.status.is_none());
    assert!(p.moves.iter().all(|m| m.current_pp == r.data().moves[&m.name].pp));
    assert_eq!(state.last_spawn_map_constant.as_deref(), Some(CONSTANT));
    assert_eq!(state.money, 1200);
    assert_eq!(state.bag, bag);

    walk(&mut c, &r, (9, 2));
    press(&mut c, Up);
    press(&mut c, A);
    for _ in 0..32 {
        if c.shell.pc_hub_cursor.is_some() && c.shell.special_boundary.is_none()
            && c.shell.field_notice.is_none()
        {
            break;
        }
        press(&mut c, A);
    }
    assert!(c.shell.pc_hub_cursor.is_some());
    assert!(c.snapshot()?.ui.menu.is_some());
    c = capture(c, "pc")?;
    for _ in 0..32 {
        if c.shell.pc_hub_cursor.is_none() && c.snapshot()?.ui.menu.is_none()
            && !c.has_pending_script_work()
        {
            break;
        }
        press(&mut c, B);
    }
    walk(&mut c, &r, (3, 7));
    winona::at(&mut c, CITY, (50, 44));
    let state = c.shell.shell.session_mut().state_mut();
    state.storage.party.pokemon[0].as_mut().context("starter")?.hp = 0;
    state.sync_party_from_storage();
    c.shell.shell.apply_runtime_mutation_command(
        RuntimeMutationCommand::ResolvePoisonBlackoutToLastSpawn,
    )?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    winona::at(&mut c, MILL, (3, 5));
    let state = c.shell.shell.session().state();
    assert_eq!(state.last_spawn_map_constant.as_deref(), Some(CONSTANT));
    assert_eq!(state.bag, bag);
    let p = state.storage.party.pokemon[0].as_ref().context("recovered starter")?;
    assert_eq!(p.hp, p.max_hp);
    capture(c, "recovery")?;
    Ok(())
}
