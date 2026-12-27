//! The Leech hatchery equipment is six complete objects, not dozens of
//! little painted tables. Use the exact already-authenticated native quarter
//! plots, preserving its native visual meanings in dimensional equipment.
use super::*;
use crate::scenery_finish::ATLAS_PAINT_UV;
#[path = "hatchery/aquatic.rs"]
mod aquatic;
const OWNER: &str = "MnWcnLeechLakeHatcheryLab";
const STEEL: Paint = [0.42, 0.52, 0.56];
const EDGE: Paint = [0.20, 0.32, 0.39];
const PALE: Paint = [0.66, 0.78, 0.80];
const GLASS: Paint = [0.20, 0.53, 0.61];
const DARK: Paint = [0.055, 0.14, 0.20];
const GOLD: Paint = [0.94, 0.66, 0.19];
#[derive(Clone, Copy)]
struct Equipment {
    at: [usize; 2],
    size: [usize; 2],
    role: u8,
    kind: u8,
}
const EQUIPMENT: &[Equipment] = &[
    Equipment {
        at: [2, 2],
        size: [6, 4],
        role: b'D',
        kind: 0,
    },
    Equipment {
        at: [10, 2],
        size: [4, 2],
        role: b'D',
        kind: 1,
    },
    Equipment {
        at: [14, 4],
        size: [2, 2],
        role: b'D',
        kind: 2,
    },
    Equipment {
        at: [2, 8],
        size: [4, 2],
        role: b'D',
        kind: 0,
    },
    Equipment {
        at: [12, 8],
        size: [4, 2],
        role: b'B',
        kind: 3,
    },
    Equipment {
        at: [2, 10],
        size: [2, 2],
        role: b'D',
        kind: 4,
    },
];
struct Model<'a> {
    mesh: &'a mut TerrainMeshData,
    origin: [f32; 2],
    scale: [f32; 3],
    width: f32,
    depth: f32,
}
impl Model<'_> {
    fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [
            self.origin[0] + x * self.scale[0],
            y * self.scale[1],
            self.origin[1] + z * self.scale[2],
        ]
    }
    fn block(&mut self, b: [f32; 6], paint: Paint) {
        let a = self.point([b[0], b[2], b[4]]);
        let d = self.point([b[1], b[3], b[5]]);
        let start = self.mesh.solid.positions.len();
        architecture_box(
            &mut self.mesh.solid,
            [a[0], d[0], a[1], d[1], a[2], d[2]],
            paint,
        );
        self.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    }
    fn face(&mut self, p: [[f32; 3]; 4], paint: Paint) {
        let v = p.map(|a| self.point(a));
        let [a, b, c, _] = v.map(Vec3::from_array);
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let start = self.mesh.solid.positions.len();
        append_solid_quad(
            &mut self.mesh.solid,
            v,
            n.to_array(),
            [paint[0], paint[1], paint[2], 1.],
        );
        self.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    }
    fn tank(&mut self) {
        let (w, d) = (self.width, self.depth);
        // Continuous steel base, thin glazing supports, and a recessed wet
        // interior. Fish and glass are true world meshes from aquatic.rs.
        self.block([1., w - 1., 0., 2.6, 1., d - 1.], DARK);
        self.block([0.4, w - 0.4, 2.6, 4.72, 0.4, d - 0.4], STEEL);
        aquatic::aquarium(self);
        for z in [0.76, d - 1.38] {
            self.block([0.45, w - 0.45, 4.72, 5.22, z - 0.32, z + 0.93], EDGE);
            self.block([0.45, w - 0.45, 17.0, 17.68, z - 0.32, z + 0.93], PALE);
            self.block([0.63, w - 0.63, 16.83, 17.03, z - 0.12, z + 0.70], DARK);
            // Few narrow vertical glazing posts, not opaque blue walls.
            for x in [1.0, w / 2., w - 1.65] {
                self.block([x, x + 0.62, 5.22, 17.0, z, z + 0.62], STEEL);
            }
        }
        for x in [0.76, w - 1.38] {
            self.block([x - 0.32, x + 0.93, 4.72, 5.22, 0.45, d - 0.45], EDGE);
            self.block([x - 0.32, x + 0.93, 17.0, 17.68, 0.45, d - 0.45], PALE);
            self.block([x - 0.12, x + 0.70, 16.83, 17.03, 0.63, d - 0.63], DARK);
        }
        for x in [8., w - 13.] {
            self.block([x, x + 5., 17.68, 19.7, 0.6, 5.8], EDGE);
            self.block([x + 1., x + 4., 19.7, 20.4, 1.3, 5.0], PALE);
            self.block([x + 2., x + 3.1, 16.0, 19.7, 5.4, 7.8], STEEL);
        }
        self.block(
            [w / 2. - 6., w / 2. + 6., 3.05, 4.05, d - 1.1, d - 0.1],
            EDGE,
        );
        self.block(
            [w / 2. - 0.6, w / 2. + 0.6, 2.35, 5.15, d - 1.35, d - 0.3],
            PALE,
        );
    }
    fn incubator(&mut self) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0.0, 2.4, 1.0, d - 1.0], DARK);
        self.block([1.2, w - 1.2, 2.4, 14.2, 1.2, d - 1.2], STEEL);
        self.block([0.5, w - 0.5, 14.2, 15.4, 0.5, d - 0.5], PALE);
        self.block([2., w - 2., 15.42, 15.65, 2., d - 2.], DARK);
        // Two actual egg racks with shallow formed wells and individual
        // creamy faceted eggs, not painted ovals on a horizontal sprite.
        for row in 0..2 {
            for i in 0..8 {
                let x = 6. + i as f32 * (w - 12.) / 7.;
                let z = 11. + row as f32 * (d - 22.);
                aquatic::ellipsoid(self, [x, 15.75, z], [2.65, 0.45, 2.70], EDGE, 10);
                aquatic::ellipsoid(
                    self,
                    [x, 17.9, z],
                    [2.05, 2.35, 1.95],
                    if (i + row) % 3 == 0 {
                        [0.93, 0.75, 0.52]
                    } else {
                        [0.88, 0.84, 0.67]
                    },
                    10,
                );
                aquatic::ellipsoid(
                    self,
                    [x - 0.35, 19.27, z - 0.23],
                    [0.52, 0.35, 0.52],
                    [0.95, 0.90, 0.78],
                    7,
                );
            }
        }
        for x in (5..w as usize - 7).step_by(10) {
            let x = x as f32;
            self.block([x, x + 6., 5.6, 8.5, d - 1.24, d - 1.04], DARK);
            self.block([x, x + 5., 6.1, 6.4, d - 1.02, d - 0.90], PALE);
        }
        // Slender raised frame and actual transparent incubation lid.
        for x in [0.8, w - 1.5] {
            for z in [0.8, d - 1.5] {
                self.block([x, x + 0.70, 15.4, 21.30, z, z + 0.70], EDGE);
            }
        }
        self.block([0.65, w - 0.65, 21.05, 21.65, 0.65, 2.0], GOLD);
        self.block([0.65, w - 0.65, 21.05, 21.65, d - 2.0, d - 0.65], PALE);
        for x in [0.65, w - 2.0] {
            self.block([x, x + 1.35, 21.05, 21.65, 0.65, d - 0.65], PALE);
        }
        aquatic::incubator_lid(self, w, d);
    }
    fn filters(&mut self) {
        let (w, d) = (self.width, self.depth);
        self.block([0.5, w - 0.5, 0., 2.5, 0.5, d - 0.5], DARK);
        self.block([0.8, w - 0.8, 2.5, 23., 0.8, d - 0.8], STEEL);
        self.block([0.3, w - 0.3, 23., 24.2, 0.3, d - 0.3], PALE);
        // Independent filter-control doors, inset instruments and louvers.
        for x in [1.8, w / 2. + 1.2] {
            let right = x + w / 2. - 3.1;
            self.block([x, right, 3.2, 22.2, d - 0.79, d - 0.46], EDGE);
            self.block([x + 0.7, right - 0.7, 4.1, 21.4, d - 0.45, d - 0.28], STEEL);
            self.block([x + 2.1, right - 2.1, 14.0, 20.1, d - 0.27, d - 0.12], DARK);
            for i in 0..4 {
                let y = 15.0 + i as f32 * 1.10;
                self.block(
                    [
                        x + 3.0,
                        x + 3.0 + i as f32 * 0.60 + 1.4,
                        y,
                        y + 0.48,
                        d - 0.11,
                        d - 0.05,
                    ],
                    GLASS,
                );
            }
            for y in [5., 6.25, 7.50, 8.75] {
                self.block(
                    [x + 2.0, right - 2.0, y, y + 0.45, d - 0.27, d - 0.13],
                    DARK,
                );
            }
            self.block(
                [right - 1.4, right - 0.9, 10.2, 13.0, d - 0.24, d - 0.05],
                PALE,
            );
            self.block([x + 2.4, x + 3.4, 11.3, 12.3, d - 0.26, d - 0.1], GOLD);
        }
    }
    fn sonar(&mut self) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0., 2.8, 0.9, d - 0.9], DARK);
        self.block([1.2, w - 1.2, 2.8, 7.4, 1.2, d - 1.2], STEEL);
        let h = |z: f32| 19.0 - 10.5 * z / d;
        self.face(
            [[0., 7.3, 0.], [0., 7.3, d], [0., h(d), d], [0., h(0.), 0.]],
            EDGE,
        );
        self.face(
            [[w, 7.3, d], [w, 7.3, 0.], [w, h(0.), 0.], [w, h(d), d]],
            EDGE,
        );
        self.block([0.1, w - 0.1, 7.3, 19., 0.1, 1.2], EDGE);
        self.block([0.1, w - 0.1, 7.3, h(d), d - 1.2, d - 0.1], EDGE);
        let rect =
            |m: &mut Model, x0: f32, x1: f32, z0: f32, z1: f32, offset: f32, paint: Paint| {
                m.face(
                    [
                        [x0, h(z1) + offset, z1],
                        [x1, h(z1) + offset, z1],
                        [x1, h(z0) + offset, z0],
                        [x0, h(z0) + offset, z0],
                    ],
                    paint,
                );
            };
        let line = |m: &mut Model, a: [f32; 2], b: [f32; 2], thick: f32, paint: Paint| {
            let dx = b[0] - a[0];
            let dz = b[1] - a[1];
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.001 {
                return;
            }
            let p = |v: [f32; 2], side: f32| {
                let x = v[0] - side * dz / len * thick;
                let z = v[1] + side * dx / len * thick;
                [x, h(z) + 0.10, z]
            };
            m.face([p(a, 1.), p(b, 1.), p(b, -1.), p(a, -1.)], paint);
        };
        rect(self, 0.45, w - 0.45, 1.0, d - 1.0, 0.025, PALE);
        rect(self, 2.2, w - 2.2, 2.4, d - 6.7, 0.055, DARK);
        // Smooth inlaid oscilloscope-style hydrograph, not pixel art on a
        // large tilted plane. Depth grid, return trace and instrument legend.
        let end = w - 15.;
        // Tiny readable instrument labels follow the console's projection.
        for (i, rows) in [
            [3u8, 4, 2, 1, 6],
            [2, 5, 5, 5, 2],
            [5, 7, 7, 7, 5],
            [2, 5, 7, 5, 5],
            [6, 5, 6, 5, 5],
        ]
        .iter()
        .enumerate()
        {
            for (r, bits) in rows.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        let x = 4. + (i * 4 + col) as f32 * 0.48;
                        let z = 2.90 + r as f32 * 0.48;
                        rect(self, x, x + 0.45, z, z + 0.45, 0.11, [0.61, 0.86, 0.80]);
                    }
                }
            }
        }
        for z in (6..d as usize - 7).step_by(4) {
            line(
                self,
                [4., z as f32],
                [end, z as f32],
                0.085,
                [0.12, 0.27, 0.31],
            );
        }
        for x in (6..end as usize).step_by(7) {
            line(
                self,
                [x as f32, 5.],
                [x as f32, d - 8.],
                0.085,
                [0.12, 0.27, 0.31],
            );
        }
        let points = [
            [4., 18.],
            [10., 14.],
            [16., 19.],
            [23., 11.5],
            [29., 13.5],
            [35., 7.],
            [40., 15.],
            [end, 19.],
        ];
        for ab in points.windows(2) {
            line(self, ab[0], ab[1], 0.29, [0.25, 0.82, 0.72]);
        }
        for ab in [
            [4., 21.],
            [12., 20.],
            [19., 22.],
            [27., 19.],
            [34., 21.],
            [41., 18.],
            [end, 22.],
        ]
        .windows(2)
        {
            line(self, ab[0], ab[1], 0.15, [0.74, 0.55, 0.23]);
        }
        rect(self, end + 1.0, end + 1.3, 4.7, d - 8., 0.075, EDGE);
        for i in 0..5 {
            let z = 6. + i as f32 * 3.0;
            let span = 2. + ((i * 7) % 6) as f32;
            rect(
                self,
                end + 3.0,
                end + 3. + span,
                z,
                z + 0.86,
                0.10,
                if i == 4 { GOLD } else { GLASS },
            );
        }
        // Raised hardware in the lower strip: real small knobs and status keys.
        for x in [5., 13., 21., 29.] {
            self.block(
                [
                    x,
                    x + 4.0,
                    h(d - 3.) + 0.05,
                    h(d - 3.) + 0.55,
                    d - 4.5,
                    d - 2.0,
                ],
                EDGE,
            );
        }
        aquatic::ellipsoid(
            self,
            [w - 8., h(d - 3.) + 0.65, d - 3.],
            [1.6, 0.72, 1.6],
            DARK,
            10,
        );
        self.block([0., w, 7.0, 8.65, d - 1.2, d], PALE);
        self.block([w - 12., w - 4., 2.6, 4.4, d - 1.25, d - 0.95], DARK);
    }
    fn clerk(&mut self) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0., 2.2, 1.0, d - 1.0], DARK);
        self.block([1.0, w - 1.0, 2.2, 10.6, 1.0, d - 1.0], [0.53, 0.32, 0.17]);
        self.block([0.4, w - 0.4, 10.6, 12.0, 0.4, d - 0.4], [0.71, 0.46, 0.25]);
        self.block([4., 18., 12.1, 13.0, 3., 13.], STEEL);
        self.block([5., 17., 13., 19., 4., 6.5], EDGE);
        self.block([6., 16., 14.2, 17.9, 6.5, 6.8], DARK);
        self.block([7., 15., 16.3, 16.7, 6.8, 6.9], GLASS);
        for i in 0..4 {
            let x = 5. + i as f32 * 2.6;
            self.block([x, x + 1.5, 13.02, 13.25, 10.2, 11.5], DARK);
        }
        self.block([20., w - 3., 12.03, 12.2, 10., 21.], PALE);
        for z in [12., 14., 16., 18.] {
            self.block([21., w - 4.0, 12.21, 12.26, z, z + 0.30], EDGE);
        }
    }
}
/// The independent Winona river-survey tank uses the same native freshwater
/// glass, filter, moving fish and fitted substrate recipe. The caller owns
/// the authenticated plot and handles the terrain claim.
pub(in crate::mesh) fn append_survey_tank(mesh: &mut TerrainMeshData, origin: [f32;2], scale: [f32;3]) {
    let first = mesh.solid.positions.len();
    Model { mesh, origin, scale, width: 64., depth: 32. }.tank();
    mesh.solid.cutaway_ranges.push(first..mesh.solid.positions.len());
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    if !plots.iter().any(|p| plans()[p.plan].map == OWNER) {
        return;
    }
    for &slot in EQUIPMENT {
        let [x0, z0] = slot.at;
        let [w, d] = slot.size;
        let mut owned = Vec::with_capacity(w * d);
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                if let Some(&p) = plots.iter().find(|p| {
                    plans()[p.plan].map == OWNER && p.x == x && p.z == z && p.role == slot.role
                }) {
                    owned.push(p);
                }
            }
        }
        if owned.len() != w * d
            || owned.iter().any(|p| {
                p.indices(g.width)
                    .iter()
                    .any(|&i| claimed[i] || mesh.authored_cells[i].is_some())
            })
        {
            continue;
        }
        let first = owned[0];
        let (west, _, north, _) = g.bounds(first.column, first.row);
        // Retain a low floor wafer underneath cutaway equipment.
        for p in &owned {
            let (a, _, n, _) = g.bounds(p.column, p.row);
            let (_, b, _, z) = g.bounds(p.column + 1, p.row + 1);
            append_solid_quad(
                &mut mesh.solid,
                [[a, -0.01, n], [a, -0.01, z], [b, -0.01, z], [b, -0.01, n]],
                [0., 1., 0.],
                [0.15, 0.22, 0.25, 1.],
            );
        }
        let start_s = mesh.solid.positions.len();
        let start_t = mesh.textured.positions.len();
        let mut m = Model {
            mesh,
            origin: [west, north],
            scale: [g.tile_width / 8., g.tile_height / 8., g.tile_height / 8.],
            width: w as f32 * 16.,
            depth: d as f32 * 16.,
        };
        match slot.kind {
            0 => m.tank(),
            1 => m.incubator(),
            2 => m.filters(),
            3 => m.sonar(),
            _ => m.clerk(),
        }
        let sr = start_s..mesh.solid.positions.len();
        let tr = start_t..mesh.textured.positions.len();
        mesh.solid.cutaway_ranges.push(sr.clone());
        mesh.depth_coverage_solid_ranges.push(sr);
        if !tr.is_empty() {
            mesh.textured.cutaway_ranges.push(tr.clone());
            mesh.depth_coverage_textured_ranges.push(tr.clone());
            mesh.cutaway_links.push((start_s, start_t));
        }
        for p in owned {
            for i in p.indices(g.width) {
                claimed[i] = true;
                mesh.authored_cells[i] = Some("northstar/hatchery-equipment");
                mesh.footing_heights[i] = 0.;
            }
        }
    }
}

