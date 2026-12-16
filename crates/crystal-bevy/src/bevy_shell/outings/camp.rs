//! Six real party members share the shore. Play, affection and cooking earn
//! separate daily friendship bonuses, so changing screens cannot farm them.
mod games;
pub(in crate::bevy_shell) mod habits;
mod lakeside;

use anyhow::Result;
use crystal_assets::music_revisions::games as music;
use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{Memories, day, partner_id};
use crystal_core::state::GameState;

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY, wave};
use super::{Action, BevyRuntimeShell, Destination, Page, Visit, cycle, scenery};
use games::{Kitchen, Play, RECIPES};

enum Mode {
    Shore,
    Close,
    Pet { hand: i32, strokes: u8 },
    Kitchen(Kitchen),
    Play(Play),
}

pub(super) struct Camp {
    mode: Mode,
    direct: bool,
    choice: usize,
    reaction: u32,
}

pub(super) fn member(state: &GameState, i: usize) -> Option<&Pokemon> {
    state
        .storage
        .party
        .pokemon
        .get(i)?
        .as_ref()
        .filter(|p| !p.is_egg)
}

pub(super) fn select_partner(state: &GameState, visit: &mut Visit, back: bool) {
    for _ in 0..6 {
        visit.partner = cycle(visit.partner, 6, back);
        if member(state, visit.partner).is_some() {
            break;
        }
    }
}

fn memory(state: &GameState, m: &Pokemon) -> Memories {
    state
        .northstar
        .partners
        .get(&partner_id(m))
        .cloned()
        .unwrap_or_default()
}

impl Camp {
    pub(super) fn new(_shell: &BevyRuntimeShell, _v: &mut Visit, direct: bool) -> Self {
        Self {
            mode: if direct { Mode::Close } else { Mode::Shore },
            direct,
            choice: 0,
            reaction: 0,
        }
    }

    fn close(&mut self) -> Action {
        self.mode = Mode::Close;
        Action::Stay
    }

    fn pet(&mut self, state: &mut GameState, v: &Visit) -> Action {
        let today = day(&state.time);
        let Some(mon) = state.storage.party.pokemon[v.partner].as_mut() else {
            return Action::Back;
        };
        let id = partner_id(mon);
        let m = state.northstar.partners.entry(id).or_default();
        if m.last_pet != today {
            mon.happiness = mon.happiness.saturating_add(3);
            m.last_pet = today;
        }
        m.affection = m.affection.saturating_add(1);
        self.reaction = v.clock.wrapping_add(130);
        self.mode = Mode::Close;
        Action::Cue("SFX_CAUGHT_MON")
    }
}

