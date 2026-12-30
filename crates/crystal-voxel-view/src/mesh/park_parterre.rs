//! Route Four's southern rose beds, bronze divider and garden ironwork.
//! Preserve their mixed movement quadrants; only complete, authenticated
//! WALL quadrants receive raised border geometry. Their FLOOR quadrants
//! remain native support planes with matching dressed limestone.
use super::{PARK, boxy, flat, park_ashlar, park_source, snow};
use crate::mesh::housewares;
use crate::model_storage::{include_model, pieces};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData};
use bevy::prelude::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Bed,
    Walk,
    Curb,
    RoseRail,
}
#[derive(Clone, Copy, Debug)]
struct Drawing {
    id: u16,
    glyphs: [u16; 16],
    walls: u8,
}
const DRAWINGS: [Drawing; 7] = [
    Drawing {
        id: 0x6d,
        glyphs: [
            3, 1, 3, 1, 0x58, 0x58, 0x58, 0x58, 3, 1, 0, 0x16, 0x58, 0x58, 6, 0,
        ],
        walls: 0b0111,
    },
    Drawing {
        id: 0x6e,
        glyphs: [
            3, 1, 0, 0x16, 0x58, 0x58, 6, 0, 3, 1, 0, 0x16, 0x58, 0x58, 6, 0,
        ],
        walls: 0b0101,
    },
    Drawing {
        id: 0x6f,
        glyphs: [
            3, 1, 3, 1, 0x58, 0x58, 0x58, 0x58, 0, 0x16, 3, 1, 6, 0, 0x58, 0x58,
        ],
        walls: 0b1011,
    },
    Drawing {
        id: 0x70,
        glyphs: [
            0, 0x16, 3, 1, 6, 0, 0x58, 0x58, 0, 0x16, 0, 0x16, 6, 0, 6, 0,
        ],
        walls: 0b0010,
    },
    Drawing {
        id: 0x71,
        glyphs: [
            3, 1, 0, 0x16, 0x58, 0x58, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0,
        ],
        walls: 0b0001,
    },
    Drawing {
        id: 0x72,
        glyphs: [
            3, 1, 3, 1, 0x58, 0x58, 0x58, 0x58, 0, 0x16, 0, 0x16, 6, 0, 6, 0,
        ],
        walls: 0b0011,
    },
    // The west picnic lawn and the east pond use the same drawing.
    // Other occurrences now have FLOOR after the park paths were opened.
    Drawing {
        id: 0x14,
        glyphs: [5, 0x1b, 1, 1, 5, 0x43, 1, 1, 5, 0x43, 1, 1, 5, 0x53, 1, 1],
        walls: 0b0101,
    },
];
fn expected(p: IVec2) -> Option<&'static Drawing> {
    let id = match (p.x.div_euclid(4), p.y.div_euclid(4)) {
        (15, 14) | (17, 14) | (15, 15) => 0x6d,
        (16, 14) => 0x6f,
        (18, 14) => 0x72,
        (16, 15) => 0x70,
        (17, 15) => 0x71,
        (15, 16) => 0x6e,
        (2, 13 | 14) | (17, 13) => 0x14,
        _ => return None,
    };
    DRAWINGS.iter().find(|d| d.id == id)
}
fn role(p: IVec2) -> Option<Role> {
    if p.x.rem_euclid(2) != 0 || p.y.rem_euclid(2) != 0 {
        return None;
    }
    let d = expected(p)?;
    let quadrant = (p.y.rem_euclid(4) / 2) * 2 + p.x.rem_euclid(4) / 2;
    let wall = d.walls & (1 << quadrant) != 0;
    if d.id == 0x14 {
        wall.then_some(if p.x == 8 { Role::RoseRail } else { Role::Curb })
    } else {
        Some(if wall { Role::Bed } else { Role::Walk })
    }
}
fn matches_source(p: IVec2, s: &VisualTileSource) -> bool {
    let Some(d) = expected(p) else {
        return false;
    };
    let (x, z) = (p.x.rem_euclid(4) as usize, p.y.rem_euclid(4) as usize);
    park_source(s)
        && s.metatile_id == d.id
        && s.subtile_column == x as u8
        && s.subtile_row == z as u8
        && s.tile_index == d.glyphs[z * 4 + x]
}

