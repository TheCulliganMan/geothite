//! Fit the freestanding street models to a complete, already matched drawing.
//! The entrance stays on the map's original pair of door cells. The spare
//! strip beside a building carries a framed detail from that same drawing.

use bevy::prelude::{Vec2, Vec3};

use super::minnesota_architecture::south_districts::mobility_authored::{self, Asset};
use super::{
    GridGeometry, TerrainMeshData, atlas_art, minnesota_architecture::Style, minnesota_skyline,
    modeled_interiors, northstar,
};
use crate::scenery_finish::ATLAS_PAINT_UV;

#[path = "atlas_footings.rs"]
mod footings;
#[path = "atlas_joinery.rs"]
mod joinery;
#[path = "atlas_mankato.rs"]
mod mankato;
#[path = "atlas_winona.rs"]
mod winona;
#[path = "atlas_tulips.rs"]
mod tulips;
pub(super) use tulips::tree_border;

#[derive(Clone, Copy)]
struct House {
    key: &'static str,
    // Exported bounds in model units. Only the two shops have off-centre doors.
    width: f32,
    depth: f32,
    door: f32,
    // Vertical scale in source cells per model unit.
    rise: f32,
}

const STATION: House = House {
    key: "station",
    width: 6.,
    depth: 3.6,
    door: 0.,
    rise: 1.38,
};
const COTTAGE: House = House {
    key: "cottage",
    width: 3.6,
    depth: 3.1,
    door: 0.,
    rise: 2.1,
};
const BOATHOUSE: House = House {
    key: "boathouse",
    ..COTTAGE
};
const INN: House = House {
    key: "inn",
    width: 4.5,
    depth: 3.4,
    door: 0.,
    rise: 2.04,
};
const MARKET: House = House {
    key: "market",
    door: -1.087,
    rise: 1.76,
    ..INN
};
const BAKERY: House = House {
    key: "bakery",
    door: 1.087,
    ..MARKET
};

/// Called after the Northstar landmark has claimed all of its source cells.
/// The station has a sculpted Winona nameboard, so the caller checks the town.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    paintings: &mut northstar::Paintings,
    label: &'static str,
    rect: [usize; 4],
    entrance: usize,
) -> bool {
    let model = match (label, rect[2], rect[3], entrance) {
        ("northstar/winona-home" | "northstar/field-station", ..) => {
            return winona::append(mesh, grid, paintings, label, rect, entrance);
        }
        ("northstar/glacier-station", 8, 8, 3) => STATION,
        _ => return false,
    };
    Lot {
        grid,
        rect,
        entrance,
    }
    .place(mesh, paintings, model, label, 4, None)
}

/// Select from the semantic drawing first. A few shops and homes share
/// exactly the same art as their neighbours, so resolve those by the local
/// threshold of the owning map, including across a map connection.
fn frontage(style: Style, town: &str, door: [i32; 2], width: usize, depth: usize) -> Option<House> {
    use Style::*;
    if !crate::minnesota::outdoors(town) {
        return None;
    }
    match style {
        Market => Some(MARKET),
        Timber => match (town, door) {
            // Preserve the greenhouse, fossil crest, canoe, compass, gate
            // and the separate Minneapolis brick terrace with east windows.
            ("MnMinneapolis", [25, 55])
            | ("MnRochester", [23, 9])
            | ("MnBoundaryWaters", [43, 19])
            | ("MnLeechLake", [9, 35])
            | ("MnDetroitLakes", [25, 3]) => None,
            ("MnMinneapolis", _) if width == 8 && depth == 8 => None,
            ("MnMankato", [21, 21]) => Some(MARKET),
            ("MnMankato", [29, 21]) => Some(BAKERY),
            ("MnMankato", [41, 15] | [29, 31]) => Some(BOATHOUSE),
            ("MnStPaul", [5, 39] | [5, 11] | [11, 13]) => Some(BAKERY),
            ("MnDuluth", [39, 51] | [23, 81])
            | ("MnDetroitLakes", [33, 27])
            | ("MnMinneapolis", [17, 29])
            | ("MnStPaul", [45, 61]) => Some(BOATHOUSE),
            // Retain the high gables of heritage houses and winter huts.
            _ if depth > 8 => None,
            _ => Some(COTTAGE),
        },
        // The shopfronts below deliberately reuse two-storey commercial
        // drawings. Do not turn every warehouse or civic hall into a shop.
        Harbor | Civic | Mill => match (town, door) {
            ("MnStPaul", [55, 39]) => Some(BAKERY),
            ("MnStPaul", [51, 61])
            | ("MnMinneapolis", [53, 59])
            | ("MnDuluth", [8, 9] | [72, 9]) => Some(INN),
            ("MnMinneapolis", [9, 29]) => Some(BOATHOUSE),
            ("MnMinneapolis", [63, 51] | [71, 59]) | ("MnStPaul", [59, 9]) => Some(COTTAGE),
            _ => None,
        },
        Warehouse | Fair | Lodge | Gym | Clinic => None,
    }
}

