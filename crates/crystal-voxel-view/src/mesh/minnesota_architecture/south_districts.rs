//! Six public institutions added to the actual native map. The original
//! wall-only lots share anonymous source tiles; only complete roof/body
//! courses AND reviewed native door addresses claim the new geometry.
use super::{
    COPPER, CREAM, Facade, GOLD, GridGeometry, IRON, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure,
    Style, TerrainMeshData, northstar,
};
use crate::city_lights;
use bevy::prelude::Vec2;
use crystal_render_api::VisualTile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum District {
    Mobility,
    Seed,
    Granite,
    Pulse,
    Device,
    Archive,
}
impl District {
    fn at(owner: &str, door: [i32; 2]) -> Option<Self> {
        Some(match (owner, door) {
            ("MnRochester", [35, 5]) => Self::Mobility,
            ("MnMankato", [39, 5]) => Self::Seed,
            ("MnStCloud", [33, 5]) => Self::Granite,
            ("MnMinneapolis", [25, 49]) => Self::Pulse,
            ("MnMinneapolis", [7, 51]) => Self::Device,
            ("MnStPaul", [71, 39]) => Self::Archive,
            _ => return None,
        })
    }
}
// `roof_rows == 1` is an internal marker: it never reaches the generic
// atlas facade or roofline algorithm. All models use their exact source lot.
pub(super) fn recognized(site: Facade) -> bool {
    site.roof_rows == 1
}
pub(super) fn valid_address(owner: &str, door: [i32; 2], site: Facade) -> bool {
    District::at(owner, door).is_some_and(|kind| {
        site.width
            == if matches!(kind, District::Pulse | District::Device) {
                16
            } else {
                12
            }
    })
}
pub(super) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    let (width, offset, roof, door) = match owner {
        "MnRochester" | "MnMankato" | "MnStCloud" => (12, 6, 0x08, 0x1a),
        "MnMinneapolis" => (16, 10, 0x08, 0x1a),
        "MnStPaul" => (12, 6, 0x09, 0x02),
        _ => return None,
    };
    let left = tile.column as usize;
    let top = tile.row as usize;
    if left + width > grid.width || top + 8 > grid.height {
        return None;
    }
    let expected = |x: usize, y: usize| {
        if y < 4 {
            roof
        } else if x / 4 == offset / 4 {
            door
        } else {
            0x11
        }
    };
    // Source ids may be remapped to the original tile bank by the native host.
    // Verify all subtile positions rather than treating isolated raw ids as lots.
    if !(0..8).all(|y| {
        (0..width).all(|x| {
            let s = &cells[(top + y) * grid.width + left + x].source;
            s.metatile_id == expected(x, y)
                && usize::from(s.subtile_column) == x % 4
                && usize::from(s.subtile_row) == y % 4
        })
    }) {
        return None;
    }
    Some(Facade {
        left,
        top,
        width,
        height: 8,
        roof_rows: 1,
        door: offset,
        double: false,
        west_sign: false,
        style: Style::Civic,
    })
}
const BLUE_GLASS: Paint = [0.045, 0.29, 0.39];
const TEAL_GLASS: Paint = [0.055, 0.39, 0.34];
const PEARL: Paint = [0.73, 0.82, 0.80];
const REFLECTION: Paint = [0.55, 0.81, 0.83];
const PLUM: Paint = [0.23, 0.145, 0.19];
const SAND: Paint = [0.66, 0.47, 0.29];
const GRANITE: Paint = [0.43, 0.32, 0.32];
const SNOW: Paint = [0.83, 0.92, 0.95];
#[path = "south_craft.rs"]
mod craft;
#[path = "mobility_authored.rs"]
pub(in crate::mesh) mod mobility_authored;

