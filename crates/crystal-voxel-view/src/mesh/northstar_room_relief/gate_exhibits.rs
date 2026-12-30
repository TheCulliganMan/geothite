//! Timber crossing halls. Work only on the solid squares declared by each
//! room. The badge check, desk actors and paired exits remain live.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::Pane;
use crystal_render_api::VisualWorldFrame;

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::mothlight::windows;

#[path = "gate_exhibits/displays.rs"]
mod displays;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gate {
    Headwaters,
    Cedar,
    Forest,
    Detroit,
}

impl Gate {
    fn at(p: &Plan) -> Option<Self> {
        if p.bank != "gate" || p.width != 10 {
            return None;
        }
        match (p.map.as_str(), p.height) {
            ("MnItascaGatehouse", 16) => Some(Self::Headwaters),
            ("MnGrandMaraisShoreGate", 12) => Some(Self::Cedar),
            ("MnTallTaleForestGate", 16) => Some(Self::Forest),
            ("MnR19DetroitGate", 8) => Some(Self::Detroit),
            _ => None,
        }
    }

    fn view(self) -> &'static str {
        match self {
            Self::Headwaters => "riverView4x0",
            Self::Cedar => "lakeView4x1",
            Self::Forest => "woodView4x1",
            Self::Detroit => "fieldView4x0",
        }
    }
}

pub(super) fn is_checkpoint(p: &Plan) -> bool {
    Gate::at(p).is_some()
}

/// The floor pass carries the boards right under each cabinet. Keep the
/// original six title glyphs together, above the real clerk's line of sight.
pub(super) fn base(k: &mut Kit<'_>, p: &Plan) -> bool {
    let Some(gate) = Gate::at(p) else { return false };
    let (x, z) = (k.plot.x, k.plot.z);
    if z == 0 && gate != Gate::Detroit && (2..8).contains(&x) {
        k.front([0., 16., 22.754, 38.754, 13.161]);
    }
    if z >= 10 && z + 2 < p.height && k.plot.role == b'W' && !(2..8).contains(&x)
        && !(z >= 12 && x < 2 && gate == Gate::Headwaters)
    {
        let start = if x < 2 { 0. } else { 13. };
        if x == 0 || x == 9 {
            k.block([start, start + 3., 0.1, 4.9, 0., 16.], [0.23, 0.099, 0.046]);
            k.block([start, start + 3., 4.9, 5.57, 0., 16.], [0.49, 0.23, 0.11]);
        }
    }
    true
}

type Area = [usize; 4];

fn inside([x, z, width, height]: Area, plot: &Plot) -> bool {
    (x..x + width).contains(&plot.x) && (z..z + height).contains(&plot.z)
}

#[derive(Clone, Copy)]
struct Picture {
    name: &'static str,
    height: f32,
}

impl Picture {
    fn opening(self) -> Option<windows::Opening> {
        windows::assemble(Pane { view: self.name, width: 4, column: 0 })
    }
}

type Place<'a> = dyn FnMut(u8, Area, &[Prop], Option<Picture>) + 'a;