#[derive(Clone, Copy)]
struct Plot {
    ids: [usize; 4],
    role: Role,
    base: f32,
}
fn plots(
    park: &HashMap<IVec2, usize>,
    cells: &[&VisualTile],
    mesh: &TerrainMeshData,
    claimed: &[bool],
    reserved: &[bool],
) -> HashMap<IVec2, Plot> {
    let mut result = HashMap::new();
    for (&p, &_) in park {
        let Some(role) = role(p) else {
            continue;
        };
        let mut ids = [0; 4];
        let complete = (0..4).all(|j| {
            let q = p + IVec2::new(j as i32 % 2, j as i32 / 2);
            let Some(&i) = park.get(&q) else {
                return false;
            };
            ids[j] = i;
            matches_source(q, &cells[i].source)
                && !claimed[i]
                && !reserved[i]
                && mesh.authored_cells[i].is_none()
        });
        if !complete {
            continue;
        }
        let base = mesh.footing_heights[ids[0]];
        if !base.is_finite()
            || ids
                .iter()
                .any(|&i| (mesh.footing_heights[i] - base).abs() > 0.001)
        {
            continue;
        }
        result.insert(p, Plot { ids, role, base });
    }
    result
}
// Standard world-registered native floor pigment roles. No bitmap facade
// or cliff rock exaggeration on real walkways / planted ground.
fn tag(
    mesh: &mut SurfaceMeshData,
    first: usize,
    bounds: [f32; 4],
    p: IVec2,
    g: &GridGeometry,
    role: f32,
) {
    for (pos, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = [
            66000. + p.x as f32 + (pos[0] - bounds[0]) / g.tile_width,
            -role * 10000. + p.y as f32 + (pos[2] - bounds[2]) / g.tile_height,
        ];
    }
}
fn low_curb(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    y: f32,
    u: f32,
    exposed: [bool; 4],
    winter: bool,
) {
    let [w, e, n, s] = b;
    let c = if winter {
        [0.73, 0.80, 0.84, 1.]
    } else {
        [0.54, 0.47, 0.35, 1.]
    };
    let side = if winter {
        [0.55, 0.65, 0.68]
    } else {
        [0.31, 0.26, 0.18]
    };
    // Real chamfered limestone edging. Only exposed sides have stones;
    // contiguous adjoining beds share soil and never acquire internal rails.
    for (show, x, z, horizontal) in [
        (exposed[0], w, n, true),
        (exposed[2], w, s - 0.18 * u, true),
        (
            exposed[3],
            w,
            n + if exposed[0] { 0.18 * u } else { 0. },
            false,
        ),
        (
            exposed[1],
            e - 0.18 * u,
            n + if exposed[0] { 0.18 * u } else { 0. },
            false,
        ),
    ] {
        if !show {
            continue;
        }
        let length = if horizontal {
            e - w
        } else {
            s - z - if exposed[2] { 0.18 * u } else { 0. }
        };
        let pieces = (length / u * 1.6).ceil().max(1.) as i32;
        for j in 0..pieces {
            let a = length * j as f32 / pieces as f32;
            let d = length * (j + 1) as f32 / pieces as f32;
            let gap = 0.016 * u;
            let (x0, x1, z0, z1) = if horizontal {
                (x + a + gap, x + d - gap, z, z + 0.18 * u)
            } else {
                (x, x + 0.18 * u, z + a + gap, z + d - gap)
            };
            // A buried backing keeps the actual exposed stone corners sealed.
            boxy(
                mesh,
                [x0, x1, y - 0.015 * u, y + 0.14 * u, z0, z1],
                [side[0], side[1], side[2], 1.],
            );
            let c = [c[0] * (0.98 + 0.02 * (j % 3) as f32), c[1], c[2], 1.];
            boxy(
                mesh,
                [
                    x0 + 0.018 * u,
                    x1 - 0.018 * u,
                    y + 0.14 * u,
                    y + 0.185 * u,
                    z0 + 0.018 * u,
                    z1 - 0.018 * u,
                ],
                c,
            );
        }
    }
}
fn bed(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    p: IVec2,
    base: f32,
    exposed: [bool; 4],
    g: &GridGeometry,
    winter: bool,
) {
    let [w, e, n, s] = b;
    let u = g.tile_width.min(g.tile_height);
    let first = mesh.positions.len();
    let turf = if winter {
        [0.71, 0.80, 0.86, 1.]
    } else {
        [0.23, 0.37, 0.13, 1.]
    };
    flat(mesh, b, base, turf);
    tag(mesh, first, b, p, g, 9.);
    // Pull back only at exposed boundaries, with continuation across
    // actual adjoining WALL cells. Build entirely inside blocked bounds.
    let [top, right, bottom, left] = exposed;
    let inset = |v| if v { 0.07 * u } else { 0. };
    let soil = [
        w + inset(left),
        e - inset(right),
        n + inset(top),
        s - inset(bottom),
    ];
    let first = mesh.positions.len();
    let color = if winter {
        [0.78, 0.86, 0.90, 1.]
    } else {
        [0.22, 0.15, 0.10, 1.]
    };
    flat(mesh, soil, base + 0.065 * u, color);
    tag(mesh, first, b, p, g, 6.);
    // Edging may be low but has actual relief / wood-free mineral geometry.
    low_curb(mesh, soil, base, u, exposed, winter);
    let long_z = (!top || !bottom) && right && left;
    let c = Vec3::new((w + e) * 0.5, base + 0.065 * u, (n + s) * 0.5);
    let axis = if long_z { Vec3::Z } else { Vec3::X };
    let cross = if long_z { Vec3::X } else { Vec3::Z };
    let palettes = [
        [0.62, 0.075, 0.13, 1.],
        [0.49, 0.043, 0.09, 1.],
        [0.75, 0.22, 0.22, 1.],
        [0.86, 0.61, 0.43, 1.],
    ];
    let seed = (p.x.wrapping_mul(23) ^ p.y.wrapping_mul(71)).rem_euclid(19) as usize;
    for i in 0..2 {
        let along = if i == 0 { -0.39 } else { 0.39 };
        let across = if (seed + i) % 2 == 0 { -0.12 } else { 0.12 };
        let root = c + axis * (along * u) + cross * (across * u);
        let turn = seed as f32 * 1.137 + i as f32 * 2.1;
        if winter {
            crate::understory::append_native_perennial(
                mesh,
                root,
                Vec3::new(u * 0.48, u * 0.39, u * 0.48),
                turn,
                true,
            );
        } else {
            let first = mesh.positions.len();
            let color = palettes[if (seed + i) % 7 == 0 {
                3
            } else {
                (seed + i) % 3
            }];
            super::super::minnesota_gardens::perennial(mesh, root, u * 0.68, turn, color);
            crate::flower::mark_sway(mesh, first, root.y);
        }
    }
}
fn curb(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    p: IVec2,
    base: f32,
    exposed: [bool; 4],
    g: &GridGeometry,
    winter: bool,
) {
    let [w, e, n, s] = b;
    let u = g.tile_width.min(g.tile_height);
    let first = mesh.positions.len();
    flat(
        mesh,
        b,
        base,
        if winter {
            [0.73, 0.81, 0.86, 1.]
        } else {
            [0.23, 0.38, 0.14, 1.]
        },
    );
    tag(mesh, first, b, p, g, 9.);
    // The source is a narrow vertical gold ornament next to genuine floor.
    // A restrained limestone footing and low bronze divider preserve its
    // visible identity without a towering fence or a giant printed strip.
    let center = (w + e) * 0.5;
    let ns = n + if exposed[0] { 0.06 * u } else { 0. };
    let ss = s - if exposed[2] { 0.06 * u } else { 0. };
    boxy(
        mesh,
        [
            center - 0.28 * u,
            center + 0.28 * u,
            base,
            base + 0.12 * u,
            ns,
            ss,
        ],
        if winter {
            [0.70, 0.78, 0.82, 1.]
        } else {
            [0.53, 0.48, 0.37, 1.]
        },
    );
    let bronze = if winter {
        [0.63, 0.72, 0.78, 1.]
    } else {
        [0.37, 0.27, 0.13, 1.]
    };
    boxy(
        mesh,
        [
            center - 0.075 * u,
            center + 0.075 * u,
            base + 0.12 * u,
            base + 0.34 * u,
            ns,
            ss,
        ],
        bronze,
    );
    for z in [ns + 0.13 * u, ss - 0.13 * u] {
        boxy(
            mesh,
            [
                center - 0.12 * u,
                center + 0.12 * u,
                base + 0.08 * u,
                base + 0.41 * u,
                z - 0.10 * u,
                z + 0.10 * u,
            ],
            bronze,
        );
    }
}

