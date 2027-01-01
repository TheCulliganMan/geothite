//! The fair judge opens a voluntary, self-contained show. Only the final
//! scorecard commits results. No step writes party stats, PP or field position.
mod appeal;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
pub(in crate::bevy_shell) mod capture;
mod course;
mod display;
#[cfg(feature = "voxel-view")]
pub(in crate::bevy_shell) mod stage;

use anyhow::Result;
use crystal_core::input::GameButton;
use crystal_core::models::Pokemon;
use crystal_core::northstar::show::{Record, Winner};
use crystal_core::northstar::{day, partner_id};
use crystal_core::state::GameState;
use crystal_core::world::session::OverworldInteraction;

use super::camp::habits;
use super::canvas::{Art, Canvas};
use super::{BevyRuntimeShell, cycle, mark_runtime_snapshot_dirty, northstar_field_audio};
use appeal::{Entry, Outcome, Turn, preferences};
use course::Course;

const FIELD: &str = "MnStateFairgrounds";
pub(in crate::bevy_shell) fn prize(rank: u8) -> &'static str {
    appeal::PRIZES[usize::from(rank)]
}
const JUDGE: &str = "MnFairRingJudge";
pub(in crate::bevy_shell) fn print_winner(
    pixels: &mut Vec<u8>,
    shell: &BevyRuntimeShell,
    print: &Winner,
) {
    let mut art = Art::default();
    art.load(&shell.asset_root, &print.species, print.shiny);
    if let Some(frame) = art.portrait(&print.species, print.shiny, 0) {
        let mut canvas = Canvas::new(false);
        std::mem::swap(pixels, &mut canvas.0.pixels);
        canvas.portrait(frame, 80, 71, 58);
        std::mem::swap(pixels, &mut canvas.0.pixels);
    }
}
const RIVALS: [(&str, &str, [&str; 3]); 8] = [
    ("Nell", "ZAPSAP", ["GROWTH", "THUNDERSHOCK", "ABSORB"]),
    ("Gus", "OATLET", ["TACKLE", "GROWL", "QUICK_ATTACK"]),
    ("Mara", "BUTTERMUSE", ["CHARM", "REFLECT", "POWDER_SNOW"]),
    ("Dale", "CURDLET", ["TACKLE", "GROWL", "DEFENSE_CURL"]),
    ("Rae", "PIPCORN", ["GROWTH", "SUNNY_DAY", "SOLARBEAM"]),
    ("Otis", "DOUGHLIN", ["DEFENSE_CURL", "ROLLOUT", "TACKLE"]),
    ("Fern", "CINDERFIN", ["EMBER", "SUNNY_DAY", "FLAME_WHEEL"]),
    ("Kit", "TOTLIT", ["DOUBLE_TEAM", "QUICK_ATTACK", "TACKLE"]),
];
const STYLES: [&str; 4] = ["Crowd favorite", "Perfectionist", "Veteran", "Wild card"];

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Phase {
    Desk,
    Guide,
    Class,
    Rank,
    Lineup,
    Care,
    Inspection,
    Walk,
    WalkScore,
    Choose,
    Act,
    Standings,
    Award,
    Cabinet,
    Gallery,
}

pub(in crate::bevy_shell) struct Show {
    origin: OverworldInteraction,
    art: Art,
    phase: Phase,
    cursor: usize,
    slot: usize,
    eligible: Vec<usize>,
    partner: u64,
    class: usize,
    rank: usize,
    seed: usize,
    nature: usize,
    care: Vec<usize>,
    response: &'static str,
    course: Course,
    entrants: [Entry; 4],
    order: [usize; 4],
    round: usize,
    beat: usize,
    crowd: u8,
    outcome: Option<Outcome>,
    quit: bool,
    pub(in crate::bevy_shell) clock: u32,
    pub(in crate::bevy_shell) since: u32,
    reduced: bool,
}

fn member(mon: &Pokemon) -> Entry {
    let name = if mon.nickname.trim().is_empty() {
        &mon.species.id
    } else {
        &mon.nickname
    };
    Entry::new(
        &mon.species.id,
        name,
        super::super::visible_pokemon_is_shiny(mon),
        mon.moves.iter().map(|m| m.name.clone()).collect(),
        0,
    )
}

fn rivals(seed: usize, player: Entry) -> [Entry; 4] {
    // Reserve the fourth draw as an alternate so each silhouette is distinct.
    let reserve = (seed + 9) % RIVALS.len();
    let make = |i: usize| {
        let pick = (seed + 3 * i) % RIVALS.len();
        let (name, species, moves) = RIVALS[if RIVALS[pick].1 == player.species {
            reserve
        } else {
            pick
        }];
        Entry::new(
            species,
            name,
            false,
            moves.map(str::to_string).to_vec(),
            (seed + i) % 4,
        )
    };
    let [first, second, third] = [make(0), make(1), make(2)];
    [player, first, second, third]
}