fn fittings(gate: Gate, put: &mut Place<'_>) {
    let desk = |name: &'static str, x| Prop::new(Suite::CrossingDesk, name, [x, 11.818, 0.]);
    let join = [Prop::new(Suite::CrossingDesk, "Join", [0.; 3])];
    if gate == Gate::Detroit {
        // Facing each other, with a single-square return at both ends.
        for (x, end, turn, view) in [
            (1, 0, FRAC_PI_2, gate.view()),
            (8, 9, -FRAC_PI_2, "woodView4x0"),
        ] {
            let window = Picture { name: view, height: 1. };
            put(b'W', [if x == 1 { 0 } else { 6 }, 0, 4, 1], &[], Some(window));
            for z in [2, 5] {
                put(b'D', [end, z, 1, 1], &join, None);
            }
            put(
                b'D',
                [x, 2, 1, 4],
                &[
                    Prop::new(Suite::CrossingDesk, "Booth", [0.; 3]).turned(turn, 1.),
                    Prop::new(Suite::CrossingDesk, "Bell", [0., 11.818, 24.]).turned(turn, 0.94),
                    Prop::new(Suite::CrossingDesk, "Notes", [0., 11.818, -22.]).turned(turn, 1.),
                ],
                None,
            );
        }
        return;
    }

    put(
        b'W',
        [2, 0, 6, 1],
        &[Prop::new(Suite::Gatehouse, "Transom", [0.; 3])],
        Some(Picture { name: gate.view(), height: 0.718 }),
    );
    for x in [2, 7] {
        put(b'W', [x, 1, 1, 1], &join, None);
        put(b'D', [x, 2, 1, 1], &join, None);
    }
    put(
        b'D',
        [2, 3, 6, 1],
        &[
            Prop::new(Suite::CrossingDesk, "Counter", [0.; 3]),
            if gate == Gate::Forest {
                Prop::new(Suite::Study, "lamp", [-24., 11.818, 0.])
            } else {
                desk("Notes", -24.)
            },
            desk(if gate == Gate::Headwaters { "Gauge" } else { "Ledger" }, 24.),
            desk("Bell", 40.),
        ],
        None,
    );
    let south = if gate == Gate::Cedar { 10 } else { 14 };
    for (x, name) in [(0, "WestSeal"), (8, "EastSeal")] {
        put(b'W', [x, south, 2, 2], &[Prop::new(Suite::Gatehouse, name, [0.; 3])], None);
    }
    displays::fittings(gate, put);
}

pub(super) fn prune_partial(
    p: &Plan,
    grid: &GridGeometry,
    plots: &mut Vec<Plot>,
    reserved: &mut [bool],
) {
    let Some(gate) = Gate::at(p) else { return };
    fittings(gate, &mut |role, area, parts, view| {
        let member = |q: &Plot| q.role == role && inside(area, q);
        let count = plots.iter().filter(|plot| member(plot)).count();
        if count == 0 || (count == area[2] * area[3]
            && parts.iter().all(Prop::ready)
            && view.is_none_or(|v| v.opening().is_some()))
        {
            return;
        }
        plots.retain(|plot| {
            if !member(plot) {
                return true;
            }
            for i in plot.indices(grid.width) {
                reserved[i] = false;
            }
            false
        });
    });
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|q| &plans()[q.plan]) else { return };
    let Some(gate) = Gate::at(p) else { return };
    fittings(gate, &mut |role, area, parts, view| {
        installation::place_with(mesh, grid, plots, role, area, 0.12, parts, |out, center, unit| {
            if let Some(view) = view
                && let Some(picture) = view.opening()
            {
                let scale = unit * Vec3::new(1., view.height, 1.);
                picture.place(out, center, scale, Quat::IDENTITY);
            }
        });
    });
}

// The two active warp squares remain floor, so the wall kit cannot
// claim them. Install the door on the back edge of that pair only.
fn prairie_door(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, grid: &GridGeometry) {
    if !(4..=5).all(|x| frame.boundary_warps.iter().any(|w| w.x == x && w.y == 0)) {
        return;
    }
    let Ok(col) = usize::try_from(8 - frame.grid_origin.x) else { return };
    let Ok(row) = usize::try_from(-frame.grid_origin.y) else { return };
    if col + 4 > grid.width || row + 2 > grid.height {
        return;
    }
    let mut found = [false; 8];
    for tile in &frame.tiles {
        let (x, z) = (tile.column as usize, tile.row as usize);
        if !(col..col + 4).contains(&x) || !(row..row + 2).contains(&z) {
            continue;
        }
        let s = &tile.source;
        if tile.priority || s.tileset_id.as_ref() != "gate" || s.metatile_id != 0x04
            || usize::from(s.subtile_column) != x - col
            || usize::from(s.subtile_row) != z - row
        {
            return;
        }
        found[(z - row) * 4 + x - col] = true;
    }
    let door = Prop::new(Suite::CrossingDesk, "Arrival", [0.; 3]);
    if found.contains(&false) || !door.ready() {
        return;
    }
    let (x, _, z, _) = grid.bounds(col, row);
    let unit = housewares::unit(grid);
    let at = Vec3::new(x, 0., z) + unit * Vec3::new(16., 0.12, 13.59);
    let out = &mut mesh.solid;
    let start = out.positions.len();
    door.install(out, at, unit);
    out.cutaway_ranges.push(start..out.positions.len());
}

