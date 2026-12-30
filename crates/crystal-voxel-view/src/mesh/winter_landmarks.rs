//! Whole-lot landmarks on the Minnesota routes and in the northern cities.
//! Reserve the real drawing before tree grouping. All seasonal components
//! share a single terrace anchor and one obstruction silhouette.

use bevy::math::{IVec2, Quat, Vec2, Vec3};
use crystal_core::northstar::winter_scenery;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::housewares::{self, Suite};
use super::rigid_buildings::Building;
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad, mark_authored_rect,
};

struct Part {
    kit: Suite,
    body: &'static str,
    summer: Option<&'static str>,
    snow: &'static str,
    offset: [f32; 3],
}

impl Part {
    fn nodes(&self, winter: bool) -> impl Iterator<Item = &'static str> {
        let seasonal = if winter { Some(self.snow) } else { self.summer };
        std::iter::once(self.body).chain(seasonal)
    }
}

struct Site {
    map: &'static str,
    start: IVec2,
    size: IVec2,
    door_x: f32,
    label: &'static str,
    parts: &'static [Part],
}

const SITES: &[Site] = &[
    Site {
        map: "MnR01C00R00",
        start: IVec2::new(88, 8),
        size: IVec2::new(12, 16),
        door_x: 8.,
        label: "northstar/nelson-barn-silo",
        parts: &[Part {
            kit: Suite::Nelson,
            body: "Barn",
            summer: None,
            snow: "BarnSnow",
            offset: [0.; 3],
        }],
    },
    Site {
        map: "MnR02C00R00",
        start: IVec2::new(100, 60),
        size: IVec2::new(12, 8),
        door_x: -8.,
        label: "northstar/prairie-tool-shed",
        parts: &[Part {
            kit: Suite::Toolhouse,
            body: "ToolShed",
            summer: Some("Planters"),
            snow: "ToolShedSnow",
            // Authenticated GLB depth is -30.472..+33.261 on a 64px
            // plot. Recenter all three parts 1.5px north together;
            // preserve the doorway x, shape, native lot and warp.
            offset: [0., 0., -1.5],
        }],
    },
    Site {
        map: "MnBrainerd",
        start: IVec2::new(108, 64),
        size: IVec2::new(8, 12),
        door_x: 0.,
        label: "northstar/brainerd-water-tower",
        parts: &[Part {
            kit: Suite::Waterworks,
            body: "WaterTower",
            summer: Some("Border"),
            snow: "WaterTowerSnow",
            offset: [0.; 3],
        }],
    },
    Site {
        map: "MnBemidji",
        start: IVec2::new(32, 60),
        size: IVec2::new(16, 12),
        door_x: 0.,
        label: "northstar/bemidji-logging-exhibit",
        parts: &[
            Part {
                kit: Suite::Timberfolk,
                body: "Monument",
                summer: None,
                snow: "MonumentSnow",
                offset: [0.; 3],
            },
            Part {
                kit: Suite::Logsled,
                body: "Sled",
                summer: None,
                snow: "SledSnow",
                offset: [-27.5, 4.5, -1.5],
            },
        ],
    },
];

impl Site {
    fn ready(&self, winter: bool) -> bool {
        self.parts.iter().all(|part| part.nodes(winter).all(|name| part.kit.has(name)))
    }

    fn install(&self, mesh: &mut SurfaceMeshData, center: Vec3, unit: Vec3, winter: bool) {
        for part in self.parts {
            let root = center + Vec3::from_array(part.offset) * unit;
            for name in part.nodes(winter) {
                part.kit.attach(mesh, name, root, unit, Quat::IDENTITY);
            }
        }
    }

    fn lot(
        &self,
        frame: &VisualWorldFrame,
        cells: &[&VisualTile],
        grid: &GridGeometry,
    ) -> Option<Lot> {
        let local = |t: &VisualTile| {
            frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
        };
        let tile = cells.iter().find(|t| {
            frame.scenery_map_at(t.column, t.row) == self.map && local(t) == self.start
        })?;
        let lot = Lot {
            west: tile.column as usize,
            north: tile.row as usize,
            width: self.size.x as usize,
            depth: self.size.y as usize,
            winter: crate::minnesota::frame_snow_cover(
                frame, self.map, (self.start + self.size / 2).as_vec2().to_array(),
            ) >= 0.5,
        };
        if lot.west + lot.width > grid.width || lot.north + lot.depth > grid.height {
            return None;
        }
        for (j, i) in lot.indices(grid.width).enumerate() {
            let t = cells[i];
            let p = self.start + IVec2::new((j % lot.width) as i32, (j / lot.width) as i32);
            let s = &t.source;
            if frame.scenery_map_at(t.column, t.row) != self.map || local(t) != p
                || !winter_scenery::outdoor_landmark(
                    self.map, &s.tileset_id, p.x, p.y, s.metatile_id,
                    s.subtile_row as usize, s.subtile_column as usize, s.tile_index,
                )
            {
                return None;
            }
        }
        self.ready(lot.winter).then_some(lot)
    }
}

