//! The distant tree keeps each branch, bud, petal and spray in place.
//! Only the small closed shells lose intermediate rings or leaf notches.
//! Their retained vertices already have the full tree's paint and wind.

use bevy::prelude::Vec3;
use std::ops::Range;

use crate::mesh::SurfaceMeshData;

#[derive(Default)]
pub(crate) struct NativeCrown {
    clusters: Vec<Start>,
}

struct Start {
    vertex: usize,
    index: usize,
    cluster: Cluster,
}

pub(super) enum Cluster {
    Spray,
    Lateral,
}

impl Cluster {
    // Each closed shell runs from its lower pole through one or more
    // rings to its upper pole. Offsets are relative to the lower pole.
    fn outline(&self) -> (usize, &'static [usize]) {
        match self {
            // Keep some notches so filling gaps between the teeth doesn't
            // make the whole crown grow when switching to the distant tree.
            Self::Spray => (14, &[1, 3, 4, 8, 9, 10, 11, 12]),
            Self::Lateral => (10, &[1, 2, 5, 6, 7, 8]),
        }
    }
}

impl NativeCrown {
    pub(super) fn mark(&mut self, mesh: &SurfaceMeshData, cluster: Cluster) {
        self.clusters.push(Start {
            vertex: mesh.positions.len(),
            index: mesh.indices.len(),
            cluster,
        });
    }

    // Called once per shared prototype, after the wind pass. The field's
    // existing screen-height hysteresis and cutaway protection select it.
    pub(super) fn distant(self, full: &SurfaceMeshData) -> SurfaceMeshData {
        debug_assert_eq!(full.cutaway_ranges.len(), 1);
        debug_assert_eq!(full.cutaway_ranges[0], 0..full.positions.len());
        let (low, high) = bounds(full);
        let mut far = SurfaceMeshData::default();
        let mut vertex = 0;
        let mut index = 0;
        for start in self.clusters {
            let (count, rim) = start.cluster.outline();
            let end = start.vertex + count;
            // Keep a complete cluster at any extreme. Culling and trunk
            // fitting then use identical bounds without rescaling the tree.
            if full.positions[start.vertex..end].iter().any(|&p| {
                let p = Vec3::from(p);
                p.cmpeq(low).any() || p.cmpeq(high).any()
            }) {
                continue;
            }
            copy(full, &mut far, vertex..start.vertex, index..start.index);
            let first = far.positions.len() as u32;
            for i in std::iter::once(0)
                .chain(rim.iter().copied())
                .chain([count - 1])
            {
                let source = start.vertex + i;
                far.positions.push(full.positions[source]);
                far.normals.push(full.normals[source]);
                far.colors.push(full.colors[source]);
                far.uvs.push(full.uvs[source]);
            }
            let last = far.positions.len() as u32 - 1;
            super::caps(&mut far, first, last, rim.len() as u32);
            vertex = end;
            // A capped shell has two triangles per non-pole vertex.
            index = start.index + (count - 2) * 6;
        }
        copy(
            full,
            &mut far,
            vertex..full.positions.len(),
            index..full.indices.len(),
        );
        far.cutaway_ranges.push(0..far.positions.len());
        far
    }
}

/// Keep the complete, connected silhouette plus any accent defining an
/// extremum after fitting the particular tree. This runs once per prototype.
pub(super) fn seasonal(
    full: &SurfaceMeshData,
    mut first: [usize; 2],
    layers: [&[[usize; 2]]; 3],
) -> SurfaceMeshData {
    let mut far = SurfaceMeshData::default();
    let (lo, hi) = bounds(full);
    copy(full, &mut far, 0..first[0], 0..first[1]);
    for cuts in layers {
        let mut start = first;
        for (part, &[v, i]) in cuts.iter().enumerate() {
            let end = [first[0] + v, first[1] + i];
            let span = start[0]..end[0];
            if part == 0 || full.positions[span.clone()].iter().any(|&point| {
                let p = Vec3::from_array(point);
                p.cmple(lo).any() || p.cmpge(hi).any()
            }) {
                copy(full, &mut far, span, start[1]..end[1]);
            }
            start = end;
        }
        first = start;
    }
    far.cutaway_ranges.push(0..far.positions.len());
    far
}

fn bounds(mesh: &SurfaceMeshData) -> (Vec3, Vec3) {
    mesh.positions.iter().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(low, high), &p| (low.min(Vec3::from(p)), high.max(Vec3::from(p))),
    )
}

