//! Native checkpoints for the late cinematic overlay. No new story receipt is
//! manufactured by these fixtures. The freight encounter and rack handoff use
//! the production input controller, including actual battles and map warps.
use super::super::{RuntimeBadgeRegion, mark_runtime_snapshot_dirty};
use super::northstar_ice_lair::{event, page, save, walk};
use super::winona::{at, finish, travel};
use super::{interior_life, minneapolis, rochester_earned};
use anyhow::Result;
use crystal_core::input::GameButton::{Down, Up};
use crystal_core::models::Dv;

const DEPOT: &str = "EVENT_MN_DEPOT_CLEARED";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
const GUARD: &str = "EVENT_MN_N2_NORTH_BELL_GUARD_WON";
const SHIP: &str = "EVENT_MN_N2_NORTH_BELL_CLEARED";

#[test]
#[ignore = "requires the external Minnesota pack and private checkpoint directory"]
fn cinematic_late_native_freight_battle_retreat_and_legacy() -> Result<()> {
    let (root, r, _) = interior_life::load();
    for legacy in [true, false] {
        let mut c = interior_life::fixture(&root, &r, "MnDuluthOreDeck", (18, 7));
        for index in 0..7 {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, index)?;
        }
        let state = c.shell.shell.session_mut().state_mut();
        state.flags.set_event_flag(DEPOT, true)?;
        if legacy {
            state.flags.set_event_flag(SIGNAL, true)?;
        }
        for species in ["BANKMAW", "PITCHWICK"] {
            let pokemon = r.data().create_pokemon(species, 50, Dv::default())?;
            assert!(state.storage.party.add_pokemon(pokemon));
        }
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c, Up, "MnDuluthOreHold", (8, 10));
        if legacy {
            finish(&mut c);
            assert!(!event(&c, GUARD) && !event(&c, SHIP));
        } else {
            page(&mut c, "MnN2LateFreightText");
            let hold=&r.data().maps["MnDuluthOreHold"];
            for (label,words) in [
                ("MnN2LateFreightText",["LODE wants the ore beneath the lakes", "ICE wants the shore houses empty"]),
                ("MnN2LateFreightWon",["first pumps are already drawing water", "won't stop for a piece of paper"]),
            ] {
                let actual=hold.script_text_bodies[label].commands.iter().filter_map(|row|row.args.first())
                    .map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
                for word in words {assert!(actual.contains(word),"actual mandatory {label} must expose {word:?}");}
            }

            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-north-bell-freight-guard")?;
            assert!(!event(&c, GUARD) && !event(&c, SHIP) && !event(&c, SIGNAL));
            assert!(rochester_earned::try_battle(
                &mut c,
                &r,
                "MN_N2_NORTH_BELL_GUARD",
                GUARD
            ));
            // The production earned-battle driver finishes its actual
            // post-battle scene, including the captain's acknowledgement.
            finish(&mut c);
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-north-bell-hold-after-proof")?;
            assert!(event(&c, GUARD) && event(&c, SHIP));
            assert!(
                !event(&c, SIGNAL),
                "only the harbor receiver may grant the signal"
            );
            c = save(&mut c, &root, &r, "n2-freight");
        }
        at(&mut c, "MnDuluthOreHold", (8, 10));
        travel(&mut c, Down, "MnDuluthOreDeck", (18, 7));
        finish(&mut c);
        travel(&mut c, Up, "MnDuluthOreHold", (8, 10));
        finish(&mut c);
        assert_eq!(event(&c, SHIP), !legacy);
        assert_eq!(event(&c, SIGNAL), legacy);
    }
    Ok(())
}

