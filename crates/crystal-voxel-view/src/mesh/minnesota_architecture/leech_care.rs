//! Native Leech Lake compact health center. Its exact repaint receipt is
//! mn_headwaters A2/A3 over A4/A5 -> Johto 2c/2d over 2e/2f. The existing
//! locator checks that full four-block donor, omitting its two headbutt-tree
//! rows; the asymmetric original door and resulting 8×6 lot are untouched.
use super::*;
#[path = "mankato_clinic_art.rs"]
mod medical_art;
const WARM: Paint = [0.58, 0.32, 0.16];
const DARK: Paint = [0.17, 0.071, 0.043];
const RED: Paint = [0.67, 0.095, 0.072];
const RIM: Paint = [0.48, 0.045, 0.035];
const CREAM: Paint = [0.87, 0.69, 0.40];
const GLASS: Paint = [0.062, 0.35, 0.40];
const CYAN: Paint = [0.31, 0.72, 0.77];
const SNOW: Paint = [0.86, 0.93, 0.96];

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
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    shell(&mut h, s.door as f32 + 1., snow, start);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}

// Genuine low compact hipped roof, with the continuous native red tiles
// and a chimney. Snow replaces every exposed sloped course, not only a rib.
fn hip(h: &mut Structure<'_>, snow: bool) {
    let outer = [
        [0.13, 2.94, 0.17],
        [7.87, 2.94, 0.17],
        [7.87, 2.94, 5.83],
        [0.13, 2.94, 5.83],
    ];
    let inner = [
        [1.45, 4.16, 2.68],
        [6.55, 4.16, 2.68],
        [6.55, 4.16, 3.32],
        [1.45, 4.16, 3.32],
    ];
    for side in 0..4 {
        let j = (side + 1) % 4;
        for band in 0..5 {
            let a = band as f32 / 5.;
            let b = (band + 1) as f32 / 5.;
            let p = |i: usize, t: f32| {
                std::array::from_fn(|k| outer[i][k] * (1. - t) + inner[i][k] * t)
            };
            let shade = 0.90 + (band % 3) as f32 * 0.045;
            let color = if snow {
                SNOW.map(|v| v * shade)
            } else {
                RED.map(|v| v * shade)
            };
            h.panel([p(side, a), p(j, a), p(j, b), p(side, b)], color);
        }
    }
    h.panel(inner, if snow { SNOW } else { RIM });
}
fn window(h: &mut Structure<'_>, l: f32, r: f32, lo: f32, hi: f32, d: f32, start: usize) {
    h.block(
        [l - 0.075, r + 0.075],
        [lo - 0.07, hi + 0.07],
        [d + 0.025, d + 0.13],
        DARK,
    );
    let first = h.surface.positions.len();
    h.panel([[l, lo, d], [r, lo, d], [r, hi, d], [l, hi, d]], GLASS);
    city_lights::mark_window(h.surface, first..first + 4, start, false);
    h.panel(
        [
            [l + 0.06, lo + 0.1, d - 0.008],
            [l + 0.14, lo + 0.1, d - 0.008],
            [r - 0.06, hi - 0.1, d - 0.008],
            [r - 0.15, hi - 0.1, d - 0.008],
        ],
        CYAN,
    );
}
fn shell(h: &mut Structure<'_>, door: f32, snow: bool, start: usize) {
    h.block(
        [0.10, 7.90],
        [0., 0.19],
        [0.08, 5.92],
        if snow { SNOW } else { [0.48, 0.39, 0.28] },
    );
    h.block([0.30, 7.70], [0.19, 2.78], [0.51, 5.52], WARM);
    for x in [0.42, 7.58] {
        h.block([x - 0.14, x + 0.14], [0.22, 2.78], [0.31, 0.58], DARK);
    }
    h.block([0.14, 7.86], [2.70, 2.93], [0.16, 5.84], RIM);
    h.block([0.21, 7.79], [2.72, 2.78], [0.105, 0.19], CREAM);
    hip(h, snow);
    h.block([6.14, 6.80], [3.43, 4.56], [3.47, 4.13], WARM);
    h.block([5.99, 6.95], [4.49, 4.66], [3.33, 4.27], DARK);
    if snow {
        h.block([6.01, 6.93], [4.66, 4.71], [3.35, 4.25], SNOW);
    }
    // The original white disc and lower cyan reflection, with its medical
    // red heart, physically mounted on the red hip, not a detached board.
    h.block([3.52, 4.48], [2.84, 4.31], [0.33, 1.04], DARK);
    for (q, c) in medical_art::heart(4., 4.05, 0.24) {
        h.panel(q, c);
    }
    // Asymmetric threshold contains the painted pair of glazed leaves.
    h.block([door - 1.08, door + 1.08], [0.19, 2.37], [0.28, 0.57], DARK);
    for x in [door - 0.48, door + 0.48] {
        window(h, x - 0.38, x + 0.38, 0.44, 2.16, 0.22, start);
        h.block([x - 0.35, x + 0.35], [0.22, 0.37], [0.19, 0.30], RED);
    }
    for x in [door - 0.96, door, door + 0.96] {
        h.block([x - 0.054, x + 0.054], [0.25, 2.30], [0.17, 0.27], CREAM);
    }
    h.block([door - 1.31, door + 1.31], [0.10, 0.19], [0.09, 0.5], RED);
    for k in 0..6 {
        let l = door - 1.35 + k as f32 * 0.45;
        let r = l + 0.45;
        h.panel(
            [
                [l, 2.39, 0.08],
                [r, 2.39, 0.08],
                [r, 2.71, 0.77],
                [l, 2.71, 0.77],
            ],
            if snow {
                SNOW
            } else if k % 2 == 0 {
                RED
            } else {
                CREAM
            },
        );
    }
    h.block([door - 1.39, door + 1.39], [2.27, 2.40], [0.06, 0.16], RIM);
    for x in [1.02, 5.54] {
        window(h, x - 0.48, x + 0.48, 0.95, 1.88, 0.29, start);
    }
    // Separate red medical cross from the original right window, plus
    // warm wood window planters sourced by its own front flower boxes.
    h.block([6.30, 7.39], [1.24, 2.35], [0.22, 0.49], DARK);
    h.block([6.39, 7.30], [1.33, 2.26], [0.15, 0.25], medical_art::WHITE);
    h.block([6.71, 6.99], [1.47, 2.10], [0.115, 0.15], medical_art::RED);
    h.block([6.52, 7.18], [1.66, 1.91], [0.115, 0.15], medical_art::RED);
    for x in [1.05, 5.55] {
        h.block([x - 0.61, x + 0.61], [0.37, 0.55], [0.11, 0.42], DARK);
        h.block(
            [x - 0.55, x + 0.55],
            [0.55, 0.64],
            [0.13, 0.39],
            if snow { SNOW } else { [0.19, 0.35, 0.11] },
        );
        if !snow {
            for j in 0..4 {
                let a = x - 0.43 + j as f32 * 0.25;
                h.block(
                    [a, a + 0.1],
                    [0.64, 0.77],
                    [0.15, 0.30],
                    if j % 2 == 0 { RED } else { CREAM },
                );
            }
        }
    }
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
        let mut h = Structure {
            surface: &mut m,
            grid: &g,
            west: 0.,
            south: 48.,
        };
        shell(&mut h, 3., snow, 0);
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
    assert!(clear.colors.iter().any(|&c| c[0] > 0.60 && c[1] < 0.12));
    assert!(cold.colors.iter().any(|&c| c[0] > 0.82 && c[2] > 0.9));
    let roof = |snow| {
        let mut m = SurfaceMeshData::default();
        let mut h = Structure {
            surface: &mut m,
            grid: &g,
            west: 0.,
            south: 48.,
        };
        hip(&mut h, snow);
        m
    };
    let a = roof(false);
    let b = roof(true);
    assert_eq!(a.positions, b.positions);
    assert_eq!(a.indices, b.indices);
    assert_ne!(a.colors, b.colors);
    assert!(b.colors.iter().all(|c| c[2] >= 0.86));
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
