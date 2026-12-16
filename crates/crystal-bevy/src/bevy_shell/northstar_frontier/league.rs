//! Competition rules, fixed course draws and exhibition teams.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::battle::{damage::Weather, double_trainers};
use crystal_core::models::{self, Dv, LearnedMove, Move, Pokemon, PokemonSpecies, Trainer};
use crystal_core::northstar::frontier::{Entrant, Tour, Venue};
use crystal_core::state::GameState;

pub(super) struct Site {
    pub name: &'static str,
    pub badge: &'static str,
    pub keeper: &'static str,
    pub guide: [&'static str; 4],
    pub welcome: &'static str,
    pub victory: &'static str,
    pub defeat: &'static str,
}

pub(super) fn site(venue: Venue) -> &'static Site {
    match venue {
        Venue::Lodge => &Site {
            name: "BATTLE LODGE",
            badge: "TIMBER",
            keeper: "MN_GYM_7",
            guide: [
                "BRING 3 FOR FIVE SINGLES",
                "FULL HEAL AFTER EACH WIN",
                "CLEAR AGAIN TO KEEP YOUR",
                "WIN STREAK AND RAISE BP",
            ],
            welcome: "Five seats by the fire. Each one has a challenger.",
            victory: "Take my chair by the fire. You earned the Timber pin.",
            defeat: "Leave your boots by the door. We'll deal you back in.",
        },
        Venue::Mine => &Site {
            name: "BATTLE MINE",
            badge: "PICKAXE",
            keeper: "MN_GYM_2",
            guide: [
                "BRING 3 FOR FOUR TUNNELS",
                "HP AND PP CARRY FORWARD",
                "SPRING HEALS 35 PERCENT",
                "ORE PATH EARNS 4 MORE BP",
            ],
            welcome: "Follow the blue lamp for water. Red leads into the ore.",
            victory: "You found the daylight. That pick belonged to my crew.",
            defeat: "Follow the lanterns home. We'll keep the headlamp lit.",
        },
        Venue::Lab => &Site {
            name: "BATTLE LAB",
            badge: "HELIX",
            keeper: "MN_LEAGUE_3",
            guide: [
                "DRAFT 3 OF SIX RENTALS",
                "FOUR SINGLE BATTLES",
                "AFTER A WIN YOU CAN TRADE",
                "ONE FOR A BEATEN RIVAL",
            ],
            welcome: "Look at the moves before you decide. These six work in pairs.",
            victory: "You saw a team where I only saw data. Keep the Helix.",
            defeat: "Try the other three. Match their moves and cover a weakness.",
        },
        Venue::Arena => &Site {
            name: "BATTLE ARENA",
            badge: "TANDEM",
            keeper: "MN_MP_CLUB_COACH_INEZ",
            guide: [
                "REGISTER 4 IN PAIR ORDER",
                "FOUR DOUBLE BATTLES",
                "FIRST TWO LEAD TOGETHER",
                "FULL HEAL BETWEEN PAIRS",
            ],
            welcome: "Hear those two beats? That's the count to send both out.",
            victory: "Four hearts on one beat. Take this Tandem medal.",
            defeat: "Try a new opening pair. Who covers your lead?",
        },
        Venue::Lighthouse => &Site {
            name: "LIGHTHOUSE",
            badge: "BEACON",
            keeper: "MN_GYM_8",
            guide: [
                "BRING 3 FOR SIX FLOORS",
                "CLIMB FROM LV46 TO LV56",
                "WEATHER LASTS FIVE TURNS",
                "CHECK THE FORECAST FIRST",
            ],
            welcome: "The wind turns with the lens. Watch the sky at every landing.",
            victory: "Look down. The whole shore can see your signal.",
            defeat: "Wait out the squall. It always breaks by morning.",
        },
        Venue::Grandstand => &Site {
            name: "GRANDSTAND",
            badge: "LAUREL",
            keeper: "MN_CHAMPION",
            guide: [
                "REGISTER A FULL PARTY",
                "EIGHT SEEDS ONE WINNER",
                "PICK 4 FOR EACH ROUND",
                "SCOUT THEIR LINEUP FIRST",
            ],
            welcome: "Eight names on the board. The crowd is chanting yours.",
            victory: "That cheer shook the roof. The Laurel is yours, Champion.",
            defeat: "They stood for you. Let's put on another show next time.",
        },
    }
}

