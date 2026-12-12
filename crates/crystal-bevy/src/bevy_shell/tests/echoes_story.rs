//! Local fixtures at two Echoes conversations. No player save is opened.
use std::path::PathBuf;
use std::sync::OnceLock;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life;
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::r10_gallery::{continue_save, settle};
use super::winona::{at, press};

const REPLY: &str = "EVENT_MN_ANSWERED_KETTLURK";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const BEDROOM: &str = "MnWinonaHome2F";
const INTAKE: &str = "MnBoundaryIntake";

fn load() -> &'static (AssetRoot, CrystalRuntime) {
    static INPUT: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    INPUT.get_or_init(|| {
        let path =
            PathBuf::from(std::env::var_os("CRYSTAL_ECHOES_PACK").expect("Echoes test pack"))
                .canonicalize()
                .expect("external Echoes pack");
        let root = AssetRoot::new(path.parent().expect("pack parent"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(path).expect("verified Echoes pack"),
        )
        .expect("Echoes runtime");
        (root, runtime)
    })
}

fn setup(map: &str, tile: (i16, i16), flags: &[&str]) -> VisibleShellController {
    let (root, runtime) = load();
    let mut c = interior_life::fixture(root, runtime, map, tile);
    let state = c.shell.shell.session_mut().state_mut();
    for flag in flags {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("fixture flag");
    }
    if map == INTAKE {
        let partner = runtime
            .data()
            .create_pokemon("POUCHID", 5, Dv::default())
            .expect("partner");
        state.storage.party.pokemon[0] = Some(partner);
        state.sync_party_from_storage();
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK with the Winona sketchbook"]
fn echoes_story_sketchbook_remembers_first_choice_and_allows_both_pages() {
    let starter = "EVENT_MN_STARTER_RECEIVED";
    let title = "EVENT_MN_LEAGUE_CHAMPION";
    for (flag, label) in [
        ("EVENT_MN_WINONA_CHIKORITA", "MnEchoesPouchidText"),
        ("EVENT_MN_WINONA_CYNDAQUIL", "MnEchoesKindlitText"),
        ("EVENT_MN_WINONA_TOTODILE", "MnEchoesBirchitText"),
    ] {
        let mut c = setup(BEDROOM, (2, 3), &[starter, flag]);
        talk(&mut c, GameButton::Left);
        page(&mut c, label);
        settle(&mut c, "first page");

        let mut c = setup(BEDROOM, (2, 3), &[starter, flag, RESTORED, title]);
        let before = c.shell.shell.session().state().clone();
        for (first, expected) in [(false, "MnEchoesLastText"), (true, label)] {
            talk(&mut c, GameButton::Left);
            page(&mut c, "MnWinonaCousinChampionText");
            choice(&mut c, first);
            page(&mut c, expected);
            settle(&mut c, "champion illustration");
            at(&mut c, BEDROOM, (2, 3));
        }
        let after = c.shell.shell.session().state();
        assert_eq!(after.flags, before.flags);
        assert_eq!(after.bag, before.bag);
        assert_eq!(after.storage.party, before.storage.party);
    }
    for (flags, label) in [
        (vec![starter], "MnWinonaCousinStarterText"),
        (vec![RESTORED], "MnWinonaCousinRestoredText"),
        (vec![RESTORED, REPLY], "MnEchoesRipplesText"),
    ] {
        let mut c = setup(BEDROOM, (2, 3), &flags);
        talk(&mut c, GameButton::Left);
        page(&mut c, label);
        settle(&mut c, "sketchbook memory");
        press(&mut c, GameButton::Start);
        assert!(c.snapshot().expect("menu after dialogue").ui.menu.is_some());
    }
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK with the Kettlurk reply"]
fn echoes_story_both_replies_survive_continue_and_leave_the_rescue_intact() {
    let (root, runtime) = load();
    for answer in [false, true] {
        let mut c = setup(
            INTAKE,
            (18, 18),
            &["EVENT_MN_ARC_LINK_SENT", "EVENT_MN_REED_BOUNDARY_DEFEATED"],
        );
        for _ in 0..8 {
            press(&mut c, GameButton::Up);
            if c.snapshot().expect("intake arrival").ui.text_window_open {
                break;
            }
        }
        page(&mut c, "MnArcIntakeSeenText");
        choice(&mut c, answer);
        page(
            &mut c,
            if answer {
                "MnEchoesAnswerText"
            } else {
                "MnEchoesWaitText"
            },
        );
        assert!(!event(&c, REPLY), "acknowledge the decision first");
        settle(&mut c, "Verdigrim exposure");
        at(&mut c, INTAKE, (19, 11));
        assert!(event(&c, "EVENT_MN_VERDIGRIM_COUNTER_CURRENT"));
        assert!(!event(&c, "EVENT_MN_VERDIGRIM_DRILL_STOPPED"));
        assert_eq!(event(&c, REPLY), answer);
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        assert_eq!(event(&c, REPLY), answer);
        for tile in [(17, 12), (21, 20), (13, 12)] {
            walk(&mut c, runtime, tile);
            talk(&mut c, GameButton::Up);
            choice(&mut c, true);
            if tile != (13, 12) {
                settle(&mut c, "intake control");
            }
        }
        page(&mut c, "MnArcIntakeEscapeText");
        let mut rings = false;
        for _ in 0..64 {
            let snapshot = c.snapshot().expect("rescue conversation");
            let label = snapshot.ui.text.as_ref().map(|t| t.label.as_str());
            if label == Some("MnArcIntakeDoneText") {
                break;
            }
            rings |= label == Some("MnEchoesCurrentText");
            press(&mut c, GameButton::A);
        }
        assert_eq!(rings, answer, "the rings respond to a tap");
        assert!(event(&c, "EVENT_MN_KETTLURK_RELEASED"));
        assert!(!event(&c, RESTORED), "wait for the crew count");
        settle(&mut c, "all crew accounted for");
        assert!(event(&c, RESTORED));
        assert!(event(&c, "EVENT_MN_VERDIGRIM_CONTAINED"));
        assert!(!event(&c, "EVENT_MN_VERDIGRIM_CAUGHT"));
    }
}
