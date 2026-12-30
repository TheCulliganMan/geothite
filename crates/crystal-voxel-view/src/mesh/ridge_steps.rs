//! A flight owns only its two-cell-wide walk. Fit after relief and terrace
//! shaping, sampling the actual upper and lower landings. Both the treads
//! and the moving feet use the same endpoints and riser count.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, UVec2, Vec2, Vec3};
use crystal_render_api::{RIDGE_TREAD, VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, outdoor_stairs};
use crate::minnesota::{self, habitat::Habitat};
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::{ATLAS_PAINT_UV, ATLAS_STONE_UV};

fn kit() -> Option<&'static pieces::Collection> {
    static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| {
            pieces::read(include_model!("models/northstar_geology/trail-steps.glb"), 42_000)
        })
        .as_ref()
}

#[derive(Clone, Copy)]
pub(super) struct Flight {
    left: usize,
    north: usize,
    south: usize,
}

impl Flight {
    fn cells(self, width: usize) -> impl Iterator<Item = usize> {
        (self.north..self.south).flat_map(move |z| {
            let first = z * width + self.left;
            [first, first + 1]
        })
    }

    fn run(self, upper: f32, lower: f32, unit: f32) -> (Self, Profile) {
        let length = self.south - self.north;
        let count = (((upper - lower).abs() / (unit * 0.27)).round() as usize + 1)
            .clamp(2 * length + 1, 5 * length + 1);
        (self, Profile { upper, lower, count })
    }

    fn runs(
        self,
        frame: &VisualWorldFrame,
        heights: &[f32],
        width: usize,
        unit: f32,
    ) -> Option<impl Iterator<Item = (Flight, Profile)>> {
        let at = |row: usize| {
            let i = row * width + self.left;
            let h = (*heights.get(i)? + *heights.get(i + 1)?) * 0.5;
            h.is_finite().then_some(h)
        };
        let upper = at(self.north.checked_sub(1)?)?;
        let lower = at(self.south)?;
        let mid = self.north + 4;
        // A walkable crown between streets needs two flights. Keep the
        // high crossing tied to the adjoining mineral on both sides. Its
        // height must be reproducible after step support has been written.
        if self.south == self.north + 8 && self.left > 0 && self.left + 2 < width
            && frame.tiles.get(self.north * width + self.left)?.source.metatile_id == 0x71
            && frame.tiles.get(mid * width + self.left)?.source.metatile_id == 0x8e
        {
            let edge = |col: usize| {
                let i = (mid - 1) * width + col;
                let t = frame.tiles.get(i)?;
                let height = *heights.get(i)?;
                (frame.scenery_map_at(t.column, t.row) == "MnDuluth"
                    && t.source.metatile_id == 0x71
                    && height.is_finite())
                    .then_some(height)
            };
            if let (Some(west), Some(east)) = (edge(self.left - 1), edge(self.left + 2)) {
                let high = (west + east) * 0.5;
                let north = Self { south: mid, ..self }.run(upper, high, unit);
                let south = Self { north: mid, ..self }.run(high, lower, unit);
                return Some(std::iter::once(north).chain(Some(south)));
            }
        }
        Some(std::iter::once(self.run(upper, lower, unit)).chain(None))
    }
}

#[derive(Clone, Copy)]
struct Profile {
    upper: f32,
    lower: f32,
    count: usize,
}

impl Profile {
    fn rise(&self) -> f32 {
        (self.upper - self.lower) / (self.count - 1) as f32
    }

    fn at(&self, step: usize) -> f32 {
        self.upper - self.rise() * step as f32
    }

    fn support(&self, fraction: f32) -> f32 {
        // The short transition between noses keeps the camera out of a
        // six-pixel staircase without lowering the stationary shoe.
        let t = (fraction * self.count as f32 - 0.5).clamp(0., (self.count - 1) as f32);
        let a = t.fract();
        self.at(t.floor() as usize) - self.rise() * a * a * (3. - 2. * a)
    }
}

fn tread(tile: &VisualTile) -> bool {
    tile.source.tileset_id.as_ref() == RIDGE_TREAD
}

