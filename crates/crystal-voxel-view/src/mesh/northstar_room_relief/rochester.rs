//! Original movement squares own each model and the floor beneath it.
//! The cutaway camera can hide a bench without hiding its rug.
use crystal_render_api::rochester_homes::{HOMES, Household};

use super::trade_walls::{self, paint, prop, turned};
use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, finish, link, plans, shore_bakery};
use crate::mesh::housewares::Suite;
use std::f32::consts::FRAC_PI_2;

mod furniture;
mod weave;
pub(super) mod workshop;
pub(super) use weave::carpet;

const IRON: Paint = [0.04, 0.034, 0.065];
const WALNUT: Paint = [0.19, 0.065, 0.043];
const OAK: Paint = [0.46, 0.18, 0.067];
const HONEY: Paint = [0.82, 0.45, 0.18];
const GOLD: Paint = [0.98, 0.56, 0.085];
const PAPER: Paint = [0.95, 0.85, 0.64];
const MILK: Paint = [0.89, 0.93, 0.87];
const RED: Paint = [0.81, 0.048, 0.045];
const SKY: Paint = [0.26, 0.63, 0.76];
const JADE: Paint = [0.018, 0.32, 0.25];
const NAVY: Paint = [0.038, 0.115, 0.26];
const LILAC: Paint = [0.48, 0.26, 0.64];

pub(super) fn extend(all: &mut Vec<Plan>) {
    all.extend(HOMES.iter().map(|home| {
        let width = home.rows[0].len();
        let rows = (0..home.rows.len())
            .map(|z| {
                (0..width)
                    .map(|x| {
                        let block = home.blocks[z / 2 * (width / 2) + x / 2];
                        let role = char::from(home.relief(x, z).unwrap_or(b'.'));
                        format!("{block:02x}{role}")
                    })
                    .collect()
            })
            .collect();
        Plan {
            map: home.map.to_owned(),
            bank: home.bank.to_owned(),
            width,
            height: home.rows.len(),
            style: "rochester-home".to_owned(),
            rows,
        }
    }));
}

pub(super) fn trim(k: &mut Kit<'_>, p: &Plan) {
    let first = k.mesh.solid.positions.len();
    let (x, z) = (k.plot.x, k.plot.z);
    if x == 0 || x + 1 == p.width {
        let a = if x == 0 { 0. } else { 15. };
        let height = if z == 1 {
            17.
        } else if z + 2 < p.height {
            9.
        } else {
            2.
        };
        k.block([a, a + 1., 0., height, 0., 16.], OAK);
        k.block([a - 0.15, a + 1.15, height, height + 0.55, 0., 16.], HONEY);
        k.block([a - 0.12, a + 1.12, 0.4, 1.1, 0., 16.], WALNUT);
        if height > 3. {
            k.block([a - 0.06, a + 1.06, 1.2, height - 0.8, 1., 15.], PAPER);
            k.block([a - 0.15, a + 1.15, 1.2, height - 0.8, 7.7, 8.3], HONEY);
        }
    }
    if z + 1 == p.height {
        k.block([0., 16., 0., 0.5, 15., 16.], OAK);
        k.block([0., 16., 0.5, 0.8, 15., 16.], HONEY);
    }
    k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(plan) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    let Some(home) = HOMES.iter().find(|h| h.map == plan.map) else {
        return;
    };
    let mut place = |rect: [usize; 4], draw: fn(&mut Kit<'_>)| {
        let Some(group) = link::group(mesh, g, plots, b'D', rect) else {
            return;
        };
        let mut k = link::model(mesh, g, &group, finish(&plan.style));
        // Use one native pixel per local unit even on multi-square furniture.
        k.scale[0] = g.tile_width / 8.;
        k.scale[2] = g.tile_height / 8.;
        // Preserve the occupied plot, but leave daylight around a piece of
        // furniture. A mounted bicycle fits inside two and a half squares.
        let scale = match (home.household, rect[0], rect[1]) {
            (Household::Bike, 8, 1) => 0.62,
            (Household::Bike, 11, 2) => 0.76,
            (Household::Bike, 7, 3) | (Household::Clerk, 1, 3) => 0.85,
            _ => 1.,
        };
        k.origin[0] += k.scale[0] * rect[2] as f32 * 8. * (1. - scale);
        k.origin[1] += k.scale[2] * rect[3] as f32 * 8. * (1. - scale);
        k.scale = k.scale.map(|s| s * scale);
        let first = k.mesh.solid.positions.len();
        draw(&mut k);
        let solid = &mut k.mesh.solid;
        solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        solid.cutaway_ranges.push(first..solid.positions.len());
    };
    match home.household {
        Household::Clerk => {
            place([0, 1, 2, 1], furniture::pantry);
            place([8, 1, 2, 3], furniture::blankets);
            place([1, 3, 2, 1], furniture::lunch);
        }
        Household::Patient => {
            place([0, 1, 2, 1], furniture::garden);
            place([8, 1, 2, 1], furniture::manuals);
            place([8, 2, 1, 2], furniture::stairs);
            place([9, 2, 1, 2], furniture::fern);
            place([1, 3, 1, 2], |k| furniture::bed(k, LILAC));
            place([2, 3, 1, 1], furniture::reading_light);
        }
        Household::Bike => {
            place([0, 1, 2, 1], furniture::manuals);
            place([8, 1, 4, 1], workshop::bicycle);
            place([11, 2, 1, 2], workshop::pump);
            place([7, 3, 2, 2], workshop::repair);
            place([0, 4, 1, 2], |k| furniture::bed(k, NAVY));
            place([0, 6, 1, 2], furniture::fern);
        }
        Household::Tea => tea_house(mesh, g, plots),
        Household::Camera => {} // Its plate cameras and easel live in camera_house.
    }
}

