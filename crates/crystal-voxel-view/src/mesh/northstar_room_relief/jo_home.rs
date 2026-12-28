//! Jo's exact installed 7x4 metatile residence: the dispatcher's papers, window,
//! framed family art and warm residential joinery stay on original blocked
//! source squares. No furniture is synthesized on an open aisle.
use super::*;

const NAME: &str = "MnMinneapolisDispatcherHouse";
const OAK: Paint = [0.34, 0.16, 0.075];
const DARK: Paint = [0.16, 0.075, 0.048];
const EDGE: Paint = [0.53, 0.32, 0.16];
const WALL: Paint = [0.55, 0.39, 0.27];
const CREAM: Paint = [0.87, 0.78, 0.59];
const GLASS: Paint = [0.32, 0.51, 0.60];
const BRASS: Paint = [0.65, 0.42, 0.17];
// Actual dispatch-house furniture is walnut with red, blue and mustard
// bindings, not one uniform light-oak cabinet repeated around the room.
const WALNUT: Paint = [0.23, 0.105, 0.054];
const FILE_GOLD: Paint = [0.84, 0.48, 0.09];
const FILE_RIM: Paint = [0.97, 0.69, 0.24];
const MAIL_STOCK: Paint = [0.86, 0.63, 0.47];
const LEDGER_PAPER: Paint = [0.72, 0.81, 0.80];
const LAMP_GLOW: Paint = [0.94, 0.80, 0.43];
const LAMP_SHADE: Paint = [0.67, 0.43, 0.25];

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if plans()[k.plot.plan].map != NAME
        || !matches!(
            role,
            b'j' | b's' | b'b' | b'c' | b'd' | b'h' | b'l' | b'q' | b'e'
        )
    {
        return false;
    }
    // Neutral continuous timber only beneath the existing blocked furniture,
    // not a painted miniature or a changed player's floor.
    k.block([0., 16., -0.008, 0.04, 0., 16.], [0.53, 0.30, 0.19]);
    true
}

// Never reserve half a multi-cell desk/bookcase/bed when a live block
// changes or camera crop excludes a partner. The original model remains
// available to the old renderer instead of leaving an empty claimed plot.
pub(super) fn prune_partial(
    p: &Plan,
    g: &GridGeometry,
    plots: &mut Vec<Plot>,
    reserved: &mut [bool],
) {
    if p.map != NAME {
        return;
    }
    for (x, z, w, h) in [
        (0, 1, 2, 1),
        (8, 1, 2, 1),
        (8, 2, 2, 1),
        (8, 3, 2, 1),
        (10, 2, 1, 2),
        (13, 2, 1, 2),
        (1, 3, 2, 2),
        (12, 6, 2, 2),
    ] {
        let inside = |p: &Plot| (x..x + w).contains(&p.x) && (z..z + h).contains(&p.z);
        if plots.iter().filter(|p| inside(p)).count() != w * h {
            plots.retain(|pp| {
                if inside(pp) {
                    for index in pp.indices(g.width) {
                        reserved[index] = false;
                    }
                    false
                } else {
                    true
                }
            });
        }
    }
}

