//! Whole roof volumes in building coordinates. The middle of each roof
//! supports its map's existing landmark, including on connected streets.

mod shakes;
mod streets;

use bevy::prelude::Vec3;

use super::{
    COPPER, CREAM, Civic, Clinic, Elevation, Facade, GOLD, Gym, Harbor, IRON, Market, Mill, OXIDE,
    Paint, SLATE, SPRUCE, STONE, Structure, SurfaceMeshData, Warehouse,
};
use crate::mesh::append_quad;

const BLUE: Paint = [0.039, 0.18, 0.31];
const GLASS: Paint = [0.08, 0.34, 0.45];
const SNOW: Paint = [0.83, 0.91, 0.98];

#[derive(Clone, Copy)]
enum Form {
    Pitch,
    Shakes,
    Hip { inset: f32, run: f32 },
    Mill { west: bool },
    Loft { bays: usize },
    Vault,
    Gambrel,
    Deco,
    Butterfly,
    Parapet { stone: Paint },
}

#[derive(Clone, Copy)]
pub(super) struct Roof {
    form: Form,
    metal: Paint,
    emblem: bool,
    relief: bool,
    trim: Paint,
    width: f32,
    depth: f32,
    eave: f32,
    rise: f32,
    st_paul_frost: bool,
    moorhead_frost: Option<bool>,
    mankato_frost: bool,
}

