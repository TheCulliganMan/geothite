//! Handheld viewfinder, contact prints and assignments. A negative stores
//! the exposure itself. Reopening an album cannot reroll a rare pose.
use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Region;
use crystal_core::northstar::{Photo, day};
use crystal_core::state::GameState;

use super::super::visible_pokemon_is_shiny;
use super::camp::{member, select_partner};
use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY, WHITE, wave};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, notice, scenery};

const CAPACITY: usize = 36;
const JOBS: [(&str, &str); 8] = [
    ("FIRST PRINT", "EARN THREE STARS"),
    ("HOLD THAT POSE", "CATCH THE GOLD SPARK"),
    ("LOCAL VISITOR", "WILD GUEST AT 3 STARS"),
    ("HARBOR LIGHT", "SUPERIOR AFTER DARK"),
    ("POSTCARD", "FRAME A FIVE STAR SHOT"),
    ("STORM CHASER", "RAIN OR SNOW  4 STARS"),
    ("ROAD TRIP", "KEEP 4 REGIONS ON FILE"),
    ("FIELD GUIDE", "KEEP 8 SPECIES ON FILE"),
];

enum View {
    Finder,
    Pan,
    Print(Photo),
    Album(usize),
    Full(usize),
    Delete(usize),
    Jobs,
}

pub(super) struct Camera {
    view: View,
    zoom: i32,
    x: i32,
    y: i32,
    visitor: bool,
    facing: u8,
    posing: bool,
}

impl Camera {
    pub(super) fn new(shell: &BevyRuntimeShell, v: &mut Visit) -> Self {
        for p in &shell.shell.session().state().northstar.photos {
            v.art.load(&shell.asset_root, &p.species, p.shiny);
        }
        Self {
            view: View::Finder,
            zoom: 3,
            x: 0,
            y: 0,
            visitor: false,
            facing: 0,
            posing: false,
        }
    }

    fn negative(&self, state: &GameState, v: &Visit) -> Option<Photo> {
        let (species, name, shiny, visitor) = if self.visitor {
            let species = v.visitor.clone()?;
            (species.clone(), species, false, true)
        } else {
            let mon = member(state, v.partner)?;
            (
                mon.species.id.clone(),
                mon.nickname.clone(),
                visible_pokemon_is_shiny(mon),
                false,
            )
        };
        let sky = v.sky;
        let seed = species
            .bytes()
            .fold(0, |a, i| (a + 13 * i32::from(i)) % 300);
        let t = v.time();
        let cycle = if v.reduced || v.text {
            (v.clock % 65000) as i32
        } else {
            t
        };
        let golden = (cycle + seed) % 300 < 54;
        let phase = if self.posing || v.reduced {
            0
        } else {
            wave(t + seed, 80, 32) - 16
        };
        let x = 80 + self.x + phase;
        let y = 71
            + self.y
            + if golden && !v.reduced {
                -wave(t, 14, 6)
            } else {
                0
            };
        let half = self.zoom * 8;
        let inside = x - half > 1 && x + half < 159 && y - half > 1 && y + half < 143;
        let distance = (x - 80).abs() + (y - 71).abs();
        let facing = if self.posing {
            self.facing
        } else if golden {
            0
        } else if (t + seed) % 160 < 80 {
            3
        } else {
            2
        };
        let quality = 1
            + u8::from(inside)
            + u8::from(distance <= 18)
            + u8::from(self.zoom >= 3 && inside && distance < 10)
            + u8::from(golden);
        Some(Photo {
            species,
            name,
            shiny,
            visitor,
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
            stars: quality,
            step: if self.posing { 0 } else { ((t / 10) % 4) as u8 },
            day: day(&state.time),
            place: v.map.clone(),
        })
    }

    fn print(c: &mut Canvas, p: &Photo, v: &Visit) {
        let sky = scenery::from_photo(p);
        let t = i32::from(p.moment);
        scenery::shore(c, sky, t);
        let scale = i32::from(p.scale);
        let x = i32::from(p.left) + 8 * scale;
        let y = i32::from(p.top) + 16 * scale;
        c.oval(x, y - 1, scale * 6, scale, NIGHT);
        if p.pose % 4 == 0
            && scale >= 3
            && let Some(frame) = v.art.portrait(&p.species, p.shiny, i32::from(p.step))
        {
            c.portrait(frame, x, y, scale * 16);
        } else {
            c.walker(
                v.art.get(&p.species, p.shiny),
                x,
                y,
                scale,
                p.pose % 4,
                i32::from(p.step),
            );
        }
        if p.pose >= 4 {
            c.star(x - 6 * scale, y - 13 * scale, 4, GOLD);
            c.star(x + 7 * scale, y - 6 * scale, 2, WHITE);
            c.star(x - 5 * scale, y - 14 * scale, 1, WHITE);
        }
        scenery::air(c, sky, t);
    }

