//! All four handlers play by the same rules. Preview and resolution share
//! the same calculation, including composure, repeats and applause.
use super::super::camp::habits::{self, Habit};
use crystal_core::models::Move;

pub(super) const CLASSES: [&str; 5] = [
    "Personality",
    "Elegance",
    "Athleticism",
    "Intelligence",
    "Showmanship",
];
pub(super) const RANKS: [&str; 5] = [
    "Open",
    "Junior",
    "Championship",
    "Grand Champion",
    "Best in Show",
];
pub(super) const PRIZES: [&str; 5] = [
    "Blue ribbon",
    "Blue rosette",
    "Purple ribbon",
    "Purple rosette",
    "Purple rosette",
];
pub(super) const CARE: [&str; 6] = ["Brush", "Polish", "Stretch", "Pose", "Treat", "Calm"];
pub(super) const TRICKS: [&str; 6] = ["POSE", "BOW", "AGILITY", "PROTECT", "SIGNATURE", "FINALE"];
pub(super) const HINTS: [&str; 6] = [
    "A tuft is out of place",
    "A dull spot catches light",
    "Stiff after the trip",
    "Watching the mirror",
    "Sniffs your pocket",
    "Flinches at the noise",
];
pub(super) const RESPONSE: [&str; 6] = [
    "Leans into the brush",
    "Gleams in the sunlight",
    "Springs to attention",
    "Holds perfectly still",
    "Licks up every crumb",
    "Breathes easy again",
];

pub(super) fn specialty(species: &str) -> (&'static str, usize) {
    let (habit, line) = habits::signature(species);
    match species {
        "ZAPSAP" => ("Popcorn shower", 8),
        "BUTTERMUSE" => ("Butter double", 9),
        "OATLET" => ("Golden hoof dance", 10),
        "PIPCORN" => ("Kernel catch", 11),
        "CURDLET" => ("Squeaky two-step", 12),
        "CINDERFIN" => ("Flame spiral", 13),
        "DOUGHLIN" => ("Flour footprints", 14),
        _ => (line, habit as usize),
    }
}

pub(super) fn preferences(species: &str, nature: usize, class: usize) -> [usize; 3] {
    let first = match species {
        "OATLET" | "DOUGHLIN" => 0,
        "BUTTERMUSE" => 3,
        "CINDERFIN" => 5,
        "CURDLET" => 2,
        _ => match habits::signature(species).0 {
            Habit::Glow | Habit::Swim => 1,
            Habit::Dance | Habit::Sing => 3,
            Habit::Heat => 5,
            Habit::Cook => 4,
            Habit::Play => 2,
            Habit::Dig => 0,
        },
    };
    let mut second = [4, 1, 2, 5, 3][class];
    if second == first {
        second = (second + 1) % 6;
    }
    let mut third = nature % 6;
    while third == first || third == second {
        third = (third + 1) % 6;
    }
    [first, second, third]
}

#[derive(Clone)]
pub(super) struct Entry {
    pub name: String,
    pub species: String,
    pub shiny: bool,
    pub moves: Vec<String>,
    properties: Vec<Effect>,
    pub marks: [u8; 3],
    pub focus: u8,
    pub previous: String,
    pub performed: bool,
    pub finale: bool,
    pub priority: bool,
    pub protected: bool,
    pub combo: bool,
    pub style: usize,
}

