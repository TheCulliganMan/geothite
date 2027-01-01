//! Northstar streets. Draw in building-local pixels, including the four-tile
//! scroll margin. The same Sprite is sampled on either side of a connection.

use super::nightlife::Fixtures;
use super::plots::{Kind, Plot, facade_seed};

mod backdrop;
mod boundary_center;
mod boundary_cabin;
mod capitol;
mod courts;
mod details;
mod detroit_gate;
mod downtown;
mod duluth;
mod fair;
mod fair_gate;
mod fronts;
mod gardens;
mod homes;
mod hospital;
mod industrial_sites;
mod landmarks;
mod league;
mod light;
mod manor;
mod mankato;
mod marais;
mod minneapolis;
mod medtech;
mod north_city;
mod soudan;
mod neighborhood_homes;
mod roofs;
mod sawtooth;
mod scenery;
mod services;
mod shore_gate;
mod signs;
mod south_bank;
mod st_cloud;
mod st_paul;
mod storefronts;
mod streets;
mod trades;
mod waterfront;
mod workshops;
mod world_south;

type Ink = u32;
type Ramp = [Ink; 5];

const CLEAR: Ink = 0;
const LINE: Ink = 0x282137;
const BEAM: Ink = 0x563346;
const BRASS: Ink = 0xe59741;
const GOLD: Ink = 0xffcf60;
const LIGHT: Ink = 0xfff4c4;
const SNOW: Ink = 0xf6fffb;
const ICE: Ink = 0xa1d6eb;
const PINE: Ramp = [0x16304a, 0x1e5059, 0x258779, 0x4fbc94, 0x95e3af];
const LAKE: Ramp = [0x282750, 0x324686, 0x366fbe, 0x47a8e3, 0x97e5f5];
const BERRY: Ramp = [0x4b1c3a, 0x942745, 0xdd3d48, 0xf97556, 0xffaf70];
const PLUM: Ramp = [0x2c1f48, 0x59336f, 0x965293, 0xc47dad, 0xffbdba];
const SLATE: Ramp = [0x21253c, 0x364462, 0x4f6784, 0x7093a7, 0xbcd8cf];
const COPPER: Ramp = [0x202b46, 0x24516c, 0x248195, 0x41b9b3, 0x9ce7cb];
const CLAY: Ramp = [0x48243b, 0x8e3940, 0xc45a39, 0xe68842, 0xffc568];
const CEDAR: Ramp = [0x48273a, 0x864236, 0xb9673d, 0xdf9651, 0xffca76];
const IVORY: Ramp = [0x503549, 0xa16557, 0xdaa66b, 0xf7d997, 0xfff4c9];
const STONE: Ramp = [0x353047, 0x68617b, 0xb19b9c, 0xe1c8aa, 0xffedcb];
const BRICK: Ramp = [0x46283b, 0x804044, 0xaf5445, 0xd47856, 0xf1aa6e];

/// Luminous glass and lamps retain their warm highlights under blue night light.
const LIT: Ink = 1 << 24;
// Scenery already sampled in the map's nighttime palette. Unlike glass
// and lamps, this should never become a source of light.
const AMBIENT: Ink = 1 << 25;

// The upper six bits carry relief only until the sprite is lit.
// Values are in pixels towards the viewer. The street is at zero.
// Sampled paving keeps the map palette under the building's cast shadow.
const PAVING: Ink = AMBIENT | (1 << 26);
const WALL: Ink = 3 << 26;
const TRIM: Ink = 5 << 26;
const EAVE: Ink = 8 << 26;
const PORCH: Ink = 10 << 26;

struct Sprite {
    depth: Ink,
    w: i32,
    h: i32,
    door: i32,
    kind: Kind,
    double: bool,
    seed: usize,
    snow: bool,
    night: bool,
    roof: Ramp,
    wall: Ramp,
    pixels: Vec<Ink>,
    fixtures: Fixtures,
}