pub(super) fn street(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    paintings: &mut northstar::Paintings,
    (town, door): (&str, [i32; 2]),
    style: Style,
    rect: [usize; 4],
    entrance: usize,
) -> bool {
    // Complete source drawing and threshold have been authenticated by
    // minnesota_architecture; these known room addresses are residences,
    // shops or cabins, never anonymous gates, mission labs or landmarks.
    if let Some(asset) = neighborhood_asset(town, door, style) {
        let lot = Lot {
            grid,
            rect,
            entrance,
        };
        if lot.authored_neighborhood(mesh, paintings, asset, "northstar/street-front", town, door) {
            return true;
        }
    }
    let Some(model) = frontage(style, town, door, rect[2], rect[3]) else {
        return false;
    };
    let rows = if matches!(
        (town, door),
        ("MnBrainerd", [23, 15]) | ("MnBemidji", [33, 17])
    ) {
        6
    } else {
        4
    };
    Lot {
        grid,
        rect,
        entrance,
    }
    .place(
        mesh,
        paintings,
        model,
        "northstar/street-front",
        rows,
        Some((town, door)),
    )
}

pub(super) fn mankato_home_address(door: [i32; 2]) -> bool {
    mankato::home_address(door)
}

fn neighborhood_asset(town: &str, door: [i32; 2], style: Style) -> Option<Asset> {
    use Style::*;
    match (town, door, style) {
        ("MnMankato", [7, 5] | [13, 5], Timber) => Some(Asset::Bungalow),
        ("MnMankato", [19, 5], Timber) => Some(Asset::Store),
        ("MnRochester", [7, 7] | [7, 17], Timber)
        | (
            "MnMinneapolis",
            [23, 41] | [53, 17] | [74, 9] | [5, 57] | [44, 51] | [49, 51],
            Timber,
        )
        | ("MnDuluth", [41, 31] | [39, 7] | [111, 9] | [23, 57], Timber) => Some(Asset::Bungalow),
        ("MnStPaul", [5, 39] | [55, 39], Civic | Mill | Harbor | Timber) => {
            Some(Asset::Store)
        }
        ("MnMinneapolis", [7, 45] | [63, 51], Timber)
        | ("MnDuluth", [39, 51] | [117, 85], Timber)
        | ("MnDetroitLakes", [33, 27] | [41, 27], Timber)
        | ("MnBemidji", [7, 15] | [33, 17], Timber) => Some(Asset::Lodge),
        _ => None,
    }
}

type Pigment = [f32; 3];

#[derive(Clone, Copy)]
struct Finish {
    siding: Pigment,
    tiles: Pigment,
    flowers: Pigment,
}

// Give neighbouring lots contrasting roofs. A door sits on one of two
// source cells per block, so mix block indices instead of their parity.
fn finish(town: &str, [x, y]: [i32; 2]) -> Finish {
    let seed = town
        .bytes()
        .fold(x.div_euclid(2) + 5 * y.div_euclid(2), |s, c| {
            s + i32::from(c)
        });
    let patina = [0.023, 0.134, 0.127];
    let slate = [0.041, 0.085, 0.155];
    let clay = [0.521, 0.091, 0.041];
    let marigold = [1., 0.465, 0.026];
    let coral = [0.957, 0.071, 0.058];
    let violet = [0.506, 0.218, 0.831];
    // The actual illustrated Rochester neighborhood houses are individually
    // recognizable: Bike House russet gable/beige wood, Camera House slate
    // gable/terracotta, Tea House dark pine roof/walnut. Keep the same
    // authored cottage door and apply the live roof snow over those hues.
    let known=match (town,[x,y]) {
        ("MnRochester",[11,17])=>Some(([0.711,0.588,0.411],clay,coral)),
        ("MnRochester",[15,25])=>Some(([0.485,0.192,0.084],slate,violet)),
        ("MnRochester",[25,25])=>Some(([0.362,0.163,0.072],patina,marigold)),
        _=>None,
    };
    if let Some((siding,tiles,flowers))=known { return Finish{siding,tiles,flowers}; }
    let samples = [
        ([0.594, 0.087, 0.036], patina, marigold),
        ([0.092, 0.306, 0.276], clay, coral),
        ([0.721, 0.404, 0.098], slate, violet),
        ([0.122, 0.255, 0.391], clay, marigold),
        ([0.485, 0.192, 0.084], slate, coral),
        ([0.711, 0.588, 0.411], patina, violet),
    ];
    let (siding, tiles, flowers) = samples[seed.rem_euclid(samples.len() as i32) as usize];
    Finish {
        siding,
        tiles,
        flowers,
    }
}

