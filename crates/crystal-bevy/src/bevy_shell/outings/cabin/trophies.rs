//! The same pieces seen on the workbench, including prizes earned before
//! the trainer owns a cabin. Browsing never grants or places furniture.
use anyhow::Result;
use crystal_core::input::GameButton;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY, wave};
use super::super::{Action, BevyRuntimeShell, Page, Visit, cycle};
use super::{GOODS, ROOMS, pieces, workshop};

#[derive(Default)]
pub(in crate::bevy_shell::outings) struct Trophies {
    selected: usize,
}

impl Page for Trophies {
    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        _visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        let goals = workshop::milestones(shell.shell.session().state());
        match button {
            B | Select | Start => return Ok(Action::Back),
            A => {
                for _ in 0..goals.len() {
                    self.selected = cycle(self.selected, goals.len(), false);
                    let (count, goal) = goals[self.selected];
                    if count < goal {
                        break;
                    }
                }
            }
            Left | Right | Up | Down => {
                self.selected = cycle(self.selected, goals.len(), matches!(button, Left | Up));
            }
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let home = &state.northstar.cabin;
        let goals = workshop::milestones(state);
        let earned = goals.iter().filter(|(n, goal)| n >= goal).count();
        let t = v.time();
        c.header("TROPHY CASE", &format!("{earned}/8 EARNED"));
        for (i, (n, goal)) in goals.into_iter().enumerate() {
            let x = 13 + i as i32 * 19;
            let edge = if i == self.selected { GOLD } else { SEA };
            c.frame(x - 9, 16, 18, 21, edge, NAVY);
            if n >= goal {
                pieces::paint(c, x, 34, i as u8 + 16, 0, 1, t);
            } else {
                c.middle(x, 23, "?", SKY);
            }
        }
        let kind = 16 + self.selected;
        let (name, _, hint) = GOODS[kind];
        let (count, goal) = goals[self.selected];
        c.frame(4, 40, 54, 54, SEA, NAVY);
        pieces::paint(c, 31, 91, kind as u8, 0, 3, t);
        if count >= goal {
            c.star(51, 47, 2 + wave(t, 32, 2), PAPER);
        }
        c.text(63, 48, name, GOLD);
        c.text(
            63,
            62,
            &format!("GOAL  {}/{}", count.min(goal), goal),
            PAPER,
        );
        c.meter(63, 75, 90, count as i32, goal as i32, MINT);
        c.center(99, hint, PAPER);
        let location = if count < goal {
            "CABIN DISPLAY PRIZE"
        } else if !home.owned {
            "READY FOR YOUR FIRST HOME"
        } else if let Some(item) = home.floor.iter().find(|p| usize::from(p.kind) == kind) {
            ROOMS[usize::from(item.room)]
        } else {
            "READY IN THE CATALOG"
        };
        c.center(114, location, MINT);
        c.footer(if earned < goals.len() {
            "L/R VIEW  A MISSING B BACK"
        } else {
            "L/R VIEW  ALL 8  B BACK"
        });
    }
}
