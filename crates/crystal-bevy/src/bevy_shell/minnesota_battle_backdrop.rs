//! Classic Minnesota battle scenery, in native LCD pixels. The two footholds
//! line up with the bottom edges of the 48 px back and 56 px front pictures.
mod atmosphere;
mod baptism;
mod duel;
mod facility;
mod geology;
mod halls;
mod lake;
mod lighting;
mod lodge;
mod midway;
mod shore;
mod skyline;
mod soudan;
mod spotlight;
mod stage;

#[cfg(test)]
mod preview;
#[cfg(test)]
pub(super) use preview::{capture, ryan_portrait, with_portraits};

pub(super) use stage::animate;
use stage::{Setting, Stage};

use crystal_core::northstar::winter_water::{self, Phase};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::{MovementMode, StepOptions, checked_move_by_stride};
use crystal_runtime::RuntimeShellSnapshot;

use super::battle_panel::Panel;
use super::{cave_pixels, outdoor_weather_policy};

const WIDTH: i32 = 160;
const HEIGHT: i32 = 144;
type Ink = u32;

pub(super) fn render(
    snapshot: &RuntimeShellSnapshot,
    mine: Option<crystal_render_api::VisualSoudan>,
) -> (Panel, Option<Stage>) {
    let world = &snapshot.overworld;
    let name = &world.map_name;
    let map = snapshot.maps.iter().find(|map| map.map_name == *name);
    let environment = map
        .and_then(|map| {
            map.attributes
                .environment
                .as_deref()
                .or_else(|| map.metadata.as_ref().map(|m| m.environment.as_str()))
        })
        .unwrap_or_default();
    let setting = if let Some(station) = mine {
        Setting::Soudan(station)
    } else if baptism::venue(snapshot) {
        Setting::Porch
    } else if facility::recognizes(name) || lodge::interior(name) || midway::interior(name) {
        // Authoritative exact room families take precedence over the
        // generic DUNGEON / CAVE / INDOOR environment classification.
        Setting::Hall(name.clone())
    } else if let Some(style) =
        map.and_then(|m| cave_pixels::Style::room(name, &m.attributes.tileset_name))
    {
        Setting::Cavern(style)
    } else if matches!(environment, "INDOOR" | "GATE" | "DUNGEON")
        || name.ends_with("Gym")
        || name.starts_with("MnLeagueRoom")
        || name == "MnLeagueChampion"
    {
        Setting::Hall(name.clone())
    } else if environment == "CAVE" || name.contains("Tunnel") {
        Setting::Tunnel
    } else {
        let time = &snapshot.progression.time;
        let afloat = environment == "WATER"
            || matches!(world.mode, MovementMode::Surf | MovementMode::SurfPika);
        let fishing = snapshot
            .battle
            .as_ref()
            .is_some_and(|b| b.battle_type == "BATTLETYPE_FISH");
        outdoor_setting(
            name,
            environment,
            time,
            snapshot.seasonal_water,
            afloat,
            fishing,
            map.map(|m| (m.attributes.width * 2, m.attributes.height * 2)),
            world.tile,
            world.facing,
        )
    };
    let stage = Stage::new(snapshot, setting);
    let panel = Panel {
        width: WIDTH as usize,
        pixels: stage.still(),
    };
    (panel, snapshot.battle.as_ref().map(|_| stage))
}

/// Exterior battle scenery follows the exact field ground and retained basin phase.
fn outdoor_setting(
    name: &str,
    environment: &str,
    time: &crystal_core::systems::time::TimeState,
    phase: Phase,
    afloat: bool,
    fishing: bool,
    bounds: Option<(u16, u16)>,
    tile: TilePosition,
    facing: Direction,
) -> Setting {
    let weather = outdoor_weather_policy::sample(name, environment, time);
    // The scenery follows exactly the field's retained ground state.
    // Rainy River Icefields is an ordinary thawing outdoor basin;
    // only the authored Stillroot sanctuary is permanently winter.
    let snowy = name.starts_with("MnVoyageursIce")
        || outdoor_weather_policy::Ground::at(name, time) == outdoor_weather_policy::Ground::Snow;
    let (frozen_scene, ice_fishing) =
        outdoor_water_scene(name, phase, snowy, afloat, fishing, bounds, tile, facing);
    let landscape = Landscape::at(name);
    let shore = if snowy {
        Shore::Snow
    } else if landscape == Landscape::Prairie && !afloat && !fishing {
        Shore::Wheat
    } else if matches!(
        landscape,
        Landscape::Kettle
            | Landscape::Superior
            | Landscape::Cedar
            | Landscape::Harbor
            | Landscape::Marais
            | Landscape::Bluff
    ) {
        Shore::Rock
    } else {
        Shore::Grass
    };
    Setting::Outdoor {
        landscape,
        period: time.time_of_day,
        sky: outdoor_weather_policy::sky(name, time),
        snowy,
        frozen: frozen_scene,
        flakes: weather.snow >= 0.5,
        rain: weather.rain >= 0.5,
        near: if afloat { Shore::Water } else { shore },
        far: if ice_fishing {
            Shore::IceHole
        } else if afloat || fishing {
            Shore::Water
        } else {
            shore
        },
    }
}

