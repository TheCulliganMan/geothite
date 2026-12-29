//! Native Leech Lake compact health center. Its exact repaint receipt is
//! mn_headwaters A2/A3 over A4/A5 -> Johto 2c/2d over 2e/2f. The existing
//! locator checks that full four-block donor, omitting its two headbutt-tree
//! rows; the asymmetric original door and resulting 8×6 lot are untouched.
use super::*;

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnLeechLake"
        && door == [11, 13]
        && s.style == Timber
        && s.width == 8
        && s.height == 6
        && s.roof_rows == 4
        && s.door == 2
        && !s.double
        && !s.west_sign
}
const DONORS: [[u16; 16]; 4] = [
    [
        30, 31, 30, 31, 62, 63, 62, 63, 49, 83, 83, 83, 65, 83, 83, 83,
    ],
    [
        30, 31, 30, 31, 62, 63, 62, 63, 83, 83, 83, 52, 83, 83, 83, 68,
    ],
    [
        65, 83, 83, 83, 81, 82, 82, 82, 26, 149, 39, 40, 151, 152, 41, 42,
    ],
    [
        83, 83, 83, 68, 82, 82, 82, 84, 149, 149, 150, 28, 152, 152, 152, 153,
    ],
];
/// The active Mothlight receipt maps A2..A5 to these exact four Johto
/// blocks after verifying the original collisions. Veto changed furniture,
/// windows, doorstep or map handoff, not merely a matching block number.
pub(super) fn preimage(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    s: Facade,
) -> bool {
    s.width == 8
        && s.height == 6
        && s.left + 8 <= g.width
        && s.top + 6 <= g.height
        && (0..6).all(|y| {
            (0..8).all(|x| {
                let t = cells[(s.top + y) * g.width + s.left + x];
                let a = &t.source;
                let p = frame.scenery_grid_origin_at(t.column, t.row);
                let r = y + 2;
                let b = r / 4 * 2 + x / 4;
                frame.scenery_map_at(t.column, t.row) == "MnLeechLake"
                    && [p.x + t.column as i32, p.y + t.row as i32] == [20 + x as i32, 22 + y as i32]
                    && a.tileset_id.as_ref() == "johto"
                    && a.metatile_id == 0x2c + b as u16
                    && a.subtile_row == r as u8 % 4
                    && a.subtile_column == x as u8 % 4
                    && a.tile_index == DONORS[b][r % 4 * 4 + x % 4]
            })
        })
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    s: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = g.bounds(s.left, s.top);
    let (x, _, z, south) = g.bounds(s.left + s.door + 1, s.top + s.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    if !clinic_fronts::LEECH_LAKE.place_clinic(&mut mesh.solid, g, west, south, snow) {
        return;
    }
    mesh.coverage_fade_ranges.push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}


#[cfg(test)]
#[test]
fn actual_leech_health_center_keeps_compact_lot_red_roof_and_winter_caps() {
    let site = Facade {
        left: 0,
        top: 0,
        width: 8,
        height: 6,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Timber,
    };
    assert!(applies("MnLeechLake", [11, 13], site));
    assert!(!applies("MnLeechLake", [9, 35], site));
    assert!(!applies("MnBoundaryWaters", [11, 13], site));
    let g = GridGeometry {
        width: 8,
        height: 6,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let draw = |snow| {
        let mut m = SurfaceMeshData::default();
        assert!(clinic_fronts::LEECH_LAKE.place_clinic(&mut m, &g, 0., 48., snow));
        m
    };
    let clear = draw(false);
    let cold = draw(true);
    for m in [&clear, &cold] {
        assert!(m.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 64.
            && p[2] >= 0.
            && p[2] <= 48.
            && p[1] >= 0.
            && p[1] < 44.));
        assert!(m.indices.len() > 1800);
    }
    assert!(clear.colors.iter().any(|&c| c[0] > 0.32 && c[1] < 0.12));
    assert!(cold.colors.iter().any(|&c| c[0] > 0.76 && c[2] > 0.86));
    // Garden boxes give way to the snow layer. The hip and heart remain.
    let mut common = 0;
    for (a, b) in clear.positions.iter().zip(&cold.positions) {
        if a != b {
            break;
        }
        common += 1;
    }
    assert!(clear.positions[..common].iter().any(|p| p[1] > 32.));
    assert_ne!(clear.positions, cold.positions);
}
#[cfg(test)]
#[test]
fn actual_leech_repaint_locator_retains_original_tree_border_and_door() {
    use crate::mesh::tests::{frame, source_with_tile};
    let mut f = frame(
        8,
        8,
        (0..64)
            .map(|i| {
                let x = i % 8;
                let y = i / 8;
                let b = y / 4 * 2 + x / 4;
                source_with_tile(
                    0x2c + b as u16,
                    (x % 4) as u8,
                    (y % 4) as u8,
                    DONORS[b][y % 4 * 4 + x % 4],
                )
            })
            .collect(),
    );
    f.map_id = "MnLeechLake".into();
    f.grid_origin = bevy::prelude::IVec2::new(20, 20);
    let g = GridGeometry {
        width: 8,
        height: 8,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let refs = f.tiles.iter().collect::<Vec<_>>();
    let s = super::locate(&refs, &g, refs[0], "MnLeechLake").unwrap();
    assert_eq!((s.left, s.top, s.width, s.height, s.door), (0, 2, 8, 6, 2));
    assert!(applies("MnLeechLake", [11, 13], s));
    assert!(preimage(&f, &refs, &g, s));
    f.tiles[16].source.tile_index = 5;
    let refs = f.tiles.iter().collect::<Vec<_>>();
    assert!(!preimage(&f, &refs, &g, s));
}
