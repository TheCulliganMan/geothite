//! Street models for the two original Winona landmark drawings. Keep the
//! doors, bounds, snow and reveal anchors in the native 8-pixel grid.
use bevy::math::{Vec2, Vec3};

use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::{GridGeometry, TerrainMeshData, mark_authored_rect, northstar};

const HOME: &str = "northstar/winona-home";
const STATION: &str = "northstar/field-station";

fn parts(home: bool, snow: bool) -> impl Iterator<Item = Prop> {
    let (suite, main, cap, garden) = if home {
        (Suite::Sunporch, "Home", "HomeSnow", "HomeBloom")
    } else {
        (Suite::Labhouse, "FieldStation", "FieldStationSnow", "FieldStationBloom")
    };
    let instruments = (!home).then(|| [
        Prop::new(Suite::Optics, "CliffScope", [55.2, 36.192, -32.]).turned(-1.89, 0.947),
        Prop::new(Suite::Outfitter, "boots", [10.316, 6.168, -4.988]).turned(-0.09, 0.697),
        Prop::new(Suite::Outfitter, "boots", [18.691, 6.168, -4.329]).turned(0.131, 0.489),
    ]);
    [main, if snow { cap } else { garden }]
        .into_iter()
        .map(move |node| Prop::new(suite, node, [0.; 3]))
        .chain(instruments.into_iter().flatten())
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    paintings: &mut northstar::Paintings,
    label: &'static str,
    rect: [usize; 4],
    door: usize,
) -> bool {
    let [left, top, w, h] = rect;
    let address = match (label, w, h, door) {
        (HOME, 8, 8, 3) => [15., 15.],
        (STATION, 12, 8, 5) => [37., 39.],
        _ => return false,
    };
    let snow = crate::minnesota::snow_at(mesh.snow_ground, "MnWinona", address) >= 0.5;
    let home = label == HOME;
    if !parts(home, snow).all(|part| part.ready()) {
        return false;
    }
    let (west, _, _, _) = g.bounds(left, top);
    let (x, _, z, south) = g.bounds(left + door, top + h - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let anchor = Vec3::new(west, 0., south);
    for part in parts(home, snow) {
        part.install(&mut mesh.solid, anchor, housewares::unit(g));
    }
    if home && snow {
        housewares::flue(mesh, anchor, housewares::unit(g), Vec2::new(x, z), [33.2, 45.541, 44.603]);
    }
    mesh.coverage_fade_ranges.push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    if home {
        let tile = address.map(|cell| cell as i32 / 2);
        super::yards::lawn(mesh, g, rect, ("MnWinona", tile, door), snow);
    } else {
        super::plinth(mesh, g, rect);
    }
    mark_authored_rect(mesh, g, rect, label);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_house_only_owns_its_native_lot_and_entry_in_both_seasons() {
        let g = GridGeometry {
            width: 20,
            height: 20,
            tile_width: 0.5,
            tile_height: 0.5,
            origin_x: -5.,
            origin_z: -5.,
        };
        for snow in [false, true] {
            let mut mesh = TerrainMeshData::default();
            mesh.snow_ground = Some(snow);
            mesh.authored_cells = vec![None; 400];
            let mut paintings = northstar::Paintings::default();
            assert!(!append(&mut mesh, &g, &mut paintings, HOME, [4, 4, 8, 8], 5));
            assert!(mesh.solid.positions.is_empty());
            assert!(append(&mut mesh, &g, &mut paintings, HOME, [4, 4, 8, 8], 3));
            let (x, _, z, _) = g.bounds(7, 11);
            let (west, _, north, _) = g.bounds(4, 4);
            let (_, east, _, south) = g.bounds(11, 11);
            assert_eq!(
                mesh.authored_cells
                    .iter()
                    .filter(|&&v| v == Some("northstar/winona-home"))
                    .count(),
                64
            );
            assert_eq!(mesh.rigid_buildings.len(), 1);
            assert_eq!(mesh.coverage_fade_ranges, mesh.solid.cutaway_ranges);
            assert_eq!(mesh.coverage_fade_ranges, mesh.depth_coverage_solid_ranges);
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(x, z));
            let range = mesh.rigid_buildings[0].vertices.clone();
            assert!(
                mesh.solid.positions[range]
                    .iter()
                    .all(|p| p[0] >= west - 1e-5
                        && p[0] <= east + 1e-5
                        && p[2] >= north - 1e-5
                        && p[2] <= south + 1e-5)
            );
        }
    }
}
