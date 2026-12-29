//! Two unique original Shiner Narrows straw-backed 16px drawings.
//! Their authentic native footprints are four FLOOR cattail glyphs and
//! four WALL woven creel glyphs. Replace only the flat atlas cards;
//! original movement, local path grade and winter authority stay intact.
use super::*;
use bevy::prelude::IVec2;

const MAP: &str = "MnR15C00R00";
const BANK: &str = "mn_shiner_narrows";
const LABEL: &str = "northstar/shiner-native-trail-object";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Object {
    Cattails,
    Basket,
}
fn site(map: &str, p: [i32; 2], s: &VisualTileSource) -> Option<Object> {
    if map != MAP || s.tileset_id.as_ref() != BANK || s.subtile_column >= 2 || s.subtile_row >= 2 {
        return None;
    }
    let (origin, block, art, kind) = match s.metatile_id {
        0x8e => ([96, 64], 0x8e, [140, 141, 142, 143], Object::Cattails),
        0x8a => ([100, 64], 0x8a, [104, 105, 106, 107], Object::Basket),
        _ => return None,
    };
    let x = s.subtile_column as usize;
    let z = s.subtile_row as usize;
    (p == [origin[0] + x as i32, origin[1] + z as i32]
        && s.metatile_id == block
        && s.tile_index == art[z * 2 + x])
        .then_some(kind)
}

type Paint = [f32; 4];
const WICKER: Paint = [0.49, 0.26, 0.092, 1.];
const DARK: Paint = [0.20, 0.093, 0.036, 1.];
const GOLD: Paint = [0.66, 0.40, 0.14, 1.];
const FROST: Paint = [0.78, 0.84, 0.86, 1.];

