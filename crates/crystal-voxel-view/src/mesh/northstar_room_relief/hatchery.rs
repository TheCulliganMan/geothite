//! The Leech hatchery equipment is six complete objects, not dozens of
//! little painted tables. Use the exact already-authenticated native quarter
//! plots, preserving its native visual meanings in dimensional equipment.
use super::*;
use crate::mesh::housewares::Suite;
#[path = "hatchery/aquatic.rs"]
mod aquatic;
const OWNER: &str = "MnWcnLeechLakeHatcheryLab";
#[derive(Clone, Copy)]
struct Equipment {
    at: [usize; 2],
    size: [usize; 2],
    role: u8,
    kind: u8,
}
const EQUIPMENT: &[Equipment] = &[
    Equipment {
        at: [2, 2],
        size: [6, 4],
        role: b'D',
        kind: 0,
    },
    Equipment {
        at: [10, 2],
        size: [4, 2],
        role: b'D',
        kind: 1,
    },
    Equipment {
        at: [14, 4],
        size: [2, 2],
        role: b'D',
        kind: 2,
    },
    Equipment {
        at: [2, 8],
        size: [4, 2],
        role: b'D',
        kind: 0,
    },
    Equipment {
        at: [12, 8],
        size: [4, 2],
        role: b'B',
        kind: 3,
    },
    Equipment {
        at: [2, 10],
        size: [2, 2],
        role: b'D',
        kind: 4,
    },
];

#[derive(Clone, Copy, serde::Deserialize)]
pub(super) enum Display {
    Creel,
    Falls,
    Herbs,
}

/// A domestic or shop display uses the hatchery's glass and live swimmers.
pub(super) fn small_tank(k: &mut Kit<'_>, stock: Display) {
    let scale = crate::mesh::housewares::unit(k.grid);
    let mut display = Model {
        mesh: k.mesh,
        origin: k.origin,
        scale: scale.to_array(),
        width: 32.,
        depth: 32.,
    };
    aquatic::small_display(&mut display, stock);
}

