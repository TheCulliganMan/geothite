//! Focused local adventure checks; preceding receipts are explicitly seeded
//! between rooms, never pretending a complete region playthrough was earned.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{collision, fixture};
use super::minneapolis::capture;
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::winona::{continued, finish, load, press, travel};
use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::{
    input::GameButton::{self, *},
    models::Dv,
};
use crystal_runtime::CrystalRuntime;

fn f(name: &str) -> String {
    format!("EVENT_MN_WQN_{name}")
}
fn has(c: &VisibleShellController, name: &str) -> bool {
    event(c, &f(name))
}
fn seed(c: &mut VisibleShellController, names: &[&str]) -> Result<()> {
    let s = c.shell.shell.session_mut().state_mut();
    for &n in names {
        s.flags.set_event_flag(&f(n), true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(())
}
fn quantity(c: &VisibleShellController, item: &str) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&c.shell.shell.runtime().data().items[item])
}
fn point(r: &CrystalRuntime, map: &str, script: &str) -> Result<(i16, i16)> {
    let m = &r.data().maps[map];
    if let Some(o) = m.objects.iter().find(|o| o.script == script) {
        return Ok((o.x as i16, o.y as i16));
    }
    let b = m
        .events
        .bg_events
        .iter()
        .find(|b| b.script == script)
        .with_context(|| format!("actual interaction {map}/{script}"))?;
    Ok((b.x as i16, b.y as i16))
}
fn candidates(
    r: &CrystalRuntime,
    map: &str,
    script: &str,
) -> Result<Vec<((i16, i16), GameButton)>> {
    let m = &r.data().maps[map];
    let (x, y) = point(r, map, script)?;
    Ok([
        ((x, y + 1), Up),
        ((x - 1, y), Right),
        ((x + 1, y), Left),
        ((x, y - 1), Down),
    ]
    .into_iter()
    .filter(|(p, _)| {
        collision(r, m, *p) == Some("FLOOR")
            && !m.objects.iter().any(|o| (o.x as i16, o.y as i16) == *p)
            && !m
                .events
                .warps
                .iter()
                .any(|o| (o.x as i16, o.y as i16) == *p)
    })
    .collect())
}
fn open(
    root: &AssetRoot,
    r: &CrystalRuntime,
    map: &str,
    script: &str,
    flags: &[&str],
) -> Result<(VisibleShellController, GameButton)> {
    for (stand, face) in candidates(r, map, script)? {
        let mut c = fixture(root, r, map, stand);
        seed(&mut c, flags)?;
        press(&mut c, face);
        if c.shell
            .shell
            .current_overworld_interaction_checked()?
            .is_some_and(|i| i.script == script)
        {
            press(&mut c, A);
            return Ok((c, face));
        }
    }
    anyhow::bail!("no public facing tile for {map}/{script}")
}
fn select_menu(c: &mut VisibleShellController, index: Option<usize>) -> Result<()> {
    for _ in 0..100 {
        if c.snapshot()?
            .ui
            .menu
            .as_ref()
            .is_some_and(|m| m.window_open)
        {
            if let Some(index) = index {
                for _ in 0..index {
                    press(c, Down);
                }
                press(c, A);
            } else {
                press(c, B);
            }
            return Ok(());
        }
        press(c, A);
    }
    anyhow::bail!("quest choice menu did not open")
}
fn art(c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    capture(c, "NORTHSTAR_NORTH_QUEST_ART", label)
}

#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_finn_and_oatlet_native_two_ring_reunion() -> Result<()> {
    let (root, r) = load();
    const MAP: &str = "MnGrandRapids";
    const FINN: &str = "MN_MILL_FINN";
    const OATLET: &str = "MN_MILL_OATLET";
    const BELL: &str = "EVENT_MN_MILL_BELL";
    const HOME: &str = "EVENT_MN_MILL_HOME";
    const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
    let approaches = candidates(&r, MAP, FINN)?;
    assert!(!approaches.is_empty());
    // The pre-rescue fixture starts where the worker should be hidden.
    // Do not manually replay map callbacks on a live shell that entered
    // with an absent object's struct roster: that is not a real transition.
    let before = fixture(&root, &r, MAP, approaches[0].0);
    let world = before.shell.shell.session().overworld();
    let actor = world.objects.iter().find(|o| o.script == FINN).unwrap();
    assert!(!world.is_object_visible(actor));
    for (stand, face) in approaches {
        // Seed only preceding rescue receipts in the clinic, then exit via
        // its genuine front door. Native MAPSETUP_WARP loads Finn's visible
        // actor and event interaction together, as on a player's return.
        let mut c = fixture(&root, &r, "MnGrandRapidsPokecenter1F", (3, 6));
        for flag in [BELL, RESTORED] {
            c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag, true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c, Down, MAP, (9, 22));
        finish(&mut c);
        walk(&mut c, &r, stand);
        assert!(c.snapshot()?.visible_objects.iter().any(|o| o.object_identifier.as_deref() == Some(FINN)), "Finn must actually be loaded on the return at {stand:?}");
        press(&mut c, face);
        assert_eq!(c.snapshot()?.overworld.tile, crystal_core::world::map::TilePosition::new(stand.0,stand.1));
        assert_eq!(c.shell.shell.current_overworld_interaction_checked()?.as_ref().map(|hit| hit.script.as_str()), Some(FINN), "actual Finn dispatch at {stand:?}");
        press(&mut c, A);
        page(&mut c, "MnMillHomeText");
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, HOME));
        talk(&mut c, face);
        page(&mut c, "MnMillHomeText");
        choice(&mut c, true);
        page(&mut c, "MnWqnMillReunionText");
        let world = c.shell.shell.session().overworld();
        let actor = world.objects.iter().find(|o| o.script == OATLET).unwrap();
        assert!(world.is_object_visible(actor));
        assert_eq!(
            world.object_runtime_tile_by_id(OATLET)?,
            crystal_core::world::map::TilePosition::new(6, 9)
        );
        assert!(!event(&c, HOME));
        c = art(c, &format!("rapids-finn-oatlet-two-rings-{}-{}", stand.0, stand.1))?;
        finish(&mut c);
        assert!(event(&c, HOME));
        assert_eq!(
            c.shell.shell.session().overworld().object_runtime_tile_by_id(OATLET)?,
            crystal_core::world::map::TilePosition::new(43, 10)
        );
        c = continued(c, &root, &r, &format!("two-rings-{}-{}", stand.0, stand.1));
        assert!(event(&c, HOME));
        talk(&mut c, face);
        page(&mut c, "MnMillSupperText");
        finish(&mut c);
        assert!(event(&c, HOME));
    }
    Ok(())
}