struct Model<'a> {
    out: &'a mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
}
impl Model<'_> {
    fn point(&self, p: Vec3) -> [f32; 3] {
        let [w, e, n, s] = self.bounds;
        [
            w + p.x * (e - w) / 16.,
            self.base + p.y * (s - n) / 16.,
            n + p.z * (s - n) / 16.,
        ]
    }
    fn face(&mut self, p: [Vec3; 4], c: Paint) {
        let q = p.map(|v| self.point(v));
        let a = Vec3::from_array(q[1]) - Vec3::from_array(q[0]);
        let b = Vec3::from_array(q[2]) - Vec3::from_array(q[0]);
        let n = a.cross(b).normalize_or_zero();
        if n.length_squared() < 0.1 {
            return;
        }
        append_quad_colors(
            self.out,
            q,
            n.to_array(),
            [crate::scenery_finish::ATLAS_PAINT_UV; 4],
            [c; 4],
        );
    }
    fn branch(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: Paint) {
        let axis = (b - a).normalize_or_zero();
        if axis.length_squared() < 0.1 {
            return;
        }
        let guide = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = axis.cross(guide).normalize_or_zero();
        let v = axis.cross(u);
        let ring = |j: usize, center: Vec3, r: f32| {
            let t = j as f32 * std::f32::consts::TAU / 8.;
            center + (u * t.cos() + v * t.sin()) * r
        };
        for j in 0..8 {
            let p = ring(j, a, r);
            let q = ring(j + 1, a, r);
            let d = ring(j, b, s);
            let e = ring(j + 1, b, s);
            self.face([p, q, e, d], c);
            self.face([b, d, e, b], c);
        }
    }
}
fn cattails(m: &mut Model<'_>, snow: bool) {
    let stalk = if snow {
        [0.46, 0.32, 0.13, 1.]
    } else {
        [0.18, 0.32, 0.095, 1.]
    };
    let leaf = if snow {
        [0.57, 0.41, 0.19, 1.]
    } else {
        [0.28, 0.43, 0.12, 1.]
    };
    // Four actual mature brown cattail heads from the native 16px motif.
    // Low stems remain under one native glyph in height; all FLOOR
    // movement remains unchanged, even when the player walks through it.
    for (x, z, dx, dz, h) in [
        (5.4, 9.0, -2.1, -1.4, 5.4),
        (7.4, 8.5, -0.8, -2.0, 6.5),
        (9.0, 8.2, 1.75, -1.5, 6.9),
        (10.4, 9.5, 2.15, 0.65, 4.9),
    ] {
        let root = Vec3::new(x, 0.04, z);
        let stem = Vec3::new(x + dx, h - 1.45, z + dz);
        let tip = Vec3::new(x + dx + 0.14, h, z + dz);
        m.branch(root, stem, 0.14, 0.11, stalk);
        m.branch(stem, stem.lerp(tip, 0.19), 0.14, 0.34, DARK);
        m.branch(
            stem.lerp(tip, 0.19),
            stem.lerp(tip, 0.84),
            0.34,
            0.31,
            WICKER,
        );
        m.branch(stem.lerp(tip, 0.84), tip, 0.31, 0.10, DARK);
        for sign in [-1., 1.] {
            let a = root + Vec3::new(sign * 0.12, 0.03, 0.);
            let elbow = root + Vec3::new(sign * 1.85, h * 0.32, 0.65);
            let end = root + Vec3::new(sign * 3.0, h * 0.52, 1.5);
            let q = [
                a,
                elbow + Vec3::new(0.13, 0., 0.24),
                end,
                elbow - Vec3::new(0.13, 0., 0.24),
            ];
            // Narrow solid leaf, not coincident front/back atlas faces.
            let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero() * 0.035;
            let a = q.map(|v| v + n);
            let b = q.map(|v| v - n);
            m.face(a, leaf);
            m.face([b[3], b[2], b[1], b[0]], stalk);
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.face([a[i], b[i], b[j], a[j]], stalk);
            }
        }
    }
}
fn basket(m: &mut Model<'_>, snow: bool) {
    // Original lidded woven fishing creel, not a barrel: tapered oval
    // wicker vessel, dark woven bindings, and explicit curved carry handle.
    let ring = |i: usize, y: f32, r: f32| {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        Vec3::new(8. + r * a.cos(), y, 8. + r * 0.81 * a.sin())
    };
    for (course, [a, b, r0, r1]) in [
        [0.10, 0.65, 3.55, 4.15],
        [0.65, 1.05, 4.15, 4.35],
        [1.05, 2.20, 4.35, 4.55],
        [2.20, 2.50, 4.55, 4.62],
        [2.50, 3.65, 4.62, 4.48],
        [3.65, 4.02, 4.48, 4.55],
        [4.02, 4.26, 4.55, 4.27],
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..24 {
            let c = if course == 1 || course == 3 || course == 5 {
                DARK
            } else if (i + course) % 3 == 0 {
                GOLD
            } else {
                WICKER
            };
            let c = if course == 6 && snow && i % 3 != 0 {
                FROST
            } else {
                c
            };
            m.face(
                [
                    ring(i, a, r0),
                    ring(i, b, r1),
                    ring(i + 1, b, r1),
                    ring(i + 1, a, r0),
                ],
                c,
            );
        }
    }
    // Concentric woven courses, not alternating radial spokes: the
    // native lid is a quiet oval under a separate upright carry handle.
    let radii = [0., 1.20, 2.38, 3.45, 4.27];
    let lid_y = |r: f32| 4.38 - r * 0.12 / 4.27;
    for course in 0..4 {
        let a = radii[course];
        let b = radii[course + 1];
        for i in 0..24 {
            let top = if snow && course == 3 && (i >= 20 || i <= 3) {
                FROST
            } else if (i + course * 2) % 5 == 0 {
                [0.55, 0.31, 0.105, 1.]
            } else if (i + course) % 4 == 0 {
                [0.43, 0.23, 0.078, 1.]
            } else {
                WICKER
            };
            let inner = ring(i, lid_y(a), a);
            let outer = ring(i, lid_y(b), b);
            let next = ring(i + 1, lid_y(b), b);
            if course == 0 {
                m.face([inner, next, outer, inner], top);
            } else {
                m.face([inner, ring(i + 1, lid_y(a), a), next, outer], top);
            }
        }
    }
    let handle = |i: usize| {
        let t = i as f32 * std::f32::consts::PI / 12.;
        Vec3::new(8. + 3.35 * t.cos(), 4.18 + 3.35 * t.sin(), 8.)
    };
    for i in 0..12 {
        let c = if snow && matches!(i, 5 | 6) {
            [0.62, 0.65, 0.62, 1.]
        } else if i % 3 == 0 {
            [0.39, 0.19, 0.065, 1.]
        } else {
            [0.27, 0.13, 0.045, 1.]
        };
        m.branch(handle(i), handle(i + 1), 0.42, 0.42, c);
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    if frame.map_id.as_ref() != MAP
        && !frame
            .source_regions
            .iter()
            .any(|r| r.map_id.as_ref() == MAP)
    {
        return;
    }
    if cells.len() != g.width * g.height
        || claimed.len() != cells.len()
        || mesh.footing_heights.len() != cells.len()
        || mesh.authored_cells.len() != cells.len()
    {
        return;
    }
    let local = |t: &VisualTile| {
        (frame.source_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32))
            .to_array()
    };
    for (i, t) in cells.iter().enumerate() {
        if t.priority || t.source.subtile_column != 0 || t.source.subtile_row != 0 {
            continue;
        }
        let p = local(t);
        let Some(kind) = site(frame.source_map_at(t.column, t.row), p, &t.source) else {
            continue;
        };
        let x = i % g.width;
        let z = i / g.width;
        if x + 1 >= g.width || z + 1 >= g.height {
            continue;
        }
        let ids = [i, i + 1, i + g.width, i + g.width + 1];
        let base = mesh.footing_heights[i];
        if !base.is_finite()
            || !ids.into_iter().enumerate().all(|(j, k)| {
                let q = cells[k];
                let at = local(q);
                !claimed[k]
                    && mesh.authored_cells[k].is_none()
                    && !q.priority
                    && site(frame.source_map_at(q.column, q.row), at, &q.source) == Some(kind)
                    && at == [p[0] + (j % 2) as i32, p[1] + (j / 2) as i32]
                    && (mesh.footing_heights[k] - base).abs() < 0.001
            })
        {
            continue;
        }
        for k in ids {
            let [a, b] = local(cells[k]).map(|v| v as f32);
            let (w, e, n, s) = g.bounds(k % g.width, k / g.width);
            let phases = [[a, b], [a, b + 1.], [a + 1., b + 1.], [a + 1., b]];
            let ink = phases.map(|q| new_bark::regional_path_vertex(MAP, frame.snow_ground, q, g));
            let uv = phases.map(|[x, z]| [66000. + x, -60000. + z]);
            append_quad_colors(
                &mut mesh.solid,
                [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
                [0., 1., 0.],
                uv,
                ink,
            );
            claimed[k] = true;
            mesh.authored_cells[k] = Some(LABEL);
        }
        let (w, _, n, _) = g.bounds(x, z);
        let (_, e, _, s) = g.bounds(x + 1, z + 1);
        let snow = crate::minnesota::frame_snow_cover(frame, MAP, p.map(|v| v as f32 + 1.)) > 0.45;
        let mut m = Model {
            out: &mut mesh.solid,
            bounds: [w, e, n, s],
            base,
        };
        match kind {
            Object::Cattails => cattails(&mut m, snow),
            Object::Basket => basket(&mut m, snow),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_motifs_are_exact_unique_complete_and_seasonal() {
        for (block, x, art, kind) in [
            (0x8e, 96, [140, 141, 142, 143], Object::Cattails),
            (0x8a, 100, [104, 105, 106, 107], Object::Basket),
        ] {
            for j in 0..4 {
                let mut s = VisualTileSource {
                    tileset_id: BANK.into(),
                    metatile_id: block,
                    subtile_column: (j % 2) as u8,
                    subtile_row: (j / 2) as u8,
                    tile_index: art[j],
                };
                let p = [x + (j % 2) as i32, 64 + (j / 2) as i32];
                assert_eq!(site(MAP, p, &s), Some(kind));
                assert!(site("MnBrainerd", p, &s).is_none());
                assert!(site(MAP, [p[0] + 4, p[1]], &s).is_none());
                s.tile_index = 35;
                assert!(site(MAP, p, &s).is_none());
            }
            let draw = |snow| {
                let mut out = SurfaceMeshData::default();
                let mut m = Model {
                    out: &mut out,
                    bounds: [0., 16., 0., 16.],
                    base: 2.,
                };
                match kind {
                    Object::Cattails => cattails(&mut m, snow),
                    Object::Basket => basket(&mut m, snow),
                }
                out
            };
            let a = draw(false);
            let b = draw(true);
            assert_eq!(a.positions, b.positions);
            assert_eq!(a.indices, b.indices);
            assert_ne!(a.colors, b.colors);
            assert!(a.positions.iter().all(|p| p[0] > 0.
                && p[0] < 16.
                && p[2] > 0.
                && p[2] < 16.
                && p[1] >= 1.95
                && p[1] <= 10.));
            assert!(a.positions.iter().any(|p| p[1] > 7.));
            if kind == Object::Basket {
                assert!(
                    a.positions
                        .iter()
                        .zip(&a.colors)
                        .any(|(p, c)| p[1] > 9.3 && c[0] < 0.4)
                );
                assert!(
                    b.positions
                        .iter()
                        .zip(&b.colors)
                        .any(|(p, c)| p[1] > 9.3 && c[0] > 0.6)
                );
                for (p, n) in a.positions[..24 * 7 * 4].iter().zip(&a.normals) {
                    assert!((p[0] - 8.) * n[0] + (p[2] - 8.) * n[2] > 0.);
                }
            }
        }
    }
    #[test]
    fn exact_complete_land_objects_retain_original_path_support_and_partial_reject() {
        use crate::mesh::tests::{frame, source_with_tile};
        let g = GridGeometry {
            width: 6,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut src = Vec::new();
        for z in 0..2 {
            for x in 0..6 {
                let (b, glyph) = match x {
                    0 | 1 => (0x8e, 140 + z * 2 + x),
                    4 | 5 => (0x8a, 104 + z * 2 + x - 4),
                    _ => (0x8e, 35),
                };
                let mut s = source_with_tile(b, (x % 4) as u8, z as u8, glyph);
                s.tileset_id = BANK.into();
                src.push(s);
            }
        }
        let mut f = frame(6, 2, src);
        f.map_id = MAP.into();
        f.grid_origin = IVec2::new(96, 64);
        let draw = |f: &VisualWorldFrame| {
            let mut m = TerrainMeshData {
                footing_heights: vec![0.; 12],
                authored_cells: vec![None; 12],
                ..Default::default()
            };
            let mut claimed = vec![false; 12];
            append(
                &mut m,
                f,
                &f.tiles.iter().collect::<Vec<_>>(),
                &g,
                &mut claimed,
            );
            (m, claimed)
        };
        f.snow_ground = Some(false);
        let (clear, claims) = draw(&f);
        f.snow_ground = Some(true);
        let (snow, winter) = draw(&f);
        assert_eq!(claims, winter);
        assert_eq!(claims.iter().filter(|&&c| c).count(), 8);
        assert_eq!(clear.footing_heights, vec![0.; 12]);
        assert_eq!(snow.footing_heights, clear.footing_heights);
        assert_eq!(clear.solid.positions, snow.solid.positions);
        assert_eq!(clear.solid.indices, snow.solid.indices);
        let floor = clear
            .solid
            .uvs
            .iter()
            .enumerate()
            .filter(|(_, uv)| uv[0] > 66000. && uv[0] < 67000.)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        assert_eq!(floor.len(), 32);
        assert!(floor.into_iter().all(|i| clear.solid.positions[i][1] == 0.
            && snow.solid.colors[i][2] > clear.solid.colors[i][2]));
        f.tiles[1].source.tile_index = 35;
        let (partial, claims) = draw(&f);
        assert_eq!(claims.iter().filter(|&&c| c).count(), 4);
        assert_eq!(partial.footing_heights, vec![0.; 12]);
    }
}
