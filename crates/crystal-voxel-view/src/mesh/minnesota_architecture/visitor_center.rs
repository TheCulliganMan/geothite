//! Boundary Visitor Center: one continuous cedar lodge, not tiled storefronts.
//! The four native block courses and paired door are from boundary_landing.
use super::*;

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

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let (west, _, _, south) = grid.bounds(site.left, site.top + 15);
    let snowy = mesh.snow_ground.unwrap_or(false);
    let roof_color = if snowy { [0.76, 0.86, 0.90] } else { SPRUCE };
    let cedar = [0.59, 0.34, 0.17];
    let stone = [0.42, 0.42, 0.37];
    let glass = [0.13, 0.34, 0.39];
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    // The full envelope remains within the native blocked courses. The two
    // adjacent core doors stay centred at x=10..14.
    h.block([0.35, 23.65], [0., 0.48], [0.48, 15.65], stone);
    h.block([0.48, 23.52], [0.48, 4.65], [1.20, 15.48], cedar);
    for y in [0.65, 1.35, 2.05, 2.75, 3.45, 4.15] {
        h.block([0.46, 23.54], [y, y + 0.07], [1.16, 1.22], TIMBER);
    }
    // Wide opposing gables and continuous wing roof, expressed as real
    // sloped planes rather than extruded rectangular stair steps.
    let (eave, ridge) = (4.78, 7.35);
    h.panel(
        [
            [0.22, eave, 0.65],
            [23.78, eave, 0.65],
            [23.78, ridge, 8.],
            [0.22, ridge, 8.],
        ],
        roof_color,
    );
    h.panel(
        [
            [0.22, ridge, 8.],
            [23.78, ridge, 8.],
            [23.78, eave, 15.78],
            [0.22, eave, 15.78],
        ],
        roof_color,
    );
    for x in [0.48, 23.52] {
        let (front, back) = if x < 12. {
            (15.78, 0.65)
        } else {
            (0.65, 15.78)
        };
        h.panel(
            [
                [x, eave, front],
                [x, eave, back],
                [x, ridge, 8.],
                [x, ridge, 8.],
            ],
            cedar,
        );
    }
    h.block([0.22, 23.78], [4.55, 4.8], [0.59, 0.78], TIMBER);
    h.block([0.22, 23.78], [7.28, 7.48], [7.88, 8.12], TIMBER);
    for x in [2.3, 5.9, 18.1, 21.7] {
        h.block([x - 1.35, x + 1.35], [1.1, 3.95], [1.05, 1.21], TIMBER);
        let lamp = h.surface.positions.len();
        h.block([x - 1.14, x + 1.14], [1.32, 3.75], [0.99, 1.05], glass);
        city_lights::mark_window(h.surface, lamp..h.surface.positions.len(), start, false);
        h.block([x - 0.06, x + 0.06], [1.32, 3.75], [0.95, 1.06], CREAM);
        h.block([x - 1.14, x + 1.14], [2.46, 2.57], [0.95, 1.06], CREAM);
    }
    // Taller central entry porch with a cedar triangle and timber rafters.
    h.block([8.5, 15.5], [0.0, 4.83], [0.18, 1.35], cedar);
    h.panel(
        [
            [8.15, 4.72, 0.12],
            [12., 8.1, 0.12],
            [12., 8.1, 7.8],
            [8.15, 4.72, 7.8],
        ],
        roof_color,
    );
    h.panel(
        [
            [12., 8.1, 0.12],
            [15.85, 4.72, 0.12],
            [15.85, 4.72, 7.8],
            [12., 8.1, 7.8],
        ],
        roof_color,
    );
    h.panel(
        [
            [8.5, 4.72, 0.2],
            [15.5, 4.72, 0.2],
            [12., 7.8, 0.2],
            [12., 7.8, 0.2],
        ],
        cedar,
    );
    h.panel(
        [
            [15.5, 4.72, 7.8],
            [8.5, 4.72, 7.8],
            [12., 7.8, 7.8],
            [12., 7.8, 7.8],
        ],
        cedar,
    );
    for x in [8.55, 15.45] {
        h.block([x - 0.19, x + 0.19], [0.42, 4.74], [0.14, 0.6], TIMBER);
    }
    h.block([9.82, 14.18], [0.42, 3.58], [0.08, 0.24], TIMBER);
    for x in [11., 13.] {
        let lamp = h.surface.positions.len();
        h.block([x - 0.83, x + 0.83], [0.51, 3.39], [0.04, 0.09], glass);
        city_lights::mark_window(h.surface, lamp..h.surface.positions.len(), start, false);
        h.block([x - 0.83, x + 0.83], [1.93, 2.04], [0.02, 0.09], CREAM);
        h.block([x - 0.11, x + 0.11], [1.29, 1.49], [0.01, 0.05], GOLD);
    }
    // Trail/lake crest: dark circular field, gold ring, three original
    // geometric cedar silhouettes, and waterline. No invented copy text.
    for i in 0..24 {
        let p = |j: usize, r: f32| {
            let t = std::f32::consts::TAU * (j as f32 / 24.);
            [12. + r * t.cos(), 5.95 + r * t.sin(), 0.09]
        };
        h.panel([p(i, 0.), p(i, 1.05), p(i + 1, 1.05), p(i + 1, 0.)], SPRUCE);
        h.panel(
            [p(i, 1.04), p(i, 1.20), p(i + 1, 1.20), p(i + 1, 1.04)],
            GOLD,
        );
    }
    for (x, y) in [(11.50, 6.12), (12., 6.42), (12.50, 6.12)] {
        h.panel(
            [
                [x - 0.28, 5.65, 0.06],
                [x + 0.28, 5.65, 0.06],
                [x, y, 0.06],
                [x, y, 0.06],
            ],
            CREAM,
        );
    }
    h.block([11., 13.], [5.35, 5.44], [0.03, 0.09], GOLD);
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