pub(super) fn weather(venue: Venue, round: u8) -> Weather {
    if venue != Venue::Lighthouse {
        return Weather::None;
    }
    match round {
        0 | 3 => Weather::Rain,
        1 | 4 => Weather::Sun,
        _ => Weather::Sandstorm,
    }
}

pub(super) fn forecast(venue: Venue, round: u8) -> &'static str {
    match weather(venue, round) {
        Weather::None => "CLEAR",
        Weather::Sun => "SUN",
        Weather::Rain => "RAIN",
        Weather::Sandstorm => "SAND",
    }
}

pub(super) fn seed(state: &GameState, venue: Venue) -> u32 {
    let attempts = state.northstar.frontier.results[venue as usize].starts;
    mix(u32::from(state.player_id) ^ attempts.wrapping_mul(127) ^ ((venue as u32 + 1) << 24))
}

fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

/// The same pack-backed legal move builder serves opponents and rentals.
/// Keep two native attacks, coverage, then an available tactical option.
fn loadout(data: &GameDataSet, mon: &mut Pokemon) -> Result<()> {
    let profile = &mon.species;
    let lessons = data
        .learnsets
        .get(&profile.id)
        .context("missing league learnset")?;
    let mut pool: Vec<_> = lessons
        .iter()
        .filter(|lesson| lesson.0 <= mon.level)
        .filter_map(|lesson| data.moves.get(&lesson.1))
        .chain(
            profile
                .tmhm_learnset
                .iter()
                .filter_map(|id| data.moves.get(id)),
        )
        .filter(|m| {
            m.pp > 0
                && !matches!(
                    m.name.as_str(),
                    "SELFDESTRUCT"
                        | "EXPLOSION"
                        | "TELEPORT"
                        | "ROAR"
                        | "WHIRLWIND"
                        | "FUTURE_SIGHT"
                )
        })
        .collect();
    let score = |m: &Move| u32::from(m.power.min(115)) * u32::from(m.accuracy.max(1));
    pool.sort_by_key(|m| std::cmp::Reverse(score(m)));
    let mut selected: Vec<&Move> = Vec::new();
    for kind in [&profile.type1, &profile.type2] {
        if let Some(&m) = pool.iter().find(|m| &m.move_type == kind && m.power > 1)
            && !selected.contains(&m)
        {
            selected.push(m);
        }
    }
    for &m in &pool {
        if selected.len() >= 3 {
            break;
        }
        if m.power > 1 && !selected.iter().any(|a| a.move_type == m.move_type) {
            selected.push(m);
        }
    }
    if let Some(&m) = pool.iter().find(|m| {
        matches!(
            m.name.as_str(),
            "SLEEP_POWDER"
                | "THUNDER_WAVE"
                | "CONFUSE_RAY"
                | "RECOVER"
                | "SWORDS_DANCE"
                | "LEECH_SEED"
                | "LIGHT_SCREEN"
                | "REFLECT"
                | "SYNTHESIS"
                | "TOXIC"
                | "GLARE"
        )
    }) {
        selected.push(m);
    }
    for m in pool {
        if selected.len() >= 4 {
            break;
        }
        if !selected.contains(&m) {
            selected.push(m);
        }
    }
    if selected.iter().any(|m| m.power > 1) {
        mon.moves = selected
            .iter()
            .map(|m| LearnedMove {
                name: m.name.clone(),
                current_pp: m.pp,
                pp_ups: 0,
            })
            .collect();
    }
    ensure!(
        !mon.moves.is_empty(),
        "no Frontier loadout for {}",
        profile.id
    );
    Ok(())
}

fn eligible<'a>(data: &'a GameDataSet) -> Vec<&'a PokemonSpecies> {
    data.minnesota_dex_members()
        .filter_map(|id| data.pokemon.get(id))
        .filter(|species| {
            let b = &species.base_stats;
            let total =
                b.hp + b.attack + b.defense + b.speed + b.special_attack + b.special_defense;
            (395..600).contains(&total)
        })
        .collect()
}