#[test]
#[ignore = "isolated actual harbor receiver checkpoints, no full campaign"]
fn cinematic_harbor_distress_cue_sends_gale_before_radio_and_intake() -> Result<()> {
    use crystal_core::input::GameButton::Right;
    use super::northstar_ice_lair::talk;
    const WORKSHOP:&str="MnDuluthHarborWorkshop";
    const ALERT:&str="EVENT_MN_RADIO_ICE_ALERT";
    const CLEAR:&str="EVENT_MN_RADIO_ICE_CLEAR";
    const LINK:&str="EVENT_MN_ARC_LINK_SENT";
    const RESTORED:&str="EVENT_MN_SURVEY_RESTORED";
    let (root,r,_)=interior_life::load();
    let maps=&r.data().maps;
    let connects=|map:&str,dir:&str,target:&str|maps[map].attributes.connections.iter().any(|e|e.direction==dir&&e.target_map==target);
    assert!(connects("MnDuluth","north","MnR11C00R03"));
    assert!(connects("MnR11C00R03","north","MnR11C00R02"));
    assert!(connects("MnR11C00R02","west","MnElyShorePass"));
    assert!(connects("MnR11C00R02","north","MnR11C00R01")&&connects("MnR11C00R01","north","MnR11C00R00"));
    assert!(connects("MnR11C00R00","east","MnR11C01R00")&&connects("MnR11C01R00","east","MnGrandMarais"));
    assert!(maps["MnBoundaryWaters"].events.warps.iter().any(|w|
        (w.x,w.y)==(43,20) && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnBoundaryWatersSurveyShelter")));
    assert!(maps["MnBoundaryWatersSurveyShelter"].events.warps.iter().any(|w|
        (w.x,w.y)==(13,8) && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnBoundaryLanding")));
    let stages=[
        (vec![],"MnOverhaulHarborDirectionsText",&["GALE","ROUTE 11 north","SPLIT ROCK","Don't turn west onto ELY SHORE PASS","turn east along the coast to GRAND MARAIS","GALE will meet you as you enter town"][..]),
        (vec![SIGNAL],"MN_HARBOR_RECEIVERDoneText",&["GALE","meet you as you enter town","ROUTE 11 north","turn east along the coast to GRAND MARAIS"][..]),
        (vec![SIGNAL,ALERT],"MnN2LateHarborAlarmActiveText",&["fake dam warning","MINA at UNION DEPOT","JOSIE","return to GALE"][..]),
        (vec![SIGNAL,ALERT,CLEAR],"MnN2LateHarborRadioClearText",&["she will meet you when you return to GRAND MARAIS","WEST through the shore gate","ROUTE 12","north fork","CANOE LANDING","CEDAR TACKLE"][..]),
        (vec![SIGNAL,ALERT,CLEAR,LINK],"MnHarborIntakeReturnText",&["CEDAR TACKLE","east shore","paddle rack","southeast","B1 FREIGHT LANDING"][..]),
        (vec![SIGNAL,ALERT,CLEAR,LINK,RESTORED],"MnHarborSurveyReturnText",&[][..]),
    ];
    for (prior,label,words) in stages {
        let mut c=interior_life::fixture(&root,&r,WORKSHOP,(10,5));
        for i in 0..7 {c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?;}
        for flag in [DEPOT,SHIP].into_iter().chain(prior.iter().copied()) {
            c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);c.wait_frames(48)?;
        assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id("MN_HARBOR_RECEIVER")?,
            crystal_core::world::map::TilePosition::new(11,5));
        talk(&mut c,Right);
        page(&mut c,label);
        assert_eq!(event(&c,SIGNAL),prior.contains(&SIGNAL),"mandatory signal follows direction read");
        super::winona::cinematic_read(&mut c,label,words);
        assert!(event(&c,SIGNAL));
        for flag in [ALERT,CLEAR,LINK,RESTORED] {assert_eq!(event(&c,flag),prior.contains(&flag),"receiver conversation granted {flag}");}
        assert!(!event(&c,"EVENT_MN_SURVEY_CHIEF_DEFEATED"));
        assert!(!c.shell.shell.session().state().badges.johto[7]);
    }
    Ok(())
}

#[test]
#[ignore = "requires the external Minnesota pack"]
fn cinematic_late_cedar_legacy_chief_auto_reveals_real_stairs() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Enter from the shop's front door, with an old save paused immediately
    // after its real Hale battle but before anyone found the paddle rack.
    let mut c = interior_life::fixture(&root, &r, "MnBoundaryWatersSurveyShelter", (8, 10));
    for index in 0..7 {
        c.shell
            .shell
            .award_badge(RuntimeBadgeRegion::Johto, index)?;
    }
    {
        let state = c.shell.shell.session_mut().state_mut();
        for flag in [
            SIGNAL,
            "EVENT_MN_RADIO_ICE_ALERT",
            "EVENT_MN_RADIO_ICE_CLEAR",
            "EVENT_MN_SURVEY_CHIEF_DEFEATED",
        ] {
            state.flags.set_event_flag(flag, true)?;
        }
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    // Exit then re-enter with production joypad movement. The actual front
    // door goes to the current parent map (no guessed exterior coordinate).
    travel(&mut c, Down, "MnBoundaryWaters", (43, 20));
    finish(&mut c);
    travel(&mut c, Up, "MnBoundaryWatersSurveyShelter", (8, 11));
    page(&mut c, "MnN2LateCedarRevealText");
    let shelter = &r.data().maps["MnBoundaryWatersSurveyShelter"];
    let spoken = |label: &str| shelter.script_text_bodies[label].commands.iter()
        .filter_map(|row| row.args.first())
        .map(|line| line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    let reveal = spoken("MnN2LateCedarRevealText");
    assert!(reveal.contains("too shallow for the rescue boat"));
    assert!(reveal.contains("paddle rack in the southeast hides the stairs"));
    assert_witness(&c, "MN_BOUNDARY_SURVEY_ASSISTANT", (11, 8))?;
    let closed = c.shell.shell.session().overworld().map.metatile_at(6, 4);
    assert_ne!(closed, Some(10));
    assert!(!event(&c, "EVENT_MN_ARC_LINK_SENT"));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-cedar-assistant-reveals-rack")?;
    page(&mut c, "MnCedarOpenedText");
    assert!(spoken("MnCedarOpenedText").contains("southeast stairs down to B1 FREIGHT LANDING"));
    assert_witness(&c, "MN_BOUNDARY_SURVEY_ASSISTANT", (11, 8))?;
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(6, 4), Some(10));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-cedar-assistant-open-rack")?;
    finish(&mut c);
    assert_witness(&c, "MN_BOUNDARY_SURVEY_ASSISTANT", (3, 3))?;
    c = super::winona::continued(c, &root, &r, "cedar-assistant-rack-return");
    assert_witness(&c, "MN_BOUNDARY_SURVEY_ASSISTANT", (3, 3))?;
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(6, 4), Some(10));
    assert!(event(&c, "EVENT_MN_BASIN_LATCH"));
    assert!(event(&c, "EVENT_MN_ARC_LINK_SENT"));
    assert!(!event(&c, "EVENT_MN_SURVEY_RESTORED"));
    walk(&mut c, &r, (13, 7));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-cedar-actual-open-stairs")?;
    travel(&mut c, Down, "MnBoundaryLanding", (43, 68));
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_LANDING_SEEN"));
    Ok(())
}

#[test]
#[ignore = "requires the external Minnesota pack"]
fn cinematic_late_shore_alarm_first_clinic_arrival_and_legacy_cedar_origin() -> Result<()> {
    use super::northstar_ice_lair::talk;
    use crystal_core::input::GameButton::Right;
    let (root, r, _) = interior_life::load();
    for legacy in [false, true] {
        let mut c = if legacy {
            interior_life::fixture(&root, &r, "MnBoundaryWatersSurveyShelter", (8, 5))
        } else {
            interior_life::fixture(&root, &r, "MnGrandMaraisPokecenter", (3, 6))
        };
        for i in 0..7 {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
        }
        let state = c.shell.shell.session_mut().state_mut();
        for flag in [DEPOT, SIGNAL] {
            state.flags.set_event_flag(flag, true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        if legacy {
            // The old direct Cedar checkpoint must retain its own radio
            // command body; Grand Marais cinematic actors are not on this map.
            talk(&mut c, Right);
            page(&mut c, "MnRadioAlarmText");
        } else {
            travel(&mut c, Down, "MnGrandMarais", (15, 9));
            page(&mut c, "MnN2LateMaraisShoreWitnessText");
            let witness = r.data().maps["MnGrandMarais"]
                .script_text_bodies["MnN2LateMaraisShoreWitnessText"].commands.iter()
                .filter_map(|row| row.args.first())
                .map(|line| line.trim_matches('"')).collect::<Vec<_>>().join(" ");
            assert!(witness.contains("Grandpa is at the shore station"));
            assert!(witness.contains("GALE from shore rescue. She'll know if the warning is real"));
            assert_witness(&c, "MNGRANDMARAIS_NPC3", (13, 11))?;
            assert!(!event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
            page(&mut c, "MnN2LateMaraisAlarmText");
            let warning = r.data().maps["MnGrandMarais"].script_text_bodies["MnN2LateMaraisAlarmText"]
                .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
            // The rewritten warning is shorter, but its two complete identical
            // repetitions are still the evidence that Gale recognizes. Keep
            // the exact native word order and count, not a generic sneeze test.
            let looped = "RADIO: Dam break! All shore stations evacuate at once! ...Achoo!";
            assert_eq!(warning.matches(looped).count(),2,"the actual alarm must repeat the same audible clue: {warning}");
            assert_eq!(warning.matches("RADIO:").count(),2,"no extra or different radio warning: {warning}");
            let clue = warning.rsplit_once(looped).expect("second exact alarm").1;
            assert!(clue.contains("GALE: Same sneeze twice. That's MINA in the spring DRILL."),
                "Gale recognizes the repeated recording: {clue}");
            assert!(clue.contains("They cut the word 'practice'!"),
                "the warning is an edited drill, not unexplained evidence: {clue}");
            assert!(clue.contains("It's coming from UNION DEPOT. Get to MINA in SAINT PAUL."),
                "the mandatory clue tells the player exactly where to go: {clue}");
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-grand-marais-gale-alarm")?;
        }
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        if legacy {
            finish(&mut c);
        } else {
            super::winona::cinematic_read(
                &mut c,
                "MnN2LateMaraisAlarmText",
                &["spring DRILL", "practice", "UNION DEPOT", "MINA", "ranger", "Get to MINA", "SAINT PAUL"],
            );
        }
        assert!(event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_CLEAR"));
        if !legacy {
            assert_witness(&c, "MNGRANDMARAIS_NPC3", (12, 11))?;
            let c = super::winona::continued(c, &root, &r, "shore-alarm-witness-return");
            assert_witness(&c, "MNGRANDMARAIS_NPC3", (12, 11))?;
            assert!(event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        }
    }
    Ok(())
}

fn assert_witness(
    c: &super::super::VisibleShellController,
    actor: &str,
    at: (i16, i16),
) -> Result<()> {
    use crystal_core::world::map::TilePosition;
    let world = c.shell.shell.session().overworld();
    let object = world
        .objects
        .iter()
        .find(|o| o.object_identifier.as_deref() == Some(actor))
        .unwrap_or_else(|| panic!("missing resident {actor}"));
    assert!(world.is_object_visible(object));
    assert_eq!(
        world.object_runtime_tile_by_id(actor)?,
        TilePosition::new(at.0, at.1)
    );
    Ok(())
}

/// Local checkpoint at the actual Saint Paul station after the shore alarm.
/// The radio staff callback has already relocated the waiting passenger;
/// verify the resident returns to that *emergency* station, not the source.
#[test]
#[ignore = "requires external native Minnesota pack"]
fn cinematic_late_depot_native_evacuee_returns_after_mina() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &r, "MnStPaul", (8, 9));
    for i in 0..7 {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    for flag in [DEPOT, SIGNAL, "EVENT_MN_RADIO_ICE_ALERT"] {
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    travel(&mut c, Up, "MnStPaulUnionDepot", (15, 23));
    page(&mut c, "MnN2LateDepotPassengerWitnessText");
    assert_witness(&c, "MN_ST_PAUL_DEPOT_WAITING_PASSENGER", (15, 20))?;
    assert!(!event(&c, "EVENT_MN_N2_DEPOT_INTRO_SEEN"));
    super::winona::cinematic_read(
        &mut c,
        "MnN2LateDepotText",
        &["MINA", "REED opened the WEST mail stairs", "ICE took the studio", "real warning on air", "rangers can go back", "sorting clerk downstairs"],
    );
    assert!(event(&c, "EVENT_MN_N2_DEPOT_INTRO_SEEN"));
    assert!(!event(&c, "EVENT_MN_RADIO_ICE_CLEAR"));
    assert_witness(&c, "MN_ST_PAUL_DEPOT_WAITING_PASSENGER", (13, 16))?;
    let c = super::winona::continued(c, &root, &r, "depot-evacuee-before-mail-stairs");
    assert!(event(&c, "EVENT_MN_N2_DEPOT_INTRO_SEEN"));
    assert_witness(&c, "MN_ST_PAUL_DEPOT_WAITING_PASSENGER", (13, 16))?;
    Ok(())
}

/// A migrated player already in the late intake may retain ALERT but should
/// never see a stale station emergency or move a non-relocated passenger.
#[test]
#[ignore = "requires external native Minnesota pack"]
fn cinematic_late_retired_depot_does_not_replay_or_move_passenger() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &r, "MnStPaul", (8, 9));
    for i in 0..7 {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    for flag in [
        DEPOT,
        SIGNAL,
        "EVENT_MN_RADIO_ICE_ALERT",
        "EVENT_MN_INTAKE_FIRST_SEEN",
    ] {
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    travel(&mut c, Up, "MnStPaulUnionDepot", (15, 23));
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_N2_DEPOT_INTRO_SEEN"));
    assert_witness(&c, "MN_ST_PAUL_DEPOT_WAITING_PASSENGER", (12, 20))?;
    assert!(event(&c, "EVENT_MN_INTAKE_FIRST_SEEN"));
    assert!(!event(&c, "EVENT_MN_RADIO_ICE_CLEAR"));
    Ok(())
}

/// Native Route 13 seam, not a teleport into a cinematic. Eino steps into
/// sight, indicates the town to the south, and returns to his trail post.
#[test]
#[ignore = "requires external native Minnesota pack"]
fn cinematic_late_ely_north_arrival_eino_points_south() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let receipt = "EVENT_MN_N2_ELY_ARRIVAL_SEEN";
    // The native League road connection declares the two south-edge
    // lanes (34,31)/(35,31) -> Ely (24,0)/(25,0); the old y127 was
    // outside the actual route. Cross the first lane by real input.
    let mut c = interior_life::fixture(&root, &r, "MnR13C00R02", (34, 31));
    for i in 0..8 {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    for e in ["EVENT_MN_SURVEY_RESTORED", "EVENT_MN_GYM_8_DEFEATED"] {
        state.flags.set_event_flag(e, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    travel(&mut c, Down, "MnEly", (24, 0));
    page(&mut c, "MnN2LateEinoArrivalText");
    assert_witness(&c, "MN_ELY_EINO", (23, 2))?;
    assert!(!event(&c, receipt));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "ely-north-eino")?;
    super::winona::cinematic_read(&mut c, "MnN2LateEinoArrivalText", &["SOUTH", "town square", "LEAGUE", "CASEY", "red carpet", "nurse on the left", "supply clerk on the right"]);
    assert!(event(&c, receipt));
    assert_witness(&c, "MN_ELY_EINO", (21, 5))?;
    let mut c = super::winona::continued(c, &root, &r, "ely-eino-north-return");
    assert!(event(&c, receipt));
    assert_witness(&c, "MN_ELY_EINO", (21, 5))?;
    travel(&mut c, Down, "MnEly", (24, 1));
    walk(&mut c, &r, (25, 14));
    travel(&mut c, Up, "MnLeagueLobby", (11, 17));
    assert!(!event(&c, "EVENT_MN_LEAGUE_RUN_ACTIVE"));
    Ok(())
}

#[test]
#[ignore = "targeted native east Shore Pass arrival and actual League lobby"]
fn cinematic_ely_east_arrival_names_the_red_carpet_and_lobby_services() -> Result<()> {
    use crystal_core::input::GameButton::Left;
    let (root,r,_)=interior_life::load();
    let mut c=interior_life::fixture(&root,&r,"MnElyShorePass",(0,14));
    for index in 0..8 { c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,index)?; }
    for flag in ["EVENT_MN_SURVEY_RESTORED","EVENT_MN_GYM_8_DEFEATED"] {
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    travel(&mut c,Left,"MnEly",(39,14));
    page(&mut c,"MnN2LateElyArrivalText");
    assert!(!event(&c,"EVENT_MN_N2_ELY_ARRIVAL_SEEN"));
    super::winona::cinematic_read(&mut c,"MnN2LateElyArrivalText",&["SHORE PASS", "road WEST", "Blue roof", "red carpet", "nurse is on the left", "supply clerk is on the right", "CASEY"]);
    assert!(event(&c,"EVENT_MN_N2_ELY_ARRIVAL_SEEN"));
    assert!(!event(&c,"EVENT_MN_LEAGUE_RUN_ACTIVE"));
    walk(&mut c,&r,(25,14));travel(&mut c,Up,"MnLeagueLobby",(11,17));
    let lobby=&r.data().maps["MnLeagueLobby"];
    assert!(lobby.objects.iter().any(|o|o.script=="MnLeagueNurse" && (o.x,o.y)==(4,6)));
    assert!(lobby.objects.iter().any(|o|o.script=="MnLeagueClerk" && (o.x,o.y)==(19,6)));
    assert!(!event(&c,"EVENT_MN_LEAGUE_RUN_ACTIVE"));
    Ok(())
}

#[test]
#[ignore = "real return flight and actual clinic exit after cleared broadcast; no dungeon replay"]
fn cinematic_gale_all_clear_reunites_real_student_before_cedar_handoff() -> Result<()> {
    use super::northstar_ice_lair::{choice,talk};
    use crystal_core::input::GameButton::Left;
    const CLEAR:&str="EVENT_MN_RADIO_ICE_CLEAR";
    const HANDOFF:&str="EVENT_MN_N2_GALE_RESCUE_HANDOFF";
    const STUDENT:&str="MNGRANDMARAIS_NPC3";
    let (root,r,_)=interior_life::load();
    assert_cedar_rescue_landmarks(&r)?;
    let map=&r.data().maps["MnGrandMarais"];
    assert!(map.scripts.contains_key("MnN2LateMaraisShoreReturnAct"));
    assert!(map.objects.iter().any(|o|o.object_identifier.as_deref()==Some(STUDENT)&&(o.x,o.y)==(12,11)));
    for flight in [true,false] {
        let mut c=if flight {interior_life::fixture(&root,&r,"MnStPaul",(7,9))}
            else {interior_life::fixture(&root,&r,"MnGrandMaraisPokecenter",(3,6))};
        for i in 0..7 {c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?;}
        let state=c.shell.shell.session_mut().state_mut();
        for flag in [DEPOT,SIGNAL,"EVENT_MN_RADIO_ICE_ALERT",CLEAR] {state.flags.set_event_flag(flag,true)?;}
        mark_runtime_snapshot_dirty(&mut c.shell);
        assert!(!event(&c,HANDOFF));
        if flight {
            talk(&mut c,Left);page(&mut c,"MnRadioPilotText");choice(&mut c,false);finish(&mut c);
            at(&mut c,"MnStPaul",(7,9));assert!(!event(&c,HANDOFF));
            talk(&mut c,Left);choice(&mut c,true);
        } else {
            travel(&mut c,Down,"MnGrandMarais",(15,9));
        }
        page(&mut c,"MnN2LateMaraisShoreReturnText");
        at(&mut c,"MnGrandMarais",(15,if flight {11}else{9}));
        assert_witness(&c,STUDENT,(13,11))?;
        assert!(event(&c,CLEAR));assert!(!event(&c,HANDOFF));
        assert!(!event(&c,"EVENT_MN_SURVEY_RESTORED"));
        if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
            let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
            let name=if flight {"29-gale-grandpa-flight"} else {"29-gale-grandpa-clinic"};
            c.save(dir.join(format!("{name}.crystalsave")))?;
            c=minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR",name)?;
        }
        page(&mut c,"MnN2LateGaleHandoffText");
        assert_witness(&c,STUDENT,(13,11))?;
        assert!(!event(&c,HANDOFF));
        super::winona::cinematic_read(&mut c,"MnN2LateGaleHandoffText",&["false alarm","rangers are returning","station hasn't answered","BOUNDARY WATERS","shores empty","intake at work","CEDAR TACKLE","HALE","EAST","NORTH road","GRAND MARAIS",
            "Go WEST through the shore gate","ROUTE 12","not up the Kettle steps","north fork by the ranger hut","CANOE LANDING sign west"]);
        assert_witness(&c,STUDENT,(12,11))?;
        assert!(event(&c,HANDOFF));assert!(!event(&c,"EVENT_MN_SURVEY_RESTORED"));
        assert!(!event(&c,"EVENT_MN_GYM_8_DEFEATED"));
        c=super::winona::continued(c,&root,&r,"gale-student-home");
        assert_witness(&c,STUDENT,(12,11))?;
        assert!(event(&c,HANDOFF));
        assert!(!c.snapshot()?.ui.text_window_open);
    }
    Ok(())
}

/// Match the rescue instructions to the actual native connections and visible
/// landmarks. The two water routes are not interchangeable westward seams.
fn assert_cedar_rescue_landmarks(r:&crystal_runtime::CrystalRuntime) -> Result<()> {
    let maps=&r.data().maps;
    for (from,side,to) in [
        ("MnGrandMarais","north","MnMaraisCedarApproach"),
        ("MnMaraisCedarApproach","west","MnR12C00R01"),
        ("MnR12C00R01","north","MnR12C00R00"),
        ("MnR12C00R00","west","MnBoundaryWaters"),
        ("MnR12C00R01","west","MnR13C00R00"),
    ] {
        assert!(maps[from].attributes.connections.iter()
            .any(|e| e.direction==side && e.target_map==to),"native rescue seam {from}/{side}/{to}");
    }
    let warp=|map:&str,xy:(u16,u16),target:&str| maps[map].events.warps.iter().any(|w|
        (w.x,w.y)==xy && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|to|to==target));
    for y in [14,15] {
        assert!(warp("MnMaraisCedarApproach",(24,y),"MnGrandMaraisShoreGate"));
        assert!(warp("MnMaraisCedarApproach",(19,y),"MnGrandMaraisShoreGate"));
    }
    for x in [12,13] {
        assert!(warp("MnMaraisCedarApproach",(x,4),"MnDevilsKettle"),"north stairs are an optional different place");
    }
    assert!(warp("MnR12C00R00",(49,45),"MnR12RangerHut"));
    let upper=&maps["MnR12C00R00"];
    let lower=&maps["MnR12C00R01"];
    assert!(upper.events.bg_events.iter().any(|e|(e.x,e.y)==(5,27)));
    assert!(lower.events.bg_events.iter().any(|e|(e.x,e.y)==(61,5)));
    for (map,label,expected) in [
        (upper,"MN_R12_SIGN_06Text","CANOE LANDING"),
        (lower,"MN_R12_SIGN_01Text","BASECAMP north"),
    ] {
        let text=map.script_text_bodies[label].commands.iter()
            .filter_map(|cmd|cmd.args.first()).map(|s|s.trim_matches('"')).collect::<Vec<_>>().join(" ");
        assert!(text.contains(expected),"actual sign body: {text}");
    }
    for y in [19,20] {
        assert!(warp("MnBoundaryWaters",(43,y),"MnBoundaryWatersSurveyShelter"));
    }
    Ok(())
}

#[test]
#[ignore = "actual north coastal road after the cleared broadcast; no dungeon replay"]
fn cinematic_cedar_fallback_names_west_gate_and_upper_fork_without_new_progress() -> Result<()> {
    const CLEAR:&str="EVENT_MN_RADIO_ICE_CLEAR";
    const HANDOFF:&str="EVENT_MN_N2_GALE_RESCUE_HANDOFF";
    const LABEL:&str="MnN2LateCedarApproachText";
    let (root,r,_)=interior_life::load();
    assert_cedar_rescue_landmarks(&r)?;
    for lane in 0..2i16 {
        let mut c=interior_life::fixture(&root,&r,"MnGrandMarais",(i16::try_from(18+lane)?,0));
        for i in 0..7 {c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?;}
        for flag in [DEPOT,SIGNAL,"EVENT_MN_RADIO_ICE_ALERT",CLEAR] {
            c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        assert!(!event(&c,HANDOFF));
        // The real edge, not a scripted text injection, triggers the fallback
        // if the player crosses without having heard Gale's city scene.
        travel(&mut c,Up,"MnMaraisCedarApproach",(26+lane,23));
        c.wait_frames(512)?;
        assert_eq!(c.snapshot()?.ui.text.as_ref().map(|t|t.label.as_str()),Some(LABEL));
        assert!(!event(&c,HANDOFF));
        super::winona::cinematic_read(&mut c,LABEL,&["WEST through the shore gate","ROUTE 12",
            "north steps lead to Devil's Kettle","north fork by the ranger hut","CANOE LANDING sign west",
            "BOUNDARY WATERS","HALE","CEDAR TACKLE"]);
        assert!(event(&c,HANDOFF));
        assert!(!event(&c,"EVENT_MN_SURVEY_CHIEF_DEFEATED"));
        assert!(!event(&c,"EVENT_MN_SURVEY_RESTORED"));
        assert!(!event(&c,"EVENT_MN_GYM_8_DEFEATED"));
        // Re-enter the same road on the real coastal seam; shared handoff
        // remains one-shot rather than an extra required gate or cutscene.
        travel(&mut c,Down,"MnGrandMarais",(18+lane,0));
        travel(&mut c,Up,"MnMaraisCedarApproach",(26+lane,23));
        c.wait_frames(128)?;
        assert!(!c.snapshot()?.ui.text_window_open);
        assert!(event(&c,HANDOFF));
    }
    Ok(())
}
