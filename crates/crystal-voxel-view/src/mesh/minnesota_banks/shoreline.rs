//! Roll a mapped lake's corners into its adjacent reaches. Water, sand
//! and bedrock share one contour even where the renderer batches them
//! separately. Only level, unoccupied bank crossings contribute a joint.

use bevy::math::{IVec2, Vec2};

use crate::mesh::new_bark::meadow_noise;
use crate::mesh::{GridGeometry, TerrainMeshData};

#[derive(Clone, Copy, Default)]
struct Joint {
    shift: Vec2,
    level: f32,
}

impl Joint {
    fn offset(self, height: f32) -> Vec2 {
        // Let the low shoulder move with the bank. Fade to zero on high
        // rock and vegetation so that trunks and crowns keep their shape.
        let blend = (1.62 - (height - self.level).abs()).clamp(0., 1.);
        self.shift * blend
    }
}

#[derive(Default)]
pub(super) struct Shoreline {
    joints: Vec<Joint>,
    active: Vec<bool>,
}

pub(super) fn fit_region(region: &str) -> bool {
    matches!(
        region,
        "MnBoundaryWaters" | "MnBoundarySafari" | "MnBlueClayHollow" | "MnRootHollow"
            | "MnWillowInlet" | "MnR08" | "MnR12" | "MnR17" | "MnLayeredFen"
    )
}

impl Shoreline {
    pub(super) fn joint(
        &mut self,
        grid: &GridGeometry,
        [col, row]: [usize; 2],
        cell: IVec2,
        wet: [bool; 4],
        level: f32,
    ) {
        // NW, NE, SE, SW. At a straight section the two wet quadrants
        // give the normal to the bank. Opposing wet corners stay pinned.
        let [nw, ne, se, sw] = wet.map(i32::from);
        let normal = IVec2::new(ne + se - nw - sw, sw + se - nw - ne);
        if normal == IVec2::ZERO {
            return;
        }
        let p = cell.as_vec2();
        let grain = meadow_noise(p.x * 0.28 + p.y * 0.14, p.y * 0.23 - p.x * 0.09);
        let shift = match nw + ne + se + sw {
            // Inside bends already have an apron of gravel. Erode the
            // projecting headlands most, easing the two adjacent edges.
            1 => normal.as_vec2() * (0.087 + 0.046 * grain),
            3 => -normal.as_vec2() * (0.406 + 0.072 * grain),
            _ => normal.as_vec2() * (0.188 * grain - 0.038),
        };
        self.place(grid, [col, row], shift, level);
    }

    /// A narrow shelf of gravel runs between the springs and the dry
    /// mineral walk. Bow its two edges together along the rock grain.
    /// Leave the waterfall lip and the next row of footing unchanged.
    pub(super) fn spring(
        &mut self,
        grid: &GridGeometry,
        wet: IVec2,
        chart: IVec2,
        bank: IVec2,
        to_lip: i32,
        level: f32,
    ) {
        let end = IVec2::new(bank.y.abs(), bank.x.abs());
        let corner = bank.max(IVec2::ZERO);
        for offset in [corner, corner + end, corner + bank, corner + end + bank] {
            let q = wet + offset;
            if q.min_element() < 1 || q.x >= grid.width as i32 || q.y >= grid.height as i32 {
                continue;
            }
            let p = (chart + offset).as_vec2();
            let seam = Vec2::new(0.28 * p.x + 0.12 * p.y, 0.41 * p.y - 0.18 * p.x);
            let along = meadow_noise(seam.x, seam.y);
            let cross = meadow_noise(seam.x - 11., seam.y + 71.);
            let fade = ((to_lip - offset.y) as f32 * 0.55).clamp(0., 1.);
            let shift = Vec2::new(0.69 * along + 0.26 * cross, 0.71 * cross - 0.22 * along);
            self.place(grid, [q.x as usize, q.y as usize], shift * fade, level);
        }
    }

    fn place(&mut self, grid: &GridGeometry, [col, row]: [usize; 2], shift: Vec2, level: f32) {
        if self.joints.is_empty() {
            self.joints.resize((grid.height + 1) * (grid.width + 1), Joint::default());
            self.active.resize(grid.width * grid.height, false);
        }
        let i = row * grid.width + col;
        for j in [i - grid.width - 1, i - grid.width, i - 1, i] {
            self.active[j] = true;
        }
        self.joints[row * (grid.width + 1) + col] = Joint {
            shift: shift.clamp(Vec2::splat(-0.45), Vec2::splat(0.45)),
            level: level / grid.tile_height,
        };
    }

    pub(super) fn finish(self, mesh: &mut TerrainMeshData, grid: &GridGeometry) {
        if self.joints.is_empty() {
            return;
        }
        let stride = grid.width + 1;
        let u = grid.tile_width.recip();
        let v = grid.tile_height.recip();
        // Interpolate in the unmodified source chart. A single pass keeps
        // duplicate vertices coincident. Actor support, water levels
        // and animation coordinates are all independent of this pass.
        for surface in [
            &mut mesh.solid,
            &mut mesh.textured,
            &mut mesh.animated_solid,
            &mut mesh.animated_textured,
        ] {
            for [x, y, z] in &mut surface.positions {
                let row = (*z - grid.origin_z) * v;
                let col = (*x - grid.origin_x) * u;
                if row < 0. || row >= grid.height as f32
                    || col < 0. || col >= grid.width as f32
                    || !self.active[row as usize * grid.width + col as usize]
                {
                    continue;
                }
                let i = row as usize * stride + col as usize;
                let height = *y * v;
                let sample = |j: usize| self.joints[j].offset(height);
                let a = sample(i).lerp(sample(i + 1), col.fract());
                let b = sample(i + stride).lerp(sample(i + stride + 1), col.fract());
                let shift = a.lerp(b, row.fract());
                *x += shift.x * grid.tile_width;
                *z += shift.y * grid.tile_height;
            }
        }
    }
}