impl Roof {
    pub(super) fn new(site: Facade, street: Elevation, town: &str, door: [i32; 2]) -> Self {
        let snowy = street.snowy;
        let (_, trim, _) = site.style.finishes();
        let width = site.width as f32;
        let depth = site.height as f32;
        let (form, rise, metal, trim) = match site.style {
            Warehouse => (Form::Loft { bays: 2 }, 2.88, OXIDE, IRON),
            Civic if site.book_arcade(town) => (Form::Vault, 2.81, COPPER, GOLD),
            // Only the big working mills have headhouses. Shops, hotels
            // and reading rooms on the same sheet have their own sections.
            Mill if town == "MnMinneapolis" && site.height == 8 => {
                (Form::Parapet { stone: OXIDE }, 1.56, IRON, CREAM)
            }
            // The native downtown library has a tall rounded nave under
            // a pine-colored roof, not the South Market's flat parapet.
            Mill if town == "MnMinneapolis" && door == [66, 9] => {
                (Form::Vault, 3.55, if snowy { SNOW } else { SPRUCE }, CREAM)
            }
            Mill if town == "MnMinneapolis" && door == [62, 59] => {
                (Form::Parapet { stone: CREAM }, 2.35, COPPER, STONE)
            }
            Mill if town == "MnGrandRapids" => (Form::Gambrel, 3.48, SNOW, OXIDE),
            Mill if town != "MnDuluth" => {
                let west = site.door as f32 + 1. >= width / 2.;
                (
                    Form::Mill { west },
                    if width >= 16. { 2.65 } else { 1.98 },
                    IRON,
                    CREAM,
                )
            }
            Harbor if town == "MnDuluth" && site.width == 16 => (Form::Gambrel, 3.65, BLUE, CREAM),
            Harbor
                if town == "MnDuluth"
                    && matches!(door, [86, 9] | [116, 21] | [12, 77] | [90, 77]) =>
            {
                (Form::Parapet { stone: SLATE }, 1.78, IRON, GOLD)
            }
            Mill if town == "MnDuluth" && site.width == 16 => {
                (Form::Parapet { stone: OXIDE }, 1.86, SLATE, CREAM)
            }
            Mill | Harbor if town == "MnDuluth" => {
                // The long ore sheds have three separate nave roofs. The
                // narrower lofts carry a single ridge out to the quay.
                let bays = if width >= 20. { 3 } else { 1 };
                let metal = match door {
                    [8, 9] | [74, 19] | [18, 37] => OXIDE,
                    [46, 9] | [100, 9] => COPPER,
                    _ => BLUE,
                };
                (
                    Form::Loft { bays },
                    (width / bays as f32 * 0.32).clamp(2.8, 4.2),
                    metal,
                    STONE,
                )
            }
            Civic
                if town == "MnStPaul"
                    && matches!(door, [6, 23] | [48, 23] | [66, 11] | [38, 23]) =>
            {
                (Form::Vault, 3.38, COPPER, CREAM)
            }
            Civic
                if town == "MnStPaul"
                    && matches!(door, [50, 11] | [32, 39] | [60, 31] | [18, 61]) =>
            {
                (Form::Parapet { stone: CREAM }, 2.93, SPRUCE, STONE)
            }
            Civic if town == "MnStPaul" && site.width == 8 => (Form::Gambrel, 2.87, SPRUCE, CREAM),
            // Match the classic Music Room's stepped plum-and-brass
            // theatre silhouette rather than its neighbor's office roof.
            Civic if town == "MnMinneapolis" && door == [57, 9] => {
                (Form::Deco, 4.08, [0.29, 0.10, 0.21], GOLD)
            }
            Civic if town == "MnMinneapolis" && door == [73, 53] => {
                (Form::Butterfly, 1.44, SLATE, COPPER)
            }
            Civic if town == "MnMinneapolis" && matches!(door, [17, 51] | [53, 59]) => {
                (Form::Parapet { stone: CREAM }, 2.38, SPRUCE, GOLD)
            }
            Civic if street.capitol => (
                Form::Hip {
                    inset: 2.1,
                    run: 2.15,
                },
                1.64,
                COPPER,
                STONE,
            ),
            Civic if snowy => (
                Form::Hip {
                    inset: 2.2,
                    run: 3.5,
                },
                3.75,
                SNOW,
                SLATE,
            ),
            Civic => {
                let roof = if town == "MnStPaul" { COPPER } else { SLATE };
                (
                    Form::Hip {
                        inset: 1.46,
                        run: 1.72,
                    },
                    2.67,
                    roof,
                    CREAM,
                )
            }
            Gym if matches!(town, "MnStPaul" | "MnBemidji") => (
                Form::Hip {
                    inset: 1.78,
                    run: 2.36,
                },
                3.1,
                if snowy { SNOW } else { SPRUCE },
                GOLD,
            ),
            Gym if town == "MnRochester" => (Form::Butterfly, 2.13, STONE, SLATE),
            Gym if matches!(town, "MnBrainerd" | "MnDuluth") => (
                Form::Gambrel,
                3.92,
                if town == "MnBrainerd" { COPPER } else { BLUE },
                CREAM,
            ),
            Gym => {
                let metal = match town {
                    "MnMinneapolis" => OXIDE,
                    "MnMankato" => [0.44, 0.16, 0.078],
                    "MnStCloud" => SLATE,
                    _ => BLUE,
                };
                (Form::Vault, 3.18, metal, STONE)
            }
            // Winona's actual classic clinic has a red low metal roof, not
            // the generic green hip used by other small-town shops. Climate
            // changes the coating, never the roof pitch or peak.
            Clinic
                if town == "MnWinona"
                    && door == [17,7]
                    && (site.width, site.height, site.door, site.roof_rows) == (8,8,2,4) =>
            {
                let (inset,run,rise)=super::winona_clinic_roof_art::HIP;
                (Form::Hip{inset,run},rise,if snowy{SNOW}else{super::winona_clinic_roof_art::RED},trim)
            }
            Market | Clinic if matches!(town, "MnRochester" | "MnStCloud") => (
                Form::Butterfly,
                if site.style == Clinic { 1.56 } else { 1.18 },
                if snowy {
                    SNOW
                } else if site.style == Clinic {
                    OXIDE
                } else {
                    BLUE
                },
                trim,
            ),
            Clinic | Market if matches!(town, "MnMinneapolis" | "MnMoorhead" | "MnMankato") => (
                Form::Parapet {
                    stone: if town == "MnMoorhead" { CREAM } else { OXIDE },
                },
                if site.style == Clinic { 1.82 } else { 1.46 },
                trim,
                CREAM,
            ),
            Clinic | Market
                if matches!(
                    town,
                    "MnBemidji" | "MnEly" | "MnGrandRapids" | "MnInternationalFalls"
                ) =>
            {
                (
                    Form::Gambrel,
                    if matches!(town, "MnEly" | "MnGrandRapids") {
                        3.8
                    } else {
                        3.15
                    },
                    SNOW,
                    match town {
                        "MnEly" => SPRUCE,
                        "MnGrandRapids" => OXIDE,
                        "MnBemidji" => SLATE,
                        _ => IRON,
                    },
                )
            }
            Market
                if matches!(
                    town,
                    "MnBrainerd" | "MnDetroitLakes" | "MnDuluth" | "MnLeechLake"
                ) =>
            {
                (
                    Form::Gambrel,
                    3.13,
                    if town == "MnDuluth" { OXIDE } else { BLUE },
                    CREAM,
                )
            }
            Clinic | Market => {
                // Keep the full trade emblem on the south slope. The turn
                // to the side hips starts outside the painted middle bays.
                let market = site.style == Market;
                let (inset, run, rise, cap) = match town {
                    "MnStPaul" => (1.39, 1.65, 2.35, COPPER),
                    "MnDuluth" => (0.76, 3.54, 3.07, BLUE),
                    "MnBrainerd" | "MnLeechLake" | "MnDetroitLakes" => (1.81, 3.25, 2.19, BLUE),
                    _ if snowy => (1.05, 3.65, 3.46, SNOW),
                    _ => (1.23, 2.51, 2.21, SPRUCE),
                };
                let run = if market { run * 0.8 } else { run };
                let rise = if market { rise * 0.86 } else { rise };
                (Form::Hip { inset, run }, rise, cap, trim)
            }
            // These two cabin drawings have a painted cross gable. The
            // modeled loft already supplies it, so use continuous shakes
            // around its valley. Other timber sites can have roof signage.
            super::Timber if matches!(town, "MnBoundaryWaters" | "MnLeechLake") => {
                (Form::Shakes, street.rise, SPRUCE, SLATE)
            }
            _ => (Form::Pitch, street.rise, trim, trim),
        };
        Self {
            form,
            emblem: matches!(site.style, Clinic | Market)
                && super::shopfronts::roof_emblem(town, door),
            relief: super::winona_clinic::applies(town, site),
            metal,
            trim,
            width,
            depth,
            eave: street.wall + 0.2,
            rise,
            st_paul_frost: snowy && town == "MnStPaul"
                && matches!(door, [60, 39] | [18, 61] | [45, 61]),
            // Only these two source-owned Moorhead roof forms are proven.
            moorhead_frost: if snowy && town=="MnMoorhead" { match (site.style,door) {
                (Clinic,[17,7])=>Some(true),(Market,[25,11])=>Some(false),_=>None,
            }}else{None},
            // Real gym and runtime-authored campus hall share the exact
            // D6..D8/DB..DD 12x8 source plot. The center clinic has the
            // separate D9/DA/DE/DF 8x8 footprint.
            mankato_frost: snowy && town=="MnMankato"
                && matches!((site.style,door,site.width,site.height,site.door,site.roof_rows),
                    (Gym,[10,11]|[32,11],12,8,4,4)|(Clinic,[21,11],8,8,2,4)),
        }
    }