struct Model<'a> {
    mesh: &'a mut TerrainMeshData,
    origin: [f32; 2],
    scale: [f32; 3],
    width: f32,
    depth: f32,
}
impl Model<'_> {
    fn install(&mut self, suite: Suite, part: &str) {
        let center = Vec3::from_array(self.point([self.width * 0.5, 0., self.depth * 0.5]));
        suite.attach(
            &mut self.mesh.solid,
            part,
            center,
            Vec3::from_array(self.scale),
            bevy::prelude::Quat::IDENTITY,
        );
    }

    fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [
            self.origin[0] + x * self.scale[0],
            y * self.scale[1],
            self.origin[1] + z * self.scale[2],
        ]
    }
    fn tank(&mut self) {
        self.install(Suite::Aquarium, if self.width > 70. { "Brood" } else { "Nursery" });
        aquatic::aquarium(self);
    }
    fn incubator(&mut self) {
        self.install(Suite::Incubator, "Incubator");
        aquatic::incubator_lid(self);
    }
}
/// The independent Winona river-survey tank uses the same native freshwater
/// glass, filter, moving Pokémon and fitted substrate recipe. The caller owns
/// the authenticated plot and handles the terrain claim.
pub(in crate::mesh) fn append_survey_tank(mesh: &mut TerrainMeshData, origin: [f32;2], scale: [f32;3]) {
    let first = mesh.solid.positions.len();
    Model { mesh, origin, scale, width: 64., depth: 32. }.tank();
    mesh.solid.cutaway_ranges.push(first..mesh.solid.positions.len());
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    if !plots.iter().any(|p| plans()[p.plan].map == OWNER) {
        return;
    }
    for &slot in EQUIPMENT {
        let [x0, z0] = slot.at;
        let [w, d] = slot.size;
        let mut owned = Vec::with_capacity(w * d);
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                if let Some(&p) = plots.iter().find(|p| {
                    plans()[p.plan].map == OWNER && p.x == x && p.z == z && p.role == slot.role
                }) {
                    owned.push(p);
                }
            }
        }
        if owned.len() != w * d
            || owned.iter().any(|p| {
                p.indices(g.width)
                    .iter()
                    .any(|&i| claimed[i] || mesh.authored_cells[i].is_some())
            })
        {
            continue;
        }
        let first = owned[0];
        let (west, _, north, _) = g.bounds(first.column, first.row);
        // Retain a low floor wafer underneath cutaway equipment.
        for p in &owned {
            let (a, _, n, _) = g.bounds(p.column, p.row);
            let (_, b, _, z) = g.bounds(p.column + 1, p.row + 1);
            append_solid_quad(
                &mut mesh.solid,
                [[a, -0.01, n], [a, -0.01, z], [b, -0.01, z], [b, -0.01, n]],
                [0., 1., 0.],
                [0.15, 0.22, 0.25, 1.],
            );
        }
        let start_s = mesh.solid.positions.len();
        let start_t = mesh.textured.positions.len();
        let mut m = Model {
            mesh,
            origin: [west, north],
            scale: [g.tile_width / 8., g.tile_height / 8., g.tile_height / 8.],
            width: w as f32 * 16.,
            depth: d as f32 * 16.,
        };
        match slot.kind {
            0 => m.tank(),
            1 => m.incubator(),
            2 => m.install(Suite::Limnology, "Control"),
            3 => {
                m.install(Suite::Limnology, "Sonar");
                m.install(Suite::Limnology, "Sounding");
            }
            _ => m.install(Suite::Limnology, "Samples"),
        }
        let sr = start_s..mesh.solid.positions.len();
        let tr = start_t..mesh.textured.positions.len();
        mesh.solid.cutaway_ranges.push(sr.clone());
        mesh.depth_coverage_solid_ranges.push(sr);
        if !tr.is_empty() {
            mesh.textured.cutaway_ranges.push(tr.clone());
            mesh.depth_coverage_textured_ranges.push(tr.clone());
            mesh.cutaway_links.push((start_s, start_t));
        }
        for p in owned {
            for i in p.indices(g.width) {
                claimed[i] = true;
                mesh.authored_cells[i] = Some("northstar/hatchery-equipment");
                mesh.footing_heights[i] = 0.;
            }
        }
    }
}