#[cfg(test)]
#[test]
fn rainy_river_actual_clock_battle_ground_matches_thaw_and_winter() {
    use crystal_core::battle::damage::Weather;
    use crystal_core::systems::time::{GameDate, TimeState};
    let mut time = TimeState::default();
    let green = GameDate::new(2026, 7, 1);
    let cold = (1..=28)
        .find_map(|day| {
            let date = GameDate::new(2026, 1, day);
            time.update_server_datetime(date, 12, 0, 0);
            outdoor_weather_policy::snow_cover(&time).then_some(date)
        })
        .expect("actual winter front");
    for hour in [12, 22] {
        let mut rendered = Vec::new();
        for date in [green, cold] {
            time.update_server_datetime(date, hour, 0, 0);
            let expected = outdoor_weather_policy::snow_cover(&time);
            assert_eq!(expected, date == cold, "native RTC preview");
            for (afloat, fishing) in [(false, false), (false, true), (true, false)] {
                let setting = outdoor_setting(
                    "MnRainyRiverIcefields",
                    "ROUTE",
                    &time,
                    if expected { Phase::Frozen } else { Phase::Open },
                    afloat,
                    fishing,
                    None,
                    TilePosition::new(0, 0),
                    Direction::Right,
                );
                let Setting::Outdoor {
                    snowy, near, far, ..
                } = &setting
                else {
                    panic!("outdoor lake")
                };
                assert_eq!(*snowy, expected);
                let land = if expected { Shore::Snow } else { Shore::Grass };
                assert!(*near == if afloat { Shore::Water } else { land });
                assert!(
                    *far == if fishing || afloat {
                        Shore::Water
                    } else {
                        land
                    }
                );
                let mut scene = Scene::new(0);
                setting.draw(&mut scene, false, Weather::None);
                if !afloat && !fishing {
                    rendered.push(scene.0);
                }
            }
            for map in ["MnStillrootGrove", "MnVoyageursIceB1F"] {
                assert!(matches!(
                    outdoor_setting(
                        map,
                        "FOREST",
                        &time,
                        Phase::Native,
                        false,
                        false,
                        None,
                        TilePosition::new(0, 0),
                        Direction::Right
                    ),
                    Setting::Outdoor {
                        snowy: true,
                        near: Shore::Snow,
                        far: Shore::Snow,
                        ..
                    }
                ));
            }
        }
        assert_ne!(
            rendered[0], rendered[1],
            "native painted backdrop changes with the real season"
        );
    }
}

/// Respect the retained, collision-authoritative basin phase, including a
/// locked lake. A rod cast in an adjacent flowing channel is not ice fishing
/// just because the same map also contains one frozen pond.
pub(super) fn outdoor_water_scene(
    name: &str,
    phase: Phase,
    snowy: bool,
    afloat: bool,
    fishing: bool,
    bounds: Option<(u16, u16)>,
    tile: TilePosition,
    facing: Direction,
) -> (bool, bool) {
    let frozen = winter_water::seasonal_water_map(name)
        && if phase == Phase::Native {
            snowy
        } else {
            phase.frozen()
        };
    let hole = fishing
        && frozen
        && !afloat
        && bounds.is_some_and(|(w, h)| {
            checked_move_by_stride(tile, facing, StepOptions::default().stride_tiles)
                .is_some_and(|target| winter_water::ice_hole(name, target, w, h))
        });
    // Mixed North Shore chunks contain small inland ponds but the coastal
    // background remains Lake Superior. A grass or road battle here must
    // not freeze the visible big lake simply because the inland phase is on.
    let coast = matches!(name, "MnR11C00R01" | "MnR11C00R02");
    let local = !coast || winter_water::standing_basin(name,tile) || hole;
    (frozen && local && !afloat && (!fishing || hole), hole)
}

#[derive(Clone, Copy, PartialEq)]
enum Shore {
    Grass,
    Snow,
    Water,
    IceHole,
    Rock,
    Wheat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Landscape {
    Fair,
    Headframe,
    Cedar,
    Kettle,
    TwinCities,
    Capitol,
    Bluff,
    Harbor,
    Marais,
    Mill,
    Tower,
    Prairie,
    Pines,
    Superior,
    Lake,
}

impl Landscape {
    fn at(name: &str) -> Self {
        // Follow the regional atlas. A route can span multiple map chunks.
        let route = name.split_once('C').map(|(prefix, _)| prefix);
        match (name, route) {
            ("MnStateFairgrounds" | "MnStPaulFair", _) => Self::Fair,
            ("MnSoudan", _) => Self::Headframe,
            ("MnMaraisCedarApproach", _) => Self::Cedar,
            ("MnDevilsKettle", _) => Self::Kettle,
            ("MnMinneapolis", _) | (_, Some("MnR04")) => Self::TwinCities,
            ("MnStPaul", _) => Self::Capitol,
            ("MnWinona", _) => Self::Bluff,
            ("MnDuluth", _) => Self::Harbor,
            ("MnGrandMarais", _) => Self::Marais,
            ("MnGrandRapids", _) => Self::Mill,
            ("MnBrainerd", _) => Self::Tower,
            ("MnMoorhead" | "MnFieldMargin", _) | (_, Some("MnR02" | "MnR16" | "MnR19")) => {
                Self::Prairie
            }
            ("MnSplitRock", _) | (_, Some("MnR11")) => Self::Superior,
            ("MnStillrootGrove", _)
            | ("MnEly" | "MnPreservePineEntry" | "MnBemidjiNorthwoods" | "MnTallTaleTrail"
                | "MnCedarHollow" | "MnBlueClayHollow" | "MnRootHollow", _)
            | (_, Some("MnR06" | "MnR12" | "MnR17")) => Self::Pines,
            _ if name.contains("Woods") || name.contains("Forest") => Self::Pines,
            _ => Self::Lake,
        }
    }
}

struct Scene(Vec<[u8; 4]>, i32);

/// Paint a type-themed field vignette behind the summary portrait using
/// the region's own scenery. These are illustrations, not encounter data.
pub(super) fn habitat(lcd: &mut [u8], kind: &str, time: TimeOfDay) {
    let landscape = match kind {
        "GRASS" | "BUG" | "FAIRY" => Landscape::Pines,
        "ELECTRIC" | "STEEL" => Landscape::TwinCities,
        "WATER" | "FLYING" => Landscape::Superior,
        "ICE" | "DRAGON" => Landscape::Kettle,
        _ => Landscape::Prairie,
    };
    let mut s = Scene::new(0);
    if matches!(kind, "GHOST" | "DARK" | "ROCK" | "POISON") {
        s.cavern();
    } else {
        s.outdoors(landscape, time, kind == "ICE", kind == "WATER", false);
        s.light(time);
    }
    for y in 0..58 {
        for x in 0..160 {
            let mut pixel = s.0[y * 160 + x];
            let shade = (104_usize.saturating_sub(x)).min(16) as u16;
            for (channel, base) in pixel.iter_mut().zip([17, 30, 56]) {
                *channel = ((u16::from(*channel) * (20 - shade) + base * shade) / 20) as u8;
            }
            let start = ((y + 15) * 160 + x) * 4;
            lcd[start..start + 4].copy_from_slice(&pixel);
        }
    }
}

impl Scene {
    fn post(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for row in y..y + h {
            self.span(x, row, w, ink);
        }
    }
    fn new(phase: i32) -> Self {
        Self(vec![[0; 4]; (WIDTH * HEIGHT) as usize], phase)
    }