    pub(super) fn rise(self) -> f32 {
        self.rise
    }

    pub(super) fn cover(
        self,
        house: &mut Structure<'_>,
        site: Facade,
        street: Elevation,
        paint: &mut SurfaceMeshData,
    ) {
        match self.form {
            Form::Pitch | Form::Shakes => {
                self.slopes(house, site, street, paint, [0., self.depth / 2.])
            }
            Form::Hip { inset, run } => {
                self.slopes(house, site, street, paint, [inset, run]);
                self.deck(house, inset, run);
                if self.relief {
                    super::winona_clinic::standing_seams(
                        house,
                        self.width,
                        self.depth,
                        self.eave,
                        self.rise,
                        inset,
                        run,
                        street.snowy,
                    );
                }
                if site.style == Civic && !street.capitol {
                    let bays = (site.width / 4).max(2);
                    let step = (self.width - 2. * inset) / bays as f32;
                    for i in 0..bays {
                        let center = inset + (i as f32 + 0.5) * step;
                        house.dormer(
                            center,
                            run * 2.,
                            self.eave,
                            self.rise,
                            self.trim,
                            self.metal == SNOW,
                        );
                    }
                }
            }
            Form::Mill { west } => self.mill(house, west),
            Form::Loft { bays } => self.trusses(house, bays, false),
            Form::Vault => {
                self.trusses(house, 1, true);
                if site.style == Gym {
                    // A flat ridge beam bears both feet of the arena sign.
                    house.block(
                        [self.width * 0.24, self.width * 0.76],
                        [self.eave + self.rise * 0.57, self.eave + self.rise],
                        [self.depth * 0.5 - 0.49, self.depth * 0.5 + 0.49],
                        IRON,
                    );
                }
            }
            Form::Deco => self.deco(house, street.snowy),
            Form::Parapet { stone } => {
                self.parapet(house, stone);
                self.end_sign(house, site, paint);
            }
            Form::Gambrel | Form::Butterfly => {
                self.hall(house, matches!(self.form, Form::Butterfly));
                self.end_sign(house, site, paint);
            }
        }
    }

