//! One authenticated sixteen-pixel footprint. All modeling coordinates are
//! local to the drawing, including its live (possibly animated) atlas UVs.

use bevy::prelude::Vec3;

use crate::mesh::{self, GridGeometry, TerrainMeshData, modeled_interiors};
use crate::profile::SOURCE_TILE_HEIGHT;

pub(super) type Pigment = [f32; 3];
pub(super) const INK: Pigment = [0.025, 0.036, 0.084];
pub(super) const STEEL: Pigment = [0.105, 0.165, 0.255];
pub(super) const BRASS: Pigment = [0.94, 0.49, 0.095];
pub(super) const CREAM: Pigment = [1., 0.84, 0.46];
pub(super) const CEDAR: Pigment = [0.42, 0.135, 0.059];
pub(super) const WALNUT: Pigment = [0.145, 0.042, 0.04];

pub(super) struct Fixture<'a> {
    mesh: &'a mut TerrainMeshData,
    origin: Vec3,
    scale: Vec3,
    atlas: [f32; 4],
    pub(super) at: [i32; 2],
}

impl<'a> Fixture<'a> {
    pub(super) fn new(
        mesh: &'a mut TerrainMeshData,
        grid: &GridGeometry,
        i: usize,
        at: [i32; 2],
    ) -> Self {
        let x = i % grid.width;
        let z = i / grid.width;
        let (west, _, north, _) = grid.bounds(x, z);
        let (u, _, v, _) = grid.uv(x, z);
        let (_, right, _, bottom) = grid.uv(x + 1, z + 1);
        Self {
            mesh,
            origin: Vec3::new(west, 0., north),
            scale: Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height)
                / SOURCE_TILE_HEIGHT,
            atlas: [u, v, right, bottom],
            at,
        }
    }

    pub(super) fn furnish(&mut self, name: &str, room: &str, height: f32) {
        // A fading prop always reveals the native motif. Group the whole
        // object, including its frame, so the body aperture has no stray bars.
        self.picture([0., 16.], [0., 0.], [0., 16.]);
        let paint = self.mesh.textured.positions.len();
        let solid = self.mesh.solid.positions.len();
        match name {
            // Keep the fir directly in front of the northern Star below
            // the dial at the default 45-degree pitch.
            "spruce" if room == "MnBemidjiGym" && self.at == [8, 3] => self.evergreen(height / 2.),
            "spruce" | "shore" => self.evergreen(height),
            "birch" => self.birch(height),
            "archive_arch" | "archive_door" => self.archive(name),
            "cut" | "bush" => self.coppice(name == "cut"),
            "logs" => self.log_barricade(),
            "crag" | "geode" | "frost" => self.outcrop(name, height),
            "bluff" => self.bluff(height),
            "arc" => self.electrodes(height),
            "canoe" => self.canoe_rack(),
            "lamp" | "spire" | "lake_post" => self.lantern(height),
            "sun" | "moon" | "star" => self.astrolabe(name, height),
            "care" | "prairie" | "current" | "capitol" | "wind" | "lake" | "pine" | "harbor" => {
                self.crest(name, height);
            }
            "glass" | "window" | "library" | "pennant" => self.bay(name, room, height),
            "gear" | "fan" | "coil" | "breaker" | "control" => self.machine(name, height),
            _ => self.fittings(name, room, height),
        }
        if height >= SOURCE_TILE_HEIGHT {
            for (surface, start) in [
                (&mut self.mesh.textured, paint),
                (&mut self.mesh.solid, solid),
            ] {
                let end = surface.positions.len();
                if start < end {
                    surface.cutaway_ranges.push(start..end);
                }
            }
        }
    }

    /// Source-confirmed switchboard casing; only the dial/status panel uses
    /// live atlas pixels, so its actual armed/resting state is never guessed.
    pub(super) fn substation_switch(&mut self, name: &str) {
        self.picture([0., 16.], [0., 0.], [0., 16.]);
        let start_solid = self.mesh.solid.positions.len();
        let start_textured = self.mesh.textured.positions.len();
        let h = if name == "breaker" { 13. } else { 6. };
        self.block([0., 16., 0., 1.2, 0., 16.], INK);
        self.block([0.4, 15.6, 1.2, h, 0.4, 15.6], STEEL);
        self.block([1.3, 14.7, h, h + 0.8, 1.4, 8.5], INK);
        self.inlay(
            [2., 14.],
            [h + 0.82, 2.],
            [h + 0.82, 8.],
            [2., 4., 14., 12.],
        );
        self.block([1.3, 14.7, h, h + 0.35, 9.2, 14.7], [0.22, 0.28, 0.36]);
        for x in [2.5, 6., 9.5, 13.] {
            self.block([x - 0.7, x + 0.7, h + 0.35, h + 1.0, 11., 13.5], INK);
            self.block(
                [x - 0.45, x + 0.45, h + 1., h + 1.5, 11.6, 12.9],
                [0.75, 0.64, 0.44],
            );
        }
        self.block([1.4, 14.6, 1.5, 2.2, 15.2, 15.8], [0.58, 0.29, 0.15]);
        if name == "breaker" {
            self.mesh
                .solid
                .cutaway_ranges
                .push(start_solid..self.mesh.solid.positions.len());
            self.mesh
                .textured
                .cutaway_ranges
                .push(start_textured..self.mesh.textured.positions.len());
        }
    }
    /// Joined narrow metal beam around a native catwalk. Both ends reach
    /// the source footprint boundary so neighboring beams really connect.
    /// Every component sits inside an already blocked WALL/rail tile;
    /// no height, footing or crossing changes are applied to walk tiles.
    pub(super) fn airworks_truss(&mut self, vertical: bool, barrier: bool) {
        self.picture([0., 16.], [0., 0.], [0., 16.]);
        let alloy = [0.31, 0.45, 0.57];
        let dark = [0.08, 0.15, 0.23];
        let rail = [0.60, 0.73, 0.77];
        let h = if barrier { 8. } else { 6. };
        let mut segment = |w, e, b, t, n, s, color| {
            if vertical {
                self.block([n, s, b, t, w, e], color)
            } else {
                self.block([w, e, b, t, n, s], color)
            }
        };
        segment(0., 16., 0., 1.1, 4.7, 11.3, dark);
        segment(0., 16., 1.1, 2.1, 5.5, 10.5, alloy);
        segment(0., 16., h - 1.0, h, 6.1, 9.9, rail);
        for x in [0.8, 8., 15.2] {
            segment(x - 0.55, x + 0.55, 2.1, h - 1., 6.7, 9.3, alloy);
        }
        segment(0., 16., 3.3, 4.0, 6.8, 9.2, alloy);
        if barrier {
            for x in [2., 7., 12.] {
                segment(x, x + 2.5, h, h + 0.2, 6.1, 9.9, BRASS);
            }
        }
    }

    /// Authentic top-row window only: frame the source porthole in a deep
    /// steel bulkhead, keeping the original graphic inside the opening.
    pub(super) fn airworks_porthole(&mut self) {
        self.picture([0., 16.], [0., 0.], [0., 16.]);
        let first_s = self.mesh.solid.positions.len();
        let first_t = self.mesh.textured.positions.len();
        self.block([0., 16., 0., 22., 0., 4.], [0.12, 0.23, 0.34]);
        self.block([0., 16., 21., 23., 0., 6.], [0.47, 0.61, 0.72]);
        self.block([0., 16., 0., 2., 0., 7.], INK);
        self.block([1.2, 14.8, 4., 19., 4., 5.1], [0.40, 0.52, 0.63]);
        self.block([2.4, 13.6, 5.5, 17.5, 5.1, 5.5], INK);
        self.inlay([3.0, 13.0], [16.9, 5.55], [6., 5.55], [2., 2., 14., 14.]);
        for x in [1.7, 14.3] {
            self.block([x - 0.55, x + 0.55, 2., 21., 4., 6.], [0.28, 0.40, 0.53]);
        }
        self.mesh
            .solid
            .cutaway_ranges
            .push(first_s..self.mesh.solid.positions.len());
        self.mesh
            .textured
            .cutaway_ranges
            .push(first_t..self.mesh.textured.positions.len());
    }
    /// Low continuous metal ice-chute guard, on the original barrier block.
    /// The gold upper indicator tracks the edge; no geometry covers ICE.
    pub(super) fn harbor_rail(&mut self, brake: bool) {
        self.picture([0., 16.], [0., 0.], [0., 16.]);
        let bedrock = [0.10, 0.18, 0.27];
        let cold = [0.23, 0.39, 0.55];
        let frost = [0.60, 0.79, 0.89];
        self.block([0., 16., 0., 1.2, 3., 13.], bedrock);
        self.block([0., 16., 1.2, 2.4, 4., 12.], cold);
        for x in [0.9, 8., 15.1] {
            self.block([x - 0.7, x + 0.7, 2.4, 6., 6.2, 9.8], cold);
        }
        self.block([0., 16., 5.4, 6.5, 5.7, 10.3], frost);
        self.block([0., 16., 3.2, 4.0, 6.4, 9.6], cold);
        if brake {
            for x in [1., 6., 11.] {
                self.block([x, x + 2.7, 6.5, 6.8, 6.1, 9.9], BRASS);
            }
        }
    }
    fn point(&self, point: [f32; 3]) -> [f32; 3] {
        (self.origin + self.scale * Vec3::from_array(point)).to_array()
    }

    pub(super) fn block(&mut self, [w, e, low, high, n, s]: [f32; 6], color: Pigment) {
        let [a, b, c] = self.point([w, low, n]);
        let [d, e, f] = self.point([e, high, s]);
        modeled_interiors::architecture_box(&mut self.mesh.solid, [a, d, b, e, c, f], color);
    }

    pub(super) fn face(&mut self, points: [[f32; 3]; 4], color: Pigment) {
        let vertices = points.map(|p| self.point(p));
        let normal = normal(vertices);
        let [r, g, b] = color;
        mesh::append_solid_quad(&mut self.mesh.solid, vertices, normal, [r, g, b, 1.]);
    }

    // Sloped panels keep the north edge at the top of the native picture.
    pub(super) fn picture(&mut self, width: [f32; 2], rear: [f32; 2], front: [f32; 2]) {
        self.inlay(width, rear, front, [0., 0., 16., 16.]);
    }

    pub(super) fn inlay(
        &mut self,
        [w, e]: [f32; 2],
        [high, n]: [f32; 2],
        [low, s]: [f32; 2],
        [left, top, right, bottom]: [f32; 4],
    ) {
        let vertices =
            [[w, high, n], [w, low, s], [e, low, s], [e, high, n]].map(|p| self.point(p));
        let [u, v, end_u, end_v] = self.atlas;
        let uv = [[left, top], [left, bottom], [right, bottom], [right, top]]
            .map(|[x, z]| [u + (end_u - u) * x / 16., v + (end_v - v) * z / 16.]);
        mesh::append_quad(
            &mut self.mesh.textured,
            vertices,
            normal(vertices),
            uv,
            [1.; 4],
        );
    }

    // An octagonal frustum with a three-quad cap. Keep all eight flat facets
    // for hard lighting on cut stone, turned metal and the tiers of a fir.
    pub(super) fn drum(
        &mut self,
        [x, z]: [f32; 2],
        [base, top]: [f32; 2],
        [radius, crown]: [f32; 2],
        pigment: Pigment,
    ) {
        let ring = |y: f32, r: f32| {
            let d = 0.414 * r;
            [
                [-d, -r],
                [-r, -d],
                [-r, d],
                [-d, r],
                [d, r],
                [r, d],
                [r, -d],
                [d, -r],
            ]
            .map(|[dx, dz]| [x + dx, y, z + dz])
        };
        let lower = ring(base, radius);
        let upper = ring(top, crown);
        for (i, gain) in [0.7, 0.77, 0.9, 0.82, 0.97, 0.85, 0.74, 0.62]
            .into_iter()
            .enumerate()
        {
            let j = (i + 1) % 8;
            self.face(
                [lower[i], lower[j], upper[j], upper[i]],
                pigment.map(|value| value * gain),
            );
        }
        for cap in [[0, 1, 2, 3], [0, 3, 4, 7], [7, 4, 5, 6]] {
            self.face(cap.map(|i| upper[i]), pigment);
        }
    }
}

fn normal(vertices: [[f32; 3]; 4]) -> [f32; 3] {
    let [a, b, c, _] = vertices.map(Vec3::from_array);
    (b - a).cross(c - a).normalize().to_array()
}
