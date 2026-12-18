//! Show who can eat and what a recipe will heal before charging for a meal.
use crystal_core::input::GameButton;
use crystal_core::models::PARTY_SIZE;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{day, partner_id};
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, wave};
use super::super::{Action, Visit, cycle, notice, scenery};
use super::{favorite_dish, habits, lakeside, member, memory, next_member, partner};

pub(super) const RECIPES: [&str; 4] = ["WILD RICE", "BERRY PIE", "CORN ROAST", "MAPLE CAKE"];
const COST: [u32; 4] = [60, 100, 80, 120];
const STEPS: [&str; 3] = ["STIR", "SEASON", "SERVE"];

#[derive(Default)]
pub(super) struct Kitchen {
    recipe: usize,
    focus: Option<usize>,
    phase: Phase,
}

#[derive(Default)]
enum Phase {
    #[default]
    Choose,
    Cooking(Timing),
    Served(Meal),
}

#[derive(Default)]
struct Timing {
    start: u32,
    manual: u32,
    hits: Vec<bool>,
}

impl Timing {
    fn offset(&self, recipe: usize) -> i32 {
        [25, 81, 42, 68][(recipe + self.hits.len()) % 4]
    }

    fn position(&self, v: &Visit) -> i32 {
        let elapsed = if v.text || v.reduced {
            self.manual
        } else {
            v.clock.wrapping_sub(self.start)
        };
        wave((elapsed % 136) as i32, 68, 110)
    }

    fn on_target(&self, recipe: usize, v: &Visit) -> bool {
        (self.position(v) - self.offset(recipe)).abs() <= 14
    }

    fn draw(&self, c: &mut Canvas, recipe: usize, v: &Visit) {
        let stepped = v.text || v.reduced;
        let step = STEPS[self.hits.len()];
        let good = self.hits.iter().filter(|hit| **hit).count();
        c.center(98, &format!("{step}   HITS {good}/3"), PAPER);
        c.rect(24, 110, 112, 7, NIGHT);
        c.rect(25 + self.offset(recipe) - 14, 111, 29, 5, MINT);
        c.rect(24 + self.position(v), 108, 3, 11, GOLD);
        let hint = if self.on_target(recipe, v) {
            "A NOW!"
        } else if stepped {
            "UP TO ADVANCE"
        } else {
            "WAIT FOR MINT"
        };
        c.center(121, hint, MINT);
        c.footer(if stepped {
            "UP STEP  A HIT  B CANCEL"
        } else {
            "A HIT MINT ZONE  B CANCEL"
        });
    }
}

#[derive(Default)]
struct Serving {
    hp: u16,
    bond: u8,
    new_favorite: bool,
}

struct Meal {
    quality: usize,
    plates: [Serving; PARTY_SIZE],
    mastered: bool,
}

fn healing(mon: &Pokemon, favorite: bool, quality: usize) -> u16 {
    let bonus = if favorite { 3 } else { 1 };
    (mon.max_hp / 10 * (quality as u16 + 1) + bonus).min(mon.max_hp.saturating_sub(mon.hp))
}

impl Meal {
    fn serve(state: &mut GameState, recipe: usize, quality: usize) -> Self {
        state.money -= COST[recipe];
        let mut plates: [Serving; PARTY_SIZE] = Default::default();
        let today = day(&state.time);
        for (p, plate) in state.storage.party.pokemon.iter_mut().zip(&mut plates) {
            let Some(p) = p.as_mut().filter(|p| !p.is_egg && p.hp > 0) else {
                continue;
            };
            let m = state.northstar.partners.entry(partner_id(p)).or_default();
            let old_favorite = habits::favorite(p, m);
            let liked = old_favorite == recipe;
            if m.last_meal != today {
                let before = p.happiness;
                let bonus = if liked { 3 } else { 1 };
                p.happiness = p.happiness.saturating_add(bonus + quality as u8);
                plate.bond = p.happiness - before;
                m.last_meal = today;
            }
            if quality == 3 || m.meals == 0 {
                m.favorite = recipe as u8;
            }
            m.meals = m.meals.saturating_add(1);
            plate.new_favorite = old_favorite != habits::favorite(p, m);
            plate.hp = healing(p, liked, quality);
            p.hp += plate.hp;
        }
        let mastered = quality == 3 && state.northstar.recipes & (1 << recipe) == 0;
        state.northstar.meals = state.northstar.meals.saturating_add(1);
        if mastered {
            state.northstar.recipes |= 1 << recipe;
        }
        Self {
            quality,
            plates,
            mastered,
        }
    }