#[cfg(test)]
pub(super) fn draw(plot: Plot, time: &str) -> Vec<[u8; 3]> {
    render(plot, time, marais::front(plot), true, None).0
}

pub(super) fn on_street(
    plot: Plot,
    time: &str,
    street: &super::Street<'_>,
) -> (Vec<[u8; 3]>, Fixtures) {
    render(plot, time, marais::front(plot), true, Some(street))
}

#[cfg(feature = "voxel-view")]
pub(super) fn waterfront(plot: Plot, time: &str) -> Option<Vec<[u8; 3]>> {
    let front = marais::front(plot)?;
    Some(render(plot, time, Some(front), false, None).0)
}

fn render(
    plot: Plot,
    time: &str,
    front: Option<marais::Front>,
    fixtures: bool,
    street: Option<&super::Street<'_>>,
) -> (Vec<[u8; 3]>, Fixtures) {
    use Kind::*;
    let w = plot.width * 8;
    let h = plot.full_height;
    let seed = plot.seed;
    let night = time.eq_ignore_ascii_case("nite") || time.eq_ignore_ascii_case("night");
    let morning = time.eq_ignore_ascii_case("morn") || time.eq_ignore_ascii_case("morning");
    let (mut roof, mut wall) = match plot.kind {
        SugarLoaf | Headframe | GiantWheel | LiftBridge | Counterweight | WaterTower => {
            (SLATE, STONE)
        }
        OreCarrier => (SLATE, BERRY),
        Manor => (PLUM, STONE),
        FlourMill | ClockTower => (COPPER, BRICK),
        LogSled | WindPump => (BERRY, CEDAR),
        Paddock | Tent => (CLAY, IVORY),
        PressureRidge | Crossing => (LAKE, STONE),
        Granite | Portage | FallenCedar | ParkGate | ShoreGate | HeadwatersPost => (PINE, CEDAR),
        Clinic | Hospital => (BERRY, IVORY),
        Market => (LAKE, IVORY),
        Arena => ([PLUM, LAKE, PINE, BERRY][seed % 4], STONE),
        Station => (COPPER, [BRICK, IVORY][seed % 2]),
        Civic | CapitolMall | LeagueSteps | PrairieGate => (COPPER, STONE),
        FairEntrance | FairReturn | FairDirectory => (LAKE, IVORY),
        Fair => ([BERRY, COPPER, PLUM, CLAY][seed % 4], IVORY),
        Pavilion => ([BERRY, PLUM, PINE, LAKE][(w / 32) as usize % 4], IVORY),
        Stall => ([PINE, BERRY, PLUM, LAKE, CLAY][seed % 5], CEDAR),
        Mothlight => (SLATE, CEDAR),
        Beacon => (BERRY, STONE),
        Barn | NelsonFarm => (SLATE, BERRY),
        Lodge => ([PINE, CLAY, SLATE][seed % 3], CEDAR),
        Harbor => (LAKE, [IVORY, CEDAR][seed % 2]),
        Books => (PINE, BRICK),
        Inn => (PLUM, IVORY),
        Bakery => ([BERRY, CLAY, PLUM][seed % 3], IVORY),
        Glasshouse => (COPPER, PINE),
        Shop => (
            [PINE, LAKE, CLAY, BERRY][seed % 4],
            [BRICK, IVORY][seed / 4 % 2],
        ),
        Hall => (
            [SLATE, COPPER, PINE][seed % 3],
            [BRICK, STONE, BRICK][seed / 3 % 3],
        ),
        House => (
            [PINE, CLAY, SLATE, PLUM, COPPER, BERRY, LAKE][seed % 7],
            [IVORY, CEDAR, STONE, BRICK, IVORY][seed / 7 % 5],
        ),
    };
    if let Some(street) = street {
        scenery::district(&street.map.map_name, plot, &mut roof, &mut wall);
    }
    let mut sprite = Sprite {
        depth: 0,
        w,
        h,
        door: plot.door,
        kind: plot.kind,
        double: plot.double,
        seed,
        night,
        snow: plot.snow,
        roof,
        wall,
        pixels: vec![CLEAR; (w * h) as usize],
        fixtures: Fixtures::default(),
    };
    // Joined elevations and open vendor stalls carry their own background.
    // Every other classic facade leaves gaps for the surrounding ground.
    let edges = street
        .filter(|_| plot.kind == Beacon || (plot.kind != Stall && plot.height * 8 == h))
        .map(|street| street.edges(plot))
        .unwrap_or_default();
    if plot.replaces_forest()
        && street.is_some_and(|s| s.map.map_name.starts_with("MnBoundary"))
    {
        sprite.pine_clearing(plot, edges.is_empty());
    } else if edges.is_empty() {
        sprite.street();
    }
    let detroit_gate=detroit_gate::applies(plot,street);
    let cabin = (plot.x, plot.y, w, h, plot.door) == (12, 10, 64, 48, 24)
        && street.is_some_and(|s| s.map.map_name == "MnBoundarySafariC01R01");
    let sawtooth = (w, h, plot.door) == (64, 48, 24) && sprite.is_site("MN_RYANS_HOUSE");
    if sawtooth {
        sprite.sawtooth_cabin();
    } else if cabin {
        sprite.boundary_cabin();
    } else if detroit_gate {
        sprite.detroit_underpass();
    } else if plot.kind == PrairieGate {
        sprite.prairie_entrance();
    } else if matches!(
        plot.kind,
        SugarLoaf
            | Headframe
            | GiantWheel
            | LiftBridge
            | Counterweight
            | OreCarrier
            | FlourMill
            | WaterTower
            | ClockTower
            | NelsonFarm
            | LogSled
            | WindPump
            | Paddock
            | Granite
            | Portage
            | Tent
            | FallenCedar
            | PressureRidge
            | Crossing
            | HeadwatersPost
    ) {
        sprite.scenery(plot, street, morning);
    } else if plot.kind == Hospital {
        sprite.hospital();
    } else if sprite.south_district() {
        // Purpose-built southern civic elevations.
    } else if sprite.is_site("MN_MINNEAPOLIS_PULSE_LAB") || sprite.is_site("MN_MINNEAPOLIS_DEVICE_WORKS") {
        sprite.medtech();
    } else if sprite.north_city() {
        // Unique public north-country landmark fronts use their exact live door.
    } else if plot.kind == Manor {
        sprite.manor();
    } else if sprite.is_site("MnR01Farmhouse") && (w, h) == (64, 64) {
        sprite.josies_porch();
        sprite.forecourt();
    } else if sprite.court_front() {
        sprite.forecourt();
    } else if sprite.is_site("MN_MINNEAPOLIS_SODA_WORKS")
        || sprite.is_site("MN_MINNEAPOLIS_LAMP_REPAIR")
    {
        sprite.mill_row();
        sprite.forecourt();
    } else if sprite.is_site("MN_DULUTH_RIGGING_LOFT") {
        sprite.rigging_loft();
        sprite.forecourt();
    } else if plot.kind == LeagueSteps {
        sprite.league_steps();
    } else if plot.double
        && (w, h, plot.door) == (192, 128, 96)
        && sprite.is_site("MN_BOUNDARY_VISITOR_CENTER")
    {
        sprite.boundary_center();
    } else if plot.kind == Arena
        && plot.double
        && (w, h) == (128, 96)
        && sprite.is_site("MN_LEAGUE_LOBBY")
    {
        sprite.league();
    } else if plot.kind == CapitolMall {
        sprite.capitol_mall();
    } else if matches!(plot.kind, FairEntrance | FairReturn | FairDirectory) {
        sprite.fair_gate();
    } else if plot.kind == ParkGate {
        sprite.park_gate(plot.x == 0);
    } else if plot.kind == ShoreGate {
        sprite.shore_gate();
    } else if let Some(front) = front {
        front.paint(&mut sprite, fixtures);
    } else if plot.kind == Stall {
        // A stand has no door destination. The counter's address identifies its wares.
        sprite.depth = EAVE;
        sprite.stand(plot.x / 2, plot.y / 2);
    } else {
        sprite.depth = EAVE;
        let city = street.is_some_and(|s| s.map.map_name == "MnMinneapolis");
        if city {
            sprite.service_yard();
        }
        let saint_paul = street.is_some_and(|s| s.map.map_name == "MnStPaul");
        let saint_cloud = street.is_some_and(|s| s.map.map_name == "MnStCloud");
        let neighborhood = plot.kind == House
            && street.is_some_and(|s| matches!(s.map.map_name.as_str(), "MnWinona" | "MnRochester"));
        if !(city && sprite.city_block())
            && !(street.is_some_and(|s| s.map.map_name == "MnDuluth") && sprite.duluth_home())
            && !(saint_paul && (sprite.st_paul() || sprite.south_bank()))
            && !(street.is_some_and(|s| s.map.map_name == "MnMankato") && sprite.mankato())
            && !(saint_cloud && sprite.st_cloud())
            && !(neighborhood && sprite.neighborhood_home())
            && !sprite.service()
            && !sprite.landmark()
        {
            sprite.neighborhood();
        }
        if city {
            sprite.neighborhood_posters();
        }
        sprite.forecourt();
    }
    if street.is_some()
        && !detroit_gate
        && !cabin
        && !sawtooth
        && plot.height * 8 == h
        && !matches!(plot.kind, Beacon | OreCarrier | Manor | Tent | Hospital)
        && (plot.door >= 0 || matches!(plot.kind, Pavilion | House | Lodge | Hall))
    {
        sprite.wall_plantings(plot);
    }
    if sprite.is_site("MN_MINNEAPOLIS_MILL_POKECENTER_1F") {
        sprite.berry_bins();
    }
    // Sample the actual drawing before paving the spaces between walls.
    // Existing road, sand and water colors are at relief zero or one.
    if plot.overhead(0) {
        sprite.fixtures.silhouette = sprite.pixels.iter().map(|ink| *ink >> 26 >= 3).collect();
    }
    if !edges.is_empty() {
        sprite.paving(&edges);
    }
    sprite.fixtures.mask_glass(w, &sprite.pixels, LIT);
    let mut pixels = sprite.finish(
        morning,
        (plot.crop * w) as usize,
        (plot.height * 8 * w) as usize,
    );
    if street.is_some() && plot.door >= 0 && plot.height * 8 == h {
        sprite.fixtures.pavement = super::shadows::project(
            plot,
            &sprite.pixels,
            &mut pixels,
            &sprite.fixtures,
            night,
            morning,
        );
    }
    (pixels, sprite.fixtures)
}

