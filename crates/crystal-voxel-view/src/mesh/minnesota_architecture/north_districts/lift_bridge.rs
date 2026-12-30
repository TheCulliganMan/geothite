//! Open trusses and independently fading steelwork on the Duluth lift bridge.
use std::f32::consts::PI;
use std::ops::Range;

use bevy::math::Vec3;

use super::{Paint, Structure, Works};
use crate::mesh::housewares::{self, Prop, Suite};
#[cfg(test)]
use crate::mesh::{GridGeometry, SurfaceMeshData};

const SNOW: Paint = [0.88, 0.94, 0.98];

impl Works {
    fn mechanism(self) -> Option<&'static str> {
        match self {
            Self::Span => None,
            Self::Brake => Some("Brake"),
            Self::Signal => Some("Signal"),
        }
    }
}

pub(super) fn ready(works: Works) -> bool {
    if let Some(panel) = works.mechanism() {
        return ["Bank", "BankSnow", panel].into_iter().all(|n| Suite::Switchhouse.has(n));
    }
    Suite::Liftworks.has("LiftEdge")
        && Suite::Liftworks.has("LiftEdgeSnow")
        && ["Tie", "CrossTie", "Lookout", "LookoutSnow", "Crest", "Festoons"]
            .into_iter()
            .all(|n| Suite::Bridgehouse.has(n))
}

/// The deck shoulders stay opaque. Each suspension rod, crosshead and
/// tower can clear the camera separately from the operator's cab.
pub(super) fn append(h: &mut Structure, works: Works, snow: bool) -> Vec<Range<usize>> {
    let anchor = Vec3::new(h.west, 0., h.south);
    let unit = housewares::unit(h.grid);
    let place = |h: &mut Structure, part: Prop| part.install(h.surface, anchor, unit);
    if let Some(panel) = works.mechanism() {
        for name in ["Bank", panel] {
            place(h, Prop::new(Suite::Switchhouse, name, [0.; 3]));
        }
        if snow {
            place(h, Prop::new(Suite::Switchhouse, "BankSnow", [0.; 3]));
        }
        return Vec::new();
    }
    for name in ["LiftEdge", "LiftEdgeSnow"].into_iter().take(if snow { 2 } else { 1 }) {
        place(h, Prop::new(Suite::Liftworks, name, [0.; 3]));
        place(h, Prop::new(Suite::Liftworks, name, [128., 0., -64.]).turned(PI, 1.));
    }
    let mut parts = Vec::with_capacity(40);
    for (depth, offset) in [(0.22, 0.), (6.25, -48.24)] {
        for x in [0.35, 14.2] {
            let start = h.surface.positions.len();
            lattice_tower(h, x, depth, snow);
            parts.push(start..h.surface.positions.len());
        }
        parts.extend(sculpted_span(h, 1.25, 14.75, depth));
        let start = h.surface.positions.len();
        place(h, Prop::new(Suite::Bridgehouse, "Festoons", [0., 0., offset]));
        parts.push(start..h.surface.positions.len());
        for i in 0..=6 {
            let start = h.surface.positions.len();
            let p = [11.6 + i as f32 * (104.8 / 6.), 0., -(depth * 8. + 1.08)];
            place(h, Prop::new(Suite::Bridgehouse, "Tie", p));
            parts.push(start..h.surface.positions.len());
        }
    }
    for x in [8., 120.] {
        let start = h.surface.positions.len();
        place(h, Prop::new(Suite::Bridgehouse, "CrossTie", [x, 0., 0.]));
        parts.push(start..h.surface.positions.len());
    }
    let start = h.surface.positions.len();
    place(h, Prop::new(Suite::Bridgehouse, "Crest", [0.; 3]));
    parts.push(start..h.surface.positions.len());
    let start = h.surface.positions.len();
    place(h, Prop::new(Suite::Bridgehouse, "Lookout", [0.; 3]));
    if snow {
        place(h, Prop::new(Suite::Bridgehouse, "LookoutSnow", [0.; 3]));
    }
    parts.push(start..h.surface.positions.len());
    parts
}

