//! The actual North Bell berth and haunted manor, not generic forest
//! silhouettes. Their authored gameplay lots are validated in full before
//! claiming a single source cell. Surrounding dock, lake and paths stay native.
use super::*;
const OWNER: &str = "MnDuluth";
const HULL: Paint = [0.57, 0.12, 0.105];
const BOOT: Paint = [0.12, 0.15, 0.19];
const ENAMEL: Paint = [0.87, 0.85, 0.73];
const DECK: Paint = [0.38, 0.42, 0.41];
const ASH: Paint = [0.43, 0.34, 0.34];
const MORTAR: Paint = [0.69, 0.56, 0.48];
const SHALE: Paint = [0.19, 0.18, 0.28];
const PATINA: Paint = [0.13, 0.29, 0.30];
const MIST: Paint = [0.27, 0.71, 0.65];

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
fn matches(site: Site, s: &VisualTileSource, x: usize, y: usize) -> bool {
    let id = source(site, x, y);
    let bank = s.tileset_id.as_ref();
    s.metatile_id == id
        && (matches!(bank, "mn_duluth_expanded" | "johto_modern") || id == 0x1a && bank == "johto")
        && s.subtile_column as usize == x % 4
        && s.subtile_row as usize == y % 4
}

/// Each hull station has a raked keel chine and flared upper side.
fn carrier(h: &mut Structure, owner: usize, snow: bool) {
    let stations = [
        (0.35, 3.4),
        (2.2, 5.5),
        (5.8, 7.6),
        (8.2, 7.6),
        (12., 7.6),
        (45., 7.6),
        (51., 7.0),
        (56., 4.75),
        (59.65, 0.35),
    ];
    let point = |(x, b): (f32, f32), y: f32, r: f32, side: f32| [x, y, 8. + b * r * side];
    for pair in stations.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for (lo, hi, r0, r1, color) in [
            (0.04, 0.68, 0.70, 0.88, BOOT),
            (0.68, 2.65, 0.88, 1.0, HULL),
            (2.65, 2.88, 1.0, 1.0, ENAMEL),
            (2.88, 3.12, 1.0, 1.0, BOOT),
        ] {
            // The south port cutout matches the real door x=7.
            if a.0 == 5.8 && b.0 == 8.2 && lo < 2.65 {
                h.panel(
                    [
                        point(b, lo, r0, 1.),
                        point(a, lo, r0, 1.),
                        point(a, hi, r1, 1.),
                        point(b, hi, r1, 1.),
                    ],
                    color,
                );
                continue;
            }
            for (p, q, side) in [(a, b, -1.), (b, a, 1.)] {
                h.panel(
                    [
                        point(p, lo, r0, side),
                        point(q, lo, r0, side),
                        point(q, hi, r1, side),
                        point(p, hi, r1, side),
                    ],
                    color,
                );
            }
        }
        h.panel(
            [
                point(a, 3.12, 1., -1.),
                point(b, 3.12, 1., -1.),
                point(b, 3.12, 1., 1.),
                point(a, 3.12, 1., 1.),
            ],
            if snow { SNOW } else { DECK },
        );
    }
    // Closed transom and bow.
    for (station, side) in [(stations[0], -1.), (stations[stations.len() - 1], 1.)] {
        for (lo, hi, r0, r1, p) in [
            (0.04, 0.68, 0.70, 0.88, BOOT),
            (0.68, 2.65, 0.88, 1., HULL),
            (2.65, 3.12, 1., 1., ENAMEL),
        ] {
            h.panel(
                [
                    point(station, lo, r0, -side),
                    point(station, lo, r0, side),
                    point(station, hi, r1, side),
                    point(station, hi, r1, -side),
                ],
                p,
            );
        }
    }
    // South boarding threshold: gangway joins this real hull opening at
    // the original (33,85) door. A dark recessed passage is visible.
    h.block([5.79, 8.21], [0., 0.2], [0.02, 2.2], ENAMEL);
    h.block([5.79, 6.01], [0.2, 2.73], [0.1, 1.1], ENAMEL);
    h.block([8.01, 8.21], [0.2, 2.73], [0.1, 1.1], ENAMEL);
    h.block([6.01, 8.01], [0.2, 2.65], [1.9, 2.1], BOOT);
    h.block([5.79, 8.21], [2.60, 2.88], [0.09, 1.4], ENAMEL);
    for x in [9.0, 10.8, 12.6, 14.4, 46., 48.] {
        let dep = if x > 45. {
            0.43 + (x - 45.) * 0.1
        } else {
            0.39
        };
        lit(
            h,
            owner,
            [x, x + 0.52],
            [1.85, 2.25],
            [dep - 0.13, dep],
            GLASS,
        );
    }
    // Aft engine house and separate wheelhouse terraces.
    h.block([2.7, 14.7], [3.12, 4.55], [2.3, 13.7], ENAMEL);
    h.block([3.7, 13.9], [4.52, 7.05], [3.3, 12.7], ENAMEL);
    h.block([4.9, 12.6], [7.05, 8.7], [4.2, 11.8], ENAMEL);
    for (xlo, xhi, y, d0, d1) in [
        (2.55, 14.85, 4.58, 2.15, 13.85),
        (3.55, 14.05, 7.08, 3.15, 12.85),
        (4.7, 12.8, 8.73, 4.05, 11.95),
    ] {
        h.block(
            [xlo, xhi],
            [y, y + 0.18],
            [d0, d1],
            if snow { SNOW } else { SLATE },
        );
    }
    for x in [4.0, 5.8, 7.6, 9.4, 11.2] {
        window(h, owner, x, 5.15, 1.43, 1.26, 3.3);
        window(h, owner, x + 1., 7.33, 1.12, 1.11, 4.2);
    }
    // Red/black stack, its cap and the brass exhaust collar.
    ring(h, [12., 8.], 8.83, 0.95, 11.8, 0.83, HULL);
    ring(h, [12., 8.], 11.45, 0.94, 12.1, 0.94, BOOT);
    ring(h, [12., 8.], 10.2, 0.93, 10.42, 0.93, ENAMEL);
    h.block([11.16, 12.84], [12.06, 12.21], [7.16, 8.84], BOOT);
    for x in [17.0, 22.7, 28.4, 34.1, 39.8, 45.5] {
        h.block([x, x + 4.7], [3.14, 3.64], [3.8, 12.2], BOOT);
        h.block(
            [x + 0.28, x + 4.42],
            [3.63, 4.06],
            [4.12, 11.88],
            if snow { SNOW } else { [0.55, 0.53, 0.38] },
        );
        for j in 1..4 {
            let q = x + j as f32 * 1.08;
            h.block([q, q + 0.10], [4.06, 4.14], [4.12, 11.88], IRON);
        }
        h.block([x + 0.32, x + 4.45], [3.65, 3.84], [3.95, 4.12], ENAMEL);
    }
    // Rail posts stay entirely inside hull lot. The gate remains clear.
    for x in 4..54 {
        if (5..=8).contains(&x) {
            continue;
        }
        let dep = if x < 8 {
            1.9
        } else if x > 49 {
            2.0
        } else {
            0.74
        };
        for z in [dep, 16. - dep] {
            h.block(
                [x as f32 - 0.045, x as f32 + 0.045],
                [3.12, 3.78],
                [z - 0.045, z + 0.045],
                ENAMEL,
            );
            if x < 53 {
                h.block(
                    [x as f32, x as f32 + 1.],
                    [3.66, 3.73],
                    [z - 0.045, z + 0.045],
                    ENAMEL,
                );
            }
        }
    }
    // A tall self-unloader tower and a stowed lattice boom, not a flat
    // decal. The boom is suspended above all hatch covers.
    let (tower, tip, z) = (18.0, 37.4, 8.);
    for offset in [-0.82, 0.82] {
        h.block(
            [tower - 0.18, tower + 0.18],
            [3.28, 10.4],
            [z + offset - 0.15, z + offset + 0.15],
            GOLD,
        );
        brace(
            h,
            [tower - 0.18, 10.35],
            [tip, 7.25],
            z + offset,
            0.17,
            GOLD,
        );
        brace(h, [tower - 0.18, 9.15], [tip, 6.05], z + offset, 0.17, IRON);
        for n in 0..8 {
            let a = tower + n as f32 * (tip - tower) / 8.;
            let b = tower + (n + 1) as f32 * (tip - tower) / 8.;
            let y = 10.35 - (a - tower) * 3.1 / (tip - tower);
            let y2 = 10.35 - (b - tower) * 3.1 / (tip - tower);
            brace(h, [a, y - 1.20], [b, y2], z + offset, 0.085, GOLD);
        }
    }
    h.block(
        [tower - 1.3, tower + 1.3],
        [9.95, 10.63],
        [z - 1.45, z + 1.45],
        HULL,
    );
    h.block(
        [tip - 0.38, tip + 0.38],
        [5.2, 7.22],
        [z - 0.63, z + 0.63],
        BOOT,
    );
    // Foremast and mooring winch.
    h.block([54.8, 55.03], [3.12, 9.0], [7.87, 8.13], ENAMEL);
    h.block([53.7, 56.1], [7.7, 7.83], [7.92, 8.08], ENAMEL);
    lit(h, owner, [54.68, 55.18], [8.72, 9.1], [7.65, 7.92], GOLD);
    ring(h, [54.4, 8.], 3.14, 0.75, 4.02, 0.64, IRON);
}
fn lancet(
    h: &mut Structure,
    owner: usize,
    x: f32,
    y: f32,
    d: f32,
    w: f32,
    height: f32,
    glow: bool,
) {
    let top = y + height;
    let edge = top - w * 0.62;
    h.block(
        [x - w * 0.58, x + w * 0.58],
        [y, edge],
        [d - 0.12, d],
        MORTAR,
    );
    h.panel(
        [
            [x - w * 0.58, edge, d - 0.12],
            [x + w * 0.58, edge, d - 0.12],
            [x + 0.021, top + 0.13, d - 0.12],
            [x - 0.021, top + 0.13, d - 0.12],
        ],
        MORTAR,
    );
    let start = h.surface.positions.len();
    h.block(
        [x - w * 0.41, x + w * 0.41],
        [y + 0.12, edge + 0.01],
        [d - 0.18, d - 0.1],
        if glow { MIST } else { SLATE },
    );
    h.panel(
        [
            [x - w * 0.41, edge, d - 0.19],
            [x + w * 0.41, edge, d - 0.19],
            [x + 0.018, top - 0.12, d - 0.19],
            [x - 0.018, top - 0.12, d - 0.19],
        ],
        if glow { MIST } else { SLATE },
    );
    if glow {
        let end = h.surface.positions.len();
        city_lights::mark_window(h.surface, start..end, owner, false);
    }
    h.block(
        [x - 0.075, x + 0.075],
        [y + 0.12, top - 0.18],
        [d - 0.20, d - 0.17],
        MORTAR,
    );
    h.block(
        [x - w * 0.65, x + w * 0.65],
        [y - 0.1, y + 0.06],
        [d - 0.32, d + 0.03],
        MORTAR,
    );
}
fn hipped(h: &mut Structure, w: f32, d: f32, y: f32, rise: f32, snow: bool) {
    let a = 0.15;
    let b = w - 0.15;
    let f = 0.78;
    let back = d - 0.12;
    let mid = (f + back) / 2.;
    let l = w * 0.21;
    let r = w * 0.79;
    let color = if snow { SNOW } else { SHALE };
    h.panel(
        [[a, y, f], [b, y, f], [r, y + rise, mid], [l, y + rise, mid]],
        color,
    );
    h.panel(
        [
            [l, y + rise, mid],
            [r, y + rise, mid],
            [b, y, back],
            [a, y, back],
        ],
        color,
    );
    h.panel(
        [
            [a, y, back],
            [a, y, f],
            [l, y + rise, mid - 0.015],
            [l, y + rise, mid + 0.015],
        ],
        color,
    );
    h.panel(
        [
            [b, y, f],
            [b, y, back],
            [r, y + rise, mid + 0.015],
            [r, y + rise, mid - 0.015],
        ],
        color,
    );
    h.block(
        [l, r],
        [y + rise - 0.05, y + rise + 0.16],
        [mid - 0.12, mid + 0.12],
        if snow { SNOW } else { PATINA },
    );
    for i in 1..8 {
        let t = i as f32 / 8.;
        let a = a + (l - a) * t;
        let b = b + (r - b) * t;
        let yy = y + rise * t + 0.025;
        let z = f + (mid - f) * t;
        let zz = back + (mid - back) * t;
        h.block(
            [a, b],
            [yy, yy + 0.032],
            [z - 0.025, z + 0.025],
            if snow { STONE } else { SHALE },
        );
        h.block(
            [a, b],
            [yy, yy + 0.032],
            [zz - 0.025, zz + 0.025],
            if snow { STONE } else { SHALE },
        );
    }
}
fn tower(h: &mut Structure, owner: usize, c: [f32; 2], r: f32, y: f32, snow: bool, broken: bool) {
    ring(h, c, 0.30, r, y, r, ASH);
    for yy in [0.5, 3.7, 6.9, y - 0.25] {
        ring(h, c, yy, r + 0.11, yy + 0.19, r + 0.11, MORTAR);
    }
    lancet(
        h,
        owner,
        c[0],
        y - 2.9,
        c[1] - r - 0.035,
        1.27,
        2.27,
        !broken,
    );
    ring(h, c, y, r + 0.23, y + 0.28, r + 0.23, PATINA);
    if snow {ring(h,c,y+0.28,r+0.23,y+0.31,r+0.21,SNOW);}
    ring(
        h,
        c,
        y + 0.28,
        r + 0.23,
        y + 3.5,
        r * 0.52,
        if snow { SNOW } else { SHALE },
    );
    ring(
        h,
        c,
        y + 3.5,
        r * 0.52,
        y + 5.2,
        if broken { r * 0.17 } else { 0.08 },
        if snow { SNOW } else { SHALE },
    );
    if !broken {
        h.block(
            [c[0] - 0.08, c[0] + 0.08],
            [y + 5.14, y + 5.55],
            [c[1] - 0.08, c[1] + 0.08],
            PATINA,
        );
    }
}
fn manor(h: &mut Structure, owner: usize, snow: bool) {
    let (w, d, c) = (28., 16., 11.);
    shell(h, owner, w, d, c, 7.3, ASH, MORTAR);
    // The original two-storey wings have a hipped slate roof. Both
    // actual volumes differ from the narrow octagonal towers.
    hipped(h, w, d, 7.30, 3.6, snow);
    for x in [4.1, 8.0, 15.4, 19.4, 23.1] {
        lancet(
            h,
            owner,
            x,
            4.1,
            1.35,
            1.75,
            2.15,
            (x - 15.4_f32).abs() < 0.1,
        );
        lancet(h, owner, x, 1.10, 1.33, 1.75, 2.20, false);
    }
    for i in 0..12 {
        let y = 0.60 + i as f32 * 0.51;
        for j in 0..16 {
            let x = 0.45 + j as f32 * 1.7 + (i % 2) as f32 * 0.80;
            if x > w - 0.9 || (x - c).abs() < 1.7 && y < 3.1 {
                continue;
            }
            h.block([x, x + 0.08], [y, y + 0.27], [1.30, 1.35], MORTAR);
        }
    }
    tower(h, owner, [4.15, 5.0], 2.95, 8.65, snow, false);
    tower(h, owner, [w - 4.2, 5.8], 3.05, 7.95, snow, true);
    // Raised central organ loft and pointed doorway stone canopy.
    h.block([c - 2.95, c + 2.95], [3.15, 8.00], [0.91, 6.3], ASH);
    lancet(h, owner, c, 4.0, 0.91, 2.2, 3.12, true);
    h.panel(
        [
            [c - 3.08, 8.0, 0.72],
            [c + 3.08, 8.0, 0.72],
            [c + 0.055, 10.88, 0.72],
            [c - 0.055, 10.88, 0.72],
        ],
        SHALE,
    );
    h.panel(
        [
            [c - 3.08, 8.0, 0.72],
            [c, 10.88, 0.72],
            [c, 10.88, 6.45],
            [c - 3.08, 8.0, 6.45],
        ],
        if snow { SNOW } else { SHALE },
    );
    h.panel(
        [
            [c, 10.88, 0.72],
            [c + 3.08, 8.0, 0.72],
            [c + 3.08, 8.0, 6.45],
            [c, 10.88, 6.45],
        ],
        if snow { SNOW } else { SHALE },
    );
    for side in [-1., 1.] {
        h.block(
            [c + side * 1.28 - 0.15, c + side * 1.28 + 0.15],
            [0.32, 2.75],
            [0.54, 1.1],
            MORTAR,
        );
        h.panel(
            [
                [c + side * 1.43, 2.68, 0.60],
                [c + side * 1.12, 2.68, 0.60],
                [c + side * 0.06, 3.59, 0.60],
                [c + side * 0.14, 3.81, 0.60],
            ],
            MORTAR,
        );
    }
    h.block([c - 1.53, c + 1.53], [0.08, 0.29], [0.03, 0.8], MORTAR);
    // Thin, separate drifts on the exposed ends of the entry tread. Leave
    // the actual warm door threshold and central approach clear.
    if snow {for side in [-1.,1.] {
        let x=c+side*1.19;
        h.block([x-0.27,x+0.27],[0.29,0.335],[0.09,0.71],SNOW);
    }}
    for x in [16.0, 20.3] {
        h.block([x, x + 0.9], [8.0, 11.7], [d - 4.0, d - 3.1], ASH);
        h.block(
            [x - 0.11, x + 1.01],
            [11.7, 11.91],
            [d - 4.11, d - 2.99],
            MORTAR,
        );
        if snow {h.block([x-0.09,x+0.99],[11.91,11.98],[d-4.09,d-3.01],SNOW);}
    }
    // Restrained dark ivy on the abandoned west/east stone.
    for (x, off) in [(1.0, 0), (w - 1.2, 2), (18.0, 4)] {
        for i in 0..10 {
            let y = 0.55 + i as f32 * 0.42;
            let xx = x + ((i + off) % 3) as f32 * 0.24;
            h.block([xx, xx + 0.40], [y, y + 0.31], [1.20, 1.35], SPRUCE);
            if snow && i%3==0 {h.block([xx+0.04,xx+0.36],[y+0.31,y+0.348],[1.20,1.35],SNOW);}
        }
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
    (0..d)
        .all(|y| {
            (0..w).all(|x| {
                let t = cells[(top + y) * g.width + left + x];
                frame.scenery_map_at(t.column, t.row) == OWNER && matches(s, &t.source, x, y)
            })
        })
        .then_some([left, top, w, d])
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
                        [0.76,0.84,0.88,1.]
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
        let mut h = Structure {
            surface: &mut mesh.solid,
            grid: g,
            west,
            south,
        };
        if s.ship {
            carrier(&mut h, start, snow);
        } else {
            manor(&mut h, start, snow);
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
#[test]
fn duluth_north_bell_and_manor_bind_only_complete_actual_lots() {
    use crate::mesh::tests as fixture;
    for &s in SITES {
        let [w, d] = s.span.map(|n| n * 2);
        let mut sources = vec![];
        for y in 0..d {
            for x in 0..w {
                let mut t =
                    fixture::source_with_tile(source(s, x, y), (x % 4) as u8, (y % 4) as u8, 6);
                t.tileset_id = "johto_modern".into();
                sources.push(t);
            }
        }
        let mut f = fixture::frame(w as u32, d as u32, sources);
        f.map_id = OWNER.into();
        f.grid_origin = bevy::prelude::IVec2::new(s.at[0] * 2, s.at[1] * 2);
        let g = GridGeometry {
            width: w,
            height: d,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; w * d],
            ..Default::default()
        };
        let mut claimed = vec![false; w * d];
        append(
            &mut mesh,
            &f,
            &f.tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
        );
        assert!(claimed.iter().all(|&v| v));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        let b = &mesh.rigid_buildings[0];
        assert_eq!(b.doorway.x, (s.door as f32 * 2. + 1.) * 8.);
        let p = &mesh.solid.positions[b.vertices.clone()];
        assert!(p.len() > 2000);
        assert!(p.iter().all(|v| v.iter().all(|n| n.is_finite())));
        assert!(p.iter().any(|v| v[1] >= 80.));
        f.tiles[w + 1].source.subtile_column = 3;
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; w * d],
            ..Default::default()
        };
        let mut claimed = vec![false; w * d];
        append(
            &mut mesh,
            &f,
            &f.tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
        );
        assert!(!claimed.contains(&true));
    }
}

