//! Secondary growth on the six planted Atlas silhouettes. Build it directly
//! in the canopy prototype. All detail shares its wind, cutaway and material.

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::prelude::Vec3;

use super::dense_screen;
use super::native_crown::NativeCrown;
use super::{Canopy, Tree, caps, radial, vertex};
use crate::mesh::SurfaceMeshData;

/// Secondary geometry shares the primary crown's rooted frame and wind.
pub(crate) enum CrownDetail {
    FullOnly,
    Native(NativeCrown),
    Seasonal {
        first: [usize; 2],
        layers: [&'static [[usize; 2]]; 3],
    },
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
        if let Self::Seasonal { first, layers } = self {
            return Some(super::native_crown::seasonal(full, first, layers));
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
        self.whorls(mesh, first, matches!(tree, Tree::AtlasCedar | Tree::SnowAtlasCedar))
    }

    fn whorls(&self, mesh: &mut SurfaceMeshData, first: usize, cedar: bool) -> CrownDetail {
        let width = self.width * if cedar { 0.92 } else { 1.04 };
        let drift = radial(self.phase) * width * if cedar { 0.10 } else { 0.072 };
        let green = if cedar {
            Vec3::new(0.061, 0.243, 0.136)
        } else {
            Vec3::new(0.044, 0.193, 0.121)
        };

        // Keep the planted model's bole and interior shade. Pull the solid
        // skirts back behind the boughs so daylight breaks through the tips.
        for i in first..mesh.positions.len() {
            let local = Vec3::from_array(mesh.positions[i]) - self.root;
            let h = local.y / self.height;
            if h <= 0. {
                continue;
            }
            let side = local.with_y(0.);
            let skirt = (side.length() * 4. / self.width).min(1.);
            let fold = (side.dot(drift) * 32. / width.powi(2) + h * 11.).sin();
            let leader = ((h - 0.70) / 0.3).clamp(0., 1.);
            let scale = 1. - (0.60 + 0.17 * leader - 0.085 * fold) * skirt;
            let rise = self.height * (skirt * (0.032 * fold + if cedar { 0.014 } else { -0.019 })
                - 0.066 * leader);
            mesh.positions[i] = (self.root + drift * h * h + side * scale
                + Vec3::Y * (local.y + rise))
                .to_array();
            let paint = &mut mesh.colors[i];
            if paint[1] > paint[0] && paint[1] > paint[2] {
                let n = Vec3::from_array(mesh.normals[i]);
                let round = (side / width + Vec3::Y * 0.18).normalize();
                mesh.normals[i] = n.lerp(round, 0.58).normalize().to_array();
                let pigment = green * (0.50 + h * 0.43 + fold * 0.066);
                for (channel, tint) in paint[..3].iter_mut().zip(pigment.to_array()) {
                    *channel = *channel * 0.16 + tint * 0.84;
                }
            }
        }

        // Follow a climbing spiral. Offset each branch vertically and bend
        // its tip independently, including the two forks along the leader.
        let outline = if cedar { &dense_screen::CEDAR } else { &dense_screen::SPRUCE };
        let mut forks = Vec::with_capacity(44);
        for (row, count) in [7, 7, 6, 6, 5, 5, 4, 3].into_iter().enumerate() {
            let level = row as f32 / 7.;
            let span = width * (0.64 - 0.49 * level.powf(1.32));
            for j in 0..count {
                let step = j as f32 / count as f32;
                let turn = self.phase + row as f32 * 2.399_963 + TAU * step;
                let bias = (turn * 3.61 + self.phase).sin();
                let fork = (turn * 2.17 - 1.8 * self.phase).cos();
                let axis = radial(turn + 0.13 * fork);
                let h = 0.231 + 0.635 * level + 0.054 * (step - 0.5) + 0.016 * bias;
                let join = self.root + drift * h * h + Vec3::Y * self.height * h;
                let lift = if cedar { 0.012 } else { -0.044 } + 0.075 * level + 0.033 * fork;
                let end = join + axis * span * (0.96 + 0.12 * bias) + Vec3::Y * self.height * lift;
                let tint = green * (0.70 + 0.52 * h + 0.11 * bias);
                dense_screen::needles(
                    mesh, join, end, span * 0.39, self.height * (0.061 - 0.036 * level),
                    outline, tint, false, turn,
                );
                forks.push((join, end, axis, span, fork, tint));
            }
        }
        // Break the conical tip into a sunlit leader and shorter upright forks.
        for (i, span) in [0.047, 0.142, 0.107, 0.155, 0.129].into_iter().enumerate() {
            let angle = self.phase + i as f32 * 2.40;
            let h = 1. - 0.018 * i as f32;
            let join = self.root + drift * 0.68 + Vec3::Y * (self.height * 0.823);
            let tip = self.root + drift * h * h + radial(angle) * (span * width)
                + Vec3::Y * self.height * h;
            dense_screen::needles(
                mesh, join, tip, width * 0.069, self.height * 0.025,
                outline, green * (1.26 - 0.052 * i as f32), false, angle,
            );
        }
        // Keep the main sprays in both prototypes. Only the little side fans
        // lose detail at distance, and any that define the bounds stay.
        let detail = CrownDetail::before_fans(mesh);
        for (join, end, axis, span, fork, tint) in forks {
            let side = Vec3::Y.cross(axis);
            for sign in [-1., 1.] {
                let tip = join.lerp(end, 0.74 + sign * 0.088 * fork)
                    + side * span * sign * 0.38
                    + Vec3::Y * span * (0.13 * sign * fork - 0.058);
                fan(mesh, join.lerp(end, 0.27), tip, span * 0.235, tint * (1. + sign * 0.09));
            }
        }
        detail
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
