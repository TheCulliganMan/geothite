//! Secondary growth on the six planted Atlas silhouettes. Build it directly
//! in the canopy prototype. All detail shares its wind, cutaway and material.

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::prelude::Vec3;

use super::native_crown::NativeCrown;
use super::{Canopy, Tree, caps, radial, vertex};
use crate::mesh::SurfaceMeshData;

/// Independent, closed fans follow the main crown. Conifers also keep
/// their lowest whorl as part of the main silhouette.
pub(crate) enum CrownDetail {
    FullOnly,
    Native(NativeCrown),
    AuthoredLod {
        vertices: usize,
        root_indices: usize,
        offset: u32,
        model_indices: &'static [u32],
    },
    TerminalFans {
        vertices: usize,
        indices: usize,
    },
}

impl CrownDetail {
    fn before_fans(mesh: &SurfaceMeshData) -> Self {
        Self::TerminalFans {
            vertices: mesh.positions.len(),
            indices: mesh.indices.len(),
        }
    }

    /// Reuse a single prototype's finished geometry and wind weights. Keep
    /// any fan that extends its bounds so the trunk never has to move.
    pub(crate) fn distant(self, full: &SurfaceMeshData) -> Option<SurfaceMeshData> {
        if let Self::Native(crown) = self {
            return Some(crown.distant(full));
        }
        if let Self::AuthoredLod {
            vertices,
            root_indices,
            offset,
            model_indices,
        } = self
        {
            let mut indices = full.indices[..root_indices].to_vec();
            indices.extend(model_indices.iter().map(|&i| offset + i));
            debug_assert!(indices.iter().all(|&i| (i as usize) < vertices));
            return Some(SurfaceMeshData {
                positions: full.positions[..vertices].to_vec(),
                normals: full.normals[..vertices].to_vec(),
                colors: full.colors[..vertices].to_vec(),
                uvs: full.uvs[..vertices].to_vec(),
                indices,
                cutaway_ranges: vec![0..vertices],
            });
        }
        let Self::TerminalFans { vertices, indices } = self else {
            return None;
        };
        debug_assert_eq!(full.cutaway_ranges.len(), 1);
        debug_assert_eq!(full.cutaway_ranges[0], 0..full.positions.len());
        let mut mesh = SurfaceMeshData::default();
        let mut copy = |points: Range<usize>, faces: Range<usize>| {
            let skipped = (points.start - mesh.positions.len()) as u32;
            mesh.positions
                .extend_from_slice(&full.positions[points.clone()]);
            mesh.normals
                .extend_from_slice(&full.normals[points.clone()]);
            mesh.colors.extend_from_slice(&full.colors[points.clone()]);
            mesh.uvs.extend_from_slice(&full.uvs[points]);
            mesh.indices
                .extend(full.indices[faces].iter().map(|&i| i - skipped));
        };
        copy(0..vertices, 0..indices);
        let (low, high) = full.positions[..vertices].iter().fold(
            (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
            |(low, high), &point| (low.min(Vec3::from(point)), high.max(Vec3::from(point))),
        );
        // Each ring edge meets both poles in two triangles.
        const POINTS: usize = FAN_RING.len() + 2;
        const INDICES: usize = FAN_RING.len() * 6;
        let (fans, remainder) = full.positions[vertices..].as_chunks::<POINTS>();
        debug_assert!(remainder.is_empty());
        debug_assert_eq!(full.indices.len() - indices, fans.len() * INDICES);
        for (i, fan) in fans.iter().enumerate() {
            if fan.iter().any(|&point| {
                let p = Vec3::from(point);
                p.cmplt(low).any() || p.cmpgt(high).any()
            }) {
                let p = vertices + i * POINTS;
                let f = indices + i * INDICES;
                copy(p..p + POINTS, f..f + INDICES);
            }
        }
        mesh.cutaway_ranges.push(0..mesh.positions.len());
        Some(mesh)
    }
}

impl Canopy {
    pub(super) fn fringe(
        &self,
        mesh: &mut SurfaceMeshData,
        first: usize,
        tree: Tree,
    ) -> CrownDetail {
        match tree {
            Tree::AtlasSpruce | Tree::AtlasCedar | Tree::SnowAtlasCedar => {
                self.whorls(mesh, first, matches!(tree,Tree::AtlasCedar|Tree::SnowAtlasCedar))
            }
            _ => {
                // Leaves sculpt the existing broadleaf crown in place and
                // append only small terminal sprays beyond this boundary.
                let detail = CrownDetail::before_fans(mesh);
                self.leaves(mesh, first, tree);
                detail
            }
        }
    }