fn kit<'a>(mesh: &'a mut TerrainMeshData, g: &'a GridGeometry, pp: &[&Plot]) -> Kit<'a> {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 2;
    let z = pp.iter().map(|p| p.row).min().unwrap();
    let s = pp.iter().map(|p| p.row).max().unwrap() + 2;
    let (w, _, n, _) = g.bounds(x, z);
    let (_, e, _, s) = g.bounds(e - 1, s - 1);
    Kit {
        mesh,
        grid: g,
        plot: *pp[0],
        p: finish("dispatcher-home"),
        origin: [w, n],
        scale: [(e - w) / 16., g.tile_height / 8., (s - n) / 16.],
    }
}
fn owned<'a>(
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    plots: &'a [Plot],
    x: usize,
    z: usize,
    w: usize,
    h: usize,
    roles: &[u8],
) -> Option<Vec<&'a Plot>> {
    let found: Vec<_> = plots
        .iter()
        .filter(|p| {
            (x..x + w).contains(&p.x)
                && (z..z + h).contains(&p.z)
                && roles.contains(&p.role)
                && p.indices(g.width)
                    .iter()
                    .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
        })
        .collect();
    (found.len() == w * h).then_some(found)
}
fn mark(k: &mut Kit<'_>, start: usize, tex: usize) {
    k.mesh
        .solid
        .cutaway_ranges
        .push(start..k.mesh.solid.positions.len());
    if tex != k.mesh.textured.positions.len() {
        k.mesh
            .textured
            .cutaway_ranges
            .push(tex..k.mesh.textured.positions.len());
    }
}
fn rear(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 4.5, 0.15, 1.35], DARK);
    k.block([0., 16., 4.5, 29., 0.15, 1.10], WALL);
    k.block([0., 16., 4.25, 4.95, 1.10, 1.62], EDGE);
    k.block([0., 16., 27.5, 28.1, 1.1, 1.55], OAK);
    k.block([0., 16., 29., 30., 0., 1.75], EDGE);
    // Quiet wainscot with genuine raised rails; no stretched atlas wall.
    k.block([0.6, 15.4, 1.0, 3.8, 1.35, 1.42], OAK);
    k.block([1.2, 14.8, 1.3, 3.5, 1.42, 1.48], [0.42, 0.25, 0.125]);
}
fn glass(k: &mut Kit<'_>, skyline: bool) {
    let (low, high) = (8., 25.5);
    k.block([1., 15., low, high, 1.1, 2.2], DARK);
    k.block([1.8, 14.2, low + 0.8, high - 0.8, 2.2, 2.28], GLASS);
    k.block(
        [1.8, 14.2, low + 0.8, low + 5.0, 2.28, 2.32],
        [0.53, 0.64, 0.62],
    );
    if skyline {
        for (i, (a, b, height)) in [
            (2.3, 5., 5.5),
            (5.3, 7.3, 9.6),
            (7.7, 10.3, 7.6),
            (10.8, 13.5, 11.3),
        ]
        .into_iter()
        .enumerate()
        {
            // Each of the actual skyline panels has its own building rhythm.
            let h = height * (0.70 + ((k.plot.x * 3 + i * 5) % 7) as f32 * 0.075);
            k.block([a, b, low + 1., low + h, 2.32, 2.37], [0.12, 0.21, 0.26]);
            for y in [low + 2.3, low + 4.1, low + 6.3] {
                if y < low + h - 0.4 {
                    k.block([a + 0.5, a + 0.85, y, y + 0.45, 2.37, 2.40], CREAM);
                }
            }
        }
    }
    for x in [1.0, 7.65, 14.2] {
        k.block([x, x + 0.72, low, high, 2.2, 2.62], OAK);
    }
    for y in [low, 16.7, high - 0.65] {
        k.block([1., 15., y, y + 0.65, 2.2, 2.62], OAK);
    }
    k.block([0.45, 15.55, low - 0.6, low, 1.0, 3.0], EDGE);
}
fn arched_window(k: &mut Kit<'_>) {
    let low = 8.0;
    let shoulder = 18.0;
    k.block([1.2, 14.8, low, shoulder, 1.15, 2.1], DARK);
    k.block([1.7, 14.3, low + 0.55, shoulder, 2.1, 2.22], GLASS);
    k.block(
        [1.7, 14.3, low + 0.55, low + 3.8, 2.22, 2.29],
        [0.48, 0.62, 0.59],
    );
    for i in 0..24 {
        let a = std::f32::consts::PI * i as f32 / 24.;
        let b = std::f32::consts::PI * (i + 1) as f32 / 24.;
        let pos =
            |r: f32, t: f32, z: f32| [8. + r * 6.8 * t.cos(), shoulder + r * 7.9 * t.sin(), z];
        k.face(
            [
                [8., shoulder, 2.22],
                pos(0.92, a, 2.22),
                pos(0.92, b, 2.22),
                [8., shoulder, 2.22],
            ],
            GLASS,
        );
        k.face(
            [
                pos(0.92, a, 2.22),
                pos(1., a, 2.22),
                pos(1., b, 2.22),
                pos(0.92, b, 2.22),
            ],
            EDGE,
        );
        k.face(
            [
                pos(1., a, 1.15),
                pos(1., b, 1.15),
                pos(1., b, 2.22),
                pos(1., a, 2.22),
            ],
            DARK,
        );
    }
    for x in [1.2, 7.8, 14.3] {
        k.block([x, x + 0.5, low, shoulder, 2.22, 2.65], OAK);
    }
    k.block([7.8, 8.3, shoulder, 25.1, 2.22, 2.65], OAK);
    for y in [low, 13.2, 17.55] {
        k.block([1.2, 14.8, y, y + 0.45, 2.22, 2.65], OAK);
    }
    k.block([0.65, 15.35, low - 0.65, low, 1.0, 3.15], EDGE);
}
fn mural(k: &mut Kit<'_>, pp: &[&Plot]) {
    k.block([0.8, 15.2, 9., 24., 1.1, 2.0], DARK);
    k.block([1.5, 14.5, 9.7, 23.3, 2., 2.18], CREAM);
    // The original family picture is the exception to procedural paint:
    // preserve both native picture squares as a framed photograph.
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 1;
    let y = pp[0].row;
    let (u0, _, v0, _) = k.grid.uv(x, y);
    let (_, u1, _, v1) = k.grid.uv(e, y + 1);
    let points = [
        [2., 10.3, 2.19],
        [14., 10.3, 2.19],
        [14., 22.7, 2.19],
        [2., 22.7, 2.19],
    ]
    .map(|p| k.point(p));
    append_quad(
        &mut k.mesh.textured,
        points,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
    for x in [0.8, 14.5] {
        k.block([x, x + 0.65, 9., 24., 2., 2.45], EDGE);
    }
    for y in [9., 23.35] {
        k.block([0.8, 15.2, y, y + 0.65, 2., 2.45], EDGE);
    }
}
fn clock(k: &mut Kit<'_>) {
    // Both native clock-art quarters form one vertical clock. The paired
    // footprint is twice as wide as a single core tile, so compensate x
    // radius to keep the dial round in world space.
    for i in 0..32 {
        let a = std::f32::consts::TAU * i as f32 / 32.;
        let b = std::f32::consts::TAU * (i + 1) as f32 / 32.;
        let p = |r: f32, t: f32, z: f32| [8. + 0.5 * r * t.cos(), 18. + r * t.sin(), z];
        k.face(
            [
                p(5.1, a, 2.1),
                p(5.1, b, 2.1),
                p(5.1, b, 2.72),
                p(5.1, a, 2.72),
            ],
            DARK,
        );
        k.face(
            [
                p(4.55, a, 2.72),
                p(5.1, a, 2.72),
                p(5.1, b, 2.72),
                p(4.55, b, 2.72),
            ],
            BRASS,
        );
        k.face(
            [
                [8., 18., 2.72],
                p(4.55, a, 2.72),
                p(4.55, b, 2.72),
                [8., 18., 2.72],
            ],
            CREAM,
        );
    }
    for (x, y) in [(8., 22.0), (10., 18.), (8., 14.), (6., 18.)] {
        k.block([x - 0.1, x + 0.1, y - 0.2, y + 0.2, 2.72, 2.9], DARK);
    }
    k.block([7.9, 8.1, 17.8, 21.1, 2.72, 2.93], DARK);
    k.block([8., 9.4, 17.7, 18.1, 2.72, 2.97], DARK);
}
#[derive(Clone, Copy)]
enum ShelfFace {
    Books,
    ParcelBins,
    OpenLedger,
    Files,
}

// An envelope is a letter-sized physical front on its actual tray, not a
// repeated painted tile. The folded flap reads cleanly at the native camera.
fn envelope(k: &mut Kit<'_>, [left, right, bottom, top, front]: [f32; 5]) {
    k.block([left, right, bottom, top, front - 0.26, front], MAIL_STOCK);
    let width = right - left;
    let mid = (left + right) * 0.5;
    let fold = bottom + (top - bottom) * 0.36;
    for (x0, x1) in [(left, mid), (mid, right)] {
        let y0 = if x0 == left { top - 0.30 } else { fold };
        let y1 = if x0 == left { fold } else { top - 0.30 };
        k.face(
            [
                [x0 + width * 0.045, y0 - 0.09, front + 0.014],
                [x1 - width * 0.045, y1 - 0.09, front + 0.014],
                [x1 - width * 0.045, y1 + 0.09, front + 0.014],
                [x0 + width * 0.045, y0 + 0.09, front + 0.014],
            ],
            WALNUT,
        );
    }
}

fn book_spines(k: &mut Kit<'_>, left: f32, width: f32, y: f32, band: f32) {
    let books = [
        (0.17, [0.12, 0.33, 0.49]),
        (0.22, [0.66, 0.20, 0.12]),
        (0.14, [0.26, 0.46, 0.59]),
        (0.18, [0.70, 0.44, 0.13]),
        (0.16, [0.25, 0.14, 0.11]),
    ];
    let mut x = left;
    for (i, (w, color)) in books.into_iter().enumerate() {
        let w = width * w;
        let h = band * (0.61 + (i % 3) as f32 * 0.075);
        let depth = 12.2 + (i % 2) as f32 * 0.7;
        k.block([x, x + w, y, y + h, 4.8, depth], color);
        k.block([x + 0.06, x + w - 0.06, y + h - 0.68, y + h - 0.36, depth, depth + 0.11], CREAM);
        x += w + width * 0.025;
    }
}

fn ledger(k: &mut Kit<'_>, [left, right, y, front]: [f32; 4]) {
    let mid = (left + right) * 0.5;
    // Lay an open ledger in its shelf cradle; the two leaf planes are
    // separately recessed and the spine has a real vertical seam.
    k.block([left, right, y, y + 0.44, front - 4.1, front], WALNUT);
    for (a, b) in [(left + 0.17, mid - 0.08), (mid + 0.08, right - 0.17)] {
        k.block([a, b, y + 0.44, y + 0.68, front - 3.87, front - 0.23], LEDGER_PAPER);
        for z in [front - 3.1, front - 2.35, front - 1.60] {
            k.block([a + 0.14, b - 0.14, y + 0.68, y + 0.715, z, z + 0.08], GLASS);
        }
    }
    k.block([mid - 0.08, mid + 0.08, y + 0.44, y + 0.78, front - 4.0, front - 0.12], DARK);
}

fn shelves(k: &mut Kit<'_>, bays: usize, left_face: ShelfFace) {
    let h = 16.0;
    let front = 14.65;
    k.block([0.5, 15.5, 0., 1.25, 0.6, front], DARK);
    k.block([0.8, 15.2, 1.25, h, 0.8, 2.1], WALNUT);
    let span = 14.2 / bays as f32;
    for i in 0..=bays {
        let x = 0.65 + span * i as f32;
        k.block([x, x + 0.55, 1.25, h, 0.6, front], WALNUT);
    }
    for y in [1.25, 7.95, 14.9] {
        k.block([0.5, 15.5, y, y + 0.6, 0.6, front], WALNUT);
        k.block([0.52, 15.48, y + 0.18, y + 0.43, front, front + 0.27], EDGE);
    }
    for row in 0..2 {
        let y = [1.85, 8.55][row];
        for col in 0..bays {
            let x = 1.45 + span * col as f32;
            let width = span - 1.1;
            match (col, row, left_face) {
                // The left half of the upper Minneapolis archive bank holds
                // parcel/letter bins, the right half is its bookcase.
                (0, 1, ShelfFace::ParcelBins) => {
                    for i in 0..2 {
                        let a = x + i as f32 * width * 0.5;
                        let b = a + width * 0.43;
                        k.block([a, b, y, y + 4.2, 5.0, 13.8], OAK);
                        envelope(k, [a + 0.13, b - 0.13, y + 1.0, y + 3.7, 13.87]);
                    }
                }
                (0, 1, ShelfFace::OpenLedger) => ledger(k, [x, x + width, y, 14.05]),
                (0, 1, ShelfFace::Files) => {
                    for i in 0..3 {
                        let a = x + i as f32 * width / 3.;
                        k.block([a, a + width * 0.27, y, y + 4.8, 3.3, 13.35], [0.39, 0.23, 0.15]);
                        k.block([a + 0.08, a + width * 0.27 - 0.08, y + 3.82, y + 4.38, 13.35, 13.48], MAIL_STOCK);
                    }
                }
                _ => book_spines(k, x, width, y, 6.1),
            }
        }
    }
    // Thin shadowed cornice means the top isn't a glowing plywood slab.
    k.block([0.25, 15.75, 15.5, h, 0.35, 14.95], WALNUT);
    k.block([0.42, 15.58, 15.72, 15.98, 14.95, 15.22], EDGE);
}
fn desk(k: &mut Kit<'_>) {
    for x in [0.65, 14.2] {
        for z in [1.0, 13.9] {
            k.block([x, x + 1.1, 0., 7.8, z, z + 1.1], DARK);
        }
    }
    k.block([0.8, 15.2, 4.3, 7.7, 0.8, 14.7], OAK);
    k.block([0.3, 15.7, 7.7, 8.65, 0.4, 15.6], EDGE);
    k.block([0.65, 15.35, 8.65, 8.9, 0.65, 15.35], OAK);
    for x in [1.1, 8.1] {
        k.block([x, x + 6.8, 5.0, 7.2, 14.7, 14.94], DARK);
        k.block([x + 0.28, x + 6.52, 5.32, 6.88, 14.94, 15.0], OAK);
        k.block([x + 2.75, x + 4.0, 5.95, 6.25, 15., 15.35], BRASS);
    }
    // The actual 2D dispatcher worktop has a red document/dispatch tray and
    // a separate pale register, not the lamp which belongs to the far wall.
    // Raised back lip and a pair of upright blue folders give the tray depth.
    k.block([1.8, 7.9, 8.92, 9.24, 2.9, 8.7], [0.63, 0.16, 0.11]);
    k.block([1.8, 2.13, 9.24, 9.66, 2.9, 8.7], DARK);
    k.block([7.57, 7.9, 9.24, 9.66, 2.9, 8.7], DARK);
    k.block([2.13, 7.57, 9.24, 10.0, 2.9, 3.35], WALNUT);
    for (i, x) in [3.0, 5.25].into_iter().enumerate() {
        let h = 10.75 + i as f32 * 0.65;
        k.block([x, x + 1.18, 9.27, h, 3.38, 6.0], [0.15, 0.31, 0.44]);
        k.block([x + 0.12, x + 1.06, h - 0.42, h - 0.15, 6.0, 6.1], CREAM);
    }
    for (i, shift) in [0.0, 0.16, 0.35].into_iter().enumerate() {
        let y = 9.27 + i as f32 * 0.055;
        k.block([2.6 + shift, 7.15, y, y + 0.055, 5.7 + shift, 8.32], CREAM);
    }
    ledger(k, [8.8, 14.0, 8.92, 10.8]);
    k.block([12.9, 13.35, 9.65, 9.95, 7.16, 10.02], [0.35, 0.16, 0.09]);
}
#[derive(Clone, Copy)]
enum CabinetFace {
    MailAndClock,
    Envelope,
    LitLamp,
    SmallShade,
    DispatchTray,
    RecordTray,
}
fn drawer(k: &mut Kit<'_>, [left, right, bottom, top]: [f32; 4], finish: Paint) {
    k.block([left, right, bottom, top, 14.65, 15.0], DARK);
    k.block([left + 0.38, right - 0.38, bottom + 0.42, top - 0.35, 15.0, 15.4], finish);
    let middle = (left + right) * 0.5;
    k.block([middle - 0.76, middle + 0.76, bottom + (top - bottom) * 0.49, bottom + (top - bottom) * 0.60, 15.4, 15.8], BRASS);
}
fn cabinet_base(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0., 1., 0.6, 14.65], DARK);
    k.block([0.8, 15.2, 1., 9.1, 0.8, 14.65], WALNUT);
    k.block([0.4, 15.6, 9.1, 10.1, 0.4, 15.25], WALNUT);
    k.block([0.45, 15.55, 9.71, 10.02, 15.25, 15.58], EDGE);
    drawer(k, [1.5, 14.5, 1.8, 4.7], OAK);
    drawer(k, [1.5, 14.5, 5.0, 8.35], OAK);
}
fn desktop_lamp(k: &mut Kit<'_>, lit: bool) {
    // The source places the pale scalloped lamp at x11 and a smaller
    // brown shade at x12. Keep their proportions and shades distinct.
    let (radius, top, color) = if lit { (4.45, 18.7, LAMP_GLOW) } else { (3.55, 16.6, LAMP_SHADE) };
    k.ring(
        [8., 7.8],
        &[
            (0., 10.1, DARK),
            (2.45, 10.1, BRASS),
            (2.55, 10.46, BRASS),
            (0.55, 10.95, DARK),
            (0.47, top - 2.9, BRASS),
        ],
    );
    // Separate rim, lamp lining, and conical outer shade.
    k.ring(
        [8., 7.8],
        &[
            (radius - 0.45, top - 3.2, DARK),
            (radius, top - 3.2, BRASS),
            (radius, top - 2.86, color),
            (radius * 0.79, top - 1.83, color),
            (radius * 0.34, top, color),
            (radius * 0.26, top + 0.18, BRASS),
            (0., top + 0.18, DARK),
        ],
    );
    // Give the illuminated pale lamp a narrow real golden lower lip.
    if lit {
        k.block([4.5, 11.5, top - 3.18, top - 2.96, 7.65, 8.02], LAMP_GLOW);
    }
}
fn archive_tray(k: &mut Kit<'_>, records: bool) {
    // Each of the real 1x2 deep archive fixtures has the same recognizable
    // mustard mail tray above its two walnut drawers, but different upper
    // equipment: gold-edged dispatch plaque vs two vertical record folders.
    cabinet_base(k);
    k.block([1.2, 14.8, 10.1, 10.55, 8.4, 14.3], FILE_GOLD);
    k.block([1.2, 1.72, 10.55, 11.95, 8.4, 14.3], FILE_RIM);
    k.block([14.28, 14.8, 10.55, 11.95, 8.4, 14.3], FILE_RIM);
    k.block([1.72, 14.28, 10.55, 11.4, 13.85, 14.3], FILE_RIM);
    k.block([2.0, 14.0, 10.55, 10.77, 8.68, 13.72], [0.65, 0.25, 0.065]);
    for (x, z) in [(2.55, 9.03), (5.45, 9.43), (8.35, 8.94)] {
        k.block([x, x + 3.0, 10.78, 10.95, z, z + 3.67], CREAM);
    }
    if records {
        for x in [2.0, 8.3] {
            k.block([x, x + 5.7, 10.1, 16.4, 1.8, 7.2], OAK);
            k.block([x + 0.45, x + 5.25, 10.85, 15.65, 7.2, 7.42], MAIL_STOCK);
            for y in [12.05, 13.05, 14.1] {
                k.block([x + 1.10, x + 4.6, y, y + 0.22, 7.42, 7.57], WALNUT);
            }
        }
        k.block([1.7, 14.2, 16.4, 17.0, 1.5, 7.5], EDGE);
    } else {
        k.block([2.25, 13.75, 10.1, 17.4, 1.65, 7.1], WALNUT);
        k.block([2.72, 13.28, 10.7, 16.92, 7.1, 7.46], FILE_RIM);
        k.block([3.4, 12.6, 11.3, 16.25, 7.46, 7.65], DARK);
        // A raised brass bar and two terminals reproduce the dispatch
        // plaque's visible gold bracket without inventing lettering.
        k.block([4.05, 11.95, 15.15, 15.78, 7.65, 7.85], FILE_GOLD);
        for x in [4.48, 10.8] {
            k.block([x, x + 0.72, 12.35, 15.2, 7.65, 7.85], FILE_RIM);
        }
    }
}
fn cabinet(k: &mut Kit<'_>, fixture: CabinetFace) {
    if matches!(fixture, CabinetFace::DispatchTray | CabinetFace::RecordTray) {
        archive_tray(k, matches!(fixture, CabinetFace::RecordTray));
        return;
    }
    cabinet_base(k);
    match fixture {
        CabinetFace::MailAndClock => {
            k.block([1.4, 7.3, 10.1, 14.5, 2.5, 10.8], OAK);
            envelope(k, [2.0, 6.7, 10.7, 13.8, 10.88]);
            // A cream square-front mantel clock shares the native shelf
            // with cobalt binders tucked to its left.
            k.block([9.5, 14.2, 10.1, 16.5, 2.3, 9.4], [0.16, 0.27, 0.34]);
            k.block([9.85, 13.85, 10.65, 15.95, 9.4, 9.55], LAMP_GLOW);
            k.block([11.76, 11.99, 13.25, 15.0, 9.55, 9.69], DARK);
            k.block([11.76, 12.95, 13.15, 13.4, 9.55, 9.70], DARK);
            for x in [8.1, 8.8] {
                k.block([x, x + 0.56, 10.1, 13.15, 10.1, 13.5], GLASS);
            }
        }
        CabinetFace::Envelope => {
            k.block([2.3, 13.7, 10.1, 15.55, 2.0, 11.85], OAK);
            envelope(k, [3.4, 12.6, 10.8, 14.6, 11.93]);
        }
        CabinetFace::LitLamp => desktop_lamp(k, true),
        CabinetFace::SmallShade => desktop_lamp(k, false),
        CabinetFace::DispatchTray | CabinetFace::RecordTray => unreachable!(),
    }
}
fn bed(k: &mut Kit<'_>) {
    for x in [0.7, 14.2] {
        for z in [0.7, 14.2] {
            k.block([x, x + 0.8, 0., 1.6, z, z + 0.8], DARK);
        }
    }
    k.block([0.4, 15.6, 1.6, 3.0, 0.4, 15.6], OAK);
    k.block([0.75, 15.25, 3., 4.9, 0.7, 15.3], CREAM);
    k.block([0.9, 15.1, 4.9, 6.3, 4.6, 15.3], [0.27, 0.44, 0.33]);
    for i in 0..4 {
        let z = 5.2 + i as f32 * 2.3;
        k.block([1.0, 15., 6.30, 6.38, z, z + 0.25], [0.49, 0.62, 0.42]);
    }
    for x in [1.5, 8.5] {
        k.block([x, x + 6., 4.9, 6.1, 1.2, 4.6], CREAM);
        k.block([x + 0.4, x + 5.6, 6.1, 6.35, 1.6, 4.2], [0.91, 0.82, 0.64]);
    }
    k.block([0.25, 15.75, 1.3, 9., 0.1, 0.9], OAK);
    k.block([0.25, 15.75, 8.65, 9.25, 0.0, 1.05], EDGE);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    if plans()[first.plan].map != NAME {
        return;
    }
    for x in 0..14 {
        let Some(pp) = owned(mesh, g, plots, x, 0, 1, 1, b"j") else {
            continue;
        };
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        rear(&mut k);
        match x {
            1..=4 => glass(&mut k, true),

            _ => {}
        }
        mark(&mut k, start, tex);
    }
    if let Some(pp) = owned(mesh, g, plots, 11, 0, 2, 1, b"j") {
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        arched_window(&mut k);
        mark(&mut k, start, tex);
    }
    for (x, clock_face) in [(6, false), (8, true)] {
        if let Some(pp) = owned(mesh, g, plots, x, 0, 2, 1, b"j") {
            let start = mesh.solid.positions.len();
            let tex = mesh.textured.positions.len();
            let mut k = kit(mesh, g, &pp);
            if clock_face {
                clock(&mut k)
            } else {
                mural(&mut k, &pp)
            }
            mark(&mut k, start, tex);
        }
    }
    for (x, z, w, h, roles, face) in [
        (0, 1, 2, 1, b"s".as_slice(), ShelfFace::Files),
        (8, 1, 2, 1, b"b".as_slice(), ShelfFace::ParcelBins),
        (8, 3, 2, 1, b"b".as_slice(), ShelfFace::OpenLedger),
        (13, 1, 1, 1, b"b".as_slice(), ShelfFace::Books),
    ] {
        let Some(pp) = owned(mesh, g, plots, x, z, w, h, roles) else {
            continue;
        };
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        shelves(&mut k, w, face);
        mark(&mut k, start, tex);
    }
    for (x, z, w, h, roles, fixture) in [
        (8, 2, 2, 1, b"c".as_slice(), CabinetFace::MailAndClock),
        (10, 1, 1, 1, b"h".as_slice(), CabinetFace::Envelope),
        (11, 1, 1, 1, b"l".as_slice(), CabinetFace::LitLamp),
        (12, 1, 1, 1, b"l".as_slice(), CabinetFace::SmallShade),
        (10, 2, 1, 2, b"q".as_slice(), CabinetFace::DispatchTray),
        (13, 2, 1, 2, b"q".as_slice(), CabinetFace::RecordTray),
    ] {
        let Some(pp) = owned(mesh, g, plots, x, z, w, h, roles) else {
            continue;
        };
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        cabinet(&mut k, fixture);
        mark(&mut k, start, tex);
    }
    if let Some(pp) = owned(mesh, g, plots, 1, 3, 2, 2, b"d") {
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        desk(&mut k);
        mark(&mut k, start, tex);
    }
    if let Some(pp) = owned(mesh, g, plots, 12, 6, 2, 2, b"e") {
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        bed(&mut k);
        mark(&mut k, start, tex);
    }
}

