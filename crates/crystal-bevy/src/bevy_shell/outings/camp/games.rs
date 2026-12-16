use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{day, partner_id};
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, wave};
use super::super::{Action, Visit, cycle, notice, scenery};
use super::{habits, lakeside, memory};

pub(super) const RECIPES: [&str; 4] = ["WILD RICE", "BERRY PIE", "CORN ROAST", "MAPLE CAKE"];
const COST: [u32; 4] = [60, 100, 80, 120];

#[derive(Default)]
pub(super) struct Kitchen {
    recipe: usize,
    marks: Option<Vec<bool>>,
    start: u32,
    served: Option<(usize, u16)>,
}

impl Kitchen {
    pub(super) fn cooking(&self) -> bool {
        self.marks.is_some()
    }

    fn position(&self, v: &Visit) -> i32 {
        wave((v.clock.wrapping_sub(self.start) % 4096) as i32, 68, 110)
    }

    fn target(&self) -> i32 {
        let i = self.marks.as_ref().map_or(0, Vec::len);
        [25, 81, 42, 68][(self.recipe + i) % 4]
    }

    pub(super) fn input(&mut self, state: &mut GameState, v: &mut Visit, b: GameButton) -> Action {
        use GameButton::*;
        if self.served.take().is_some() {
            return Action::Stay;
        }
        if b == B {
            self.marks = None;
            return Action::Stay;
        }
        if self.marks.is_none() {
            if b == A {
                if state.money < COST[self.recipe] {
                    return notice("NEED MORE MONEY", "NO INGREDIENTS BOUGHT");
                }
                self.start = v.clock;
                self.marks = Some(Vec::new());
            } else if matches!(b, Left | Right | Up | Down) {
                self.recipe = cycle(self.recipe, 4, matches!(b, Left | Up));
            }
            return Action::Stay;
        }
        if b != A {
            if v.text {
                v.clock = v.clock.wrapping_add(8);
            }
            return Action::Stay;
        }
        let good = (self.position(v) - self.target()).abs() <= 14;
        let Some(marks) = self.marks.as_mut() else {
            return Action::Stay;
        };
        marks.push(good);
        if marks.len() < 3 {
            return Action::Cue(if good {
                "SFX_GET_COIN_FROM_SLOTS"
            } else {
                "SFX_MENU"
            });
        }
        let quality = marks.iter().filter(|m| **m).count();
        self.marks = None;
        if state.money < COST[self.recipe] {
            return notice("NEED MORE MONEY", "NO INGREDIENTS BOUGHT");
        }
        state.money -= COST[self.recipe];
        let mut total = 0;
        let today = day(&state.time);
        for p in state
            .storage
            .party
            .pokemon
            .iter_mut()
            .flatten()
            .filter(|p| p.hp > 0 && !p.is_egg)
        {
            let m = state.northstar.partners.entry(partner_id(p)).or_default();
            let liked = habits::favorite(p, m) == self.recipe;
            let food = if liked { 3 } else { 1 };
            if m.last_meal != today {
                p.happiness = p.happiness.saturating_add(food + quality as u8);
                m.last_meal = today;
            }
            if quality == 3 || m.meals == 0 {
                m.favorite = self.recipe as u8;
            }
            m.meals = m.meals.saturating_add(1);
            let healed = (p.max_hp / 10 * (quality as u16 + 1) + u16::from(food))
                .min(p.max_hp.saturating_sub(p.hp));
            p.hp += healed;
            total += healed;
        }
        state.northstar.meals = state.northstar.meals.saturating_add(1);
        if quality == 3 {
            state.northstar.recipes |= 1 << self.recipe;
        }
        self.served = Some((quality, total));
        Action::Cue("SFX_ITEM")
    }

