//! Fit the timber walls and workstations to the interior edge of each
//! shop. The dark packing around the drawing is outside the room.
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualWorldFrame, timber::Pane};

use super::{GridGeometry, Kit, Plot, TerrainMeshData, finish, link, plans};
use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::mothlight::windows;
use crate::mesh::northstar_walls::wall_range;
use crate::scenery_finish::ATLAS_PAINT_UV;

struct Shop {
    // Half-open floor bounds in movement squares.
    bounds: [usize; 4],
    wood: &'static str,
    windows: &'static [(usize, u8, &'static str)],
}

fn shop(map: &str) -> Option<Shop> {
    Some(match map {
        "MnMankatoBakery" => Shop {
            bounds: [2, 2, 22, 10],
            wood: "Craft",
            windows: &[(6, 2, "woodView2x0"), (10, 4, "riverView4x0"), (20, 2, "woodView2x1")],
        },
        "MnMankatoPress" => Shop {
            bounds: [0, 0, 20, 8],
            wood: "Pine",
            windows: &[(4, 3, "riverView3x1")],
        },
        "MnMinneapolisToolWorkshop" => Shop {
            bounds: [0, 0, 22, 8],
            wood: "Lake",
            windows: &[(3, 4, "cityView4x1")],
        },
        "MnMinneapolisPatternStudio" => Shop {
            bounds: [0, 0, 18, 8],
            wood: "Craft",
            windows: &[(3, 3, "cityView3x0"), (12, 4, "riverView4x0")],
        },
        "MnMinneapolisFieldClub" => Shop {
            bounds: [0, 0, 18, 10],
            wood: "Pine",
            windows: &[(3, 4, "woodView4x1"), (7, 3, "riverView3x0")],
        },
        "MnMinneapolisMusicRoom" => Shop {
            bounds: [0, 0, 18, 14],
            wood: "Lake",
            windows: &[(0, 3, "cityView3x1"), (9, 3, "cityView3x0")],
        },
        "MnMinneapolisArtsStudio" => Shop {
            bounds: [0, 0, 18, 8],
            wood: "Craft",
            windows: &[(3, 4, "riverView4x1"), (8, 4, "cityView4x0")],
        },
        "MnMinneapolisPrintShop" => Shop {
            bounds: [0, 0, 16, 8],
            wood: "Lake",
            windows: &[(3, 2, "cityView2x1")],
        },
        "MnMinneapolisCommunityKitchen" => Shop {
            bounds: [0, 0, 18, 8],
            wood: "Pine",
            windows: &[(1, 4, "cityView4x2"), (8, 4, "riverView4x2")],
        },
        "MnMankatoCampusHall" => Shop {
            bounds: [2, 2, 22, 10],
            wood: "Pine",
            windows: &[(4, 2, "woodView2x0"), (10, 3, "riverView3x0"), (20, 2, "woodView2x1")],
        },
        "MnStPaulEastWorkshop" => Shop {
            bounds: [0, 0, 22, 12],
            wood: "Craft",
            windows: &[(2, 4, "domeView4x1"), (14, 2, "cityView2x0")],
        },
        "MnRochesterTeaHouse" => Shop {
            bounds: [0, 0, 8, 8],
            wood: "Craft",
            windows: &[],
        },
        _ => return None,
    })
}

pub(super) fn openings(map: &str) -> impl Iterator<Item = (f32, f32)> {
    shop(map).into_iter().flat_map(|shop| {
        let z = shop.bounds[1] as f32 + 0.5;
        shop.windows.iter().map(move |&(x, width, _)| (x as f32 + f32::from(width) * 0.5, z))
    })
}

