//! Host and guest use exactly the same furniture renderer. Visitors never
//! get an editor, permission to sleep for friendship, or a deed by visiting.
use crystal_core::input::GameButton;
use crystal_core::state::GameState;

use super::super::canvas::{GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY};
use super::invitation::{self, LETTERS, Mail, NOTES};
use super::{Action, Cabin, Canvas, Mode, cycle, notice};

impl Cabin {
    pub(super) fn keyboard(&mut self) {
        self.mode = Mode::Read;
        self.code.clear();
        self.keypad = 0;
    }

    pub(super) fn friends(&mut self) {
        self.mode = Mode::Friends;
        self.offset = 0;
    }

    fn inbox(&mut self, state: &GameState) {
        self.mode = if state.northstar.cabin.owned {
            Mode::Desk
        } else {
            Mode::Porch
        };
    }

    fn accept(&mut self, state: &mut GameState) -> Action {
        let home = &mut state.northstar.cabin;
        match invitation::decode(&self.code) {
            None => notice("CHECK YOUR CARD", "LETTER OR LENGTH ERROR"),
            Some(Mail::Thanks { host, guest, note }) => {
                if !home.owned || invitation::name(&state.player_name) != host {
                    return notice("ADDRESSED TO", host);
                }
                let line = format!("{guest}  {}", NOTES[note]);
                if !home.guestbook.contains(&line) {
                    if home.guestbook.len() == 12 {
                        home.guestbook.pop();
                    }
                    home.guestbook.insert(0, line);
                }
                self.offset = 0;
                self.mode = Mode::Notes;
                Action::Cue("SFX_READ_TEXT")
            }
            Some(Mail::Visit(card)) => {
                let host = card.host.clone();
                self.guest = Some(card);
                self.arrive(state, 0);
                notice(format!("VISITING {host}"), "START THANKS AND SAVE")
            }
        }
    }

