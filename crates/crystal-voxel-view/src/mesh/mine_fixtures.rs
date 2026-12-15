//! Machinery and steelwork fitted to the live Northstar rescue sites.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::modeled_dungeons::{cave_hatch, cave_stones};
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, cave_cliff, modeled_interiors};
use crate::profile::{self, SOURCE_TILE_HEIGHT};

mod dispatch;
mod headquarters;
mod intake;
mod rescue_hatch;
mod wall_works;

type Paint = [f32; 3];
const IRON: Paint = [0.05, 0.08, 0.11];
const STEEL: Paint = [0.21, 0.27, 0.33];
const RIM: Paint = [0.55, 0.67, 0.69];
const COPPER: Paint = [0.73, 0.25, 0.09];
const AMBER: Paint = [1., 0.53, 0.05];
const ENAMEL: Paint = [0.11, 0.43, 0.42];
const RED: Paint = [0.95, 0.09, 0.04];

// Source pixels relative to the center of the matched drawing.
struct Machine<'a> {
    out: &'a mut SurfaceMeshData,
    center: Vec3,
    scale: Vec3,
}

impl Machine<'_> {
    fn plate(&mut self, center: [f32; 3], size: [f32; 3], paint: Paint) {
        let mid = self.center + Vec3::from_array(center) * self.scale;
        let half = Vec3::from_array(size) * self.scale * 0.5;
        let a = mid - half;
        let b = mid + half;
        modeled_interiors::architecture_box(self.out, [a.x, b.x, a.y, b.y, a.z, b.z], paint);
    }

    fn pipe(&mut self, a: [f32; 3], b: [f32; 3], width: f32, paint: Paint) {
        let diameter = width * self.scale.y;
        cave_hatch::beam(
            self.out,
            self.center + Vec3::from_array(a) * self.scale,
            self.center + Vec3::from_array(b) * self.scale,
            diameter,
            diameter,
            [paint[0], paint[1], paint[2], 1.],
        );
    }

    fn shutter(&mut self, along_x: bool) {
        let axis = |a, h, b| if along_x { [a, h, b] } else { [b, h, a] };
        self.plate([0., 0.25, 0.], [32., 0.5, 32.], STEEL);
        for side in [-14., 14.] {
            self.plate(axis(side, 9., 0.), axis(4., 18., 15.), IRON);
            self.plate(axis(side, 18., 0.), axis(4., 2., 16.), STEEL);
            self.plate(axis(side, 19.5, 0.), axis(2.5, 1., 5.), RED);
        }
        self.plate(axis(0., 8., 0.), axis(24., 16., 6.), IRON);
        for h in [2., 6., 10., 14.] {
            self.plate(axis(0., h, 0.), axis(24., 3., 8.), STEEL);
        }
        self.plate(axis(0., 16., 0.), axis(24., 2., 10.), AMBER);
        for x in [-9., -3., 3., 9.] {
            self.pipe(axis(x - 2., 17., -4.), axis(x + 2., 17., 4.), 2.4, IRON);
        }
    }

    fn valve(&mut self) {
        self.plate([0., 4., 0.], [30., 8., 24.], IRON);
        self.pipe([-16., 9., 0.], [16., 9., 0.], 8., COPPER);
        for x in [-12., 12.] {
            self.pipe([x - 1., 9., 0.], [x + 1., 9., 0.], 11., STEEL);
        }
        self.pipe([0., 10., 0.], [0., 18., 0.], 5., RIM);
        let rim = |i| {
            let (s, c) = (i as f32 * FRAC_PI_4).sin_cos();
            [9. * s, 16., 9. * c]
        };
        for i in 0..8 {
            self.pipe(rim(i), rim(i + 1), 2.6, RED);
            if i % 2 == 0 {
                self.pipe([0., 16., 0.], rim(i), 1.5, RED);
            }
        }
    }

    fn instruments(&mut self) {
        // The two actual readings are script-owned and change independently.
        // Show both glass bezels without painting a permanent needle position.
        self.plate([0., 5., 0.], [30., 10., 22.], IRON);
        for x in [-7., 7.] {
            self.pipe([x, 9., -2.], [x, 13., 2.], 12., COPPER);
            self.pipe([x, 12., 1.], [x, 14., 3.], 9., [0.62, 0.92, 0.9]);
            self.plate([x, 7., 12.], [8., 2., 2.], RIM);
        }
    }

    fn fan(&mut self) {
        self.plate([0., 4., 0.], [30., 8., 30.], STEEL);
        self.pipe([0., 8., 0.], [0., 10., 0.], 27., IRON);
        for i in 0..4 {
            let (s, c) = (i as f32 * 2. * FRAC_PI_4).sin_cos();
            self.pipe(
                [0., 11., 0.],
                [9. * s + 3. * c, 12., 9. * c - 3. * s],
                4.,
                RIM,
            );
        }
        self.pipe([0., 10., 0.], [0., 15., 0.], 7., COPPER);
        for x in [-8., 0., 8.] {
            self.plate([x, 16., 0.], [1., 1., 30.], IRON);
        }
        for z in [-14., 14.] {
            self.plate([0., 12., z], [30., 9., 2.], STEEL);
        }
    }

    fn console(&mut self, top: f32) {
        for x in [-15., 15.] {
            self.plate([x, top + 1., -8.], [2., 2., 16.], COPPER);
        }
        self.plate([0., top + 2., -15.], [30., 4., 2.], IRON);
        self.plate([0., top + 4., -15.], [29., 1., 2.], RIM);
        self.pipe([-8., top, -8.], [-8., top + 5., -5.], 2., STEEL);
        self.pipe([-12., top + 5., -5.], [-4., top + 5., -5.], 3., RED);
    }

    fn drill(&mut self, stopped: bool) {
        // Leave the striped edges of the raised north and south decks exposed.
        self.plate([0., 6., 0.], [63., 12., 32.], IRON);
        for x in [-23., 23.] {
            self.plate([x, 14., 0.], [14., 4., 31.], STEEL);
            for z in [-9., 9.] {
                self.pipe([x, 16., z], [x, 29., z], 5., RIM);
                self.pipe([x, 16., z], [x, 20., z], 7., COPPER);
            }
            self.plate([x, 29., 0.], [12., 4., 27.], ENAMEL);
            self.plate(
                [x, 31., 0.],
                [7., 2., 4.],
                if stopped { STEEL } else { AMBER },
            );
        }
        self.plate([0., 27., 0.], [47., 4., 7.], STEEL);
        let lift = if stopped { 3. } else { 0. };
        self.pipe([0., 12., 0.], [0., 29., 0.], 8., RIM);
        for h in [15., 19., 23.] {
            self.pipe([0., h + lift, 0.], [0., h + lift + 2.5, 0.], 13., COPPER);
        }
        self.pipe([0., 26., 0.], [0., 31., 0.], 17., IRON);
        self.pipe([0., 31., 0.], [0., 32., 0.], 11., COPPER);
    }

    fn rails(&mut self, along_x: bool, offset: f32, start: f32, end: f32) {
        // A recessed iron bed with flush ties. The rails stay below one
        // source pixel so they do not interfere with the walking surface.
        let axis = |a, h, b| if along_x { [a, h, b] } else { [b, h, a] };
        self.plate(
            axis((start + end) * 0.5, 0.08, offset),
            axis(end - start, 0.16, 16.),
            IRON,
        );
        for i in 0..((end - start) / 4.) as usize {
            self.plate(
                axis(start + 2. + 4. * i as f32, 0.24, offset),
                axis(2.25, 0.24, 15.),
                STEEL,
            );
        }
        for edge in [offset - 5.5, offset + 5.5] {
            self.plate(
                axis((start + end) * 0.5, 0.35, edge),
                axis(end - start, 0.7, 1.4),
                RIM,
            );
        }
    }

    // Each bend occupies one quarter of the drawing. Both rail radii meet
    // the flanges on the straight sections exactly at the source edges.
    fn bend(&mut self, corner_x: f32, corner_z: f32) {
        let dx = if corner_x == 0. { 1. } else { -1. };
        let dz = -corner_z.signum();
        self.plate([8., 0.08, corner_z * 0.5], [16., 0.16, 16.], IRON);
        let point = |radius: f32, angle: f32, height| {
            let (sin, cos) = angle.sin_cos();
            [
                corner_x + dx * (radius * cos).max(0.08),
                height,
                corner_z + dz * (radius * sin).max(0.08),
            ]
        };
        for i in 0..4 {
            let angle = (i as f32 + 0.5) * FRAC_PI_2 / 4.;
            self.pipe(point(1., angle, 0.21), point(15., angle, 0.21), 0.37, STEEL);
        }
        for radius in [2.5, 13.5] {
            for i in 0..8 {
                let a = i as f32 * FRAC_PI_2 / 8.;
                let b = (i + 1) as f32 * FRAC_PI_2 / 8.;
                self.pipe(point(radius, a, 0.42), point(radius, b, 0.42), 0.8, RIM);
            }
        }
    }

    fn drain(&mut self, x: f32, length: f32) {
        self.plate([x, 0.08, -12.], [length, 0.16, 8.], IRON);
        for i in 0..(length / 4.) as usize {
            let x = x - length * 0.5 + 2. + 4. * i as f32;
            self.plate([x, 0.21, -12.], [2., 0.22, 8.], STEEL);
        }
        self.plate([x, 0.28, -8.5], [length, 0.38, 1.], COPPER);
    }
}