/// Steel framing keeps the lake and trees visible through the tower.
fn sculpted_tower() -> &'static crate::interior_models::Model {
    static TOWER: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    TOWER.get_or_init(|| {
        crate::interior_models::Model::parse(crate::model_storage::include_model!(
            "models/northstar_landmarks/duluth_lift_tower.mesh.json"
        ))
        .expect("original Blender Duluth lift tower")
    })
}
fn sculpted_span_model() -> &'static crate::interior_models::Model {
    static SPAN: std::sync::OnceLock<crate::interior_models::Model> = std::sync::OnceLock::new();
    SPAN.get_or_init(|| {
        crate::interior_models::Model::parse(crate::model_storage::include_model!(
            "models/northstar_landmarks/duluth_lift_span.mesh.json"
        ))
        .expect("original Blender Duluth lift span")
    })
}
fn sculpted_span(
    h: &mut Structure,
    from: f32,
    to: f32,
    z: f32,
) -> Vec<std::ops::Range<usize>> {
    let (u, v) = (h.grid.tile_width, h.grid.tile_height);
    let mut fitted = crate::mesh::SurfaceMeshData::default();
    sculpted_span_model().append_fitted(
        &mut fitted,
        [
            h.west + from * u,
            h.west + to * u,
            h.south - (z + 0.34) * v,
            h.south - z * v,
        ],
        4.6 * v,
        2.3 * v,
    );
    append_span_panels(h.surface, fitted)
}

/// Keep the original complete steel members (including bevels, flanges and
/// rivets), but give each Pratt truss bay its own reveal range. The original
/// Blender export groups triangles by material, not object. Weld *identity*
/// at coincident positions only to recover connected members; do not modify
/// a single vertex, normal, index winding, or triangle in the rendered model.
/// The two continuous chord assemblies remain separate physical members.
fn append_span_panels(
    target: &mut crate::mesh::SurfaceMeshData,
    fitted: crate::mesh::SurfaceMeshData,
) -> Vec<std::ops::Range<usize>> {
    use std::collections::HashMap;
    const BAYS: usize = 6;
    const GROUPS: usize = BAYS + 2;
    let n = fitted.positions.len();
    let mut parent: Vec<_> = (0..n).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            let p = parent[i];
            parent[i] = parent[p];
            i = parent[i];
        }
        i
    }
    fn unite(parent: &mut [usize], a: usize, b: usize) {
        let a = root(parent, a);
        let b = root(parent, b);
        parent[a] = b;
    }
    let mut positions = HashMap::with_capacity(n);
    for (i, &p) in fitted.positions.iter().enumerate() {
        let key = p.map(|v| if v == 0. { 0 } else { v.to_bits() });
        let other = *positions.entry(key).or_insert(i);
        unite(&mut parent, i, other);
    }
    for ids in fitted.indices.chunks_exact(3) {
        let i = ids[0] as usize;
        unite(&mut parent, i, ids[1] as usize);
        unite(&mut parent, i, ids[2] as usize);
    }
    let mut extents = vec![
        [f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY]; n
    ];
    let (mut west, mut east, mut floor, mut ceiling) = (
        f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY,
    );
    for (i, &[x, y, _]) in fitted.positions.iter().enumerate() {
        let e = &mut extents[root(&mut parent, i)];
        e[0] = e[0].min(x);
        e[1] = e[1].max(x);
        e[2] = e[2].min(y);
        e[3] = e[3].max(y);
        west = west.min(x);
        east = east.max(x);
        floor = floor.min(y);
        ceiling = ceiling.max(y);
    }
    let spacing = (east - west) / BAYS as f32;
    let group_of: Vec<_> = (0..n)
        .map(|i| {
            let [lo, hi, bottom, top] = extents[root(&mut parent, i)];
            if hi - lo > spacing * 1.5 {
                BAYS + usize::from(bottom + top >= floor + ceiling)
            } else {
                ((((lo + hi) * 0.5 - west) / spacing).floor() as usize).min(BAYS - 1)
            }
        })
        .collect();
    let mut vertices: [Vec<usize>; GROUPS] = std::array::from_fn(|_| Vec::new());
    for (i, &group) in group_of.iter().enumerate() {
        vertices[group].push(i);
    }
    let mut remap = vec![0; n];
    let mut ranges = Vec::new();
    for members in vertices {
        let start = target.positions.len();
        for i in members {
            remap[i] = target.positions.len() as u32;
            target.positions.push(fitted.positions[i]);
            target.normals.push(fitted.normals[i]);
            target.uvs.push(fitted.uvs[i]);
            target.colors.push(fitted.colors[i]);
        }
        if start < target.positions.len() {
            ranges.push(start..target.positions.len());
        }
    }
    target.indices.extend(fitted.indices.into_iter().map(|i| remap[i as usize]));
    ranges
}