    fn draw(&self, c: &mut Canvas, state: &GameState, index: usize) {
        let hp: u32 = self.plates.iter().map(|plate| u32::from(plate.hp)).sum();
        c.center(98, &format!("TEAM RECOVERED {hp} HP"), MINT);
        if let Some(p) = member(state, index) {
            let serving = &self.plates[index];
            let name = p.nickname.chars().take(9).collect::<String>();
            if p.hp == 0 {
                c.center(109, &format!("{name} IS RESTING"), PAPER);
                c.center(120, "NO MEAL THIS TIME", SKY);
            } else {
                c.center(
                    109,
                    &format!("{name} +{}HP +{} BOND", serving.hp, serving.bond),
                    PAPER,
                );
                let favorite = favorite_dish(state, p);
                let label = if serving.new_favorite {
                    "NOW LOVES"
                } else {
                    "LOVES"
                };
                c.center(120, &format!("{label} {favorite}"), GOLD);
            }
        }
        c.footer("U/D TEAM  A MENU  B BACK");
    }
}

impl Kitchen {
    pub(super) fn cooking(&self) -> bool {
        matches!(self.phase, Phase::Cooking(_))
    }

    pub(super) fn input(&mut self, state: &mut GameState, v: &Visit, b: GameButton) -> Action {
        use GameButton::*;
        if let Phase::Cooking(timing) = &mut self.phase {
            if b == B {
                self.phase = Phase::Choose;
                return Action::Stay;
            }
            if b != A {
                if b == Up && (v.text || v.reduced) {
                    timing.manual = timing.manual.wrapping_add(8);
                }
                return Action::Stay;
            }
            let good = timing.on_target(self.recipe, v);
            timing.hits.push(good);
            if timing.hits.len() < STEPS.len() {
                return Action::Cue(if good {
                    "SFX_GET_COIN_FROM_SLOTS"
                } else {
                    "SFX_MENU"
                });
            }
            let quality = timing.hits.iter().filter(|hit| **hit).count();
            self.phase = Phase::Choose;
            if state.money < COST[self.recipe] {
                return notice("NEED MORE MONEY", "NO INGREDIENTS BOUGHT");
            }
            self.phase = Phase::Served(Meal::serve(state, self.recipe, quality));
            return Action::Cue("SFX_ITEM");
        }
        match b {
            Up | Down => {
                self.focus = Some(next_member(state, self.focus.unwrap_or(v.partner), b == Up));
            }
            A if matches!(self.phase, Phase::Served(_)) => self.phase = Phase::Choose,
            A => {
                if !state
                    .storage
                    .party
                    .pokemon
                    .iter()
                    .flatten()
                    .any(|p| p.hp > 0 && !p.is_egg)
                {
                    return notice("EVERYONE IS RESTING", "HEAL BEFORE COOKING");
                }
                if state.money < COST[self.recipe] {
                    return notice("NEED MORE MONEY", "NO INGREDIENTS BOUGHT");
                }
                self.phase = Phase::Cooking(Timing {
                    start: v.clock,
                    ..Timing::default()
                });
            }
            Left | Right if matches!(self.phase, Phase::Choose) => {
                self.recipe = cycle(self.recipe, RECIPES.len(), b == Left);
            }
            _ => {}
        }
        Action::Stay
    }