fn window(
    h: &mut Structure<'_>,
    x: [f32; 2],
    y: [f32; 2],
    d: f32,
    glass: Paint,
    frame: Paint,
    start: usize,
) {
    let [a, b] = x;
    let [lo, hi] = y;
    h.block(
        [a - 0.08, b + 0.08],
        [lo - 0.08, hi + 0.08],
        [d - 0.09, d + 0.09],
        frame,
    );
    craft::glazing(h, x, y, d, glass, frame, start);
    h.block(
        [a - 0.16, b + 0.16],
        [lo - 0.14, lo - 0.06],
        [d - 0.18, d + 0.11],
        frame,
    );
}
fn entry(h: &mut Structure<'_>, c: f32, roof: f32, frame: Paint, glass: Paint, start: usize) {
    // Recessed double-leaf entry aligned to the center of the single native
    // collision-tile door; the decorative frame stays inside the blocked lot.
    h.block([c - 1.04, c + 1.04], [0., 2.76], [0.91, 1.06], IRON);
    h.block([c - 0.81, c + 0.81], [0.12, 2.54], [0.85, 0.9], IRON);
    // True paired door leaves, with recessed glass above a metal kick plate
    // and transom, instead of rasterizing the giant original open-door icon.
    for leaf in [[c - 0.80, c - 0.07], [c + 0.07, c + 0.80]] {
        h.block(leaf, [0.14, 0.43], [0.76, 0.86], frame);
        craft::glazing(h, leaf, [0.44, 2.25], 0.85, glass, frame, start);
        h.block(leaf, [2.27, 2.48], [0.77, 0.87], frame);
    }
    h.block([c - 0.045, c + 0.045], [0.12, 2.54], [0.76, 0.86], frame);
    for x in [c - 0.92, c + 0.92] {
        h.block([x - 0.12, x + 0.12], [0., 2.86], [0.58, 1.05], frame);
    }
    h.block([c - 1.1, c + 1.1], [2.65, 2.86], [0.52, 1.07], frame);
    h.block([c - 1.48, c + 1.48], [2.78, 3.02], [0.15, 1.25], frame);
    h.block([c - 1.55, c + 1.55], [2.98, 3.11], [0.13, 1.35], PEARL);
    h.block([c - 1.02, c + 1.02], [0., 0.12], [0.16, 0.85], STONE);
    for x in [c - 0.21, c + 0.21] {
        h.block([x - 0.045, x + 0.045], [1.15, 1.55], [0.71, 0.85], GOLD);
    }
    if roof > 3.7 {
        h.block([c - 1.6, c + 1.6], [3.28, 3.71], [0.7, 0.94], IRON);
    }
}
fn motif(h: &mut Structure<'_>, c: f32, y: f32, graphic: [&str; 5], ink: Paint) {
    for (j, row) in graphic.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                let x = c + (i as f32 - 3.) * 0.25;
                let v = y + (4 - j) as f32 * 0.24;
                h.block([x, x + 0.24], [v, v + 0.23], [0.61, 0.7], ink);
            }
        }
    }
}
fn side_windows(h: &mut Structure<'_>, w: f32, wall: f32, base: Paint, glass: Paint) {
    for x in [0.19, w - 0.19] {
        for d in [2.3, 4.5, 6.6] {
            h.block(
                [x - 0.08, x + 0.08],
                [1.42, wall - 0.5],
                [d - 0.72, d + 0.72],
                IRON,
            );
            h.block(
                [x - 0.12, x + 0.12],
                [1.58, wall - 0.65],
                [d - 0.62, d + 0.62],
                glass,
            );
            h.block(
                [x - 0.14, x + 0.14],
                [1.58, wall - 0.65],
                [d - 0.035, d + 0.035],
                base,
            );
            h.block(
                [x - 0.15, x + 0.15],
                [1.36, 1.49],
                [d - 0.83, d + 0.83],
                base,
            );
        }
    }
}
fn slab(h: &mut Structure<'_>, w: f32, wall: f32, base: Paint, cap: Paint, snowy: bool) {
    h.block([0.18, w - 0.18], [0., wall], [1., 7.87], base);
    h.block([0.06, w - 0.06], [wall, wall + 0.16], [0.45, 7.98], cap);
    h.block(
        [0.2, w - 0.2],
        [wall + 0.16, wall + 0.24],
        [0.63, 7.8],
        if snowy { SNOW } else { cap },
    );
    h.block([0.27, w - 0.27], [0.02, 0.32], [0.9, 7.83], cap);
}
fn roof_panel(h: &mut Structure<'_>, x: [f32; 2], z: [f32; 2], y: [f32; 2], ink: Paint) {
    let [a, b] = x;
    let [d, e] = z;
    let [lo, hi] = y;
    h.panel([[a, lo, d], [b, hi, d], [b, hi, e], [a, lo, e]], ink);
}
fn clinic(h: &mut Structure<'_>, w: f32, c: f32, kind: District, snowy: bool, start: usize) {
    let pulse = kind == District::Pulse;
    let wall = if pulse { 4.95 } else { 4.15 };
    let cap = if pulse { COPPER } else { SLATE };
    slab(h, w, wall, PEARL, cap, snowy);
    // Two low full-width test galleries read like the native medical campus,
    // with recessed roof mechanical cores rather than generic cottage roofs.
    let pane = if pulse { TEAL_GLASS } else { BLUE_GLASS };
    for (a, b) in [(0.85, c - 1.42), (c + 1.42, w - 0.85)] {
        let n = ((b - a) / 1.7).floor().max(1.) as usize;
        let span = (b - a) / n as f32;
        for i in 0..n {
            let x = a + i as f32 * span;
            window(
                h,
                [x + 0.08, x + span - 0.08],
                [0.72, 2.68],
                0.96,
                pane,
                SLATE,
                start,
            );
        }
    }
    side_windows(h, w, wall, PEARL, pane);
    craft::medical_cladding(h, w, c, wall, cap);
    let slots: &[f32] = if pulse {
        &[0.90, 4.06, 13.37]
    } else {
        &[0.72, 9.56]
    };
    for &x in slots {
        craft::air_handler(h, x, wall, cap, snowy);
    }
    craft::wordmark(
        h,
        [0.72, c - 1.96],
        if pulse { 4.07 } else { 3.45 },
        if pulse { "PULSE LAB" } else { "MOBILITY" },
        cap,
    );
    if pulse {
        // Distinct lab roof pavilion, monitor rhythm in enamel glass.
        h.block(
            [w - 4.2, w - 0.72],
            [wall + 0.22, wall + 1.18],
            [1.5, 3.25],
            PEARL,
        );
        h.block(
            [w - 4.10, w - 0.82],
            [wall + 1.18, wall + 1.33],
            [1.38, 3.38],
            cap,
        );
        h.block([0.55, c - 1.85], [3.05, 3.58], [0.61, 0.94], IRON);
        let points: [(f32, f32); 8] = [
            (0., 0.),
            (0.22, 0.),
            (0.4, 0.21),
            (0.53, -0.18),
            (0.69, 0.12),
            (0.83, 0.),
            (1.05, 0.),
            (1.28, 0.),
        ];
        for pair in points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let x = 1.0 + a.0 * 2.85;
            let dx = 1.0 + b.0 * 2.85;
            h.panel(
                [
                    [x, 3.32 + a.1, 0.60],
                    [dx, 3.32 + b.1, 0.60],
                    [dx, 3.38 + b.1, 0.60],
                    [x, 3.38 + a.1, 0.60],
                ],
                REFLECTION,
            );
        }
    }
    // A two-height glass circulation atrium gives these medical buildings
    // a silhouette of their own, without covering adjacent source cells.
    // The front portal and mechanical core are distinct planes, and real
    // glass mullions reveal a second level above the very low entrance.
    let core = if pulse {
        [c - 2.2, c + 2.2]
    } else {
        [c - 2.5, c + 2.5]
    };
    let crown = wall + if pulse { 2.65 } else { 1.95 };
    h.block(core, [wall - 0.1, crown - 0.21], [1.20, 5.78], PEARL);
    h.block(
        [core[0] - 0.12, core[1] + 0.12],
        [crown - 0.25, crown],
        [1.04, 5.95],
        cap,
    );
    if snowy {
        h.block(
            [core[0] - 0.075, core[1] + 0.075],
            [crown, crown + 0.08],
            [1.10, 5.86],
            SNOW,
        );
    }
    craft::glazing(
        h,
        [core[0] + 0.23, core[1] - 0.23],
        [wall + 0.21, crown - 0.46],
        1.19,
        pane,
        SLATE,
        start,
    );
    h.block(
        [core[0] - 0.07, core[1] + 0.07],
        [wall + 0.05, wall + 0.20],
        [0.92, 1.26],
        cap,
    );
    // Taller structural pilasters frame a projecting, readable entry bay.
    for x in [c - 1.71, c + 1.71] {
        h.block([x - 0.12, x + 0.12], [0.24, wall - 0.26], [0.47, 1.20], cap);
        h.block([x - 0.22, x + 0.22], [0.05, 0.30], [0.37, 1.20], STONE);
    }
    entry(h, c, wall, cap, pane, start);
    motif(
        h,
        c,
        3.38,
        ["..##..", "..##..", "######", "..##..", "..##.."],
        if pulse { GOLD } else { COPPER },
    );
}
fn seed(h: &mut Structure<'_>, w: f32, c: f32, snowy: bool, start: usize) {
    let wall = 3.35;
    slab(h, w, wall, SAND, SPRUCE, snowy);
    // A pair of connected glasshouse gables, clear rhythm and terracotta base.
    for (a, b) in [(0.45, w * 0.5 - 0.09), (w * 0.5 + 0.09, w - 0.45)] {
        let mid = (a + b) * 0.5;
        let top = 5.42;
        roof_panel(h, [a, mid], [0.6, 7.94], [wall + 0.22, top], TEAL_GLASS);
        roof_panel(h, [mid, b], [0.6, 7.94], [top, wall + 0.22], BLUE_GLASS);
        for d in [0.58, 2.36, 4.14, 5.92, 7.69] {
            roof_panel(
                h,
                [a, mid],
                [d, d + 0.12],
                [wall + 0.28, top + 0.065],
                PEARL,
            );
            roof_panel(
                h,
                [mid, b],
                [d, d + 0.12],
                [top + 0.065, wall + 0.28],
                PEARL,
            );
        }
        h.panel(
            [
                [a, wall + 0.18, 0.63],
                [b, wall + 0.18, 0.63],
                [mid, top, 0.63],
                [mid, top, 0.63],
            ],
            TEAL_GLASS,
        );
        h.block(
            [mid - 0.065, mid + 0.065],
            [wall + 0.18, top],
            [0.56, 0.68],
            PEARL,
        );
        if snowy {
            h.block(
                [mid - 0.2, mid + 0.2],
                [top, top + 0.12],
                [0.65, 7.88],
                SNOW,
            );
        }
    }
    for (a, b) in [(0.58, c - 1.35), (c + 1.35, w - 0.58)] {
        window(h, [a, b], [0.9, 2.77], 0.94, TEAL_GLASS, SPRUCE, start);
        // Planter boxes are fully inside the facade and don't mask the door.
        h.block([a, b], [0.35, 0.72], [0.11, 0.92], OXIDE);
        for i in 0..((b - a) / 0.55) as usize {
            let x = a + 0.17 + i as f32 * 0.55;
            h.block([x, x + 0.3], [0.73, 1.16], [0.27, 0.66], SPRUCE);
        }
    }
    side_windows(h, w, wall, SPRUCE, TEAL_GLASS);
    entry(h, c, wall, SPRUCE, TEAL_GLASS, start);
    motif(
        h,
        c,
        3.15,
        ["...##.", "..###.", "...#.#", "...###", "...#.."],
        GOLD,
    );
}
fn factory(h: &mut Structure<'_>, w: f32, c: f32, kind: District, snowy: bool, start: usize) {
    let device = kind == District::Device;
    let (wall, base, trim) = if device {
        (4.65, PEARL, SLATE)
    } else {
        (4.05, GRANITE, PLUM)
    };
    slab(h, w, wall, base, trim, snowy);
    let n = if device { 4 } else { 3 };
    for i in 0..n {
        let a = 0.37 + i as f32 * (w - 0.74) / n as f32;
        let b = 0.37 + (i + 1) as f32 * (w - 0.74) / n as f32;
        let top = wall + 1.5;
        roof_panel(
            h,
            [a, b],
            [0.7, 7.85],
            [wall + 0.26, top],
            if snowy { SNOW } else { SLATE },
        );
        h.block(
            [b - 0.11, b - 0.035],
            [wall + 0.24, top],
            [0.7, 7.85],
            BLUE_GLASS,
        );
        h.panel(
            [
                [a, wall + 0.24, 0.7],
                [b, wall + 0.24, 0.7],
                [b, top, 0.7],
                [a, wall + 0.24, 0.7],
            ],
            trim,
        );
        h.block([b - 0.08, b + 0.01], [top, top + 0.13], [0.65, 7.91], trim);
    }
    for i in 0..3 {
        let y = 0.5 + i as f32 * 0.95;
        h.block([0.2, w - 0.2], [y, y + 0.045], [0.93, 1.01], trim);
    }
    for (a, b) in [(0.55, c - 1.5), (c + 1.5, w - 0.55)] {
        if b - a < 1.2 {
            continue;
        }
        h.block([a, b], [0.13, 2.72], [0.73, 0.98], IRON);
        for i in 0..7 {
            let y = 0.34 + i as f32 * 0.3;
            h.block([a + 0.12, b - 0.12], [y, y + 0.19], [0.66, 0.8], SLATE);
        }
        window(
            h,
            [a + 0.15, b - 0.15],
            [2.36, 2.95],
            0.65,
            BLUE_GLASS,
            trim,
            start,
        );
    }
    // Side wall return stripes are integral cladding, not floating props.
    for d in [2., 4., 6.] {
        for x in [0.13, w - 0.13] {
            h.block(
                [x - 0.035, x + 0.035],
                [0.34, wall - 0.1],
                [d, d + 0.089],
                trim,
            );
        }
    }
    craft::wordmark(
        h,
        [0.72, c - 1.72],
        3.57,
        if device { "DEVICE WORKS" } else { "GRANITE" },
        trim,
    );
    entry(h, c, wall, trim, BLUE_GLASS, start);
    motif(
        h,
        c,
        3.38,
        if device {
            ["#..#..", "######", "#..#..", "######", "#..#.."]
        } else {
            ["..##..", ".####.", "######", ".####.", "..##.."]
        },
        GOLD,
    );
}
fn archive(h: &mut Structure<'_>, w: f32, c: f32, snowy: bool, start: usize) {
    let wall = 4.3;
    slab(h, w, wall, OXIDE, SAND, snowy);
    for i in 0..8 {
        let y = 0.41 + i as f32 * 0.45;
        h.block([0.2, w - 0.2], [y, y + 0.027], [0.92, 0.99], SAND);
    }
    let mid = w / 2.;
    let top = 6.62;
    for (a, b, lo, hi) in [
        (0.22, mid, wall + 0.24, top),
        (mid, w - 0.22, top, wall + 0.24),
    ] {
        roof_panel(
            h,
            [a, b],
            [0.47, 7.94],
            [lo, hi],
            if snowy { SNOW } else { OXIDE },
        );
    }
    h.panel(
        [
            [0.22, wall + 0.22, 0.48],
            [w - 0.22, wall + 0.22, 0.48],
            [mid, top, 0.48],
            [mid, top, 0.48],
        ],
        SAND,
    );
    // Classical closed pediment, arched reading bays carved into masonry.
    h.block(
        [0.22, w - 0.22],
        [wall + 0.02, wall + 0.29],
        [0.3, 0.78],
        CREAM,
    );
    for (a, b) in [(0.61, c - 1.55), (c + 1.55, w - 0.61)] {
        let n = ((b - a) / 2.35).floor().max(1.) as usize;
        let span = (b - a) / n as f32;
        for i in 0..n {
            let x = a + (i as f32 + 0.5) * span;
            let half = (span * 0.41).min(1.05);
            window(
                h,
                [x - half, x + half],
                [0.8, 2.55],
                0.91,
                BLUE_GLASS,
                CREAM,
                start,
            );
            for j in 0..9 {
                let q = j as f32 * std::f32::consts::PI / 9.;
                let r = (j + 1) as f32 * std::f32::consts::PI / 9.;
                h.panel(
                    [
                        [x + half * q.cos(), 2.55 + half * q.sin(), 0.74],
                        [
                            x + (half + 0.16) * q.cos(),
                            2.55 + (half + 0.16) * q.sin(),
                            0.74,
                        ],
                        [
                            x + (half + 0.16) * r.cos(),
                            2.55 + (half + 0.16) * r.sin(),
                            0.74,
                        ],
                        [x + half * r.cos(), 2.55 + half * r.sin(), 0.74],
                    ],
                    CREAM,
                );
            }
        }
    }
    side_windows(h, w, wall, CREAM, BLUE_GLASS);
    entry(h, c, wall, CREAM, BLUE_GLASS, start);
    motif(
        h,
        c,
        3.38,
        ["#....#", "#....#", "######", "#....#", "#....#"],
        GOLD,
    );
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    owner: &str,
    door: [i32; 2],
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let kind = District::at(owner, door).expect("district address vetted");
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let bottom = site.top + site.height - 1;
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, bottom);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let snowy =
        crate::minnesota::snow_at(mesh.snow_ground, owner, door.map(|v| v as f32 * 2. + 1.)) > 0.5;
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let (w, c) = (site.width as f32, site.door as f32 + 1.);
    match kind {
        District::Mobility | District::Pulse | District::Device => {
            let asset = match kind {
                District::Mobility => mobility_authored::Asset::Mobility,
                District::Pulse => mobility_authored::Asset::Pulse,
                _ => mobility_authored::Asset::Device,
            };
            if !asset.fits(w, c)
                || !mobility_authored::append(asset, h.surface, grid, west, south, snowy)
            {
                if kind == District::Device {
                    factory(&mut h, w, c, kind, snowy, start);
                } else {
                    clinic(&mut h, w, c, kind, snowy, start);
                }
            }
        }
        District::Seed => {
            let asset = mobility_authored::Asset::Seed;
            if !asset.fits(w, c)
                || !mobility_authored::append(asset, h.surface, grid, west, south, snowy)
            {
                seed(&mut h, w, c, snowy, start);
            }
        }
        District::Granite => factory(&mut h, w, c, kind, snowy, start),
        District::Archive => {
            let asset = mobility_authored::Asset::Archive;
            if !asset.fits(w, c)
                || !mobility_authored::append(asset, h.surface, grid, west, south, snowy)
            {
                archive(&mut h, w, c, snowy, start);
            }
        }
    }
    if matches!(
        kind,
        District::Mobility
            | District::Pulse
            | District::Device
            | District::Seed
            | District::Archive
    ) {
        // The real door leaves already meet the native warp. Do not leave
        // an empty texture reveal link that could hide an unrelated face.
        let structure = start..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(structure.clone());
        mesh.depth_coverage_solid_ranges.push(structure.clone());
        mesh.rigid_buildings
            .push(super::super::rigid_buildings::Building {
                vertices: structure,
                doorway: Vec2::new(x, z),
            });
    } else {
        // Traditional masonry and garden entries retain native sign art.
        h.trade_sign(
            &mut paintings.surface,
            [site.left + site.door, bottom - 1],
            [c - 0.79, c + 0.79],
            [0.12, 2.54],
            0.70,
        );
        paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    }
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/south-public-district",
    );
}