    fn drift(&self, row: i32) -> i32 {
        const CREST: [i32; 12] = [0, 1, 2, 3, 3, 2, 1, 0, -1, -2, -2, -1];
        CREST[(row + self.1 / 2).rem_euclid(12) as usize]
    }
    // The authored origin stays at the top left of the central LCD.
    fn columns(&self) -> std::ops::Range<i32> {
        let margin = (self.0.len() as i32 / HEIGHT - WIDTH) / 2;
        -margin..WIDTH + margin
    }

    fn repeats(&self, spacing: i32) -> std::iter::StepBy<std::ops::Range<i32>> {
        let columns = self.columns();
        let first = columns.start.div_euclid(spacing) * spacing;
        (first..columns.end).step_by(spacing as usize)
    }

    fn row_span(&mut self, x: i32, y: i32, width: i32) -> &mut [[u8; 4]] {
        let columns = self.columns();
        let stride = columns.end - columns.start;
        let row = y * stride;
        if x == 0 && width == WIDTH {
            return &mut self.0[row as usize..(row + stride) as usize];
        }
        let start = row + (x - columns.start).clamp(0, stride);
        let end = row + (x + width - columns.start).clamp(0, stride);
        &mut self.0[start as usize..end as usize]
    }

    fn span(&mut self, x: i32, y: i32, width: i32, ink: Ink) {
        if !(0..HEIGHT).contains(&y) || width <= 0 {
            return;
        }
        let [_, r, g, b] = ink.to_be_bytes();
        self.row_span(x, y, width).fill([r, g, b, 255]);
    }

    fn band(&mut self, y: i32, height: i32, ink: Ink) {
        for row in y..y + height {
            self.span(0, row, WIDTH, ink);
        }
    }

    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, ink: Ink) {
        for dy in -ry..=ry {
            let r = (rx * rx * (ry * ry - dy * dy) / (ry * ry)).isqrt();
            self.span(x - r, y + dy, 2 * r + 1, ink);
        }
    }

    fn pine_radius(row: i32) -> i32 {
        ((row + row % 5) / 5).min(row / 2)
    }
    fn pine(&mut self, x: i32, base: i32, height: i32, ink: Ink) {
        for i in 0..height {
            let radius = Self::pine_radius(i);
            self.span(x - radius, base - height + i, 2 * radius + 1, ink);
        }
    }
    /// Paint snow only on the actual upper-facing needle tiers. This cannot
    /// create a different tree silhouette, new crown anchor, or extend ice
    /// into the clear air between adjoining tree species.
    fn snow_on_pine(&mut self, x:i32, base:i32, height:i32, ink:Ink) {
        if height<2 {return;}
        self.span(x,base-height,1,ink);
        for row in 1..height {
            let r=Self::pine_radius(row);
            let previous=Self::pine_radius(row-1);
            if r>previous {
                let width=(r-previous).min(2);
                let y=base-height+row;
                self.span(x-r,y,width,ink);
                self.span(x+r-width+1,y,width,ink);
            }
        }
    }

    fn light(&mut self, period: TimeOfDay) {
        // Warm the dawn shore or cool the whole field at night. Keep the
        // brightest points of the moon, spray and lanterns luminous.
        match period {
            TimeOfDay::Day => {}
            TimeOfDay::Morning => {
                for [r, g, b, _] in &mut self.0 {
                    *r = r.saturating_add(20);
                    *g = g.saturating_add(4);
                    *b = b.saturating_sub(8);
                }
            }
            TimeOfDay::Night => {
                for [r, g, b, _] in &mut self.0 {
                    if *r < 245 || *g < 200 {
                        *r = *r / 2 + 15;
                        *g = *g / 2 + 26;
                        *b = *b / 2 + 62;
                    }
                }
            }
        }
    }

