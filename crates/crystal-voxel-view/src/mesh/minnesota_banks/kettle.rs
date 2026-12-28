//! Jointed basalt on the rock dividing the two streams at Devil's Kettle.
//! The existing terrain supplies the closed backing and all actor support.

use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};
use std::sync::OnceLock;

use crate::mesh::{self, Direction, GridGeometry, SurfaceMeshData, TerrainMeshData, new_bark};
use crate::minnesota;
use crate::profile::CellShape;

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    for (index, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        let (x, z) = (index % grid.width, index / grid.width);
        let custom = minnesota::kettle_divider(s);
        if (s.metatile_id != 0x0a && !custom)
            || s.subtile_column != 0
            || s.subtile_row != 0
            || !matches!(s.tileset_id.as_ref(), "johto" | "mn_north_shore")
            || x == 0
            || x + 4 >= grid.width
            || z + 4 > grid.height
        {
            continue;
        }
        // Require the whole unclaimed drawing. The valley walls and
        // river divider are the same rock with different exposure.
        if !(0..4).all(|row| {
            let start = index + row * grid.width;
            (0..4).all(|column| {
                let i = start + column;
                let rock = &cells[i].source;
                rock.tileset_id == s.tileset_id
                    && rock.metatile_id == s.metatile_id
                    && rock.subtile_column as usize == column
                    && rock.subtile_row as usize == row
                    && (!custom || minnesota::kettle_divider(rock))
                    && !cells[i].priority
                    && mesh.authored_cells[i].is_none()
            })
        }) {
            continue;
        }
        let (west, _, north, _) = grid.bounds(x, z);
        let course = (frame.grid_origin.y + z as i32) as f32;
        let scale = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height);
        let origin = Vec3::new(west, 0., north);
        let local=frame.scenery_grid_origin_at(tile.column,tile.row)+bevy::prelude::IVec2::new(tile.column as i32,tile.row as i32);
        let snowy=minnesota::frame_snow_cover(frame,"MnDevilsKettle",[local.x as f32,local.y as f32])>0.45;
        let divider = (0..4).all(|row| {
            let start = index + row * grid.width;
            shapes[start - 1] == CellShape::Water && shapes[start + 4] == CellShape::Water
        });
        if !divider && !custom {
            let center = origin + Vec3::new(2., 0., 2.) * scale;
            for direction in Direction::ALL {
                let (dx, dz) = direction.offset();
                let (nx, nz) = (
                    (x + 2).checked_add_signed(3 * dx),
                    (z + 2).checked_add_signed(3 * dz),
                );
                let (Some(nx), Some(nz)) = (nx, nz) else {
                    continue;
                };
                if nx >= grid.width || nz >= grid.height {
                    continue;
                }
                let neighbor = &cells[nz * grid.width + nx].source;
                if !matches!(
                    new_bark::ground_material(neighbor),
                    Some(new_bark::GroundMaterial::Lawn | new_bark::GroundMaterial::Path)
                ) {
                    continue;
                }
                let seed = new_bark::meadow_noise(
                    (frame.grid_origin.x as f32 + nx as f32) * 0.63,
                    (frame.grid_origin.y as f32 + nz as f32) * 0.53,
                ) + 0.5;
                let out = Vec3::new(dx as f32, 0., dz as f32);
                let start=mesh.solid.positions.len();
                talus(&mut mesh.solid, center, out, scale, seed);
                if snowy {snow_finish(&mut mesh.solid,start,false); }
            }
            continue;
        }
        // The detached tip loses its southeast quadrant to the current.
        // Stagger the wider upper joints across the ridge rather than
        // stamping four matching columns on every metatile.
        // Only the two fully blocked core courses accept the original
        // sculpted jointed basalt. The taper and detached tip have partial
        // water collision and retain the native shaped rock formation.
        if custom
            && matches!(s.metatile_id, 0x89 | 0x8a)
            && (0..4)
                .all(|dz| (0..4).all(|dx| shapes[index + dz * grid.width + dx] != CellShape::Water))
        {
            static BASALT: OnceLock<crate::interior_models::Model> = OnceLock::new();
            let basalt = BASALT.get_or_init(|| {
                crate::interior_models::Model::parse(crate::model_storage::include_model!(
                    "models/northstar_furnishings/devils_kettle_jointed_basalt.mesh.json"
                ))
                .expect("original Devil's Kettle basalt")
            });
            let (_, east, _, south) = grid.bounds(x + 3, z + 3);
            let start = mesh.solid.positions.len();
            basalt.append_fitted(
                &mut mesh.solid,
                [
                    west + 0.04 * scale.x,
                    east - 0.04 * scale.x,
                    north + 0.04 * scale.z,
                    south - 0.04 * scale.z,
                ],
                0.,
                2.7 * scale.y,
            );
            mesh.solid
                .cutaway_ranges
                .push(start..mesh.solid.positions.len());
            if snowy {snow_finish(&mut mesh.solid,start,true); }
            continue;
        }
        let tip = s.metatile_id == 0x8c;
        let drop = match s.metatile_id {
            0x8b => 0.71,
            0x8c => 0.44,
            _ => 1.,
        };
        let crown = [
            (1.46, 1.59, 1.45, 1.57, 2.78),
            (3.06, 1.22, 0.92, 1.21, 2.09),
            (2.48, 2.84, 1.49, 1.14, 1.85),
            (0.79, 3.16, 0.76, 0.79, 1.36),
        ];
        let toe = [
            (1.08, 1.19, 1.06, 1.16, 2.9),
            (2.58, 0.83, 1.31, 0.82, 1.81),
            (0.89, 2.73, 0.87, 1.22, 1.65),
            (1.54, 3.31, 0.42, 0.55, 0.84),
        ];
        for (i, (x, z, w, d, h)) in (if tip { toe } else { crown }).into_iter().enumerate() {
            let grain = new_bark::meadow_noise(course * 0.76, i as f32 * 1.33) + 0.5;
            let center = origin + Vec3::new(x, 0., z) * scale;
            let size = Vec3::new(w, drop * (h + grain * 0.54), d) * scale;
            let start=mesh.solid.positions.len();
            rock(&mut mesh.solid, center, size, grain, true);
            if snowy {snow_finish(&mut mesh.solid,start,true); }
        }
    }
}