#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_mill_wheel_and_actual_apprentice_battle() -> Result<()> {
    let (root, r) = load();
    let museum = "MnGrandRapidsLoggingMuseum";
    let town=&r.data().maps["MnGrandRapids"];
    for (pos,target) in [((15,11),"MN_GR_LOGGING_MUSEUM"),((21,17),"MN_GR_RIVER_LIBRARY"),((21,23),"MN_GRAND_RAPIDS_SURVEY_DEPOT")] {
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==pos && w.target_map_constant==target));
    }
    assert_eq!(point(&r,"MnGrandRapidsRiverLibrary","MnGrandRapidsRiverLibraryRead0")?,(6,3));
    assert_eq!(point(&r,museum,"MnGrandRapidsLoggingMuseumRead1")?,(10,3));
    assert_eq!(point(&r,museum,"MnGrandRapidsLoggingMuseumTalk1")?,(9,7));
    let (mut c, _) = open(&root, &r, museum, "MnGrandRapidsLoggingMuseumTalk1", &[])?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!has(&c, "MILL_START"));
    let (mut c, _) = open(&root, &r, museum, "MnGrandRapidsLoggingMuseumTalk1", &[])?;
    page(&mut c, "MnWqnMillOfferText");
    c = art(c, "north-quest-01-mill-offer")?;
    choice(&mut c, true);
    super::winona::cinematic_read(&mut c,"MnWqnMillAcceptText",
        &["RIVER LIBRARY is southeast","north of the DEPOT","RIVER NOTEBOOK on its north shelf"]);
    assert!(has(&c, "MILL_START") && !has(&c,"MILL_NOTE"));
    let (mut c, _) = open(
        &root,
        &r,
        "MnGrandRapidsRiverLibrary",
        "MnGrandRapidsRiverLibraryRead0",
        &["MILL_START"],
    )?;
    page(&mut c, "MnWqnLibraryReadText");
    super::winona::cinematic_read(&mut c,"MnWqnLibraryReadText",
        &["MAIN channel","side gate","LOGGING MUSEUM is northwest","right of the crosscut saw"]);
    assert!(has(&c, "MILL_NOTE") && !has(&c,"MILL_WHEEL"));
    let (mut c, face) = open(
        &root,
        &r,
        museum,
        "MnGrandRapidsLoggingMuseumRead1",
        &["MILL_START", "MILL_NOTE"],
    )?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!has(&c, "MILL_WHEEL"));
    talk(&mut c, face);
    choice(&mut c, true);
    page(&mut c, "MnWqnWheelTurnText");
    c = art(c, "north-quest-02-wheel-gate")?;
    super::winona::cinematic_read(&mut c,"MnWqnWheelTurnText",
        &["wheel turns","ARLO near the bench","right side of this museum"]);
    assert!(has(&c, "MILL_WHEEL"));
    assert!(
        event(&c, "EVENT_MN_NORTH_MUSEUM_MILL"),
        "physical model also preserves old exhibit receipt"
    );
    let (mut c, _) = open(
        &root,
        &r,
        museum,
        "MnGrandRapidsLoggingMuseumTalk1",
        &["MILL_START", "MILL_NOTE", "MILL_WHEEL"],
    )?;
    // This isolates the quest's real victory script, not battle balance. The
    // preceding local story receipts are synthetic, as is this legal party.
    // Use reviewed natural damaging move families without switch-target or
    // random called-move effects; the generic test driver only picks attacks.
    for s in [
        "CONTRAKETT",
        "VOYAGEAR",
        "VERNACAPE",
        "MUSKETUNGE",
        "OBELURK",
    ] {
        c.shell.shell.add_party_pokemon(
            s,
            85,
            None,
            None,
            "CHRIS",
            1,
            Dv::from_non_hp(13, 13, 13, 13),
        )?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    for slot in &c.snapshot()?.party.slots {
        for learned in &slot.pokemon.moves {
            let native = &r.data().moves[&learned.name];
            assert!(
                !matches!(
                    native.effect.as_str(),
                    "BATON_PASS" | "METRONOME" | "MIRROR_MOVE" | "SLEEP_TALK" | "ASSIST"
                ),
                "synthetic fixture {} has unsupported called/switch move {}",
                slot.pokemon.species.id,
                learned.name
            );
        }
    }
    let before = quantity(&c, "METAL_COAT");
    page(&mut c, "MnWqnMillChallengeText");
    c = art(c, "north-quest-03-arlo-challenge")?;
    choice(&mut c, true);
    assert!(super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_WQN_MILL_ARLO",
        &f("MILL_WON")
    ));
    finish(&mut c);
    assert!(has(&c, "MILL_PRIZE"));
    assert_eq!(quantity(&c, "METAL_COAT"), before + 1);
    c = continued(c, &root, &r, "north-mill-actual-win");
    assert!(has(&c, "MILL_WON") && has(&c, "MILL_PRIZE"));
    assert_eq!(quantity(&c, "METAL_COAT"), before + 1);
    Ok(())
}
#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_tall_tale_testimony_both_display_choices() -> Result<()> {
    let (root, r) = load();
    let house = "MnBemidjiHeritageHouse";
    assert!(r.data().maps["MnBemidji"].events.warps.iter().any(|w|
        (w.x,w.y)==(9,37) && w.target_map_constant=="MN_BEMIDJI_HERITAGE_HOUSE"));
    assert!(r.data().maps["MnBemidjiNorthwoods"].events.warps.iter().any(|w|
        (w.x,w.y)==(13,11) && w.target_map_constant=="MN_TALL_TALE_FOREST_GATE"));
    let northwoods=r.data().maps["MnBemidjiNorthwoods"].attributes.map_constant.as_deref().expect("Northwoods constant");
    let gate=&r.data().maps["MnTallTaleForestGate"];
    for y in [4,5] {
        assert!(gate.events.warps.iter().any(|w|(w.x,w.y)==(0,y) && w.target_map_constant==northwoods));
        assert!(gate.events.warps.iter().any(|w|(w.x,w.y)==(9,y) && w.target_map_constant=="MN_TALL_TALE_TRAIL"));
    }
    let (mut c, _) = open(&root, &r, house, "MN_BEMIDJI_ARCHIVIST", &[])?;
    choice(&mut c, true);
    super::winona::cinematic_read(&mut c,"MnWqnTaleAcceptText",
        &["old LOGGER","north trail into NORTHWOODS","FOREST GATE on the east side"]);
    assert!(has(&c, "TALE_START"));
    let (mut c, _) = open(&root, &r, house, "MN_BEMIDJI_LOGGER", &["TALE_START"])?;
    page(&mut c, "MnWqnLoggerTestimonyText");
    c = art(c, "north-quest-04-tree-mark")?;
    super::winona::cinematic_read(&mut c,"MnWqnLoggerTestimonyText",
        &["north out of town","NORTHWOODS","east-side TALL TALE FOREST GATE"]);
    assert!(has(&c, "TALE_MARK"));
    let (mut c, face) = open(
        &root,
        &r,
        "MnTallTaleForestGate",
        "MnTaleGateAttendant",
        &["TALE_START", "TALE_MARK"],
    )?;
    choice(&mut c, false);
    page(&mut c, "MnWqnGateWrongText");
    finish(&mut c);
    assert!(!has(&c, "TALE_GATE"));
    talk(&mut c, face);
    choice(&mut c, true);
    super::winona::cinematic_read(&mut c,"MnWqnGateRightText",
        &["west door back to NORTHWOODS","south to BEMIDJI","southwest HERITAGE HOUSE"]);
    assert!(has(&c, "TALE_GATE"));
    for both in [true, false] {
        let (mut c, face) = open(
            &root,
            &r,
            house,
            "MN_BEMIDJI_ARCHIVIST",
            &["TALE_START", "TALE_MARK", "TALE_GATE"],
        )?;
        let before = quantity(&c, "LEAF_STONE");
        select_menu(&mut c, None)?;
        finish(&mut c);
        assert!(!has(&c, "TALE_DONE"));
        talk(&mut c, face);
        select_menu(&mut c, Some(if both { 0 } else { 1 }))?;
        page(
            &mut c,
            if both {
                "MnWqnTaleBothText"
            } else {
                "MnWqnTaleFactText"
            },
        );
        c = art(
            c,
            if both {
                "north-quest-05-both-stories"
            } else {
                "north-quest-06-true-record"
            },
        )?;
        finish(&mut c);
        assert!(has(&c, "TALE_DONE") && has(&c, "TALE_PRIZE"));
        assert_eq!(has(&c, "TALE_CHOICE"), both);
        assert_eq!(quantity(&c, "LEAF_STONE"), before + 1);
        c = continued(c, &root, &r, "north-tale-record");
        talk(&mut c, face);
        page(
            &mut c,
            if both {
                "MnWqnTaleReturnBothText"
            } else {
                "MnWqnTaleReturnFactText"
            },
        );
        finish(&mut c);
        assert_eq!(quantity(&c, "LEAF_STONE"), before + 1);
        assert!(!event(&c, "EVENT_MN_TALL_TALE_OX_REVEALED"));
    }
    Ok(())
}
#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_whiteout_safe_choice_releases_visible_traveler() -> Result<()> {
    let (root, r) = load();
    let house = "MnInternationalFallsWarmingHouse";
    let weather = "MnInternationalFallsWeatherStation";
    let (mut c, _) = open(
        &root,
        &r,
        house,
        "MnInternationalFallsWarmingHouseTalk0",
        &[],
    )?;
    choice(&mut c, true);
    super::winona::cinematic_read(&mut c,"MnWqnSnowAcceptText",
        &["WEATHER STATION northeast","ski guide southeast of the MART","RAINY RIVER","follow the bank east"]);
    assert!(has(&c, "SNOW_START"));
    let town=&r.data().maps["MnInternationalFalls"];
    for (point,target) in [((37,9),"MnInternationalFallsWeatherStation"),((35,21),"MnInternationalFallsWarmingHouse")] {
        let constant=r.data().maps[target].attributes.map_constant.as_deref().context("Falls destination constant")?;
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==point && w.target_map_constant==constant));
    }
    assert_eq!(point(&r,"MnInternationalFalls","MnFallsSkiGuide")?,(28,14));
    assert_eq!(point(&r,"MnRainyRiverIcefields","MnRainySkiGuide")?,(5,28));
    for (script, flag) in [
        ("MnInternationalFallsWeatherStationRead0", "SNOW_GAUGE"),
        ("MnInternationalFallsWeatherStationRead1", "SNOW_CHART"),
    ] {
        let (mut c, _) = open(&root, &r, weather, script, &["SNOW_START"])?;
        finish(&mut c);
        assert!(has(&c, flag));
    }
    // Real door transition after seeds, so the traveler visibility callback runs
    // against actual preceding weather receipts (rather than a stale fixture).
    let (mut c,face)=open(&root,&r,"MnInternationalFalls","MnFallsSkiGuide",
        &["SNOW_START","SNOW_GAUGE","SNOW_CHART"])?;
    choice(&mut c,false);
    finish(&mut c);
    assert_eq!(c.snapshot()?.overworld.map_name,"MnInternationalFalls");
    talk(&mut c,face);
    choice(&mut c,true);
    finish(&mut c);
    super::winona::at(&mut c,"MnRainyRiverIcefields",(5,29));
    assert!(!has(&c,"SNOW_HUT"));
    walk(&mut c,&r,(9,29));
    travel(&mut c, Up, "MnRainyRiverWarmingHut", (5, 6));
    assert!(
        c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnWqnSnowTraveler")
    );
    let hut = "MnRainyRiverWarmingHut";
    let (stand, face) = candidates(&r, hut, "MN_SMALL_INTERIOR_RAINY_MITTEN_MENDER")?
        .into_iter()
        .find(|(p, _)| super::northstar_ice_lair::path(&mut c, &r, *p).is_some())
        .context("mender path")?;
    walk(&mut c, &r, stand);
    talk(&mut c, face);
    page(&mut c, "MnWqnMenderAskText");
    c = art(c, "north-quest-07-traveler-before")?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!has(&c, "SNOW_HUT"));
    assert!(
        c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnWqnSnowTraveler")
    );
    talk(&mut c, face);
    choice(&mut c, true);
    page(&mut c, "MnWqnMenderSafeText");
    c = art(c, "north-quest-08-safe-shore-choice")?;
    super::winona::cinematic_read(&mut c,"MnWqnMenderSafeText",
        &["ski guide west of this hut","FALLS WARMING HOUSE","south of the weather station"]);
    assert!(has(&c, "SNOW_HUT"));
    assert!(
        !c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnWqnSnowTraveler")
    );
    c = continued(c, &root, &r, "north-whiteout-traveler");
    assert!(has(&c, "SNOW_HUT"));
    assert!(
        !c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnWqnSnowTraveler")
    );
    let (mut c,_)=open(&root,&r,"MnRainyRiverIcefields","MnRainySkiGuide",
        &["SNOW_START","SNOW_GAUGE","SNOW_CHART","SNOW_HUT"])?;
    choice(&mut c,true);
    finish(&mut c);
    super::winona::at(&mut c,"MnInternationalFalls",(28,15));
    assert!(has(&c,"SNOW_HUT") && !has(&c,"SNOW_DONE") && !has(&c,"SNOW_PRIZE"));
    let (mut c, face) = open(
        &root,
        &r,
        house,
        "MnInternationalFallsWarmingHouseTalk0",
        &["SNOW_START", "SNOW_GAUGE", "SNOW_CHART", "SNOW_HUT"],
    )?;
    let before = quantity(&c, "FOCUS_BAND");
    finish(&mut c);
    assert!(has(&c, "SNOW_DONE") && has(&c, "SNOW_PRIZE"));
    assert_eq!(quantity(&c, "FOCUS_BAND"), before + 1);
    talk(&mut c, face);
    finish(&mut c);
    assert_eq!(quantity(&c, "FOCUS_BAND"), before + 1);
    assert!(!event(&c, "EVENT_MN_FALLS_VOYAGEURS_ARRIVAL"));
    Ok(())
}
/// Returning to the keeper or artist should reveal the specific outstanding
/// clue, including the horn action (not just reading), without setting it.
#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_two_lights_visible_reminders_follow_actual_missing_receipt() -> Result<()> {
    let (root,r)=load();
    let keeper="MnR11SplitRockLighthouseQuarters";
    let keeper_script="MnR11SplitRockLighthouseCaretaker";
    let artist="MnGrandMaraisArtistHouse";
    let artist_script="MnGrandMaraisArtistHouseArtist";
    const START: &[&str]=&["LIGHT_START"];
    const CLIFF: &[&str]=&["LIGHT_START","LIGHT_SPLIT"];
    const HORN: &[&str]=&["LIGHT_START","LIGHT_SPLIT","LIGHT_HORN"];
    const ALL: &[&str]=&["LIGHT_START","LIGHT_SPLIT","LIGHT_HORN","LIGHT_MARAIS"];
    const DONE: &[&str]=&["LIGHT_START","LIGHT_SPLIT","LIGHT_HORN","LIGHT_MARAIS","LIGHT_DONE"];
    const FLAGS: &[&str]=&["LIGHT_START","LIGHT_SPLIT","LIGHT_HORN","LIGHT_MARAIS","LIGHT_DONE","LIGHT_CHOICE","LIGHT_PRIZE"];
    for (room,script,seeded,label,expected) in [
        (keeper,keeper_script,START,"MnWqnKeeperCliffText","telescope"),
        (keeper,keeper_script,CLIFF,"MnWqnKeeperHornText","say YES"),
        (keeper,keeper_script,HORN,"MnWqnKeeperHarborText","GRAND MARAIS"),
        (keeper,keeper_script,ALL,"MnWqnKeeperArtistText","ARTIST HOUSE"),
        (keeper,keeper_script,DONE,"MnWqnKeeperRewardText","PACK"),
        (artist,artist_script,START,"MnWqnArtistSplitText","telescope"),
        (artist,artist_script,CLIFF,"MnWqnArtistHornText","say YES"),
        (artist,artist_script,HORN,"MnWqnArtistMaraisText","telescope"),
    ] {
        let (mut c,face)=open(&root,&r,room,script,seeded)?;
        let before=quantity(&c,"WATER_STONE");
        page(&mut c,label);
        let mut seen=Vec::<String>::new();
        for _ in 0..64 {
            c.wait_frames(128)?;
            let snap=c.snapshot()?;
            let Some(text)=snap.ui.text.as_ref() else {break};
            if text.label!=label {break}
            if let Some(page)=text.asm_text.as_ref() {
                if seen.last()!=Some(page) {
                    seen.push(page.clone());
                    let name=format!("{label}-p{:02}",seen.len());
                    eprintln!("NATIVE LIGHTHOUSE REMINDER {name}: {}",page.replace('\n'," | "));
                    c=art(c,&name)?;
                }
            }
            press(&mut c,A);
        }
        let visible=seen.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(visible.contains(expected),"{label}: {visible}");
        if matches!(label,"MnWqnKeeperArtistText" | "MnWqnKeeperRewardText") {
            assert!(visible.contains("southwest of the") && visible.contains("POKEMON CENTER"),"{label}: {visible}");
        }
        finish(&mut c);
        assert_eq!(before,quantity(&c,"WATER_STONE"));
        for flag in FLAGS { assert_eq!(has(&c,flag),seeded.contains(flag)); }
        // Reopening is a durable reminder, not a transient invitation or
        // a quest reward. The keeper's original lore follows as usual.
        talk(&mut c,face);
        page(&mut c,label);
        finish(&mut c);
        for flag in FLAGS { assert_eq!(has(&c,flag),seeded.contains(flag)); }
    }
    Ok(())
}