pub(in crate::bevy_shell) fn visit(
    shell: &mut BevyRuntimeShell,
    origin: &OverworldInteraction,
) -> Result<bool> {
    if origin.map_name != FIELD || origin.script != JUDGE {
        return Ok(false);
    }
    let state = shell.shell.session().state();
    let roster = shell.runtime.data().minnesota_dex_numbers();
    let mut eligible = Vec::new();
    let mut art = Art::default();
    for (i, mon) in state.storage.party.pokemon.iter().enumerate() {
        if let Some(m) = mon
            && !m.is_egg
            && roster.contains_key(m.species.id.as_str())
        {
            eligible.push(i);
            art.load_mon(&shell.asset_root, m);
        }
    }
    let Some(mon) = eligible
        .first()
        .and_then(|&i| state.storage.party.pokemon[i].as_ref())
    else {
        return Ok(false);
    };
    for (_, s, _) in RIVALS {
        art.load(&shell.asset_root, s, false);
    }
    for win in state
        .northstar
        .show
        .portraits
        .iter()
        .flatten()
        .chain(&state.northstar.show.last)
    {
        art.load(&shell.asset_root, &win.species, win.shiny);
    }
    let seed = day(&state.time) as usize;
    let show = Show {
        origin: origin.clone(),
        art,
        phase: Phase::Desk,
        cursor: 0,
        slot: 0,
        eligible,
        partner: partner_id(mon),
        class: 0,
        rank: 0,
        seed,
        nature: habits::temperament(mon),
        care: Vec::new(),
        response: "",
        course: Course::default(),
        entrants: rivals(seed, member(mon)),
        order: [0, 1, 2, 3],
        round: 0,
        beat: 0,
        crowd: 0,
        outcome: None,
        quit: false,
        clock: 0,
        since: 0,
        reduced: super::super::northstar_opening::prefers_reduced_motion(),
    };
    shell.shell.session_mut().state_mut().apply_joypad_mask(0)?;
    shell.show = Some(show);
    mark_runtime_snapshot_dirty(shell);
    Ok(true)
}