// Reuse the same physical facet pigment on the real talus and basalt
// sculptures added after the ground finish. No extra mesh or cap height.
fn snow_finish(mesh:&mut SurfaceMeshData,start:usize,wet:bool) {
    for i in start..mesh.positions.len() {
        mesh.colors[i]=crate::mesh::outdoor_stone::kettle_winter_color(Vec3::from_array(mesh.positions[i]),Vec3::from_array(mesh.normals[i]),wet);
    }
}

// Isolated scree clusters sit back inside the cliff. The surrounding
// mineral remains visible between the rock fans and through their gaps.
fn talus(mesh: &mut SurfaceMeshData, center: Vec3, out: Vec3, scale: Vec3, seed: f32) {
    let along = Vec3::Y.cross(out);
    let offset = seed * 1.17 - 0.81;
    for (x, w, d, h) in [
        (offset, 0.51 + seed * 0.56, 0.61, 0.47 + seed * 0.46),
        (offset + 0.89, 0.42, 0.34, 0.31 + seed * 0.29),
    ] {
        let point = center + (along * x + out * (1.99 - d)) * scale;
        let size = (along.abs() * w + out.abs() * d + Vec3::Y * h) * scale;
        rock(mesh, point, size, (seed + d).fract(), false);
    }
}

// A flared, irregular foot and a small tilted crown. Wet basalt shows
// a broken mineral seam halfway up, dry talus has just one sloping face.
fn rock(mesh: &mut SurfaceMeshData, center: Vec3, size: Vec3, seed: f32, wet: bool) {
    let (shadow, mineral, light) = if wet {
        (
            [0.026, 0.038, 0.053, 1.],
            [0.094, 0.128, 0.16, 1.],
            [0.24, 0.31, 0.34, 1.],
        )
    } else {
        (
            [0.12, 0.084, 0.04, 1.],
            [0.31, 0.224, 0.13, 1.],
            [0.56, 0.41, 0.25, 1.],
        )
    };
    let turn = seed * 4.7;
    let ring = |radius: f32, rise: f32| {
        std::array::from_fn::<_, 6, _>(|i| {
            let (sin, cos) = (turn + std::f32::consts::TAU * i as f32 / 6.).sin_cos();
            let r = radius * (0.89 + 0.11 * (turn + i as f32 * 2.9).sin());
            let lean = (1. - radius) * (seed - 0.5);
            let x = cos * r + lean;
            let z = sin * r - lean * 0.54;
            let y = rise + (x * 0.28 + z * (0.4 - seed * 0.68)) * rise;
            center + size * Vec3::new(x, y, z)
        })
    };
    let mut low = ring(1., -0.13);
    for (radius, rise, dark, bright) in [
        (0.82, 0.47, shadow, mineral),
        (0.79, 0.52, mineral, light),
        (
            0.24 + seed * 0.29,
            1.,
            if wet { mineral } else { shadow },
            light,
        ),
    ] {
        if !wet && rise < 1. {
            continue;
        }
        let high = ring(radius, rise);
        for i in 0..6 {
            let j = (i + 1) % 6;
            let p = [low[i], high[i], high[j], low[j]];
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
            mesh::append_quad_colors(
                mesh,
                p.map(|v| v.to_array()),
                n.to_array(),
                [[0.; 2]; 4],
                [dark, bright, bright, dark],
            );
        }
        low = high;
    }
    for face in [[0, 5, 4, 3], [0, 3, 2, 1]] {
        let p = face.map(|i| low[i]);
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        mesh::append_quad_colors(
            mesh,
            p.map(|v| v.to_array()),
            n.to_array(),
            [[0.; 2]; 4],
            [light, mineral, mineral, light],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{SurfaceMeshData, Vec3, talus};

    #[test]
    fn authored_basalt_matches_the_full_core_rock_bounds() {
        let m = crate::interior_models::Model::parse(crate::model_storage::include_model!(
            "models/northstar_furnishings/devils_kettle_jointed_basalt.mesh.json"
        ))
        .expect("authored basalt");
        let mut mesh = SurfaceMeshData::default();
        m.append_fitted(&mut mesh, [0.2, 31.8, 0.2, 31.8], 0., 21.6);
        assert!(mesh.indices.len() > 4000);
        assert!(
            mesh.positions
                .iter()
                .all(|p| p.iter().all(|v| v.is_finite())
                    && (0.199..=31.801).contains(&p[0])
                    && (0.199..=31.801).contains(&p[2])
                    && (-0.001..=21.601).contains(&p[1]))
        );
    }

    #[test]
    fn cliff_chips_stay_within_the_blocked_plot() {
        for side in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
            for grain in [0., 0.24, 0.76, 1.] {
                let mut mesh = SurfaceMeshData::default();
                talus(&mut mesh, Vec3::ZERO, side, Vec3::ONE, grain);
                assert!((1..=84).contains(&mesh.positions.len()));
                assert!(
                    mesh.positions
                        .iter()
                        .all(|[x, y, z]| x.abs() < 2. && z.abs() < 2. && y.abs() < 1.2)
                );
                for triangle in mesh.indices.as_chunks::<3>().0 {
                    let [a, b, c] = triangle.map(|i| Vec3::from_array(mesh.positions[i as usize]));
                    let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                    assert!((b - a).cross(c - a).dot(normal) > 0.);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn original_kettle_basalt_and_talus_get_snow_only_on_exposed_facets() {
    let p=Vec3::new(20.,12.,10.);
    let top=crate::mesh::outdoor_stone::kettle_winter_color(p,Vec3::Y,false);
    let face=crate::mesh::outdoor_stone::kettle_winter_color(p,Vec3::X,false);
    let wet=crate::mesh::outdoor_stone::kettle_winter_color(p,Vec3::X,true);
    assert!(top[0]>face[0]+0.30&&face[0]>wet[0]&&top[2]>top[0]);
    let mut mesh=SurfaceMeshData::default();talus(&mut mesh,Vec3::ZERO,Vec3::X,Vec3::ONE,0.76);
    let old=mesh.clone();snow_finish(&mut mesh,0,false);
    assert_eq!(mesh.positions,old.positions);assert_eq!(mesh.normals,old.normals);assert_eq!(mesh.indices,old.indices);
    assert_ne!(mesh.colors,old.colors);
}