#[cfg(test)]
#[test]
fn original_blender_span_has_six_panel_bays_two_chords_and_identical_triangles() {
    let mut original = SurfaceMeshData::default();
    sculpted_span_model().append_fitted(&mut original, [10., 118., 59., 62.], 36.8, 18.4);
    let mut segmented = SurfaceMeshData::default();
    let ranges = append_span_panels(&mut segmented, original.clone());
    assert_eq!(ranges.len(), 8);
    assert_eq!(segmented.positions.len(), original.positions.len());
    assert_eq!(segmented.indices.len(), original.indices.len());
    for (&before, &after) in original.indices.iter().zip(&segmented.indices) {
        let (a, b) = (before as usize, after as usize);
        assert_eq!(original.positions[a], segmented.positions[b]);
        assert_eq!(original.normals[a], segmented.normals[b]);
        assert_eq!(original.uvs[a], segmented.uvs[b]);
        assert_eq!(original.colors[a], segmented.colors[b]);
    }
    for ids in segmented.indices.chunks_exact(3) {
        assert_eq!(ranges.iter().filter(|r| {
            ids.iter().all(|&i| r.contains(&(i as usize)))
        }).count(), 1);
    }
    for (group, range) in ranges.iter().enumerate() {
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &p in &segmented.positions[range.clone()] {
            lo = lo.min(p[0]);
            hi = hi.max(p[0]);
        }
        if group < 6 {
            assert!(hi - lo < 25.);
        } else {
            assert!(hi - lo > 100.);
        }
    }
}
fn lattice_tower(h: &mut Structure, x: f32, z: f32, snow: bool) {
    let (u, v) = (h.grid.tile_width, h.grid.tile_height);
    // Complete native WALL course already matched by the landmark owner.
    // Keep 1.43x1.43 source units and leave the roadway subtile untouched.
    sculpted_tower().append_fitted(
        h.surface,
        [
            h.west + (x - 0.025) * u,
            h.west + (x + 1.405) * u,
            h.south - (z + 1.44) * v,
            h.south - (z + 0.01) * v,
        ],
        0.58 * v,
        10.05 * v,
    );
    if snow {
        h.block(
            [x + 0.08, x + 1.27],
            [9.54, 9.60],
            [z + 0.08, z + 1.36],
            SNOW,
        );
    }
}
#[cfg(test)]
#[test]
fn blender_tower_preserves_source_fit_and_mesh_integrity() {
    let mut out = crate::mesh::SurfaceMeshData::default();
    sculpted_tower().append_fitted(&mut out, [0., 12., 3., 15.], 4., 80.);
    assert!(out.indices.len() > 50_000);
    assert!(out.positions.iter().all(|p| p.iter().all(|v| v.is_finite())
        && (-0.001..=12.001).contains(&p[0])
        && (3.999..=84.001).contains(&p[1])
        && (2.999..=15.001).contains(&p[2])));
    assert!(
        out.indices
            .iter()
            .all(|&i| (i as usize) < out.positions.len())
    );
    assert_eq!(out.positions.len(), out.normals.len());
    assert_eq!(out.positions.len(), out.colors.len());
}


#[cfg(test)]
#[test]
fn bridge_towers_are_open_lattice_with_bounded_structural_members() {
    let g = GridGeometry {
        width: 16,
        height: 8,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut surface = SurfaceMeshData::default();
    let mut h = Structure {
        surface: &mut surface,
        grid: &g,
        west: 0.,
        south: 64.,
    };
    lattice_tower(&mut h, 0.35, 0.22, false);
    assert!(surface.positions.len() > 1000);
    assert!(
        surface
            .positions
            .iter()
            .all(|p| p.iter().all(|n| n.is_finite())
                && p[0] >= 0.
                && p[0] <= 16.
                && p[2] >= 48.
                && p[2] <= 64.)
    );
    assert!(surface.positions.iter().any(|p| p[1] > 55.));
    // A continuous opaque upright would have a single side quad wider
    // than a lattice post and taller than an entire bracing storey.
    for q in surface.positions.chunks_exact(4) {
        let min = q.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max = q.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        if max - min > 20. {
            let x0 = q.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let x1 = q.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
            let z0 = q.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
            let z1 = q.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
            assert!((x1 - x0).max(z1 - z0) < 4.0, "opaque tower slab");
        }
    }
}