    // Texture both principal faces directly from the matched site. The rear
    // samples only the shingle course, never a second sign or doorway.
    fn slopes(
        self,
        house: &mut Structure<'_>,
        site: Facade,
        street: Elevation,
        paint: &mut SurfaceMeshData,
        [inset, run]: [f32; 2],
    ) {
        let grid = house.grid;
        let (u0, _, v0, _) = grid.uv(site.left, site.top);
        let (_, u1, _, _) = grid.uv(site.left + site.width - 1, site.top);
        let w = self.width;
        let h = self.eave;
        let peak = h + self.rise;
        for rear in [false, true] {
            if matches!(self.form, Form::Shakes) {
                self.shakes(house, rear);
                continue;
            }
            let rows = if rear {
                site.roof_rows.min(2)
            } else {
                site.roof_rows
            };
            let fold = (site.top + rows) as f32 / grid.height as f32;
            let d = if rear { self.depth } else { 0. };
            let z = if rear { d - run } else { run };
            let mut points = [
                [w, h, d],
                [w - inset, peak, z],
                [inset, peak, z],
                [0., h, d],
            ];
            let mut uv = [[u1, fold], [u1, v0], [u0, v0], [u0, fold]];
            // Full-height cottages have lawn in the outer corners of
            // their top course. Use the uninterrupted shingle field.
            if !rear && site.style == super::Timber && site.roof_rows == 4 && site.width >= 8 {
                let pad = 2. / grid.width as f32;
                uv = [
                    [u1 - pad, fold],
                    [u1 - pad, v0],
                    [u0 + pad, v0],
                    [u0 + pad, fold],
                ];
            }
            let mut tint = street.roof_tint;
            if rear {
                points.reverse();
                uv.reverse();
                for channel in &mut tint[..3] {
                    *channel *= 0.82;
                }
            }
            // The old painted silhouettes contain sky, dormers and in
            // some cases an entire second dome. Give the hip its own
            // folded metal skin and carry only the live trade mark.
            if inset > 0. {
                house.panel(
                    points,
                    self.metal.map(|v| if rear { v * 0.8 } else { v * 0.93 }),
                );
                if rear || !self.emblem {
                    continue;
                }
                if self.relief {
                    super::winona_clinic::roof(house, h, run, self.rise);
                    continue;
                }
                let (left, _, top, _) = grid.uv(site.left + 2, site.top + site.roof_rows - 2);
                let (_, right, _, bottom) = grid.uv(site.left + 3, site.top + site.roof_rows - 1);
                let badge = |x, t| [x, h + t * self.rise + 0.018, run * t - 0.008];
                let upper = 0.036 + 0.7f32.min(2. / self.rise.hypot(run));
                points = [
                    badge(4., 0.036),
                    badge(4., upper),
                    badge(2., upper),
                    badge(2., 0.036),
                ];
                uv = [[right, bottom], [right, top], [left, top], [left, bottom]];
            }
            let points = points.map(|[x, y, d]| {
                Vec3::new(
                    house.west + x * grid.tile_width,
                    y * grid.tile_height,
                    house.south - d * grid.tile_height,
                )
            });
            let [a, b, c, _] = points;
            append_quad(
                paint,
                points.map(|p| p.to_array()),
                (b - a).cross(c - a).normalize().to_array(),
                uv,
                tint,
            );
        }
        let span = if inset == 0. { run - 0.08 } else { run };
        for (x, offset) in [(0., inset), (w, -inset)] {
            let x = if site.style == super::Timber {
                x + if x == 0. { 0.16 } else { -0.16 }
            } else {
                x
            };
            let mut face = [
                [x, h, 0.],
                [x + offset, peak, span],
                [x + offset, peak, self.depth - span],
                [x, h, self.depth],
            ];
            if x > w / 2. {
                face.reverse();
            }
            house.panel(face, self.metal);
        }
        if inset == 0. {
            house.block(
                [0., w],
                [peak - 0.12, peak + 0.07],
                [run - 0.14, run + 0.14],
                self.trim,
            );
        }
    }

    // A folded metal cap with raised hip joints. The joints follow the
    // sloped corners all the way from the eave to the upper deck.
    fn deck(self, house: &mut Structure<'_>, inset: f32, run: f32) {
        let w = self.width;
        let d = self.depth;
        let h = self.eave;
        let peak = h + self.rise;
        house.block(
            [inset - 0.11, w - inset + 0.11],
            [peak - 0.08, peak],
            [run - 0.11, d - run + 0.11],
            self.metal,
        );
        for (x, dx) in [(0., 1.), (w, -1.)] {
            for (z, dz) in [(0., 1.), (d, -1.)] {
                let u = x + dx * inset;
                let v = z + dz * run;
                let mut face = [
                    [x, h + 0.03, z + dz * 0.14],
                    [x + dx * 0.14, h + 0.03, z],
                    [u + dx * 0.14, peak + 0.035, v],
                    [u, peak + 0.035, v + dz * 0.14],
                ];
                if dx * dz < 0. {
                    face.reverse();
                }
                house.panel(face, self.trim);
            }
        }
        let bays = ((w - 2. * inset) / 1.46).round() as usize;
        for i in 1..bays {
            let x = inset + (w - 2. * inset) * i as f32 / bays as f32;
            if !self.emblem || !(1.89..4.11).contains(&x) {
                house.panel(
                    [
                        [x - 0.034, h + 0.015, 0.],
                        [x + 0.034, h + 0.015, 0.],
                        [x + 0.034, peak + 0.015, run],
                        [x - 0.034, peak + 0.015, run],
                    ],
                    self.metal.map(|v| v * 0.59),
                );
            }
            house.block(
                [x - 0.034, x + 0.034],
                [peak - 0.01, peak + 0.047],
                [run, d - run],
                self.metal.map(|c| c * 0.61),
            );
        }
    }