    fn preview(&self, c: &mut Canvas, state: &GameState, index: usize) {
        let mut low = 0u32;
        let mut high = 0u32;
        for (i, slot) in state.storage.party.pokemon.iter().enumerate() {
            let Some(p) = slot.as_ref().filter(|p| !p.is_egg) else {
                continue;
            };
            let m = memory(state, p);
            let favorite = habits::favorite(p, &m) == self.recipe;
            if p.hp > 0 {
                low += u32::from(healing(p, favorite, 0));
                high += u32::from(healing(p, favorite, 3));
            }
            if i == index {
                let name = p.nickname.chars().take(11).collect::<String>();
                let status = if p.hp == 0 {
                    "RESTING"
                } else if favorite {
                    "FAVORITE"
                } else {
                    "WILL EAT"
                };
                c.center(
                    98,
                    &format!("{name}  {status}"),
                    if favorite { GOLD } else { PAPER },
                );
            }
        }
        let range = if low == high {
            low.to_string()
        } else {
            format!("{low}-{high}")
        };
        c.center(109, &format!("TEAM HEAL {range} HP"), MINT);
        let mastered = state.northstar.recipes & (1 << self.recipe) != 0;
        let hint = if state.money < COST[self.recipe] {
            "NEED MORE MONEY"
        } else if mastered {
            "MASTERED"
        } else {
            "3 GOOD HITS TO MASTER"
        };
        c.center(120, hint, SKY);
        c.footer("L/R DISH U/D TEAM A COOK B");
    }

    pub(super) fn draw(&self, c: &mut Canvas, state: &GameState, v: &Visit) {
        let t = v.time();
        scenery::shore(c, v.sky, t);
        c.header("CAMP KITCHEN", &format!("¥{}", state.money));
        let recipe = RECIPES[self.recipe];
        let index = self.focus.unwrap_or(v.partner);
        c.frame(7, 16, 146, 13, SEA, NIGHT);
        c.rect(0, 95, 160, 35, NAVY);
        match &self.phase {
            Phase::Choose => {
                c.center(19, &format!("< {recipe}  ¥{} >", COST[self.recipe]), GOLD);
                self.preview(c, state, index);
            }
            Phase::Cooking(timing) => {
                c.center(
                    19,
                    &format!("{recipe}    {}/3", timing.hits.len() + 1),
                    GOLD,
                );
                timing.draw(c, self.recipe, v);
            }
            Phase::Served(meal) => {
                let title = if meal.mastered {
                    "NEW RECIPE MASTERED!"
                } else {
                    ["TOASTY EDGES", "NICE AND WARM", "TASTY", "PERFECT RECIPE"][meal.quality]
                };
                c.center(19, title, GOLD);
                meal.draw(c, state, index);
            }
        }
        if let Phase::Cooking(timing) = &self.phase {
            pot(c, t, self.recipe, timing);
        } else {
            plate(c, t, self.recipe);
        }
        let party = &state.storage.party.pokemon;
        let mut x = 80 - 13 * (party.iter().flatten().filter(|p| !p.is_egg).count() as i32 - 1);
        for (i, slot) in party.iter().enumerate() {
            let Some(p) = slot.as_ref().filter(|p| !p.is_egg) else {
                continue;
            };
            c.oval(x, 92, 10, 2, if index == i { GOLD } else { NIGHT });
            c.walker(
                v.art.partner(p),
                x,
                91,
                1,
                0,
                if p.hp > 0 { t / 24 } else { 0 },
            );
            if index == i {
                c.star(x - 10, 81, 2, GOLD);
            }
            if p.hp > 0 && habits::favorite(p, &memory(state, p)) == self.recipe {
                partner::heart(c, x + 8, 74, true);
            }
            x += 26;
        }
    }
}

