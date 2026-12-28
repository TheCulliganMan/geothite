//! Classic Minnesota battle scenery, in native LCD pixels. The two footholds
//! line up with the bottom edges of the 48 px back and 56 px front pictures.
mod atmosphere;
mod baptism;
mod duel;
mod geology;
mod halls;
mod lake;
mod shore;
mod skyline;
mod spotlight;
mod stage;

#[cfg(test)]
mod preview;
#[cfg(test)]
pub(super) use preview::{capture, ryan_portrait, with_portraits};

pub(super) use stage::animate;
use stage::{Setting, Stage};

use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::movement::MovementMode;
use crystal_runtime::RuntimeShellSnapshot;

use super::battle_panel::Panel;
use super::{cave_pixels, outdoor_weather_policy};

const WIDTH: i32 = 160;
const HEIGHT: i32 = 144;
type Ink = u32;

pub(super) fn render(snapshot: &RuntimeShellSnapshot) -> (Panel, Option<Stage>) {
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
    let setting = if baptism::venue(snapshot) {
        Setting::Porch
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
        let fishing = snapshot.battle.as_ref().is_some_and(|b| b.battle_type == "BATTLETYPE_FISH");
        outdoor_setting(name, environment, time, afloat, fishing)
    };
    let stage = Stage::new(snapshot, setting);
    let panel = Panel {
        width: WIDTH as usize,
        pixels: stage.still(),
    };
    (panel, snapshot.battle.as_ref().map(|_| stage))
}

/// Exterior battle scenes follow the same actual clock-derived climate as
/// the field. A map called Icefields is not permanent ice: Rainy River
/// melts every year. The permanent Voyageurs cavern and sacred Stillroot
/// retain their authored frost.
fn outdoor_setting(
    name: &str,
    environment: &str,
    time: &crystal_core::systems::time::TimeState,
    afloat: bool,
    fishing: bool,
) -> Setting {
    let weather = outdoor_weather_policy::sample(name, environment, time);
    let snowy = name.starts_with("MnVoyageursIce")
        || (name.contains("Icefields") && name != "MnRainyRiverIcefields")
        || name == "MnStillrootGrove"
        || outdoor_weather_policy::snow_cover(time);
    let landscape = Landscape::at(name);
    let shore = if snowy {
        Shore::Snow
    } else if landscape == Landscape::Prairie && !afloat && !fishing {
        Shore::Wheat
    } else if matches!(landscape, Landscape::Kettle | Landscape::Superior | Landscape::Harbor
        | Landscape::Marais | Landscape::Bluff) {
        Shore::Rock
    } else {
        Shore::Grass
    };
    Setting::Outdoor {
        landscape,
        period: time.time_of_day,
        sky: outdoor_weather_policy::sky(name, time),
        snowy,
        flakes: weather.snow >= 0.5,
        rain: weather.rain >= 0.5,
        near: if afloat { Shore::Water } else { shore },
        far: if afloat || fishing { Shore::Water } else { shore },
    }
}