/// Join stacked quadrants into one run, including a landing drawn across
/// a metatile boundary. Leave clipped, obstructed and partial runs alone.
pub(super) fn claim(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    occupied: &mut [bool],
) -> Vec<Flight> {
    let mut flights = Vec::new();
    for (i, tile) in cells.iter().enumerate() {
        if !tread(tile) || occupied[i] || tile.source.subtile_column % 2 != 0 {
            continue;
        }
        let (x, z) = (i % g.width, i / g.width);
        if x + 2 > g.width || z == 0 || tread(cells[i - g.width])
            || tile.source.subtile_row % 2 != 0
        {
            continue;
        }
        let map = frame.scenery_map_at(tile.column, tile.row);
        let mut end = z;
        while end < g.height && tread(cells[end * g.width + x]) {
            end += 1;
        }
        let flight = Flight { left: x, north: z, south: end };
        if end == g.height || (end - z) % 2 != 0 || !minnesota::outdoors(map)
            || flight.cells(g.width).any(|j| {
                let part = cells[j];
                occupied[j] || mesh.authored_cells[j].is_some() || !tread(part)
                    || part.source.subtile_column as usize % 2 != j % g.width - x
                    || part.source.subtile_row as usize % 2 != (j / g.width - z) % 2
                    || frame.scenery_map_at(part.column, part.row) != map
            })
        {
            continue;
        }
        for j in flight.cells(g.width) {
            occupied[j] = true;
            mesh.authored_cells[j] = Some("outdoor/ridge_steps");
        }
        flights.push(flight);
    }
    flights
}

/// Resolve only full, published runs with the same fitted height samples.
/// This is presentation support and has no authority over map movement.
pub(crate) fn support(
    frame: &VisualWorldFrame,
    cell: UVec2,
    foot: Vec2,
    heights: &[f32],
) -> Option<f32> {
    Some(surface(frame, cell, foot, heights)?.height(0.))
}

/// A fitted flight in world pixels, centered on the current ground point.
/// The profile extends level over the top and bottom landings.
#[derive(Clone, Copy)]
pub(crate) struct Grade {
    profile: Profile,
    fraction: f32,
    span: f32,
}

impl Grade {
    fn height(self, south: f32) -> f32 {
        self.profile.support(self.fraction + south / self.span)
    }

    /// Signed rise relative to the root. A foot can be one landing ahead
    /// of the body without picking up the height of a neighboring wall.
    pub(crate) fn rise(self, south: f32) -> f32 {
        self.height(south) - self.height(0.)
    }

    /// Include the first landing row on either end while a shoe or wheel
    /// still reaches the flight. Reject disconnected heights and missing data.
    pub(crate) fn near(
        frame: &VisualWorldFrame,
        center: Vec2,
        ground: f32,
        heights: &[f32],
    ) -> Option<Self> {
        let probe = center + Vec2::Y * crate::footing::FOOTING_SAMPLE_EPSILON;
        let cell = crate::tile_at_visual_point(frame, probe)?;
        for row in [Some(cell.y), cell.y.checked_sub(1), cell.y.checked_add(1)]
            .into_iter()
            .flatten()
        {
            if row < frame.grid_size.y
                && let Some(grade) = surface(frame, UVec2::new(cell.x, row), center, heights)
                && (grade.height(0.) - ground).abs() < 0.01
                && grade.profile.rise().abs() > 0.001
            {
                return Some(grade);
            }
        }
        None
    }
}