enum Action {
    Stay,
    Exit,
    Talk,
    Sound(&'static str),
}

pub(super) fn press(shell: &mut BevyRuntimeShell, key: GameButton) -> Result<()> {
    let Some(mut show) = shell.show.take() else {
        return Ok(());
    };
    let action = show.input(
        shell.shell.session_mut().state_mut(),
        shell.runtime.data(),
        key,
    );
    mark_runtime_snapshot_dirty(shell);
    match action {
        Action::Talk => {
            shell.shell.dispatch_interaction_script(&show.origin)?;
            super::super::take_visible_next_script(shell)?;
        }
        Action::Exit => {}
        Action::Stay | Action::Sound(_) => {
            shell.show = Some(show);
            if let Action::Sound(cue) = action {
                northstar_field_audio::play(shell, cue)?;
                super::super::trim_event_log(&mut shell.last_audio_events);
            }
        }
    }
    Ok(())
}

impl Show {
    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.cursor = 0;
        self.since = self.clock;
        self.response = "";
    }
    fn record(&self, state: &GameState) -> Record {
        state
            .northstar
            .show
            .partners
            .get(&self.partner)
            .cloned()
            .unwrap_or_default()
    }
    fn tier(&self, state: &GameState) -> usize {
        usize::from(self.record(state).ribbons[self.class]).min(4)
    }
    fn start(&mut self, state: &GameState, data: &crystal_assets::GameDataSet) {
        self.seed = (day(&state.time) as usize
            + self.class * 17
            + self.rank * 3
            + self.record(state).entries as usize % 997)
            % 10007;
        self.entrants = rivals(self.seed, self.entrants[0].clone());
        for e in &mut self.entrants {
            e.prepare(data);
        }
        let p = &mut self.entrants[0];
        p.marks = [0; 3];
        p.previous.clear();
        p.focus = 4;
        p.combo = false;
        p.finale = false;
        p.performed = false;
        p.protected = false;
        p.priority = false;
        self.care.clear();
        self.round = 0;
        self.crowd = 0;
        self.beat = 0;
        self.order = [0, 1, 2, 3];
        self.outcome = None;
        self.course = Course::start(self.rank, self.seed, self.nature);
        for (i, e) in self.entrants.iter_mut().enumerate().skip(1) {
            let mix = self.seed + 13 * i + (self.seed % 7) * i;
            e.marks[0] = (7 + self.rank * 2 + mix % 6) as u8;
            e.marks[1] = (12 + self.rank * 3 + (mix / 3) % 7) as u8;
        }
        self.go(Phase::Lineup);
    }
    fn wanted(&self) -> [usize; 3] {
        preferences(&self.entrants[0].species, self.nature, self.class)
    }
    fn theme(&self) -> usize {
        if self.rank == 4 && self.round == 4 {
            (self.class + 1 + self.seed % 4) % 5
        } else if self.rank >= 3 && self.round % 2 == 1 {
            (self.class + 1 + (self.seed + self.round) % 4) % 5
        } else {
            self.class
        }
    }
    fn turn(&self, slot: usize) -> Turn {
        Turn {
            class: self.theme(),
            crowd: self.crowd,
            round: self.round,
            slot,
        }
    }
    fn current(&self) -> usize {
        self.order[self.beat]
    }
    fn podium(&self) -> [usize; 4] {
        let mut ids = [0, 1, 2, 3];
        ids.sort_by_key(|&i| {
            let e = &self.entrants[i];
            (
                100 - e.score(),
                30 - e.marks[1],
                20 - e.marks[0],
                (i + self.seed) % 4,
            )
        });
        ids
    }
    fn next_turn(&mut self) {
        self.order = self.podium();
        self.order.sort_by_key(|&i| !self.entrants[i].priority);
        self.beat = 0;
        self.next_actor();
    }
    fn next_actor(&mut self) {
        self.go(Phase::Choose);
        let i = self.current();
        if i != 0 {
            let e = &self.entrants[i];
            let index = e.choose(
                self.turn(self.beat),
                self.rank,
                self.seed + self.round * 13 + i * 31,
                e.score() < self.entrants[0].score(),
            );
            self.play(index);
        }
    }
    fn play(&mut self, index: usize) {
        let i = self.current();
        let out = self.entrants[i].preview(index, self.turn(self.beat));
        if out.locked.is_some() {
            return;
        }
        self.entrants[i].perform(index, &out);
        self.crowd = out.crowd;
        if out.ovation {
            for &other in &self.order[self.beat + 1..] {
                let e = &mut self.entrants[other];
                if !e.protected {
                    e.focus = e.focus.saturating_sub(1);
                }
            }
        }
        self.outcome = Some(out);
        self.go(Phase::Act);
    }
    fn finish(&mut self, state: &mut GameState) -> Action {
        let podium = self.podium();
        let won = podium[0] == 0;
        let e = &self.entrants[0];
        let score = e.score();
        let ledger = &mut state.northstar.show;
        let r = ledger.partners.entry(self.partner).or_default();
        r.entries = r.entries.saturating_add(1);
        r.best[self.class] = score.max(r.best[self.class]);
        for (i, &slot) in podium[1..3].iter().enumerate() {
            if slot == 0 {
                r.placings[i] = r.placings[i].saturating_add(1);
                if r.accessory == 0 {
                    r.accessory = 6 + i as u8;
                }
            }
        }
        if won {
            r.wins = r.wins.saturating_add(1);
            let tier = self.rank as u8 + 1;
            if tier > r.ribbons[self.class] {
                r.ribbons[self.class] = tier;
                r.accessory = tier;
            }
            let print = Winner {
                species: e.species.clone(),
                name: e.name.chars().take(15).collect(),
                shiny: e.shiny,
                class: self.class as u8,
                rank: self.rank as u8,
                score,
                day: day(&state.time),
            };
            let wall = &mut ledger.portraits[self.class];
            if wall
                .as_ref()
                .is_none_or(|old| (old.rank, old.score) <= (print.rank, score))
            {
                *wall = Some(print.clone());
            }
            ledger.last = Some(print);
        }
        self.go(Phase::Award);
        Action::Sound(if won {
            "SFX_DEX_FANFARE_50_79"
        } else {
            "SFX_READ_TEXT"
        })
    }
    fn input(
        &mut self,
        state: &mut GameState,
        data: &crystal_assets::GameDataSet,
        key: GameButton,
    ) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        use Phase::*;
        if self.quit {
            if key == A {
                self.go(Desk);
                self.quit = false;
            }
            if key == B {
                self.quit = false;
            }
            return Action::Stay;
        }
        if key == B && self.phase != Award {
            match self.phase {
                Desk => return Action::Exit,
                Guide | Class | Cabinet | Gallery => self.go(Desk),
                Rank => {
                    self.go(Class);
                    self.cursor = self.class;
                }
                Lineup => {
                    self.go(Rank);
                    self.cursor = self.rank;
                }
                _ => self.quit = true,
            }
            return Action::Stay;
        }
        if matches!(key, Up | Down | Left | Right) && self.phase != Walk {
            let back = matches!(key, Left | Up);
            if self.phase == Desk && matches!(key, Left | Right) {
                let party = &state.storage.party.pokemon;
                self.slot = cycle(self.slot, self.eligible.len(), back);
                if let Some(mon) = party[self.eligible[self.slot]].as_ref() {
                    self.partner = partner_id(mon);
                    self.nature = habits::temperament(mon);
                    self.entrants[0] = member(mon);
                }
            } else {
                let n = match self.phase {
                    Desk => 5,
                    Class | Rank | Cabinet | Gallery => 5,
                    Guide => 7,
                    Care => 6,
                    Choose => self.entrants[0].count(),
                    _ => return Action::Stay,
                };
                loop {
                    self.cursor = cycle(self.cursor, n, back);
                    if self.phase != Care || !self.care.contains(&self.cursor) {
                        break;
                    }
                }
            }
            return Action::Sound("SFX_SWITCH_POCKETS");
        }
        match (self.phase, key) {
            (Desk, A | Start) => match self.cursor {
                0 => self.go(Class),
                1 => self.go(Guide),
                2 => self.go(Cabinet),
                3 => self.go(Gallery),
                _ => return Action::Talk,
            },
            (Guide, A) => {
                if self.cursor < 6 {
                    self.cursor += 1;
                } else {
                    self.go(Desk)
                }
            }
            (Cabinet, A) => {
                let r = state.northstar.show.partners.get_mut(&self.partner);
                if let Some(r) = r {
                    loop {
                        r.accessory = (r.accessory + 1) % 8;
                        if r.owns(r.accessory) {
                            break;
                        }
                    }
                }
            }
            (Gallery, A) => self.go(Desk),
            (Class, A) => {
                self.class = self.cursor;
                self.go(Rank);
                self.cursor = self.tier(state);
            }
            (Rank, A) if self.cursor <= self.tier(state) => {
                self.rank = self.cursor;
                self.start(state, data);
            }
            (Lineup, A) => self.go(Care),
            (Care, A) => {
                let choice = self.cursor;
                self.care.push(choice);
                self.since = self.clock;
                let liked = self.wanted().contains(&choice);
                self.response = if liked {
                    appeal::RESPONSE[choice]
                } else {
                    "A little distracted"
                };
                self.entrants[0].marks[0] += if liked { 6 } else { 2 };
                if self.care.len() == 3 {
                    let points = (self.entrants[0].marks[0] + 2).min(20);
                    self.entrants[0].marks[0] = points;
                    self.entrants[0].focus = if points >= 16 { 5 } else { 3 };
                    let response = self.response;
                    self.go(Inspection);
                    self.response = response;
                } else {
                    while self.care.contains(&self.cursor) {
                        self.cursor = (self.cursor + 1) % 6;
                    }
                }
                return Action::Sound(if liked {
                    "SFX_GET_COIN_FROM_SLOTS"
                } else {
                    "SFX_READ_TEXT"
                });
            }
            (Inspection, A) => self.go(Walk),
            (Walk, button) => {
                let at = self.course.index;
                if self.course.input(button) {
                    self.entrants[0].marks[1] = self.course.score();
                    self.go(WalkScore);
                    return Action::Sound("SFX_HIT_END_OF_EXP_BAR");
                }
                if at != self.course.index {
                    return Action::Sound("SFX_GET_COIN_FROM_SLOTS");
                }
                return Action::Stay;
            }
            (WalkScore, A) => self.next_turn(),
            (Choose, A) => self.play(self.cursor),
            (Act, A | Start) => {
                if self.beat == 3 {
                    self.go(Standings);
                } else {
                    self.beat += 1;
                    self.next_actor();
                }
            }
            (Standings, A | Start) => {
                if self.round == 4 {
                    return self.finish(state);
                }
                self.round += 1;
                self.next_turn();
            }
            (Award, A | B) => self.go(Desk),
            (Choose, Select) => {
                self.cursor = self.entrants[0].moves.len() + 4;
            }
            _ => return Action::Stay,
        }
        if self.phase == Act {
            return Action::Sound(if self.outcome.as_ref().is_some_and(|o| o.ovation) {
                "SFX_HIT_END_OF_EXP_BAR"
            } else {
                "SFX_THROW_BALL"
            });
        }
        Action::Sound("SFX_READ_TEXT_2")
    }

    pub(in crate::bevy_shell) fn tick(&mut self, dt: usize) -> bool {
        let last = self.clock;
        self.clock = self.clock.wrapping_add(dt.min(15) as u32);
        !self.reduced && last / 4 != self.clock / 4
    }
    fn age(&self) -> u32 {
        if self.reduced {
            48
        } else {
            self.clock.wrapping_sub(self.since)
        }
    }
    pub(super) fn view(&self, state: &GameState, paint: bool) -> Canvas {
        let mut c = Canvas::new(paint);
        self.draw(&mut c, state);
        c
    }
}