    // A brick stair tower anchors one end of the mill. The long glazed
    // daylight monitor is set back far enough to leave a real lower roof.
    fn mill(self, house: &mut Structure<'_>, west: bool) {
        let w = self.width;
        let d = self.depth;
        let h = self.eave;
        let top = h + self.rise;
        let lo = h + 0.49;
        let run = d * 0.27;
        let tower = (w * 0.24).min(4.68);
        let (a, b) = if west {
            (0.32, tower)
        } else {
            (w - tower, w - 0.32)
        };
        let (start, end) = if west { (b, w - 0.87) } else { (0.87, a) };
        house.block([0., w], [h - 0.03, lo - 0.24], [0., d], SLATE);
        house.block([0.05, w - 0.05], [h - 0.07, lo], [0.09, 0.58], OXIDE);
        house.block([0., w], [lo - 0.03, lo + 0.11], [0., 0.66], CREAM);
        house.block([start, end], [lo - 0.26, top - 0.16], [run, d - run], IRON);
        house.block(
            [start - 0.26, end + 0.26],
            [top - 0.23, top],
            [run - 0.29, d - run + 0.29],
            self.metal,
        );
        let panes = ((end - start) / 1.14).round() as usize;
        let step = (end - start) / panes as f32;
        for i in 0..panes {
            let x = start + i as f32 * step;
            let color = if i % 4 == 1 {
                [0.35, 0.61, 0.64]
            } else {
                GLASS
            };
            for (z, sign) in [(run, 1.), (d - run, -1.)] {
                let mut window = [
                    [x + 0.07, lo, z],
                    [x + step - 0.07, lo, z],
                    [x + step - 0.07, top - 0.32, z],
                    [x + 0.07, top - 0.32, z],
                ];
                for p in &mut window {
                    p[2] -= sign * 0.025;
                }
                if sign < 0. {
                    window.reverse();
                }
                house.panel(window, color);
            }
        }
        house.block(
            [start, end],
            [top - 0.63, top - 0.55],
            [run - 0.1, run + 0.01],
            SLATE,
        );
        let crown = top + if w >= 16. { 1.71 } else { 0.76 };
        let side = (a + b) / 2.;
        house.block([a, b], [h - 0.16, crown], [0.45, d * 0.69], OXIDE);
        for (i, x) in [a + 0.38, b - 0.38].into_iter().enumerate() {
            house.block(
                [x - 0.23, x + 0.23],
                [lo, crown + 0.17],
                [0.23, 0.52],
                [0.41, 0.088, 0.044],
            );
            house.block(
                [x - 0.31, x + 0.31],
                [crown + 0.15, crown + 0.29],
                [0.16, 0.92],
                CREAM,
            );
            let x = side + (i as f32 - 0.5) * (b - a) * 0.23;
            let half = (b - a) * 0.097;
            house.block(
                [x - half, x + half],
                [lo + 0.32, crown - 0.43],
                [0.39, 0.49],
                IRON,
            );
            for j in 0..3 {
                let y = lo + 0.4 + (crown - lo - 0.86) * j as f32 / 3.;
                house.block(
                    [x - half + 0.064, x + half - 0.064],
                    [y, y + (crown - lo - 0.86) / 3. - 0.08],
                    [0.35, 0.4],
                    if j == 2 { GLASS } else { SLATE },
                );
            }
        }
        house.block(
            [a - 0.12, b + 0.12],
            [crown - 0.18, crown + 0.035],
            [0.17, d * 0.69 + 0.12],
            CREAM,
        );
        house.block(
            [a + 0.69, b - 0.69],
            [crown, crown + 0.42],
            [0.43, d * 0.69 - 0.27],
            OXIDE,
        );
        house.block(
            [a + 0.55, b - 0.55],
            [crown + 0.38, crown + 0.55],
            [0.28, d * 0.69 - 0.19],
            IRON,
        );
    }

