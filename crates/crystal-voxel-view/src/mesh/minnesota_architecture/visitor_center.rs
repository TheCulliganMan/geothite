//! Boundary Visitor Center: one continuous cedar lodge, not tiled storefronts.
//! The four native block courses and paired door are from boundary_landing.
use super::*;

#[path = "visitor_front.rs"]
mod front;

const COURSES: [[u16; 6]; 4] = [
    [0x18, 0x1f, 0x1f, 0x1f, 0x1f, 0x19],
    [0x13, 0x0f, 0x13, 0x0f, 0x13, 0x0f],
    [0x13, 0x0f, 0x13, 0x0f, 0x13, 0x0f],
    [0x1c, 0x1e, 0x1a, 0x1d, 0x1e, 0x11],
];

pub(super) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnR13C00R02" || tile.source.metatile_id != 0x18 {
        return None;
    }
    let left = tile.column as usize;
    let top = tile.row as usize;
    if left + 24 > grid.width || top + 16 > grid.height {
        return None;
    }
    for y in 0..16 {
        for x in 0..24 {
            let source = &cells[(top + y) * grid.width + left + x].source;
            if !matches!(
                source.tileset_id.as_ref(),
                "johto" | "mn_winter_north_shore"
            ) || source.metatile_id != COURSES[y / 4][x / 4]
                || usize::from(source.subtile_row) != y % 4
                || usize::from(source.subtile_column) != x % 4
            {
                return None;
            }
        }
    }
    for x in [10, 12] {
        let at = (top + 14) * grid.width + left + x;
        let glyphs = [0, 1, grid.width, grid.width + 1].map(|i| cells[at + i].source.tile_index);
        if glyphs != [0x37, 0x38, 0x39, 0x3a] {
            return None;
        }
    }
    Some(Facade {
        left,
        top,
        width: 24,
        height: 16,
        roof_rows: 8,
        door: 10,
        double: true,
        west_sign: false,
        style: Civic,
    })
}

fn hall_asset(visitor: bool, snow: bool) -> &'static crate::interior_models::Model {
    use crate::{interior_models::Model, model_storage::include_model};
    use std::sync::OnceLock;
    static VISITOR: OnceLock<Model> = OnceLock::new();
    static VISITOR_SNOW: OnceLock<Model> = OnceLock::new();
    static MUSEUM: OnceLock<Model> = OnceLock::new();
    static MUSEUM_SNOW: OnceLock<Model> = OnceLock::new();
    match (visitor, snow) {
        (true, false) => VISITOR.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/boundary_visitor_center.mesh.json"
            ))
            .expect("original authored visitor center")
        }),
        (true, true) => VISITOR_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/boundary_visitor_center_snow.mesh.json"
            ))
            .expect("original authored snowy visitor center")
        }),
        (false, false) => MUSEUM.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/grand_rapids_logging_museum.mesh.json"
            ))
            .expect("original authored logging museum")
        }),
        (false, true) => MUSEUM_SNOW.get_or_init(|| {
            Model::parse(include_model!(
                "models/northstar_landmarks/grand_rapids_logging_museum_snow.mesh.json"
            ))
            .expect("original authored snowy logging museum")
        }),
    }
}
/// Entire Blender model fits the complete, previously source-verified lot.
/// Native threshold coordinates stay exactly as authored: visitor 12/24,
/// museum 7/16. No additional obstacle or detached facade can be created.
pub(super) fn sculpted_hall(h: &mut Structure<'_>, visitor: bool, snow: bool, w: f32, d: f32) {
    let (u, v) = (h.grid.tile_width, h.grid.tile_height);
    hall_asset(visitor, snow).append_fitted(
        h.surface,
        [
            h.west + 0.10 * u,
            h.west + (w - 0.10) * u,
            h.south - (d - 0.10) * v,
            h.south - 0.10 * v,
        ],
        0.,
        if visitor { 8.2 * v } else { 7.5 * v },
    );
}
#[cfg(test)]
#[test]
fn authored_northern_halls_fit_all_season_native_lots() {
    for visitor in [true, false] {
        let (w, d) = if visitor { (24., 16.) } else { (16., 12.) };
        for snow in [false, true] {
            let mut mesh = crate::mesh::SurfaceMeshData::default();
            hall_asset(visitor, snow).append_fitted(&mut mesh, [0., w, 0., d], 0., 8.);
            assert!(mesh.indices.len() > 30_000);
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite())
                        && (-0.001..=w + 0.001).contains(&p[0])
                        && (-0.001..=8.001).contains(&p[1])
                        && (-0.001..=d + 0.001).contains(&p[2]))
            );
            assert_eq!(mesh.positions.len(), mesh.colors.len());
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let (west, _, _, south) = grid.bounds(site.left, site.top + 15);
    let snowy = crate::minnesota::snow_at(mesh.snow_ground, "MnR13C00R02", [54., 34.]) >= 0.5;
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    sculpted_hall(&mut h, true, snowy, site.width as f32, site.height as f32);
    front::append(&mut h, snowy);
    let (x, _, z, _) = grid.bounds(site.left + 11, site.top + 15);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/boundary-visitor-center",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Handle;

    #[test]
    fn visitor_center_matches_the_whole_facade_and_both_live_doors() {
        let grid = GridGeometry {
            width: 24,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut tiles: Vec<_> = (0..16)
            .flat_map(|y| {
                (0..24).map(move |x| VisualTile {
                    column: x,
                    row: y,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: COURSES[y as usize / 4][x as usize / 4],
                        subtile_column: (x % 4) as u8,
                        subtile_row: (y % 4) as u8,
                        tile_index: if y >= 14 && (10..14).contains(&x) {
                            0x37 + ((y - 14) * 2 + (x - 10) % 2) as u16
                        } else {
                            0
                        },
                    },
                })
            })
            .collect();
        let cells: Vec<_> = tiles.iter().collect();
        let site = locate(&cells, &grid, &tiles[0], "MnR13C00R02").unwrap();
        assert_eq!(
            (site.width, site.height, site.door, site.double),
            (24, 16, 10, true)
        );
        assert!(locate(&cells, &grid, &tiles[0], "MnR13C00R01").is_none());
        tiles[14 * 24 + 12].source.tile_index = 0x1b;
        let cells: Vec<_> = tiles.iter().collect();
        assert!(locate(&cells, &grid, &tiles[0], "MnR13C00R02").is_none());
        tiles[14 * 24 + 12].source.tile_index = 0x37;
        tiles[7 * 24 + 23].source.metatile_id = 0x05;
        let cells: Vec<_> = tiles.iter().collect();
        assert!(locate(&cells, &grid, &tiles[0], "MnR13C00R02").is_none());
    }
}
