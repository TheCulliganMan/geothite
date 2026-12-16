use crystal_core::input::GameButton::{A, B, Left, Right, Start};
use crystal_core::northstar::Angling;
use crystal_core::northstar::weather::Weather;

use super::derby;
use super::line::{Event, Line, Stage, Tackle};
use super::water::{Habitat, Slot, Water};

/// Isolated 30 fps art strips. Use the pack's actual silhouettes, the same
/// casting and tension simulation, and a private scorecard. No map, controller
/// or trainer state is opened by these captures.
pub(in crate::bevy_shell) fn previews(
    root: &crystal_assets::AssetRoot,
) -> Vec<(&'static str, Vec<Vec<u8>>)> {
    use super::super::{Art, Canvas, Visit};
    use super::display;
    use crystal_core::northstar::weather::{Region, Season, Sky};

    let mut clips = Vec::new();
    for (tag, habitat, region) in [
        ("lake", Habitat::Lake, Region::Lakes),
        ("ice", Habitat::Ice, Region::Lakes),
        ("superior", Habitat::Superior, Region::Superior),
        ("cavern", Habitat::Cavern, Region::Range),
        ("wetland", Habitat::Reeds, Region::Prairie),
        ("river", Habitat::River, Region::River),
    ] {
        let cold = habitat == Habitat::Ice;
        let sky = Sky {
            region,
            season: if cold { Season::Winter } else { Season::Summer },
            weather: if cold { Weather::Snow } else { Weather::Fair },
            hour: 14,
            depth: if cold { 3 } else { 0 },
        };
        let mut visit = Visit {
            art: Art::default(),
            sky,
            map: String::new(),
            clock: 0,
            reduced: false,
            text: false,
            partner: 0,
            visitor: None,
        };
        let mut site = water();
        site.habitat = habitat;
        site.current = habitat == Habitat::Superior;
        for slot in &site.pool {
            visit.art.load(root, &slot.name, false);
        }
        if site.current {
            visit.art.load(root, "KETTLURK", false);
        }
        let mut line = Line::new(&site, 1, Tackle::Spoon, sky.weather, 42);
        let mut frames = Vec::new();
        let mut card = derby::ResultCard::default();
        let mut log = Angling::default();
        for frame in 0..210 {
            let event = match line.stage {
                Stage::Aim if frame == 20 => line.rod(A),
                Stage::Strike if line.age >= 12 => line.rod(A),
                Stage::Fight if frame % 5 == 0 => {
                    let button = if line.tension > 68 {
                        B
                    } else if line.counter > 0 {
                        A
                    } else if line.pull_left() {
                        Right
                    } else {
                        Left
                    };
                    line.rod(button)
                }
                _ => Event::Quiet,
            };
            if event == Event::Land {
                card = derby::register(&mut log, &line);
            }
            visit.clock = frame * 2;
            let mut c = Canvas::new(true);
            display::lake(&mut c, &visit, &line, &card);
            frames.push(c.0.pixels());
            line.tick(2);
            if matches!(line.stage, Stage::Lost(_) | Stage::Landed) && line.age >= 48 {
                break;
            }
        }
        clips.push((tag, frames));
    }
    clips
}

fn water() -> Water {
    Water {
        pool: vec![
            Slot {
                name: "KEYPOUT".into(),
                roll: 0,
                base: 520,
                weight: 180,
            },
            Slot {
                name: "CRAPPELLER".into(),
                roll: 180,
                base: 810,
                weight: 76,
            },
        ],
        habitat: Habitat::Ice,
        current: false,
        bite: 140,
    }
}

fn line() -> Line {
    Line::new(&water(), 1, Tackle::Spoon, Weather::Snow, 42)
}

#[test]
fn same_rod_still_requires_the_original_species_and_slot() {
    let site = water();
    let mut rng = fastrand::Rng::with_seed(30);
    for _ in 0..90 {
        let mut slot = site.choose(&mut rng, true);
        assert!(site.still_here(&slot));
        slot.name = "KETTLURK".into();
        assert!(!site.still_here(&slot));
    }
}

#[test]
fn an_early_hook_or_a_full_timeout_never_starts_a_fight() {
    let mut line = line();
    line.stage = Stage::Nibble;
    assert_eq!(line.rod(A), Event::Spook("TOO SOON"));
    line.stage = Stage::Strike;
    assert_eq!(
        line.tick(line.window as usize),
        Event::Spook("MISSED THE BITE")
    );
}

#[test]
fn neutral_turns_reach_a_real_hook_and_directional_play_lands_it() {
    let mut line = line();
    line.tick(40);
    assert_eq!(line.rod(A), Event::Cast);
    assert_eq!(line.tick(38), Event::Splash);
    for _ in 0..60 {
        if line.stage == Stage::Strike {
            break;
        }
        line.tick(10);
    }
    assert_eq!(line.stage, Stage::Strike);
    assert_eq!(line.rod(A), Event::Hook);
    line.rod(Start);
    let paused = (line.total, line.distance, line.tension);
    line.tick(240);
    assert_eq!((line.total, line.distance, line.tension), paused);
    line.rod(Start);
    for _ in 0..100 {
        let button = if line.tension > 68 {
            B
        } else if line.counter == 0 {
            if line.pull_left() { Right } else { Left }
        } else {
            A
        };
        if line.rod(button) == Event::Land {
            break;
        }
        line.tick(10);
    }
    assert_eq!(line.stage, Stage::Landed);
    let mut records = Angling::default();
    derby::register(&mut records, &line);
    assert_eq!(records.through_ice, 1);
    assert_eq!(records.longest[&line.catch().name], line.length());
    let pending = records.pending;
    assert!(derby::register(&mut records, &line).medal.is_none());
    assert_eq!(records.pending, pending);
}

#[test]
fn excessive_pull_and_intentional_slack_have_different_failures() {
    let mut line = line();
    line.stage = Stage::Fight;
    line.tension = 94;
    assert_eq!(line.rod(A), Event::Spook("LINE SNAPPED"));
    let mut other = Line::new(&water(), 0, Tackle::Berry, Weather::Snow, 12);
    other.stage = Stage::Fight;
    other.tension = 14;
    assert_eq!(other.rod(B), Event::Spook("TOO MUCH SLACK"));
}
