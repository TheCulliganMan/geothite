//! Survey ladders and recessed daylight exits at their native walking height.
use std::sync::OnceLock;

use bevy::math::Quat;

use super::*;
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::ATLAS_LIGHT_UV;

/// Complete native ladders sometimes share a drawing on both ends. Match
/// active warp coordinates in player squares against the 8px source grid.
pub(super) fn flight(map: &str, tile: &VisualTile, origin: [i32; 2]) -> Form {
    let x = i64::from(origin[0]) + i64::from(tile.column);
    let y = i64::from(origin[1]) + i64::from(tile.row);
    let at = |column: i64, row: i64| x == column * 2 && y == row * 2;
    let source = &tile.source;
    match (map, source.tileset_id.as_ref(), source.metatile_id) {
        ("MnR01Cave1F", "cave", 0x07) if at(21, 9) => Form::CaveShaft,
        ("MnVoyageursIce1F", "ice_path", 0x03) if at(35, 9) => Form::IceShaft,
        ("MnSuperiorIceCave1F", "ice_path", 0x03) if at(25, 5) => Form::IceShaft,
        // The foreman replaces solid rock with this ladder. Both exits
        // from the crosscut climb, to the public mine and to Haulage.
        ("MnR09Cave1F", "cave", 0x07) if at(25, 9) => Form::MineShaft,
        ("MnR10Cave1F", "cave", 0x0b) if at(29, 23) => Form::MineShaft,
        ("MnR10CaveB1F", "cave", 0x07) if at(11, 25) => Form::MineLadder,
        ("MnIronDrillApproach", "cave", 0x07) if at(7, 29) || at(19, 5) => Form::MineLadder,
        (_, "ice_path", _) => Form::IceHatch,
        (_, _, 0x0b | 0x15 | 0x1f) => Form::CaveShaft,
        _ => Form::CaveHatch,
    }
}

pub(in crate::mesh) fn beam(
    out: &mut SurfaceMeshData,
    a: Vec3,
    b: Vec3,
    width: f32,
    depth: f32,
    color: [f32; 4],
) {
    let axis = (b - a).normalize();
    let u = if axis.y.abs() > 0.9 {
        Vec3::X
    } else {
        axis.cross(Vec3::Y).normalize()
    };
    let v = axis.cross(u).normalize();
    let ring = [
        [-0.5, -0.25],
        [-0.25, -0.5],
        [0.25, -0.5],
        [0.5, -0.25],
        [0.5, 0.25],
        [0.25, 0.5],
        [-0.25, 0.5],
        [-0.5, 0.25],
    ];
    let point = |center: Vec3, i: usize| center + u * ring[i][0] * width + v * ring[i][1] * depth;
    for i in 0..8 {
        let j = (i + 1) % 8;
        let p = [point(a, i), point(a, j), point(b, j), point(b, i)];
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        let shade = 0.84 + 0.16 * normal.dot(Vec3::new(-0.4, 0.7, 0.6)).max(0.);
        append_solid_quad(
            out,
            p.map(|p| p.to_array()),
            normal.to_array(),
            [color[0] * shade, color[1] * shade, color[2] * shade, 1.],
        );
        for (normal, p) in [
            (-axis, [a, point(a, j), point(a, i)]),
            (axis, [b, point(b, i), point(b, j)]),
        ] {
            let first = out.positions.len() as u32;
            out.positions.extend(p.map(|p| p.to_array()));
            out.normals.extend([normal.to_array(); 3]);
            out.uvs.extend([[0.; 2]; 3]);
            out.colors
                .extend([[color[0] * 0.68, color[1] * 0.68, color[2] * 0.68, color[3]]; 3]);
            out.indices.extend([first, first + 1, first + 2]);
        }
    }
}

fn model(name: &str) -> Option<&'static pieces::Piece> {
    static LANDINGS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    LANDINGS
        .get_or_init(|| pieces::read(include_model!("models/northstar_geology/flights.glb"), 154_000))
        .as_ref()?
        .get(name)
}