    fn outdoors(
        &mut self,
        landscape: Landscape,
        period: TimeOfDay,
        snowy: bool,
        water: bool,
        frozen: bool,
    ) {
        let light = self.sky(period);

        if landscape == Landscape::Fair {
            midway::grounds(self, snowy);
            return;
        }
        if landscape == Landscape::Prairie && !water {
            self.prairie(snowy);
            return;
        }
        self.lake(light, snowy, frozen);
        if snowy && !water && !frozen {
            for (x, y, radius) in [(24, 49, 42), (111, 58, 34), (77, 72, 29), (6, 77, 22)] {
                self.oval(x, y + 2, radius, 4, 0x70a1bd);
                self.oval(x, y, radius, 4, 0xd6eef0);
                self.span(x - radius + 3, y, radius / 2, 0xffffff);
            }
        }
        match landscape {
            Landscape::Headframe => soudan::yard(self),
            Landscape::Cedar => lodge::approach(self, snowy),
            Landscape::Kettle => self.waterfall(),
            Landscape::TwinCities => self.riverfront(),
            Landscape::Superior => self.lighthouse(light),
            Landscape::Capitol => skyline::capitol(self),
            Landscape::Bluff => skyline::bluff(self),
            Landscape::Harbor => skyline::harbor(self),
            Landscape::Marais => skyline::marais(self),
            Landscape::Mill => skyline::mill(self),
            Landscape::Tower => skyline::tower(self),
            Landscape::Pines if !water => self.clearing(snowy),
            _ => {}
        }
        if !frozen && !matches!(landscape, Landscape::Lake | Landscape::Pines | Landscape::Prairie) {
            let baseline = match landscape {
                Landscape::Capitol => 59,
                Landscape::Kettle => 69,
                Landscape::TwinCities => 54,
                _ => 46,
            };
            self.reflect(baseline, true);
        }
    }

    fn waterfall(&mut self) {
        // The shorter left chute disappears into the pothole. The right one
        // keeps going past it, pooling between the two battlers.
        for x in 0_i32..99 {
            let top = 31 + x % 11 / 4;
            let bottom = 57 + (x % 21 - 10).abs() / 2;
            for y in top..bottom {
                let strata = (y + x / 9) % 11;
                let color = match strata {
                    0 => 0x3a5365,
                    1..=2 => 0x87909a,
                    _ if x % 13 < 4 => 0x4e6373,
                    _ => 0x687581,
                };
                self.span(x, y, 1, if y == top { 0x80b478 } else { color });
            }
        }
        for (x, h) in [(4, 32), (10, 17), (26, 14), (42, 9), (92, 13)] {
            self.pine(x, 36, h, 0x3a7371);
        }
        for (x, w, bottom) in [(47, 13, 50), (68, 17, 64)] {
            self.oval(x + w / 2, bottom, w, 3, 0x497b8b);
            self.oval(x + w / 2, bottom, w - 3, 2, 0x244659);
            for y in 33..bottom {
                let drift = (y - 33) / 9;
                self.span(x - drift, y, w + drift * 2, 0x5eb4c8);
                self.span(x + 1 + drift, y, w - 4, 0xbbeef0);
                self.span(x + 2 + drift, y, 3, 0xf3fff7);
                let fall = (y - self.1).rem_euclid(8);
                self.span(x + w - 4, y, if fall < 5 { 2 } else { 1 }, 0x81d8df);
                if fall < 3 {
                    self.span(x + w / 2 + drift, y, 2, 0xf3fff7);
                }
                if y < 36 {
                    self.span(x - 2, y, w + 4, 0xeaffee);
                }
            }
            for i in 0..7 {
                let cx = x - 2 + (w + 4) * i / 6;
                let cy = bottom - 1 - (i * 5 + self.1 / 4) % 3;
                self.oval(cx, cy, 3, 2, 0xc6f5ef);
                self.span(cx - 1, cy - 2, 2, 0xffffff);
                self.span(cx + 1, cy - 5 - i % 4, 1, 0xffffff);
            }
        }
        for (x, y, width) in [(55, 66, 25), (62, 69, 12), (43, 72, 16), (29, 77, 13)] {
            self.span(x, y, width, 0xe6fcf1);
            self.span(x - 8, y + 1, width / 2, 0xb0ebed);
        }
    }

    fn riverfront(&mut self) {
        skyline::downtown(self, false);
        // Set-back towers, then a low arcade of stone spanning the river.
        for (x, w, roof) in [
            (47, 10, 22),
            (62, 12, 19),
            (76, 10, 9),
            (90, 9, 16),
            (101, 8, 24),
            (134, 10, 17),
            (146, 9, 7),
            (155, 6, 14),
        ] {
            for y in roof..39 {
                self.span(x, y, w, 0x6b8da6);
                self.span(x, y, 3, 0x96b8c1);
                if y % 4 == 0 {
                    self.span(x + 1, y, 2, 0xffe7a9);
                    self.span(x + 5, y, w - 6, 0xb2d8d7);
                }
            }
            self.span(x + 2, roof - 1, w - 4, 0x536d8d);
        }
        self.band(33, 1, 0x465d75);
        self.band(35, 2, 0xe9bd8d);
        for x in self.columns() {
            if x % 4 == 0 {
                self.span(x, 34, 1, 0x465d75);
            }
            let dx = x.rem_euclid(28) - 14;
            let height = (144 - dx * dx).max(0).isqrt();
            for y in 37..53 - height {
                self.span(x, y, 1, if y >= 50 - height { 0x5b5a67 } else { 0xbc8366 });
            }
            if x % 28 == 0 {
                self.span(x - 4, 53, 9, 0x577c87);
            }
            if x.rem_euclid(7) == 0 {
                self.post(x, 38, 1, (11 - height).max(0), 0x976963);
            }
            self.span(x, 49 - height, 1, 0xe8b780);
        }
    }

