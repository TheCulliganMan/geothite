//! Duluth’s North Bell berth and haunted manor. Each lot keeps its
//! gameplay doorway and the native waterfront, garden paths and dock.
use crate::mesh::housewares::{self, Prop, Suite};

use super::*;

const OWNER: &str = "MnDuluth";

#[derive(Clone, Copy)]
struct Site {
    at: [i32; 2],
    span: [usize; 2],
    door: usize,
    ship: bool,
}
const SITES: &[Site] = &[
    Site {
        at: [30, 78],
        span: [30, 8],
        door: 3,
        ship: true,
    },
    Site {
        at: [78, 22],
        span: [14, 8],
        door: 5,
        ship: false,
    },
];
fn source(site: Site, x: usize, y: usize) -> u16 {
    if y / 4 == site.span[1] / 2 - 1 && x / 4 == site.door / 2 {
        0x1a
    } else {
        5
    }
}
fn glyph(id: u16, x: usize, y: usize) -> u16 {
    let cells = if id == 0x1a {
        [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58]
    } else {
        [30, 31, 30, 31, 19, 21, 19, 21, 19, 21, 19, 21, 62, 63, 62, 63]
    };
    cells[(y % 4) * 4 + x % 4]
}

fn matches(site: Site, s: &VisualTileSource, x: usize, y: usize) -> bool {
    let id = source(site, x, y);
    let bank = s.tileset_id.as_ref();
    s.metatile_id == id
        && (matches!(bank, "mn_duluth_expanded" | "johto_modern") || id == 0x1a && bank == "johto")
        && s.subtile_column as usize == x % 4
        && s.subtile_row as usize == y % 4
        && s.tile_index == glyph(id, x, y)
}