    // Extrude a real truss section back along each hall. The same posts
    // divide both the glazed end wall and the folded roof above it.
    fn trusses(self, house: &mut Structure<'_>, bays: usize, curved: bool) {
        let span = self.width / bays as f32;
        let h = self.eave;
        let d = self.depth;
        let divisions = if curved { 12 } else { 8 };
        let step = span / divisions as f32;
        for i in 0..bays {
            let x = i as f32 * span;
            let center = i == bays / 2;
            let rise = self.rise * if center { 1. } else { 0.76 };
            let section = |j: usize| {
                let u = j as f32 / divisions as f32;
                let shape = if curved {
                    (u * std::f32::consts::PI).sin().max(0.).sqrt()
                } else {
                    1. - (u * 2. - 1.).abs()
                };
                (x + step * j as f32, h + 0.32 + (rise - 0.32) * shape)
            };
            for j in 0..divisions {
                let (a, ya) = section(j);
                let (b, yb) = section(j + 1);
                let shade = if j % 2 == 0 { 1. } else { 0.91 };
                house.panel(
                    [[a, ya, 0.], [b, yb, 0.], [b, yb, d], [a, ya, d]],
                    self.metal.map(|v| v * shade),
                );
                if self.mankato_frost {
                    // Native Mankato snow is a continuous cap over all
                    // opaque vault slopes, even the shoulder panels. The
                    // narrow underlying metal seam is lower than the snow.
                    house.panel(super::mankato_vault_snow_art::cap(a,b,ya,yb,d),SNOW);
                } else if self.st_paul_frost && j > 0 && j + 1 < divisions {
                    // Snow follows the actual extruded roof panel, clear
                    // metal seams/edge beams and both end-window planes.
                    let inset = (b - a) * 0.11;
                    let slip = (yb - ya) * 0.11;
                    let end = if j % 3 == 0 { 0.12 } else { 0.23 };
                    house.panel([[a + inset, ya + slip + 0.095, end],
                        [b - inset, yb - slip + 0.095, end],
                        [b - inset, yb - slip + 0.095, d - end],
                        [a + inset, ya + slip + 0.095, d - end]], SNOW);
                }
                for (z, sign) in [(0., 1.), (d, -1.)] {
                    let mut rim = [[a, ya - 0.17, z], [b, yb - 0.17, z], [b, yb, z], [a, ya, z]];
                    if sign < 0. {
                        rim.reverse();
                    }
                    house.panel(rim, self.trim);
                    let z = z + sign * 0.27;
                    let mut glass = [[a, h, z], [b, h, z], [b, yb, z], [a, ya, z]];
                    if sign < 0. {
                        glass.reverse();
                    }
                    let light = if j < divisions / 2 {
                        GLASS
                    } else {
                        [0.1, 0.25, 0.34]
                    };
                    house.panel(
                        glass,
                        if curved || (j > 0 && j + 1 < divisions) {
                            light
                        } else {
                            self.metal
                        },
                    );
                }
                if j > 0 {
                    house.block([a - 0.055, a + 0.055], [h, ya - 0.09], [0.12, 0.33], IRON);
                    for (l, r, offset) in [(a - 0.054, a, 0.078), (a, a + 0.054, 0.014)] {
                        let low = if l < a { 0.014 } else { 0.078 };
                        house.panel(
                            [
                                [l, ya + low, 0.],
                                [r, ya + offset, 0.],
                                [r, ya + offset, d],
                                [l, ya + low, d],
                            ],
                            self.metal.map(|v| v * 0.66),
                        );
                    }
                }
            }
            for edge in [x, x + span - 0.14] {
                house.block(
                    [edge, edge + 0.14],
                    [h - 0.03, h + 0.32],
                    [0., d],
                    self.metal,
                );
            }
            house.block(
                [x + step, x + span - step],
                [h + 0.64, h + 0.74],
                [0.065, 0.32],
                self.trim,
            );
            house.block([x, x + span], [h - 0.03, h + 0.12], [0., 0.37], IRON);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Civic, Clinic, Elevation, Facade, Gym, Harbor, Market, Mill, Roof, Structure,
        SurfaceMeshData,
    };
    use crate::mesh::GridGeometry;
    use bevy::prelude::Vec3;

    #[test]
    fn winona_clinic_red_hip_keeps_its_identical_geometry_when_snow_arrives() {
        let site=Facade{left:0,top:0,width:8,height:8,roof_rows:4,door:2,double:false,west_sign:false,style:Clinic};
        let grid=GridGeometry{width:8,height:8,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        let render=|snow| {
            let street=Elevation::new_ground(site,"MnWinona",[17,7],Some(snow));
            let roof=Roof::new(site,street,"MnWinona",[17,7]);
            let mut mesh=SurfaceMeshData::default();let mut paint=SurfaceMeshData::default();
            let mut h=Structure{surface:&mut mesh,grid:&grid,west:0.,south:0.};
            roof.cover(&mut h,site,street,&mut paint);
            assert!(roof.relief);
            (mesh,roof)
        };
        let (a,clear)=render(false);let (b,snow)=render(true);
        assert_eq!(clear.rise,snow.rise);assert_eq!(clear.eave,snow.eave);
        let (super::Form::Hip{inset:a0,run:a1},super::Form::Hip{inset:b0,run:b1})=(clear.form,snow.form)else{panic!("native hip expected")};
        assert_eq!((a0,a1),(b0,b1));assert_eq!(a.positions,b.positions);
        assert_ne!(a.colors,b.colors);
        assert_eq!(clear.metal,super::super::winona_clinic_roof_art::RED);
        assert_eq!(snow.metal,super::SNOW);
    }

    #[test]
    fn moorhead_snow_parapets_leave_the_exact_clear_structure_and_glazed_base() {
        let grid=GridGeometry{width:8,height:8,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        for (style,door,clinic) in [(Clinic,[17,7],true),(Market,[25,11],false)] {
            let site=Facade{left:0,top:0,width:8,height:8,roof_rows:4,door:2,double:false,west_sign:false,style};
            let draw=|town,snow| {let street=Elevation::new_ground(site,town,door,Some(snow));let roof=Roof::new(site,street,town,door);
                let mut mesh=SurfaceMeshData::default();let mut paint=SurfaceMeshData::default();let mut h=Structure{surface:&mut mesh,grid:&grid,west:0.,south:0.};
                assert_eq!(roof.moorhead_frost,(town=="MnMoorhead"&&snow).then_some(clinic));roof.cover(&mut h,site,street,&mut paint);(mesh,paint,roof)};
            let (a,pa,_)=draw("MnMoorhead",false);let (b,pb,roof)=draw("MnMoorhead",true);let n=a.positions.len();
            assert_eq!(&b.positions[..n],a.positions.as_slice());assert_eq!(&b.colors[..n],a.colors.as_slice());assert_eq!(pa,pb);
            assert!(b.positions.len()>n+24*6);
            assert!(b.positions[n..].iter().all(|p|p[0]>=0.&&p[0]<=8.&&p[1]>roof.eave&&p[2]<=0.&&p[2]>=-8.));
            let up=b.positions[n..].iter().zip(&b.normals[n..]).filter(|(_,n)|n[1]>0.99).collect::<Vec<_>>();
            assert!(up.len()>=24);
            // The roof above the clinic passes around the entire glazed base,
            // instead of laying an opaque sheet across its end windows.
            if clinic {assert!(up.iter().all(|(p,_)|p[1]<roof.eave+roof.rise||p[0]<=1.02||p[0]>=6.98||-p[2]<=2.26||-p[2]>=5.74));}
        }
    }

    #[test]
    fn mankato_three_exact_public_roofs_collect_snow_without_changing_the_clear_structure(){
        for (style,door,w,off) in [(Gym,[10,11],12,4),(Gym,[32,11],12,4),(Clinic,[21,11],8,2)] {
            let site=Facade{left:0,top:0,width:w,height:8,roof_rows:4,door:off,double:false,west_sign:false,style};
            let grid=GridGeometry{width:w,height:8,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
            let draw=|snow,door| {
                let street=Elevation::new_ground(site,"MnMankato",door,Some(snow));
                let roof=Roof::new(site,street,"MnMankato",door);
                let mut solid=SurfaceMeshData::default();let mut paint=SurfaceMeshData::default();
                let mut h=Structure{surface:&mut solid,grid:&grid,west:0.,south:0.};
                roof.cover(&mut h,site,street,&mut paint);
                (solid,paint,roof)
            };
            let (a,pa,_)=draw(false,door);let (b,pb,roof)=draw(true,door);
            assert!(roof.mankato_frost&&b.positions.len()>a.positions.len()+24);
            assert_eq!(pa,pb);
            let mut next=0;
            for (q,c) in b.positions.iter().zip(&b.colors){
                if a.positions.get(next)==Some(q)&&a.colors.get(next)==Some(c){next+=1;}
                else {assert!(q[0]>=0.&&q[0]<=w as f32&&q[1]>roof.eave&&q[2]<=0.&&q[2]>=-8.);}
            }
            assert_eq!(next,a.positions.len(),"base roof remains unchanged");
            assert!(!draw(true,[door[0]+1,door[1]]).2.mankato_frost);
        }
    }

    #[test]
    fn st_paul_native_public_parapet_snow_preserves_clear_geometry() {
        let site = Facade { left: 0, top: 0, width: 20, height: 12, roof_rows: 4,
            door: 4, double: false, west_sign: false, style: Civic };
        let grid = GridGeometry { width: 20, height: 12, tile_width: 8., tile_height: 8.,
            origin_x: 0., origin_z: 0. };
        let draw = |snow| {
            let mut solid = SurfaceMeshData::default();
            let mut paint = SurfaceMeshData::default();
            let mut h = Structure { surface: &mut solid, grid: &grid, west: 0., south: 0. };
            let street = Elevation::new_ground(site, "MnStPaul", [18,61], Some(snow));
            let roof = Roof::new(site, street, "MnStPaul", [18,61]);
            assert_eq!(roof.st_paul_frost, snow);
            roof.cover(&mut h, site, street, &mut paint);
            solid
        };
        let a = draw(false);
        let b = draw(true);
        assert!(b.positions.len() > a.positions.len());
        assert_eq!(a.positions.iter().filter(|p|p[1] < 4.).count(),
            b.positions.iter().filter(|p|p[1] < 4.).count());
    }

    #[test]
    fn public_roofs_fit_their_lot_and_keep_the_landmark_seated() {
        for (town, door, style, width, height, column) in [
            ("MnStPaul", [40, 11], Civic, 16, 16, 4),
            ("MnStPaul", [34, 9], Civic, 12, 12, 4),
            ("MnMinneapolis", [22, 9], Mill, 20, 16, 8),
            ("MnMinneapolis", [57, 9], Civic, 16, 12, 10),
            ("MnMinneapolis", [66, 9], Mill, 20, 16, 8),
            ("MnDuluth", [8, 9], Harbor, 12, 12, 4),
            ("MnDuluth", [18, 37], Mill, 24, 12, 4),
            ("MnMankato", [10, 11], Gym, 12, 8, 4),
            ("MnStCloud", [8, 27], Gym, 12, 8, 4),
            ("MnEly", [25, 13], Civic, 16, 16, 8),
            ("MnMinneapolis", [63, 25], Clinic, 8, 8, 2),
            ("MnWinona", [17, 7], Clinic, 8, 8, 2),
            ("MnBrainerd", [19, 21], Market, 8, 8, 2),
            ("MnBemidji", [31, 9], Clinic, 8, 8, 2),
        ] {
            let site = Facade {
                left: 0,
                top: 0,
                width,
                height,
                roof_rows: 4,
                door: column,
                double: false,
                west_sign: false,
                style,
            };
            let grid = GridGeometry {
                width,
                height,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut solid = SurfaceMeshData::default();
            let mut paint = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut solid,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            let street = Elevation::new(site, town, door);
            let roof = Roof::new(site, street, town, door);
            roof.cover(&mut house, site, street, &mut paint);
            let peak = (street.wall + 0.2 + roof.rise()) * 8.;
            let mut support = false;
            for surface in [&solid, &paint] {
                for &[x, y, z] in &surface.positions {
                    assert!(
                        (0.0..=width as f32 * 8.).contains(&x)
                            && (-(height as f32) * 8.0..=0.).contains(&z)
                            && y >= street.wall * 8. - 0.1,
                        "{town} {x} {y} {z}"
                    );
                }
                for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                    let [p, q, r] =
                        [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                    let normal = Vec3::from_array(surface.normals[a as usize]);
                    assert!(
                        (q - p).cross(r - p).normalize().dot(normal) > 0.999,
                        "{town} {p:?}"
                    );
                    if normal.y <= 0. {
                        continue;
                    }
                    let middle = Vec3::new(width as f32 * 4., peak, -(height as f32) * 4.);
                    let offset = middle - p;
                    let a = (q - p).cross(r - p);
                    let b = offset.cross(r - p).dot(a) / a.length_squared();
                    let c = (q - p).cross(offset).dot(a) / a.length_squared();
                    support |= offset.dot(normal).abs() < 0.01
                        && b >= -0.001
                        && c >= -0.001
                        && b + c <= 1.001;
                }
            }
            assert!(support, "{town} {door:?} missing center support");
            if matches!(style, Market | Clinic) {
                let decal = !matches!(town, "MnBemidji" | "MnWinona");
                assert_eq!(paint.uvs.len(), if decal { 4 } else { 0 });
            }
        }
    }
}