#[cfg(test)]
#[test]
fn dispatcher_home_owns_only_authentic_blocked_footprints_and_preserves_staging() {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    let p = plans().iter().find(|p| p.map == NAME).unwrap();
    // Exact installed Minneapolis expansion, independently enumerated from
    // the 7x4 materializer and original collision table.
    assert_eq!((p.width, p.height), (14, 8));
    let (w, h) = (p.width * 2, p.height * 2);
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
            let (x, z) = (i % w, i / w);
            VisualTile {
                column: x as u32,
                row: z as u32,
                source: VisualTileSource {
                    tileset_id: p.bank.as_str().into(),
                    metatile_id: p.cell(x / 2, z / 2).unwrap().0,
                    subtile_column: (x % 4) as u8,
                    subtile_row: (z % 4) as u8,
                    tile_index: 0,
                },
                texture: Default::default(),
                animation_frames: None,
                priority: false,
            }
        })
        .collect::<Vec<_>>();
    let f = VisualWorldFrame {
        map_id: NAME.into(),
        source_map_size_core_tiles: Some(UVec2::new(14, 8)),
        grid_origin: IVec2::ZERO,
        boundary_warps: vec![IVec2::new(5, 7), IVec2::new(6, 7), IVec2::new(5, 6)].into(),
        ..Default::default()
    };
    let mut reserved = vec![false; w * h];
    let resolved = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    let expected = [0..14, 0..2].iter().map(|r| r.len()).sum::<usize>() + 6 + 4 + 6 + 2 + 4;
    assert_eq!(resolved.len(), expected);
    for (x, z) in [
        (5, 6),
        (5, 7),
        (6, 7),
        (6, 3),
        (7, 3),
        (7, 4),
        (6, 4),
        (6, 5),
        (7, 5),
    ] {
        assert!(!resolved.iter().any(|v| v.x == x && v.z == z));
    }
    let mut mesh = TerrainMeshData {
        authored_cells: vec![None; w * h],
        footing_heights: vec![0.; w * h],
        ..Default::default()
    };
    let mut claimed = vec![false; w * h];
    super::append(&mut mesh, &g, &resolved, &mut claimed);
    assert_eq!(claimed.iter().filter(|&&v| v).count(), expected * 4);
    assert!(mesh.footing_heights.iter().all(|&v| v == 0.));
    assert!(
        mesh.solid
            .positions
            .iter()
            .all(|p| p.iter().all(|v| v.is_finite()))
    );
    assert!(mesh.solid.cutaway_ranges.len() >= 26);
    assert!(
        !mesh.textured.positions.is_empty(),
        "native family photograph must remain framed"
    );
    // The actual 16px quarter art separates the envelope/clock shelves,
    // paired lamps, open ledger and two deep yellow mail trays. Assert
    // material at its original coordinate (not simply total mesh size).
    // These are real box tops/faces, so their solid mesh color is exact.
    let has_paint = |[x, z]: [usize; 2], material: Paint| {
        let (west, _, north, _) = g.bounds(x * 2, z * 2);
        let (_, east, _, south) = g.bounds(x * 2 + 1, z * 2 + 1);
        mesh.solid
            .positions
            .iter()
            .zip(&mesh.solid.colors)
            .any(|(&[vx, vy, vz], color)| {
                vx > west && vx < east && vz > north && vz < south
                    && vy > 8.
                    && color[..3] == material
            })
    };
    assert_eq!(p.cell(10, 1), Some((0x09, b'h')));
    assert_eq!(p.cell(11, 1), Some((0x09, b'l')));
    assert_eq!(p.cell(12, 1), Some((0x09, b'l')));
    assert_eq!(p.cell(8, 3), Some((0x42, b'b')));
    assert_eq!(p.cell(10, 3), Some((0x0b, b'q')));
    assert_eq!(p.cell(13, 3), Some((0x0a, b'q')));
    assert!(has_paint([8, 1], MAIL_STOCK));
    assert!(has_paint([10, 1], MAIL_STOCK));
    assert!(has_paint([8, 3], LEDGER_PAPER));
    assert!(has_paint([11, 1], LAMP_GLOW));
    assert!(has_paint([12, 1], LAMP_SHADE));
    assert!(!has_paint([12, 1], LAMP_GLOW), "small brown shade is not a second pale lamp");
    assert!(has_paint([10, 3], FILE_GOLD));
    assert!(has_paint([13, 3], FILE_GOLD));
    assert!(has_paint([13, 2], MAIL_STOCK), "right archive retains its labeled record folders");
    assert!(!has_paint([10, 2], MAIL_STOCK), "left archive uses the source gold bracket, not duplicated folders");
    assert!(!has_paint([1, 3], LAMP_GLOW), "the dispatch worktop does not borrow the far-wall lamp");
    for (position, color) in mesh.solid.positions.iter().zip(&mesh.solid.colors) {
        if position[1] <= 8.
            || ![FILE_GOLD, FILE_RIM, MAIL_STOCK, LEDGER_PAPER, LAMP_GLOW, LAMP_SHADE]
                .iter()
                .any(|material| color[..3] == *material)
        {
            continue;
        }
        let column = ((position[0] - g.origin_x) / g.tile_width).floor() as usize;
        let row = ((position[2] - g.origin_z) / g.tile_height).floor() as usize;
        assert!(column < w && row < h && claimed[row * w + column],
            "source-specific furniture must not project into an unclaimed aisle");
    }
    // A single altered source subtile invalidates all four native desk
    // quarters, leaving fallback ownership available for the older edition.
    tiles[6 * w + 2].source.metatile_id ^= 1;
    let mut reserved = vec![false; w * h];
    let changed = super::resolve(&f, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
    assert_eq!(changed.len(), expected - 4);
    assert!(
        !changed
            .iter()
            .any(|v| (1..3).contains(&v.x) && (3..5).contains(&v.z))
    );
}
