//! The Leech hatchery equipment is five complete objects, not dozens of
//! little painted tables. Use the exact already-authenticated native quarter
//! plots, retaining their original atlas art only on actual relevant surfaces.
use super::*;
use crate::scenery_finish::ATLAS_PAINT_UV;
const OWNER: &str = "MnWcnLeechLakeHatcheryLab";
const STEEL: Paint = [0.42, 0.52, 0.56];
const EDGE: Paint = [0.20, 0.32, 0.39];
const PALE: Paint = [0.66, 0.78, 0.80];
const AQUA: Paint = [0.13, 0.38, 0.49];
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
    grid: &'a GridGeometry,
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
    fn uv(&self, p: Plot) -> (f32, f32, f32, f32) {
        let (u0, _, v0, _) = self.grid.uv(p.column, p.row);
        let (_, u1, _, v1) = self.grid.uv(p.column + 1, p.row + 1);
        (u0, u1, v0, v1)
    }
    // The source art describes real pixels on the tank's water surface
    // and equipment controls. No same image is stamped down all four sides.
    fn top(&mut self, slot: Equipment, p: Plot, height: impl Fn(f32) -> f32) {
        let x = (p.x - slot.at[0]) as f32 * 16.;
        let z = (p.z - slot.at[1]) as f32 * 16.;
        let v = [
            [x, height(z + 16.), z + 16.],
            [x + 16., height(z + 16.), z + 16.],
            [x + 16., height(z), z],
            [x, height(z), z],
        ]
        .map(|a| self.point(a));
        let [a, b, c, _] = v.map(Vec3::from_array);
        let n = (b - a).cross(c - a).normalize();
        let (u0, u1, v0, v1) = self.uv(p);
        append_quad(
            &mut self.mesh.textured,
            v,
            n.to_array(),
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
    }
    fn front(&mut self, slot: Equipment, p: Plot, h: f32, z: f32) {
        let x = (p.x - slot.at[0]) as f32 * 16.;
        let row = (p.z - slot.at[1]) as f32;
        let step = h / slot.size[1] as f32;
        let lo = 2. + h - (row + 1.) * step;
        let hi = lo + step;
        let v = [[x, lo, z], [x + 16., lo, z], [x + 16., hi, z], [x, hi, z]].map(|a| self.point(a));
        let (u0, u1, v0, v1) = self.uv(p);
        append_quad(
            &mut self.mesh.textured,
            v,
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
    }
    fn tank(&mut self, slot: Equipment, plots: &[Plot]) {
        let (w, d) = (self.width, self.depth);
        // One contiguous plinth and steel bottom; tank glass as continuous
        // blue side panels, not tiled table legs under every individual square.
        self.block([1., w - 1., 0.0, 2.7, 1., d - 1.], DARK);
        self.block([0.4, w - 0.4, 2.55, 4.8, 0.4, d - 0.4], STEEL);
        self.block([1.25, w - 1.25, 4.8, 17.8, 1.25, d - 1.25], AQUA);
        for z in [0.75, d - 1.55] {
            self.block([0.8, w - 0.8, 4.65, 17.6, z, z + 0.80], GLASS);
            // Enameled frame above the visible water line.
            self.block([0.4, w - 0.4, 16.8, 18.6, z - 0.35, z + 1.2], PALE);
            self.block([0.55, w - 0.55, 5.0, 6.0, z - 0.08, z + 0.9], EDGE);
            for x in [1.4, w / 2., w - 2.4] {
                self.block([x, x + 1., 4.45, 18.7, z - 0.23, z + 0.95], STEEL);
            }
            // Thin broken reflections and blue waterline on the front tank.
            for x in (5..(w as usize - 8)).step_by(11) {
                self.block(
                    [x as f32, x as f32 + 4.2, 15.1, 15.43, z - 0.12, z - 0.02],
                    PALE,
                );
            }
        }
        for x in [0.75, w - 1.55] {
            self.block([x, x + 0.8, 4.65, 17.6, 0.8, d - 0.8], GLASS);
            self.block([x - 0.35, x + 1.2, 16.8, 18.6, 0.4, d - 0.4], PALE);
            self.block([x - 0.08, x + 0.9, 5.0, 6.0, 0.55, d - 0.55], EDGE);
        }
        // Genuine water surface and fish from the in-game illustration.
        for &p in plots {
            self.top(slot, p, |_| 17.82);
        }
        // Filters rise above the north edge, preserving the public south lane.
        for x in [8., w - 13.] {
            self.block([x, x + 5., 17.8, 20.2, 0.6, 5.8], EDGE);
            self.block([x + 1., x + 4., 20.2, 21.0, 1.3, 5.0], PALE);
            self.block([x + 2.0, x + 3.1, 18.0, 20.4, 5.4, 7.8], STEEL);
        }
        // Small feed-water valve and drain stub across the front base.
        self.block(
            [w / 2. - 6., w / 2. + 6., 3.05, 4.35, d - 1.1, d - 0.1],
            EDGE,
        );
        self.block(
            [w / 2. - 0.7, w / 2. + 0.7, 2.35, 5.7, d - 1.35, d - 0.3],
            PALE,
        );
    }
    fn incubator(&mut self, slot: Equipment, plots: &[Plot]) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0.0, 2.4, 1.0, d - 1.0], DARK);
        self.block([1.2, w - 1.2, 2.4, 14.2, 1.2, d - 1.2], STEEL);
        self.block([0.5, w - 0.5, 14.2, 15.4, 0.5, d - 0.5], PALE);
        for x in (5..w as usize - 7).step_by(10) {
            let x = x as f32;
            self.block([x, x + 6., 5.6, 8.5, d - 1.24, d - 1.04], DARK);
            self.block([x, x + 5., 6.1, 6.4, d - 1.02, d - 0.90], PALE);
        }
        self.block([0.55, w - 0.55, 15.4, 18.3, 0.5, 2.7], EDGE);
        self.block([0.7, w - 0.7, 18.1, 19.15, 0.6, 3.1], GOLD);
        for x in [0.55, w - 1.55] {
            self.block([x, x + 1., 15.2, 18.6, 0.9, d - 0.9], EDGE);
        }
        for &p in plots {
            self.top(slot, p, |_| 15.43);
        }
    }
    fn filters(&mut self, slot: Equipment, plots: &[Plot]) {
        let (w, d) = (self.width, self.depth);
        self.block([0.5, w - 0.5, 0.0, 2.5, 0.5, d - 0.5], DARK);
        self.block([0.8, w - 0.8, 2.5, 23.0, 0.8, d - 0.8], STEEL);
        self.block([0.3, w - 0.3, 23.0, 24.2, 0.3, d - 0.3], PALE);
        // Native cabinet controls now appear upright, on the real front.
        for &p in plots {
            self.front(slot, p, 20., d - 0.70);
        }
        for x in [1.0, w / 2., w - 1.0] {
            self.block([x - 0.45, x + 0.45, 2.5, 23., d - 0.78, d - 0.4], EDGE);
        }
        for x in [w * 0.25, w * 0.75] {
            self.block([x - 0.55, x + 0.55, 8., 11., d - 0.48, d - 0.15], PALE);
        }
    }
    fn sonar(&mut self, slot: Equipment, plots: &[Plot]) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0.0, 2.8, 0.9, d - 0.9], DARK);
        self.block([1.2, w - 1.2, 2.8, 7.4, 1.2, d - 1.2], STEEL);
        let h = |z: f32| 19.0 - 10.5 * z / d;
        // Continuous wedge console: actual tilted sonar screen supported
        // on a steel cabinet, with the native atlas art on its face.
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
        for &p in plots {
            self.top(slot, p, |z| h(z) + 0.05);
        }
        self.block([0., w, 7.0, 8.8, d - 1.2, d], PALE);
        self.block([w - 12., w - 4., 2.6, 4.4, d - 1.25, d - 0.95], DARK);
    }
    fn clerk(&mut self, slot: Equipment, plots: &[Plot]) {
        let (w, d) = (self.width, self.depth);
        self.block([1.0, w - 1.0, 0., 2.2, 1.0, d - 1.0], DARK);
        self.block([1.0, w - 1.0, 2.2, 10.6, 1.0, d - 1.0], [0.53, 0.32, 0.17]);
        self.block([0.4, w - 0.4, 10.6, 12.0, 0.4, d - 0.4], [0.71, 0.46, 0.25]);
        for &p in plots {
            self.top(slot, p, |_| 12.04);
        }
        self.block([4., 19., 12.1, 13.1, 3., 13.], STEEL);
        self.block([5., 18., 13.0, 20., 4., 6.5], EDGE);
        self.block([6., 17., 14.2, 18.8, 6.5, 6.8], DARK);
        self.block([7., 15., 16.4, 16.8, 6.8, 6.9], GLASS);
    }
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
            grid: g,
            origin: [west, north],
            scale: [g.tile_width / 8., g.tile_height / 8., g.tile_height / 8.],
            width: w as f32 * 16.,
            depth: d as f32 * 16.,
        };
        match slot.kind {
            0 => m.tank(slot, &owned),
            1 => m.incubator(slot, &owned),
            2 => m.filters(slot, &owned),
            3 => m.sonar(slot, &owned),
            _ => m.clerk(slot, &owned),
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
    assert_eq!(m.solid.cutaway_ranges.len(), EQUIPMENT.len());
    assert_eq!(m.cutaway_links.len(), EQUIPMENT.len());
    assert!(
        m.solid
            .positions
            .iter()
            .all(|p| p.iter().all(|v| v.is_finite()))
    );
    assert!(m.textured.positions.iter().any(|p| p[1] > 17.));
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
    for z in 4..12 {
        for x in 4..16 {
            assert!(!claimed[z * w + x]);
        }
    }
}