// Both slate and russet shingles have five painted values. Keep the order
// of the swatches but let the curve of each course carry most of the light.
// An unpainted address keeps the model's own russet or slate and siding.
fn finish_paint(
    mesh: &mut TerrainMeshData,
    model: House,
    first: usize,
    paint: Option<Finish>,
    snow: bool,
) {
    let siding = match model.key {
        "cottage" => [0x90, 0x0d, 0x06],
        "market" => [0x2b, 0x7f, 0x6f],
        "bakery" => [0xff, 0xa8, 0x3f],
        "boathouse" => [0x0a, 0x3e, 0x4c],
        "inn" => [0x0a, 0x35, 0x25],
        _ => return,
    };
    let out = &mut mesh.solid;
    for i in (first..out.colors.len()).step_by(4) {
        if out.uvs[i] != ATLAS_PAINT_UV {
            continue;
        }
        let [r, g, b, alpha] = out.colors[i];
        let ink = [r, g, b].map(|c| (c * 255.).round() as u8);
        if ink == siding {
            if let Some(Finish { siding: [r, g, b], .. }) = paint {
                out.colors[i..i + 4].fill([r, g, b, alpha]);
            }
            continue;
        }
        let value = match ink {
            [4, 0x0b, 0x16] | [0x68, 0x0a, 5] => 0.85,
            [4, 0x0f, 0x18] | [0x7f, 0x0e, 5] => 0.92,
            [8, 0x16, 0x24] | [0x8e, 0x12, 7] => 0.99,
            [0x0a, 0x16, 0x26] | [0xaa, 0x14, 8] => 1.06,
            [0x0c, 0x19, 0x2e] | [0xcc, 0x20, 0x0a] => 1.13,
            _ => continue,
        };
        let n = Vec3::from_array(out.normals[i]);
        let [r, g, b] = if snow && n.y > 0.55 {
            [0.737, 0.834, 0.937].map(|c| c * (0.8 + 0.2 * value))
        } else {
            let tiles = match paint {
                Some(finish) => finish.tiles,
                None if ink[0] < 0x68 => [8., 22., 36.].map(|c| c / 255.),
                None => [142., 18., 7.].map(|c| c / 255.),
            };
            tiles.map(|c| c * value)
        };
        out.colors[i..i + 4].fill([r, g, b, alpha]);
        if !snow && (0.32..0.98).contains(&n.y) {
            // Roll the exposed lip toward the eaves. Use the authored
            // slope so both sides of a gable respond to a moving sun.
            let uphill = (Vec3::Y - n * n.y).normalize();
            let heights = out.positions[i..i + 4].iter().map(|p| p[1]);
            let low = heights.clone().fold(f32::INFINITY, f32::min);
            let high = heights.fold(f32::NEG_INFINITY, f32::max);
            if high > low {
                for j in i..i + 4 {
                    let t = (out.positions[j][1] - low) / (high - low);
                    out.normals[j] = (n + uphill * (0.16 * t - 0.10)).normalize().to_array();
                }
            }
        }
    }
}

// A continuous cedar trough behind the enamel sign. Only the last ring of
// each shape needs a lid. The soil and lower edges are never exposed.
fn planter(
    out: &mut super::SurfaceMeshData,
    x: f32,
    z: f32,
    u: f32,
    v: f32,
    flowers: Pigment,
    snow: bool,
) {
    let mut face = |points: [[f32; 3]; 4], [r, g, b]: Pigment| {
        let [a, b1, c, _] = points.map(Vec3::from_array);
        let normal = (b1 - a).cross(c - a).normalize();
        super::append_quad(
            out,
            points,
            normal.to_array(),
            [ATLAS_PAINT_UV; 4],
            [r, g, b, 1.],
        );
    };
    let mut shape = |dx: f32, dz: f32, rings: &[[f32; 3]], sides: &[Pigment], cap: Pigment| {
        let ring = |[w, y, d]: [f32; 3]| {
            [[-w, -d], [-w, d], [w, d], [w, -d]]
                .map(|[a, b]| [x - (dz + b) * u, y * v, z + (dx + a) * v])
        };
        let mut lower = ring(rings[0]);
        for (&next, &paint) in rings[1..].iter().zip(sides) {
            let upper = ring(next);
            for i in 0..4 {
                let j = (i + 1) % 4;
                face([lower[i], lower[j], upper[j], upper[i]], paint);
            }
            lower = upper;
        }
        face(lower, cap);
    };
    let frost = [0.768, 0.864, 0.965];
    let pine = [0.022, 0.159, 0.103];
    let brass = [0.964, 0.498, 0.058];
    shape(
        0.,
        0.,
        &[
            [0.32, 0.041, 0.84],
            [0.38, 0.302, 0.92],
            [0.418, 0.344, 0.958],
            [0.418, 0.423, 0.958],
        ],
        &[[0.292, 0.109, 0.043], brass, [0.032, 0.143, 0.141]],
        if snow { frost } else { pine },
    );
    if snow {
        for (i, h) in [0.674, 0.816, 0.764, 0.714, 0.793].into_iter().enumerate() {
            let offset = if i % 2 == 0 { -0.109 } else { 0.109 };
            let d = (i as f32 - 2.) * 0.36;
            shape(
                offset,
                d,
                &[
                    [0.212, 0.416, 0.179],
                    [0.124, h, 0.098],
                    [0.018, h + 0.196, 0.018],
                ],
                &[pine, frost],
                frost,
            );
        }
    } else {
        tulips::trough(out, [x, z], [u, v], flowers);
    }
}