#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn north_quest_two_lights_observations_and_saved_harbor_choice() -> Result<()> {
    let (root, r) = load();
    let (mut c, _) = open(
        &root,
        &r,
        "MnR11SplitRockLighthouseQuarters",
        "MnR11SplitRockLighthouseCaretaker",
        &[],
    )?;
    choice(&mut c, true);
    finish(&mut c);
    assert!(has(&c, "LIGHT_START"));
    let (mut c, _) = open(
        &root,
        &r,
        "MnR11SplitRockLighthouseLantern",
        "MnR11SplitRockLighthouseTelescope",
        &["LIGHT_START"],
    )?;
    page(&mut c, "MnWqnSplitScopeText");
    c = art(c, "north-quest-09-cliff-telescope")?;
    finish(&mut c);
    assert!(has(&c, "LIGHT_SPLIT"));
    let (mut c, face) = open(
        &root,
        &r,
        "MnR11SplitRockLighthouse",
        "MnR11SplitRockFogExhibit",
        &["LIGHT_START", "LIGHT_SPLIT"],
    )?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!has(&c, "LIGHT_HORN"));
    talk(&mut c, face);
    choice(&mut c, true);
    finish(&mut c);
    assert!(has(&c, "LIGHT_HORN"));
    let (mut c, _) = open(
        &root,
        &r,
        "MnGrandMaraisLighthouseLantern",
        "MnGrandMaraisLighthouseTelescope",
        &["LIGHT_START", "LIGHT_SPLIT", "LIGHT_HORN"],
    )?;
    page(&mut c, "MnWqnMaraisScopeText");
    c = art(c, "north-quest-10-harbor-telescope")?;
    // The Artist House is not a named outdoor Guide landmark. Authenticate
    // the actual doorway southwest of the clinic, then cold-read the clue.
    let town=&r.data().maps["MnGrandMarais"];
    assert!(town.events.warps.iter().any(|w|(w.x,w.y)==(9,15)
        && w.target_map_constant=="MN_GRAND_MARAIS_ARTIST_HOUSE"));
    assert!(town.events.warps.iter().any(|w|(w.x,w.y)==(15,9)
        && w.target_map_constant=="MN_GRAND_MARAIS_POKECENTER"));
    let before=quantity(&c,"WATER_STONE");
    super::winona::cinematic_read(&mut c,"MnWqnMaraisScopeText",
        &["harbor light","horn findings","ARTIST HOUSE southwest of the POKEMON CENTER"]);
    assert!(has(&c, "LIGHT_MARAIS"));
    assert!(!has(&c,"LIGHT_DONE") && !has(&c,"LIGHT_PRIZE"));
    assert_eq!(quantity(&c,"WATER_STONE"),before);
    let (mut c, face) = open(
        &root,
        &r,
        "MnGrandMaraisArtistHouse",
        "MnGrandMaraisArtistHouseArtist",
        &["LIGHT_START", "LIGHT_SPLIT", "LIGHT_HORN", "LIGHT_MARAIS"],
    )?;
    let before = quantity(&c, "WATER_STONE");
    select_menu(&mut c, None)?;
    finish(&mut c);
    assert!(!has(&c, "LIGHT_DONE"));
    talk(&mut c, face);
    select_menu(&mut c, Some(1))?;
    page(&mut c, "MnWqnArtistHarborText");
    c = art(c, "north-quest-11-harbor-postcard")?;
    finish(&mut c);
    assert!(has(&c, "LIGHT_DONE") && has(&c, "LIGHT_PRIZE"));
    assert!(!has(&c, "LIGHT_CHOICE"));
    assert_eq!(quantity(&c, "WATER_STONE"), before + 1);
    c = continued(c, &root, &r, "north-two-lights");
    talk(&mut c, face);
    page(&mut c, "MnWqnArtistReturnHarborText");
    finish(&mut c);
    assert_eq!(quantity(&c, "WATER_STONE"), before + 1);
    assert!(!event(&c, "EVENT_MN_GRAND_MARAIS_SIGNAL"));
    Ok(())
}