#[cfg(test)]
#[test]
fn hatchery_equipment_is_complete_native_volume_and_leaves_every_path() {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    let plan = plans().iter().find(|p| p.map == OWNER).unwrap();
    let (w, h) = (plan.width * 2, plan.height * 2);
    let g = GridGeometry {
        width: w,
        height: h,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut tiles = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let (block, _) = plan.cell(x / 2, y / 2).unwrap();
            VisualTile {
                column: x as u32,
                row: y as u32,
                source: VisualTileSource {
                    tileset_id: plan.bank.as_str().into(),
                    metatile_id: block,
                    subtile_column: (x % 4) as u8,
                    subtile_row: (y % 4) as u8,
                    tile_index: 0,
                },
                texture: Default::default(),
                animation_frames: None,
                priority: false,
            }
        })
        .collect::<Vec<_>>();
    let f = VisualWorldFrame {
        map_id: OWNER.into(),
        source_map_size_core_tiles: Some(UVec2::new(plan.width as u32, plan.height as u32)),
        grid_origin: IVec2::ZERO,
        ..Default::default()
    };
    let mut reserved = vec![false; w * h];
    let plots = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    let mut m = TerrainMeshData {
        authored_cells: vec![None; w * h],
        footing_heights: vec![0.; w * h],
        ..Default::default()
    };
    let mut claimed = vec![false; w * h];
    append(&mut m, &g, &plots, &mut claimed);
    let count = EQUIPMENT
        .iter()
        .map(|p| p.size[0] * p.size[1] * 4)
        .sum::<usize>();
    assert_eq!(claimed.iter().filter(|&&v| v).count(), count);
    assert_eq!(m.hatchery_swimmers.len(), 8);
    for swimmer in &m.hatchery_swimmers {
        let s = swimmer.swim;
        let [cx, cy, cz] = s.center;
        let tank = EQUIPMENT
            .iter()
            .filter(|t| t.kind == 0)
            .find(|tank| {
                let (a, _, n, _) = g.bounds(tank.at[0] * 2, tank.at[1] * 2);
                let (_, b, _, z) = g.bounds(
                    (tank.at[0] + tank.size[0]) * 2 - 1,
                    (tank.at[1] + tank.size[1]) * 2 - 1,
                );
                (a..b).contains(&cx) && (n..z).contains(&cz)
            })
            .expect("Pokémon displayed only in an authenticated tank");
        let (a, _, n, _) = g.bounds(tank.at[0] * 2, tank.at[1] * 2);
        let (_, b, _, z) = g.bounds(
            (tank.at[0] + tank.size[0]) * 2 - 1,
            (tank.at[1] + tank.size[1]) * 2 - 1,
        );
        let radius = swimmer
            .mesh
            .positions
            .iter()
            .map(|p| p[0].hypot(p[2]))
            .fold(0., f32::max);
        let max_y = swimmer
            .mesh
            .positions
            .iter()
            .map(|p| p[1].abs())
            .fold(0., f32::max);
        assert!(cx - s.lane[0] - radius >= a + 1.2 && cx + s.lane[0] + radius <= b - 1.2);
        assert!(cz - s.lane[1] - radius >= n + 1.2 && cz + s.lane[1] + radius <= z - 1.2);
        let vertical = max_y + s.bob + 0.075 * radius;
        assert!(cy - vertical > 5.1 && cy + vertical < 15.95);
        assert_eq!(
            crate::hatchery_swimmers::Swim::from_wire(s.wire()).unwrap(),
            s
        );
    }
    assert_eq!(m.solid.cutaway_ranges.len(), EQUIPMENT.len());
    assert!(m.cutaway_links.is_empty());
    assert!(m.scenery.len() >= 11);
    assert!(
        m.scenery
            .iter()
            .all(|s| s.texture.alpha_mode() == bevy::prelude::AlphaMode::Blend)
    );
    assert!(
        m.scenery
            .iter()
            .flat_map(|s| s.mesh.colors.iter())
            .all(|c| c[3] < 0.35)
    );
    assert!(
        m.textured.positions.is_empty(),
        "no pasted Pokémon or monitor sprites"
    );
    assert!(
        m.solid
            .positions
            .iter()
            .all(|p| p.iter().all(|v| v.is_finite()))
    );
    assert!(m.solid.positions.iter().any(|p| p[1] > 21.));
    assert!(claimed.iter().zip(reserved.iter()).all(|(&c, &r)| !c || r));
    assert!(m.footing_heights.iter().all(|v| *v == 0.));
    // Changed quarter invalidates the whole brood tank rather than a
    // partial raised object spilling into an unknown map edition.
    let p = plots.iter().find(|p| p.x == 2 && p.z == 2).unwrap();
    tiles[p.indices(w)[0]].source.metatile_id = u16::MAX;
    let mut reserved = vec![false; w * h];
    let incomplete = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    let mut m = TerrainMeshData {
        authored_cells: vec![None; w * h],
        footing_heights: vec![0.; w * h],
        ..Default::default()
    };
    let mut claimed = vec![false; w * h];
    append(&mut m, &g, &incomplete, &mut claimed);
    assert_eq!(m.solid.cutaway_ranges.len(), EQUIPMENT.len() - 1);
    assert_eq!(m.hatchery_swimmers.len(), 3);
    for z in 4..12 {
        for x in 4..16 {
            assert!(!claimed[z * w + x]);
        }
    }
}
