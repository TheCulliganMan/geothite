//! Controller-only draft state. Changing tools or importing a look never writes
//! the save, changes the story identity, or consumes the game's random stream.
use super::{GameButton, PlayerAppearance, code};

pub(super) const ORDER: [usize; 18] =
    [0, 1, 2, 11, 6, 7, 8, 9, 10, 12, 4, 5, 13, 14, 15, 3, 16, 17];
pub(super) const SECTIONS: [&str; 4] = ["BODY", "FACE", "WEAR", "GEAR"];
const OUTFIT: usize = 1;
pub(super) const LOOK: usize = 5;
pub(super) const TOOLS: [&str; 7] = [
    "ENTER CODE",
    "OUTFITS",
    "MIX LOOK",
    "UNDO",
    "RESET LOOK",
    "LOOK",
    "BACK",
];

// These sets intentionally keep the player's features, hair and glasses.
pub(super) const SETS: [(&str, [i8; 9]); 8] = [
    ("LAKE", [0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("TRAIL", [1, 1, 1, 2, 3, 4, 0, 1, 2]),
    ("AURORA", [3, 4, 2, 4, 2, 2, 5, 1, 3]),
    ("RALLY", [1, 2, 6, 1, 1, 0, 6, 2, 4]),
    ("SUMMIT", [2, 7, 4, 5, 3, 5, 2, 0, 1]),
    ("GROVE", [0, 6, 5, 3, 2, 3, 0, 2, 2]),
    ("STORM", [2, 5, 3, 1, 0, 2, 3, 0, 4]),
    ("EMBER", [3, 3, 0, 2, 1, 1, 7, 3, 0]),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Panel {
    #[default]
    Look,
    Tools,
    Code,
    Reset,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::bevy_shell) struct Designer {
    pub(in crate::bevy_shell) appearance: PlayerAppearance,
    // Restoring a look returns to the starting design for the current base.
    pub(super) original: PlayerAppearance,
    pub(super) row: usize,
    pub(super) panel: Panel,
    pub(super) tool: usize,
    pub(super) outfit: usize,
    preset: usize,
    pub(super) cursor: usize,
    pub(super) typed: [u8; 12],
    pub(super) length: usize,
    pub(super) previous: Option<PlayerAppearance>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Edit {
    Preview,
    Reset,
    ChangeBase(isize),
    Cancel,
    Apply,
}

impl Designer {
    /// Match the two Minnesota field leads, down to cap vs knit hat and pack.
    /// A player can edit all traits independently after choosing a starting look.
    pub(in crate::bevy_shell) fn for_base(female: bool) -> Self {
        let appearance = PlayerAppearance::field_lead(female);
        Self {
            appearance,
            original: appearance,
            ..Self::default()
        }
    }

    pub(super) fn rebase(&mut self, female: bool) {
        let next = Self::for_base(female).appearance;
        if self.appearance == self.original && self.previous.is_none() {
            self.appearance = next;
        }
        self.original = next;
    }

    pub(super) fn input(&mut self, button: GameButton, creating: bool) -> Edit {
        match self.panel {
            Panel::Look => return self.edit(button, creating),
            Panel::Tools => self.tools(button),
            Panel::Code => self.enter(button),
            Panel::Reset => {
                self.panel = Panel::Look;
                if button == GameButton::A {
                    *self = Self::default();
                    return Edit::Reset;
                }
            }
        }
        Edit::Preview
    }

    fn edit(&mut self, button: GameButton, creating: bool) -> Edit {
        let offset = usize::from(creating);
        let count = offset + ORDER.len();
        match button {
            GameButton::Up => self.row = (self.row + count - 1) % count,
            GameButton::Down => self.row = (self.row + 1) % count,
            GameButton::Left | GameButton::Right => {
                let delta = if button == GameButton::Left { -1 } else { 1 };
                if self.row < offset {
                    return Edit::ChangeBase(isize::from(delta));
                }
                self.previous = Some(self.appearance);
                self.appearance.cycle(ORDER[self.row - offset], delta);
            }
            GameButton::Start => {
                self.panel = Panel::Tools;
                self.tool = 0;
            }
            GameButton::Select => self.shuffle(),
            GameButton::A => return Edit::Apply,
            GameButton::B if creating => self.panel = Panel::Reset,
            GameButton::B => return Edit::Cancel,
        }
        Edit::Preview
    }

    pub(super) fn dressed(&self) -> PlayerAppearance {
        let mut result = self.appearance;
        for (field, value) in [3, 4, 5, 12, 13, 14, 15, 16, 17]
            .into_iter()
            .zip(SETS[self.outfit].1)
        {
            result.cycle(field, value - result.value(field) as i8);
        }
        result
    }

    pub(super) fn preview(&self) -> PlayerAppearance {
        match (self.panel, self.tool) {
            (Panel::Tools, OUTFIT) => self.dressed(),
            (Panel::Tools, LOOK) => PlayerAppearance::preset(self.preset),
            _ => self.appearance,
        }
    }

    pub(super) fn tool_value(&self, row: usize) -> Option<&'static str> {
        match row {
            OUTFIT => Some(SETS[self.outfit].0),
            LOOK => Some(PlayerAppearance::PRESETS[self.preset]),
            _ => None,
        }
    }

    fn replace(&mut self, next: PlayerAppearance) {
        if self.appearance != next {
            self.previous = Some(self.appearance);
            self.appearance = next;
        }
    }

    fn tools(&mut self, button: GameButton) {
        match button {
            GameButton::Up => self.tool = (self.tool + TOOLS.len() - 1) % TOOLS.len(),
            GameButton::Down => self.tool = (self.tool + 1) % TOOLS.len(),
            GameButton::B | GameButton::Start => self.panel = Panel::Look,
            GameButton::Left | GameButton::Right => {
                let (index, count) = match self.tool {
                    OUTFIT => (&mut self.outfit, SETS.len()),
                    LOOK => (&mut self.preset, PlayerAppearance::PRESETS.len()),
                    _ => return,
                };
                let delta = if button == GameButton::Right {
                    1
                } else {
                    count - 1
                };
                *index = (*index + delta) % count;
            }
            GameButton::A => {
                let preview = self.preview();
                self.panel = Panel::Look;
                match self.tool {
                    0 => {
                        self.panel = Panel::Code;
                        self.length = 0;
                        self.cursor = 0;
                    }
                    OUTFIT | LOOK => self.replace(preview),
                    2 => self.shuffle(),
                    3 => {
                        if let Some(previous) = self.previous {
                            self.replace(previous)
                        }
                    }
                    4 => self.replace(self.original),
                    _ => (),
                }
            }
            _ => (),
        }
    }

    fn enter(&mut self, button: GameButton) {
        match button {
            GameButton::Up => self.cursor = (self.cursor + 24) % 32,
            GameButton::Down => self.cursor = (self.cursor + 8) % 32,
            GameButton::Left => self.cursor = (self.cursor & 24) + (self.cursor + 7) % 8,
            GameButton::Right => self.cursor = (self.cursor & 24) + (self.cursor + 1) % 8,
            GameButton::B if self.length > 0 => self.length -= 1,
            GameButton::B | GameButton::Select | GameButton::Start => self.panel = Panel::Tools,
            GameButton::A if self.length < self.typed.len() => {
                self.typed[self.length] = code::SYMBOLS[self.cursor];
                self.length += 1;
                if self.length == self.typed.len()
                    && let Some(next) =
                        code::decode(std::str::from_utf8(&self.typed).unwrap_or_default())
                {
                    self.replace(next);
                    self.panel = Panel::Look;
                }
            }
            _ => (),
        }
    }

    pub(super) fn display_code(&self) -> String {
        let mut code = if self.panel == Panel::Code {
            let mut s = String::from_utf8_lossy(&self.typed[..self.length]).into_owned();
            s.push_str(&"------------"[self.length..]);
            s
        } else {
            code::encode(self.preview())
        };
        code.insert(8, ' ');
        code.insert(4, ' ');
        code
    }

    pub(super) fn shuffle(&mut self) {
        let mut seed = 17_u32;
        let mut next = self.appearance;
        for i in 0..PlayerAppearance::LABELS.len() {
            seed = seed.wrapping_mul(31).wrapping_add(u32::from(next.value(i)));
        }
        for (i, choices) in PlayerAppearance::CHOICES.iter().enumerate() {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            next.cycle(i, (seed as usize % choices.len()) as i8);
        }
        self.replace(next);
    }

    pub(super) fn page(&self, base: Option<&str>) -> (usize, std::ops::Range<usize>) {
        let first = usize::from(base.is_some());
        let stops = [0, first + 4, first + 9, first + 15, first + 18];
        let page = stops[1..]
            .iter()
            .take_while(|&&end| end <= self.row)
            .count()
            .min(3);
        (page, stops[page]..stops[page + 1])
    }

    pub(super) fn field(&self, row: usize) -> usize {
        ORDER[row]
    }

    pub(super) fn title(base: Option<&str>) -> &'static str {
        if base.is_some() {
            "1/2 YOUR LOOK"
        } else {
            "EDIT PLAYER"
        }
    }

    pub(super) fn fields(self, base: Option<&str>) -> impl Iterator<Item = (&'static str, &str)> {
        base.map(|label| ("BASE", label)).into_iter().chain(
            ORDER
                .into_iter()
                .map(move |i| (PlayerAppearance::LABELS[i], self.appearance.choice(i))),
        )
    }

    pub(in crate::bevy_shell) fn lines(self, base: Option<&str>) -> Vec<String> {
        let mut lines = Vec::new();
        match self.panel {
            Panel::Reset => {
                lines.push("Reset your look? All edits will be lost.".into());
                lines.push("A reset   B keep look".into());
            }
            Panel::Look => {
                let (section, range) = self.page(base);
                lines.push(format!(
                    "{}   {} {}/4",
                    Self::title(base),
                    SECTIONS[section],
                    section + 1
                ));
                for (i, (name, value)) in self
                    .fields(base)
                    .enumerate()
                    .skip(range.start)
                    .take(range.len())
                {
                    let cursor = if i == self.row { ">" } else { " " };
                    lines.push(format!("{cursor} {name}  {value}"));
                }
                lines.push("Up/Down row   Left/Right change".into());
                let actions = if base.is_some() {
                    "A name   B reset"
                } else {
                    "A apply   B cancel"
                };
                lines.push(format!("{actions}   Select mix   Start tools"));
            }
            Panel::Tools => {
                lines.push(format!("DESIGN CODE  {}", self.display_code()));
                for (i, label) in TOOLS.iter().enumerate() {
                    let cursor = if i == self.tool { ">" } else { " " };
                    let extra = self
                        .tool_value(i)
                        .map(|name| format!(" < {name} >"))
                        .unwrap_or_default();
                    lines.push(format!("{cursor} {label}{extra}"));
                }
                if self.tool == LOOK {
                    lines.push("Left/Right preview   A use look   B cancel".into());
                } else {
                    lines.push("A choose   B back".into());
                }
            }
            Panel::Code => {
                lines.push(format!("ENTER CODE   {}", self.display_code()));
                for row in 0..4 {
                    let mut text = String::new();
                    for i in row * 8..row * 8 + 8 {
                        text.push(if i == self.cursor { '>' } else { ' ' });
                        text.push(char::from(code::SYMBOLS[i]));
                    }
                    lines.push(text);
                }
                if self.length == 12 {
                    lines.push("INVALID CODE".into())
                }
                lines.push("A type   B erase   Start back".into());
            }
        }
        lines
    }
}