fn frame(g: &GridGeometry, p: &Placement, datum: f32) -> (Vec3, Vec3) {
    let (w, _, n, _) = g.bounds(p.column, p.row);
    (
        Vec3::new(w + g.tile_width, datum, n + g.tile_height),
        Vec3::new(g.tile_width, g.tile_height, g.tile_height) / SOURCE_TILE_HEIGHT,
    )
}

pub(super) fn rails(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    dark: bool,
    datum: f32,
) {
    let name = match p.form {
        Form::MineLadder => "IronRise",
        Form::MineShaft => "IronDrop",
        Form::IceHatch => "IceRise",
        Form::IceShaft => "IceDrop",
        Form::CaveHatch => "TimberRise",
        Form::CaveShaft => "TimberDrop",
        _ => return,
    };
    mount(mesh, g, p, dark, datum, name);
}

/// On an upward flight the stay plates land on the uprights and the
/// top rung meets a lit sill. Recessed shafts retain their open well.
pub(in crate::mesh) fn landing(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    cells: &[&VisualTile],
) {
    let name = match p.form {
        Form::MineLadder => "IronHead",
        Form::IceHatch => "IceHead",
        Form::CaveHatch => "TimberHead",
        _ => return,
    };
    let source = &cells[p.row * g.width + p.column].source;
    let datum = if matches!(p.form, Form::MineLadder) {
        0.
    } else {
        crate::cave::cave_shape(source)
            .map(|shape| shape.surface_height(g.tile_height))
            .unwrap_or(0.)
    };
    let start = mesh.solid.positions.len();
    mount(mesh, g, p, source.tileset_id.as_ref() == "dark_cave", datum, name);
    let range = start..mesh.solid.positions.len();
    if !range.is_empty() {
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.coverage_fade_ranges.push(range.clone());
        mesh.depth_coverage_solid_ranges.push(range);
    }
}

