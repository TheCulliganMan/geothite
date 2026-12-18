//! Planning is a read-only view of the actual compatibility and inheritance
//! rules. An egg's cycle counter and family history never advance on a timer.
use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{Family, Nest};
use crystal_core::state::GameState;
use crystal_core::systems::special_routines;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, wave};
use super::visible_dvs_are_shiny;
use super::{
    Action, BevyRuntimeShell, Nursery, ROOMS, View, Visit, cycle, label, notice, resident, rooms,
    short, steps,
};

fn eggs(state: &GameState) -> impl Iterator<Item = (usize, &Pokemon)> {
    state
        .storage
        .party
        .pokemon
        .iter()
        .enumerate()
        .filter_map(|(i, slot)| slot.as_ref().filter(|m| m.is_egg).map(|m| (i, m)))
}

fn book_entry(state: &GameState, egg: &Pokemon) -> Option<usize> {
    state
        .northstar
        .families
        .iter()
        .position(|f| f.tracks_egg(egg))
}

fn forecast(c: &mut Canvas, parent: &Pokemon, donor: &Pokemon) {
    let ratio = parent.species.gender_ratio;
    if ratio == 255 {
        c.center(35, "INDEPENDENT TRAITS", MINT);
        return;
    }
    // Each child gets the Defense and three low Special bits from the
    // opposite parent. The high Special bit remains unknown until the roll.
    c.text(7, 29, "CHILD", MINT);
    c.text(59, 29, "DEF DV", MINT);
    c.text(98, 29, "SPECIAL DV", MINT);
    for (y, child, source) in [(39, "SON", parent), (49, "DAUGHTER", donor)] {
        if y == 39 && ratio == 254 || y == 49 && ratio == 0 {
            continue;
        }
        let special = source.dvs.special & 7;
        let defense = source.dvs.defense;
        c.text(7, y, child, PAPER);
        c.text(68, y, &defense.to_string(), GOLD);
        c.text(103, y, &format!("{special} OR {}", special + 8), SKY);
    }
}

fn inherited_moves<'a>(c: &mut Canvas, names: impl Iterator<Item = &'a str>, donor: &str) {
    c.frame(5, 60, 150, 67, SEA, NAVY);
    c.center(64, &format!("MOVES FROM {donor}"), GOLD);
    for (n, name) in names.take(4).enumerate() {
        let y = 78 + n as i32 * 12;
        c.star(21, y + 3, 2, MINT);
        c.text(32, y, &short(name, 19), PAPER);
    }
}

impl Nursery {
    // At most six party members and two residents. Keep ties in desk/party
    // order so selecting the next match is stable between redraws.
    pub(super) fn matches(&self, state: &GameState) -> Vec<[usize; 2]> {
        let list = self.pool(state);
        let mut matches = Vec::new();
        for (i, &(a, _)) in list.iter().enumerate() {
            for (j, &(b, _)) in list.iter().enumerate().skip(i + 1) {
                let score = special_routines::day_care_compatibility_score(Some(a), Some(b));
                let chance = special_routines::day_care_threshold(score);
                if chance > 0 {
                    matches.push((chance, [i, j]));
                }
            }
        }
        matches.sort_by_key(|&(chance, _)| std::cmp::Reverse(chance));
        matches.into_iter().map(|(_, pair)| pair).collect()
    }