#[cfg(test)]
#[test]
fn hatchery_equipment_is_complete_native_volume_and_leaves_every_path() {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    let plan = plans().iter().find(|p| p.map == OWNER).unwrap();
    let (w, h) = (plan.width * 2, plan.height * 2);
    let g = GridGeometry {
        width: w,
        height: h,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut tiles = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let (block, _) = plan.cell(x / 2, y / 2).unwrap();
            VisualTile {
                column: x as u32,
                row: y as u32,
                source: VisualTileSource {
                    tileset_id: plan.bank.as_str().into(),
                    metatile_id: block,
                    subtile_column: (x % 4) as u8,
                    subtile_row: (y % 4) as u8,
                    tile_index: 0,
                },
                texture: Default::default(),
                animation_frames: None,
                priority: false,
            }
        })
        .collect::<Vec<_>>();
    let f = VisualWorldFrame {
        map_id: OWNER.into(),
        source_map_size_core_tiles: Some(UVec2::new(plan.width as u32, plan.height as u32)),
        grid_origin: IVec2::ZERO,
        ..Default::default()
    };
    let mut reserved = vec![false; w * h];
    let plots = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    let mut m = TerrainMeshData {
        authored_cells: vec![None; w * h],
        footing_heights: vec![0.; w * h],
        ..Default::default()
    };
    let mut claimed = vec![false; w * h];
    append(&mut m, &g, &plots, &mut claimed);
    let count = EQUIPMENT
        .iter()
        .map(|p| p.size[0] * p.size[1] * 4)
        .sum::<usize>();
    assert_eq!(claimed.iter().filter(|&&v| v).count(), count);
    assert_eq!(m.hatchery_swimmers.len(), 8);
    for fish in &m.hatchery_swimmers {
        let s = fish.swim;
        let [cx, cy, cz] = s.center;
        let tank = EQUIPMENT
            .iter()
            .filter(|t| t.kind == 0)
            .find(|tank| {
                let (a, _, n, _) = g.bounds(tank.at[0] * 2, tank.at[1] * 2);
                let (_, b, _, z) = g.bounds(
                    (tank.at[0] + tank.size[0]) * 2 - 1,
                    (tank.at[1] + tank.size[1]) * 2 - 1,
                );
                (a..b).contains(&cx) && (n..z).contains(&cz)
            })
            .expect("fish spawned only in an authenticated tank");
        let (a, _, n, _) = g.bounds(tank.at[0] * 2, tank.at[1] * 2);
        let (_, b, _, z) = g.bounds(
            (tank.at[0] + tank.size[0]) * 2 - 1,
            (tank.at[1] + tank.size[1]) * 2 - 1,
        );
        let radius = fish
            .mesh
            .positions
            .iter()
            .map(|p| p[0].hypot(p[2]))
            .fold(0., f32::max);
        let max_y = fish
            .mesh
            .positions
            .iter()
            .map(|p| p[1].abs())
            .fold(0., f32::max);
        assert!(cx - s.lane[0] - radius >= a + 1.2 && cx + s.lane[0] + radius <= b - 1.2);
        assert!(cz - s.lane[1] - radius >= n + 1.2 && cz + s.lane[1] + radius <= z - 1.2);
        let vertical = max_y + s.bob + 0.075 * radius;
        assert!(cy - vertical > 5.1 && cy + vertical < 15.95);
        assert_eq!(
            crate::hatchery_swimmers::Swim::from_wire(s.wire()).unwrap(),
            s
        );
    }
    assert_eq!(m.solid.cutaway_ranges.len(), EQUIPMENT.len());
    assert!(m.cutaway_links.is_empty());
    assert!(m.scenery.len() >= 11);
    assert!(
        m.scenery
            .iter()
            .all(|s| s.texture.alpha_mode() == bevy::prelude::AlphaMode::Blend)
    );
    assert!(
        m.scenery
            .iter()
            .flat_map(|s| s.mesh.colors.iter())
            .all(|c| c[3] < 0.35)
    );
    assert!(
        m.textured.positions.is_empty(),
        "no pasted fish or monitor sprites"
    );
    assert!(
        m.solid
            .positions
            .iter()
            .all(|p| p.iter().all(|v| v.is_finite()))
    );
    assert!(m.solid.positions.iter().any(|p| p[1] > 21.));
    assert!(claimed.iter().zip(reserved.iter()).all(|(&c, &r)| !c || r));
    assert!(m.footing_heights.iter().all(|v| *v == 0.));
    // Changed quarter invalidates the whole brood tank rather than a
    // partial raised object spilling into an unknown map edition.
    let p = plots.iter().find(|p| p.x == 2 && p.z == 2).unwrap();
    tiles[p.indices(w)[0]].source.metatile_id = u16::MAX;
    let mut reserved = vec![false; w * h];
    let incomplete = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    let mut m = TerrainMeshData {
        authored_cells: vec![None; w * h],
        footing_heights: vec![0.; w * h],
        ..Default::default()
    };
    let mut claimed = vec![false; w * h];
    append(&mut m, &g, &incomplete, &mut claimed);
    assert_eq!(m.solid.cutaway_ranges.len(), EQUIPMENT.len() - 1);
    assert_eq!(m.hatchery_swimmers.len(), 3);
    for z in 4..12 {
        for x in 4..16 {
            assert!(!claimed[z * w + x]);
        }
    }
}