    pub(super) fn social(&mut self, state: &mut GameState, b: GameButton) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        match self.mode {
            Mode::Write => match b {
                B if self.guest.is_some() => self.mode = Mode::Walk,
                B => self.mode = Mode::Desk,
                Up | Left => self.offset = cycle(self.offset, self.code.len().div_ceil(60), true),
                Down | Right => {
                    self.offset = cycle(self.offset, self.code.len().div_ceil(60), false)
                }
                A => {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = invitation::prompt(Some(&self.code));
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        return notice("SHARE ALL CODE PAGES", "FRIENDS USE ENTER CARD");
                    }
                }
                _ => {}
            },
            Mode::Read => match b {
                Left => self.keypad = cycle(self.keypad, 32, true),
                Right => self.keypad = cycle(self.keypad, 32, false),
                Up => self.keypad = (self.keypad + 24) % 32,
                Down => self.keypad = (self.keypad + 8) % 32,
                A if self.code.len() < 160 => self.code.push(LETTERS[self.keypad] as char),
                B if self.code.is_empty() => self.inbox(state),
                B => {
                    self.code.pop();
                }
                Start => return self.accept(state),
                Select => {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(text) = invitation::prompt(None) {
                        if text.is_empty() {
                            self.code.clear();
                        } else if invitation::decode(&text).is_none() {
                            return notice("COULD NOT READ THAT CARD", "COPY THE COMPLETE CODE");
                        } else {
                            self.code = text;
                            return self.accept(state);
                        }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    self.code.clear();
                }
                _ => {}
            },
            Mode::Notes => {
                let n = state.northstar.cabin.guestbook.len();
                match b {
                    B => self.mode = Mode::Desk,
                    A => self.keyboard(),
                    Up | Left => self.offset = cycle(self.offset, n, true),
                    Down | Right => self.offset = cycle(self.offset, n, false),
                    _ => {}
                }
            }
            Mode::Friends => {
                let list = &mut state.northstar.cabin.bookmarks;
                match b {
                    B => self.inbox(state),
                    Up | Left => self.offset = cycle(self.offset, list.len(), true),
                    Down | Right => self.offset = cycle(self.offset, list.len(), false),
                    A if !list.is_empty() => {
                        self.code.clone_from(&list[self.offset]);
                        return self.accept(state);
                    }
                    A => self.keyboard(),
                    Select if !list.is_empty() => self.mode = Mode::Forget,
                    _ => {}
                }
            }
            Mode::Forget => match b {
                A => {
                    let list = &mut state.northstar.cabin.bookmarks;
                    list.remove(self.offset);
                    self.offset = self.offset.min(list.len().saturating_sub(1));
                    self.mode = Mode::Friends;
                    return notice("BOOKMARK REMOVED", "THE CABIN IS UNCHANGED");
                }
                B | Select => self.mode = Mode::Friends,
                _ => {}
            },
            Mode::Thank => match b {
                B => self.mode = Mode::Walk,
                Up | Left => self.note = cycle(self.note, NOTES.len(), true),
                Down | Right => self.note = cycle(self.note, NOTES.len(), false),
                A => {
                    if let Some(card) = &self.guest {
                        self.code = invitation::thanks(&card.host, &state.player_name, self.note);
                        self.offset = 0;
                        self.mode = Mode::Write;
                    }
                }
                Select => {
                    if let Some(card) = &self.guest {
                        let code = invitation::invite(&card.host, &card.cabin);
                        let list = &mut state.northstar.cabin.bookmarks;
                        if list.contains(&code) {
                            return notice("ALREADY BOOKMARKED", "SEE VISIT FRIEND");
                        }
                        if list.len() == 6 {
                            return notice("SIX BOOKMARKS FULL", "REMOVE ONE TO SAVE");
                        }
                        list.push(code);
                        return notice("CABIN BOOKMARKED", "REVISIT FROM FRIENDS");
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Action::Stay
    }

    pub(super) fn draw_social(&self, c: &mut Canvas, state: &GameState) {
        match self.mode {
            Mode::Write => {
                let pages = self.code.len().div_ceil(60);
                c.header(
                    if self.guest.is_some() {
                        "THANK YOU"
                    } else {
                        "INVITATION"
                    },
                    &format!("{}/{}", self.offset + 1, pages),
                );
                c.center(20, "SHARE WITH A FRIEND", PAPER);
                c.frame(6, 33, 148, 48, SKY, NAVY);
                for (i, part) in self
                    .code
                    .as_bytes()
                    .chunks(20)
                    .skip(self.offset * 3)
                    .take(3)
                    .enumerate()
                {
                    c.center(
                        39 + i as i32 * 13,
                        std::str::from_utf8(part).unwrap_or(""),
                        MINT,
                    );
                }
                c.center(87, "SEND VIA WHISPER", GOLD);
                c.center(101, "FRIEND USES ENTER CARD", PAPER);
                c.center(115, "ONLY YOUR NAME AND DESIGN", SKY);
                c.footer(if cfg!(target_arch = "wasm32") {
                    "A COPY   L/R PAGE   B OUT"
                } else {
                    "L/R PAGE           B OUT"
                });
            }
            Mode::Read => {
                c.header("ENTER CARD", &format!("{} / 160", self.code.len()));
                let start = self.code.len().saturating_sub(44);
                c.frame(4, 17, 152, 26, SEA, NAVY);
                for (i, line) in self.code[start..].as_bytes().chunks(22).enumerate() {
                    c.center(
                        21 + i as i32 * 10,
                        std::str::from_utf8(line).unwrap_or(""),
                        PAPER,
                    );
                }
                for (i, &b) in LETTERS.iter().enumerate() {
                    let x = 15 + (i as i32 % 8) * 18;
                    let y = 49 + (i as i32 / 8) * 15;
                    let on = self.keypad == i;
                    if on {
                        c.frame(x - 7, y - 3, 14, 13, GOLD, MINT);
                    }
                    c.middle(
                        x,
                        y,
                        &(b as char).to_string(),
                        if on { NIGHT } else { PAPER },
                    );
                }
                c.center(109, "A TYPE    B ERASE OR OUT", SKY);
                c.footer(if cfg!(target_arch = "wasm32") {
                    "SELECT PASTE   START OPEN"
                } else {
                    "SELECT CLEAR   START OPEN"
                });
            }
            Mode::Notes => {
                let notes = &state.northstar.cabin.guestbook;
                c.header("GUESTBOOK", &format!("{} / 12", notes.len()));
                if notes.is_empty() {
                    c.center(50, "NO LETTERS YET", GOLD);
                    c.center(66, "GIVE A FRIEND A CARD", PAPER);
                    c.center(80, "ENTER THEIR REPLY HERE", SKY);
                }
                for (i, note) in notes.iter().enumerate().skip(self.offset / 4 * 4).take(4) {
                    let y = 19 + (i % 4) as i32 * 27;
                    let (guest, text) = note.split_once("  ").unwrap_or(("GUEST", note));
                    c.frame(
                        4,
                        y,
                        152,
                        24,
                        if i == self.offset { GOLD } else { SEA },
                        NAVY,
                    );
                    c.text(10, y + 3, guest, MINT);
                    c.text(10, y + 13, text, PAPER);
                }
                c.footer("A ENTER REPLY     B BACK");
            }
            Mode::Forget => {
                let code = &state.northstar.cabin.bookmarks[self.offset];
                c.header("SAVED VISITS", "REMOVE?");
                c.center(37, "FORGET THIS VISIT?", GOLD);
                if let Some(Mail::Visit(card)) = invitation::decode(code) {
                    c.center(55, &card.host, PAPER);
                    c.center(67, super::SITES[usize::from(card.cabin.plot)].0, MINT);
                }
                c.center(92, "YOU WILL NEED THE CARD", SKY);
                c.center(104, "TO VISIT AGAIN.", SKY);
                c.footer("A FORGET    B KEEP");
            }
            Mode::Friends => {
                let list = &state.northstar.cabin.bookmarks;
                c.header("SAVED VISITS", &format!("{} / 6", list.len()));
                if list.is_empty() {
                    c.center(50, "NO BOOKMARKS", GOLD);
                    c.center(66, "ENTER AN INVITATION", PAPER);
                    c.center(80, "A TO ENTER A CARD", SKY);
                }
                for (i, code) in list.iter().enumerate() {
                    let y = 19 + i as i32 * 18;
                    let line = match invitation::decode(code) {
                        Some(Mail::Visit(card)) => format!(
                            "{}   {}",
                            card.host,
                            super::SITES[card.cabin.plot as usize].0
                        ),
                        _ => "OLD CARD".into(),
                    };
                    if i == self.offset {
                        c.frame(4, y - 2, 152, 14, GOLD, NAVY);
                        if c.0.pixels.is_empty() {
                            c.0.labels.push("SELECTED".into());
                        }
                    }
                    c.text(9, y + 1, &line, if i == self.offset { GOLD } else { PAPER });
                }
                c.footer(if list.is_empty() {
                    "A INVITE CODE   B BACK"
                } else {
                    "A GO SELECT FORGET B OUT"
                });
            }
            Mode::Thank => {
                c.header("SEND A NOTE", "GUEST");
                for (i, note) in NOTES.iter().enumerate() {
                    let y = 20 + i as i32 * 15;
                    if i == self.note {
                        c.frame(6, y - 3, 148, 13, RED, NAVY);
                    }
                    c.center(y, note, if i == self.note { GOLD } else { PAPER });
                }
                c.center(114, "SELECT BOOKMARK CABIN", MINT);
                c.footer("A MAKE CARD       B BACK");
            }
            _ => {}
        }
    }
}