    fn pool<'a>(&'a self, state: &'a GameState) -> Vec<(&'a Pokemon, &'static str)> {
        let care = self.care(state);
        let residents = (0..2).filter_map(|i| resident(care, i).map(|m| (m, "HERE")));
        let party = state
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .filter(|m| !m.is_egg)
            .map(|m| (m, "PARTY"));
        residents.chain(party).collect()
    }

    pub(super) fn press_records(
        &mut self,
        shell: &BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        let state = shell.shell.session().state();
        match self.view {
            View::Planner => {
                let n = self.pool(state).len();
                match button {
                    B | Start => self.view = View::Window,
                    _ if n < 2 => return notice("BRING TWO PARTNERS", "EGGS CANNOT BE PARENTS"),
                    Up | Down => self.focus ^= 1,
                    Select => {
                        let pairs = self.matches(state);
                        if pairs.is_empty() {
                            return notice("NO COMPATIBLE PAIRS", "TRY ANOTHER TEAM OR SITE");
                        }
                        let mut chosen = self.candidates;
                        chosen.sort_unstable();
                        let next = pairs
                            .iter()
                            .position(|p| *p == chosen)
                            .map_or(0, |i| cycle(i, pairs.len(), false));
                        self.candidates = pairs[next];
                        self.focus = 0;
                    }
                    Left | Right => {
                        let next = cycle(self.candidates[self.focus], n, button == Left);
                        if next == self.candidates[self.focus ^ 1] {
                            if n == 2 {
                                self.candidates.swap(0, 1);
                            } else {
                                self.candidates[self.focus] = cycle(next, n, button == Left);
                            }
                        } else {
                            self.candidates[self.focus] = next;
                        }
                    }
                    A => {
                        let list = self.pool(state);
                        let pair = self.candidates.map(|i| list.get(i).map(|p| p.0));
                        let score =
                            special_routines::day_care_compatibility_score(pair[0], pair[1]);
                        if score == 255 {
                            return notice("SHARED FAMILY TRAITS", "TRY A DIFFERENT PAIR");
                        }
                        if score == 0 {
                            return notice("NO EGG WITH THIS PAIR", "TRY DIFFERENT PARTNERS");
                        }
                        self.view = View::Traits;
                    }
                }
            }
            View::Traits => {
                if matches!(button, B | Start | A) {
                    self.view = View::Planner;
                }
            }
            View::Incubator => match button {
                B | Start => self.view = View::Window,
                Left | Right => self.egg = cycle(self.egg, eggs(state).count(), button == Left),
                A => {
                    let Some((_, egg)) = eggs(state).nth(self.egg) else {
                        return notice("NO EGGS IN YOUR PARTY", "PICK ONE UP AT DAY CARE");
                    };
                    let Some(index) = book_entry(state, egg) else {
                        return notice("NO FAMILY RECORD", "KEEP WALKING TO HATCH");
                    };
                    self.entry = index;
                    self.return_to_egg = true;
                    self.focus = 0;
                    self.view = View::Book;
                }
                _ => {}
            },
            View::Book => {
                let families = &state.northstar.families;
                match button {
                    B | Start => {
                        if let Some(child) = self.history.pop() {
                            self.entry = child;
                        } else {
                            self.view = if self.return_to_egg {
                                View::Incubator
                            } else {
                                View::Window
                            };
                        }
                    }
                    _ if families.is_empty() => {
                        return notice("NO FAMILY TREE YET", "LEAVE A MATCHED PAIR");
                    }
                    Left | Right => {
                        self.entry = cycle(self.entry, families.len(), button == Left);
                        self.history.clear();
                    }
                    Up | Down | Select => {
                        let Some(family) = families.get(self.entry) else {
                            return Action::Stay;
                        };
                        let parent = if button == Select {
                            1
                        } else {
                            usize::from(button == Down)
                        };
                        if let Some(index) = family.links[parent] {
                            self.history.push(self.entry);
                            self.entry = index as usize;
                        } else {
                            return notice(short(&family.parents[parent], 18), "NO EARLIER RECORD");
                        }
                    }
                    A => self.view = View::Inheritance,
                }
            }
            View::Inheritance => {
                if matches!(button, A | B | Start) {
                    self.view = View::Book;
                }
            }
            _ => {}
        }
        if self.view == View::Book {
            self.load(shell, visit);
        }
        Action::Stay
    }

    pub(super) fn draw_planner(&self, c: &mut Canvas, state: &GameState, visit: &Visit) {
        let list = self.pool(state);
        let [Some(&(first, place_a)), Some(&(second, place_b))] =
            self.candidates.map(|i| list.get(i))
        else {
            c.header("PAIR PLANNER", ROOMS[self.site]);
            c.center(44, "BRING TWO PARTNERS", GOLD);
            c.center(67, "USE YOUR PARTY OR", PAPER);
            c.center(78, "THIS HOUSE'S RESIDENTS", PAPER);
            c.footer("B BACK");
            return;
        };
        let score = special_routines::day_care_compatibility_score(Some(first), Some(second));
        let threshold = special_routines::day_care_threshold(score);
        let (parent, donor) = special_routines::day_care_donors(first, second);
        if self.view == View::Traits {
            c.header("EGG FORECAST", ROOMS[self.site]);
            c.center(19, &format!("EGG  {}", short(&parent.species.id, 16)), GOLD);
            forecast(c, parent, donor);
            inherited_moves(
                c,
                donor.moves.iter().map(|m| m.name.as_str()),
                &label(donor),
            );
            c.footer("A OR B  BACK TO PAIR");
            return;
        }
        c.header("PAIR PLANNER", ROOMS[self.site]);
        for (index, (mon, location)) in [(first, place_a), (second, place_b)]
            .into_iter()
            .enumerate()
        {
            let on = self.focus == index;
            if on && c.0.pixels.is_empty() {
                c.0.labels.push("SELECTED".into());
            }
            let x = 3 + 79 * index as i32;
            c.frame(
                x,
                18,
                75,
                67,
                if on { GOLD } else { SEA },
                if on { SEA } else { NAVY },
            );
            let gender = match special_routines::pokemon_gender_code(mon) {
                Some(true) => "F",
                Some(false) => "M",
                None => "-",
            };
            c.middle(
                x + 38,
                22,
                &format!("{location}   {gender}"),
                if on { GOLD } else { SKY },
            );
            c.oval(x + 37, 68, 17, 3, NIGHT);
            c.walker(
                visit.art.partner(mon),
                x + 37,
                68,
                2,
                if index == 0 { 3 } else { 2 },
                visit.time() / 14,
            );
            c.middle(x + 38, 73, &label(mon), PAPER);
        }
        if threshold > 0 {
            c.center(90, &format!("{} / 256 AT EACH CHECK", threshold), MINT);
            c.meter(25, 101, 110, i32::from(threshold), 256, GOLD);
            c.center(
                110,
                &format!("EGG  {}", short(&parent.species.id, 16)),
                PAPER,
            );
        } else {
            let reason = if score == 255 {
                "SHARED FAMILY TRAITS"
            } else if special_routines::pokemon_gender_code(first).is_some()
                && special_routines::pokemon_gender_code(first)
                    == special_routines::pokemon_gender_code(second)
            {
                "CHOOSE ONE M AND ONE F"
            } else {
                "NO EGG FROM THIS PAIR"
            };
            c.center(90, reason, RED);
            c.center(104, "TRY OTHER PARTNERS", SKY);
        }
        c.center(120, "U/D SIDE  L/R PARTNER", SKY);
        c.footer("SEL MATCH  A TRAITS B BACK");
    }

    pub(super) fn draw_incubator(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit) {
        let state = shell.shell.session().state();
        let Some((slot, egg)) = eggs(state).nth(self.egg) else {
            c.header("INCUBATOR", "NO EGGS");
            rooms::nest(c, 80, 72, false, visit.time());
            c.center(91, "CARRY AN EGG IN YOUR", PAPER);
            c.center(103, "PARTY TO FOLLOW IT", GOLD);
            c.footer("B BACK");
            return;
        };
        c.header(
            "INCUBATOR",
            &format!("EGG {}/{}", self.egg + 1, eggs(state).count()),
        );
        let count = steps(egg.happiness);
        let total = steps(egg.species.step_cycles_to_hatch).max(count);
        let trigger = shell.runtime.data().step_event_rules.egg_step_trigger;
        let next = steps(trigger.wrapping_sub(state.step_events.step_count));
        c.gradient(14, 67, [43, 56, 98], [100, 64, 108]);
        for i in 0..10 {
            let k = wave(visit.time() / 4 + 19 * i, 18, 3);
            c.star(10 + i * 15, 23 + i * 37 % 50, k, GOLD);
        }
        rooms::nest(c, 80, 70, true, visit.time());
        c.center(83, &format!("PARTY SLOT {}  EGG", slot + 1), GOLD);
        c.meter(
            11,
            95,
            138,
            i32::from(total - count),
            i32::from(total),
            MINT,
        );
        c.center(105, &format!("{count} CYCLES LEFT"), PAPER);
        c.center(117, &format!("NEXT CHECK IN {next} STEPS"), SKY);
        c.footer("L/R EGG   A TREE   B BACK");
    }

    pub(super) fn draw_book(&self, c: &mut Canvas, state: &GameState, visit: &Visit) {
        let Some(f) = state.northstar.families.get(self.entry) else {
            c.header("FAMILY TREE", "NO EGGS");
            c.center(37, "THE BOOK BEGINS WHEN", PAPER);
            c.center(49, "DAY CARE FINDS AN EGG.", GOLD);
            c.center(75, "ITS FAMILY STAYS HERE", PAPER);
            c.center(87, "EVEN AFTER PICKUP.", PAPER);
            c.footer("B BACK");
            return;
        };
        if self.view == View::Inheritance {
            inheritance(c, f);
            return;
        }
        c.header(
            "FAMILY TREE",
            &format!("{}/{}", self.entry + 1, state.northstar.families.len()),
        );
        for i in 0..2 {
            let x = 40 + i as i32 * 80;
            let color = if f.links[i].is_some() { GOLD } else { SKY };
            c.frame(x - 37, 16, 74, 41, color, NAVY);
            c.walker(
                visit
                    .art
                    .get(&f.parents[i], visible_dvs_are_shiny(f.parent_dvs[i])),
                x,
                44,
                1,
                if i == 0 { 3 } else { 2 },
                visit.time() / 14,
            );
            c.middle(x, 19, if i == 0 { "UP" } else { "DOWN" }, color);
            c.middle(x, 47, &short(&f.parents[i], 11), PAPER);
            c.rect(x - 1, 57, 2, 6, color);
            c.rect(x.min(80), 62, 40, 2, color);
        }
        c.rect(79, 62, 2, 6, MINT);
        c.star(80, 63, 3, MINT);
        let status = match f.nest {
            Nest::Waiting => "AT DESK",
            Nest::Incubating => "EGG",
            Nest::Hatched { .. } => "HATCHED",
        };
        if matches!(f.nest, Nest::Hatched { .. }) {
            c.walker(
                visit.art.get(&f.child, visible_dvs_are_shiny(f.child_dvs)),
                80,
                99,
                2,
                0,
                visit.time() / 13,
            );
        } else {
            rooms::egg(c, 80, 83, 2, visit.time());
        }
        c.center(101, &short(&f.child, 20), GOLD);
        c.center(
            111,
            &format!("{}  {status}", ROOMS[usize::from(f.site)]),
            MINT,
        );
        c.center(121, "U/D PARENTS  L/R RECORD", SKY);
        c.footer("A INHERITANCE  B BACK");
    }
}

fn inheritance(c: &mut Canvas, f: &Family) {
    c.header("INHERITANCE", ROOMS[usize::from(f.site)]);
    c.center(18, &short(&f.child, 20), GOLD);
    let dv = f.child_dvs;
    c.center(
        28,
        &format!("HP {}  ATK {}  SPD {}", dv.hp, dv.attack, dv.speed),
        SKY,
    );
    c.center(
        38,
        &format!("DEF DV {}  SPC DV {}", dv.defense, dv.special),
        MINT,
    );
    if let Some(i) = f.stats_from {
        c.center(
            48,
            &format!("FROM {}", short(&f.parents[usize::from(i)], 16)),
            PAPER,
        );
    } else {
        c.center(48, "INDEPENDENT TRAITS", SKY);
    }
    let donor = short(&f.parents[usize::from(f.moves_from)], 12);
    inherited_moves(c, f.inherited.iter().map(String::as_str), &donor);
    c.footer("A OR B   BACK TO TREE");
}