    fn save(&mut self, state: &mut GameState) -> Action {
        let book = &mut state.northstar;
        if book.photos.len() >= CAPACITY {
            return notice("ROLL FULL", "B THEN SELECT FOR ALBUM");
        }
        let View::Print(p) = std::mem::replace(&mut self.view, View::Finder) else {
            return Action::Stay;
        };
        let sky = scenery::from_photo(&p);
        let subject_count = book
            .photos
            .iter()
            .map(|s| s.species.as_str())
            .chain([p.species.as_str()])
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let regions = book
            .photos
            .iter()
            .chain([&p])
            .fold(0u16, |mask, s| mask | 1 << s.landscape);
        let earned = [
            p.stars >= 3,
            p.pose >= 4,
            p.visitor && p.stars >= 3,
            sky.region == Region::Superior && sky.night(),
            p.stars == 5,
            (sky.weather.wet() || sky.weather.snowing()) && p.stars >= 4,
            regions.count_ones() >= 4,
            subject_count >= 8,
        ];
        book.photos.push(p);
        self.view = View::Album(book.photos.len() - 1);
        let mut new = 0;
        for (i, done) in earned.into_iter().enumerate() {
            if done && book.challenges & (1 << i) == 0 {
                book.challenges |= 1 << i;
                new += 1;
            }
        }
        if new > 0 {
            let paid = (new * 500).min(999999u32.saturating_sub(state.money));
            state.money += paid;
            return notice(
                format!("{new} NEW PHOTO AWARDS"),
                format!("PRINT SAVED   +¥{paid}"),
            );
        }
        Action::Cue("SFX_ITEM")
    }

    fn subject(&mut self, state: &GameState, v: &mut Visit, back: bool) {
        let old = v.partner;
        if self.visitor {
            v.partner = if back { 0 } else { 5 };
            select_partner(state, v, back);
            self.visitor = false;
        } else {
            select_partner(state, v, back);
            self.visitor =
                v.visitor.is_some() && ((back && v.partner >= old) || (!back && v.partner <= old));
        }
        self.posing = false;
    }

    fn finder_input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Action {
        use GameButton::*;
        let state = shell.shell.session().state();
        if (v.text || v.reduced) && b != A {
            v.clock = v.clock.wrapping_add(17);
        }
        match b {
            B => return Action::Back,
            A => {
                let Some(p) = self.negative(state, v) else {
                    return notice("NO SUBJECT", "PICK A PARTNER");
                };
                if v.art.get(&p.species, p.shiny).is_none() {
                    return notice("NO PORTRAIT", "PICK ANOTHER PARTNER");
                }
                self.view = View::Print(p);
                return Action::Cue("SFX_POKEBALLS_PLACED_ON_TABLE");
            }
            Start => self.view = View::Pan,
            Select => self.view = View::Album(state.northstar.photos.len().saturating_sub(1)),
            Left | Right => self.subject(state, v, b == Left),
            Up => self.zoom = self.zoom % 5 + 1,
            Down => {
                if !self.posing {
                    self.posing = true;
                    self.facing = 0;
                } else if self.facing < 3 {
                    self.facing += 1;
                } else {
                    self.posing = false;
                }
            }
        }
        Action::Stay
    }

    fn viewfinder(&self, c: &mut Canvas, p: &Photo, v: &Visit) {
        Self::print(c, p, v);
        let col = if p.pose >= 4 { GOLD } else { WHITE };
        for x in [-1, 1] {
            for y in [-1, 1] {
                let a = 80 + 38 * x;
                let b = 71 + 38 * y;
                c.line(a, b, a - 10 * x, b, col);
                c.line(a, b, a, b - 10 * y, col);
            }
        }
        c.header(
            &p.name.chars().take(12).collect::<String>(),
            &format!("{}X  {} STAR", p.scale, p.stars),
        );
        c.rect(0, 14, 160, 12, NAVY);
        if matches!(self.view, View::Pan) {
            c.center(16, "D PAD PAN   SELECT JOBS", MINT);
            c.footer("A RESET   B KEEP PAN");
            return;
        }
        c.center(
            16,
            if p.visitor {
                "WILD GUEST   START PAN"
            } else {
                "L/R TEAM   START PAN"
            },
            MINT,
        );
        c.rect(0, 116, 160, 14, NAVY);
        c.center(119, "UP ZOOM   DOWN POSE", PAPER);
        c.footer("A SNAP  SEL ALBUM  B OUT");
    }
}

