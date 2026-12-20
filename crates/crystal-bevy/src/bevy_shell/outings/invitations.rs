//! The phone offers an appointment, never a warp or a remote battle.
use super::canvas::{GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY};
use super::{Action, BevyRuntimeShell, Canvas, Page, Visit, cycle, notice};
use anyhow::Result;
use crystal_assets::FieldInvitation;
use crystal_core::input::GameButton;

pub(super) struct Book {
    rows: Vec<FieldInvitation>,
    cursor: usize,
}

impl Book {
    pub(super) fn new(shell: &mut BevyRuntimeShell) -> Self {
        Self {
            rows: shell
                .runtime
                .data()
                .field_invitations(shell.shell.session_mut().state_mut()),
            cursor: 0,
        }
    }
}

impl Page for Book {
    fn animated(&self, _: &Visit) -> bool {
        false
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        _: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        match b {
            B | Start => return Ok(Action::Field),
            Up | Down => self.cursor = cycle(self.cursor, self.rows.len(), b == Up),
            Left | Right => {
                for _ in 0..5 {
                    self.cursor = cycle(self.cursor, self.rows.len(), b == Left)
                }
            }
            A => {
                if let Some(row) = self.rows.get(self.cursor) {
                    if !row.ready() {
                        return Ok(notice(
                            "STILL TRAINING",
                            if row.needs_pair {
                                "BRING TWO FIT PARTNERS"
                            } else {
                                "WIN OTHER BATTLES FIRST"
                            },
                        ));
                    }
                    let cancelling = row.booked;
                    let id = row.id.clone();
                    if shell
                        .runtime
                        .data()
                        .book_field_invitation(shell.shell.session_mut().state_mut(), &id)
                    {
                        for item in &mut self.rows {
                            item.booked = !cancelling && item.id == id;
                        }
                        super::mark_runtime_snapshot_dirty(shell);
                        return Ok(if cancelling {
                            notice("PLANS CANCELLED", "CALL AGAIN ANYTIME")
                        } else {
                            notice("SEE YOU ON THE ROUTE", "TALK TO ME THERE")
                        });
                    }
                }
            }
            Select => return Ok(notice("ONE PLAN AT A TIME", "MORE BADGES RAISE LEVELS")),
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, _: &BevyRuntimeShell, _: &Visit) {
        c.rect(0, 0, 160, 144, NIGHT);
        let ready = self.rows.iter().filter(|i| i.ready()).count();
        c.header("REMATCHES", &format!("{ready} READY"));
        let Some(row) = self.rows.get(self.cursor) else {
            c.frame(4, 22, 152, 47, SEA, NAVY);
            c.center(30, "LET'S MEET AGAIN!", GOLD);
            c.center(45, "BEAT A ROUTE TRAINER", PAPER);
            c.center(56, "TO SWAP NUMBERS.", PAPER);
            c.center(80, "WIN 3 OTHER BATTLES.", MINT);
            c.center(93, "THEN CALL AND MEET", PAPER);
            c.center(104, "ON THEIR ROUTE.", PAPER);
            c.footer("B BACK TO THE FIELD");
            return;
        };
        let top = self
            .cursor
            .saturating_sub(2)
            .min(self.rows.len().saturating_sub(5));
        for (i, r) in self.rows.iter().enumerate().skip(top).take(5) {
            let y = 17 + 13 * (i - top) as i32;
            let selected = i == self.cursor;
            let tag = if r.booked {
                "PLAN"
            } else if r.ready() {
                "READY"
            } else {
                "WAIT"
            };
            c.rect(3, y, 154, 12, if selected { GOLD } else { NAVY });
            c.text(
                6,
                y + 2,
                &format!(
                    "R{:02} {}",
                    r.road,
                    r.name.chars().take(12).collect::<String>()
                ),
                if selected { NIGHT } else { PAPER },
            );
            c.text(
                124,
                y + 2,
                tag,
                if selected {
                    NIGHT
                } else if r.ready() {
                    MINT
                } else {
                    SKY
                },
            );
        }
        c.center(
            86,
            &format!(
                "{}   LV {}   {}/{}",
                row.tier,
                row.level,
                self.cursor + 1,
                self.rows.len()
            ),
            GOLD,
        );
        c.center(99, &format!("ROUTE {}   {}", row.road, row.name), PAPER);
        let tip = if row.needs_pair {
            "BRING TWO FIT PARTNERS".into()
        } else if row.wins_left > 0 {
            format!(
                "WIN {} MORE BATTLE{}",
                row.wins_left,
                if row.wins_left == 1 { "" } else { "S" }
            )
        } else if row.booked {
            "TALK ON THE ROUTE".into()
        } else {
            "CALL THEN MEET IN PERSON".into()
        };
        c.center(113, &tip, MINT);
        c.footer(if row.booked {
            "A CANCEL  L/R PAGE B EXIT"
        } else if row.ready() {
            "A CALL  L/R PAGE  B EXIT"
        } else {
            "L/R PAGE  SELECT HELP  B"
        });
    }
}