#[derive(Clone, Copy)]
struct Lot {
    west: usize,
    north: usize,
    width: usize,
    depth: usize,
    winter: bool,
}

impl Lot {
    fn indices(self, stride: usize) -> impl Iterator<Item = usize> {
        (self.north..self.north + self.depth).flat_map(move |row| {
            let start = row * stride + self.west;
            start..start + self.width
        })
    }
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) {
    for site in SITES {
        let Some(lot) = site.lot(frame, cells, grid) else { continue };
        if lot.indices(grid.width).all(|i| !reserved[i]) {
            for i in lot.indices(grid.width) {
                reserved[i] = true;
            }
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    for site in SITES {
        let Some(lot) = site.lot(frame, cells, grid) else { continue };
        let height = |i: usize| mesh.footing_heights.get(i).copied().unwrap_or_default();
        let base = height(lot.north * grid.width + lot.west);
        if lot.indices(grid.width).any(|i| {
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
                || (height(i) - base).abs() > 0.001
        }) {
            continue;
        }
        let (x, _, z, _) = grid.bounds(lot.west, lot.north);
        let center = Vec3::new(
            x + lot.width as f32 * grid.tile_width * 0.5, base,
            z + lot.depth as f32 * grid.tile_height * 0.5,
        );
        let unit = housewares::unit(grid);
        let ground = if lot.winter { [0.78, 0.86, 0.9, 1.] } else { [0.65, 0.51, 0.31, 1.] };
        for i in lot.indices(grid.width) {
            let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
            append_solid_quad(&mut mesh.solid,
                [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
                Vec3::Y.to_array(), ground);
            claimed[i] = true;
        }
        let start = mesh.solid.positions.len();
        site.install(&mut mesh.solid, center, unit, lot.winter);
        let range = start..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.depth_coverage_solid_ranges.push(range.clone());
        mesh.rigid_buildings.push(Building {
            vertices: range,
            doorway: Vec2::new(
                center.x + site.door_x * unit.x,
                z + (lot.depth as f32 - 0.5) * grid.tile_height,
            ),
        });
        mark_authored_rect(mesh, grid, [lot.west, lot.north, lot.width, lot.depth], site.label);
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{SITES, Suite, SurfaceMeshData};
    use bevy::math::Quat;

    #[test]
    fn tool_shed_planters_leave_the_warp_and_step_open() {
        let shop = SITES.iter().find(|s| s.map == "MnR02C00R00").expect("route 2 store");
        let front = (shop.start.y + shop.size.y) / 2 - 1;
        let door = (shop.start.x + shop.size.x / 2) as f32 * 8. + shop.door_x;
        assert_eq!((door, front), (52.5 * 16., 33));
        let mut fixtures = SurfaceMeshData::default();
        assert!(Suite::Toolhouse.attach(
            &mut fixtures, "Planters", Vec3::ZERO, Vec3::ONE, Quat::IDENTITY,
        ));
        assert!(!fixtures.positions.is_empty());
        assert!(fixtures.positions.iter().all(|p| (p[0] - shop.door_x).abs() >= 8.));
    }

    #[test]
    fn winter_overlays_retain_the_complete_base_model_inside_each_plot() {
        for site in SITES {
            assert!(site.ready(false), "missing summer pieces at {}", site.map);
            assert!(site.ready(true), "missing pieces at {}", site.map);
            let mut clear = SurfaceMeshData::default();
            let mut snow = SurfaceMeshData::default();
            site.install(&mut clear, Vec3::ZERO, Vec3::ONE, false);
            site.install(&mut snow, Vec3::ZERO, Vec3::ONE, true);
            assert!(clear.positions.len() > 500);
            assert!(snow.positions.len() > 500);
            assert_ne!(snow.positions, clear.positions);
            assert_eq!(snow.positions.len(), snow.normals.len());
            assert_eq!(snow.colors.len(), snow.positions.len());
            let half = site.size.as_vec2() * 4.;
            for (season, mesh) in [("clear", &clear), ("snow", &snow)] {
                assert!(mesh.positions.iter().all(|[x, _, z]| x.abs() <= half.x && z.abs() <= half.y), "{} {season}: escaped source plot", site.map);
            }
            assert!(snow.positions.iter().any(|p| p[1] > 43.));
        }
    }
}