impl Page for Camera {
    fn music(&self) -> Option<&'static games::Game> {
        matches!(self.view, View::Finder | View::Pan | View::Print(_))
            .then_some(&games::VIEWFINDER)
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        if matches!(self.view, View::Finder) {
            return Ok(self.finder_input(shell, v, b));
        }
        let state = shell.shell.session_mut().state_mut();
        let n = state.northstar.photos.len();
        match self.view {
            View::Finder => {}
            View::Pan => match b {
                B | Start => self.view = View::Finder,
                A => {
                    self.x = 0;
                    self.y = 0;
                    self.view = View::Finder;
                }
                _ => match b {
                    Left => self.x = (self.x - 5).max(-50),
                    Right => self.x = (self.x + 5).min(50),
                    Up => self.y = (self.y - 5).max(-35),
                    Down => self.y = (self.y + 5).min(35),
                    Select => self.view = View::Jobs,
                    _ => {}
                },
            },
            View::Jobs => match b {
                Select => self.view = View::Album(n.saturating_sub(1)),
                _ => self.view = View::Finder,
            },
            View::Print(_) => match b {
                A => return Ok(self.save(state)),
                B => self.view = View::Finder,
                _ => {}
            },
            View::Full(i) => self.view = View::Album(i),
            View::Album(i) => match b {
                B => self.view = View::Finder,
                Start => self.view = View::Jobs,
                A if n > 0 => self.view = View::Full(i),
                Select if n > 0 => self.view = View::Delete(i),
                Left | Right if n > 0 => self.view = View::Album(cycle(i, n, b == Left)),
                _ => {}
            },
            View::Delete(i) => {
                if b == A && i < n {
                    state.northstar.photos.remove(i);
                }
                self.view = View::Album(i.min(state.northstar.photos.len().saturating_sub(1)));
            }
        }
        Ok(Action::Stay)
    }

    fn tick(
        &mut self,
        _shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        _ticks: usize,
    ) -> Result<Action> {
        if v.text {
            v.clock = v.clock.wrapping_add(2);
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let book = &state.northstar;
        match &self.view {
            View::Finder | View::Pan => {
                if let Some(p) = self.negative(state, v) {
                    self.viewfinder(c, &p, v);
                } else {
                    c.center(63, "NO SUBJECT", PAPER);
                    c.footer("SEL ALBUM   B BACK");
                }
            }
            View::Jobs => {
                c.header("PHOTO CLUB", "¥500 EACH");
                for (i, (name, hint)) in JOBS.iter().enumerate() {
                    let done = book.challenges & (1 << i) != 0;
                    c.rect(
                        3,
                        16 + i as i32 * 11,
                        154,
                        10,
                        if i % 2 == 0 { NAVY } else { NIGHT },
                    );
                    c.text(
                        6,
                        18 + i as i32 * 11,
                        if done { name } else { hint },
                        if done { GOLD } else { PAPER },
                    );
                    if done {
                        c.star(149, 21 + i as i32 * 11, 3, MINT);
                    }
                }
                c.center(
                    107,
                    &format!("{} OF 8 AWARDS", book.challenges.count_ones()),
                    SKY,
                );
                c.center(119, "CENTER POSE FOR 5 STARS", MINT);
                c.footer("A CAMERA   SELECT ALBUM");
            }
            View::Print(p) => {
                Self::print(c, p, v);
                c.header("CONTACT PRINT", &format!("{} STARS", p.stars));
                c.footer("A KEEP    B RESHOOT");
            }
            View::Full(i) | View::Album(i) | View::Delete(i) => {
                if let Some(p) = book.photos.get(*i) {
                    Self::print(c, p, v);
                    if matches!(self.view, View::Full(_)) {
                        c.0.labels.push(format!("{}  FULL PRINT  B BACK", p.name));
                        return;
                    }
                    c.header(
                        &format!("ALBUM {}/{}", i + 1, book.photos.len()),
                        &format!("{} STARS", p.stars),
                    );
                    if matches!(self.view, View::Delete(_)) {
                        c.frame(3, 94, 154, 35, RED, NIGHT);
                        c.center(100, "DELETE THIS PHOTO?", RED);
                        c.center(114, "A DELETE   B CANCEL", PAPER);
                    } else {
                        c.rect(0, 107, 160, 23, NAVY);
                        c.center(
                            110,
                            &format!(
                                "{}  {:02}H",
                                p.name.chars().take(12).collect::<String>(),
                                p.hour
                            ),
                            PAPER,
                        );
                        let sky = scenery::from_photo(p);
                        c.center(
                            120,
                            &format!("{}  {}", sky.region.name(), sky.weather.name()),
                            MINT,
                        );
                    }
                    c.footer("A FULL SEL DEL START JOBS");
                } else {
                    c.header("ALBUM", "0/36");
                    c.center(66, "A FRESH ROLL OF FILM", PAPER);
                    c.footer("B CAMERA   START GUIDE");
                }
            }
        }
    }
}