fn draw(
    data: &GameDataSet,
    seed: u32,
    level: u8,
    size: usize,
    theme: &str,
) -> Result<Vec<Pokemon>> {
    let mut choices = eligible(data);
    ensure!(
        choices.len() >= size,
        "not enough eligible Minnesota partners"
    );
    choices.sort_by_key(|p| mix(seed ^ u32::from(p.int_id)));
    // A themed lead gives the forecast and fork choices tactical meaning.
    if let Some(i) = choices
        .iter()
        .position(|p| p.type1 == theme || p.type2 == theme)
    {
        choices.swap(i, 0);
    }
    let mut families = BTreeSet::new();
    let mut chosen = Vec::with_capacity(size);
    for species in &choices {
        if families.insert(species.type1.as_str()) {
            chosen.push(*species);
            if chosen.len() == size {
                break;
            }
        }
    }
    if chosen.len() < size {
        for species in choices {
            if !chosen.contains(&species) {
                chosen.push(species);
            }
            if chosen.len() == size {
                break;
            }
        }
    }
    chosen
        .into_iter()
        .enumerate()
        .map(|(i, species)| {
            let mut mon = build(data, species, level, Dv::from_non_hp(13, 13, 13, 13))?;
            loadout(data, &mut mon)?;
            let held = [
                "LEFTOVERS",
                "MIRACLEBERRY",
                "QUICK_CLAW",
                "FOCUS_BAND",
                "GOLD_BERRY",
                "SCOPE_LENS",
            ];
            let item = held[(seed as usize + i) % held.len()];
            if data.items.contains_key(item) {
                mon.item = Some(item.into());
            }
            Ok(mon)
        })
        .collect()
}

fn build(data: &GameDataSet, species: &PokemonSpecies, level: u8, dvs: Dv) -> Result<Pokemon> {
    models::create_pokemon_from_known_dvs(
        species,
        level,
        dvs,
        &data.learnsets,
        &data.moves,
        &data.growth_rates,
    )
    .with_context(|| format!("build {} for the Frontier", species.id))
}

pub(super) fn register(mon: &Pokemon) -> Entrant {
    Entrant {
        species: mon.species.id.clone(),
        nickname: mon.nickname.clone(),
        dvs: mon.dvs,
        moves: mon.moves.clone(),
        item: mon.item.clone(),
        happiness: mon.happiness,
        hp: mon.hp,
    }
}

pub(super) fn partner(data: &GameDataSet, card: &Entrant, heal: bool) -> Result<Pokemon> {
    ensure!(
        data.minnesota_dex_members()
            .any(|name| name == card.species),
        "inactive Minnesota entrant"
    );
    let species = data
        .pokemon
        .get(&card.species)
        .context("missing regional species")?;
    let mut mon = build(data, species, 50, card.dvs)?;
    mon.moves.clone_from(&card.moves);
    for slot in &mut mon.moves {
        let definition = data
            .moves
            .get(&slot.name)
            .context("missing registered move")?;
        let max = models::max_move_pp(definition.pp, slot.pp_ups);
        slot.current_pp = if heal { max } else { slot.current_pp.min(max) };
    }
    mon.nickname.clone_from(&card.nickname);
    mon.happiness = card.happiness;
    if let Some(item) = &card.item {
        ensure!(data.items.contains_key(item), "missing registered item");
        mon.item = Some(item.clone());
    }
    if !heal {
        mon.hp = card.hp.min(mon.max_hp);
    }
    Ok(mon)
}

pub(super) fn draft(data: &GameDataSet, state: &GameState, venue: Venue) -> Result<Vec<Pokemon>> {
    if venue == Venue::Lab {
        return draw(data, seed(state, venue), 50, 6, "");
    }
    state
        .storage
        .party
        .pokemon
        .iter()
        .flatten()
        .filter(|m| {
            !m.is_egg
                && !m.moves.is_empty()
                && m.mail.is_none()
                && data
                    .minnesota_dex_members()
                    .any(|name| name == m.species.id)
        })
        .map(|m| partner(data, &register(m), true))
        .collect()
}