#[cfg(test)]
#[test]
fn rainy_river_actual_clock_battle_ground_matches_thaw_and_winter() {
    use crystal_core::battle::damage::Weather;
    use crystal_core::systems::time::{GameDate, TimeState};
    let mut time = TimeState::default();
    let green = GameDate::new(2026, 7, 1);
    let cold = (1..=28).find_map(|day| {
        let date=GameDate::new(2026,1,day);
        time.update_server_datetime(date,12,0,0);
        outdoor_weather_policy::snow_cover(&time).then_some(date)
    }).expect("actual winter front");
    for hour in [12,22] {
        let mut rendered = Vec::new();
        for date in [green,cold] {
            time.update_server_datetime(date,hour,0,0);
            let expected = outdoor_weather_policy::snow_cover(&time);
            assert_eq!(expected,date==cold,"native RTC preview");
            for (afloat,fishing) in [(false,false),(false,true),(true,false)] {
                let setting=outdoor_setting("MnRainyRiverIcefields","ROUTE",&time,afloat,fishing);
                let Setting::Outdoor {snowy,near,far,..} = &setting else {panic!("outdoor lake")};
                assert_eq!(*snowy,expected);
                let land=if expected { Shore::Snow } else { Shore::Grass };
                assert!(*near==if afloat {Shore::Water}else{land});
                assert!(*far==if fishing || afloat {Shore::Water}else{land});
                let mut scene=Scene::new(0);
                setting.draw(&mut scene,false,Weather::None);
                if !afloat && !fishing {rendered.push(scene.0);}
            }
            for map in ["MnStillrootGrove","MnVoyageursIceB1F"] {
                assert!(matches!(outdoor_setting(map,"FOREST",&time,false,false),
                    Setting::Outdoor{snowy:true,near:Shore::Snow,far:Shore::Snow,..}));
            }
        }
        assert_ne!(rendered[0],rendered[1],"native painted backdrop changes with the real season");
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shore {
    Grass,
    Snow,
    Water,
    Rock,
    Wheat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Landscape {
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
            ("MnSplitRock" | "MnMaraisCedarApproach", _) | (_, Some("MnR11")) => Self::Superior,
            ("MnStillrootGrove", _)
            | ("MnEly" | "MnPreservePineEntry" | "MnBemidjiNorthwoods" | "MnTallTaleTrail", _)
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
        s.outdoors(landscape, time, kind == "ICE", kind == "WATER");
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
    fn span(&mut self, x: i32, y: i32, width: i32, ink: Ink) {
        if !(0..HEIGHT).contains(&y) || width <= 0 {
            return;
        }
        let start = y * WIDTH + x.clamp(0, WIDTH);
        let end = y * WIDTH + (x + width).clamp(0, WIDTH);
        let [_, r, g, b] = ink.to_be_bytes();
        self.0[start as usize..end as usize].fill([r, g, b, 255]);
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

    fn pine(&mut self, x: i32, base: i32, height: i32, ink: Ink) {
        for i in 0..height {
            let radius = ((i + i % 5) / 5).min(i / 2);
            self.span(x - radius, base - height + i, 2 * radius + 1, ink);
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

    fn outdoors(&mut self, landscape: Landscape, period: TimeOfDay, snowy: bool, water: bool) {
        let light = self.sky(period, snowy);

        if landscape == Landscape::Prairie && !water && !snowy {
            self.prairie();
            return;
        }
        self.lake(light);
        if snowy && !water {
            for (x, y, radius) in [(24, 49, 42), (111, 58, 34), (77, 72, 29), (6, 77, 22)] {
                self.oval(x, y + 2, radius, 4, 0x70a1bd);
                self.oval(x, y, radius, 4, 0xd6eef0);
                self.span(x - radius + 3, y, radius / 2, 0xffffff);
            }
        }
        match landscape {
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
        for x in 0..WIDTH {
            if x % 4 == 0 {
                self.span(x, 34, 1, 0x465d75);
            }
            let dx = x % 28 - 14;
            let height = (144 - dx * dx).max(0).isqrt();
            for y in 37..53 - height {
                self.span(x, y, 1, if y >= 50 - height { 0x5b5a67 } else { 0xbc8366 });
            }
            if x % 28 == 0 {
                self.span(x - 4, 53, 9, 0x577c87);
            }
        }
    }

    fn lighthouse(&mut self, light: Ink) {
        // At the far right the lantern stays visible above a full front sprite.
        for y in 22..45 {
            let x = 143 - (y - 22) / 3;
            self.span(x, y, WIDTH - x, if y < 25 { 0x829c75 } else { 0x606776 });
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
        for x in (0..WIDTH).step_by(6) {
            self.pine(x, 46, 14 + (x * 7) % 17, 0x447d74);
        }
        for y in 46..HEIGHT {
            self.span(0, y, 54 - (y - 46) / 2 + y * 7 % 11, shade);
            self.span(95 - (y - 46), y, 21 + y * 3 % 7, light);
            self.span((y * 43) % WIDTH, y, 3 + y % 5, light);
        }
        for (x, base) in [(4, 73), (20, 54), (63, 49), (154, 51)] {
            for y in 0..base {
                let bend = (base - y) / 16;
                self.span(x + bend, y, 5, 0x537476);
                self.span(x + bend, y, if y % 11 < 2 { 1 } else { 3 }, 0xe8e1be);
            }
            self.pine(x + 5, base + 2, 16, 0x366b62);
        }
    }

    fn prairie(&mut self) {
        self.band(38, HEIGHT - 38, 0xe4bb63);
        for x in 0..WIDTH {
            let ridge = 29 + (x % 91 - 45).abs() / 6;
            for y in ridge..44 {
                self.span(x, y, 1, if y < ridge + 3 { 0x98ad79 } else { 0xf8df86 });
            }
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
        for y in 44..50 {
            self.span(70, y, 6, 0x794c43);
        }
        for y in 50..HEIGHT {
            let road = 64 - (y - 50) + (y % 24 - 12).abs();
            self.span(road, y, 6 + (y - 50) / 2, 0xffe6ac);
            for i in 0..4 {
                let x = (y * y + i * 37 + i * y) % WIDTH;
                self.span(x, y, 5, 0xf6db7e);
                self.span(x + 2, y - 1, 2, 0xbc914e);
            }
        }
    }

    fn gym(&mut self) {
        self.band(0, 39, 0x353a58);
        for y in 3..36 {
            for x in (0..WIDTH).step_by(20) {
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
            for plank in -5..=5 {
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
        for x in (0..WIDTH).step_by(13) {
            for y in 0..42 {
                let w = (y + x % 17) / 6;
                self.span(x - w, y, w * 2, 0x526685);
                self.span(x - w, y, w / 2, 0x7492a3);
                if y < 10 + x % 23 {
                    self.span(x, y, (10 + x % 23 - y) / 2, 0x263856);
                }
            }
        }
        for (x, y, r) in [(124, 54, 36), (40, 93, 54)] {
            self.bank(x, y, r, Shore::Rock, [0x263856, 0x526685, 0x93aaba, 0xdffcef]);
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
    fn regional_landmarks_differ_in_the_visible_gap_between_hud_and_battlers() {
        let mut views = Vec::new();
        for (map, landscape) in [
            ("MnDevilsKettle", Landscape::Kettle),
            ("MnMinneapolis", Landscape::TwinCities),
            ("MnR04C00R00", Landscape::TwinCities),
            ("MnR16C01R00", Landscape::Prairie),
            ("MnR06C00R01", Landscape::Pines),
            ("MnR11C00R01", Landscape::Superior),
            ("MnLeechLake", Landscape::Lake),
        ] {
            assert_eq!(Landscape::at(map), landscape);
            let mut scene = Scene::new(0);
            scene.outdoors(landscape, TimeOfDay::Day, false, false);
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
            Shore::Snow,
            Shore::Grass,
            Shore::Rock,
            Shore::Wheat,
        ] {
            let mut scene = blank();
            scene.outdoors(Landscape::Lake, TimeOfDay::Day, false, false);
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