    pub(super) fn draw(&self, c: &mut Canvas, state: &GameState, mon: &Pokemon, v: &Visit) {
        let t = v.time();
        scenery::shore(c, v.sky, t);
        c.header("CAMP KITCHEN", &format!("¥{}", state.money));
        lakeside::fire(c, 74, 89, t, true);
        c.oval(74, 71, 25, 11, NIGHT);
        c.rect(49, 59, 51, 12, NIGHT);
        c.rect(50, 61, 49, 10, SEA);
        c.rect(54, 65, 3, 7, SKY);
        c.rect(43, 60, 9, 4, NIGHT);
        c.rect(97, 60, 9, 4, NIGHT);
        c.oval(74, 58, 25, 6, SKY);
        c.oval(74, 58, 23, 5, NIGHT);
        let fill = [
            [194, 111, 58],
            [167, 63, 113],
            [246, 170, 49],
            [159, 81, 44],
        ][self.recipe];
        c.oval(74, 59, 22, 4, fill);
        for i in 0..7 {
            let x = 56 + i * 5 + wave(t + 11 * i, 13, 4);
            c.rect(
                x,
                58 + wave(t + i * 23, 16, 3),
                3,
                2,
                if i % 2 == 0 { PAPER } else { GOLD },
            );
            c.rect(x, 50 - (t / 3 + i * 9) % 13, 2, 3, PAPER);
        }
        let spoon = wave(t, 22, 20);
        c.line(68 + spoon, 58, 82 + spoon, 34, GOLD);
        c.line(69 + spoon, 58, 83 + spoon, 34, PAPER);
        c.walker(v.art.partner(mon), 126, 89, 2, 2, t / 24);
        c.rect(0, 95, 160, 36, NAVY);
        if let Some((n, hp)) = self.served {
            c.center(
                101,
                ["TOASTY EDGES", "NICE AND WARM", "TASTY", "PERFECT RECIPE"][n],
                GOLD,
            );
            c.center(115, &format!("TEAM RECOVERED {hp} HP"), MINT);
            c.footer("A ANOTHER MEAL   B BACK");
        } else if let Some(marks) = &self.marks {
            c.center(99, ["STIR", "SEASON", "SERVE"][marks.len()], PAPER);
            c.rect(24, 112, 112, 7, NIGHT);
            c.rect(25 + self.target() - 14, 113, 29, 5, MINT);
            c.rect(24 + self.position(v), 109, 3, 13, GOLD);
            for (i, hit) in marks.iter().enumerate() {
                c.star(12 + i as i32 * 9, 103, 3, if *hit { MINT } else { RED });
            }
            c.footer(if v.text {
                "UP WAIT   A HIT   B BACK"
            } else {
                "A HIT MINT ZONE  B BACK"
            });
        } else {
            c.center(
                99,
                &format!("< {}  ¥{} >", RECIPES[self.recipe], COST[self.recipe]),
                GOLD,
            );
            let favorite = habits::favorite(mon, &memory(state, mon));
            c.center(
                110,
                if favorite == self.recipe {
                    "PARTNER FAVORITE"
                } else {
                    "RESTORES TEAM HP"
                },
                PAPER,
            );
            let recipe = state.northstar.recipes & (1 << self.recipe) != 0;
            c.center(
                120,
                if recipe {
                    "MASTERED"
                } else {
                    "3 GOOD HITS TO MASTER"
                },
                MINT,
            );
            c.footer("L/R PICK   A COOK  B BACK");
        }
    }
}

/// One throw follows a discrete parabola for each return. The partner chases
/// the ball and throws it back to a new lane. The trainer moves the mitt.
pub(super) struct Play {
    lane: i32,
    target: i32,
    origin: i32,
    rallies: u8,
    moving: bool,
    elapsed: u32,
    ended: bool,
}

impl Play {
    pub(super) fn new(v: &Visit) -> Self {
        Self {
            lane: 2,
            target: 2,
            origin: 2,
            rallies: 0,
            moving: false,
            elapsed: v.clock % 3,
            ended: false,
        }
    }

    fn duration(&self) -> u32 {
        145 - u32::from(self.rallies) * 10
    }