struct Lot<'a> {
    grid: &'a GridGeometry,
    rect: [usize; 4],
    entrance: usize,
}

impl Lot<'_> {
    fn authored_neighborhood(
        &self,
        mesh: &mut TerrainMeshData,
        paintings: &mut northstar::Paintings,
        asset: Asset,
        label: &'static str,
        town: &str,
        address: [i32; 2],
    ) -> bool {
        let [left, top, width, depth] = self.rect;
        let entrance = self.entrance;
        let g = self.grid;
        let (west, _, _, _) = g.bounds(left, top);
        let (x, _, z, south) = g.bounds(left + entrance, top + depth - 1);
        let snow =
            crate::minnesota::snow_at(mesh.snow_ground, town, address.map(|v| v as f32 * 2. + 1.))
                >= 0.5;
        let variant = mankato::roof_variant(town, address)
            .unwrap_or_else(|| ((address[0] * 7 + address[1] * 11).rem_euclid(3)) as u8);
        let start = mesh.solid.positions.len();
        let paint = paintings.surface.positions.len();
        if !mobility_authored::append_fitted(
            asset,
            &mut mesh.solid,
            g,
            west,
            south,
            width,
            depth,
            entrance,
            snow,
            variant,
        ) {
            return false;
        }
        // The three bluff-front addresses carry authored architectural
        // details from the actual 2D house designs, not an unrelated atlas
        // storefront symbol. Keep these in the same cutaway ownership range.
        let decorated = mankato::details(&mut mesh.solid, g, west, south, town, address);
        if asset == Asset::Store && !decorated {
            // Preserve the original illustrated shop emblem as a restrained
            // small enamel medallion, not a stretched building elevation.
            let col = left + entrance - 1;
            let row = top + depth - 4;
            let (u0, _, v0, _) = g.uv(col, row);
            let (_, u1, _, v1) = g.uv(col + 1, row + 1);
            let sy = g.tile_height * if depth <= 4 { 0.84 } else { 1. };
            let dz = g.tile_height * depth as f32 / 8.;
            let sign_z = south - 0.14 * dz;
            let (a, b) = (x - 0.34 * g.tile_width, x + 0.34 * g.tile_width);
            super::append_quad(
                &mut paintings.surface,
                [
                    [a, 2.43 * sy, sign_z],
                    [b, 2.43 * sy, sign_z],
                    [b, 2.77 * sy, sign_z],
                    [a, 2.77 * sy, sign_z],
                ],
                [0., 0., 1.],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
                super::TEXTURED_SHADE,
            );
            paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
        } else {
            // No floating billboard or unrelated painted facade. A real
            // wood door meets the same native collision threshold.
            let range = start..mesh.solid.positions.len();
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.depth_coverage_solid_ranges.push(range.clone());
            mesh.rigid_buildings.push(super::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new(x, z),
            });
        }
        plinth_covered(mesh, g, self.rect, asset != Asset::Store, snow);
        super::mark_authored_rect(mesh, g, self.rect, label);
        true
    }

    fn place(
        &self,
        mesh: &mut TerrainMeshData,
        paintings: &mut northstar::Paintings,
        model: House,
        label: &'static str,
        rows: usize,
        street: Option<(&str, [i32; 2])>,
    ) -> bool {
        let [left, top, width, depth] = self.rect;
        let door = self.entrance;
        if !matches!((width, door), (8, 3 | 5) | (12, 5 | 7) | (16, 5 | 7 | 9))
            || !(rows..=12).contains(&depth)
        {
            return false;
        }
        let g = self.grid;
        let (west, _, _, _) = g.bounds(left, top);
        let (x, _, z, south) = g.bounds(left + door, top + depth - 1);
        let (u, v) = (g.tile_width, g.tile_height);
        let half = model.width * 0.5;
        let mirror = model.door != 0. && (model.door > 0.) != (door * 2 > width);
        let pivot = if mirror { -model.door } else { model.door };
        let sx = ((door as f32 - 0.04) / (half + pivot))
            .min(((width - door) as f32 - 0.04) / (half - pivot))
            .min(model.rise * 1.24);
        let length = (depth as f32 - 0.08).min(model.depth * sx * 1.35);
        let center = [x - pivot * sx * u, 0., south - (0.04 + length * 0.5) * v];
        let scale = [sx * u, model.rise * v, length * v / model.depth];
        let start = mesh.solid.positions.len();
        let paint = paintings.surface.positions.len();
        if !atlas_art::append(&mut mesh.solid, model.key, center, scale, 0.) {
            return false;
        }
        if model.key == "station" {
            // The freestanding brass nameplate occupies the last 0.13
            // model units of the canopy, clear of the outer fascia.
            let middle = 1.862 * scale[1];
            for [x, y, z] in &mut mesh.solid.positions[start..] {
                if *z > center[2] + 1.67 * scale[2] && *y > 1.7 * scale[1] {
                    *x = center[0] + (*x - center[0]) * 1.89;
                    *y = middle + (*y - middle) * 1.56;
                }
            }
        }
        let (town, address) = street.unwrap_or(("MnWinona", [0, 0]));
        let paintwork = finish(town, address);
        let snow = crate::minnesota::snow_at(mesh.snow_ground, town, address.map(|v|v as f32*2.+1.)) >= 0.5;
        if street.is_none() && snow && label == "northstar/glacier-station" {
            // Limit snow to upward high surfaces, excluding facade, lamps,
            // glazed vertical windows, and ground/planter ornament.
            for i in start..mesh.solid.colors.len() {
                let [r,g,b,a]=mesh.solid.colors[i];
                let y=mesh.solid.positions[i][1];let normal=mesh.solid.normals[i][1];
                if mesh.solid.uvs[i]==ATLAS_PAINT_UV && y>scale[1]*1.85 && normal>0.42 && r+g+b<2.1 {
                    let shade=(0.82+normal*0.15).min(1.);
                    mesh.solid.colors[i]=[0.88*shade,0.94*shade,0.98*shade,a];
                }
            }
        }
        if let Some((town, door)) = street {
            let repaint = (town != "MnWinona" || snow).then_some(paintwork);
            finish_paint(mesh, model, start, repaint, snow);
            if town == "MnMoorhead" && door == [25, 11] {
                minnesota_skyline::append(
                    &mut mesh.solid,
                    town,
                    door,
                    [center[0], 3.45 * scale[1], center[2] - 0.238 * scale[2]],
                    v,
                );
            }
        }
        joinery::append(&mut mesh.solid, model.key, center, scale);
        if mirror {
            // The St Paul bakery has the door on the other side of the awning.
            // Reflect just this storefront, including winding and glass normals.
            for p in &mut mesh.solid.positions[start..] {
                p[0] = 2. * center[0] - p[0];
            }
            for n in &mut mesh.solid.normals[start..] {
                n[0] = -n[0];
            }
            // Terrain chunks rebuild fixed quad indices. Keep the repeated
            // final point in a triangular face while reversing its winding.
            for i in (start..mesh.solid.positions.len()).step_by(4) {
                let other = if mesh.solid.positions[i] == mesh.solid.positions[i + 3] {
                    i + 2
                } else {
                    i + 3
                };
                mesh.solid.positions.swap(i + 1, other);
                mesh.solid.colors.swap(i + 1, other);
                mesh.solid.uvs.swap(i + 1, other);
            }
        }
        // The station signals use the same entrance as the boarding platform.
        if label == "northstar/glacier-station" {
            self.platform(mesh, west, south - depth as f32 * v);
            minnesota_skyline::append(
                &mut mesh.solid,
                "MnWinona",
                [11, 5],
                [center[0], 3.46 * scale[1], center[2] - 0.225 * scale[2]],
                v,
            );
        }
        let mid = (center[0] - west) / u;
        let space = mid - half * sx;
        let sign_x = if space > width as f32 - mid - half * sx {
            space * 0.5
        } else {
            (width as f32 + mid + half * sx) * 0.5
        };
        let row = if label == "northstar/glacier-station" {
            5
        } else {
            rows
        };
        footings::append(
            &mut mesh.solid,
            model.key,
            center,
            scale,
            [
                west,
                west + width as f32 * u,
                south - depth as f32 * v,
                south,
            ],
            [u, v],
            snow,
        );
        let panel = (sign_x.min(width as f32 - sign_x) - 0.035).min(0.87);
        self.sign(
            mesh,
            paintings,
            west + sign_x * u,
            south - 0.97 * v,
            row,
            panel,
        );
        planter(
            &mut mesh.solid,
            west + sign_x * u,
            south - 0.685 * v,
            panel * u,
            v,
            paintwork.flowers,
            snow,
        );
        if !snow {
            tulips::beds(
                &mut mesh.solid,
                model,
                [x, south],
                scale,
                [u, v],
                paintwork.flowers,
            );
        }
        paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
        plinth_covered(
            mesh,
            g,
            self.rect,
            matches!(model.key, "cottage" | "boathouse"),
            snow,
        );
        super::mark_authored_rect(mesh, g, self.rect, label);
        true
    }

    // The tracks border the north side of the matched station. Face the
    // waiting bench toward them and leave a clear route to the side steps.
    fn platform(&self, mesh: &mut TerrainMeshData, west: f32, north: f32) {
        let (u, v) = (self.grid.tile_width, self.grid.tile_height);
        let stone = [0.26, 0.23, 0.215];
        for (z, end, height, color) in [
            (0.08, 0.24, 0.17, [0.94, 0.49, 0.082]),
            (0.24, 0.55, 0.16, [0.58, 0.43, 0.29]),
            (0.55, 3.1, 0.16, stone),
        ] {
            modeled_interiors::architecture_box(
                &mut mesh.solid,
                [
                    west + 0.08 * u,
                    west + 7.92 * u,
                    0.,
                    height * v,
                    north + z * v,
                    north + end * v,
                ],
                color,
            );
        }
        for (key, offset, scale) in [("bench", 3.37, 1.78), ("lamp", 6.96, 1.62)] {
            atlas_art::append(
                &mut mesh.solid,
                key,
                [west + offset * u, 0.16 * v, north + 2.1 * v],
                [scale * u, scale * v, scale * v],
                std::f32::consts::PI,
            );
        }
    }

    fn sign(
        &self,
        mesh: &mut TerrainMeshData,
        paintings: &mut northstar::Paintings,
        x: f32,
        south: f32,
        rows: usize,
        panel: f32,
    ) {
        let g = self.grid;
        let (u, v) = (g.tile_width * panel, g.tile_height);
        let [left, top, width, depth] = self.rect;
        let column = left + self.entrance - 1;
        let row = top + depth - rows;
        let (u0, _, v0, _) = g.uv(column, row);
        let (_, u1, _, v1) = g.uv(column + 1, row + 1);
        let gold = [0.94, 0.49, 0.082];
        let green = [0.019, 0.105, 0.105];
        let cedar = [0.32, 0.13, 0.059];
        for (half, lo, hi, back, front, color) in [
            (0.59, 0., 0.24, 0.96, 0.24, cedar),
            (0.231, 0.21, 1.16, 0.76, 0.44, green),
            (0.362, 0.918, 1.073, 0.82, 0.38, gold),
            (0.925, 1.04, 2.48, 0.8, 0.37, green),
            (0.837, 1.12, 2.407, 0.39, 0.32, gold),
            (1., 2.46, 2.57, 0.89, 0.29, cedar),
            (0.899, 2.57, 2.66, 0.81, 0.37, green),
        ] {
            modeled_interiors::architecture_box(
                &mut mesh.solid,
                [
                    x - half * u,
                    x + half * u,
                    lo * v,
                    hi * v,
                    south - back * v,
                    south - front * v,
                ],
                color,
            );
        }
        let [a, b] = [x - 0.762 * u, x + 0.762 * u];
        let [lo, hi, z] = [1.176 * v, 2.352 * v, south - 0.31 * v];
        // A small painted elevation on the reverse keeps the original
        // illustrated roof and the complete front row, including dormers
        // and lettering. The public side still carries the trade emblem.
        let rear = south - 0.81 * v;
        let (west, _, north, _) = g.uv(left, top);
        let (_, east, _, bottom) = g.uv(left + width - 1, top + depth - 1);
        let roof = if depth <= 6 { 2 } else { 4 };
        let fold = (top + roof) as f32 / g.height as f32;
        let split = hi - (hi - lo) * roof as f32 / depth as f32;
        let back = |surface: &mut super::SurfaceMeshData, y0, y1, top, bottom| {
            super::append_quad(
                surface,
                [[a, y0, rear], [a, y1, rear], [b, y1, rear], [b, y0, rear]],
                [0., 0., -1.],
                [[east, bottom], [east, top], [west, top], [west, bottom]],
                super::TEXTURED_SHADE,
            );
        };
        back(&mut paintings.surface, split, hi, north, fold);
        super::append_quad(
            &mut paintings.surface,
            [[a, lo, z], [b, lo, z], [b, hi, z], [a, hi, z]],
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            super::TEXTURED_SHADE,
        );
        back(&mut paintings.surface, lo, split, fold, bottom);
    }
}