    fn lighthouse(&mut self, light: Ink) {
        // At the far right the lantern stays visible above a full front sprite.
        for y in 22..45 {
            let x = 143 - (y - 22) / 3;
            self.span(x, y, self.columns().end - x, if y < 25 { 0x829c75 } else { 0x606776 });
            self.span(x, y, 4, 0x8e9096);
        }
        for y in 10..23 {
            let width = 2 + (y - 10) / 6;
            self.span(151 - width, y, width * 2 + 1, 0xffecbc);
            self.span(152, y, width, 0xbda798);
        }
        self.span(146, 10, 11, 0x404c61);
        self.oval(151, 7, 3, 2, 0x404c61);
        self.span(149, 7, 5, light);
        self.span(150, 8, 3, light);
        self.span(142, 45, 17, 0xe2f6ee);
    }

    fn clearing(&mut self, snowy: bool) {
        let (shade, grass, light) = if snowy {
            (0x86a7be, 0xc6e1ec, 0xf0fcff)
        } else {
            (0x529081, 0x94bd76, 0xdfdf88)
        };
        self.band(40, HEIGHT - 40, grass);
        for x in self.repeats(6) {
            let h = 14 + (x * 7).rem_euclid(17);
            self.pine(x,46,h,0x447d74);
            if snowy {self.snow_on_pine(x,46,h,0xb6d6e0);}
        }
        for x in self.repeats(11) {
            let h = 9 + (x * 7).rem_euclid(16);
            self.pine(x, 49, h, 0x295d61);
            if snowy {
                self.snow_on_pine(x, 49, h, 0xe3f4f6);
            }
        }
        for y in 46..HEIGHT {
            let d = y - 46;
            let center = 78 - d / 4 + Self::orbit(d / 2, 9).1;
            let width = 3 + d / 3;
            self.span(center - width, y, width * 2, if snowy { 0xb0cdda } else { 0xc4b578 });
            self.span(center - width, y, 2, light);
            for x in self.repeats(43) {
                let offset = (y * 19 + x / 3).rem_euclid(43);
                self.wash(y, x + offset, 3 + y % 6, light, 18);
            }
            for x in self.repeats(67) {
                let start = x + 20 - d / 2;
                let len = 12 + d / 5 + Self::orbit(y, 4).0;
                self.wash(y, start, len, shade, 15);
                self.wash(y, start + 4, len / 2, 0x1c4658, 5);
            }
        }
        for x in self.repeats(16).filter(|x| !(0..160).contains(x)) {
            let base = 56 + (x * 7).rem_euclid(18);
            let h = 30 + (x * 5).rem_euclid(35);
            self.pine(x, base, h, 0x234957);
            self.pine(x + 4, base + 1, h - 4, 0x29615c);
            if snowy {
                self.snow_on_pine(x + 4, base + 1, h - 4, 0xe1efef);
            }
        }
        for x in self.repeats(23) {
            let y = 53 + (x * 7).rem_euclid(39);
            for dx in [-3, 0, 5] {
                self.ray((x + dx, y), (x + dx - 2, y - 4), shade);
                self.span(x + dx - 2, y - 4, 2, if snowy { light } else { 0xffdda3 });
            }
        }
        for (x, base) in [(4, 73), (20, 54), (63, 49), (154, 51)] {
            for y in 0..base {
                let bend = (base - y) / 16;
                self.span(x + bend, y, 5, 0x537476);
                self.span(x + bend, y, if y % 11 < 2 { 1 } else { 3 }, 0xe8e1be);
            }
            self.pine(x + 5, base + 2, 16, 0x366b62);
            if snowy {self.snow_on_pine(x+5,base+2,16,0xd4e8f1);}
        }
    }