pub(super) fn floor(map: &str, x: usize) -> u8 {
    match map {
        "MnMankatoBakery" if x >= 14 => 5,
        "MnMinneapolisCommunityKitchen" if x >= 8 => 5,
        "MnMankatoCampusHall" if x < 14 => 2,
        "MnStPaulEastWorkshop" if x < 15 => 1,
        "MnMankatoCampusHall" | "MnStPaulEastWorkshop" => 5,
        "MnMinneapolisMusicRoom" => 1,
        "MnMinneapolisPatternStudio" if x >= 12 => 2,
        "MnMankatoPress" if x >= 14 => 2,
        "MnMankatoPress" | "MnMinneapolisPrintShop" => 1,
        "MnMinneapolisToolWorkshop" if x >= 16 => 5,
        "MnMinneapolisToolWorkshop" => 2,
        _ => 0,
    }
}

pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
) -> bool {
    let Some(shop) = shop(&frame.map_id) else { return false };
    if !mesh.authored_cells.contains(&Some("northstar/room-relief")) {
        return false;
    }
    let [l, n, r, s] = shop.bounds;
    let origin = Vec3::new(
        grid.origin_x - frame.grid_origin.x as f32 * grid.tile_width,
        0.,
        grid.origin_z - frame.grid_origin.y as f32 * grid.tile_height,
    );
    let unit = housewares::unit(grid);
    let at = |x: usize, z: usize| origin + unit * Vec3::new(x as f32 * 16., 0., z as f32 * 16.);
    let west = at(l, n);
    let east = at(r, s);
    let north = [0., 1., west.z];
    let post = match shop.wood {
        "Pine" => "PinePost",
        "Lake" => "LakePost",
        _ => "CraftPost",
    };

    // The nurse's intact bridge window and pair of lanterns fill row zero.
    let mut x = if frame.map_id.as_ref() == "MnRochesterTeaHouse" { r } else { l };
    while x < r {
        let first = mesh.solid.positions.len();
        if let Some(&(_, width, view)) = shop.windows.iter().find(|&&(u, _, _)| x == u)
            && let Some(bay) = windows::assemble(Pane { width, view, column: 0 })
        {
            let center = at(x, n) + unit * Vec3::new(8. * f32::from(width), 0., 8.);
            bay.place(&mut mesh.solid, center, unit, Quat::IDENTITY);
            x += usize::from(width);
        } else {
            let pos = at(x, n) + Vec3::X * (8. * unit.x);
            Suite::Panelling.attach(&mut mesh.solid, shop.wood, pos, unit, Quat::IDENTITY);
            if x % 2 == 0 {
                Suite::Panelling.attach(&mut mesh.solid, post, at(x, n), unit, Quat::IDENTITY);
            }
            x += 1;
        }
        wall_range(mesh, first, north);
    }

    for (x, turn, plane) in [(l, FRAC_PI_2, [1., 0., west.x]), (r, -FRAC_PI_2, [-1., 0., -east.x])] {
        let rot = Quat::from_rotation_y(turn);
        for z in n..s {
            let first = mesh.solid.positions.len();
            let pos = at(x, z) + Vec3::Z * (8. * unit.z);
            Suite::Panelling.attach(&mut mesh.solid, shop.wood, pos, unit, rot);
            if z % 2 == 0 {
                Suite::Panelling.attach(&mut mesh.solid, post, at(x, z), unit, rot);
            }
            wall_range(mesh, first, plane);
        }
    }
    for x in l..r {
        if frame.boundary_warps.iter().any(|w| w.x == x as i32 && w.y >= s as i32 - 1) {
            continue;
        }
        let first = mesh.solid.positions.len();
        let pos = at(x, s) + Vec3::X * (8. * unit.x);
        Suite::Panelling.attach(&mut mesh.solid, shop.wood, pos, unit, Quat::from_rotation_y(PI));
        wall_range(mesh, first, [0., -1., -east.z]);
    }
    true
}