/// The native optical panel is readable from real public floor and reports
/// the correct station regardless of Grand Marais's independent repair.
#[test]
#[ignore = "requires integrated external Minnesota pack; local checkpoint fixtures only"]
fn split_rock_optical_panel_keeps_local_identity_after_harbor_repair() -> Result<()> {
    let (root, r) = load();
    let split = "MnR11SplitRockLighthouseLantern";
    let alias = r.data().script_text_body_for_map(split, "MnR11SplitRockLighthouseSignalPanelAfterText")?;
    let alias_words = alias.commands.iter().flat_map(|c| c.args.iter()).cloned().collect::<Vec<_>>().join(" ");
    assert!(alias_words.contains("FRESNEL LENS") && alias_words.contains("cliff beacon"));
    assert!(!alias_words.contains("HARBOR SIGNAL"));
    const FLAG: &str = "EVENT_MN_GRAND_MARAIS_SIGNAL";
    for repaired in [false, true] {
        for (map, script, label, expected) in [
            (
                "MnR11SplitRockLighthouseLantern",
                "MnR11SplitRockLighthouseSignalPanel",
                "MnR11SplitRockLighthouseSignalPanelText",
                &["FRESNEL LENS", "cliff beacon", "open water"][..],
            ),
            (
                "MnGrandMaraisLighthouseLantern",
                "MnGrandMaraisLighthouseSignalPanel",
                if repaired { "MnGrandMaraisLighthouseSignalPanelAfterText" } else { "MnGrandMaraisLighthouseSignalPanelText" },
                if repaired { &["HARBOR SIGNAL OK."][..] } else { &["Await harbor feed."][..] },
            ),
        ] {
            let mut opened = None;
            for (stand, face) in candidates(&r, map, script)? {
                let mut c = fixture(&root, &r, map, stand);
                c.shell.shell.session_mut().state_mut().flags.set_event_flag(FLAG, repaired)?;
                mark_runtime_snapshot_dirty(&mut c.shell);
                press(&mut c, face);
                if c.shell.shell.current_overworld_interaction_checked()?.is_some_and(|i| i.script == script) {
                    press(&mut c, A);
                    opened = Some(c);
                    break;
                }
            }
            let mut c = opened.with_context(|| format!("unreachable optical panel {map}"))?;
            super::winona::cinematic_read(&mut c, label, expected);
            assert_eq!(event(&c, FLAG), repaired);
            assert!(!has(&c, "LIGHT_SPLIT") && !has(&c, "LIGHT_MARAIS"));
        }
    }
    Ok(())
}