fn mount(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    dark: bool,
    datum: f32,
    name: &str,
) {
    let Some(rail) = model(name) else { return };
    let (root, scale) = frame(g, p, datum);
    rail.append_finished(&mut mesh.solid, root, scale, Quat::IDENTITY, |local, normal, paint, lit, finish| {
        let height = local.y / scale.y;
        let shade = (1. + height.min(0.) / 14.).clamp(0.12, 1.);
        let light = 0.77 + normal.y * 0.17 + normal.z * 0.18;
        let timber = if dark { Vec3::new(0.68, 0.73, 0.81) } else { Vec3::ONE };
        let tag = if lit.max_element() > 0. { ATLAS_LIGHT_UV } else { finish };
        (paint * timber * (light * shade), tag)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn northstar_ladders_follow_both_ends_and_the_foreman_gate() {
        use super::super::tests as fixtures;
        use std::mem;

        let grid = fixtures::grid(4, 4);
        for (map, x, y, expected) in [
            ("MnR01Cave1F", 21, 9, Form::CaveShaft),
            ("MnDriftlessLampGallery", 17, 25, Form::CaveHatch),
            ("MnVoyageursIce1F", 35, 9, Form::IceShaft),
            ("MnVoyageursIceB1F", 5, 3, Form::IceHatch),
            ("MnR09Cave1F", 25, 9, Form::MineShaft),
            ("MnR09Cave1F", 5, 17, Form::CaveHatch),
            ("MnIronDrillApproach", 7, 29, Form::MineLadder),
            ("MnIronDrillApproach", 19, 5, Form::MineLadder),
        ] {
            let origin = [2 * x - 2, 2 * y - 2];
            let (sheet, floor, block, flight) = if map.starts_with("MnVoyageursIce") {
                ("ice_path", 0x19, 0x03, [0x0a, 0x0b, 0x1a, 0x1b])
            } else {
                ("cave", 0x16, 0x07, [0x2a, 0x2b, 0x3a, 0x3b])
            };
            let mut tiles = fixtures::tiles(4, 4, sheet);
            for tile in &mut tiles {
                tile.source.metatile_id = block;
                tile.source.tile_index = floor;
            }
            for (index, glyph) in [10, 11, 14, 15].into_iter().zip(flight) {
                tiles[index].source.tile_index = glyph;
            }
            let cells: Vec<_> = tiles.iter().collect();
            let placements = resolve_at(map, &cells, &grid, None, origin);
            assert_eq!(placements.len(), 1, "{map}");
            let p = &placements[0];
            assert_eq!(
                mem::discriminant(&p.form),
                mem::discriminant(&expected),
                "{map}"
            );
            let mut mesh = TerrainMeshData::default();
            super::super::append(&mut mesh, &grid, p, &cells, origin);
            let points = &mesh.solid.positions;
            assert_eq!(points.iter().any(|p| p[1] < -12.), p.cuts_foundation());
            assert_eq!(points.iter().any(|p| p[1] > 26.), !p.cuts_foundation());
            if matches!(expected, Form::MineShaft) {
                for tile in &mut tiles {
                    tile.source.metatile_id = 0x2d;
                    tile.source.tile_index = 0x26;
                }
                let closed: Vec<_> = tiles.iter().collect();
                assert!(resolve_at(map, &closed, &grid, None, origin).is_empty());
            }
        }
    }

    #[test]
    fn beveled_ladder_beams_have_closed_caps_and_outward_faces() {
        for (a, b) in [
            (Vec3::new(3.2, 0.14, 9.), Vec3::new(3.2, 26.86, 2.)),
            (Vec3::new(3.2, 2.5, 8.5), Vec3::new(12.8, 2.5, 8.5)),
        ] {
            let mut mesh = SurfaceMeshData::default();
            beam(&mut mesh, a, b, 1.1, 1.4, [0.4, 0.3, 0.2, 1.]);
            assert_eq!(mesh.indices.len(), 96);
            let center = (a + b) * 0.5;
            for triangle in mesh.indices.chunks_exact(3) {
                let p = [triangle[0], triangle[1], triangle[2]]
                    .map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let geometric = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
                let authored = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                assert!(geometric.dot(authored) > 0.999);
                assert!(authored.dot((p[0] + p[1] + p[2]) / 3. - center) > 0.);
            }
        }
    }
}

/// Downward rails disappear into a lined shaft; only the grab handles rise
/// above the lip. The gameplay support and warp remain at the source datum.
pub(super) fn append_shaft(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    cells: &[&VisualTile],
    datum: f32,
    origin: [i32; 2],
) {
    let (w, _, n, _) = g.bounds(p.column, p.row);
    let e = w + 2. * g.tile_width;
    let s = n + 2. * g.tile_height;
    let u = g.tile_height / SOURCE_TILE_HEIGHT;
    let ice = cells[p.row * g.width + p.column].source.tileset_id.as_ref() == "ice_path";
    // A chipped eight-sided opening follows the source hole rather than
    // exposing a perfect rectangular floor-cell cutout.
    let contour = [
        (3.2, 2.0),
        (8.0, 1.7),
        (13.0, 2.3),
        (14.1, 8.0),
        (12.6, 14.0),
        (7.8, 14.4),
        (2.4, 13.0),
        (1.7, 7.5),
    ];
    let inner: [[f32; 2]; 8] = contour.map(|(x, z)| [w + x * u, n + z * u]);
    let outer = [
        [w, n],
        [w + 8. * u, n],
        [e, n],
        [e, n + 8. * u],
        [e, s],
        [w + 8. * u, s],
        [w, s],
        [w, n + 8. * u],
    ];
    let edge = datum - 0.75 * u;
    let (rim, lip) = if ice {
        ([0.39, 0.51, 0.54, 1.], [0.14, 0.31, 0.37, 1.])
    } else {
        ([0.402, 0.402, 0.402, 1.], [0.22, 0.22, 0.22, 1.])
    };
    for i in 0..8 {
        let j = (i + 1) % 8;
        let q = [
            [outer[i][0], datum, outer[i][1]],
            [inner[i][0], edge, inner[i][1]],
            [inner[j][0], edge, inner[j][1]],
            [outer[j][0], datum, outer[j][1]],
        ];
        let v = q.map(Vec3::from_array);
        let normal = (v[1] - v[0]).cross(v[2] - v[0]).normalize();
        let uv = q.map(|point| {
            let mut uv = cave_cliff::floor_uv(Vec3::from_array(point), g, origin, ice);
            if !ice {
                uv[1] += 2_600_000.;
            }
            uv
        });
        append_quad_colors(
            &mut mesh.solid,
            q,
            normal.to_array(),
            uv,
            [rim, lip, lip, rim],
        );
    }
    let lining_start = mesh.solid.positions.len();
    let depth = datum - 13. * u;
    // Close the unseen bottom with a fan, keeping the entire shaft below
    // authored support. No cap or foundation crosses the opening at datum.
    for i in 0..8 {
        let j = (i + 1) % 8;
        let a = inner[i];
        let b = inner[j];
        let first = mesh.solid.positions.len() as u32;
        mesh.solid.positions.extend([
            [w + 8. * u, depth, n + 8. * u],
            [b[0], depth, b[1]],
            [a[0], depth, a[1]],
        ]);
        mesh.solid.normals.extend([[0., 1., 0.]; 3]);
        mesh.solid.colors.extend([[0.009, 0.011, 0.016, 1.]; 3]);
        mesh.solid.uvs.extend([[0.; 2]; 3]);
        mesh.solid.indices.extend([first, first + 1, first + 2]);
        for k in 0..4 {
            let top = edge + (depth - edge) * k as f32 / 4.;
            let bottom = edge + (depth - edge) * (k + 1) as f32 / 4.;
            let q = [
                [a[0], top, a[1]],
                [a[0], bottom, a[1]],
                [b[0], bottom, b[1]],
                [b[0], top, b[1]],
            ];
            let v = q.map(Vec3::from_array);
            let normal = (v[1] - v[0]).cross(v[2] - v[0]).normalize();
            let shade = |k: usize| {
                let gain = (1. - k as f32 / 4.).powi(2);
                [
                    0.018 + 0.30 * gain,
                    0.021 + 0.29 * gain,
                    0.028 + 0.27 * gain,
                    1.,
                ]
            };
            append_quad_colors(
                &mut mesh.solid,
                q,
                normal.to_array(),
                [[0.; 2]; 4],
                [shade(k), shade(k + 1), shade(k + 1), shade(k)],
            );
        }
    }
    for i in lining_start..mesh.solid.positions.len() {
        let mut uv =
            cave_cliff::stone_uv(Vec3::from_array(mesh.solid.positions[i]), g, origin, ice);
        if !ice {
            uv[1] += 2_000_000.;
        }
        mesh.solid.uvs[i] = uv;
    }
    let dark = cells[p.row * g.width + p.column].source.tileset_id.as_ref() == "dark_cave";
    rails(mesh, g, p, dark, datum);
}

/// A stone mouth at the authored outdoor walk-off, with a recessed sky-facing
/// reveal. Its arch stays within the source footprint and leaves the approach open.
pub(in crate::mesh) fn stonework(name: &str) -> Option<&'static pieces::Piece> {
    static CUT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    CUT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_geology/adits.glb"), 20_000)
    })
    .as_ref()?
    .get(name)
}