    fn prairie(&mut self, snowy: bool) {
        let (field, ridge_ink, snow_light, road_ink, stubble) = if snowy {
            (0xd6e8ee, 0x829baf, 0xeaf6fb, 0xb7cdd8, 0x9aa6aa)
        } else {
            (0xe4bb63, 0x98ad79, 0xf8df86, 0xffe6ac, 0xbc914e)
        };
        self.band(38, HEIGHT - 38, field);
        for x in self.columns() {
            let ridge = 29 + (x.rem_euclid(91) - 45).abs() / 6;
            for y in ridge..44 {
                self.span(x, y, 1, if y < ridge + 3 { ridge_ink } else { snow_light });
            }
        }
        // Shelterbelts and a post fence behind the barn.
        for x in self.repeats(4).filter(|x| (x + 15).rem_euclid(69) < 37) {
            let h = 5 + (x * 7).rem_euclid(9);
            self.pine(x, 43, h, if snowy { 0x678294 } else { 0x637d60 });
            if snowy {
                self.snow_on_pine(x, 43, h, snow_light);
            }
        }
        for x in self.repeats(11) {
            self.post(x, 41, 2, 7, 0x85614c);
            self.span(x, 41, 2, snow_light);
            self.span(x, 44, 11, 0xad7550);
        }
        // A red barn and silo at the edge of the yellow field.
        for y in 33..50 {
            let w = (y - 33).min(8);
            self.span(
                73 - w,
                y,
                2 * w + 1,
                if y < 42 { 0x704f50 } else { 0xc36e56 },
            );
            self.span(82, y - 1, 5, 0xd2be9e);
            self.span(82, y - 1, 2, 0xffe6bc);
        }
        self.oval(84, 32, 3, 2, 0x776467);
        if snowy {
            // Snow lies on the existing prairie landmark roofs, never
            // replaces the barn or road with a blue lake at first frost.
            self.ray((73, 33), (65, 41), 0xf3fbff);
            self.ray((73, 33), (81, 41), 0xdcebf2);
            self.span(82, 31, 4, 0xeaf6fb);
        }
        for y in 44..50 {
            self.span(70, y, 6, 0x794c43);
        }
        for y in 50..HEIGHT {
            let depth = y - 50;
            let road = 73 - depth + Self::orbit(depth / 2, 8).1;
            let spacing = 6 + depth / 3;
            let rows = (self.columns().end - 80) / spacing + 2;
            for i in -rows..=rows {
                let x = 80 + i * (18 + depth) / 3;
                self.wash(y, x, spacing / 3, stubble, if snowy { 4 } else { 10 });
            }
            self.span(road, y, 6 + (y - 50) / 2, road_ink);
            if snowy {
                // Packed snow remains on the road; sparse dormant stalks
                // break through field drifts rather than summer wheat.
                self.span(road + 2, y, 3 + (y - 50) / 5, 0xd5e5ed);
                if y % 3 == 0 {
                    for offset in self.repeats(WIDTH) {
                        for i in 0..3 {
                            let x = offset + (y * y + i * 41 + i * y) % WIDTH;
                            if (x - road).abs() > 10 + (y - 50) / 2 {
                                self.span(x, y, 4, snow_light);
                                self.span(x + 2, y - 1, 1, stubble);
                            }
                        }
                    }
                }
            } else if y % 3 != 0 {
                for offset in self.repeats(WIDTH) {
                    for i in 0..2 {
                        let x = offset + (y * y + i * 37 + i * y) % WIDTH;
                        self.span(x, y, 5, 0xf6db7e);
                        self.span(x + 2, y - 1, 2, stubble);
                    }
                }
            }
        }
        for x in self.repeats(67) {
            let y = 61 + (x / 2).rem_euclid(16);
            let x = x + 19;
            if (x - 58).abs() < 28 {
                continue;
            }
            self.oval(x, y + 1, 10, 2, stubble);
            self.post(x - 4, y - 8, 10, 9, 0xcd8844);
            self.oval(x + 6, y - 4, 4, 5, 0x9b623f);
            self.oval(x + 6, y - 4, 3, 4, 0xe5b35d);
            self.oval(x + 6, y - 4, 1, 2, stubble);
            self.span(x - 4, y - 8, 11, snow_light);
            self.span(x - 4, y - 7, 8, snow_light);
        }
    }

    fn gym(&mut self) {
        self.band(0, 39, 0x353a58);
        for y in 3..36 {
            for x in self.repeats(20) {
                self.span(x + 2, y, 16, 0x71748a);
                self.span(x + 4, y, 12, 0x435273);
                if y < 29 {
                    let inset = (y - 23).max(0);
                    self.span(x + 4 + inset, y, 12 - 2 * inset, 0x286373);
                    let ray = (5 - (y - 14).abs()).max(0);
                    if (7..=21).contains(&y) {
                        self.span(x + 9 - ray / 2, y, 2 + ray, 0xffcf85);
                        self.span(x + 9, y, 2, 0xfff3bf);
                    }
                }
            }
        }
        self.band(2, 2, 0xd49a66);
        self.band(34, 2, 0xffce88);
        self.band(39, HEIGHT - 39, 0xd7a97b);
        for y in 39..HEIGHT {
            let spread = 16 + (y - 39) / 2;
            let planks = (80 - self.columns().start) / spread + 1;
            for plank in -planks..=planks {
                let x = 80 + spread * plank;
                self.span(x, y, 1, 0xc49270);
            }
            self.span(82 - (y - 39) * 2, y, 2 * spread, 0xf0c791);
        }
        for y in [40, 45, 52, 61, 72, 85, 100, 117, 136] {
            self.band(y, 1, 0xb58172);
            self.band(y + 1, 1, 0xf0c58e);
        }
        for (x, y, r) in [(124, 54, 36), (40, 94, 54)] {
            self.oval(x, y, r, r / 4, 0xffe3ac);
            self.oval(x, y, r - 4, r / 4 - 2, 0xc27c69);
            self.oval(x, y, r / 2, r / 8, 0xaa6861);
        }
        // The polished rail on the near side of the gym floor.
        for x in [6, 71, 136] {
            self.span(x + 1, 127, 22, 0x9d6561);
            for y in 100..127 {
                self.span(x, y, 13, 0x51394e);
                self.span(x + 2, y, 7, 0x92504c);
                self.span(x + 2, y, 2, 0xd58158);
            }
            self.oval(x + 6, 109, 2, 2, 0xffda82);
        }
        self.band(96, 2, 0xffe3ac);
        self.band(98, 3, 0xb96149);
        self.band(101, 2, 0x59384b);
        self.interior_light(39, 0x281f3c, 0xffde8c);
    }

