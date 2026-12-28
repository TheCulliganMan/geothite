//! Fine, dimensional northern building details. Each occupies its proven
//! native architectural lot; all signs are raised original block lettering,
//! not a flat image or new interactable. Material geometry stays inside the
//! building or existing blocked steel rail.
use super::*;

fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [3, 4, 5, 5, 3],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'J' => [1, 1, 1, 5, 2],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'Q' => [2, 5, 5, 7, 3],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'X' => [5, 5, 2, 5, 5],
        b'Y' => [5, 5, 2, 2, 2],
        b'Z' => [7, 1, 2, 4, 7],
        b'-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    }
}
fn letters(h: &mut Structure, text: &str, center: f32, y: f32, d: f32, pitch: f32, color: Paint) {
    let count = text.len() * 4 - 1;
    let left = center - count as f32 * pitch / 2.;
    for (i, c) in text.bytes().enumerate() {
        for (r, bits) in glyph(c).into_iter().enumerate() {
            for q in 0..3 {
                if bits & (1 << (2 - q)) != 0 {
                    let x = left + (i * 4 + q) as f32 * pitch;
                    let yy = y + (4 - r) as f32 * pitch;
                    h.block(
                        [x, x + pitch * 0.94],
                        [yy, yy + pitch * 0.94],
                        [d - 0.045, d],
                        color,
                    );
                }
            }
        }
    }
}
fn plaque(
    h: &mut Structure,
    text: &str,
    c: f32,
    y: f32,
    d: f32,
    max: f32,
    w: f32,
    base: Paint,
    ink: Paint,
) {
    let pitch = ((max - 0.30) / (text.len() * 4 - 1) as f32).min(0.145);
    let wide = (text.len() * 4 - 1) as f32 * pitch + 0.32;
    let center = c.clamp(wide / 2. + 0.21, w - wide / 2. - 0.21);
    let x0 = center - wide / 2.;
    let x1 = center + wide / 2.;
    let high = 5. * pitch + 0.23;
    // Enamel/wood housing, shadowed edges, and raised lettering.
    h.block([x0, x1], [y, y + high], [d, d + 0.15], IRON);
    h.block(
        [x0 + 0.065, x1 - 0.065],
        [y + 0.05, y + high - 0.05],
        [d - 0.04, d + 0.03],
        base,
    );
    h.block(
        [x0 + 0.095, x1 - 0.095],
        [y + high - 0.07, y + high - 0.02],
        [d - 0.055, d - 0.01],
        ink,
    );
    letters(h, text, center, y + 0.11, d - 0.05, pitch, ink);
}
/// True square-section structural beam in three-dimensional space.
pub(super) fn beam(h: &mut Structure, p: [f32; 3], q: [f32; 3], radius: f32, color: Paint) {
    let cv = |[x, y, d]: [f32; 3]| Vec3::new(x, y, -d);
    let (a, b) = (cv(p), cv(q));
    let Some(dir) = (b - a).try_normalize() else {
        return;
    };
    let axis = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let u = dir.cross(axis).normalize() * radius;
    let v = dir.cross(u).normalize() * radius;
    let s = [a + u + v, a - u + v, a - u - v, a + u - v];
    let t = [b + u + v, b - u + v, b - u - v, b + u - v];
    let local = |p: Vec3| [p.x, p.y, -p.z];
    h.panel([s[3], s[2], s[1], s[0]].map(local), color);
    h.panel(t.map(local), color);
    for i in 0..4 {
        let j = (i + 1) % 4;
        h.panel([s[i], s[j], t[j], t[i]].map(local), color);
    }
}
fn side_windows(h: &mut Structure, owner: usize, w: f32, d: f32, trim: Paint) {
    // Full-depth side glazing with independent jambs, sash and projecting
    // sills. The old smooth blank side wall now continues the street facade.
    let mut z = 3.0;
    while z + 1.35 < d - 0.38 {
        for side in [0, 1] {
            let (frame, glass, sill, mullion) = if side == 0 {
                ([0.23, 0.35], [0.17, 0.24], [0.07, 0.36], [0.14, 0.19])
            } else {
                (
                    [w - 0.35, w - 0.23],
                    [w - 0.24, w - 0.17],
                    [w - 0.36, w - 0.07],
                    [w - 0.19, w - 0.14],
                )
            };
            h.block(frame, [1.22, 2.89], [z, z + 1.35], IRON);
            lit(h, owner, glass, [1.37, 2.74], [z + 0.15, z + 1.20], GLASS);
            h.block(mullion, [1.36, 2.76], [z + 0.63, z + 0.72], trim);
            h.block(mullion, [2.02, 2.11], [z + 0.15, z + 1.20], trim);
            h.block(sill, [1.16, 1.28], [z - 0.08, z + 1.43], trim);
        }
        z += 2.75;
    }
}
/// Gable-eave channels and two actual downpipes, with their lower swept
/// elbows. Every piece remains inside the original facade footprint.
pub(super) fn eaves(h: &mut Structure, w: f32, d: f32, y: f32, snow: bool) {
    for x in [0.19, w - 0.19] {
        h.block(
            [x - 0.12, x + 0.12],
            [y - 0.21, y - 0.08],
            [0.81, d - 0.12],
            IRON,
        );
        h.block(
            [x - 0.105, x + 0.105],
            [y - 0.075, y + 0.025],
            [0.83, d - 0.13],
            if snow { SNOW } else { ZINC },
        );
        for n in 1..(d - 1.) as usize {
            let z = 0.82 + n as f32;
            h.block(
                [x - 0.14, x + 0.14],
                [y - 0.23, y - 0.155],
                [z, z + 0.10],
                SLATE,
            );
        }
        for z in [1.27, d - 0.65] {
            h.block(
                [x - 0.07, x + 0.07],
                [0.72, y - 0.12],
                [z - 0.07, z + 0.07],
                ZINC,
            );
            for yy in [1.15, 2.68] {
                h.block(
                    [x - 0.095, x + 0.095],
                    [yy, yy + 0.12],
                    [z - 0.09, z + 0.09],
                    IRON,
                );
            }
            beam(h, [x, 0.74, z], [x, 0.32, z - 0.22], 0.070, ZINC);
        }
    }
}
pub(super) fn dome_ribs(h: &mut Structure, c: [f32; 2], r: f32, snow: bool) {
    // Copper meridians follow the dome curvature. The native telescope
    // slit remains unobscured on the front meridian.
    for i in 0..8 {
        if i == 6 {
            continue;
        }
        let phi = i as f32 * std::f32::consts::TAU / 8.;
        for j in 0..8 {
            let a = j as f32 * std::f32::consts::FRAC_PI_2 / 8.;
            let b = (j + 1) as f32 * std::f32::consts::FRAC_PI_2 / 8.;
            let p = |a: f32| {
                [
                    c[0] + (r + 0.055) * a.cos() * phi.cos(),
                    4.7 + (r + 0.055) * a.sin(),
                    c[1] + (r + 0.055) * a.cos() * phi.sin(),
                ]
            };
            beam(
                h,
                p(a),
                p(b),
                0.035,
                if snow && j >= 3 { STONE } else { SLATE },
            );
        }
    }
    ring(h, c, 4.29, r + 0.08, 4.43, r + 0.08, ENAMEL_RIB);
    h.block(
        [c[0] - 0.16, c[0] + 0.16],
        [4.7 + r - 0.06, 4.7 + r + 0.16],
        [c[1] - 0.16, c[1] + 0.16],
        if snow { SNOW } else { ZINC },
    );
}
const ENAMEL_RIB: Paint = [0.63, 0.73, 0.73];