impl Sprite {
    fn is_site(&self, destination: &str) -> bool {
        self.seed == facade_seed(destination)
    }

    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.pixels[(y * self.w + x) as usize] = ink | self.depth;
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let start = x.max(0);
        let end = (x + w).min(self.w);
        if start >= end {
            return;
        }
        for row in y.max(0)..(y + h).min(self.h) {
            let i = row * self.w;
            self.pixels[(i + start) as usize..(i + end) as usize].fill(ink | self.depth);
        }
    }

    fn courses(&mut self, x: i32, y: i32, w: i32, inks: &[Ink]) {
        for (i, &ink) in inks.iter().enumerate() {
            self.rect(x, y + i as i32, w, 1, ink);
        }
    }

    fn street(&mut self) {
        let (ground, shadow, pebble) = match (self.night, self.snow) {
            (true, snow) => (
                (if snow { 0x8473e3 } else { 0x7b73c6 }) | AMBIENT,
                0x849697,
                0x5a5a9c | AMBIENT,
            ),
            (false, true) => (0xefffff, 0x8ba6cd, 0xcee7ef),
            (false, false) => (0xdeffde, 0x849697, 0xadadad),
        };
        self.rect(0, 0, self.w, self.h, ground);
        for y in 0..self.h {
            for x in 0..self.w {
                if matches!(
                    (x % 8, y % 8),
                    (1 | 7, 1) | (4, 2) | (0, 4) | (7, 5) | (1, 7)
                ) {
                    self.dot(x, y, pebble);
                }
            }
        }
        self.rect(3, self.h - 6, self.w - 3, 6, shadow);
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Plot, draw};

    #[test]
    fn exact_theatre_coping_and_canopy_keep_vertical_keys_and_brass() {
        use super::{Sprite, Fixtures, facade_seed, CLEAR, SLATE, STONE, SNOW, ICE, LIT};
        for (target,door) in [
            ("MN_MINNEAPOLIS_MUSIC_ROOM",88),
            ("MN_SPX_SUMMIT_EXHIBITION_CLUB",40),
        ] {
            for night in [false,true] {
                let (w,h)=(128,96);
                let draw=|snow|{
                    let mut spr=Sprite{depth:0,w,h,door,kind:Kind::Hall,double:false,
                        seed:facade_seed(target),night,snow,roof:SLATE,wall:STONE,
                        pixels:vec![CLEAR;(w*h) as usize],fixtures:Fixtures::default()};
                    assert!(spr.downtown(30));
                    spr.pixels
                };
                let clear=draw(false);let snow=draw(true);
                let c=w/2;let bottom=h-30;let mut ledges=0;
                for dx in -42i32..=42 {
                    let top=1+(dx.abs()+4)/10*5;
                    let i=((top+1)*w+c+dx)as usize;
                    if clear[i]!=snow[i] && matches!(snow[i]&0xffffff,SNOW|ICE){ledges+=1;}
                }
                assert!(ledges>=45,"{target} only {ledges} authentic exposed coping pixels");
                for dx in -47i32..47{
                    let top=bottom-6+(dx.abs()-39).max(0)/2;
                    let i=((top+1)*w+c+dx)as usize;
                    assert_ne!(clear[i],snow[i]);
                    assert!(matches!(snow[i]&0xffffff,SNOW|ICE));
                    // Keys, colored vertical enamel and lamps are exactly
                    // the same, from the panel beneath the snow through foot.
                    for y in top+2..top+10 {
                        let i=(y*w+c+dx)as usize;assert_eq!(clear[i],snow[i]);
                    }
                }
                for i in 0..clear.len(){
                    if clear[i]&LIT!=0{assert_eq!(clear[i],snow[i]);}
                }
            }
        }
    }

    #[test]
    fn named_observatory_domes_collect_powder_without_burying_the_optics() {
        use super::{Sprite, Fixtures, facade_seed, CLEAR, SLATE, STONE, SNOW, ICE, LIT};
        for (target,w,h,door) in [
            ("MN_DULUTH_X_WEATHERSTUDY_1F",96,96,40),
            ("MN_SPX_SOUTH_LANDING_SURVEY",128,96,40),
        ] {
            for night in [false,true] {
                let eave=30;
                let draw=|snow|{
                    let mut spr=Sprite {depth:0,w,h,door,kind:Kind::Hall,double:false,
                        seed:facade_seed(target),night,snow,roof:SLATE,wall:STONE,
                        pixels:vec![CLEAR;(w*h) as usize],fixtures:Fixtures::default()};
                    assert!(spr.downtown(eave));
                    spr.pixels
                };
                let a=draw(false);let b=draw(true);
                let c=if target.starts_with("MN_DULUTH"){w/2}else{w-36};
                let mut cap=0;
                for dx in -23i32..=23 {
                    let top=eave-2-(26*26-dx*dx).isqrt()*9/10;
                    for y in top+1..eave-3 {
                        let i=(y*w+c+dx)as usize;
                        if a[i]!=b[i] && matches!(b[i]&0xffffff,SNOW|ICE){cap+=1;}
                    }
                }
                assert!(cap>55,"{target} only {cap} exposed dome cap pixels");
                let y=eave-10;
                let slit=(y*w+c+1)as usize;
                assert_eq!(a[slit],b[slit],"optical slit changed");
                // The objective and illuminated glazing remain exactly coloured.
                for i in 0..a.len() {
                    if a[i]&LIT!=0 { assert_eq!(a[i],b[i],"{target} light changed"); }
                }
                // The existing five windows each have an exposed eleven-pixel
                // sill. Their winter ICE ink (not dome powder) is intentional.
                // All the remaining lower facade, including glass, stays exact.
                let mut sills = 0;
                for y in eave+5..h {
                    for x in 0..w {
                        let i = (y*w+x) as usize;
                        if y == eave+5+19 && (c-27..=c+27).contains(&x) {
                            assert_eq!(a[i], super::TRIM|super::LIGHT, "{target} clear sill {x},{y}");
                            assert_eq!(b[i], super::TRIM|ICE, "{target} snowy sill {x},{y}");
                            sills += 1;
                        } else {
                            assert_eq!(a[i], b[i], "{target} lower facade {x},{y}");
                        }
                    }
                }
                assert_eq!(sills, 55);
            }
        }
    }

    #[test]
    fn st_paul_authentic_curved_roofs_and_stepped_coping_hold_snow() {
        use super::{Sprite, Fixtures, facade_seed, CLEAR, SLATE, STONE, SNOW, ICE};
        for (target, w, h, door, kind) in [
            ("MN_SPX_BOAT_COOP", 64, 32, 24, Kind::Shop),
            ("MN_SPX_FREIGHT_OFFICE", 128, 96, 64, Kind::Hall),
            ("MN_SPX_WESTSIDE_COMMUNITY", 160, 96, 64, Kind::Hall),
        ] {
            for night in [false, true] {
                let draw = |snow| {
                    let mut spr = Sprite {
                        depth: 0, w, h, door, kind, double: false,
                        seed: facade_seed(target), night, snow,
                        roof: SLATE, wall: STONE, pixels: vec![CLEAR; (w*h) as usize],
                        fixtures: Fixtures::default(),
                    };
                    assert!(spr.st_paul() || spr.south_bank());
                    spr.pixels
                };
                let clear = draw(false);
                let snow = draw(true);
                let upper = (w * 24) as usize;
                let count = (0..upper).filter(|&i| {
                    clear[i] != snow[i] && matches!(snow[i] & 0xffffff, SNOW | ICE)
                }).count();
                assert!(count > 25, "{target} {night} only {count} roof pixels");
                // No change to actual door's bottom course.
                let row = ((h-2)*w + door) as usize;
                assert_eq!(&clear[row-2..row+2], &snow[row-2..row+2], "{target}");
            }
        }
    }

    #[test]
    fn booth_art_follows_the_vendor_even_when_two_stands_share_a_seed() {
        let booth = Plot {
            rear_inset: 0,
            kind: Kind::Stall,
            width: 8,
            height: 4,
            x: 64,
            y: 48,
            seed: 12,
            door: -1,
            double: false,
            snow: false,
            full_height: 32,
            crop: 0,
        };
        let other = Plot {
            x: 12,
            y: 76,
            ..booth
        };
        for time in ["day", "nite"] {
            let a = draw(booth, time);
            let b = draw(other, time);
            assert_ne!(a, b);
            for row in 0..16 {
                let opening = row * 64 + 16..row * 64 + 48;
                assert_eq!(a[opening.clone()], b[opening]);
            }
        }
    }

    #[test]
    fn illuminated_threshold_follows_the_door_on_both_sides_of_the_street() {
        for (kind, door) in [(Kind::House, 24), (Kind::Shop, 40), (Kind::Books, 56)] {
            let plot = Plot {
                rear_inset: 0,
                kind,
                width: 12,
                height: 8,
                x: 0,
                y: 0,
                seed: 2,
                door,
                double: false,
                snow: false,
                full_height: 64,
                crop: 0,
            };
            let night = draw(plot, "nite");
            let center = 62 * 96 + door as usize;
            assert!(
                night[center - 2..center + 2]
                    .iter()
                    .all(|&pixel| pixel == [255, 207, 96])
            );
            assert_ne!(night[center + 2], night[center]);
            assert_ne!(night[center - 3], night[center]);
        }
    }

    #[test]
    fn both_map_joins_match_the_complete_elevation_in_every_light() {
        for (kind, width, height, cut) in [(Kind::Beacon, 8, 20, 12), (Kind::Lodge, 12, 12, 8)] {
            let whole = Plot {
                rear_inset: 0,
                kind,
                width,
                height,
                x: 0,
                y: 0,
                seed: 0,
                door: 24,
                double: false,
                snow: kind == Kind::Lodge,
                full_height: height * 8,
                crop: 0,
            };
            let north = Plot {
                height: cut,
                ..whole
            };
            let south = Plot {
                height: height - cut,
                crop: cut * 8,
                ..whole
            };
            for time in ["day", "morn", "nite"] {
                let mut pixels = draw(north, time);
                pixels.extend(draw(south, time));
                assert_eq!(pixels.len(), (width * height * 64) as usize);
                assert_eq!(pixels, draw(whole, time));
            }
            if kind == Kind::Beacon {
                let split = draw(whole, "day");
                let harbor = draw(Plot { seed: 1, ..whole }, "day");
                assert_ne!(split, harbor);
                assert!(!split.contains(&[8, 33, 255]));
                assert!(!harbor.contains(&[8, 33, 255]));
            }
            assert_ne!(draw(whole, "day"), draw(whole, "nite"));
            assert_eq!(draw(whole, "NITE"), draw(whole, "nite"));
        }
    }

    #[test]
    fn shore_gate_snow_preserves_side_warp_rugs_and_counter() {
        let clear=Plot{rear_inset:0,kind:Kind::ShoreGate,width:8,height:4,x:18,y:12,seed:0,door:-1,double:false,snow:false,full_height:64,crop:0};
        let snow=Plot{snow:true,..clear};
        for time in ["day","nite"] {let (a,b)=(draw(clear,time),draw(snow,time));
            assert_eq!(a.len(),128*64);assert_eq!(b.len(),a.len());
            for (x,y) in [(64,8),(8,40),(119,48)] {assert_ne!(a[y*128+x],b[y*128+x]);}
            for (x,y) in [(21,39),(106,55),(50,38),(67,47)] {assert_eq!(a[y*128+x],b[y*128+x]);}
        }
    }

    #[test]
    fn lighthouse_native_roof_snow_keeps_lantern_and_join_exact() {
        for seed in [0,1] {
            let clear=Plot{rear_inset:0,kind:Kind::Beacon,width:8,height:20,x:0,y:0,seed,door:24,double:false,snow:false,full_height:160,crop:0};
            let snow=Plot{snow:true,..clear};
            for time in ["day","nite"]{
                let a=draw(clear,time);
                let b=draw(snow,time);
                let snow_ink=if time=="day"{[246,255,251]}else{[96,121,179]};
                for (x,y) in [(32,16),(24,119)]{
                    assert_ne!(a[y*64+x],b[y*64+x]);
                    assert_eq!(b[y*64+x],snow_ink);
                }
                // Signal window, identification band, and lower entrance
                // roof fascia keep their original ink in both weather states.
                for (x,y) in [(32,35),(32,80),(24,125)]{
                    assert_eq!(a[y*64+x],b[y*64+x]);
                }
                let north=Plot{height:12,..snow};
                let south=Plot{height:8,crop:96,..snow};
                let mut joined=draw(north,time);joined.extend(draw(south,time));
                assert_eq!(joined,b);
            }
        }
    }
}