    pub(super) fn input(&mut self, state: &mut GameState, v: &Visit, b: GameButton) -> Action {
        use GameButton::*;
        if self.ended {
            *self = Self::new(v);
        }
        if !self.moving && b == A {
            self.moving = true;
            self.target = (v.partner as i32 + v.clock as i32 % 5).rem_euclid(5);
            self.elapsed = 0;
            return Action::Cue("SFX_THROW_BALL");
        }
        if b == Left {
            self.lane = (self.lane - 1).max(0);
        }
        if b == Right {
            self.lane = (self.lane + 1).min(4);
        }
        if v.text {
            self.tick(state, v, 9)
        } else {
            Action::Stay
        }
    }

    pub(super) fn tick(&mut self, state: &mut GameState, v: &Visit, ticks: usize) -> Action {
        if !self.moving {
            return Action::Stay;
        }
        self.elapsed += ticks as u32;
        if self.elapsed < self.duration() {
            return Action::Stay;
        }
        self.elapsed = 0;
        if self.lane != self.target {
            self.moving = false;
            self.ended = true;
            return Action::Cue("SFX_QUIT_SLOTS");
        }
        self.rallies += 1;
        if self.rallies == 5 {
            self.ended = true;
            self.moving = false;
            let today = day(&state.time);
            if let Some(mon) = state.storage.party.pokemon[v.partner].as_mut() {
                let m = state.northstar.partners.entry(partner_id(mon)).or_default();
                m.games = m.games.saturating_add(1);
                if m.last_game != today {
                    mon.happiness = mon.happiness.saturating_add(4);
                    m.last_game = today;
                }
            }
            return Action::Cue("SFX_GET_COIN_FROM_SLOTS");
        }
        self.origin = self.lane;
        self.target = (self.target + 1 + (v.partner as i32 + self.rallies as i32) % 4) % 5;
        Action::Cue("SFX_BALL_POOF")
    }

    pub(super) fn draw(&self, c: &mut Canvas, mon: &Pokemon, v: &Visit) {
        scenery::shore(c, v.sky, v.time());
        c.header("FETCH", &format!("CATCH {}/5", self.rallies));
        let at = |lane| 24 + 28 * lane;
        let pct = 100 * self.elapsed as i32 / self.duration() as i32;
        let tx = at(self.target);
        let px = at(self.origin) + (tx - at(self.origin)) * pct.min(50) / 50;
        c.walker(
            v.art.partner(mon),
            px,
            67,
            2,
            if px < tx {
                3
            } else if px > tx {
                2
            } else {
                0
            },
            pct / 8,
        );
        for i in 0..5 {
            let color = if self.moving && i == self.target {
                GOLD
            } else {
                SKY
            };
            c.oval(at(i), 111, 12, 4, NIGHT);
            c.oval(at(i), 111, 10, 3, color);
        }
        let x = at(self.lane);
        c.oval(x, 110, 11, 6, [135, 57, 51]);
        c.rect(x - 10, 106, 21, 3, GOLD);
        if self.moving {
            let y = 58 + 50 * (pct - 50).abs() / 50 - pct * (100 - pct) / 80;
            let bx = if pct < 50 { px } else { tx };
            c.oval(bx, y, 5, 5, NIGHT);
            c.oval(bx, y, 4, 4, RED);
            c.rect(bx - 3, y + 1, 7, 2, PAPER);
            c.rect(bx - 4, y, 9, 1, NIGHT);
            c.oval(bx, y, 1, 1, PAPER);
            c.rect(0, 119, 160, 11, NIGHT);
            c.center(
                121,
                &format!("CATCH {}    MITT {}", self.target + 1, self.lane + 1),
                GOLD,
            );
        } else {
            c.frame(9, 75, 142, 18, GOLD, NIGHT);
            c.center(
                80,
                if self.rallies == 5 {
                    "PERFECT! HAPPY TEAM"
                } else if self.ended {
                    "SO CLOSE! TRY AGAIN"
                } else {
                    "CATCH IN THE GOLD RING"
                },
                PAPER,
            );
        }
        c.footer("L/R MOVE  A THROW  B BACK");
    }
}