/// A single authentic local Moorhead quest lineage (no campaign/seeded quest receipts).
#[test]
#[ignore = "requires integrated external Minnesota pack; localized native interaction and battle"]
fn moorhead_grain_lot_actual_dock_sorter_choice_and_consensual_native_battle() -> Result<()> {
    use crystal_assets::moorhead_grain_adventure::{START,DOCK,SORTER,SAFE,WON,PRIZE};
    const TOWN:&str="MnMoorhead";
    const ROOM:&str="MnWcnMoorheadGrainExchange";
    const CLERK:&str="MnWcnMoorheadScaleClerk";
    const WORKER:&str="MnWcnMoorheadDockWorker";
    const SCIENTIST:&str="MnWcnMoorheadGrainExchangeTalk1";
    const EXHIBIT:&str="MnWcnMoorheadGrainExchangeRead0";
    let (root,r)=load();
    assert_eq!(point(&r,TOWN,CLERK)?,(29,33));
    assert_eq!(point(&r,TOWN,WORKER)?,(12,29));
    assert_eq!(point(&r,ROOM,EXHIBIT)?,(5,3));
    assert_eq!(point(&r,ROOM,SCIENTIST)?,(8,9));
    // The pending emote runtime receipt must retain the exact actor token,
    // not a LAST_TALKED alias rewritten by native event dispatch.
    assert_eq!(r.data().maps[TOWN].scripts["MnGrainCorrect"][1]["args"], serde_json::json!(["EMOTE_HAPPY", CLERK, "12"]));
    let trainer=r.data().trainers.get("MN_GRAIN_LOT_NELL").context("native local scientist")?;
    assert_eq!(trainer.trainer_class,"SCIENTIST");
    assert_eq!(trainer.party.iter().map(|p|(p.species.as_str(),p.level)).collect::<Vec<_>>(),[("RICELING",32),("CROWSCARE",31)]);
    let (start,face)=candidates(&r,TOWN,CLERK)?[0];
    let mut c=fixture(&root,&r,TOWN,start);
    let move_to=|c:&mut VisibleShellController,map:&str,script:&str|->Result<GameButton>{
        let (at,dir)=candidates(&r,map,script)?[0];walk(c,&r,at); Ok(dir)
    };
    talk(&mut c,face);page(&mut c,"MnGrainOfferText");choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,START));
    talk(&mut c,face);choice(&mut c,true);page(&mut c,"MnGrainAcceptText");finish(&mut c);
    assert!(event(&c,START)&&!event(&c,DOCK)&&!event(&c,SORTER));
    // A premature return gives an explicit direction, not the decision.
    talk(&mut c,face);page(&mut c,"MnGrainNeedDockText");finish(&mut c);
    let dir=move_to(&mut c,TOWN,WORKER)?;talk(&mut c,dir);page(&mut c,"MnGrainDockWitnessText");finish(&mut c);
    assert!(event(&c,DOCK)&&!event(&c,SORTER));
    walk(&mut c,&r,(19,32));super::winona::enter_room(&mut c,Up,ROOM);
    let dir=move_to(&mut c,ROOM,SCIENTIST)?;talk(&mut c,dir);page(&mut c,"MnWcnMoorheadGrainExchangeTalk1Text");finish(&mut c);
    assert!(!event(&c,SAFE)&&!event(&c,WON));
    let dir=move_to(&mut c,ROOM,EXHIBIT)?;talk(&mut c,dir);page(&mut c,"MnWcnMoorheadGrainExchangeRead0Text");page(&mut c,"MnGrainSampleText");finish(&mut c);
    assert!(event(&c,SORTER)&&!event(&c,SAFE));
    walk(&mut c,&r,(8,12));travel(&mut c,Down,TOWN,(19,32));
    let dir=move_to(&mut c,TOWN,CLERK)?;talk(&mut c,dir);select_menu(&mut c,None)?;finish(&mut c);assert!(!event(&c,SAFE));
    talk(&mut c,dir);select_menu(&mut c,Some(0))?;page(&mut c,"MnGrainWrongText");finish(&mut c);assert!(!event(&c,SAFE));
    talk(&mut c,dir);select_menu(&mut c,Some(1))?;page(&mut c,"MnGrainCorrectText");finish(&mut c);assert!(event(&c,SAFE));
    walk(&mut c,&r,(19,32));super::winona::enter_room(&mut c,Up,ROOM);
    let dir=move_to(&mut c,ROOM,SCIENTIST)?;talk(&mut c,dir);page(&mut c,"MnGrainChallengeText");choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,WON)&&c.snapshot()?.battle.is_none());
    for s in ["CONTRAKETT","VOYAGEAR","VERNACAPE","MUSKETUNGE","OBELURK"] {
        c.shell.shell.add_party_pokemon(s,85,None,None,"CHRIS",1,Dv::from_non_hp(13,13,13,13))?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let before=quantity(&c,"TM_SUNNY_DAY");
    talk(&mut c,dir);choice(&mut c,true);
    assert!(super::rochester_earned::try_battle(&mut c,&r,"MN_GRAIN_LOT_NELL",WON));
    finish(&mut c);assert!(event(&c,WON)&&event(&c,PRIZE));assert_eq!(quantity(&c,"TM_SUNNY_DAY"),before+1);
    c=continued(c,&root,&r,"moorhead-grain-actual-win");
    for flag in [START,DOCK,SORTER,SAFE,WON,PRIZE]{assert!(event(&c,flag),"persist {flag}")}
    let dir=move_to(&mut c,ROOM,SCIENTIST)?;talk(&mut c,dir);page(&mut c,"MnGrainAfterText");finish(&mut c);
    assert_eq!(quantity(&c,"TM_SUNNY_DAY"),before+1);assert!(c.snapshot()?.battle.is_none());
    Ok(())
}