fn tea_house(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let mut place = |rect, build: fn(&mut Kit<'_>)| {
        trade_walls::station(mesh, grid, plots, b'D', rect, build);
    };
    place([0, 1, 2, 1], |k| {
        // A continuous corner top keeps the clock visible over the
        // seat. The reachable drawers open onto the aisle at (1, 2).
        paint(k, |k| {
            k.block([1., 16., 0., 17., 1., 15.], WALNUT);
            k.block([0.7, 16., 17., 18., 0.9, 15.4], OAK);
        });
        prop(k, Suite::Cabinetry, "sideboard", [24., 0., 8.], 1.);
        prop(k, Suite::Study, "clock", [9., 17.9, 7.], 0.9);
        prop(k, Suite::Stoneware, "jar", [24., 10., 8.], 0.95);
    });
    place([0, 2, 1, 2], |k| {
        turned(k, Suite::Parlor, "Seat", [8.25, 0., 16.], FRAC_PI_2, 0.96);
    });
    place([6, 1, 2, 1], |k| {
        paint(k, furniture::pantry);
    });
    place([6, 2, 2, 2], |k| {
        paint(k, |k| {
            k.block([1., 16., 0., 0.74, 0.8, 31.2], IRON);
            for i in 0..4 {
                let z = 1. + 7.5 * i as f32;
                k.block([1.4, 15.6, 0.74, 1., z, z + 7.1], [0.15, 0.13, 0.13]);
            }
            k.block([1., 1.4, 0.74, 1., 1., 31.], HONEY);
        });
        for node in ["Hearth", "Coals"] {
            turned(k, Suite::Hearth, node, [23., 0., 16.], -FRAC_PI_2, 0.97);
        }
    });
    place([4, 4, 2, 2], |k| {
        paint(k, |k| {
            furniture::bench(k, 32., JADE);
            shore_bakery::pie(k, 10., 8.86, 11., 6.3, [0.17, 0.035, 0.22]);
        });
        turned(k, Suite::Stoneware, "teapot", [23., 8.73, 11.], 0.34, 1.);
        for x in [9., 22.] {
            prop(k, Suite::Stoneware, "cup", [x, 8.73, 23.], 0.98);
        }
    });
    place([7, 4, 1, 2], |k| {
        turned(k, Suite::Library, "LowBooks", [9., 0., 8.], -FRAC_PI_2, 1.);
        turned(k, Suite::Library, "LowMixed", [9., 0., 24.], -FRAC_PI_2, 1.);
        prop(k, Suite::Library, "book", [9., 9.6, 16.], 0.91);
    });
    place([7, 6, 1, 2], |k| prop(k, Suite::Homestead, "Lamplight", [8., 0., 15.], 1.));
    place([0, 6, 1, 2], |k| paint(k, furniture::fern));
}