// All fitting coordinates use native pixels, including on multi-square
// counters. Each station has an independent occlusion range.
pub(super) fn station(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    role: u8,
    rect: [usize; 4],
    build: impl FnOnce(&mut Kit<'_>),
) {
    let Some(group) = link::group(mesh, grid, plots, role, rect) else { return };
    let mut k = link::model(mesh, grid, &group, finish(&plans()[group[0].plan].style));
    k.scale = housewares::unit(grid).to_array();
    let start = k.mesh.solid.positions.len();
    build(&mut k);
    let end = k.mesh.solid.positions.len();
    if start < end && role != b'f' {
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}

pub(super) fn paint(k: &mut Kit<'_>, build: impl FnOnce(&mut Kit<'_>)) {
    let start = k.mesh.solid.positions.len();
    build(k);
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
}

pub(super) fn prop(k: &mut Kit<'_>, suite: Suite, name: &'static str, at: [f32; 3], scale: f32) {
    turned(k, suite, name, at, 0., scale);
}

pub(super) fn turned(
    k: &mut Kit<'_>,
    suite: Suite,
    name: &'static str,
    at: [f32; 3],
    angle: f32,
    scale: f32,
) {
    let center = Vec3::from_array(k.point([0., 0.125, 0.]));
    let unit = Vec3::from_array(k.scale);
    Prop::new(suite, name, at).turned(angle, scale).install(&mut k.mesh.solid, center, unit);
}

pub(super) fn furnish(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if p.style != "trade" {
        return;
    }
    let map = p.map.as_str();
    rug(mesh, grid, plots, map);
    let mut fit = |rect, build: fn(&mut Kit<'_>)| station(mesh, grid, plots, b'W', rect, build);
    match map {
        "MnMankatoPress" => {
            fit([7, 1, 1, 1], |k| prop(k, Suite::Study, "receiver", [8., 0., 6.], 1.));
            fit([14, 0, 6, 2], super::printworks::masthead);
        }
        "MnMinneapolisToolWorkshop" => {
            fit([2, 1, 1, 1], |k| prop(k, Suite::Library, "folders", [8., 0., 8.], 1.));
            fit([7, 1, 1, 1], |k| prop(k, Suite::BenchTools, "grille", [8., 0., 8.], 1.));
            fit([16, 0, 6, 2], super::printworks::parts_wall);
        }
        "MnMinneapolisArtsStudio" | "MnMinneapolisPrintShop" => {
            fit([0, 1, 3, 1], |k| {
                for (x, name) in [(8., "mixedBooks"), (24., "cardFile"), (40., "folders")] {
                    prop(k, Suite::Library, name, [x, 0., 5.], 1.);
                }
            });
            fit([0, 6, 1, 2], super::printworks::entry);
            if map == "MnMinneapolisArtsStudio" {
                fit([12, 0, 6, 2], super::printworks::panorama);
                fit([7, 4, 1, 2], |k| turned(k, Suite::Library, "books", [8., 0., 16.], -FRAC_PI_2, 1.));
                fit([7, 6, 1, 2], |k| turned(k, Suite::Library, "LowMixed", [8., 0., 16.], -FRAC_PI_2, 1.));
            } else {
                fit([5, 1, 1, 1], |k| prop(k, Suite::Library, "cardFile", [8., 0., 5.], 1.));
                fit([7, 1, 1, 1], |k| prop(k, Suite::Study, "receiver", [8., 0., 5.], 1.));
                fit([6, 2, 2, 4], super::printworks::partition);
                fit([5, 3, 1, 2], |k| turned(k, Suite::Library, "LowBooks", [8., 0., 8.], -FRAC_PI_2, 1.));
                fit([4, 4, 1, 1], |k| prop(k, Suite::BenchTools, "toolsTable", [8., 0., 8.], 1.));
            }
        }
        _ => {}
    }
}

// Turn the small woven motifs in the flat drawing into independent mats.
// They stay visible when the player's camera hides a nearby counter.
fn rug(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot], map: &str) {
    const MUG: [u16; 9] = [0x044, 0x088, 0, 0x3fe, 0x203, 0x206, 0x104, 0x0f8, 0x3fe];
    const QUILL: [u16; 9] = [0x00f, 0x01b, 0x037, 0x06e, 0x05c, 0x038, 0x040, 0x080, 0x3f8];
    const GEAR: [u16; 9] = [0x030, 0x1fe, 0x186, 0x0a4, 0x1ce, 0x0a4, 0x186, 0x1fe, 0x030];
    const BRUSH: [u16; 9] = [0x006, 0x00c, 0x018, 0x030, 0x060, 0x0f0, 0x0b0, 0x130, 0x1e0];
    const LEAF: [u16; 9] = [0x03f, 0x07f, 0x0f7, 0x1ef, 0x1df, 0x1be, 0x17c, 0x0c0, 0x100];
    const NOTE: [u16; 9] = [0x00f, 0x0ff, 0x088, 0x088, 0x088, 0x0f8, 0x1f8, 0x380, 0x380];
    const STAR: [u16; 9] = [0x030, 0x132, 0x0fc, 0x078, 0x3ff, 0x078, 0x0fc, 0x132, 0x030];
    let (left, row, ground, icon) = match map {
        "MnMinneapolisPatternStudio" => (7, 2, [0.44, 0.028, 0.11], STAR),
        "MnMinneapolisFieldClub" => (5, 6, [0.038, 0.20, 0.15], LEAF),
        "MnMinneapolisMusicRoom" => (4, 1, [0.31, 0.014, 0.052], NOTE),
        "MnMankatoBakery" => (5, 4, [0.49, 0.019, 0.046], MUG),
        "MnMankatoPress" => (2, 2, [0.028, 0.093, 0.227], QUILL),
        "MnMinneapolisToolWorkshop" => (1, 2, [0.39, 0.047, 0.017], GEAR),
        "MnMinneapolisArtsStudio" => (2, 2, [0.22, 0.042, 0.22], BRUSH),
        _ => return,
    };
    station(mesh, grid, plots, b'f', [left, row, 4, 2], |k| paint(k, |k| {
        let edge = [0.043, 0.018, 0.03];
        let flax = [0.97, 0.75, 0.46];
        let gold = [0.97, 0.46, 0.054];
        let mut stitch = |x: f32, z: f32, w: f32, h: f32, y: f32, ink| {
            k.face([[x, y, z], [x, y, z + h], [x + w, y, z + h], [x + w, y, z]], ink);
        };
        for (i, c) in [edge, ground, flax, ground, gold, ground].into_iter().enumerate() {
            let a = i as f32;
            stitch(4. + a, 1. + a, 56. - 2. * a, 30. - 2. * a, 0.17 + 0.032 * a, c);
        }
        for i in 0..10 {
            for x in [1., 60.] {
                stitch(x, 2. + 2.95 * i as f32, 3., 1.24, 0.17, flax);
            }
        }
        for x in [14., 48.] {
            for j in -3_i32..=3 {
                let half = (3 - j.abs()) as f32;
                stitch(x - half, 15. + 2. * j as f32, 2. + 2. * half, 2., 0.39, gold);
            }
            stitch(x, 14., 2., 4., 0.43, edge);
        }
        for (r, bits) in icon.iter().enumerate() {
            for i in 0..10 {
                if bits & (512 >> i) != 0 {
                    stitch(22. + i as f32 * 2., 7. + r as f32 * 2., 2., 2., 0.39, flax);
                }
            }
        }
    }));
}
pub(super) fn fitted(map: &str) -> bool {
    map != "MnRochesterTeaHouse" && shop(map).is_some()
}

// Most expanded sheets include a dark strip beyond their built edge.
// Keep the door arrows and the short recessed entry in both Mankato rooms.
pub(super) fn edge(map: &str, x: usize, z: usize) -> u8 {
    let Some(Shop { bounds: [l, n, r, s], .. }) = shop(map) else { return b'.' };
    if matches!(map, "MnMankatoCampusHall" | "MnMankatoBakery") && matches!(x, 8 | 9) && z >= s {
        return if z == s { b'f' } else { b'.' };
    }
    if (l..r).contains(&x) && (n..s).contains(&z) { b'.' } else { b'v' }
}