/// A consented four-mark physical dry-carry course. No story receipts seeded.
#[test]
#[ignore = "requires integrated external Minnesota pack; local actual movement and Continue only"]
fn detroit_shorecraft_actual_visible_four_cross_walk_and_earned_protect_tm() -> Result<()> {
    use crystal_assets::detroit_shorecraft_drill::{START,RIB,PADDLE,SW,NW,NE,SE,PRIZE};
    const ROOM:&str="MnWcnDetroitShorecraftExchange";
    const HOST:&str="MnWcnDetroitShorecraftExchangeTalk1";
    const RIBS:&str="MnWcnDetroitShorecraftExchangeRead0";
    const RACK:&str="MnWcnDetroitShorecraftExchangeRead1";
    let (root,r)=load();
    // The real room and physical props remain exactly where the source art
    // places them, and every new trigger is a visible unblocked floor cross.
    assert_eq!(point(&r,ROOM,HOST)?,(11,8));
    assert_eq!(point(&r,ROOM,RIBS)?,(7,5));
    assert_eq!(point(&r,ROOM,RACK)?,(11,3));
    let m=&r.data().maps[ROOM];
    assert_eq!(m.scripts["MnShorecraftReward"][0]["args"], serde_json::json!(["EMOTE_HAPPY", HOST, "12"]));
    for (at,script) in [((6,8),"MnShorecraftSW"),((6,6),"MnShorecraftNW"),((9,6),"MnShorecraftNE"),((9,8),"MnShorecraftSE")] {
        assert_eq!(collision(&r,m,at),Some("FLOOR"));
        assert_eq!(m.events.coord_events.iter().filter(|e|e.script_name==script&&(e.x as i16,e.y as i16)==at).count(),1);
    }
    let mut c=fixture(&root,&r,"MnDetroitLakes",(7,18));
    super::winona::enter_room(&mut c,Up,ROOM);
    let approach=|c:&mut VisibleShellController,script:&str|->Result<GameButton>{let (at,dir)=candidates(&r,ROOM,script)?[0];walk(c,&r,at);Ok(dir)};
    let dir=approach(&mut c,HOST)?;talk(&mut c,dir);page(&mut c,"MnShorecraftOfferText");choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,START));
    walk(&mut c,&r,(6,8));assert!(!event(&c,SW));
    let dir=approach(&mut c,HOST)?;talk(&mut c,dir);choice(&mut c,true);page(&mut c,"MnShorecraftAcceptText");finish(&mut c);
    assert!(event(&c,START)&&!event(&c,RIB));
    // The wrong exhibit remains its original service until the first lesson.
    let dir=approach(&mut c,RACK)?;talk(&mut c,dir);page(&mut c,"MnWcnDetroitShorecraftExchangeRead1Text");finish(&mut c);assert!(!event(&c,PADDLE));
    let dir=approach(&mut c,RIBS)?;talk(&mut c,dir);page(&mut c,"MnWcnDetroitShorecraftExchangeRead0Text");page(&mut c,"MnShorecraftRibText");finish(&mut c);assert!(event(&c,RIB));
    let dir=approach(&mut c,RACK)?;talk(&mut c,dir);page(&mut c,"MnShorecraftRackText");finish(&mut c);assert!(event(&c,PADDLE));
    // An upper-right cross visited too early has no consequence. We move
    // around the right edge then the bottom row to the true start.
    walk(&mut c,&r,(9,6));assert!(!event(&c,NE)&&!event(&c,SW));
    walk(&mut c,&r,(9,9));walk(&mut c,&r,(6,9));
    let step=|c:&mut VisibleShellController,button:GameButton,at:(i16,i16),label:&str,receipt:&str|->Result<()>{
        for _ in 0..8 {if (c.snapshot()?.overworld.tile.x,c.snapshot()?.overworld.tile.y)==at {break}press(c,button);}
        assert_eq!((c.snapshot()?.overworld.tile.x,c.snapshot()?.overworld.tile.y),at,"actual native practice cross");
        page(c,label);finish(c);assert!(event(c,receipt));Ok(())
    };
    step(&mut c,Up,(6,8),"MnShorecraftSWStepText",SW)?;
    walk(&mut c,&r,(6,7));step(&mut c,Up,(6,6),"MnShorecraftNWStepText",NW)?;
    c=continued(c,&root,&r,"detroit-shorecraft-midcourse");
    assert!(event(&c,START)&&event(&c,RIB)&&event(&c,PADDLE)&&event(&c,SW)&&event(&c,NW)&&!event(&c,NE));
    walk(&mut c,&r,(8,6));step(&mut c,Right,(9,6),"MnShorecraftNEStepText",NE)?;
    walk(&mut c,&r,(9,7));step(&mut c,Down,(9,8),"MnShorecraftSEStepText",SE)?;
    let before=quantity(&c,"TM_PROTECT");
    let dir=approach(&mut c,HOST)?;talk(&mut c,dir);page(&mut c,"MnShorecraftRewardText");finish(&mut c);
    assert!(event(&c,PRIZE));assert_eq!(quantity(&c,"TM_PROTECT"),before+1);
    c=continued(c,&root,&r,"detroit-shorecraft-earned");
    for receipt in [START,RIB,PADDLE,SW,NW,NE,SE,PRIZE]{assert!(event(&c,receipt),"persist {receipt}")}
    let dir=approach(&mut c,HOST)?;talk(&mut c,dir);page(&mut c,"MnShorecraftAfterText");finish(&mut c);
    assert_eq!(quantity(&c,"TM_PROTECT"),before+1);assert!(c.snapshot()?.battle.is_none());
    Ok(())
}

