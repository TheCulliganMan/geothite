//! Handheld camera. A pending exposure is owned by the print or comparison
//! screen until the player keeps it. Only the final confirmation edits a save.
mod album;
mod club;
mod finder;

use std::mem;

use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar::{Northstar, Photo};
use crystal_core::state::GameState;

use super::canvas::{Canvas, MINT, PAPER};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, notice};
use club::Award;
use finder::Finder;

pub(super) const CAPACITY: usize = 36;

enum View {
    Finder,
    Pan,
    Print(Photo),
    Replace { shot: Photo, confirm: bool },
    Album,
    Full,
    Delete,
    Jobs { selected: usize, from: Origin },
}

enum Origin {
    Finder,
    Album,
    Pan,
}

pub(super) struct Camera {
    view: View,
    finder: Finder,
    camp_partner: usize,
    index: usize,
    new_awards: u16,
}

impl Camera {
    pub(super) fn new(shell: &BevyRuntimeShell, v: &mut Visit) -> Self {
        let state = shell.shell.session().state();
        for p in &state.northstar.photos {
            v.art.load(&shell.asset_root, &p.species, p.shiny);
        }
        Self {
            view: View::Finder,
            camp_partner: v.partner,
            finder: Finder::new(state, v),
            index: state.northstar.photos.len().saturating_sub(1),
            new_awards: 0,
        }
    }

    /// Open the latest print or the club from the Outings guide.
    pub(super) fn album(&mut self, state: &GameState, jobs: bool) {
        self.index = state.northstar.photos.len().saturating_sub(1);
        self.view = if jobs {
            self.jobs(&state.northstar, Origin::Finder)
        } else {
            View::Album
        };
    }

    fn jobs(&self, book: &Northstar, from: Origin) -> View {
        View::Jobs {
            selected: club::first_job(book, self.new_awards),
            from,
        }
    }

    fn browse(&mut self, count: usize, button: GameButton) {
        use GameButton::*;
        self.index = match button {
            Left | Right => cycle(self.index, count, button == Left),
            Up => self.index.saturating_sub(6),
            Down => (self.index + 6).min(count.saturating_sub(1)),
            _ => self.index,
        };
    }

    fn keep(&mut self, state: &mut GameState, shot: Photo, replace: Option<usize>) -> Action {
        let book = &mut state.northstar;
        let award = Award::preview(book, state.money, &shot, replace);
        if let Some(index) = replace {
            book.photos.remove(index);
        }
        self.index = book.photos.len();
        book.photos.push(shot);
        self.view = View::Album;
        self.new_awards = award.jobs;
        if award.jobs == 0 {
            return Action::Cue("SFX_ITEM");
        }
        book.challenges |= award.jobs;
        state.money += award.paid;
        notice(award.title(), format!("PRINT SAVED   +¥{}", award.paid))
    }

    fn snap(&mut self, state: &GameState, v: &Visit) -> Action {
        let Some(exposure) = self.finder.exposure(state, v) else {
            return notice("NO SUBJECT", "PICK A PARTNER");
        };
        let shot = exposure.photo;
        if v.art.get(&shot.species, shot.shiny).is_none() {
            return notice("NO PORTRAIT", "PICK ANOTHER PARTNER");
        }
        self.view = View::Print(shot);
        Action::Cue("SFX_POKEBALLS_PLACED_ON_TABLE")
    }
}

impl Page for Camera {
    fn animated(&self, visit: &Visit) -> bool {
        !visit.reduced && !visit.text && matches!(self.view, View::Finder | View::Pan)
    }

    fn music(&self) -> Option<&'static games::Game> {
        matches!(
            self.view,
            View::Finder | View::Pan | View::Print(_) | View::Replace { .. }
        )
        .then_some(&games::VIEWFINDER)
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        let state = shell.shell.session_mut().state_mut();
        let book = &state.northstar;
        let n = book.photos.len();
        self.view = match mem::replace(&mut self.view, View::Finder) {
            View::Finder => match button {
                A => return Ok(self.snap(state, v)),
                B => {
                    v.partner = self.camp_partner;
                    return Ok(Action::Back);
                }
                Start if self.finder.exposure(state, v).is_some() => View::Pan,
                Select => View::Album,
                _ => {
                    self.finder.adjust(state, v, button);
                    View::Finder
                }
            },
            View::Pan => match button {
                B | Start => View::Finder,
                Select => self.jobs(book, Origin::Pan),
                _ => {
                    self.finder.pan(button);
                    if button == A { View::Finder } else { View::Pan }
                }
            },
            View::Jobs { selected, from } => match button {
                A => View::Finder,
                Select => View::Album,
                B | Start => match from {
                    Origin::Finder => View::Finder,
                    Origin::Album => View::Album,
                    Origin::Pan => View::Pan,
                },
                _ => View::Jobs {
                    selected: cycle(selected, club::JOBS.len(), matches!(button, Up | Left)),
                    from,
                },
            },
            View::Print(shot) => match button {
                A if n < CAPACITY => return Ok(self.keep(state, shot, None)),
                A => View::Replace {
                    shot,
                    confirm: false,
                },
                B => View::Finder,
                _ => View::Print(shot),
            },
            View::Replace { shot, confirm } => match (button, confirm) {
                (A, true) => return Ok(self.keep(state, shot, Some(self.index))),
                (A, false) => View::Replace {
                    shot,
                    confirm: true,
                },
                (B, false) => View::Print(shot),
                (B, true) => View::Replace {
                    shot,
                    confirm: false,
                },
                _ => {
                    if !confirm {
                        self.browse(n, button);
                    }
                    View::Replace { shot, confirm }
                }
            },
            View::Album => match button {
                B => View::Finder,
                Start => self.jobs(book, Origin::Album),
                A if n > 0 => View::Full,
                Select if n > 0 => View::Delete,
                _ => {
                    self.browse(n, button);
                    View::Album
                }
            },
            View::Full => match button {
                Up | Down | Left | Right => {
                    self.browse(n, button);
                    View::Full
                }
                _ => View::Album,
            },
            View::Delete => match button {
                A => {
                    state.northstar.photos.remove(self.index);
                    self.index = self.index.min(n.saturating_sub(2));
                    View::Album
                }
                B => View::Album,
                _ => View::Delete,
            },
        };
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let book = &state.northstar;
        match &self.view {
            View::Finder | View::Pan => {
                if let Some(exposure) = self.finder.exposure(state, v) {
                    exposure.draw(c, v, matches!(self.view, View::Pan));
                } else {
                    c.center(58, "NO SUBJECT", PAPER);
                    c.center(71, "BRING A HATCHED PARTNER", MINT);
                    c.footer("SEL ALBUM   B BACK");
                }
            }
            View::Jobs { selected, .. } => club::draw(c, book, self.new_awards, *selected),
            View::Print(p) => album::contact(c, p, v, state),
            View::Replace { shot, confirm } => {
                album::compare(c, v, state, self.index, shot, *confirm);
            }
            View::Full => album::full(c, v, &book.photos, self.index),
            View::Album | View::Delete => {
                album::browse(
                    c,
                    v,
                    &book.photos,
                    self.index,
                    matches!(self.view, View::Delete),
                );
            }
        }
    }
}
