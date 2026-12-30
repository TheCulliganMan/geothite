//! Source-sized ground details for the continuous outdoor map. These are
//! dressings on the final support, never geometry used by navigation.

use bevy::math::{IVec2, Quat, Vec2, Vec3};
use crystal_render_api::minnesota_places::{self, OutdoorDetail as Detail, Print};
use crystal_render_api::{VisualSourceRegion, VisualTile};

use super::{CELL, INK_LIFT, Surface};
use crate::mesh::housewares::{self, Suite};
use crate::mesh::{SurfaceMeshData, atlas_harbor};
use crate::profile::{CellShape, WATER_HEIGHT};
use crate::understory::NATIVE_SWAY_TAG;

#[path = "trail_currents.rs"]
mod currents;

struct Plot<'a, 'frame> {
    surface: &'a Surface<'frame>,
    cells: &'a [&'a VisualTile],
    claimed: &'a [Option<&'a str>],
    region: Option<&'a VisualSourceRegion>,
    anchor: IVec2,
    size: IVec2,
    unit: Vec3,
    seed: f32,
}

impl Plot<'_, '_> {
    fn index(&self, offset: IVec2, liquid: bool) -> Option<usize> {
        let p = self.anchor + offset;
        let grid = self.surface.grid;
        if p.x < 0 || p.y < 0 || p.x >= grid.width as i32 || p.y >= grid.height as i32 {
            return None;
        }
        let i = p.y as usize * grid.width + p.x as usize;
        let tile = self.cells.get(i)?;
        let shape = self.surface.shapes[i];
        let allowed = if liquid {
            matches!(shape, CellShape::Water | CellShape::PlaneAt { height: WATER_HEIGHT })
        } else {
            matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. }
                | CellShape::RampNorth { .. } | CellShape::RampEast { .. })
        };
        if !allowed
            || tile.priority
            || self.claimed.get(i).is_some_and(|claim| {
                claim.is_some_and(|label| label != crate::mesh::public_courts::FLOOR)
            })
            || !self.surface.heights[i].is_finite()
            || self.surface.frame.source_region_at(p.x as u32, p.y as u32) != self.region
            || matches!(tile.source.tileset_id.as_ref(),
                "mn_live_ice" | "mn_live_ice_hole" | "mn_live_ice_shack")
        {
            return None;
        }
        Some(i)
    }

    fn corner(&self) -> Vec2 {
        let grid = self.surface.grid;
        Vec2::new(grid.origin_x, grid.origin_z)
            + self.anchor.as_vec2() * Vec2::new(grid.tile_width, grid.tile_height)
    }

    // A sloped trail may carry the entire detail, but a jump ledge may
    // never tear one into two pieces. Compare both sides of each seam.
    fn continuous(&self) -> bool {
        let grid = self.surface.grid;
        let step = Vec2::new(grid.tile_width, grid.tile_height);
        for z in 0..self.size.y {
            for x in 0..self.size.x {
                let offset = IVec2::new(x, z);
                let Some(i) = self.index(offset, false) else {
                    return false;
                };
                let start = self.corner() + offset.as_vec2() * step;
                let joined = |j, p| {
                    (self.surface.grade(i, p) - self.surface.grade(j, p)).abs() < self.unit.y * 0.08
                };
                if x > 0 && !joined(i - 1, start + Vec2::Y * step.y * 0.5)
                    || z > 0 && !joined(i - grid.width, start + Vec2::X * step.x * 0.5)
                {
                    return false;
                }
            }
        }
        true
    }

    fn mount(&self, out: &mut SurfaceMeshData, suite: Suite, name: &str, snow: bool) {
        if !self.continuous() {
            return;
        }
        let Some(piece) = suite.piece(name) else {
            return;
        };
        let plant = matches!(suite, Suite::Pathflowers);
        let dormant = plant && snow;
        let relief = matches!(suite, Suite::Squareseals | Suite::Oreprints);
        let grid = self.surface.grid;
        let step = Vec2::new(grid.tile_width, grid.tile_height);
        let center = self.corner() + self.size.as_vec2() * step * 0.5;
        let root = Vec3::new(center.x, self.unit.y * INK_LIFT, center.y);
        let variation = self.seed * 2. - 1.;
        let scale = if plant {
            Vec3::new(1., 0.83 + variation * 0.14, 1.) * (0.89 + variation * 0.065)
        } else if matches!(suite, Suite::Squareseals) {
            Vec3::new(0.974, 0.53, 0.974)
        } else {
            Vec3::splat(0.94 + variation * 0.013)
        };
        let yaw = match (suite, name) {
            (Suite::Squareseals, _) | (Suite::Oreprints, "Seams" | "Slabs" | "Slate") => 0.,
            (Suite::Oreprints, "Maple") | (Suite::Frostprint, "Frost") => variation * 1.26,
            (Suite::Pathflowers, _) if self.size.x == self.size.y => variation * 0.53,
            _ => variation * 0.061,
        };
        let first = out.positions.len();
        piece.append_finished(out, root, self.unit * scale, Quat::from_rotation_y(yaw),
            |p, normal, base, _, finish| {
                let up = normal.y.max(0.);
                let shadow = 0.81 + up * 0.19;
                let mut pigment = base * shadow;
                if snow && relief {
                    // Snow catches the top facets while the recessed enamel
                    // and the sides of the ironstone remain visible.
                    let dust = if name == "Maple" { 0.71 } else { 0.26 };
                    pigment = pigment.lerp(Vec3::new(0.63, 0.776, 0.86), dust * up.powi(3));
                }
                let uv = if plant {
                    let height = (p.y - self.unit.y * 0.48).max(0.);
                    let flex = if dormant { 0.035 } else { 0.107 };
                    [NATIVE_SWAY_TAG, height * flex * (height / (self.unit.y * 4.)).min(1.)]
                } else {
                    finish
                };
                (pigment, uv)
            });
        let far = self.anchor + self.size - IVec2::ONE;
        let origin = Vec2::new(grid.origin_x, grid.origin_z);
        for p in &mut out.positions[first..] {
            let position = Vec2::new(p[0], p[2]);
            let cell = ((position - origin) / step).floor().as_ivec2().clamp(self.anchor, far);
            let i = cell.y as usize * grid.width + cell.x as usize;
            p[1] += self.surface.grade(i, position);
        }
    }
}