impl Page for Camp {
    fn music(&self) -> Option<&'static music::Game> {
        match &self.mode {
            Mode::Kitchen(_) => Some(&music::CAMP_KITCHEN),
            Mode::Pet { .. } => Some(&music::PETTING),
            Mode::Play(_) => Some(&music::FETCH),
            Mode::Close | Mode::Shore => None,
        }
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        let state = shell.shell.session_mut().state_mut();
        if member(state, v.partner).is_none() {
            return Ok(Action::Back);
        }
        let action = match &mut self.mode {
            Mode::Shore => match b {
                B => Action::Back,
                A => self.close(),
                Select => Action::Go(Destination::Camera),
                Start => {
                    self.mode = Mode::Kitchen(Kitchen::default());
                    Action::Stay
                }
                _ => {
                    select_partner(state, v, matches!(b, Left | Up));
                    Action::Stay
                }
            },
            Mode::Close => match b {
                B if self.direct => Action::Back,
                B => {
                    self.mode = Mode::Shore;
                    Action::Stay
                }
                Left | Right => {
                    select_partner(state, v, b == Left);
                    self.reaction = 0;
                    Action::Stay
                }
                Up | Down => {
                    self.choice = cycle(self.choice, 4, b == Up);
                    Action::Stay
                }
                Select => Action::Go(Destination::Camera),
                A | Start => {
                    match self.choice {
                        0 => {
                            self.mode = Mode::Pet {
                                hand: 0,
                                strokes: 0,
                            }
                        }
                        1 => self.mode = Mode::Play(Play::new(v)),
                        2 => self.mode = Mode::Kitchen(Kitchen::default()),
                        _ => return Ok(Action::Go(Destination::Camera)),
                    }
                    Action::Stay
                }
            },
            Mode::Pet { hand, strokes } => match b {
                B => self.close(),
                Left | Right | A => {
                    let side = if b == Left || (b == A && *hand >= 0) {
                        -1
                    } else {
                        1
                    };
                    if *hand != side {
                        *strokes += 1;
                        *hand = side;
                    }
                    if *strokes >= 5 {
                        self.pet(state, v)
                    } else {
                        Action::Cue("SFX_MENU")
                    }
                }
                _ => Action::Stay,
            },
            Mode::Play(game) => {
                if b == B {
                    self.close()
                } else {
                    game.input(state, v, b)
                }
            }
            Mode::Kitchen(k) => {
                if b == B && !k.cooking() {
                    self.close()
                } else {
                    k.input(state, v, b)
                }
            }
        };
        Ok(action)
    }

    fn tick(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        ticks: usize,
    ) -> Result<Action> {
        if let Mode::Play(game) = &mut self.mode {
            return Ok(game.tick(shell.shell.session_mut().state_mut(), v, ticks));
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let Some(mon) = member(state, v.partner) else {
            c.center(60, "THE EGGS ARE RESTING", PAPER);
            c.footer("B BACK");
            return;
        };
        let m = memory(state, mon);
        let t = v.time();
        let name = mon.nickname.chars().take(12).collect::<String>();
        let sheet = v.art.partner(mon);
        match &self.mode {
            Mode::Shore => lakeside::draw(c, state, v),
            Mode::Play(game) => game.draw(c, mon, v),
            Mode::Kitchen(k) => k.draw(c, state, mon, v),
            Mode::Pet { .. } | Mode::Close => {
                scenery::shore(c, v.sky, t);
                scenery::air(c, v.sky, t);
                let pet = matches!(self.mode, Mode::Pet { .. });
                let x = if pet { 80 } else { 43 };
                c.oval(x, 89, 30, 4, NIGHT);
                let feet = 90 - wave(t, 25, 2);
                if let Some(frame) = v.art.portrait(
                    &mon.species.id,
                    super::super::visible_pokemon_is_shiny(mon),
                    t / 22,
                ) {
                    c.portrait(frame, x, feet, frame.width().min(64) as i32);
                } else {
                    c.walker(sheet, x, feet, 4, 0, t / 24);
                }
                c.header(&name, habits::trait_name(mon));
                if let Mode::Pet { hand, strokes } = self.mode {
                    c.oval(x + hand * 17, 41, 6, 4, NIGHT);
                    c.oval(x + hand * 17, 40, 5, 3, PAPER);
                    for i in 0..3 {
                        c.rect(
                            x + hand * 17 - 3 + i * 3,
                            34 + (i - 1i32).abs(),
                            2,
                            6,
                            PAPER,
                        );
                    }
                    c.rect(0, 99, 160, 31, NAVY);
                    for i in 0..5 {
                        heart(c, 40 + i * 20, 108, i < i32::from(strokes));
                    }
                    c.center(118, "STROKE SIDE TO SIDE", MINT);
                    c.footer("L/R OR A   PET    B BACK");
                } else {
                    c.frame(84, 20, 73, 71, NIGHT, NAVY);
                    for (i, label) in ["PET", "PLAY", "COOK", "PHOTO"].iter().enumerate() {
                        let y = 26 + i as i32 * 16;
                        if i == self.choice {
                            c.rect(88, y - 3, 65, 13, GOLD);
                        }
                        c.middle(120, y, label, if i == self.choice { NIGHT } else { PAPER });
                    }
                    if v.clock < self.reaction {
                        for i in -1..=1 {
                            heart(c, x + 17 * i, 25 - wave(t + i * 8, 20, 7), true);
                        }
                    }
                    c.rect(0, 95, 160, 35, NAVY);
                    c.center(
                        98,
                        if v.clock < self.reaction {
                            "NUZZLES INTO YOUR HAND"
                        } else {
                            habits::mood(mon, &m, v.sky, t)
                        },
                        GOLD,
                    );
                    c.text(5, 109, "BOND", MINT);
                    c.meter(36, 110, 59, i32::from(mon.happiness), 255, RED);
                    let fav = habits::favorite(mon, &m);
                    c.center(120, &format!("LOVES {}", RECIPES[fav]), PAPER);
                    c.text(101, 109, &format!("PLAY {}", m.games.min(999)), SKY);
                    c.footer("L/R TEAM  UP/DN  A PICK");
                }
            }
        }
    }
}

fn heart(c: &mut Canvas, x: i32, y: i32, filled: bool) {
    let color = if filled { RED } else { SKY };
    c.oval(x - 2, y - 2, 2, 2, color);
    c.oval(x + 2, y - 2, 2, 2, color);
    for i in 0..4 {
        c.rect(x - 3 + i, y + i, 7 - 2 * i, 1, color);
    }
    if !filled {
        c.rect(x - 2, y - 2, 5, 3, NAVY);
    }
    c.dot(x - 2, y - 3, PAPER);
}
