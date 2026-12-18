//! The meter, focus prompts and shutter use the same exposure.
use crystal_core::input::GameButton;
use crystal_core::northstar::{self, Photo};
use crystal_core::state::GameState;

use super::super::Visit;
use super::super::camp;
use super::super::canvas::{self, Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY, WHITE};
use super::album;
use crate::bevy_shell::visible_pokemon_is_shiny;

const PERIOD: i32 = 300;
const SPARK: i32 = 54;
const POSE_STEP: i32 = 50;

#[derive(Default)]
pub(super) struct Finder {
    zoom: i32,
    x: i32,
    y: i32,
    visitor: bool,
    pose: Option<u8>,
    manual_time: i32,
}

impl Finder {
    pub(super) fn new(state: &GameState, v: &mut Visit) -> Self {
        if camp::member(state, v.partner).is_none() {
            camp::select_partner(state, v, false);
        }
        Self {
            zoom: 3,
            visitor: camp::member(state, v.partner).is_none() && v.visitor.is_some(),
            ..Self::default()
        }
    }

    pub(super) fn adjust(&mut self, state: &GameState, v: &mut Visit, button: GameButton) {
        use GameButton::*;
        match button {
            Left | Right => {
                let back = button == Left;
                if self.visitor {
                    v.partner = if back { 0 } else { 5 };
                    camp::select_partner(state, v, back);
                    self.visitor = camp::member(state, v.partner).is_none();
                } else {
                    let old = v.partner;
                    camp::select_partner(state, v, back);
                    let wrapped = if back {
                        v.partner >= old
                    } else {
                        v.partner <= old
                    };
                    self.visitor = v.visitor.is_some() && wrapped;
                }
                self.pose = None;
            }
            Up => self.zoom = self.zoom % 5 + 1,
            Down => {
                self.pose = match self.pose {
                    None => Some(0),
                    Some(3) => None,
                    Some(pose) => Some(pose + 1),
                };
                // A text turn or reduced-motion frame never needs a timer.
                // Stepping by less than the spark window cannot skip it.
                self.manual_time = (self.manual_time + POSE_STEP) % PERIOD;
            }
            _ => {}
        }
    }

    pub(super) fn pan(&mut self, button: GameButton) {
        use GameButton::*;
        match button {
            Left => self.x = (self.x - 5).max(-50),
            Right => self.x = (self.x + 5).min(50),
            Up => self.y = (self.y - 5).max(-35),
            Down => self.y = (self.y + 5).min(35),
            A => {
                self.x = 0;
                self.y = 0;
            }
            _ => {}
        }
    }

    pub(super) fn exposure(&self, state: &GameState, v: &Visit) -> Option<Exposure> {
        let (species, name, shiny) = if self.visitor {
            let species = v.visitor.as_deref()?;
            (species, species, false)
        } else {
            let mon = camp::member(state, v.partner)?;
            (
                mon.species.id.as_str(),
                mon.nickname.as_str(),
                visible_pokemon_is_shiny(mon),
            )
        };
        let sky = v.sky;
        let seed = species
            .bytes()
            .fold(0, |a, i| (a + 13 * i32::from(i)) % PERIOD);
        let manual = v.reduced || v.text;
        let t = if manual { 0 } else { v.time() };
        let elapsed = if manual {
            self.manual_time
        } else {
            (v.clock % PERIOD as u32) as i32
        };
        let phase = (elapsed + seed) % PERIOD;
        let golden = phase < SPARK;
        let moving = self.pose.is_none() && !manual;
        let drift = if moving {
            canvas::wave(t + seed, 80, 32) - 16
        } else {
            0
        };
        let lift = if golden && !manual {
            canvas::wave(t, 14, 6)
        } else {
            0
        };
        let dx = self.x + drift;
        let dy = self.y - lift;
        let x = 80 + dx;
        let y = 71 + dy;
        let half = self.zoom * 8;
        let inside = x - half > 1 && x + half < 159 && y - half > 1 && y + half < 143;
        let distance = dx.abs() + dy.abs();
        let facing = self.pose.unwrap_or(if golden {
            0
        } else if (t + seed) % 160 < 80 {
            3
        } else {
            2
        });
        let stars = 1
            + u8::from(inside)
            + u8::from(distance <= 18)
            + u8::from(self.zoom >= 3 && inside && distance < 10)
            + u8::from(golden);
        let cue = if !inside {
            "CROPPED!"
        } else if distance >= 10 {
            if moving && self.x == 0 && self.y == 0 {
                "HOLD A POSE"
            } else if dx.abs() >= dy.abs() {
                if dx < 0 { "MOVE RIGHT" } else { "MOVE LEFT" }
            } else if dy < 0 {
                "MOVE DOWN"
            } else {
                "MOVE UP"
            }
        } else if self.zoom < 3 {
            "ZOOM TO 3X"
        } else if golden {
            "GOLD SPARK!"
        } else {
            "WAIT FOR GOLD"
        };
        let photo = Photo {
            species: species.to_owned(),
            name: name.to_owned(),
            shiny,
            visitor: self.visitor,
            landscape: sky.region as u8,
            weather: sky.weather as u8,
            season: sky.season as u8,
            hour: sky.hour,
            depth: sky.depth,
            moment: t as u16,
            pose: facing + 4 * u8::from(golden),
            left: (x - half) as i16,
            top: (y - half) as i16,
            scale: self.zoom as u8,
            stars,
            step: if moving { ((t / 10) % 4) as u8 } else { 0 },
            day: northstar::day(&state.time),
            place: v.map.clone(),
        };
        Some(Exposure {
            photo,
            phase,
            cue,
            inside,
            dx,
            dy,
        })
    }
}

