use crystal_core::input::GameButton::{A, B, Left, Right, Start};
use crystal_core::northstar::Angling;
use crystal_core::northstar::weather::Weather;

use super::derby;
use super::line::{Event, Line, Stage, Tackle};
use super::water::{Habitat, Slot, Water};

/// Render the individual guide art from the live catalog, including time
/// substitutions. The contact sheet uses an empty personal record book.
pub(in crate::bevy_shell) fn field_guide(
    shell: &super::BevyRuntimeShell,
) -> Vec<(String, Vec<u8>)> {
    use super::super::{Canvas, Visit};
    let data = shell.runtime.data();
    let mut names = std::collections::BTreeSet::<String>::new();
    // Catalogs may retain a parent edition's unused rod tables. Only water
    // referenced by a Minnesota map or its live swarm gets a guide portrait.
    let mut sites = data
        .maps
        .iter()
        .filter(|(id, _)| id.starts_with("Mn"))
        .filter_map(|(_, map)| map.attributes.fishing_group.as_deref())
        .collect::<std::collections::BTreeSet<_>>();
    for rule in data.fishing.swarm_rules.values() {
        if sites.contains(rule.base_group.as_str()) {
            sites.insert(&rule.swarm_group);
        }
    }
    for group in sites
        .into_iter()
        .filter_map(|id| data.fishing.groups.get(id))
        .filter(|g| g.bite_threshold > 0)
    {
        for slot in group.rod_tables.values().flat_map(|r| &r.slots) {
            if let Some(id) = &slot.species {
                names.insert(id.clone());
            } else if let Some(entry) = slot
                .time_group
                .as_ref()
                .and_then(|token| data.fishing.time_groups.get(token))
            {
                names.insert(entry.day_species.clone());
                names.insert(entry.night_species.clone());
            }
        }
    }
    let local = names
        .into_iter()
        .filter(|name| name != "KETTLURK" && data.minnesota_dex_members().any(|id| id == *name))
        .collect::<Vec<_>>();
    let mut v = Visit::new(shell);
    let book = Angling::default();
    local
        .iter()
        .enumerate()
        .flat_map(|(index, name)| {
            v.art.load(&shell.asset_root, name, false);
            let mut c = Canvas::new(true);
            super::display::local(&mut c, &v, &local, index, &book);
            let mut pair = Canvas::new(true);
            super::display::comparison(&mut pair, &v, name);
            [
                (format!("guide-{name}"), c.0.pixels()),
                (format!("shape-{name}"), pair.0.pixels()),
            ]
        })
        .collect()
}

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
        let roster = match habitat {
            Habitat::Lake => ["PIKEMAN", "PIKELING"],
            Habitat::Ice => ["RIMEFOIL", "CRAPPELLER"],
            Habitat::Cavern => ["TRAPNACK", "CLINKLAW"],
            Habitat::Superior => ["BARBELISK", "SCUTLET"],
            Habitat::River => ["TORROUT", "RILLBOW"],
            Habitat::Reeds => ["HATCHRUSH", "MAYQUIP"],
        };
        for (slot, id) in site.pool.iter_mut().zip(roster) {
            slot.name = id.into();
        }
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
        for frame in 0..570 {
            let event = match line.stage {
                Stage::Aim if frame >= 15 && frame <= 18 && line.has_surface() => {
                    line.rod(crystal_core::input::GameButton::Up)
                }
                Stage::Aim if frame == 18 => {
                    line.rod(if super::water::behavior(roster[0]).depth > 73 {
                        crystal_core::input::GameButton::Down
                    } else {
                        crystal_core::input::GameButton::Up
                    })
                }
                Stage::Aim if line.landing_x() >= line.reach / 2 && frame > 20 => line.rod(A),
                Stage::Drift if frame % 14 == 0 => line.rod(A),
                Stage::Strike if line.age >= 18 => line.rod(A),
                Stage::Fight if frame % 11 == 0 => {
                    let button = if line.tension > 65 {
                        B
                    } else if line.counter > 0 && !line.surging() && !line.warning() {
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
            if tag == "lake" && frame == 20 {
                line.rod(Start);
                let mut paused = Canvas::new(true);
                display::lake(&mut paused, &visit, &line, &card);
                clips.push(("fishing-pace", vec![paused.0.pixels()]));
                line.rod(Start);
            }
            line.realtime(2);
            if matches!(line.stage, Stage::Lost(_) | Stage::Landed) && line.age >= 48 {
                break;
            }
        }
        if let Some(frame) = frames.last() {
            clips.push((
                match tag {
                    "lake" => "lake-result",
                    "ice" => "ice-result",
                    "superior" => "superior-result",
                    "wetland" => "wetland-result",
                    "river" => "river-result",
                    _ => "cavern-result",
                },
                vec![frame.clone()],
            ));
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
                level: 18,
                group: "MN_TEST".into(),
                time: crystal_core::world::encounters::TimeOfDay::Day,
                roll: 0,
                base: 520,
                weight: 180,
            },
            Slot {
                name: "CRAPPELLER".into(),
                level: 23,
                group: "MN_TEST".into(),
                time: crystal_core::world::encounters::TimeOfDay::Day,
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
fn the_landed_swimmer_keeps_its_school_roll_and_adjusted_level() {
    let site = water();
    for seed in 0..90 {
        let mut line = Line::new(&site, 1, Tackle::Prism, Weather::Snow, seed);
        line.bind_levels(|level, roll| level + roll % 3);
        for i in 0..3 {
            line.target = i;
            let slot = line.catch();
            let expected = &site.pool[usize::from(slot.roll >= 180)];
            assert_eq!(slot.name, expected.name);
            assert_eq!(slot.name, line.swimmer(i).0);
            assert_eq!(slot.level, expected.level + slot.roll % 3);
            assert_eq!((&slot.group, slot.time), (&expected.group, expected.time));
        }
    }
}

#[test]
fn an_early_hook_or_a_full_timeout_never_starts_a_fight() {
    let mut line = line();
    line.stage = Stage::Nibble;
    assert_eq!(line.rod(A), Event::Nibble);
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