fn block(cells: &[&VisualTile], g: &GridGeometry, sheet: &str, x: usize, z: usize) -> Option<u16> {
    if x + 4 > g.width || z + 4 > g.height {
        return None;
    }
    let id = cells[z * g.width + x].source.metatile_id;
    for dz in 0..4 {
        for dx in 0..4 {
            let s = &cells[(z + dz) * g.width + x + dx].source;
            if s.tileset_id.as_ref() != sheet
                || s.metatile_id != id
                || usize::from(s.subtile_column) != dx
                || usize::from(s.subtile_row) != dz
            {
                return None;
            }
        }
    }
    Some(id)
}

// Repaints can replace the floor drawing with tiles from a donor sheet.
// The rescue scripts keep their entrances at the same map coordinates.
fn rescue_entrance(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, grid: &GridGeometry) {
    let (block, offset) = match frame.map_id.as_ref() {
        // Finn emerges on (17, 11), in the southeast quarter of the block.
        "MnIronDrillCore" => (IVec2::new(16, 10), 3),
        "MnBoundaryIntake" => (IVec2::new(10, 16), 2),
        _ => return,
    };
    let corner = block * 2 - frame.grid_origin;
    let (Ok(x), Ok(z)) = (usize::try_from(corner.x), usize::try_from(corner.y)) else {
        return;
    };
    if x + 4 > grid.width || z + 4 > grid.height {
        return;
    }
    let (west, _, north, _) = grid.bounds(x + offset, z + offset);
    // The drill aisle sits on a raised cave shelf. Use the same walkable
    // surface as the actor so the shelf cannot cover the rungs.
    let support = mesh
        .footing_heights
        .get((z + offset) * grid.width + x + offset)
        .copied()
        .unwrap_or_default();
    let mut part = Machine {
        out: &mut mesh.solid,
        center: Vec3::new(west, support, north),
        scale: Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / SOURCE_TILE_HEIGHT,
    };
    if frame.map_id.as_ref() == "MnIronDrillCore" {
        rescue_hatch::draw(&mut part);
    } else {
        intake::rescue_steps(&mut part);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let map = frame.map_id.as_ref();
    wall_works::append(mesh, frame, g);
    let sheet = match map {
        "MnMinneapolisDispatchOffice" => return dispatch::append(mesh, frame, cells, g),
        "MnBoundaryIntake" => "mn_verdigrim_intake",
        "MnIronHaulage" | "MnIronPumpGallery" => "mn_iron_haulage_rock",
        "MnIronVentilation" => "mn_iron_vent_rock",
        "MnIronSump" => "mn_iron_sump_rock",
        "MnIronDrillCore" => "mn_iron_core_rock",
        _ => return headquarters::append(mesh, frame, cells, g),
    };
    rescue_entrance(mesh, frame, g);
    let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) / SOURCE_TILE_HEIGHT;
    for (i, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if source.subtile_column != 0
            || source.subtile_row != 0
            || source.tileset_id.as_ref() != sheet
        {
            continue;
        }
        let (x, z) = (i % g.width, i / g.width);
        let Some(id) = block(cells, g, sheet, x, z) else {
            continue;
        };
        // Half-rock, half-grate drawings have no full cave donor. Fit the
        // rock to the actual support even when the other half is submerged.
        if matches!(
            (sheet, id),
            ("mn_iron_haulage_rock", 0x4c | 0x61)
                | ("mn_iron_sump_rock", 0x44 | 0x4d)
                | ("mn_iron_core_rock", 0x4e)
        ) {
            for (dx, dz) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                let at = (z + dz) * g.width + x + dx;
                if ![0x0c, 0x0d, 0x1c, 0x1d]
                    .iter()
                    .enumerate()
                    .all(|(j, glyph)| {
                        cells[at + j / 2 * g.width + j % 2].source.tile_index == *glyph
                    })
                {
                    continue;
                }
                let (w, _, n, _) = g.bounds(x + dx, z + dz);
                let (_, e, _, s) = g.bounds(x + dx + 1, z + dz + 1);
                let first = mesh.solid.positions.len();
                let origin = frame.grid_origin.to_array();
                cave_stones::append(
                    &mut mesh.solid,
                    [w, e, n, s],
                    mesh.footing_heights.get(at).copied().unwrap_or_default(),
                    10. * scale.y,
                    false,
                    false,
                    [origin[0] + (x + dx) as i32, origin[1] + (z + dz) as i32],
                );
                for j in first..mesh.solid.positions.len() {
                    mesh.solid.uvs[j] = cave_cliff::stone_uv(
                        Vec3::from_array(mesh.solid.positions[j]),
                        g,
                        origin,
                        false,
                    );
                }
            }
        }
        let (west, _, north, _) = g.bounds(x, z);
        let start = mesh.solid.positions.len();
        let mut part = Machine {
            out: &mut mesh.solid,
            center: Vec3::new(west + 2. * g.tile_width, 0., north + 2. * g.tile_height),
            scale,
        };
        // Warp and switch coordinates are in 16px squares. A source block
        // starts at the north-west corner of a 2x2 group of those squares.
        let pos = [
            frame.grid_origin.x + x as i32,
            frame.grid_origin.y + z as i32,
        ];
        if pos.iter().any(|&v| v % 4 != 0) {
            continue;
        }
        let pos = pos.map(|v| v / 2);
        match (map, pos, id, source.tile_index) {
            ("MnBoundaryIntake", _, _, _) => intake::draw(&mut part, pos, id),
            ("MnIronHaulage", [26, 10], 0x41, 0x2e)
            | ("MnIronPumpGallery", [30, 6] | [18, 16], 0x41, 0x2e)
            | ("MnIronVentilation", [20, 18], 0x41, 0x2e)
            | ("MnIronSump", [22, 8], 0x41, 0x2e) => part.shutter(map == "MnIronSump"),
            ("MnIronHaulage", [34, 6], 0x40, 0) | ("MnIronVentilation", [16, 16], 0x40, 0) => {
                part.valve()
            }
            ("MnIronHaulage", [14, 6], 0x40, 0) | ("MnIronSump", [24, 20], 0x48, 0x4d) => {
                part.instruments()
            }
            ("MnIronVentilation", [12, 4], 0x43, 0x26) => part.fan(),
            ("MnIronPumpGallery", [28, 16], 0x63, 0xfe)
            | ("MnIronDrillCore", [18, 4], 0x50, 0xfe) => {
                part.console(profile::shape_for_source(source).surface_height(SOURCE_TILE_HEIGHT));
            }
            ("MnIronDrillCore", [12, 8], 0x51, 0xf6) => {
                let at = |dx: usize, dz: usize| block(cells, g, sheet, x + dx, z + dz);
                let [
                    Some(0x52),
                    Some(motor @ (0x44 | 0x12 | 0x16)),
                    Some(0x43),
                    Some(0x53),
                    Some(0x54),
                ] = [at(4, 0), at(0, 4), at(4, 4), at(0, 8), at(4, 8)]
                else {
                    continue;
                };
                part.center += Vec3::new(16., 0., 32.) * scale;
                part.drill(motor == 0x16);
            }
            ("MnIronHaulage", _, 0x53 | 0x54, _)
            | ("MnIronSump", _, 0x52, _)
            | ("MnIronDrillCore", _, 0x4a, _) => part.rails(false, 8., -16., 16.),
            ("MnIronHaulage", _, 0x52, _)
            | ("MnIronSump", _, 0x53, _)
            | ("MnIronDrillCore", _, 0x4b, _) => part.rails(false, 8., -16., 0.),
            ("MnIronDrillCore", _, 0x49, 0x5a) => {
                part.drain(0., 32.);
                part.rails(false, 8., 0., 16.);
            }
            ("MnIronDrillCore", _, 0x4d, 0x5a) => part.drain(0., 32.),
            ("MnIronDrillCore", _, 0x4e, 0x5a) => part.drain(-8., 16.),
            ("MnIronDrillCore", _, 0x4c, 0x15) => part.drain(8., 16.),
            ("MnIronHaulage", _, 0x55, 1) => {
                part.rails(true, 8., -16., 0.);
                part.bend(0., 16.);
            }
            ("MnIronHaulage", _, 0x56, 0x16) => part.rails(true, 8., 0., 16.),
            ("MnIronHaulage", _, 0x57, 0x16) => part.rails(true, 8., -16., 16.),
            ("MnIronHaulage", _, 0x58, 1) => part.bend(16., 16.),
            ("MnIronHaulage", _, 0x59, 1) => part.bend(16., -16.),
            ("MnIronHaulage", _, 0x5b, 0x63) => part.rails(true, -8., -16., 0.),
            ("MnIronSump", _, 0x4f, 1) => part.rails(false, -8., 0., 16.),
            ("MnIronSump", _, 0x50, 1) => part.rails(false, 8., -16., 16.),
            ("MnIronSump", _, 0x51, 1) => part.rails(false, 8., 0., 16.),
            ("MnIronHaulage", _, 0x5a | 0x5d, _) | ("MnIronVentilation", _, 0x4d, _) => {
                part.rails(true, -8., -16., 16.)
            }
            ("MnIronPumpGallery", _, 0x5e, 1) => part.rails(true, 8., 0., 16.),
            ("MnIronPumpGallery", _, 0x5f..=0x61, _) => part.rails(true, 8., -16., 16.),
            _ => continue,
        }
        if part.out.positions[start..]
            .iter()
            .any(|p| p[1] > 8. * scale.y)
        {
            part.out
                .cutaway_ranges
                .push(start..part.out.positions.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use crystal_render_api::VisualTileSource;

    use super::*;

    fn fixture(
        map: &str,
        sheet: &str,
        pos: [i32; 2],
        columns: usize,
        blocks: &[(u16, u16)],
    ) -> SurfaceMeshData {
        let grid = GridGeometry {
            width: columns * 4,
            height: blocks.len() / columns * 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let frame = VisualWorldFrame {
            map_id: map.into(),
            grid_origin: IVec2::from_array(pos) * 2,
            ..Default::default()
        };
        let tiles: Vec<_> = (0..grid.width * grid.height)
            .map(|i| {
                let (x, z) = (i % grid.width, i / grid.width);
                let (metatile_id, tile_index) = blocks[z / 4 * columns + x / 4];
                VisualTile {
                    column: x as u32,
                    row: z as u32,
                    texture: Default::default(),
                    priority: false,
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: sheet.into(),
                        metatile_id,
                        tile_index,
                        subtile_column: (x % 4) as u8,
                        subtile_row: (z % 4) as u8,
                    },
                }
            })
            .collect();
        let mut mesh = TerrainMeshData::default();
        append(&mut mesh, &frame, &tiles.iter().collect::<Vec<_>>(), &grid);
        let out = mesh.solid;
        assert!(
            out.positions
                .iter()
                .all(|&[x, y, z]| (0.0..=32.).contains(&y)
                    && (0.0..=grid.width as f32 * 8.).contains(&x)
                    && (0.0..=grid.height as f32 * 8.).contains(&z)),
            "{map} fixture extends into a neighboring square"
        );
        out
    }

    fn intake_at(pos: [i32; 2], id: u16) -> SurfaceMeshData {
        fixture(
            "MnBoundaryIntake",
            "mn_verdigrim_intake",
            pos,
            1,
            &[(id, 0)],
        )
    }

    #[test]
    fn headquarters_workstations_require_a_complete_pair_and_keep_the_stamped_paper() {
        for (map, pos, id) in [
            ("MnIceOperations", [8, 8], 0x5f),
            ("MnIceMaintenance", [6, 8], 0x61),
            ("MnIceRecords", [10, 14], 0x63),
            ("MnIceTransfer", [10, 10], 0x65),
        ] {
            let draw = |origin, right| {
                fixture(
                    map,
                    "mn_ice_headquarters",
                    origin,
                    2,
                    &[(id, 0), (right, 0)],
                )
            };
            let desk = draw(pos, id + 1);
            assert_eq!(desk.cutaway_ranges.len(), 1, "{map}");
            assert!(desk.positions.iter().all(|p| p[1] < 25.));
            assert!(
                desk.positions
                    .iter()
                    .zip(&desk.colors)
                    .any(|(&[x, y, z], c)| {
                        (21.0..28.).contains(&x)
                            && (21.0..28.).contains(&z)
                            && y > 10.
                            && c[0] > 0.7
                            && c[1] < 0.15
                    }),
                "missing stamp on {map}"
            );
            assert!(draw(pos, 0x45).positions.is_empty());
            assert!(draw([0, 0], id + 1).positions.is_empty());
        }
    }

    #[test]
    fn headquarters_cargo_and_relay_leave_switch_approaches_clear() {
        let cargo = |pos, a, b| {
            fixture(
                "MnIceCargoBasement",
                "underground",
                pos,
                2,
                &[(a, 0), (b, 0)],
            )
        };
        assert_eq!(cargo([12, 14], 0x55, 0x56).cutaway_ranges.len(), 1);
        assert!(cargo([12, 14], 0x55, 0x48).positions.is_empty());
        for pos in [[8, 16], [22, 6]] {
            assert_eq!(cargo(pos, 0x38, 0x58).cutaway_ranges.len(), 1);
            assert!(cargo(pos, 0x0d, 0x58).positions.is_empty());
            assert!(cargo(pos, 0x38, 0x48).positions.is_empty());
        }
        let relay = |id| {
            fixture(
                "MnIceRelayFloor",
                "facility",
                [20, 2],
                2,
                &[(0x28, 0), (id, 0)],
            )
        };
        let panel = relay(0x7d);
        assert_eq!(panel.cutaway_ranges.len(), 1);
        assert!(panel.positions.iter().all(|p| p[2] <= 16. && p[0] <= 32.));
        assert!(relay(0x5b).positions.is_empty());
        let call = fixture("MnIceRelayFloor", "facility", [12, 8], 1, &[(0x7d, 0)]);
        assert_eq!(call.cutaway_ranges.len(), 1);
    }

    #[test]
    fn headquarters_pads_mark_only_the_active_square() {
        let mut letters = Vec::new();
        for id in [0x67, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76] {
            let pad = fixture(
                "MnIceOperations",
                "mn_ice_headquarters",
                [4, 4],
                1,
                &[(id, 0)],
            );
            assert!(!pad.indices.is_empty());
            assert!(pad.cutaway_ranges.is_empty());
            assert!(
                pad.positions
                    .iter()
                    .all(|&[x, y, z]| x >= 16. && y < 1. && z <= 16.)
            );
            assert!(!letters.contains(&pad.positions));
            letters.push(pad.positions);
        }
    }

    #[test]
    fn headquarters_shutters_follow_the_live_block_only_on_the_new_floors() {
        for (map, pos, floor) in [
            ("MnIceOperations", [6, 8], 0x57),
            ("MnIceOperations", [16, 14], 0x57),
            ("MnIceMaintenance", [14, 6], 0x58),
            ("MnIceRecords", [18, 16], 0x59),
            ("MnIceTransfer", [16, 6], 0x5a),
            ("MnIceTransfer", [20, 16], 0x5a),
        ] {
            let draw = |gate, neighbor| {
                fixture(
                    map,
                    "mn_ice_headquarters",
                    pos,
                    2,
                    &[(gate, 0), (neighbor, 0)],
                )
            };
            let shut = draw(0x19, floor);
            assert_eq!(shut.cutaway_ranges.len(), 1);
            assert!(shut.positions.iter().all(|p| p[0] <= 32.));
            assert!(draw(0x07, floor).positions.is_empty());
            assert!(draw(0x19, 0x45).positions.is_empty());
        }
    }

    #[test]
    fn intake_rescue_steps_leave_ivers_route_clear() {
        let steps = intake_at([10, 16], 0x4d);
        assert!(steps.positions.iter().any(|&[x, y, _]| x > 26. && y > 6.));
        assert!(
            steps
                .positions
                .iter()
                .all(|&[x, y, _]| y < 8. && (x > 13. || y < 0.6))
        );
        assert!(steps.cutaway_ranges.is_empty());
        assert!(intake_at([10, 14], 0x4d).positions.is_empty());
        assert_eq!(steps, intake_at([10, 16], 0x07));
        assert_eq!(
            steps,
            fixture("MnBoundaryIntake", "facility", [10, 16], 1, &[(7, 1)])
        );
    }

    #[test]
    fn intake_switches_keep_their_identity_and_change_physically() {
        let marked = |part: &SurfaceMeshData, center: f32| {
            part.positions
                .iter()
                .any(|&[x, y, z]| (x - center).abs() < 5. && y > 6. && z > 25.)
        };
        let drive = intake_at([16, 10], 0x4d);
        let sump = intake_at([20, 18], 0x4e);
        let bypass = intake_at([12, 10], 0x4f);
        assert_ne!(drive.positions, sump.positions);
        assert_ne!(sump.positions, bypass.positions);
        assert_ne!(drive.positions, bypass.positions);
        for (pos, before, completed) in [
            ([16, 10], drive, 0x44),
            ([20, 18], sump, 0x44),
            ([12, 10], bypass, 0x45),
        ] {
            let old = intake_at(pos, 0x16);
            assert!(
                marked(&old, 24.) && !marked(&old, 8.),
                "right-only button at {pos:?}"
            );
            let after = intake_at(pos, completed);
            assert_ne!(before.positions, after.positions);
            assert_ne!(before.colors, after.colors);
            for part in [before, after] {
                assert_eq!(part.cutaway_ranges.len(), 1);
                assert_eq!(part.cutaway_ranges[0], 0..part.positions.len());
                for center in [8., 24.] {
                    assert!(
                        marked(&part, center),
                        "missing south face at {pos:?} + {center}"
                    );
                }
            }
        }
        assert!(intake_at([0, 0], 0x16).positions.is_empty());
        assert!(intake_at([4, 18], 0x4d).positions.is_empty(), "old stair");
        assert!(intake_at([16, 10], 0x45).positions.is_empty());
        assert!(intake_at([12, 10], 0x07).positions.is_empty());
    }

    #[test]
    fn intake_chamber_releases_the_gate_and_preserves_the_landing() {
        for (pos, block) in [
            ([4, 4], 0x12),
            ([6, 12], 0x13),
            ([20, 8], 0x19),
            ([22, 8], 0x42),
            ([24, 10], 0x02),
            ([26, 8], 0x02),
        ] {
            assert!(
                !intake_at(pos, block).positions.is_empty(),
                "fixture at {pos:?}"
            );
            assert!(
                intake_at(pos, 7).positions.is_empty(),
                "open floor at {pos:?}"
            );
        }
        let pipe = intake_at([22, 10], 0x46);
        assert!(!pipe.positions.is_empty());
        assert!(pipe.positions.iter().all(|&[x, _, z]| x <= 16. || z <= 16.));
    }

    #[test]
    fn shutters_follow_the_live_gate_drawing() {
        for (map, sheet, pos) in [
            ("MnIronHaulage", "mn_iron_haulage_rock", [26, 10]),
            ("MnIronPumpGallery", "mn_iron_haulage_rock", [30, 6]),
            ("MnIronPumpGallery", "mn_iron_haulage_rock", [18, 16]),
            ("MnIronVentilation", "mn_iron_vent_rock", [20, 18]),
            ("MnIronSump", "mn_iron_sump_rock", [22, 8]),
        ] {
            let draw = |id, glyph| fixture(map, sheet, pos, 1, &[(id, glyph)]);
            let gate = draw(0x41, 0x2e);
            assert!(!gate.indices.is_empty(), "{map} shutter");
            assert_eq!(gate.cutaway_ranges[0], 0..gate.positions.len());
            assert!(draw(0x41, 0x16).positions.is_empty(), "wrong drawing");
            assert!(draw(0x0d, 0x16).positions.is_empty(), "opened gate");
            assert!(
                fixture(map, "cave", pos, 1, &[(2, 0x16)])
                    .positions
                    .is_empty(),
                "projected floor"
            );
        }
    }

    #[test]
    fn instruments_keep_the_approach_clear_and_grates_stay_low() {
        for (map, sheet, pos, block) in [
            ("MnIronHaulage", "mn_iron_haulage_rock", [34, 6], (0x40, 0)),
            (
                "MnIronVentilation",
                "mn_iron_vent_rock",
                [16, 16],
                (0x40, 0),
            ),
            (
                "MnIronVentilation",
                "mn_iron_vent_rock",
                [12, 4],
                (0x43, 0x26),
            ),
            ("MnIronSump", "mn_iron_sump_rock", [24, 20], (0x48, 0x4d)),
            (
                "MnIronPumpGallery",
                "mn_iron_haulage_rock",
                [28, 16],
                (0x63, 0xfe),
            ),
            (
                "MnIronDrillCore",
                "mn_iron_core_rock",
                [18, 4],
                (0x50, 0xfe),
            ),
        ] {
            let part = fixture(map, sheet, pos, 1, &[block]);
            assert_eq!(part.cutaway_ranges.len(), 1, "{map} fixture");
            if map == "MnIronDrillCore" {
                assert!(
                    part.positions.iter().all(|p| p[2] <= 16.),
                    "switch covers south approach"
                );
            }
        }
        let rails = fixture(
            "MnIronDrillCore",
            "mn_iron_core_rock",
            [10, 16],
            1,
            &[(0x4a, 1)],
        );
        assert!(!rails.positions.is_empty());
        assert!(rails.positions.iter().all(|p| p[1] < 1.));
        assert!(rails.cutaway_ranges.is_empty());
    }

    #[test]
    fn rail_bends_and_drain_covers_fit_their_private_drawing() {
        for (id, first) in [(0x55, 1), (0x58, 1), (0x59, 1)] {
            let corner = fixture(
                "MnIronHaulage",
                "mn_iron_haulage_rock",
                [0, 0],
                1,
                &[(id, first)],
            );
            assert!(!corner.indices.is_empty());
            assert!(corner.positions.iter().all(|p| p[1] < 1.));
        }
        let drain = fixture(
            "MnIronDrillCore",
            "mn_iron_core_rock",
            [6, 14],
            1,
            &[(0x4d, 0x5a)],
        );
        assert!(!drain.indices.is_empty());
        assert!(drain.positions.iter().all(|p| p[2] <= 8. && p[1] < 1.));
    }

    #[test]
    fn dispatch_latch_slides_clear_of_both_exit_squares() {
        let draw = |gate, corner| {
            let mut blocks = [(0x48, 1); 12];
            blocks[0].0 = 0x47;
            blocks[3].0 = 0x47;
            blocks[6].0 = gate;
            blocks[9].0 = corner;
            blocks[10].0 = 0x4a;
            blocks[11].0 = 0x4a;
            fixture(
                "MnMinneapolisDispatchOffice",
                "mn_northstar_holding",
                [12, 2],
                3,
                &blocks,
            )
        };
        let closed = draw(0x38, 0x49);
        let open = draw(5, 0x49);
        assert!(!open.indices.is_empty());
        for z in [64., 80.] {
            let blocked = |mesh: &SurfaceMeshData| {
                mesh.positions
                    .iter()
                    .any(|&[x, y, depth]| x < 16. && y > 6. && depth > z && depth < z + 16.)
            };
            assert!(blocked(&closed));
            assert!(!blocked(&open));
        }
        assert!(draw(0x38, 5).indices.is_empty());
        assert!(draw(0x0b, 0x49).indices.is_empty());
    }

    #[test]
    fn rescue_hatch_clears_the_raised_cave_floor() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 32.,
            tile_height: 32.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let frame = VisualWorldFrame {
            map_id: "MnIronDrillCore".into(),
            grid_origin: IVec2::new(32, 20),
            ..Default::default()
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![24.; 16],
            ..Default::default()
        };
        rescue_entrance(&mut mesh, &frame, &grid);
        assert!(!mesh.solid.indices.is_empty());
        assert!(mesh.solid.positions.iter().all(|p| p[1] >= 24.));
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 36.));
    }

    #[test]
    fn finn_climbs_out_of_a_single_low_hatch_on_the_east_aisle() {
        let draw = |map, pos, floor| fixture(map, "cave", pos, 1, &[(floor, 1)]);
        let map = "MnIronDrillCore";
        let hatch = draw(map, [16, 10], 2);
        assert!(!hatch.indices.is_empty());
        assert!(hatch.cutaway_ranges.is_empty());
        assert_eq!(hatch, draw(map, [16, 10], 0x6f));
        assert!(draw(map, [18, 10], 2).indices.is_empty());
        assert!(draw(map, [15, 10], 2).indices.is_empty());
        assert!(draw("MnIronSump", [16, 10], 2).indices.is_empty());
        for &[x, y, z] in &hatch.positions {
            assert!((16.0..=32.).contains(&x) && (16.0..=32.).contains(&z));
            assert!(y <= 5., "rail above knee level");
            assert!(
                y < 1. || (x - 24.).abs() > 5.,
                "keep the northward stride clear"
            );
        }
    }

    #[test]
    fn drill_tracks_authored_motor_changes_and_requires_both_decks() {
        let draw = |motor, deck| {
            fixture(
                "MnIronDrillCore",
                "mn_iron_core_rock",
                [12, 8],
                2,
                &[
                    (0x51, 0xf6),
                    (0x52, 0xf6),
                    (motor, 0x2e),
                    (0x43, 0x2e),
                    (0x53, 0x2e),
                    (deck, 0x2e),
                ],
            )
        };
        let initial = draw(0x44, 0x54);
        assert!(!initial.indices.is_empty());
        assert_eq!(initial, draw(0x12, 0x54));
        let stopped = draw(0x16, 0x54);
        assert_eq!(initial.indices, stopped.indices);
        assert_ne!(initial.positions, stopped.positions);
        assert_ne!(initial.colors, stopped.colors);
        assert!(draw(0x44, 0x0d).positions.is_empty());
    }
}