pub(super) struct Exposure {
    pub(super) photo: Photo,
    phase: i32,
    cue: &'static str,
    inside: bool,
    dx: i32,
    dy: i32,
}

impl Exposure {
    pub(super) fn draw(&self, c: &mut Canvas, v: &Visit, pan: bool) {
        let p = &self.photo;
        album::print(c, p, v);
        let golden = self.phase < SPARK;
        let ink = if golden {
            GOLD
        } else if self.inside {
            WHITE
        } else {
            RED
        };
        let radius = i32::from(p.scale) * 8 + 3;
        for x in [-1, 1] {
            for y in [-1, 1] {
                let a = 80 + radius * x;
                let b = 71 + radius * y;
                c.rect(a.min(a - 7 * x) - 1, b - 1, 10, 3, NIGHT);
                c.rect(a - 1, b.min(b - 7 * y) - 1, 3, 10, NIGHT);
                c.line(a, b, a - 7 * x, b, ink);
                c.line(a, b, a, b - 7 * y, ink);
            }
        }
        let name = p.name.chars().take(12).collect::<String>();
        c.header(&name, &format!("{}X  {}", p.scale, album::rating(p)));
        c.rect(0, 14, 160, 11, NAVY);
        let controls = if pan {
            "D PAD PAN    SELECT JOBS"
        } else if p.visitor {
            "L/R WILD UP ZOOM DOWN POSE"
        } else {
            "L/R TEAM UP ZOOM DOWN POSE"
        };
        c.center(16, controls, MINT);
        c.rect(0, 115, 160, 15, NAVY);
        let (elapsed, total, color) = if golden {
            (SPARK - self.phase, SPARK, GOLD)
        } else {
            (self.phase - SPARK, PERIOD - SPARK, SKY)
        };
        c.rect(0, 115, 160 * elapsed / total, 2, color);
        c.text(4, 120, if pan { "A RESET" } else { "START PAN" }, PAPER);
        let cue = if pan {
            format!("X {}  Y {}", self.dx, self.dy)
        } else if (v.text || v.reduced) && p.stars == 4 && !golden {
            let steps = (PERIOD - self.phase + POSE_STEP - 1) / POSE_STEP;
            format!("DOWN ×{steps} GOLD")
        } else {
            self.cue.to_owned()
        };
        c.text(156 - 6 * cue.chars().count() as i32, 120, &cue, color);
        if c.0.pixels.is_empty() && golden && (pan || p.stars < 5) {
            c.0.labels.push("GOLD SPARK!".into());
        }
        if pan {
            c.footer("B KEEP PAN   START BACK");
        } else {
            c.footer("A SNAP  SEL ALBUM  B OUT");
        }
    }
}