fn landing(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    root: Vec3,
    scale: Vec3,
    turn: Quat,
    origin: [i32; 2],
) {
    for name in ["CutBank", "Footstones", "HurricaneLights"] {
        let Some(piece) = stonework(name) else { continue };
        piece.append_finished(
            &mut mesh.solid,
            root,
            scale,
            turn,
            |local, normal, paint, lit, finish| {
                let mut uv = finish;
                if lit.max_element() > 0. {
                    uv = ATLAS_LIGHT_UV;
                } else if name == "CutBank" {
                    uv = cave_cliff::stone_uv(root + turn * local, g, origin, false);
                    uv[1] += 2_600_000.;
                }
                let exposure = 0.77 + normal.y * 0.24 + normal.z * 0.17 - normal.x * 0.12;
                (paint * exposure, uv)
            },
        );
    }
}

pub(super) fn append_portal(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    p: &Placement,
    cells: &[&VisualTile],
    origin: [i32; 2],
) {
    let (w, _, n, _) = g.bounds(p.column, p.row);
    let e = w + 2. * g.tile_width;
    let s = n + 2. * g.tile_height;
    let u = g.tile_height / SOURCE_TILE_HEIGHT;
    let southbound = p.height == 4;
    let datum = mesh
        .footing_heights
        .get(p.row * g.width + p.column)
        .copied()
        .unwrap_or(crate::cave::CAVE_SHELF_HEIGHT * u);
    new_bark::cave_finish::append(
        &mut mesh.solid,
        [[w, datum, n], [w, datum, s], [e, datum, s], [e, datum, n]],
        [0., 1., 0.],
        &cells[p.ground].source,
        g,
        origin,
    );
    let (mut root, mut scale) = frame(g, p, datum);
    let mut turn = Quat::IDENTITY;
    if southbound {
        root.z = s;
        turn = Quat::from_rotation_y(std::f32::consts::PI);
        landing(mesh, g, root, scale, turn, origin);
        scale *= Vec3::new(1.255, 1.07, 1.37);
    }
    // The inner arch, daylight and distant spruce line occupy distinct
    // depth planes. Preserve the portal aperture on the shell and lining.
    for (name, band) in [
        ("VaultStone", 2_600_000.),
        ("VaultLining", 2_800_000.),
        ("Daybreak", 2_200_000.),
        ("DistantRim", 2_200_000.),
    ] {
        let Some(piece) = model(name) else { continue };
        piece.append(&mut mesh.solid, root, scale, turn, |local, normal, paint, _| {
            let at = root + turn * local;
            let mut uv = cave_cliff::stone_uv(at, g, origin, false);
            uv[1] += band;
            let height = (local.y / (21.5 * scale.y)).clamp(0., 1.);
            let color = match name {
                "VaultLining" => {
                    let edge = ((local.z / scale.z + 7.65) / 10.).clamp(0., 1.);
                    paint * (0.91 + edge * 0.78)
                }
                "Daybreak" => Vec3::new(0.86, 0.75, 0.50)
                    .lerp(Vec3::new(0.43, 0.72, 0.91), height),
                "DistantRim" => paint * (0.33 + height * 0.25),
                _ => paint * (0.93 + 0.19 * normal.y + 0.21 * normal.z),
            };
            (color, uv)
        });
    }
}