/// A runner is a single textile. Draw only on complete, unoccupied floor
/// between the entrance carpets. Its thickness never contributes to footing.
pub(super) fn runner(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, grid: &GridGeometry) {
    let Some(p) = plans().iter().find(|p| p.map == frame.map_id.as_ref()) else { return };
    let Some(gate) = Gate::at(p) else { return };
    if !frame.source_map_size_core_tiles.is_some_and(|v| {
        v.x as usize == p.width && v.y as usize == p.height
    }) {
        return;
    }
    if gate == Gate::Detroit {
        prairie_door(mesh, frame, grid);
    }
    let (name, width) = match gate {
        Gate::Headwaters => ("Source", 12usize),
        Gate::Forest => ("Forest", 12),
        Gate::Cedar => ("Carry", 16),
        Gate::Detroit => ("TwoWay", 12),
    };
    let left = 10 - width / 2;
    let Ok(col) = usize::try_from(left as i32 - frame.grid_origin.x) else { return };
    let Ok(row) = usize::try_from(8 - frame.grid_origin.y) else { return };
    if col + width > grid.width || row + 4 > grid.height {
        return;
    }
    let mut complete = [false; 64];
    for t in &frame.tiles {
        let (x, z) = (t.column as usize, t.row as usize);
        if !(col..col + width).contains(&x) || !(row..row + 4).contains(&z) {
            continue;
        }
        let (sx, sz) = (x - col + left, z - row + 8);
        let (tx, tz) = (sx / 2, sz / 2);
        let s = &t.source;
        if t.priority || s.tileset_id.as_ref() != p.bank
            || p.cell(tx, tz) != Some((s.metatile_id, b'.'))
            || usize::from(s.subtile_column) != sx % 4
            || usize::from(s.subtile_row) != sz % 4
            || !super::floor_material::can_cover(mesh, grid, z * grid.width + x)
            || frame.boundary_warps.iter().any(|w| w.x == tx as i32 && w.y == tz as i32)
        {
            return;
        }
        complete[(z - row) * width + x - col] = true;
    }
    if complete[..4 * width].contains(&false) {
        return;
    }
    let (x, _, z, _) = grid.bounds(col, row);
    let unit = housewares::unit(grid);
    let center = Vec3::new(x, 0., z) + unit * Vec3::new(4. * width as f32, 0.12, 16.);
    Prop::new(Suite::Crossweave, name, [0.; 3]).install(&mut mesh.solid, center, unit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_exhibits_match_only_original_blocked_cells() {
        for p in plans().iter().filter(|p| is_checkpoint(p)) {
            let gate = Gate::at(p).expect("known checkpoint");
            let mut used = vec![false; p.width * p.height];
            fittings(gate, &mut |role, [x, z, w, h], _, _| {
                for row in z..z + h {
                    for col in x..x + w {
                        assert_eq!(p.cell(col, row).map(|t| t.1), Some(role));
                        let cell = &mut used[row * p.width + col];
                        assert!(!*cell, "overlap in {} at {col},{row}", p.map);
                        *cell = true;
                    }
                }
            });
            let exhibit = match gate {
                Gate::Headwaters => [4, 14],
                Gate::Cedar => [0, 8],
                Gate::Forest => [6, 14],
                Gate::Detroit => [1, 3],
            };
            assert!(used[exhibit[1] * p.width + exhibit[0]]);
            if gate == Gate::Detroit {
                assert!((0..8).all(|z| !used[z * 10 + 4] && !used[z * 10 + 5]));
            } else {
                assert!(used[40..60].iter().all(|&claimed| !claimed));
            }
        }
    }
}