fn surface(
    frame: &VisualWorldFrame,
    cell: UVec2,
    foot: Vec2,
    heights: &[f32],
) -> Option<Grade> {
    let width = frame.grid_size.x as usize;
    let height = frame.grid_size.y as usize;
    let (col, z) = (cell.x as usize, cell.y as usize);
    let p = frame.tiles.get(z * width + col)?;
    if !tread(p) {
        return None;
    }
    let left = col.checked_sub(p.source.subtile_column as usize % 2)?;
    let pair = |row: usize| {
        let start = row * width + left;
        frame.tiles.get(start..start + 2).is_some_and(|v| v.iter().all(tread))
    };
    if left + 2 > width || !pair(z) {
        return None;
    }
    let mut north = z;
    while north > 0 && pair(north - 1) {
        north -= 1;
    }
    let mut south = z + 1;
    while south < height && pair(south) {
        south += 1;
    }
    if south >= height || (south - north) % 2 != 0 {
        return None;
    }
    let flight = Flight { left, north, south };
    let (flight, profile) = flight
        .runs(frame, heights, width, frame.tile_size.y)?
        .find(|(run, _)| (run.north..run.south).contains(&z))?;
    let (north, south) = (flight.north, flight.south);
    // Avoid changing support in a cropped or unmodeled scene.
    let center = (z - north) as f32 + 0.5;
    let rows = (south - north) as f32;
    let published = *heights.get(z * width + col)?;
    if !published.is_finite() || (published - profile.support(center / rows)).abs() > 0.001 {
        return None;
    }
    // Rows are indexed from the edge of the retained terrain grid. The
    // visible screen can be many rows smaller, especially during a walk.
    let y = height as f32 * 0.5 + (frame.center.y - foot.y) / frame.tile_size.y;
    Some(Grade {
        profile,
        fraction: (y - north as f32) / rows,
        span: rows * frame.tile_size.y,
    })
}