impl Site {
    /// The assemblies share a southwest origin. The ship's pier is a separate
    /// surface. The three Owletch casts sit on the consoles and garden plinth.
    fn pieces(self, snow: bool) -> impl Iterator<Item = Prop> {
        let architecture: &'static [(Suite, &'static str)] = if self.ship {
            &[
                (Suite::Oreboat, "Shell"),
                (Suite::Deckhouse, "Houses"),
                (Suite::Deckhouse, "Pennant"),
                (Suite::Deckgear, "Unloader"),
                (Suite::Oreboat, "ShellSnow"),
                (Suite::Deckhouse, "HousesSnow"),
                (Suite::Deckgear, "UnloaderSnow"),
            ]
        } else {
            &[
                (Suite::Gables, "Gallery"),
                (Suite::Turret, "Spires"),
                (Suite::Quatrefoil, "Organ"),
                (Suite::Gables, "GallerySnow"),
                (Suite::Turret, "SpiresSnow"),
                (Suite::Quatrefoil, "OrganSnow"),
            ]
        };
        let ledges = [
            ([54.59, 82.81, -8.124], 0.337),
            ([146., 108.123, -13.54], -0.26),
            ([200.614, 8.754, -8.166], -0.414),
        ];
        let carvings = ledges
            .into_iter()
            .filter(move |_| !self.ship)
            .flat_map(move |(at, turn)| {
                ["OwletchFinial", "FinialSnow"]
                    .into_iter()
                    .take(if snow { 2 } else { 1 })
                    .map(move |part| Prop::new(Suite::Finials, part, at).turned(turn, 1.))
            });
        architecture
            .iter()
            .filter(move |(_, part)| snow || !part.ends_with("Snow"))
            .map(|&(kit, part)| Prop::new(kit, part, [0.; 3]))
            .chain(carvings)
    }
}
fn site_plot(
    s: Site,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<[usize; 4]> {
    let tile = cells.iter().find(|tile| {
        frame.scenery_map_at(tile.column, tile.row) == OWNER && {
            let o = frame.scenery_grid_origin_at(tile.column, tile.row);
            [o.x + tile.column as i32, o.y + tile.row as i32] == s.at.map(|v| v * 2)
        }
    })?;
    let (left, top) = (tile.column as usize, tile.row as usize);
    let [w, d] = s.span.map(|n| n * 2);
    if left + w > g.width || top + d > g.height {
        return None;
    }
    let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
    let intact = (0..d).all(|y| {
        (0..w).all(|x| {
            let t = cells[(top + y) * g.width + left + x];
            frame.scenery_map_at(t.column, t.row) == OWNER
                && frame.scenery_grid_origin_at(t.column, t.row) == origin
                && matches(s, &t.source, x, y)
        })
    });
    (intact && s.pieces(true).all(|part| part.ready())).then_some([left, top, w, d])
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    for &s in SITES {
        let Some([left, top, w, d]) = site_plot(s, frame, cells, g) else {
            continue;
        };
        if (0..d).any(|y| (0..w).any(|x| reserved[(top + y) * g.width + left + x])) {
            continue;
        }
        for y in top..top + d {
            reserved[y * g.width + left..y * g.width + left + w].fill(true);
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for &s in SITES {
        let Some([left, top, w, d]) = site_plot(s, frame, cells, g) else {
            continue;
        };
        if (0..d).any(|y| {
            (0..w).any(|x| {
                let i = (top + y) * g.width + left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        }) {
            continue;
        }
        let (west, _, _, _) = g.bounds(left, top);
        let (_, _, _, south) = g.bounds(left + w - 1, top + d - 1);
        let snow =
            crate::minnesota::snow_at(mesh.snow_ground, OWNER, s.at.map(|x| x as f32 * 2.)) >= 0.5;
        // The hull's tapered ends reveal the surrounding native lake, not
        // a land-colored solid foundation. Sample an actual nearby water source.
        let water = s
            .ship
            .then(|| {
                cells.iter().find(|t| {
                    frame.scenery_map_at(t.column, t.row) == OWNER
                        && matches!(
                            (t.source.tileset_id.as_ref(), t.source.metatile_id),
                            ("mn_duluth_expanded" | "johto_modern" | "johto", 0x35)
                                | ("kanto", 0x43)
                        )
                })
            })
            .flatten();
        for y in 0..d {
            for x in 0..w {
                claimed[(top + y) * g.width + left + x] = true;
                let (a, b, n, z) = g.bounds(left + x, top + y);
                if let Some(water) = water {
                    super::super::super::append_top(
                        &mut mesh.animated_textured,
                        [a, b, n, z],
                        CellShape::Water.surface_height(g.tile_height),
                        g.uv(water.column as usize, water.row as usize),
                    );
                } else {
                    let paint = if s.ship {
                        [0.08, 0.29, 0.42, 1.]
                    } else if snow {
                        [0.76, 0.84, 0.88, 1.]
                    } else {
                        [0.33, 0.34, 0.29, 1.]
                    };
                    super::super::super::append_solid_quad(
                        &mut mesh.solid,
                        [[a, 0., n], [a, 0., z], [b, 0., z], [b, 0., n]],
                        Vec3::Y.to_array(),
                        paint,
                    );
                }
            }
        }
        let start = mesh.solid.positions.len();
        let anchor = Vec3::new(west, 0., south);
        let unit = housewares::unit(g);
        for part in s.pieces(snow) {
            part.install(&mut mesh.solid, anchor, unit);
        }
        let range = start..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.depth_coverage_solid_ranges.push(range.clone());
        mesh.rigid_buildings
            .push(crate::mesh::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new(
                    west + (s.door as f32 * 2. + 1.) * g.tile_width,
                    south - g.tile_height * 0.5,
                ),
            });
        crate::mesh::mark_authored_rect(
            mesh,
            g,
            [left, top, w, d],
            if s.ship {
                "duluth-north-bell"
            } else {
                "duluth-haunted-manor"
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests as fixture;

    fn lot(site: Site) -> (VisualWorldFrame, GridGeometry) {
        let [w, d] = site.span.map(|n| n * 2);
        let mut sources = Vec::with_capacity(w * d);
        for y in 0..d {
            for x in 0..w {
                let id = source(site, x, y);
                let mut t = fixture::source_with_tile(
                    id, (x % 4) as u8, (y % 4) as u8, glyph(id, x, y),
                );
                t.tileset_id = "johto_modern".into();
                sources.push(t);
            }
        }
        let mut frame = fixture::frame(w as u32, d as u32, sources);
        frame.map_id = OWNER.into();
        frame.grid_origin = bevy::prelude::IVec2::new(site.at[0] * 2, site.at[1] * 2);
        let grid = GridGeometry {
            width: w,
            height: d,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        (frame, grid)
    }

    fn build(f: &VisualWorldFrame, g: &GridGeometry) -> TerrainMeshData {
        let mut mesh = TerrainMeshData {
            snow_ground: f.snow_ground,
            authored_cells: vec![None; g.width * g.height],
            ..Default::default()
        };
        let mut claimed = vec![false; g.width * g.height];
        append(&mut mesh, f, &f.tiles.iter().collect::<Vec<_>>(), g, &mut claimed);
        assert!(claimed.iter().all(|&v| v));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        mesh
    }

    #[test]
    fn duluth_north_bell_and_manor_bind_only_complete_actual_lots() {
        for &site in SITES {
            let (mut frame, g) = lot(site);
            let mesh = build(&frame, &g);
            let b = &mesh.rigid_buildings[0];
            assert_eq!(b.doorway.x, (site.door as f32 * 2. + 1.) * 8.);
            let p = &mesh.solid.positions[b.vertices.clone()];
            assert!(p.len() > 2000);
            assert!(p.iter().all(|v| v.iter().all(|n| n.is_finite())));
            assert!(p.iter().any(|v| v[1] >= 80.));

            let i = g.width + 1;
            frame.tiles[i].source.tile_index ^= 1;
            let mut reserved = vec![false; frame.tiles.len()];
            reserve(&frame, &frame.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
            assert!(!reserved.contains(&true));
            frame.tiles[i].source.tile_index ^= 1;
            frame.tiles[i].source.subtile_column = 3;
            reserve(&frame, &frame.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
            assert!(!reserved.contains(&true));
        }
    }

    #[test]
    fn manor_snow_preserves_the_entry_and_glowing_windows() {
        let (mut frame, g) = lot(SITES[1]);
        frame.snow_ground = Some(false);
        let summer = build(&frame, &g);
        frame.snow_ground = Some(true);
        let winter = build(&frame, &g);
        let panes = |m: &TerrainMeshData| {
            m.solid.uvs.iter().filter(|uv| uv[0] == 86_743.).count()
        };
        assert!(panes(&summer) > 0);
        assert_eq!(panes(&summer), panes(&winter));
        assert_eq!(summer.rigid_buildings[0].doorway, winter.rigid_buildings[0].doorway);
        assert_eq!(summer.authored_cells, winter.authored_cells);
        assert!(winter.solid.positions.len() > summer.solid.positions.len());
    }
}