#[cfg(test)]
#[test]
fn manor_snow_adds_exterior_details_without_moving_actual_entry_or_glowing_windows() {
    use crate::mesh::tests as fixture;
    let site=SITES[1];let [w,d]=site.span.map(|n|n*2);
    let mut sources=Vec::new();
    for y in 0..d {for x in 0..w {
        let mut t=fixture::source_with_tile(source(site,x,y),(x%4)as u8,(y%4)as u8,6);t.tileset_id="johto_modern".into();sources.push(t);
    }}
    let mut f=fixture::frame(w as u32,d as u32,sources);f.map_id=OWNER.into();f.grid_origin=bevy::prelude::IVec2::new(156,44);
    let g=GridGeometry{width:w,height:d,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let mut results=Vec::new();
    for snow in [false,true] {
        f.snow_ground=Some(snow);let mut m=TerrainMeshData{snow_ground:Some(snow),authored_cells:vec![None;w*d],..Default::default()};let mut claimed=vec![false;w*d];
        append(&mut m,&f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claimed);
        assert!(claimed.iter().all(|v|*v));assert_eq!(m.rigid_buildings.len(),1);results.push(m);
    }
    assert_eq!(results[0].rigid_buildings[0].doorway,results[1].rigid_buildings[0].doorway);
    assert_eq!(results[0].authored_cells,results[1].authored_cells);
    assert!(results[1].solid.positions.len()>results[0].solid.positions.len());
    for m in &results {assert!(m.solid.positions.iter().flatten().all(|v|v.is_finite()));}
}