fn treatment(area: Habitat) -> (bool, [&'static str; 2], [f32; 3]) {
    match area {
        Habitat::Iron => (false, ["Sleeper"; 2], [0.125, 0.062, 0.052]),
        Habitat::Bluffs | Habitat::Bottomland => (true, ["Buff", "BuffInset"], [0.27, 0.18, 0.103]),
        _ => (false, ["Trap", "TrapInset"], [0.108, 0.116, 0.15]),
    }
}

#[derive(Clone, Copy)]
enum Railing {
    Oak,
    Iron,
    Street { snow: bool },
}

fn handrail(
    surface: &mut SurfaceMeshData,
    kit: &pieces::Collection,
    a: Vec3,
    b: Vec3,
    unit: f32,
    railing: Railing,
) {
    let oak = matches!(railing, Railing::Oak);
    let post = if oak { "OakPost" } else { "Standard" };
    let grip = if oak { "OakGrip" } else { "Grip" };
    let (Some(standard), Some(rail)) = (kit.get(post), kit.get(grip)) else { return };
    let paint = |_: Vec3, _: Vec3, rgb: Vec3, _: Vec3, finish: [f32; 2]| (rgb, finish);
    let lit = match railing {
        Railing::Street { snow } => super::strata::duluth::newels(surface, [a, b], unit, snow),
        _ => false,
    };
    if !lit {
        for p in [a, b] {
            standard.append_finished(surface, p, Vec3::splat(unit), Quat::IDENTITY, paint);
        }
    }
    let middle = (a + b) * 0.5;
    let length = (b - a).length();
    let rotation = Quat::from_rotation_arc(Vec3::Y, (b - a) / length);
    let scale = Vec3::new(unit, length, unit);
    rail.append_finished(surface, middle + Vec3::Y * (1.276 * unit), scale, rotation, paint);
    if !oak && let Some(bar) = kit.get("Bar") {
        bar.append_finished(surface, middle + Vec3::Y * (0.64 * unit), scale, rotation, paint);
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    flights: &[Flight],
) {
    let unit = g.tile_height;
    let runs: Vec<_> = flights.iter().flat_map(|flight| {
        flight.runs(frame, &mesh.footing_heights, g.width, unit).into_iter().flatten()
    }).collect();
    for (flight, profile) in runs {
        let x = flight.left;
        let head = cells[flight.north * g.width + x];
        let owner = frame.scenery_map_at(head.column, head.row);
        let at = frame.scenery_grid_origin_at(head.column, head.row)
            + IVec2::new(head.column as i32 + 1, head.row as i32 + 1);
        let area = Habitat::at(owner, at.as_vec2().to_array());
        let snow = minnesota::frame_snow_cover(frame, owner, at.as_vec2().to_array());
        let preserve = minnesota::chunk(owner) == Some("MnBoundarySafari");
        let (oak, names, bed) = if preserve {
            // The portage steps are cross timbers with oak handrails.
            // Reuse the bolted sleepers from the Range on a gravel bed.
            (true, ["Sleeper"; 2], [0.184, 0.115, 0.064])
        } else {
            treatment(area)
        };
        let rows = (flight.south - flight.north) as f32;
        for j in flight.cells(g.width) {
            let t = ((j / g.width - flight.north) as f32 + 0.5) / rows;
            mesh.footing_heights[j] = profile.support(t);
        }
        let (w, center, n, _) = g.bounds(x, flight.north);
        let e = center + g.tile_width;
        let run = rows * unit / profile.count as f32;
        let rise = profile.rise().abs().max(unit * 0.086);
        let scale = Vec3::new(g.tile_width, rise, run);
        let base = profile.lower.min(profile.upper) - unit * 0.147;
        let reverse = profile.upper < profile.lower;
        let turn = if reverse { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
        if owner == "MnStPaul" {
            for j in 0..profile.count {
                let z = n + j as f32 * run;
                let h = profile.at(j);
                let bounds = [w, e, z, z + run];
                super::capitol_mall::tread(&mut mesh.solid, bounds, base, h, snow, at.x, j);
            }
            continue;
        }
        let parts = kit();
        for j in 0..profile.count {
            let h = profile.at(j);
            let z = n + j as f32 * run;
            let model = parts.and_then(|parts| parts.get(names[j % 2]));
            let y = if model.is_some() { h - rise * 0.43 } else { h };
            outdoor_stairs::slab(
                &mut mesh.solid,
                [w, e, z, z + run],
                base,
                [y, y],
                unit * 0.012,
                bed,
            );
            if let Some(model) = model {
                let root = Vec3::new(center, h, z + run * 0.5);
                model.append_finished(&mut mesh.solid, root, scale, turn, |p, normal, rgb, _, finish| {
                    let edge = (p.x.abs() / g.tile_width - 0.51).max(0.);
                    let cover = normal.y.max(0.).powi(2) * snow * (0.23 + 1.22 * edge);
                    let color = rgb.lerp(Vec3::new(0.78, 0.871, 0.954), cover);
                    let uv = if preserve {
                        ATLAS_PAINT_UV
                    } else if area != Habitat::Iron {
                        ATLAS_STONE_UV
                    } else if snow > 0. {
                        ATLAS_PAINT_UV
                    } else {
                        finish
                    };
                    (color, uv)
                });
            }
        }
        let Some(parts) = parts else { continue };
        for (side, col) in [(-1., x.checked_sub(1)), (1., Some(x + 2))] {
            let Some(col) = col.filter(|&v| v < g.width) else { continue };
            // A handrail belongs only against a closed cheek. Keep every
            // sideways approach and every junction with another stair open.
            let closed = (flight.north..flight.south).rev().take_while(|&row| {
                let other = &cells[row * g.width + col].source;
                // On Northwind's upper stair the entire lake side is
                // closed by a pine instead of a second rock drawing.
                if owner == "MnBoundarySafariC01R00" && at == IVec2::new(67, 39)
                    && col == x + 2 && other.tileset_id.as_ref() == "johto"
                    && other.metatile_id == 0x05
                    && mesh.authored_cells[row * g.width + col] == Some("johto/tree")
                {
                    return true;
                }
                // Two ore blocks form the west cheek of the quarry
                // stair. They have the same closed side as a bank.
                other.tileset_id.as_ref() == "johto"
                    && matches!(other.metatile_id, 0x0a | 0x68..=0x72)
                    && !super::outdoor_mountains::walking_surface(
                        frame, UVec2::new(col as u32, row as u32),
                    )
            }).count();
            // The lower two rows on a city stair have a retaining wall.
            // Stop its posts where the upper sidewalk opens sideways.
            if closed < 2 || (closed < flight.south - flight.north && owner != "MnDuluth") {
                continue;
            }
            let (inset, railing) = if owner == "MnDuluth" {
                (0.819, Railing::Street { snow: snow >= 0.5 })
            } else {
                (0.855, if oak { Railing::Oak } else { Railing::Iron })
            };
            let post = center + side * g.tile_width * inset;
            let first = ((rows - closed as f32) * unit / run).ceil() as usize;
            if first + 1 >= profile.count {
                continue;
            }
            let a = Vec3::new(post, profile.at(first), n + run * (first as f32 + 0.5));
            let b = Vec3::new(post, profile.lower, n + unit * rows - run * 0.5);
            handrail(&mut mesh.solid, parts, a, b, unit, railing);
        }
    }
}