fn copy(
    full: &SurfaceMeshData,
    far: &mut SurfaceMeshData,
    vertices: Range<usize>,
    indices: Range<usize>,
) {
    let skipped = (vertices.start - far.positions.len()) as u32;
    far.positions
        .extend_from_slice(&full.positions[vertices.clone()]);
    far.normals
        .extend_from_slice(&full.normals[vertices.clone()]);
    far.uvs.extend_from_slice(&full.uvs[vertices.clone()]);
    far.colors.extend_from_slice(&full.colors[vertices]);
    far.indices
        .extend(full.indices[indices].iter().map(|&i| i - skipped));
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::super::spray::Spray;
    use super::super::winter::Snow;
    use super::super::Tree;
    use super::Cluster;
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn distant_sprays_keep_projected_leaf_area_and_winding() {
        for snow in [None, Some(Snow::new(1.5))] {
            let spray = Spray {
                width: 0.3,
                depth: 0.24,
                pigment: Vec3::splat(0.2),
                snow,
            };
            for cluster in [Cluster::Spray, Cluster::Lateral] {
                let mut mesh = SurfaceMeshData::default();
                match cluster {
                    Cluster::Spray => spray.append(&mut mesh, Vec3::ZERO, Vec3::Z),
                    Cluster::Lateral => spray.lateral(&mut mesh, Vec3::ZERO, Vec3::Z),
                }
                let (count, rim) = cluster.outline();
                assert_eq!(count, mesh.positions.len());
                let area = |points: &[usize]| {
                    let offset = |i| Vec3::from(mesh.positions[i]) - Vec3::from(mesh.positions[0]);
                    let mut sum = 0.;
                    for (i, &point) in points.iter().enumerate() {
                        let next = points[(i + 1) % points.len()];
                        let wedge = offset(point).cross(offset(next)).y;
                        assert!(wedge > 0.);
                        sum += wedge;
                    }
                    sum
                };
                let full = (1..count - 1).collect::<Vec<_>>();
                assert!((area(rim) / area(&full) - 1.).abs() < 0.03);
            }
        }
    }

    #[test]
    fn distant_trees_save_triangles_and_keep_all_crown_contacts() {
        for tree in [
            Tree::Spruce,
            Tree::SnowSpruce,
            Tree::Birch,
            Tree::Maple,
            Tree::Crabapple,
            Tree::Oak,
            Tree::WhitePine,
            Tree::SnowPine,
            Tree::Willow,
            Tree::Tamarack,
        ] {
            for at in [[0, 0], [-27, 6], [41, 15], [28, 28]] {
                let mut full = SurfaceMeshData::default();
                let detail = tree.append(&mut full, [-8., 8., -8., 8.], 7., 8., at, [false; 4]);
                full.cutaway_ranges.push(0..full.positions.len());
                let far = detail.distant(&full).expect("shared secondary crown");
                let saved = if tree == Tree::Crabapple { 35 } else { 15 };
                assert!(
                    far.indices.len() * 100 <= full.indices.len() * (100 - saved),
                    "{tree:?} at {at:?} kept {} of {} triangles",
                    far.indices.len() / 3,
                    full.indices.len() / 3,
                );
                assert_eq!(super::bounds(&full), super::bounds(&far));
                assert_eq!(far.cutaway_ranges.len(), 1);
                assert_eq!(far.cutaway_ranges[0], 0..far.positions.len());
                assert_eq!(far.indices.len() % 3, 0);
                for face in far.indices.as_chunks::<3>().0 {
                    let [a, b, c] = face.map(|i| Vec3::from(far.positions[i as usize]));
                    assert!((b - a).cross(c - a).length_squared() > 0., "{tree:?}");
                }
                // Both meshes must bend from the same anchored source, even
                // when a different prototype is chosen on a high terrace.
                let mut source = 0..full.positions.len();
                for (i, &p) in far.positions.iter().enumerate() {
                    assert!(source.any(|j| {
                        full.positions[j] == p
                            && full.normals[j] == far.normals[i]
                            && full.uvs[j] == far.uvs[i]
                            && full.colors[j] == far.colors[i]
                    }));
                }
                let ground = |m: &SurfaceMeshData| {
                    m.positions
                        .iter()
                        .copied()
                        .filter(|p| p[1] == 7.)
                        .collect::<Vec<_>>()
                };
                assert_eq!(ground(&full), ground(&far));
            }
        }
    }

    #[test]
    fn distant_crabapple_keeps_its_pink_petals() {
        let mut full = SurfaceMeshData::default();
        let detail = Tree::Crabapple.append(&mut full, [-1., 1., -1., 1.], 0., 1., [28, 28], [false; 4]);
        full.cutaway_ranges.push(0..full.positions.len());
        let far = detail.distant(&full).expect("distant crabapple");
        let petals = |mesh: &SurfaceMeshData| {
            mesh.colors.iter().filter(|c| c[0] > 0.88 && c[2] > 0.20 && c[1] < 0.90).count()
        };
        assert!(petals(&full) >= 400);
        assert!(petals(&far) >= 200);
    }
}
