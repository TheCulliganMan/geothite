use anyhow::Result;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::{Region, Sky};

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::{Action, BevyRuntimeShell, Destination, Page, Visit, cycle, scenery};

const STOPS: [Destination; 9] = [
    Destination::Camp,
    Destination::Partners,
    Destination::Angling,
    Destination::Camera,
    Destination::Cabin,
    Destination::Nursery,
    Destination::City,
    Destination::Frontier,
    Destination::Forecast,
];
const HINTS: [&str; 9] = [
    "COOK AND PLAY BY THE LAKE",
    "GET TO KNOW YOUR TEAM",
    "CAST A LINE OR ENTER CUP",
    "FIND A POSE AND SHOOT",
    "FURNISH A LAKESIDE HOME",
    "EGGS AND FAMILY TREES",
    "LOCAL HOURS AND FESTIVALS",
    "SIX CHAMPION CHALLENGES",
    "SEASONS ACROSS MINNESOTA",
];

pub(super) fn input(chosen: &mut Destination, button: GameButton) -> Action {
    use GameButton::*;
    let n = STOPS.iter().position(|s| s == chosen).unwrap_or(0);
    let i = match button {
        A => return Action::Go(*chosen),
        B | Start => return Action::Back,
        Select => return Action::Go(Destination::Forecast),
        Up => (n + 6) % 9,
        Down => (n + 3) % 9,
        Left => cycle(n, 9, true),
        Right => cycle(n, 9, false),
    };
    *chosen = STOPS[i];
    Action::Stay
}

pub(super) fn draw(c: &mut Canvas, chosen: Destination, v: &Visit) {
    scenery::shore(c, v.sky, v.time());
    c.header("OUTINGS", v.sky.region.name());
    for (i, kind) in STOPS.iter().copied().enumerate() {
        let active = kind == chosen;
        let x = 28 + 52 * (i as i32 % 3);
        let y = 31 + 31 * (i as i32 / 3);
        c.frame(
            x - 25,
            y - 12,
            50,
            30,
            if active { GOLD } else { SEA },
            if active { NAVY } else { NIGHT },
        );
        if active {
            c.rect(x - 21, y + 15, 42, 2, GOLD);
            c.star(x - 18, y - 5, 1, WHITE);
        }
        let y = y - if active { wave(v.time(), 24, 2) } else { 0 };
        match kind {
            Destination::Camp => {
                for j in 0..13 {
                    c.rect(
                        x - j,
                        y - 9 + j,
                        j * 2 + 1,
                        1,
                        if j < 3 { RED } else { GOLD },
                    );
                    c.rect(x - j / 2, y - 7 + j, j + 1, 1, NIGHT);
                }
                c.line(x - 8, y + 3, x, y - 8, PAPER);
                c.rect(x + 6, y - 10, 1, 7, PAPER);
                c.rect(x + 7, y - 10, 6, 3, RED);
            }
            Destination::Partners => {
                for a in [-4, 4] {
                    c.oval(x + a, y - 5, 5, 4, RED);
                }
                for j in 0..9 {
                    c.rect(x - 8 + j, y - 4 + j, 17 - 2 * j, 1, RED);
                }
                c.rect(x - 6, y - 7, 3, 2, PAPER);
                c.star(x + 10, y, 2, GOLD);
            }
            Destination::Angling => {
                c.line(x - 11, y + 3, x - 4, y - 8, PAPER);
                c.line(x - 4, y - 8, x + 6, y - 7, GOLD);
                c.line(x + 6, y - 7, x + 6, y + 1, SKY);
                c.oval(x + 6, y + 1, 3, 3, RED);
                c.rect(x + 3, y + 1, 7, 2, PAPER);
                c.rect(x - 4, y + 4, 17, 1, MINT);
            }
            Destination::Camera => {
                c.frame(x - 11, y - 6, 22, 12, MINT, SEA);
                c.rect(x - 5, y - 9, 9, 3, SKY);
                c.oval(x, y, 5, 5, PAPER);
                c.oval(x, y, 4, 4, NIGHT);
                c.oval(x - 1, y - 1, 2, 2, SKY);
                c.rect(x + 6, y - 4, 3, 2, GOLD);
            }
            Destination::Cabin => {
                c.rect(x - 8, y - 3, 16, 9, [177, 87, 54]);
                c.rect(x + 5, y - 9, 3, 6, RED);
                for j in 0..7 {
                    c.rect(x - 2 * j, y - 9 + j, 4 * j + 1, 1, RED);
                }
                c.rect(x - 5, y - 1, 4, 7, NIGHT);
                c.rect(x + 2, y - 1, 4, 4, GOLD);
            }
            Destination::Nursery => {
                c.oval(x, y - 2, 6, 7, PAPER);
                c.oval(x - 2, y, 2, 2, MINT);
                c.oval(x + 2, y - 5, 2, 2, SEA);
                for j in -2..=2 {
                    c.rect(
                        x - 9 + j,
                        y + 3 + j,
                        17,
                        1,
                        if j % 2 == 0 { GOLD } else { [187, 93, 60] },
                    );
                }
            }
            Destination::City => {
                for (dx, h) in [(-10, 9), (-3, 15), (4, 12)] {
                    c.rect(x + dx, y + 5 - h, 6, h, SEA);
                    for j in 0..h / 4 {
                        c.rect(x + dx + 1, y + 7 - h + j * 4, 3, 2, GOLD);
                    }
                }
                c.rect(x - 1, y - 11, 2, 2, RED);
            }
            Destination::Frontier => {
                c.oval(x - 5, y - 5, 5, 4, GOLD);
                c.oval(x + 5, y - 5, 5, 4, GOLD);
                for dx in [-5, 5] {
                    c.oval(x + dx, y - 5, 4, 3, NAVY);
                }
                c.oval(x, y - 5, 6, 6, GOLD);
                c.rect(x - 1, y, 3, 4, GOLD);
                c.rect(x - 6, y + 4, 13, 2, RED);
                c.star(x, y - 5, 3, PAPER);
            }
            Destination::Forecast => {
                c.star(x - 3, y - 3, 8, RED);
                c.oval(x - 3, y - 3, 5, 5, GOLD);
                c.oval(x + 4, y + 1, 7, 3, PAPER);
                c.oval(x + 7, y - 2, 4, 4, PAPER);
            }
        }
        c.middle(
            x,
            41 + 31 * (i as i32 / 3) - 3,
            kind.name(),
            if active { GOLD } else { PAPER },
        );
    }
    c.rect(0, 112, 160, 18, NAVY);
    let i = STOPS.iter().position(|s| *s == chosen).unwrap_or(0);
    c.center(117, HINTS[i], MINT);
    c.footer("MOVE     A OPEN    B BACK");
}