pub(super) struct Round {
    pub trainer_id: String,
    pub name: String,
    pub team: Vec<Pokemon>,
    pub level: u8,
    pub boss: bool,
}

fn hosts(data: &GameDataSet, venue: Venue, seed: u32) -> Result<Vec<&Trainer>> {
    let mut hosts: Vec<_> = data
        .trainers
        .trainers
        .values()
        .filter(|t| {
            t.trainer_id.starts_with("MN_")
                && !t.party.is_empty()
                && double_trainers::is_double_trainer(&t.trainer_class, &t.trainer_id)
                    == (venue == Venue::Arena)
                && t.trainer_id != site(venue).keeper
                && !t.trainer_id.contains("REMATCH")
                && !t.trainer_id.contains("CHAMPION")
        })
        .collect();
    ensure!(!hosts.is_empty(), "no trainers for this format");
    // Trainer keys are in frozen lexical order. A seed picks each opponent
    // once before wrapping, including the public eight-slot bracket.
    hosts.sort_by_key(|t| {
        t.trainer_id
            .bytes()
            .fold(seed, |s, b| mix(s ^ u32::from(b)))
    });
    Ok(hosts)
}

pub(super) fn bracket(data: &GameDataSet, tour: &Tour) -> Result<Vec<String>> {
    let field = hosts(data, tour.venue, tour.seed)?;
    let mut slots = vec!["YOU".into()];
    for i in 0..6 {
        slots.push(field[i % field.len()].name.to_uppercase());
    }
    slots.push(
        data.trainers
            .trainers
            .get(site(tour.venue).keeper)
            .context("missing tournament champion")?
            .name
            .to_uppercase(),
    );
    Ok(slots)
}

pub(super) fn round(data: &GameDataSet, tour: &Tour, number: u8, ore: bool) -> Result<Round> {
    let venue = tour.venue;
    let boss = number + 1 == venue.rounds();
    let host = if boss {
        data.trainers
            .trainers
            .get(site(venue).keeper)
            .context("missing Frontier guardian")?
    } else {
        let pool = hosts(data, venue, tour.seed)?;
        let index = if venue == Venue::Mine {
            2 * usize::from(number) + usize::from(ore)
        } else if venue == Venue::Grandstand && number == 1 {
            semifinal(tour.seed)
        } else {
            usize::from(number)
        };
        pool[index % pool.len()]
    };
    let level = if venue == Venue::Lighthouse {
        46 + 2 * number
    } else if boss {
        51
    } else {
        48 + number.min(2)
    };
    let size = match venue {
        Venue::Arena | Venue::Grandstand => 4,
        Venue::Mine if !boss => 2,
        _ => 3,
    };
    let draw_seed = mix(tour.seed ^ (u32::from(number) + 1) * 4099 ^ u32::from(ore));
    let theme = match venue {
        Venue::Lodge => {
            if boss {
                "GRASS"
            } else {
                "NORMAL"
            }
        }
        Venue::Lab => "PSYCHIC",
        Venue::Arena => "FIGHTING",
        Venue::Grandstand => "",
        Venue::Lighthouse => match weather(venue, number) {
            Weather::Rain => "WATER",
            Weather::Sun => "FIRE",
            _ => "GROUND",
        },
        Venue::Mine if ore => "STEEL",
        Venue::Mine => "WATER",
    };
    let mut team = draw(data, draw_seed, level, size, theme)?;
    if boss
        && venue != Venue::Lab
        && let Some(ace) = host.party.last()
        && data.minnesota_dex_members().any(|m| m == ace.species)
        && !team.iter().any(|m| m.species.id == ace.species)
        && let Some(profile) = data.pokemon.get(&ace.species)
    {
        let mut mon = build(data, profile, level, Dv::from_non_hp(15, 15, 15, 15))?;
        loadout(data, &mut mon)?;
        mon.item = ace.item.clone();
        team[size - 1] = mon;
    }
    Ok(Round {
        trainer_id: host.trainer_id.clone(),
        name: host.name.to_uppercase(),
        team,
        level,
        boss,
    })
}

/// The other quarterfinal on the player's side of the eight-seed bracket.
pub(super) fn semifinal(seed: u32) -> usize {
    1 + (mix(seed) & 1) as usize
}