    fn whorls(&self, mesh: &mut SurfaceMeshData, first: usize, cedar: bool) -> CrownDetail {
        // The five courses of a cedar sweep up along a narrow leader.
        // Spruce skirts flare out and droop at the ends of the long limbs.
        let width = self.width * if cedar { 0.87 } else { 1.03 };
        let drift = radial(self.phase) * width * if cedar { 0.123 } else { 0.073 };
        for p in &mut mesh.positions[first..] {
            let local = Vec3::from_array(*p) - self.root;
            let h = local.y / self.height;
            let side = local.with_y(0.);
            let r = side.length() / self.width;
            if h > 0. {
                let skirt = (r * 3.5).min(1.);
                let fold = (side.dot(drift) * 25. / self.width.powi(2) + h * 9.).sin();
                let rise = skirt * (fold * 0.024 + if cedar { 0.045 } else { -0.017 });
                *p = (self.root
                    + local
                    + drift * h * h
                    + side * (width / self.width - 1. + fold * 0.092) * skirt
                    + Vec3::Y * self.height * rise)
                    .to_array();
            }
        }
        let green = if cedar {
            Vec3::new(0.048, 0.269, 0.169)
        } else {
            Vec3::new(0.044, 0.197, 0.125)
        };
        let mut detail = CrownDetail::FullOnly;
        for row in 0..5 {
            let h = 0.219 + row as f32 * 0.141;
            let span = width * (0.71 - row as f32 * 0.103);
            let count = 5 - row / 2;
            for branch in 0..count {
                let turn = self.phase + row as f32 * 2.4 + TAU * branch as f32 / count as f32;
                let axis = radial(turn);
                let bias = (turn * 3.61 + self.phase).sin();
                let origin = self.root + drift * h * h + Vec3::Y * self.height * h;
                let join = origin + axis * span * 0.23 + Vec3::Y * self.height * 0.124;
                let end = origin
                    + axis * span * (1.09 + 0.18 * bias)
                    + Vec3::Y * self.height * (0.046 * bias + if cedar { 0.064 } else { -0.026 });
                let pigment = green * (0.35 + h * 1.32 + 0.093 * bias);
                fan(
                    mesh,
                    join,
                    end,
                    span * if cedar { 0.254 } else { 0.336 },
                    pigment,
                );
            }
            // The widest five fans shape the skirt even at a distance. The
            // remaining sixteen add small serrations to the Atlas silhouette.
            if row == 0 {
                detail = CrownDetail::before_fans(mesh);
            }
        }
        detail
    }

    fn leaves(&self, mesh: &mut SurfaceMeshData, first: usize, tree: Tree) {
        let (width, lift) = match tree {
            Tree::AtlasAspen => (0.82, -0.76),
            Tree::AtlasElm => (1.05, -0.46),
            Tree::AtlasMaple => (0.98, 0.27),
            _ => (1.03, -0.14),
        };
        let end = mesh.positions.len();
        let mut exposed = 0;
        let lean = radial(self.phase) * self.width * 0.109;
        for i in first..end {
            let local = Vec3::from_array(mesh.positions[i]) - self.root;
            let h = local.y / self.height;
            let mut p = Vec3::from_array(mesh.positions[i])
                + local.with_y(0.) * (width - 1.)
                + lean * h * h;
            let [r, g, b, _] = mesh.colors[i];
            // The darker wood follows the lean without developing leaf ridges.
            if r.max(g) < 0.20 {
                mesh.positions[i] = p.to_array();
                continue;
            }
            let normal = Vec3::from_array(mesh.normals[i]);
            let curl = (normal.dot(Vec3::new(7.6, 4.8, -5.3)) + self.phase).sin();
            // Depress each lower course to open up the forks, leaving
            // the central leader at the top of the original silhouette.
            let skirt = (1. - normal.y * normal.y).max(0.);
            let sag = normal.y * (1. - h) * 0.129 + skirt * (0.026 + curl * 0.039);
            p += normal.with_y(0.) * self.width * (curl * 0.082 - 0.016)
                - Vec3::Y * self.height * sag;
            mesh.positions[i] = p.to_array();
            let tint = Vec3::new(r, g, b);
            let shade = 0.75 + normal.y * 0.31 + 0.32 * curl;
            let gold = Vec3::new(0.075, 0.053, 0.007) * (1. + curl) * normal.y.max(0.);
            mesh.colors[i] = (tint * shade + gold).min(Vec3::ONE).extend(1.).to_array();
            if normal.y < -0.36 {
                continue;
            }
            exposed += 1;
            // Sampling follows the imported topology, independent of world
            // coordinates. Root each terminal fan inside its own leaf mass.
            if exposed % 19 != 5 {
                continue;
            }
            let reach = self.width * (0.145 + 0.019 * curl);
            let blade = normal.with_y(0.).normalize_or(Vec3::X);
            let tangent = Vec3::Y.cross(blade) * if curl >= 0. { 0.79 } else { -0.79 };
            let tip = p + (tangent + blade * 0.36 + Vec3::Y * (lift + curl * 0.43)) * reach;
            let stem = p - (normal * 0.37 + tangent * 0.41) * reach;
            fan(mesh, stem, tip, reach * 0.95, tint * (1.09 + 0.36 * curl));
        }
    }
}

// A closed three-point leaf fan. Six outline vertices and two ridges
// keep the silhouette legible at oblique angles for twelve triangles.
const FAN_RING: [(f32, f32, f32); 6] = [
    (0., 0., 0.),
    (0.69, -1., -0.35),
    (0.62, -0.34, 0.09),
    (1., -0.054, 0.),
    (0.59, 0.38, 0.21),
    (0.72, 0.94, -0.11),
];

fn fan(mesh: &mut SurfaceMeshData, stem: Vec3, tip: Vec3, radius: f32, color: Vec3) {
    let along = (tip - stem).normalize();
    let side = Vec3::Y.cross(along).normalize_or(Vec3::X);
    let up = along.cross(side);
    let mid = stem.lerp(tip, 0.47);
    let first = mesh.positions.len() as u32;
    vertex(mesh, mid - up * radius * 0.31, -up, color * 0.29);
    for (at, wing, dip) in FAN_RING {
        let p = stem.lerp(tip, at) + radius * (side * wing + up * dip);
        let n = (side * wing + along * (at - 0.47) + up * (dip + 0.26)).normalize();
        vertex(mesh, p, n, color * (0.61 + at * 0.46 + dip));
    }
    let last = mesh.positions.len() as u32;
    let highlight = color * 1.25 + Vec3::new(0.061, 0.058, 0.006);
    vertex(mesh, mid + up * radius * 0.64, up, highlight);
    caps(mesh, first, last, FAN_RING.len() as u32);
}