fn rose_rail(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    p: IVec2,
    base: f32,
    grid: &GridGeometry,
    winter: bool,
) {
    static KIT: OnceLock<pieces::Collection> = OnceLock::new();
    let parts = KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/rosewalk.glb"), 8_000)
            .expect("the park fence must contain its ironwork and snow cap")
    });
    let first = mesh.positions.len();
    let grass = if winter { [0.73, 0.81, 0.86, 1.] } else { [0.23, 0.38, 0.14, 1.] };
    flat(mesh, b, base, grass);
    tag(mesh, first, b, p, grid, 9.);
    let center = Vec3::new((b[0] + b[1]) * 0.5, base, (b[2] + b[3]) * 0.5);
    let scale = housewares::unit(grid);
    housewares::place(mesh, &parts["Petal"], center, scale, Quat::IDENTITY, false);
    if winter {
        housewares::place(mesh, &parts["PetalSnow"], center, scale, Quat::IDENTITY, false);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    park: &HashMap<IVec2, usize>,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    let plots = plots(park, cells, mesh, claimed, reserved);
    let mut ordered = plots.keys().copied().collect::<Vec<_>>();
    ordered.sort_by_key(|p| (p.y, p.x));
    for p in ordered {
        let plot = plots[&p];
        let i = plot.ids[0];
        let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
        let bounds = [w, w + 2. * g.tile_width, n, n + 2. * g.tile_height];
        let exposed = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X].map(|off| {
            let q = p + 2 * off;
            if let Some(other) = plots.get(&q) {
                return other.role != plot.role || (other.base - plot.base).abs() > 0.001;
            }
            // If the next known same-role quad is outside this retained
            // view, its shared edge is not a newly exposed planting border.
            park.contains_key(&q) || role(q) != Some(plot.role)
        });
        let winter = snow(frame, PARK, p);
        let label = match plot.role {
            Role::Bed => {
                bed(&mut mesh.solid, bounds, p, plot.base, exposed, g, winter);
                "northstar/rose-strip-bed"
            }
            Role::RoseRail => {
                rose_rail(&mut mesh.solid, bounds, p, plot.base, g, winter);
                "northstar/rose-walk-fence"
            }
            Role::Curb => {
                curb(&mut mesh.solid, bounds, p, plot.base, exposed, g, winter);
                "northstar/rose-strip-curb"
            }
            Role::Walk => {
                // Preserve native movement support, even for floor with a
                // hidden item. Subdivide into original source paver cells.
                for j in 0..4 {
                    let id = plot.ids[j];
                    let q = p + IVec2::new(j as i32 % 2, j as i32 / 2);
                    let b: [f32; 4] = g.bounds(id % g.width, id / g.width).into();
                    let first = mesh.solid.positions.len();
                    park_ashlar(&mut mesh.solid, b, q, winter);
                    for v in &mut mesh.solid.positions[first..] {
                        v[1] += plot.base;
                    }
                    tag(&mut mesh.solid, first, b, q, g, 8.);
                }
                "northstar/rose-strip-walk"
            }
        };
        for id in plot.ids {
            claimed[id] = true;
            mesh.authored_cells[id] = Some(label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{Handle, UVec2, Vec2};
    use crystal_render_api::VisualTileSource;
    fn fixture() -> (
        VisualWorldFrame,
        GridGeometry,
        TerrainMeshData,
        HashMap<IVec2, usize>,
    ) {
        let origin = IVec2::new(60, 52);
        let mut tiles = Vec::new();
        let mut index = HashMap::new();
        for z in 0..16u32 {
            for x in 0..16u32 {
                let p = origin + IVec2::new(x as i32, z as i32);
                let (col, row) = (p.x.rem_euclid(4) as u8, p.y.rem_euclid(4) as u8);
                let source = expected(p)
                    .map(|d| VisualTileSource {
                        tileset_id: "mn_river_park".into(),
                        metatile_id: d.id,
                        subtile_column: col,
                        subtile_row: row,
                        tile_index: d.glyphs[row as usize * 4 + col as usize],
                    })
                    .unwrap_or_else(|| VisualTileSource {
                        tileset_id: "park".into(),
                        metatile_id: 0,
                        subtile_column: col,
                        subtile_row: row,
                        tile_index: 0,
                    });
                index.insert(p, tiles.len());
                tiles.push(VisualTile {
                    column: x,
                    row: z,
                    source,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                });
            }
        }
        let frame = VisualWorldFrame {
            map_id: PARK.into(),
            grid_origin: origin,
            grid_size: UVec2::new(16, 16),
            tile_size: Vec2::splat(8.),
            tiles,
            snow_ground: Some(false),
            ..Default::default()
        };
        let g = GridGeometry {
            width: 16,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mesh = TerrainMeshData {
            footing_heights: vec![1.25; 256],
            authored_cells: vec![None; 256],
            ..Default::default()
        };
        (frame, g, mesh, index)
    }
    #[test]
    fn south_native_rose_and_gold_source_quadrants_are_exact_and_mixed() {
        let (frame, g, mut mesh, index) = fixture();
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut claims = vec![false; 256];
        let reserved = vec![false; 256];
        let original = mesh.footing_heights.clone();
        let p = plots(&index, &cells, &mesh, &claims, &reserved);
        assert_eq!(p.values().filter(|v| v.role == Role::Bed).count(), 18);
        assert_eq!(p.values().filter(|v| v.role == Role::Walk).count(), 14);
        assert_eq!(p.values().filter(|v| v.role == Role::Curb).count(), 2);
        // Different tiles can carry identical legacy pixels. These old
        // rail placements have actual FLOOR in the current route; preserve.
        for y in [52, 54, 56, 58] {
            assert_eq!(role(IVec2::new(8, y)), Some(Role::RoseRail));
            assert_eq!(role(IVec2::new(10, y)), None);
        }
        assert_eq!(role(IVec2::new(68, 44)), None);
        assert_eq!(role(IVec2::new(68, 48)), None);
        assert_eq!(role(IVec2::new(44, 52)), None);
        append(
            &mut mesh,
            &frame,
            &cells,
            &g,
            &index,
            &mut claims,
            &reserved,
        );
        assert_eq!(claims.iter().filter(|&&v| v).count(), 136);
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|&&c| c == Some("northstar/rose-strip-bed"))
                .count(),
            72
        );
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|&&c| c == Some("northstar/rose-strip-walk"))
                .count(),
            56
        );
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|&&c| c == Some("northstar/rose-strip-curb"))
                .count(),
            8
        );
        assert_eq!(mesh.footing_heights, original);
        // Hidden item at native (31,33) remains an actual unobstructed
        // walking quadrant (source quad 62,66), not a modelled planter.
        assert_eq!(p[&IVec2::new(62, 66)].role, Role::Walk);
    }
    #[test]
    fn rose_group_rejects_partial_wrong_source_or_conflicting_model() {
        let (mut frame, _, mut mesh, index) = fixture();
        let p = IVec2::new(60, 56);
        let corrupt = index[&(p + IVec2::new(0, 1))];
        frame.tiles[corrupt].source.tile_index = 0x53;
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut claims = vec![false; 256];
        let reserved = vec![false; 256];
        assert!(!plots(&index, &cells, &mesh, &claims, &reserved).contains_key(&p));
        let q = IVec2::new(62, 56);
        claims[index[&(q + IVec2::ONE)]] = true;
        assert!(!plots(&index, &cells, &mesh, &claims, &reserved).contains_key(&q));
        let r = IVec2::new(60, 58);
        mesh.authored_cells[index[&r]] = Some("existing tree");
        assert!(!plots(&index, &cells, &mesh, &claims, &reserved).contains_key(&r));
        let mut source = frame.tiles[index[&p]].source.clone();
        source.tile_index ^= 0x100;
        assert!(!matches_source(p, &source));
        assert!(!matches_source(
            IVec2::new(44, 56),
            &frame.tiles[index[&p]].source
        ));
    }
    #[test]
    fn low_rose_bed_and_gold_curb_never_leave_original_blocked_cell() {
        let (_, g, _, _) = fixture();
        for winter in [false, true] {
            let b = [0., 16., 0., 16.];
            let mut mesh = SurfaceMeshData::default();
            bed(
                &mut mesh,
                b,
                IVec2::new(60, 56),
                1.25,
                [true; 4],
                &g,
                winter,
            );
            assert!(!mesh.indices.is_empty());
            assert!(mesh.positions.iter().all(|p| p[0] >= -0.001
                && p[0] <= 16.001
                && p[2] >= -0.001
                && p[2] <= 16.001
                && p[1] <= 8.5));
            let full = mesh.indices.len();
            let mut joined = SurfaceMeshData::default();
            bed(
                &mut joined,
                b,
                IVec2::new(60, 56),
                1.25,
                [false; 4],
                &g,
                winter,
            );
            assert!(
                joined.indices.len() < full,
                "adjacent soil must not draw doubled internal stone fences"
            );
            let mut trim = SurfaceMeshData::default();
            curb(
                &mut trim,
                b,
                IVec2::new(68, 52),
                1.25,
                [true; 4],
                &g,
                winter,
            );
            assert!(trim.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 16.
                && p[2] >= 0.
                && p[2] <= 16.
                && p[1] <= 1.25 + 3.3));
        }
    }
}