#[cfg(test)]
mod tests {
    use super::super::tests::render;
    use super::*;
    use crate::mesh::tests as fixture;
    use bevy::prelude::IVec2;

    #[test]
    fn native_southern_lots_are_full_dimensional_and_exactly_footprinted() {
        let mut counts = Vec::new();
        for (owner, address, width, offset, roof, door, family) in [
            ("MnRochester", [35, 5], 12, 6, 0x08, 0x1a, "johto"),
            ("MnMankato", [39, 5], 12, 6, 0x08, 0x1a, "johto"),
            ("MnStCloud", [33, 5], 12, 6, 0x08, 0x1a, "johto"),
            (
                "MnMinneapolis",
                [25, 49],
                16,
                10,
                0x08,
                0x1a,
                "mn_minneapolis_city",
            ),
            (
                "MnMinneapolis",
                [7, 51],
                16,
                10,
                0x08,
                0x1a,
                "mn_minneapolis_city",
            ),
            (
                "MnStPaul",
                [71, 39],
                12,
                6,
                0x09,
                0x02,
                "kanto_glacier_rail",
            ),
        ] {
            let sources = (0..12)
                .flat_map(|row| {
                    (0..width).map(move |col| {
                        let id = if row < 4 {
                            roof
                        } else if row < 8 {
                            if col / 4 == offset / 4 { door } else { 0x11 }
                        } else {
                            1
                        };
                        let mut s =
                            fixture::source_with_tile(id, (col % 4) as u8, (row % 4) as u8, 0);
                        s.tileset_id = family.into();
                        s
                    })
                })
                .collect();
            let mut frame = fixture::frame(width as u32, 12, sources);
            frame.map_id = owner.into();
            frame.grid_origin = IVec2::new(address[0] * 2 - offset as i32, address[1] * 2 - 6);
            let (mesh, claimed) = render(&frame, &vec![false; width * 12]);
            assert_eq!(
                claimed.iter().filter(|v| **v).count(),
                width * 8,
                "{owner} {address:?}"
            );
            assert!(claimed[width * 8..].iter().all(|v| !*v));
            assert!(
                mesh.authored_cells[..width * 8]
                    .iter()
                    .all(|v| *v == Some("northstar/south-public-district"))
            );
            let solid = &mesh.solid;
            let range = mesh
                .rigid_buildings
                .last()
                .expect("directional reveal")
                .vertices
                .clone();
            assert!(range.len() > 400, "actual detailed geometry");
            assert!(
                solid.positions[range.clone()]
                    .iter()
                    .all(|v| v.iter().all(|p| p.is_finite())
                        && v[0] >= -32. - 0.01
                        && v[0] <= -32. + width as f32 * 8. + 0.01
                        && v[2] >= -32. - 0.01
                        && v[2] <= 32. + 0.01)
            );
            assert!(
                solid.positions[range.clone()]
                    .iter()
                    .map(|p| p[1])
                    .fold(0., f32::max)
                    > 34.
            );
            counts.push(range.len());
            if owner != "MnStCloud" {
                assert!(
                    mesh.rigid_paint.is_empty(),
                    "authored warp has real solid doors"
                );
                assert!(mesh.cutaway_links.is_empty(), "no orphan texture link");
            }

            // A moved/cropped lot can never be treated as the original entrance.
            frame.grid_origin.x += 2;
            let (_, claimed) = render(&frame, &vec![false; width * 12]);
            assert!(claimed.iter().all(|v| !*v));
        }
        counts.sort_unstable();
        counts.dedup();
        assert!(counts.len() >= 4);
    }
}