    fn cavern(&mut self) {
        self.band(0, 42, 0x37496a);
        self.band(42, HEIGHT - 42, 0x445d79);
        for y in 42..HEIGHT {
            let x = 76 - (y - 42);
            let width = 7 + (y - 42) / 3;
            self.span(x - width, y, width * 2, 0x597b91);
            self.span(x + y * 5 % 13 - 7, y, 3 + y % 8, 0x7cb2bb);
            self.span((y * 31) % WIDTH, y, 4 + y % 8, 0x647a97);
        }
        self.glow(71, 40, 35, 0x74dce3);
        for x in self.repeats(13) {
            for y in 0..42 {
                let w = (y + x.rem_euclid(17)) / 6;
                self.span(x - w, y, w * 2, 0x526685);
                self.span(x - w, y, w / 2, 0x7492a3);
                if y < 10 + x.rem_euclid(23) {
                    self.span(x, y, (10 + x.rem_euclid(23) - y) / 2, 0x263856);
                }
            }
        }
        self.reflect(42, true);
        for (x, y, r) in [(124, 54, 36), (40, 93, 54)] {
            self.bank(
                x,
                y,
                r,
                Shore::Rock,
                [0x263856, 0x526685, 0x93aaba, 0xdffcef],
            );
        }
        for (x, y, h) in [
            (5, 56, 21),
            (12, 55, 10),
            (74, 44, 11),
            (79, 46, 16),
            (155, 46, 18),
        ] {
            self.oval(x, y, 9, 2, 0x2f4d67);
            for i in 0..h {
                let w = i.min(3);
                self.span(x - w, y - h + i, w + 1, 0x97ede1);
                self.span(x + 1, y - h + i, w, 0x4eb4bf);
                self.span(x - w, y - h + i, 1, 0xdffcef);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Landscape, Scene, Shore, TimeOfDay, WIDTH};

    #[test]
    fn cold_north_shore_battle_does_not_freeze_superior() {
        use super::{Direction, Phase, TilePosition, outdoor_water_scene};
        let scene = |tile, fishing, facing| outdoor_water_scene(
            "MnR11C00R01",Phase::Frozen,true,false,fishing,Some((64,48)),tile,facing);
        assert_eq!(scene(TilePosition::new(42,30),false,Direction::Right),(false,false));
        assert_eq!(scene(TilePosition::new(42,30),true,Direction::Right),(false,false));
        assert_eq!(scene(TilePosition::new(7,18),true,Direction::Right),(true,true));
        assert_eq!(scene(TilePosition::new(7,18),false,Direction::Right),(true,false));
    }

    #[test]
    fn live_battle_ice_art_respects_runtime_phase_and_real_fishing_hole() {
        use super::{Direction, Phase, TilePosition, outdoor_water_scene};
        let tiles = Some((128, 96));
        let cast = TilePosition::new(6, 8);
        assert_eq!(
            outdoor_water_scene(
                "MnR01C00R00",
                Phase::Frozen,
                true,
                false,
                true,
                tiles,
                cast,
                Direction::Up
            ),
            (true, true)
        );
        assert_eq!(
            outdoor_water_scene(
                "MnR01C00R00",
                Phase::FrozenLocked,
                true,
                false,
                true,
                tiles,
                cast,
                Direction::Up
            ),
            (true, true)
        );
        assert_eq!(
            outdoor_water_scene(
                "MnR01C00R00",
                Phase::Open,
                true,
                false,
                true,
                tiles,
                cast,
                Direction::Up
            ),
            (false, false)
        );
        assert_eq!(
            outdoor_water_scene(
                "MnR01C00R00",
                Phase::Frozen,
                true,
                false,
                true,
                tiles,
                cast,
                Direction::Down
            ),
            (false, false),
            "the other direction is not an ice hole"
        );
        assert_eq!(
            outdoor_water_scene(
                "MnR01C00R00",
                Phase::Frozen,
                true,
                true,
                false,
                tiles,
                cast,
                Direction::Up
            ),
            (false, false),
            "actual surf remains open water"
        );
        assert_eq!(
            outdoor_water_scene(
                "MnRainyRiverIcefields",
                Phase::Open,
                false,
                false,
                false,
                tiles,
                cast,
                Direction::Up
            ),
            (false, false),
            "thawed Rainy River is not permanent winter"
        );
        assert_eq!(
            outdoor_water_scene(
                "MnRainyRiverIcefields",
                Phase::Frozen,
                true,
                false,
                false,
                tiles,
                cast,
                Direction::Up
            ),
            (true, false)
        );
        assert_eq!(
            outdoor_water_scene(
                "MnDevilsKettle",
                Phase::Native,
                true,
                false,
                false,
                tiles,
                cast,
                Direction::Up
            ),
            (false, false),
            "the flowing gorge must never freeze"
        );
    }

    #[test]
    fn winter_battle_pine_caps_never_change_the_tree_silhouette() {
        for h in [3,6,10,14,16,22,32] {
            let mut clear=Scene::new(0);
            let mut winter=Scene::new(0);
            for scene in [&mut clear,&mut winter] {scene.pine(80,52,h,0x306375);}
            winter.snow_on_pine(80,52,h,0xd4e8f1);
            let mut snow=0;
            let mut needles=0;
            for (a,b) in clear.0.iter().zip(winter.0.iter()) {
                assert_eq!(a[3],b[3],"non-tree pixels cannot change");
                if a!=b {assert_eq!(*b,[0xd4,0xe8,0xf1,255]);snow+=1;}
                if *b==[0x30,0x63,0x75,255] {needles+=1;}
            }
            assert!(snow>0 && needles>snow/2,"dark living pine stays beneath the snow cap");
        }
        let mut forest=Scene::new(0);
        forest.clearing(true);
        assert!(forest.0.iter().filter(|&&p|p==[0xb6,0xd6,0xe0,255]).count()>40);
        assert!(forest.0.iter().filter(|&&p|p==[0x44,0x7d,0x74,255]).count()>70);
    }

    #[test]
    fn frozen_lake_and_winter_prairie_keep_real_native_pixel_art() {
        let mut ice = Scene::new(0);
        let mut later = Scene::new(23);
        let mut liquid = Scene::new(0);
        ice.outdoors(Landscape::Lake, TimeOfDay::Day, true, true, true);
        later.outdoors(Landscape::Lake, TimeOfDay::Day, true, true, true);
        liquid.outdoors(Landscape::Lake, TimeOfDay::Day, true, true, false);
        let count = |s: &Scene, ink: [u8; 4]| s.0.iter().filter(|p| **p == ink).count();
        let pixel = |s: &Scene, x: i32, y: i32| s.0[(y * WIDTH + x) as usize];
        assert!(count(&ice, [0x72, 0x9d, 0xb9, 255]) > 80);
        assert_eq!(count(&liquid, [0x72, 0x9d, 0xb9, 255]), 0);
        for (x, y) in [(28, 58), (99, 67), (42, 108), (133, 70)] {
            assert_eq!(
                pixel(&ice, x, y),
                pixel(&later, x, y),
                "ice fractures do not drift as waves"
            );
        }
        let before = pixel(&ice, 124, 54);
        ice.foothold(124, 54, 36, Shore::IceHole);
        assert_ne!(pixel(&ice, 124, 54), before);
        assert_eq!(pixel(&ice, 124, 54), [0x1a, 0x49, 0x6a, 255]);
        let mut winter = Scene::new(0);
        let mut summer = Scene::new(0);
        winter.outdoors(Landscape::Prairie, TimeOfDay::Day, true, false, true);
        summer.outdoors(Landscape::Prairie, TimeOfDay::Day, false, false, false);
        assert_eq!(
            pixel(&winter, 79, 44),
            pixel(&summer, 79, 44),
            "actual barn stays through winter"
        );
        assert!(
            count(&winter, [0xb7, 0xcd, 0xd8, 255]) > 200,
            "packed snowy road"
        );
        assert!(
            count(&winter, [0xd6, 0xe8, 0xee, 255]) > 4_000,
            "winter prairie ground"
        );
        assert_eq!(
            count(&winter, [0x72, 0x9d, 0xb9, 255]),
            0,
            "prairie is not a frozen lake"
        );
        let baseline = pixel(&winter, 40, 95);
        winter.ground_foothold(40, 93, 54, Shore::Snow);
        assert_ne!(baseline, pixel(&winter, 40, 95));
        assert_eq!(
            count(&winter, [0x61, 0x87, 0xa6, 255]),
            0,
            "dry prairie footprints must not become raised blue-edged islands"
        );
    }

    #[test]
    fn regional_landmarks_differ_in_the_visible_gap_between_hud_and_battlers() {
        let mut views = Vec::new();
        for (map, landscape) in [
            ("MnDevilsKettle", Landscape::Kettle),
            ("MnMinneapolis", Landscape::TwinCities),
            ("MnStPaul", Landscape::Capitol),
            ("MnStateFairgrounds", Landscape::Fair),
            ("MnSoudan", Landscape::Headframe),
            ("MnMaraisCedarApproach", Landscape::Cedar),
            ("MnR04C00R00", Landscape::TwinCities),
            ("MnR16C01R00", Landscape::Prairie),
            ("MnR06C00R01", Landscape::Pines),
            ("MnR11C00R01", Landscape::Superior),
            ("MnLeechLake", Landscape::Lake),
        ] {
            assert_eq!(Landscape::at(map), landscape);
            let mut scene = Scene::new(0);
            scene.outdoors(landscape, TimeOfDay::Day, false, false, false);
            assert!(scene.0.iter().all(|pixel| pixel[3] == 255), "{map}");
            let visible: Vec<_> = scene
                .0
                .as_chunks::<{ WIDTH as usize }>()
                .0
                .iter()
                .enumerate()
                .flat_map(|(y, row)| match y {
                    0..32 => &row[152..],
                    32..48 => &row[..96],
                    _ => &row[64..72],
                })
                .copied()
                .collect();
            for (other, pixels) in &views {
                assert_eq!(visible == *pixels, landscape == *other, "{map}");
            }
            views.push((landscape, visible));
        }
    }

    #[test]
    fn scenery_covers_the_full_lcd_and_keeps_footing_on_the_sprite_baselines() {
        let blank = || Scene::new(0);
        let mut indoor = blank();
        indoor.gym();
        let mut cave = blank();
        cave.cavern();
        for scene in [indoor, cave] {
            assert!(scene.0.iter().all(|pixel| pixel[3] == 255));
        }
        for shore in [
            Shore::Water,
            Shore::IceHole,
            Shore::Snow,
            Shore::Grass,
            Shore::Rock,
            Shore::Wheat,
        ] {
            let mut scene = blank();
            scene.outdoors(Landscape::Lake, TimeOfDay::Day, false, false, false);
            assert!(scene.0.iter().all(|pixel| pixel[3] == 255));
            for (x, y, radius, baseline) in [(124, 54, 36, 55), (40, 93, 54, 95)] {
                let index = (WIDTH * baseline + x) as usize;
                let water = scene.0[index];
                scene.foothold(x, y, radius, shore);
                assert_ne!(scene.0[index], water);
            }
        }
    }
}