/// Real resident cold reads at independent local checkpoints; existing
/// optional scenes and services, no story receipts or battle required.
#[test]
#[ignore = "requires integrated external Minnesota pack; local resident dialogue only"]
fn north_resident_landmarks_and_seasonal_fishing_hints_are_visible() -> Result<()> {
    let (root, r) = load();
    for (map, actor, at, hour, label, words) in [
        ("MnGrandRapids", "MN_NEIGHBOR_RAPIDS_REMINDER", (28,22), 12, "MN_NEIGHBOR_RAPIDS_REMINDERText", &["JOTLET", "ARLO", "LOGGING MUSEUM northwest"][..]),
        ("MnGrandRapids", "MN_NEIGHBOR_RAPIDS_NAILS", (16,30), 12, "MN_NEIGHBOR_RAPIDS_NAILSText", &["TACONIB", "MILLWRIGHT HALL", "north of the Mart", "recall a lost move"][..]),
        ("MnGrandRapids", "MN_NEIGHBOR_RAPIDS_LINES", (21,34), 22, "MN_NEIGHBOR_RAPIDS_LINESText", &["PINGLET", "lake freezes", "small ice holes"][..]),
        ("MnInternationalFalls", "MN_FALLS_PLOW_DRIVER", (15,15), 12, "MN_FALLS_PLOW_DRIVERText", &["WARMING HOUSE", "south of the WEATHER STATION"][..]),
        ("MnInternationalFalls", "MN_FALLS_THERMOMETER_KEEPER", (7,17), 12, "MN_FALLS_THERMOMETER_KEEPERText", &["minus sign", "northeast", "WEATHER STATION beyond the Mart"][..]),
    ] {
        assert_eq!(point(&r, map, actor)?, at);
        // NAILS is scheduled MORNING|DAY; LINES is NIGHT-only. Use
        // the production RTC change + same map-entry roster refresh as the
        // existing neighborhood camera fixtures, not a visibility override.
        let approaches = candidates(&r, map, actor)?;
        assert!(!approaches.is_empty(), "real dry public tile for {map}/{actor}");
        let mut opened = None;
        for (stand, face) in approaches {
            let mut local = fixture(&root, &r, map, stand);
            local.shell.shell.update_clock_from_datetime(
                crystal_core::systems::time::GameDate::new(2000, 1, 1), hour, 0, 0,
            )?;
            super::overworld_explorer::refresh_street_roster(&mut local);
            press(&mut local, face);
            if local.shell.shell.current_overworld_interaction_checked()?.is_some_and(|i| i.script == actor) {
                press(&mut local, A);
                opened = Some(local);
                break;
            }
        }
        let mut c = opened.with_context(|| format!("scheduled public facing tile for {map}/{actor} at {hour}:00"))?;
        super::winona::cinematic_read(&mut c, label, words);
        assert!(c.snapshot()?.battle.is_none());
    }
    Ok(())
}