pub(super) fn append(
    surface: &Surface<'_>,
    out: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    claimed: &[Option<&str>],
    region: Option<&VisualSourceRegion>,
    print: Print,
    detail: Detail,
) {
    let Some(first) = print.art.first() else {
        return;
    };
    let local = IVec2::new(print.x, print.y) * 2;
    let size = IVec2::new(first.len() as i32, print.art.len() as i32) / CELL;
    let frame = surface.frame;
    let anchor = local + region.map_or(IVec2::ZERO, |r| r.origin) - frame.grid_origin;
    let limit = region.map_or_else(|| frame.source_map_size_core_tiles.map(|s| s * 2), |r| Some(r.size));
    if (anchor + size).cmple(IVec2::ZERO).any() || anchor.cmpge(frame.grid_size.as_ivec2()).any()
        || local.cmplt(IVec2::ZERO).any() || size.cmple(IVec2::ZERO).any()
        || limit.is_some_and(|s| (local + size).cmpgt(s.as_ivec2()).any())
    {
        return;
    }
    let owner = region.map_or(frame.map_id.as_ref(), |r| r.map_id.as_ref());
    let winter = crate::minnesota::frame_snow_cover(
        frame, owner, (local.as_vec2() + size.as_vec2() * 0.5).to_array(),
    ) >= 0.5;
    if minnesota_places::snow_only(&print) && !winter {
        return;
    }
    let plot = Plot {
        surface, cells, claimed, region, anchor, size,
        unit: housewares::unit(surface.grid),
        seed: ((print.x * 617 + print.y * 293 + print.x * print.y * 43) & 1023) as f32 / 1024.,
    };
    let (suite, node) = match detail {
        // Floating leaves are independent components with a dedicated fit.
        Detail::Lily => return,
        Detail::Eddy | Detail::Wake | Detail::Shimmer | Detail::Shoal | Detail::WhiteCap => {
            if !atlas_harbor::superior(owner) {
                currents::append(&plot, out, detail, print.inks);
            }
            return;
        }
        Detail::Aster => (Suite::Pathflowers, if winter { "Seeds" } else { "Aster" }),
        Detail::Clover => (Suite::Pathflowers, if winter { "Pressed" } else { "Clover" }),
        Detail::Thistle => (Suite::Pathflowers, if winter { "Burr" } else { "Thistle" }),
        Detail::Sedge => (Suite::Pathflowers, if winter { "Bent" } else { "Sedge" }),
        Detail::Fern => (Suite::Pathflowers, if winter { "Curled" } else { "Fern" }),
        Detail::Wheat => (Suite::Pathflowers, if winter { "Stubble" } else { "Wheat" }),
        Detail::LoobitTracks | Detail::LoobitSnow => {
            (Suite::Frostprint, if winter { "LoobitSnow" } else { "LoobitDirt" })
        }
        Detail::VelvawnTracks | Detail::VelvawnSnow => {
            (Suite::Frostprint, if winter { "VelvawnSnow" } else { "VelvawnDirt" })
        }
        Detail::Frost => (Suite::Frostprint, "Frost"),
        Detail::Drift => (Suite::Frostprint, "Drift"),
        Detail::Shale => (Suite::Oreprints, "Shale"),
        Detail::Maple => (Suite::Oreprints, "Maple"),
        Detail::Shards => (Suite::Oreprints, "Shards"),
        Detail::SpireImprint => (Suite::Oreprints, "Spire"),
        Detail::Slabs => (Suite::Oreprints, "Slabs"),
        Detail::Seams => (Suite::Oreprints, "Seams"),
        Detail::Slate => (Suite::Oreprints, "Slate"),
        Detail::RedSlag => (Suite::Oreprints, "RedSlag"),
        Detail::PineSeal => (Suite::Squareseals, "PineSeal"),
        Detail::Millwheel => (Suite::Squareseals, "Millwheel"),
        Detail::Sail => (Suite::Squareseals, "Sail"),
        Detail::NorthStar => (Suite::Squareseals, "NorthStar"),
        Detail::Rosette => (Suite::Squareseals, "Rosette"),
        Detail::Arch => (Suite::Squareseals, "Arch"),
        Detail::Braid => (Suite::Squareseals, "Braid"),
        Detail::Pennants => (Suite::Squareseals, "Pennants"),
        Detail::Care => (Suite::Squareseals, "Care"),
        Detail::Shop => (Suite::Squareseals, "Shop"),
        Detail::Cup => (Suite::Squareseals, "Cup"),
    };
    plot.mount(out, suite, node, winter);
}
