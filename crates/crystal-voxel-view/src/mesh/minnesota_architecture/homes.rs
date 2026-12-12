//! Roof intersections and joinery on the smaller timber footprints.
//! All coordinates are relative to the matched building, including when
//! the front door belongs to a map beyond the current connection.

mod counters;
mod entry;
mod frontage;
mod loft;
mod returns;
mod signs;
mod walls;

#[cfg(test)]
mod tests;

use super::{
    COPPER, CREAM, Elevation, Facade, IRON, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure, TIMBER,
};
use crate::city_lights;
use crate::mesh::SurfaceMeshData;

const BLUE: Paint = [0.036, 0.174, 0.31];
const GLASS: Paint = [0.086, 0.305, 0.395];
const HONEY: Paint = [0.73, 0.34, 0.092];
const SNOW: Paint = [0.87, 0.931, 0.97];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Bay,
    Bungalow,
    Boathouse,
    Cabin,
}

#[derive(Clone, Copy)]
struct Home {
    form: Form,
    roof: Paint,
    siding: Paint,
    trim: Paint,
    width: f32,
    depth: f32,
    eave: f32,
    rise: f32,
    back: f32,
    entry: [f32; 2],
    opening: f32,
}

impl Home {
    fn new(site: Facade, street: Elevation, town: &str, door: [i32; 2]) -> Self {
        use Form::{Bay, Boathouse, Bungalow, Cabin};

        // The paintings shared by two addresses need not share their roof
        // lines. Use the local threshold, never the viewport or mesh index.
        let (form, roof, siding, trim) = match (town, door) {
            ("MnStPaul", [7, 59]) => (Cabin, SPRUCE, TIMBER, CREAM),
            ("MnStPaul", _) => (Bay, COPPER, OXIDE, STONE),
            ("MnMinneapolis", [17, 29] | [7, 45]) => (Boathouse, BLUE, COPPER, CREAM),
            ("MnMinneapolis", [53, 17] | [25, 55]) => (Bungalow, SPRUCE, TIMBER, CREAM),
            ("MnMinneapolis", [5, 57] | [23, 41] | [43, 59]) => (Bay, SLATE, OXIDE, CREAM),
            ("MnMinneapolis", [63, 51]) => (Cabin, OXIDE, TIMBER, STONE),
            ("MnMinneapolis", [74, 9] | [44, 51] | [49, 51]) => (Bay, OXIDE, SLATE, CREAM),
            ("MnMinneapolis", [76, 59] | [65, 17]) => (Cabin, SLATE, TIMBER, HONEY),
            ("MnDuluth", [41, 31] | [23, 57] | [6, 51]) => (Bay, BLUE, SLATE, STONE),
            ("MnDuluth", [39, 7] | [9, 19]) => (Cabin, SPRUCE, TIMBER, HONEY),
            ("MnDuluth", [111, 9] | [81, 71] | [117, 85]) => (Bungalow, BLUE, OXIDE, STONE),
            ("MnDuluth", _) => (Boathouse, OXIDE, BLUE, CREAM),
            ("MnGrandMarais", [6, 7]) => (Boathouse, IRON, OXIDE, STONE),
            ("MnGrandMarais", _) => (Cabin, OXIDE, TIMBER, CREAM),
            ("MnLeechLake", _) => (Boathouse, SPRUCE, TIMBER, HONEY),
            ("MnBoundaryWaters", _) => (Cabin, SPRUCE, TIMBER, HONEY),
            ("MnDetroitLakes", [33, 27]) => (Boathouse, BLUE, [0.61, 0.22, 0.08], STONE),
            ("MnDetroitLakes", [25, 3]) => (Bay, COPPER, [0.075, 0.32, 0.37], CREAM),
            ("MnDetroitLakes", [41, 27]) => (Cabin, OXIDE, TIMBER, STONE),
            // The outfitter paints its bag directly above the door.
            // Use the offset gable over the eastern bay instead.
            ("MnBrainerd", [51, 23]) => (Bay, SLATE, TIMBER, CREAM),
            ("MnBrainerd", [23, 15]) => (Cabin, SPRUCE, [0.42, 0.19, 0.076], HONEY),
            ("MnBrainerd", _) => (Cabin, SLATE, TIMBER, CREAM),
            ("MnBemidji", [7, 15]) => (Cabin, SNOW, TIMBER, HONEY),
            ("MnBemidji", _) => (Boathouse, SNOW, OXIDE, STONE),
            ("MnMankato", _) => (Bungalow, OXIDE, TIMBER, CREAM),
            ("MnRochester", [7, 7]) => (Bay, SLATE, [0.51, 0.14, 0.09], STONE),
            ("MnRochester", [7, 17]) => (Bungalow, COPPER, [0.28, 0.38, 0.25], CREAM),
            ("MnRochester", _) => (Bungalow, COPPER, SLATE, STONE),
            _ => (Bungalow, SLATE, OXIDE, CREAM),
        };
        let left = site.door as f32;
        Self {
            form,
            roof,
            siding,
            trim,
            width: site.width as f32,
            depth: site.height as f32,
            eave: street.wall + 0.2,
            rise: street.rise,
            back: street.setback,
            entry: [left, left + if site.double { 4. } else { 2. }],
            opening: street.wall * 2. / (site.height - site.roof_rows) as f32,
        }
    }

    // Reserve the full width of the painted door and the existing lanterns.
    // A narrow townhouse may have no space for a projecting bay.
    fn free_span(self) -> Option<[f32; 2]> {
        let [left, right] = self.entry;
        let [a, b] = if left > self.width - right {
            [0.46, left - 0.48]
        } else {
            [right + 0.48, self.width - 0.46]
        };
        (b - a > 2.4).then_some([a, b])
    }
}

pub(super) fn finish(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    town: &str,
    door: [i32; 2],
    paint: &mut SurfaceMeshData,
) {
    let home = Home::new(site, street, town, door);
    if crate::minnesota::snowy(town) {
        house.snow_shelf(home.width, home.depth, home.eave, home.rise, site.style);
    }
    if counters::finish(house, home, site, town, door) {
        return;
    }
    home.returns(house);
    home.loft(house);
    // Several shops and the Rochester laboratory share a house drawing.
    // Their identifying sign, including the whole corner bay, stays exposed.
    if !site.west_sign
        && !matches!(
            (town, door),
            ("MnRochester", [23, 9])
                | ("MnLeechLake", _)
                | ("MnGrandMarais", [6, 7])
                | ("MnBrainerd", [51, 23])
                | ("MnStPaul", [7, 59])
        )
    {
        home.frontage(house);
    }
    home.sign(house, site, town, door, paint);
}

fn pane(house: &mut Structure<'_>, points: [[f32; 3]; 4]) {
    let start = house.surface.positions.len();
    house.panel(points, GLASS);
    city_lights::mark_window(house.surface, start..start + 4, start, false);
}