/// Foot the stone sill of a cabin. The shaded grass between the sill and
/// the lot edge stays with the terrain when the camera hides the walls.
pub(super) fn cabin_lawn(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    rect: [usize; 4],
    snow: bool,
) {
    let [left, top, width, depth] = rect;
    let (west, _, north, _) = grid.bounds(left, top);
    let (_, east, _, south) = grid.bounds(left + width - 1, top + depth - 1);
    let (u, v) = (grid.tile_width, grid.tile_height);
    // Southwest source origin. Leave a full step in front of the doorway.
    footings::contact(
        &mut mesh.solid,
        [west + 0.30 * u, east - 0.30 * u, north + 0.40 * v, south - 0.99 * v],
        [west, east, north, south],
        [u, v],
        true,
        snow,
    );
    plinth_covered(mesh, grid, rect, true, snow);
}

/// Cover the fallback source lawn even when the camera reveals a doorway.
/// The base takes the same terrace offset as the house, but stays below the
/// reveal group along with the surrounding street and terrain.
pub(super) fn plinth(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    rect: [usize; 4],
    grass: bool,
) {
    plinth_covered(mesh,grid,rect,grass,false);
}

// The authenticated lot's lawn is an exposed ground surface, including
// when the building cutaway opens. In live snow the same climate that coats
// its roof must also coat this plinth. Preserve stone detailing, bounds,
// sill elevation and all native footing; no material change in clear weather.
fn plinth_covered(
    mesh:&mut TerrainMeshData,grid:&GridGeometry,
    [left,top,width,depth]:[usize;4],grass:bool,snow:bool,
) {
    let (west, _, north, _) = grid.bounds(left, top);
    let (_, east, _, south) = grid.bounds(left + width - 1, top + depth - 1);
    let (u, v) = (grid.tile_width, grid.tile_height);
    let lawn = if snow {[0.74,0.82,0.885]} else {[0.273, 0.346, 0.117]};
    let mortar = [0.35, 0.248, 0.183];
    modeled_interiors::architecture_box(
        &mut mesh.solid,
        [west, east, 0., 0.045 * v, north, south],
        if grass { lawn } else { mortar },
    );
    let stone = [
        [0.548, 0.389, 0.256],
        [0.498, 0.357, 0.234],
        [0.523, 0.375, 0.251],
    ];
    #[expect(
        clippy::approx_constant,
        reason = "the green channel is a paint sample"
    )]
    let edging = if snow {[[0.68,0.77,0.84],[0.72,0.80,0.865],[0.77,0.84,0.90]]} else {[
        [0.218, 0.281, 0.097],
        [0.239, 0.308, 0.11],
        [0.245, 0.318, 0.115],
    ]};
    for row in 0..depth {
        let z = north + row as f32 * v;
        let mut col = 0;
        while col < width {
            let span = if row % 2 == 0 && col == 0 {
                1
            } else {
                2.min(width - col)
            };
            let x = west + col as f32 * u;
            if !grass || row == 0 || col == 0 || col + span == width {
                let palette = if grass { edging } else { stone };
                let gap = if grass { 0. } else { 0.012 };
                let (a, b) = (x + gap * u, x + (span as f32 - gap) * u);
                let (n, s) = (z + gap * v, z + (1. - gap) * v);
                let y = 0.062 * v;
                let [r, g, b_tone] = palette[(col + row * 2) % 3];
                super::append_solid_quad(
                    &mut mesh.solid,
                    [[a, y, n], [a, y, s], [b, y, s], [b, y, n]],
                    [0., 1., 0.],
                    [r, g, b_tone, 1.],
                );
            }
            col += span;
        }
    }
    if let Some(building) = mesh.rigid_buildings.last_mut() {
        building.vertices.end = mesh.solid.positions.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city_lights;
    use crate::scenery_finish::SOURCE_PAINT_UV;

    #[test]
    fn exposed_grass_plinth_coating_preserves_exact_footing_and_geometry() {
        let grid=GridGeometry{width:8,height:8,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut warm=TerrainMeshData::default();let mut cold=TerrainMeshData::default();
        plinth_covered(&mut warm,&grid,[0,2,8,6],true,false);
        plinth_covered(&mut cold,&grid,[0,2,8,6],true,true);
        assert_eq!(warm.solid.positions,cold.solid.positions);assert_eq!(warm.solid.indices,cold.solid.indices);
        assert_eq!(warm.solid.normals,cold.solid.normals);
        assert!(warm.solid.colors.iter().any(|c|c[1]>c[0]&&c[2]<0.2));
        assert!(cold.solid.colors.iter().all(|c|c[2]>=c[1]&&c[1]>=c[0]));
        assert!(cold.solid.colors.iter().zip(&cold.solid.normals).filter(|(_,n)|n[1]>0.99).all(|(c,_)|c[0]>0.64&&c[2]>0.8));
        assert!(cold.solid.positions.iter().all(|p|p[0]>=0.&&p[0]<=64.&&p[2]>=16.&&p[2]<=64.&&p[1]<=0.5));
    }
    #[test]
    fn atlas_pigment_and_lamps_stay_separate_from_live_map_paint() {
        let mut mesh = super::super::SurfaceMeshData::default();
        for (key, glow) in [
            ("station", true),
            ("cottage", true),
            ("lighthouse", true),
            ("lamp", true),
            ("liftBridge", false),
            ("laker", false),
        ] {
            let first = mesh.uvs.len();
            assert!(atlas_art::append(&mut mesh, key, [0.; 3], [12.; 3], 0.));
            let uvs = &mesh.uvs[first..];
            assert!(uvs.contains(&ATLAS_PAINT_UV), "{key}");
            assert!(!uvs.contains(&SOURCE_PAINT_UV), "{key}");
            let mut has_glow = false;
            for &uv in uvs {
                if uv != ATLAS_PAINT_UV {
                    assert!(city_lights::source_window_tag(uv), "{key}");
                    assert_eq!(uv[0], first as f32 / 16_777_216., "{key}");
                    has_glow = true;
                }
            }
            assert_eq!(has_glow, glow, "{key}");
        }
        assert!(!city_lights::collect(&mesh).is_empty());
    }

    #[test]
    fn all_street_models_accept_their_finish_without_repainting_glass() {
        let paint = finish("MnStPaul", [5, 39]);
        assert_ne!(paint.siding, finish("MnStPaul", [11, 39]).siding);
        for house in [COTTAGE, MARKET, BAKERY, BOATHOUSE, INN] {
            let mut mesh = TerrainMeshData::default();
            assert!(atlas_art::append(
                &mut mesh.solid,
                house.key,
                [0.; 3],
                [1.; 3],
                0.
            ));
            let original = mesh.solid.colors.clone();
            finish_paint(&mut mesh, house, 0, Some(paint), true);
            let mut walls = 0;
            let mut frost = 0;
            for (i, old) in original.iter().enumerate() {
                let color = mesh.solid.colors[i];
                if color == *old {
                    continue;
                }
                assert_eq!(mesh.solid.uvs[i], ATLAS_PAINT_UV);
                if color[..3] == paint.siding {
                    walls += 1;
                } else if color[2] > 0.8 {
                    assert!(mesh.solid.normals[i][1] > 0.55);
                    frost += 1;
                }
            }
            assert!(walls >= 100 && frost >= 100, "{}", house.key);
        }
    }

    #[test]
    fn planter_fits_the_sign_strip_and_stays_under_a_hundred_quads() {
        for snow in [false, true] {
            let mut out = super::super::SurfaceMeshData::default();
            planter(&mut out, 0., -0.685, 0.87, 1., [1., 0.4, 0.1], snow);
            assert!((40..100).contains(&(out.positions.len() / 4)));
            assert!(out.uvs.iter().all(|&uv| uv == ATLAS_PAINT_UV));
            assert_eq!(out.indices.len() / 6, out.positions.len() / 4);
            for (&[x, y, z], &n) in out.positions.iter().zip(&out.normals) {
                assert!(x.abs() < 0.87 && (0.04..1.1).contains(&y));
                assert!((-1.12..-0.25).contains(&z));
                assert!(Vec3::from_array(n).is_normalized());
            }
        }
    }

    #[test]
    fn shop_and_home_drawings_work_independently_of_the_town_address() {
        for town in [
            "MnBemidji",
            "MnBrainerd",
            "MnDetroitLakes",
            "MnDuluth",
            "MnEly",
            "MnGrandMarais",
            "MnGrandRapids",
            "MnInternationalFalls",
            "MnMankato",
            "MnMinneapolis",
            "MnMoorhead",
            "MnRochester",
            "MnStCloud",
            "MnStPaul",
            "MnWinona",
            "MnR06C00R01",
            "MnR15C00R00",
        ] {
            for door in [[3, 5], [19, 29]] {
                assert_eq!(
                    frontage(Style::Market, town, door, 8, 8).unwrap().key,
                    "market"
                );
                assert_eq!(
                    frontage(Style::Timber, town, door, 8, 6).unwrap().key,
                    "cottage"
                );
                for style in [
                    Style::Clinic,
                    Style::Gym,
                    Style::Warehouse,
                    Style::Fair,
                    Style::Lodge,
                ] {
                    assert!(frontage(style, town, door, 8, 8).is_none());
                }
            }
        }
        assert!(frontage(Style::Timber, "MnRochester", [23, 9], 8, 8).is_none());
        assert!(frontage(Style::Timber, "MnLeechLake", [9, 35], 8, 6).is_none());
        assert!(frontage(Style::Market, "MnWinonaMart", [7, 23], 8, 8).is_none());
        assert!(frontage(Style::Market, "GoldenrodCity", [7, 23], 8, 8).is_none());
    }

    #[test]
    fn connected_lots_keep_every_face_and_sign_with_the_original_threshold() {
        let grid = GridGeometry {
            width: 24,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -112.,
            origin_z: -96.,
        };
        for (house, label, width, depth, door) in [
            (STATION, "northstar/glacier-station", 8, 8, 3),
            (BAKERY, "northstar/street-front", 8, 4, 3),
            (MARKET, "northstar/street-front", 8, 8, 3),
            (BOATHOUSE, "northstar/street-front", 8, 6, 3),
            (COTTAGE, "northstar/street-front", 12, 6, 7),
            (INN, "northstar/street-front", 16, 12, 9),
            (MARKET, "northstar/street-front", 12, 8, 5),
            (MARKET, "northstar/street-front", 8, 8, 5),
        ] {
            let mut mesh = TerrainMeshData::default();
            let lot = Lot {
                grid: &grid,
                rect: [6, 4, width, depth],
                entrance: door,
            };
            let mut paintings = northstar::Paintings::default();
            assert!(lot.place(&mut mesh, &mut paintings, house, label, 4, None));
            paintings.finish(&mut mesh);
            let (west, _, north, _) = grid.bounds(6, 4);
            let (_, east, _, south) = grid.bounds(5 + width, 3 + depth);
            let (x, _, z, _) = grid.bounds(6 + door, 3 + depth);
            assert_eq!(mesh.cutaway_links, [(0, 0)]);
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(x, z));
            assert_eq!(mesh.rigid_paint[0].doorway, Vec2::new(x, z));
            assert_eq!(
                mesh.rigid_buildings[0].vertices,
                0..mesh.solid.positions.len()
            );
            assert_eq!(mesh.rigid_paint[0].vertices, 0..12);
            assert!(
                mesh.textured
                    .uvs
                    .iter()
                    .flatten()
                    .all(|v| (0.0..=1.0).contains(v)),
                "{} sign lost its live map coordinates",
                house.key
            );
            for p in mesh.solid.positions.iter().chain(&mesh.textured.positions) {
                assert!(
                    (west..=east).contains(&p[0]) && (north..=south).contains(&p[2]),
                    "{} outside its own footprint at {p:?}",
                    house.key,
                );
            }
        }
    }
}