#[derive(Default)]
pub(super) struct Forecast {
    region: Option<usize>,
}

const PLACES: [&str; 8] = [
    "MnWinona",
    "MnMankato",
    "MnMinneapolis",
    "MnBrainerd",
    "MnBemidji",
    "MnDuluth",
    "MnHibbing",
    "MnBoundary",
];

impl Page for Forecast {
    fn input(
        &mut self,
        _shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        let i = self.region.unwrap_or(v.sky.region as usize);
        match b {
            B | Start => return Ok(Action::Back),
            A | Select => self.region = None,
            _ => self.region = Some(cycle(i, 8, matches!(b, Left | Up))),
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let i = self.region.unwrap_or(v.sky.region as usize);
        let sky = Sky::at(&state.time, PLACES[i]);
        scenery::shore(c, sky, v.time());
        scenery::air(c, sky, v.time());
        c.header("FORECAST", sky.season_name());
        c.frame(4, 71, 152, 57, SKY, NIGHT);
        let types = sky.active_types();
        c.center(77, &format!("{} + {} UP", types[0], types[1]), SKY);
        c.center(89, &format!("< {} >", sky.region.name()), PAPER);
        c.center(
            101,
            &format!("{:02}H  {}", sky.hour, sky.weather.name()),
            GOLD,
        );
        let hint = if sky.frozen() {
            "ICE FISHING"
        } else if sky.region == Region::Superior {
            "OPEN SHORE"
        } else if sky.weather.wet() {
            "RAIN ON THE WATER"
        } else if sky.night() {
            "NIGHT PHOTOS"
        } else {
            "DAYLIGHT PHOTOS"
        };
        c.center(114, hint, MINT);
        c.footer("L/R REGION  A HERE  B OUT");
    }
}
