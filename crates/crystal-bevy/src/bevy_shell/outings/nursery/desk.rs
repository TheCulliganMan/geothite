//! Transactions from the picture book use the same caretaker commands as the
//! two NPC scripts. The summary and the confirmation are read-only.
use anyhow::Result;
use crystal_assets::{RuntimeDayCareAction as Exchange, RuntimeDayCareCaretaker as Keeper};
use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::state::GameState;
use crystal_core::systems::special_routines::{self, SpecialRoutineEffect};

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY};
use super::{
    Action, BevyRuntimeShell, KEYS, Nursery, ROOMS, View, Visit, cycle, label, notice, partner,
    resident, rooms,
};

fn quote(shell: &BevyRuntimeShell, mon: &Pokemon) -> Option<(u8, u32)> {
    let level =
        special_routines::day_care_level_from_experience(mon, shell.shell.runtime().growth_rates())
            .ok()?;
    Some((level, special_routines::day_care_fee(mon.level, level)))
}

fn party_slots(state: &GameState) -> Vec<usize> {
    state
        .storage
        .party
        .pokemon
        .iter()
        .enumerate()
        .filter_map(|(i, mon)| mon.as_ref().map(|_| i))
        .collect()
}

impl Nursery {
    fn exchange(&self, state: &GameState) -> Exchange {
        if self.desk == 2 {
            Exchange::CollectEgg
        } else if resident(self.care(state), self.desk).is_some() {
            Exchange::Withdraw
        } else {
            Exchange::Deposit
        }
    }

    fn confirm(&mut self, shell: &mut BevyRuntimeShell, visit: &mut Visit) -> Result<Action> {
        let state = shell.shell.session().state();
        if state.current_day_care_id() != Some(KEYS[self.site]) {
            self.view = View::Desk;
            return Ok(notice(
                format!("VISIT {} DAY CARE", ROOMS[self.site]),
                "TRANSFERS ARE IN PERSON",
            ));
        }
        let exchange = self.exchange(state);
        let slot = (exchange == Exchange::Deposit).then_some(self.slot);
        if slot.is_some() && partner(state, self.slot).is_none() {
            self.view = View::Desk;
            return Ok(notice("THAT SLOT IS EMPTY", "CHOOSE A PARTNER FIRST"));
        }
        let keeper = if self.desk == 1 {
            Keeper::Lady
        } else {
            Keeper::Man
        };
        let used = shell.shell.use_day_care(keeper, exchange, slot)?;
        self.view = View::Desk;
        let SpecialRoutineEffect::DayCareInteraction {
            success,
            reason,
            level,
            ..
        } = used.outcome.effect
        else {
            anyhow::bail!("Day Care command returned a different operation");
        };
        if !success {
            let info = match reason.as_deref() {
                Some("egg") => "CARRY EGGS IN YOUR PARTY",
                Some("mail") => "REMOVE ITS MAIL FIRST",
                Some("last_healthy_mon" | "only_one_mon") => "KEEP A HEALTHY PARTNER",
                Some("party_full") => "FREE ONE PARTY SLOT",
                Some("not_enough_money") => "CHECK THE PICKUP FEE",
                Some("no_egg") => "NO EGG READY HERE",
                Some("occupied") => "THIS SPACE IS TAKEN",
                _ => "ASK THE CARETAKER HERE",
            };
            return Ok(notice("NO CHANGE", info));
        }
        self.load(shell, visit);
        let state = shell.shell.session().state();
        visit.partner = state
            .storage
            .party
            .pokemon
            .iter()
            .position(|m| m.as_ref().is_some_and(|p| !p.is_egg))
            .unwrap_or(0);
        Ok(match exchange {
            Exchange::Deposit => notice("CHECKED IN", "WALK TO HELP THEM GROW"),
            Exchange::Withdraw => notice(
                format!("WELCOME BACK  LV {}", level.unwrap_or(1)),
                "YOUR PARTNER IS RESTED",
            ),
            Exchange::CollectEgg => notice("YOU RECEIVED AN EGG", "SEE EGGS FOR PROGRESS"),
            Exchange::Open | Exchange::Inspect => Action::Stay,
        })
    }