impl Entry {
    pub fn new(species: &str, name: &str, shiny: bool, moves: Vec<String>, style: usize) -> Self {
        Self {
            species: species.into(),
            name: name.into(),
            shiny,
            moves,
            properties: Vec::new(),
            marks: [0; 3],
            focus: 4,
            previous: String::new(),
            performed: false,
            finale: false,
            priority: false,
            protected: false,
            combo: false,
            style,
        }
    }
    pub fn prepare(&mut self, data: &crystal_assets::GameDataSet) {
        self.moves.retain(|m| !TRICKS.contains(&m.as_str()));
        self.properties = self
            .moves
            .iter()
            .map(|name| effect(name, data.moves.get(name)))
            .collect();
    }
    pub fn score(&self) -> u8 {
        self.marks.iter().sum()
    }
    pub fn count(&self) -> usize {
        self.moves.len() + TRICKS.len()
    }
    pub fn act(&self, index: usize) -> &str {
        if index < self.moves.len() {
            &self.moves[index]
        } else {
            TRICKS[index - self.moves.len()]
        }
    }
    pub fn preview(&self, index: usize, turn: Turn) -> Outcome {
        let act = self.act(index);
        let mut effect = self
            .properties
            .get(index)
            .copied()
            .unwrap_or_else(|| effect(act, None));
        let repeat = self.previous == act;
        let combo = combination(&self.previous, act);
        let tired = effect.cost > self.focus as i8;
        let locked = match act {
            "SIGNATURE" if self.performed => Some("Already performed"),
            "SIGNATURE" if self.marks[1] < 20 && !self.combo => Some("Walk 20 or land a combo"),
            "FINALE" if self.finale => Some("Finale already used"),
            "FINALE" if turn.round < 3 => Some("Available on turns 4-5"),
            _ => None,
        };
        if act == "FINALE" {
            effect.base = 3 + i16::from(self.focus) + i16::from(turn.round == 4);
            effect.cost = self.focus as i8;
        }
        let matched = effect.class == turn.class;
        let cheers = if repeat || tired {
            0
        } else if matches!(act, "THUNDERSHOCK" | "SPARK" | "SIGNATURE" | "FINALE")
            || combo.is_some()
        {
            2
        } else if matched || effect.cost > 0 || act == "BOW" {
            1
        } else {
            0
        };
        let ovation = turn.crowd + cheers >= 5;
        let bonus = match act {
            "BOW" if turn.slot == 3 => 3,
            "QUICK_ATTACK" | "EXTREMESPEED" if turn.slot == 0 => 2,
            "SIGNATURE" if self.combo => 1,
            _ => 0,
        };
        let raw = effect.base
            + bonus
            + 2 * i16::from(matched)
            + 3 * i16::from(combo.is_some())
            + 3 * i16::from(ovation)
            - 4 * i16::from(repeat)
            - 4 * i16::from(tired);
        let title = if act == "SIGNATURE" {
            specialty(&self.species).0.to_owned()
        } else if let Some(name) = combo {
            name.into()
        } else {
            act.replace('_', " ")
        };
        Outcome {
            title,
            points: raw.clamp(0, 10) as u8,
            focus: (self.focus as i8 - effect.cost).clamp(0, 5) as u8,
            class: effect.class,
            crowd: if ovation { 0 } else { turn.crowd + cheers },
            ovation,
            locked,
            combo: combo.is_some(),
            repeat,
            tired,
            effect: if act == "SIGNATURE" {
                specialty(&self.species).1
            } else if let Some(name) = combo {
                match name {
                    "Charged bloom" => 5,
                    "Dancing fountain" => 2,
                    "Vanishing act" => 0,
                    "Cannonball" => 3,
                    "Perfect freeze" => 4,
                    _ => 1,
                }
            } else {
                effect.class
            },
        }
    }
    pub fn perform(&mut self, index: usize, out: &Outcome) {
        let act = self.act(index).to_owned();
        self.focus = out.focus;
        self.marks[2] += out.points;
        self.priority = matches!(act.as_str(), "QUICK_ATTACK" | "EXTREMESPEED" | "AGILITY");
        self.protected = matches!(act.as_str(), "PROTECT" | "DETECT" | "ENDURE");
        self.performed |= act == "SIGNATURE";
        self.finale |= act == "FINALE";
        self.combo |= out.combo;
        self.previous = act;
    }

    // At higher ranks prefer a good follow-up over an immediately flashy act.
    pub fn choose(&self, turn: Turn, rank: usize, seed: usize, behind: bool) -> usize {
        let mut best = (i32::MIN, 0);
        for index in 0..self.count() {
            let p = self.preview(index, turn);
            if p.locked.is_some() {
                continue;
            }
            let act = self.act(index);
            let noise =
                (seed.wrapping_mul(index + 13) ^ (index * 41 + turn.round * 17)) % (17 - rank * 4);
            let mut value = i32::from(p.points) * 3 + noise as i32;
            if turn.round < 4 && !behind {
                value += i32::from(p.focus);
            }
            if rank >= 2
                && turn.round < 4
                && (0..self.count()).any(|i| combination(act, self.act(i)).is_some())
            {
                value += 4;
            }
            if behind && p.ovation {
                value += 6;
            }
            value += match self.style {
                0 => {
                    if p.ovation {
                        10
                    } else if p.crowd > turn.crowd {
                        3
                    } else {
                        0
                    }
                }
                1 => {
                    if p.combo {
                        9
                    } else if act == "AGILITY" && turn.round < 4 {
                        5
                    } else {
                        0
                    }
                }
                2 => {
                    if turn.round < 3 {
                        i32::from(p.focus)
                    } else if act == "FINALE" {
                        5
                    } else {
                        0
                    }
                }
                _ => ((seed + index * 7) % 11) as i32,
            };
            if value > best.0 {
                best = (value, index)
            }
        }
        best.1
    }
}