#[cfg(test)]
mod portal_tests {
    use super::*;

    #[test]
    fn outdoor_exit_is_an_open_arch_with_authored_floor_and_no_new_support() {
        let g = super::super::tests::grid(4, 4);
        let mut tiles = super::super::tests::tiles(4, 4, "cave");
        for tile in &mut tiles {
            tile.source.metatile_id = 0x02;
            tile.source.tile_index = 0x16;
        }
        for i in [10, 11, 14, 15] {
            tiles[i].source.metatile_id = 0x24;
            tiles[i].source.tile_index = 0x01;
        }
        let cells = tiles.iter().collect::<Vec<_>>();
        let placements = resolve("UnionCave1F", &cells, &g, None);
        let p = placements
            .iter()
            .find(|p| matches!(p.form, Form::CavePortal))
            .unwrap();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![6.; 16],
            ..Default::default()
        };
        super::super::append(&mut mesh, &g, p, &cells, [0, 0]);
        assert_eq!(mesh.footing_heights, vec![6.; 16]);
        assert!(!p.cuts_foundation());
        let categories = mesh
            .solid
            .uvs
            .iter()
            .map(|uv| (uv[1] / 100000.).round() as u32)
            .collect::<std::collections::BTreeSet<_>>();
        assert!(
            categories.contains(&32) && categories.contains(&34),
            "portal shell and lining must expose the forward body aperture"
        );
        assert!(
            categories.contains(&28),
            "sky opening keeps its source light role"
        );
        assert!(mesh.solid.positions.iter().all(|p| p[0] >= 16.
            && p[0] <= 32.
            && p[2] >= 16.
            && p[2] <= 32.
            && p[1] >= 6.));
        // The source approach has no vertical surface blocking its center.
        assert!(!mesh.solid.positions.chunks_exact(4).any(|face| {
            face.iter().all(|p| p[2] >= 24. && p[1] > 6. && p[1] < 20.)
                && face.iter().any(|p| p[0] < 24.)
                && face.iter().any(|p| p[0] > 24.)
        }));
        tiles[10].source.tile_index = 0xff;
        assert!(
            !resolve("UnionCave1F", &tiles.iter().collect::<Vec<_>>(), &g, None)
                .iter()
                .any(|p| matches!(p.form, Form::CavePortal))
        );
    }
}
