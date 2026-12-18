//! A read-only 24-hour forecast. Comparing regions and sampling ahead use
//! the same weather fronts, seasons and regional lags as the field.
use anyhow::Result;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::{Region, Sky, Weather};
use crystal_core::systems::time::TimeState;

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, scenery};

const HOURS: [u8; 9] = [0, 3, 6, 9, 12, 15, 18, 21, 24];

#[derive(Default)]
pub(super) struct Forecast {
    region: Option<Region>,
    step: usize,
    overview: bool,
}

impl Forecast {
    pub(super) fn later() -> Self {
        Self {
            step: 2,
            ..Self::default()
        }
    }

    fn comparison(&self, c: &mut Canvas, time: &TimeState, region: Region) {
        let ahead = HOURS[self.step];
        c.header("MINNESOTA", &when(time, ahead));
        for (i, place) in Region::ALL.into_iter().enumerate() {
            let y = 16 + i as i32 * 13;
            let sky = Sky::hours_ahead(time, place, ahead);
            let on = place == region;
            if on {
                c.frame(2, y - 1, 156, 12, GOLD, GOLD);
            } else if i % 2 == 0 {
                c.rect(3, y, 154, 10, NAVY);
            }
            c.text(6, y + 1, place.name(), if on { NIGHT } else { PAPER });
            c.text(87, y + 1, sky.weather.name(), if on { NIGHT } else { SKY });
            if sky.frozen() {
                c.text(137, y + 1, "ICE", if on { NAVY } else { MINT });
            }
            if on && c.0.pixels.is_empty() {
                c.0.labels.push(format!("SELECTED {}", place.name()));
            }
        }
        c.center(121, "U/D REGION   L/R TIME", MINT);
        c.footer("A DETAILS  B BACK");
    }
}

fn when(time: &TimeState, hours: u8) -> String {
    let hour = time.registers.hours + hours;
    let day = if hours == 0 {
        "NOW"
    } else if hour >= 24 {
        "TOMORROW"
    } else {
        "TODAY"
    };
    format!("{day} {:02}:{:02}", hour % 24, time.registers.minutes)
}

fn activity(sky: Sky) -> &'static str {
    if sky.region == Region::Superior && sky.night() {
        "HARBOR LIGHT PHOTOS"
    } else if sky.weather == Weather::Aurora {
        "NORTHERN LIGHTS"
    } else if sky.weather.wet() || sky.weather.snowing() {
        "STORM CHASER PHOTOS"
    } else if sky.frozen() {
        "ICE FISHING INLAND"
    } else if sky.night() {
        "NIGHT PHOTOS"
    } else if matches!(sky.hour, 5..=7 | 17..=19) {
        "GOLDEN HOUR PHOTOS"
    } else {
        "OPEN WATER"
    }
}

impl Page for Forecast {
    fn animated(&self, visit: &Visit) -> bool {
        !self.overview && !visit.reduced
    }

    fn input(
        &mut self,
        _shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        match button {
            A | B if self.overview => self.overview = false,
            B | Start => return Ok(Action::Back),
            Select => self.overview = !self.overview,
            A => *self = Self::default(),
            _ => {
                let vertical = matches!(button, Up | Down);
                let back = matches!(button, Left | Up);
                if vertical == self.overview {
                    let i = self.region.unwrap_or(v.sky.region) as usize;
                    self.region = Some(Region::ALL[cycle(i, Region::ALL.len(), back)]);
                } else {
                    self.step = cycle(self.step, HOURS.len(), back);
                }
            }
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let time = &shell.shell.session().state().time;
        let region = self.region.unwrap_or(v.sky.region);
        if self.overview {
            self.comparison(c, time, region);
            return;
        }
        let ahead = HOURS[self.step];
        let sky = Sky::hours_ahead(time, region, ahead);
        scenery::shore(c, sky, v.time());
        scenery::air(c, sky, v.time());
        c.header("FORECAST", &when(time, ahead));
        c.frame(3, 17, 90, 14, SEA, NIGHT);
        c.middle(48, 21, region.name(), PAPER);
        c.frame(106, 17, 51, 14, SEA, NIGHT);
        c.middle(132, 21, sky.season_name(), MINT);
        c.rect(0, 66, 160, 64, NIGHT);
        c.center(70, &format!("{}  +{}H", sky.weather.name(), ahead), GOLD);
        let [a, b] = sky.active_types();
        c.center(81, &format!("{a} + {b} UP"), SKY);
        c.center(92, activity(sky), MINT);
        // Show three adjacent readings, keeping the selection visible at both ends.
        let first = self.step.saturating_sub(1).min(HOURS.len() - 3);
        for j in 0..3 {
            let i = first + j;
            let reading = Sky::hours_ahead(time, region, HOURS[i]);
            let x = 28 + j as i32 * 52;
            let on = i == self.step;
            c.frame(x - 25, 103, 50, 25, if on { GOLD } else { SEA }, NAVY);
            c.middle(
                x,
                107,
                &format!("{:02}H", reading.hour),
                if on { GOLD } else { SKY },
            );
            c.middle(x, 117, reading.weather.name(), PAPER);
        }
        c.footer("L/R MAP U/D TIME SEL ALL");
        if c.0.pixels.is_empty() {
            c.0.labels.push("A HERE NOW  B BACK".into());
        }
    }
}