#[derive(Clone, Copy)]
pub(super) struct Turn {
    pub class: usize,
    pub crowd: u8,
    pub round: usize,
    pub slot: usize,
}

pub(super) struct Outcome {
    pub title: String,
    pub points: u8,
    pub focus: u8,
    pub class: usize,
    pub crowd: u8,
    pub ovation: bool,
    pub locked: Option<&'static str>,
    pub combo: bool,
    pub repeat: bool,
    pub tired: bool,
    pub effect: usize,
}

#[derive(Clone, Copy)]
struct Effect {
    class: usize,
    base: i16,
    cost: i8,
}

fn effect(name: &str, data: Option<&Move>) -> Effect {
    let (class, base, cost) = match name {
        "POSE" => (1, 4, -2),
        "BOW" => (0, 4, -1),
        "AGILITY" => (2, 4, 0),
        "SIGNATURE" => (4, 8, 2),
        "FINALE" => (4, 3, 0),
        "GROWTH" | "DEFENSE_CURL" | "DOUBLE_TEAM" | "FOCUS_ENERGY" | "MEDITATE"
        | "SWORDS_DANCE" => (3, 4, -2),
        "PROTECT" | "DETECT" | "ENDURE" => (3, 4, -2),
        "RAIN_DANCE" | "SUNNY_DAY" | "SANDSTORM" | "LIGHT_SCREEN" | "REFLECT" => (1, 5, -1),
        "THUNDERSHOCK" | "SPARK" | "THUNDERBOLT" | "THUNDER" => (4, 6, 2),
        "QUICK_ATTACK" | "EXTREMESPEED" => (2, 5, 1),
        "TACKLE" | "ROLLOUT" | "BODY_SLAM" | "STRENGTH" | "FLY" => (2, 6, 1),
        "CHARM" | "SWEET_SCENT" | "SING" | "GROWL" | "TAIL_WHIP" => (0, 5, -1),
        "SURF" | "BUBBLE" | "WATER_GUN" | "BUBBLEBEAM" | "HYDRO_PUMP" | "WATERFALL" => (1, 6, 1),
        _ => {
            // Read the installed move catalogue. Power magnitude and battle
            // level never affect marks. Support moves restore composure.
            let class = match data.map(|m| m.move_type.as_str()) {
                Some("NORMAL" | "FAIRY" | "BUG") => 0,
                Some("GRASS" | "WATER" | "ICE" | "FLYING") => 1,
                Some("FIGHTING" | "ROCK" | "GROUND" | "STEEL") => 2,
                Some("POISON" | "GHOST" | "DARK" | "PSYCHIC") => 3,
                _ => 4,
            };
            if data.is_some_and(|m| m.power == 0) {
                (class, 5, -1)
            } else if data.is_some_and(|m| m.accuracy < 90) {
                (class, 7, 2)
            } else {
                (class, 6, 1)
            }
        }
    };
    Effect { class, base, cost }
}

pub(super) fn combination(prev: &str, act: &str) -> Option<&'static str> {
    Some(match (prev, act) {
        ("GROWTH", "THUNDERSHOCK" | "SPARK" | "THUNDERBOLT" | "THUNDER") => "Charged bloom",
        (
            "RAIN_DANCE",
            "SURF" | "BUBBLE" | "WATER_GUN" | "BUBBLEBEAM" | "HYDRO_PUMP" | "WATERFALL",
        ) => "Dancing fountain",
        ("DOUBLE_TEAM", "QUICK_ATTACK" | "EXTREMESPEED") => "Vanishing act",
        ("DEFENSE_CURL", "ROLLOUT") => "Cannonball",
        ("SUNNY_DAY", "SOLARBEAM" | "SOLAR_BEAM") => "Prairie sunrise",
        ("AGILITY", "POSE") => "Perfect freeze",
        ("BOW", "SIGNATURE") => "Curtain call",
        ("PROTECT", "FINALE") => "Grand reveal",
        _ => return None,
    })
}