fn pot(c: &mut Canvas, t: i32, recipe: usize, timing: &Timing) {
    lakeside::fire(c, 80, 70, t, true);
    c.oval(80, 59, 24, 7, NIGHT);
    c.rect(56, 48, 49, 11, NIGHT);
    c.rect(57, 49, 47, 10, SEA);
    c.rect(61, 52, 3, 7, SKY);
    c.rect(50, 50, 8, 4, NIGHT);
    c.rect(102, 50, 8, 4, NIGHT);
    c.oval(80, 47, 24, 6, SKY);
    c.oval(80, 47, 22, 5, NIGHT);
    c.oval(
        80,
        48,
        21,
        4,
        [[194, 111, 58], [167, 63, 113], GOLD, [159, 81, 44]][recipe],
    );
    for i in 0..7 {
        let x = 62 + i * 5 + wave(t + 11 * i, 13, 4);
        c.rect(
            x,
            46 + wave(t + i * 23, 16, 3),
            3,
            2,
            if i % 2 == 0 { PAPER } else { GOLD },
        );
        c.rect(x, 40 - (t / 3 + i * 9) % 11, 2, 2, PAPER);
    }
    match timing.hits.len() {
        0 => {
            let spoon = wave(t, 22, 20);
            c.line(70 + spoon, 47, 84 + spoon, 31, GOLD);
            c.line(71 + spoon, 47, 85 + spoon, 31, PAPER);
        }
        1 => {
            let x = 72 + wave(t, 17, 16);
            c.frame(x - 4, 30, 9, 7, NIGHT, SKY);
            c.rect(x - 3, 36, 7, 2, RED);
            for i in 0..7 {
                c.dot(x + (i * 3) % 7 - 3, 39 + (i * 5 + t / 2) % 8, PAPER);
            }
        }
        _ => {
            let y = 48 - wave(t, 27, 11);
            c.line(88, y, 105, y - 7, NIGHT);
            c.line(88, y - 1, 105, y - 8, SKY);
            c.oval(88, y, 6, 3, SKY);
            c.oval(88, y - 1, 5, 2, GOLD);
        }
    }
    for (i, hit) in timing.hits.iter().enumerate() {
        c.star(73 + i as i32 * 14, 57, 3, if *hit { MINT } else { RED });
    }
}

fn plate(c: &mut Canvas, t: i32, recipe: usize) {
    let crust = [178, 91, 53];
    c.oval(80, 62, 30, 7, NIGHT);
    c.oval(80, 60, 29, 7, SKY);
    c.oval(80, 59, 28, 6, PAPER);
    match recipe {
        0 => {
            c.oval(80, 54, 19, 10, SEA);
            c.oval(80, 51, 20, 7, SKY);
            c.oval(80, 50, 18, 6, NIGHT);
            for i in 0..26 {
                let x = 65 + i * 7 % 28;
                let y = 46 + i * 3 % 8;
                c.line(x, y, x + 2, y + 1, [PAPER, GOLD, MINT][(i % 3) as usize]);
            }
        }
        1 => {
            c.oval(80, 54, 21, 9, crust);
            c.oval(80, 50, 22, 9, GOLD);
            c.oval(80, 50, 19, 7, [144, 43, 88]);
            for i in -2..=2 {
                let x = 80 + i * 6;
                c.line(x - 4, 46, x + 4, 54, GOLD);
                c.line(x + 4, 46, x - 4, 54, GOLD);
            }
            c.oval(80, 43, 4, 3, RED);
        }
        2 => {
            for j in 0..2 {
                let x = 79 + j * 2;
                let y = 47 + j * 10;
                c.oval(x, y, 20, 6, crust);
                c.oval(x, y - 1, 19, 5, GOLD);
                for i in -4..=4 {
                    c.rect(x + i * 4, y - 3, 1, 6, crust);
                }
                c.line(x - 15, y, x + 14, y, PAPER);
                c.line(x - 20, y, x - 25, y - 4, MINT);
            }
        }
        _ => {
            for i in 0..3 {
                let y = 57 - i * 6;
                c.oval(80, y, 16, 5, crust);
                c.oval(80, y - 2, 16, 5, GOLD);
            }
            c.oval(80, 43, 11, 3, crust);
            c.rect(85, 44, 3, 13, crust);
            c.rect(77, 41, 6, 3, PAPER);
        }
    }
    for i in 0..3 {
        c.rect(70 + i * 10, 38 - (t / 3 + i * 3) % 8, 2, 2, PAPER);
    }
}
