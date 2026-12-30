//! Brainerd's homes and trail café share a ten by eight floor. Each
//! arrangement belongs to one room and one complete set of solid cells.
//! The Blender studio uses these placements too.

use std::sync::LazyLock;

use bevy::math::{Quat, Vec3};
use serde::Deserialize;

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, finish, floor_material, hatchery, link, plans};
use crate::mesh::housewares::{self, Suite};

#[derive(Deserialize)]
struct Room {
    map: String,
    // Row-major native metatiles. A live replacement invalidates just
    // the affected fixture, including all its connected sections.
    blocks: [u8; 20],
    floor: u8,
    rugs: Vec<[usize; 4]>,
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    rect: [usize; 4],
    pieces: Vec<Part>,
    tank: Option<hatchery::Display>,
}

/// Library, object, offset in source pixels from the center of the
/// footprint (+Z faces the door), rotation about Y, uniform scale.
#[derive(Deserialize)]
struct Part(Suite, String, [f32; 3], f32, f32);

static ROOMS: LazyLock<Vec<Room>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("pine_camp.json"))
        .expect("authored Brainerd furniture placements")
});

fn contains([x0, z0, width, depth]: [usize; 4], x: usize, z: usize) -> bool {
    (x0..x0 + width).contains(&x) && (z0..z0 + depth).contains(&z)
}

pub(super) fn owns(map: &str) -> bool {
    map.starts_with("MnBrainerd") && ROOMS.iter().any(|room| room.map == map)
}

pub(super) fn extend(all: &mut Vec<Plan>) {
    for room in ROOMS.iter() {
        let mut rows = Vec::with_capacity(8);
        for z in 0..8 {
            let mut row = String::with_capacity(30);
            for x in 0..10 {
                let block = room.blocks[z / 2 * 5 + x / 2];
                let occupied = room.groups.iter().any(|g| contains(g.rect, x, z));
                row.push_str(&format!("{block:02x}{}", if occupied { 'D' } else { '.' }));
            }
            rows.push(row);
        }
        all.push(Plan {
            map: room.map.clone(),
            bank: "house".into(),
            width: 10,
            height: 8,
            style: "pine-camp".into(),
            rows,
        });
    }
}

/// Preserve the native upholstery patterns and both halves of the exit.
pub(super) fn floor(map: &str, x: usize, z: usize) -> Option<u8> {
    if !map.starts_with("MnBrainerd") || (z == 7 && matches!(x, 4 | 5)) {
        return None;
    }
    let room = ROOMS.iter().find(|room| room.map == map)?;
    if room.rugs.iter().any(|&rug| contains(rug, x, z)) {
        return None;
    }
    Some(room.floor)
}

impl Group {
    fn owns(&self, plot: &Plot) -> bool {
        contains(self.rect, plot.x, plot.z)
    }

    fn draw(&self, k: &mut Kit<'_>) {
        if let Some(stock) = self.tank {
            hatchery::small_tank(k, stock);
        }
        let at = Vec3::from_array(k.point([8., 0.12, 8.]));
        let unit = housewares::unit(k.grid);
        for Part(suite, name, offset, yaw, size) in &self.pieces {
            let pos = at + unit * Vec3::from_array(*offset);
            let rot = Quat::from_rotation_y(*yaw);
            if matches!(suite, Suite::LakeViews) {
                suite.view(&mut k.mesh.solid, name, pos, unit * *size, rot);
            } else {
                suite.attach(&mut k.mesh.solid, name, pos, unit * *size, rot);
            }
        }
    }
}

pub(super) fn prune_partial(p: &Plan, g: &GridGeometry, plots: &mut Vec<Plot>, reserved: &mut [bool]) {
    if p.style != "pine-camp" {
        return;
    }
    let Some(room) = ROOMS.iter().find(|room| room.map == p.map) else { return };
    for group in &room.groups {
        let [_, _, w, h] = group.rect;
        if plots.iter().filter(|plot| group.owns(plot)).count() == w * h
            && group.pieces.iter().all(|Part(suite, name, ..)| suite.has(name))
        {
            continue;
        }
        plots.retain(|plot| {
            if !group.owns(plot) {
                return true;
            }
            for i in plot.indices(g.width) {
                reserved[i] = false;
            }
            false
        });
    }
}

/// Fit a complete assembly only after all of its movement squares survive
/// source recognition and earlier ownership. Keep the floor during cutaway.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) -> bool {
    let Some(plan) = plots.first().map(|plot| &plans()[plot.plan]) else { return false };
    if plan.style != "pine-camp" {
        return false;
    }
    let Some(room) = ROOMS.iter().find(|room| room.map == plan.map) else { return false };
    for group in &room.groups {
        let [_, _, width, depth] = group.rect;
        let owned: Vec<_> = plots.iter().filter(|plot| group.owns(plot)).collect();
        if owned.len() != width * depth || owned.iter().any(|plot| {
            plot.indices(grid.width).iter().any(|&i| claimed[i] || mesh.authored_cells[i].is_some())
        }) {
            continue;
        }
        let mut k = link::model(mesh, grid, &owned, finish(&plan.style));
        floor_material::furnishing_base(&mut k, width, depth);
        let start = k.mesh.solid.positions.len();
        group.draw(&mut k);
        let span = start..k.mesh.solid.positions.len();
        if span.is_empty() {
            continue;
        }
        mesh.solid.cutaway_ranges.push(span.clone());
        mesh.depth_coverage_solid_ranges.push(span);
        for plot in owned {
            for i in plot.indices(grid.width) {
                claimed[i] = true;
                mesh.authored_cells[i] = Some("northstar/room-relief");
                mesh.footing_heights[i] = 0.;
            }
        }
    }
    true
}