    pub(super) fn press_desk(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Start, Up};
        let state = shell.shell.session().state();
        match self.view {
            View::Desk => match button {
                B | Start => self.view = View::Window,
                Up | Down | Left | Right => {
                    self.desk = cycle(self.desk, 3, matches!(button, Up | Left))
                }
                A if state.current_day_care_id() != Some(KEYS[self.site]) => {
                    return Ok(notice(
                        format!("VISIT {} DAY CARE", ROOMS[self.site]),
                        "TRANSFERS ARE IN PERSON",
                    ));
                }
                A if self.desk == 2 && !self.care(state).egg_present => {
                    return Ok(notice("NO EGG IS WAITING", "TRY THE PAIR PLANNER"));
                }
                A if self.exchange(state) == Exchange::Deposit => {
                    let Some(first) = party_slots(state).first().copied() else {
                        return Ok(notice("EMPTY PARTY", "BRING A PARTNER FIRST"));
                    };
                    self.slot = first;
                    self.view = View::Party;
                }
                A if resident(self.care(state), self.desk)
                    .is_some_and(|m| quote(shell, m).is_none()) =>
                {
                    return Ok(notice("NO QUOTE AVAILABLE", "ASK THE CARETAKER HERE"));
                }
                A => self.view = View::Confirm,
                _ => {}
            },
            View::Party => match button {
                B | Start => self.view = View::Desk,
                Up | Down | Left | Right => {
                    let slots = party_slots(state);
                    let i = slots
                        .iter()
                        .position(|&slot| slot == self.slot)
                        .unwrap_or(0);
                    if let Some(slot) =
                        slots.get(cycle(i, slots.len(), matches!(button, Up | Left)))
                    {
                        self.slot = *slot;
                    }
                }
                A => self.view = View::Confirm,
                _ => {}
            },
            View::Confirm => match button {
                B | Start => {
                    self.view = if self.exchange(state) == Exchange::Deposit {
                        View::Party
                    } else {
                        View::Desk
                    }
                }
                A => return self.confirm(shell, visit),
                _ => {}
            },
            _ => {}
        }
        Ok(Action::Stay)
    }

    pub(super) fn draw_desk(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit) {
        let state = shell.shell.session().state();
        let care = self.care(state);
        let t = visit.time();
        if self.view == View::Party {
            c.header("CHECK IN", ROOMS[self.site]);
            for (row, index) in party_slots(state).into_iter().enumerate() {
                let Some(mon) = partner(state, index) else {
                    continue;
                };
                let y = 16 + row as i32 * 19;
                let active = self.slot == index;
                c.frame(
                    3,
                    y,
                    154,
                    18,
                    if active { GOLD } else { SEA },
                    if active { SEA } else { NAVY },
                );
                if mon.is_egg {
                    rooms::egg(c, 15, y + 9, 1, 0);
                } else {
                    c.walker(
                        visit.art.partner(mon),
                        15,
                        y + 17,
                        1,
                        0,
                        if active { t / 12 } else { 0 },
                    );
                }
                c.text(28, y + 5, &label(mon), PAPER);
                let hint = if mon.is_egg {
                    "HATCH".to_owned()
                } else if let Some(other) = resident(care, self.desk ^ 1) {
                    let score =
                        special_routines::day_care_compatibility_score(Some(mon), Some(other));
                    match score {
                        0 => "NO EGG".into(),
                        255 => "RELATED".into(),
                        _ => "PAIR OK".into(),
                    }
                } else {
                    format!("LV {}", mon.level)
                };
                c.text(104, y + 5, &hint, if active { GOLD } else { SKY });
            }
            c.footer("U/D CHOOSE  A NEXT  B BACK");
            return;
        }
        if self.view == View::Confirm {
            c.header("CONFIRM", &format!("¥{}", state.money));
            c.frame(5, 20, 150, 102, SEA, NAVY);
            c.oval(80, 66, 32, 6, NIGHT);
            match self.exchange(state) {
                Exchange::CollectEgg => {
                    rooms::egg(c, 80, 48, 2, t);
                    c.center(79, "TAKE THIS EGG?", GOLD);
                    c.center(97, "WALK WITH IT TO HATCH", PAPER);
                }
                Exchange::Deposit => {
                    if let Some(mon) = partner(state, self.slot) {
                        if mon.is_egg {
                            rooms::egg(c, 80, 48, 2, t);
                        } else {
                            c.walker(visit.art.partner(mon), 80, 67, 2, 0, t / 14);
                        }
                        c.center(76, &format!("LEAVE {}?", label(mon)), GOLD);
                    }
                    c.center(92, "PICKUP COSTS ¥100", PAPER);
                    c.center(104, "PLUS ¥100 PER LEVEL", MINT);
                }
                Exchange::Withdraw => {
                    if let Some(mon) = resident(care, self.desk)
                        && let Some((level, fee)) = quote(shell, mon)
                    {
                        c.walker(visit.art.partner(mon), 80, 67, 2, 0, t / 14);
                        c.center(76, &format!("TAKE {}?", label(mon)), GOLD);
                        c.center(92, &format!("LV {} TO {}", mon.level, level), PAPER);
                        c.center(
                            104,
                            &format!("PAY ¥{fee}"),
                            if state.money < fee { RED } else { MINT },
                        );
                    }
                }
                _ => {}
            }
            c.footer("A CONFIRM    B CANCEL");
            return;
        }
        c.header(ROOMS[self.site], &format!("¥{}", state.money));
        for (i, title) in ["MAN", "LADY", "NEST"].into_iter().enumerate() {
            let y = 18 + 36 * i as i32;
            let on = self.desk == i;
            c.frame(
                3,
                y,
                154,
                34,
                if on { GOLD } else { SEA },
                if on { SEA } else { NAVY },
            );
            c.text(41, y + 6, title, if on { GOLD } else { SKY });
            if let Some(mon) = resident(care, i) {
                c.walker(
                    visit.art.partner(mon),
                    21,
                    y + 32,
                    2,
                    0,
                    if on { t / 13 } else { 0 },
                );
                c.text(76, y + 6, &label(mon), PAPER);
                if let Some((level, fee)) = quote(shell, mon) {
                    c.text(41, y + 20, &format!("LV {level}  ¥{fee}"), MINT);
                }
            } else if i == 2 && care.egg_present {
                rooms::egg(c, 21, y + 15, 2, t);
                c.text(41, y + 20, "EGG READY", MINT);
            } else {
                c.text(
                    41,
                    y + 20,
                    if i == 2 {
                        "NO EGG YET"
                    } else {
                        "SPACE AVAILABLE"
                    },
                    PAPER,
                );
            }
        }
        c.footer(if state.current_day_care_id() == Some(KEYS[self.site]) {
            "U/D DESK  A USE  B BACK"
        } else {
            "VISIT IN PERSON  B BACK"
        });
    }
}