pub(super) fn finish(
    h: &mut Structure,
    owner: usize,
    kind: Kind,
    w: f32,
    d: f32,
    c: f32,
    snow: bool,
) {
    let (name, center, y, depth, width, color, ink, trim) = match kind {
        Kind::Grain => ("GRAIN EXCHANGE", c, 3.15, 0.77, 6.0, BLUE, CREAM, CREAM),
        Kind::Locks => (
            "LOCKWORKS",
            w * 0.67,
            3.29,
            0.94,
            w * 0.57,
            IRON,
            ZINC,
            ZINC,
        ),
        Kind::Harbor => ("HARBOR", w * 0.69, 3.58, 0.95, 5.5, BLUE, CREAM, BLUE),
        Kind::Hatchery => ("HATCHERY", c, 3.35, 0.93, 6.2, TEAL, STONE, TEAL),
        Kind::Observatory => ("SURVEY", c, 3.08, 0.94, 5.5, BLUE, CREAM, BLUE),
        Kind::Canoe => ("GEAR", w - 1.65, 3.35, 0.87, 2.65, SPRUCE, CREAM, CREAM),
        Kind::Portage => ("PORTAGE", c, 3.68, 0.85, 4.25, SPRUCE, CREAM, CEDAR),
        Kind::LoggingMuseum => ("LOGGING", c, 3.30, 0.80, 5.6, TIMBER, CREAM, CREAM),
        Kind::Millwright => ("MILL", c, 3.31, 0.87, 4.5, IRON, CREAM, ZINC),
        Kind::Library => ("BOOKS", w - 1.8, 3.32, 0.85, 3.2, BLUE, CREAM, BLUE),
        Kind::Cabin => ("RIVER", c, 3.05, 0.85, 3.6, TIMBER, CREAM, CREAM),
        Kind::Weather => ("WEATHER", c, 3.40, 0.85, 5.5, TEAL, CREAM, TEAL),
        Kind::Tackle => ("TACKLE", c, 3.54, 0.84, 4.2, BLUE, CREAM, CREAM),
        Kind::Warming => ("WARMING", c, 3.14, 0.86, 4.5, RED, CREAM, CREAM),
        Kind::Cafe => ("CAFE", c, 3.52, 0.86, 4.4, RED, CREAM, RED),
    };
    plaque(h, name, center, y, depth, width, w, color, ink);
    side_windows(h, owner, w, d, trim);
    // Acorn-shaped exterior lamps, real mounting arms and glass housings
    // within the building threshold. Small light points belong to the wall.
    for x in [c - 1.14, c + 1.14] {
        if x < 0.55 || x > w - 0.55 {
            continue;
        }
        h.block([x - 0.09, x + 0.09], [2.55, 2.87], [1.08, 1.30], IRON);
        h.block([x - 0.18, x + 0.18], [2.20, 2.28], [0.82, 1.15], IRON);
        lit(
            h,
            owner,
            [x - 0.14, x + 0.14],
            [2.29, 2.58],
            [0.87, 1.12],
            GOLD,
        );
        h.block([x - 0.19, x + 0.19], [2.58, 2.69], [0.81, 1.18], IRON);
        for xx in [x - 0.15, x + 0.10] {
            h.block([xx, xx + 0.05], [2.24, 2.66], [0.82, 0.89], IRON);
        }
    }
    if matches!(
        kind,
        Kind::Grain | Kind::Locks | Kind::Hatchery | Kind::Weather | Kind::Millwright
    ) {
        // Industrial kick plates and utility vents, individual louvers
        // modeled along the bottom rear side of the actual shed.
        let x = w - 0.32;
        for z in [2.1, d - 2.4] {
            h.block([x, x + 0.12], [0.52, 1.15], [z - 0.45, z + 0.45], IRON);
            for n in 0..3 {
                let y = 0.58 + n as f32 * 0.17;
                h.block(
                    [x + 0.11, x + 0.20],
                    [y, y + 0.065],
                    [z - 0.38, z + 0.38],
                    ZINC,
                );
            }
        }
        if snow {
            h.block([w - 0.38, w - 0.08], [0.18, 0.29], [1.7, d - 0.3], SNOW);
        }
    }
}
/// Steel towers made from real structural members. Open framing reveals
/// the lake and trees behind; no opaque blue slab masquerading as a truss.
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
pub(super) fn sculpted_span(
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
    use crate::mesh::SurfaceMeshData;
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
pub(super) fn lattice_tower(h: &mut Structure, x: f32, z: f32, snow: bool) {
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
pub(super) fn water_tower(h: &mut Structure, c: [f32; 2]) {
    // Curved municipal tank lettering mounted on a modest enamel nameplate.
    // It is fitted to the tank, and does not change the block footprint.
    let x = c[0];
    plaque(h, "BRAINERD", x, 7.90, c[1] - 3.28, 5.3, 8., BLUE, CREAM);
}
pub(super) fn woodsman(h: &mut Structure, x: f32, z: f32) {
    // Raised carved nose, small inset eyes, belt, plaid braces and gloved
    // arms on a wooden logging monument rather than a featureless mannequin.
    for off in [-0.29, 0.29] {
        h.block(
            [x + off - 0.10, x + off + 0.10],
            [5.40, 5.57],
            [z - 0.68, z - 0.61],
            TIMBER,
        );
        h.block(
            [x + off - 0.055, x + off + 0.055],
            [5.47, 5.56],
            [z - 0.72, z - 0.67],
            CREAM,
        );
    }
    h.block(
        [x - 0.12, x + 0.13],
        [5.23, 5.47],
        [z - 0.84, z - 0.62],
        CEDAR,
    );
    h.block(
        [x - 0.40, x + 0.40],
        [5.02, 5.19],
        [z - 0.77, z - 0.64],
        TIMBER,
    );
    h.block(
        [x - 0.96, x + 0.96],
        [2.50, 2.72],
        [z - 0.71, z - 0.61],
        TIMBER,
    );
    h.block(
        [x - 0.19, x + 0.19],
        [2.51, 2.75],
        [z - 0.77, z - 0.68],
        GOLD,
    );
    for off in [-0.70, 0.70] {
        h.block(
            [x + off - 0.09, x + off + 0.09],
            [2.76, 4.78],
            [z - 0.71, z - 0.65],
            TIMBER,
        );
    }
    beam(h, [x - 1.02, 4.4, z], [x - 1.30, 3.15, z - 0.22], 0.30, RED);
    h.block(
        [x - 1.56, x - 1.12],
        [2.96, 3.27],
        [z - 0.50, z + 0.02],
        CEDAR,
    );
    beam(
        h,
        [x + 1.03, 4.39, z],
        [x + 1.45, 3.54, z - 0.20],
        0.29,
        RED,
    );
    h.block(
        [x + 1.28, x + 1.70],
        [3.43, 3.78],
        [z - 0.50, z + 0.02],
        CEDAR,
    );
}

#[cfg(test)]
#[test]
fn northern_building_details_are_finite_dimensional_and_remain_inside_native_lots() {
    for lot in LOTS {
        let (w, d, c) = (
            (lot.width * 2) as f32,
            (lot.depth * 2) as f32,
            (lot.offset * 2 + 1) as f32,
        );
        let g = GridGeometry {
            width: w as usize,
            height: d as usize,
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
            south: d * 8.,
        };
        finish(&mut h, 0, lot.kind, w, d, c, true);
        assert!(surface.positions.len() > 500);
        assert!(
            surface
                .positions
                .iter()
                .all(|p| p.iter().all(|n| n.is_finite())
                    && (0.0..=w * 8.).contains(&p[0])
                    && (0.0..=d * 8.).contains(&p[2]))
        );
        assert!(
            surface
                .normals
                .iter()
                .all(|p| p.iter().all(|n| n.is_finite()))
        );
    }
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
