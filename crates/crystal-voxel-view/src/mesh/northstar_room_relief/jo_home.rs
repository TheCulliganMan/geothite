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
fn shelves(k: &mut Kit<'_>, tall: bool) {
    let h = if tall { 25. } else { 16. };
    let front = 15.4;
    k.block([0.5, 15.5, 0., 1.5, 0.6, front], DARK);
    k.block([0.8, 15.2, 1.5, h, 0.8, 3.1], DARK);
    for x in [0.5, 7.65, 14.65] {
        k.block([x, x + 0.85, 1.5, h, 0.6, front], OAK);
    }
    let rows = if tall { 3 } else { 2 };
    let band = (h - 3.4) / rows as f32;
    for r in 0..=rows {
        let y = 1.5 + band * r as f32;
        k.block([0.5, 15.5, y, y + 0.7, 0.6, front], EDGE);
        if r == rows {
            break;
        }
        for col in 0..2 {
            let mut x = 1.65 + col as f32 * 7.0;
            for (i, (width, color)) in [
                (0.73, [0.29, 0.38, 0.29]),
                (1.05, [0.52, 0.23, 0.13]),
                (0.63, [0.22, 0.30, 0.43]),
                (0.85, [0.68, 0.53, 0.30]),
                (1.10, [0.32, 0.22, 0.18]),
            ]
            .into_iter()
            .enumerate()
            {
                let bh = band * (0.58 + (i % 3) as f32 * 0.09);
                let depth = 10.8 + (i % 2) as f32 * 1.0;
                k.block([x, x + width, y + 0.70, y + 0.7 + bh, 5.0, depth], color);
                k.block(
                    [
                        x + 0.08,
                        x + width - 0.06,
                        y + 1.25,
                        y + 1.65,
                        depth + 0.02,
                        depth + 0.13,
                    ],
                    CREAM,
                );
                x += width + 0.12;
            }
        }
    }
    k.block([0.25, 15.75, h - 0.9, h, 0.35, 15.65], EDGE);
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
    // Three distinct objects on the worktop: open freight papers, a ledger
    // and a dimensional brass desk lamp. No raster plaque on the worktop.
    for (i, z) in [6.1, 6.35, 6.58].into_iter().enumerate() {
        let y = 8.92 + i as f32 * 0.06;
        k.block(
            [2.0, 8.2, y, y + 0.06, 2.3 + i as f32 * 0.12, z + 4.2],
            CREAM,
        );
    }
    for z in [3.9, 5.0, 6.1, 7.2, 8.3] {
        k.block([2.6, 6.5, 9.10, 9.13, z, z + 0.12], [0.28, 0.25, 0.19]);
    }
    k.block([9.0, 13.6, 8.94, 9.45, 8.1, 13.4], [0.24, 0.38, 0.29]);
    k.block([9.2, 13.4, 9.45, 9.7, 8.35, 13.18], CREAM);
    k.block([9.0, 13.6, 9.7, 9.88, 8.1, 13.4], [0.24, 0.38, 0.29]);
    k.ring(
        [12., 3.7],
        &[
            (0., 8.9, DARK),
            (2., 8.9, BRASS),
            (2.0, 9.35, BRASS),
            (0.44, 9.53, DARK),
            (0.42, 14.0, BRASS),
        ],
    );
    k.ring(
        [12., 3.7],
        &[
            (2.9, 13.3, CREAM),
            (2.45, 15.2, [0.70, 0.49, 0.24]),
            (0.9, 16.2, CREAM),
            (0., 16.2, BRASS),
        ],
    );
}
fn cabinet(k: &mut Kit<'_>, lamp: bool) {
    k.block([0.6, 15.4, 0., 1., 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 1., 9.1, 0.8, 15.2], OAK);
    k.block([0.4, 15.6, 9.1, 10.1, 0.4, 15.6], EDGE);
    for y in [2.1, 5.5] {
        k.block([1.5, 14.5, y, y + 2.8, 15.2, 15.4], DARK);
        k.block([2., 14., y + 0.35, y + 2.45, 15.4, 15.55], OAK);
        k.block([6.9, 9.1, y + 1.2, y + 1.55, 15.55, 15.85], BRASS);
    }
    if lamp {
        k.ring(
            [8., 7.8],
            &[
                (0., 10.1, DARK),
                (3., 10.1, BRASS),
                (3.2, 10.5, BRASS),
                (0.65, 11.0, DARK),
                (0.65, 15.2, BRASS),
            ],
        );
        k.ring(
            [8., 7.8],
            &[
                (4.5, 14.6, CREAM),
                (4.2, 16.0, CREAM),
                (1.9, 18.5, [0.71, 0.49, 0.22]),
                (0., 18.6, BRASS),
            ],
        );
    } else {
        k.block([2.8, 10.6, 10.13, 10.65, 3.3, 9.1], [0.30, 0.38, 0.27]);
        k.block([3., 10.4, 10.65, 10.9, 3.5, 8.9], CREAM);
        k.block([2.8, 10.6, 10.9, 11.15, 3.3, 9.1], [0.30, 0.38, 0.27]);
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
    for (x, z, w, h, roles) in [
        (0, 1, 2, 1, b"s".as_slice()),
        (8, 1, 2, 1, b"b".as_slice()),
        (8, 3, 2, 1, b"b".as_slice()),
        (13, 1, 1, 1, b"b".as_slice()),
    ] {
        let Some(pp) = owned(mesh, g, plots, x, z, w, h, roles) else {
            continue;
        };
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        shelves(&mut k, false);
        mark(&mut k, start, tex);
    }
    for (x, z, w, h, roles, lamp) in [
        (8, 2, 2, 1, b"c".as_slice(), false),
        (10, 1, 1, 1, b"h".as_slice(), false),
        (11, 1, 1, 1, b"l".as_slice(), false),
        (12, 1, 1, 1, b"l".as_slice(), true),
        (10, 2, 1, 2, b"q".as_slice(), false),
        (13, 2, 1, 2, b"q".as_slice(), false),
    ] {
        let Some(pp) = owned(mesh, g, plots, x, z, w, h, roles) else {
            continue;
        };
        let start = mesh.solid.positions.len();
        let tex = mesh.textured.positions.len();
        let mut k = kit(mesh, g, &pp);
        cabinet(&mut k, lamp);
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
