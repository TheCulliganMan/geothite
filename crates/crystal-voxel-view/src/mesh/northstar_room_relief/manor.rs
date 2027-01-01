//! Manor's named painted fixtures are distinct whole objects, not one
//! vessel/cabinet for each raw 16px source square. Upper architecture and
//! framed portraits sample the actual native illustrated wall art.
use super::*;
#[path = "estate.rs"]
mod estate;
#[path="manor_trunks.rs"]
mod manor_trunks;
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if !plans()[k.plot.plan].map.starts_with("MnDuluthManor") {
        return false;
    }
    if !matches!(
        role,
        b'n' | b'm'
            | b'k'
            | b'f'
            | b'g'
            | b'r'
            | b'i'
            | b'u'
            | b'o'
            | b'p'
            | b'q'
            | b'O'
            | b'v'
            | b'w'
            | b'T'
    ) {
        return false;
    }
    // Continuous analytic timber beneath the exact solid source footprint.

    true
}
fn own(mesh: &TerrainMeshData, g: &GridGeometry, p: &Plot) -> bool {
    p.indices(g.width)
        .iter()
        .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
}
fn rect<'a>(
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    plots: &'a [Plot],
    role: u8,
    x: usize,
    z: usize,
    w: usize,
    h: usize,
) -> Option<Vec<&'a Plot>> {
    let pp: Vec<_> = plots
        .iter()
        .filter(|p| {
            p.role == role
                && (x..x + w).contains(&p.x)
                && (z..z + h).contains(&p.z)
                && own(mesh, g, p)
        })
        .collect();
    (pp.len() == w * h).then_some(pp)
}
fn kit<'a>(mesh: &'a mut TerrainMeshData, g: &'a GridGeometry, pp: &[&Plot], f: Finish) -> Kit<'a> {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 2;
    let y = pp.iter().map(|p| p.row).min().unwrap();
    let s = pp.iter().map(|p| p.row).max().unwrap() + 2;
    let (w, _, n, _) = g.bounds(x, y);
    let (_, e, _, s) = g.bounds(e - 1, s - 1);
    Kit {
        mesh,
        grid: g,
        plot: *pp[0],
        p: f,
        origin: [w, n],
        scale: [(e - w) / 16., g.tile_height / 8., (s - n) / 16.],
    }
}
fn full_front(k: &mut Kit<'_>, pp: &[&Plot], low: f32, high: f32, forward: f32, margin: f32) {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 1;
    let y = pp.iter().map(|p| p.row).min().unwrap();
    let s = pp.iter().map(|p| p.row).max().unwrap() + 1;
    let (u0, _, v0, _) = k.grid.uv(x, y);
    let (_, u1, _, v1) = k.grid.uv(e, s);
    let pts = [
        [margin, low, forward],
        [16. - margin, low, forward],
        [16. - margin, high, forward],
        [margin, high, forward],
    ]
    .map(|p| k.point(p));
    append_quad(
        &mut k.mesh.textured,
        pts,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}
fn walnut(k: &mut Kit<'_>, pp: &[&Plot]) {
    let f = k.p;
    // Two source rows become one real upright carved wall. Its 3D thickness
    // is on the blocked side of the chamber, leaving the moving aisle clear.
    k.block([0., 16., 0., 1.5, 14., 16.], f.dark);
    k.block([0., 16., 1.5, 25., 14., 15.65], f.body);
    k.block([0., 16., 25., 26.8, 13.5, 16.], f.edge);
    let _ = pp;
    for (a, b) in [(0.65, 7.65), (8.35, 15.35)] {
        k.block([a, b, 2.2, 11.4, 15.65, 15.76], f.dark);
        k.block(
            [a + 0.55, b - 0.55, 2.9, 10.7, 15.76, 15.90],
            [0.32, 0.15, 0.09],
        );
        k.block([a, b, 12.4, 23.4, 15.65, 15.76], f.dark);
        k.block(
            [a + 0.55, b - 0.55, 13.0, 22.8, 15.76, 15.90],
            [0.36, 0.18, 0.10],
        );
    }
    for y in [1.65, 11.65, 23.65] {
        k.block([0., 16., y, y + 0.45, 15.6, 16.0], f.edge);
    }
}
fn candle(k: &mut Kit<'_>, rear: bool) {
    let f = k.p;
    let brass = [0.71, 0.43, 0.17];
    let cream = [0.94, 0.79, 0.51];
    let fire = [1., 0.77, 0.26];
    let z = if rear { 13. } else { 8. };
    let base = if rear { 9. } else { 11. };
    if rear {
        // High wall applique and wood bridge behind the real candelabrum.
        k.block([0., 16., 0., 25., 10.0, 11.2], f.body);
        k.block([0., 16., 25., 26.8, 9.7, 11.4], f.edge);
        k.block([4.5, 11.5, 7.8, 21., 11.2, 11.7], f.dark);
        k.block([7.2, 8.8, 9., 10.5, 11.4, 13.3], f.edge);
    } else {
        k.ring(
            [8., z],
            &[
                (3.1, 0., f.dark),
                (3.75, 0.7, brass),
                (2.9, 1.3, f.edge),
                (1.4, 2., brass),
                (0.62, 3., f.edge),
                (0.51, 8.9, brass),
                (1.28, 9.75, f.edge),
                (0.75, base, brass),
                (0., base, brass),
            ],
        );
    }
    k.ring(
        [8., z],
        &[
            (0.62, base, brass),
            (0.54, base + 5.0, brass),
            (1.0, base + 5.7, f.edge),
            (0.62, base + 7.0, brass),
            (0., base + 7.0, brass),
        ],
    );
    k.block(
        [3.1, 12.9, base + 4., base + 4.52, z - 0.38, z + 0.38],
        brass,
    );
    for (i, x) in [3.35, 8., 12.65].into_iter().enumerate() {
        let h = base + if i == 1 { 7.2 } else { 5.8 };
        k.block(
            [x - 0.20, x + 0.20, base + 4.2, h, z - 0.20, z + 0.20],
            brass,
        );
        k.ring(
            [x, z],
            &[
                (0.9, h - 0.25, brass),
                (1.35, h, f.edge),
                (0.63, h + 0.4, cream),
                (0.56, h + 2.4, cream),
                (0.35, h + 2.6, f.dark),
                (0., h + 2.6, f.dark),
            ],
        );
        k.ring(
            [x, z],
            &[
                (0.35, h + 2.6, fire),
                (0.63, h + 3.15, [1., 0.56, 0.10]),
                (0.22, h + 3.9, fire),
                (0., h + 4.15, [1., 0.88, 0.53]),
            ],
        );
    }
}
fn clock(k: &mut Kit<'_>, _pp: &[&Plot]) {
    signature::clock(k);
}
fn portrait(k: &mut Kit<'_>, pp: &[&Plot]) {
    let f = k.p;
    k.block([0.4, 15.6, 0., 1.6, 14., 16.], f.dark);
    let tall = pp.len() > 4;
    let hi = if tall { 26.5 } else { 25. };
    k.block([0.2, 15.8, 1.6, hi, 13.8, 16.], f.body);
    full_front(k, pp, 2.0, hi - 1.0, 16.002, 0.65);
    for x in [0.3, 15.2] {
        k.block([x, x + 0.5, 1.8, hi - 0.7, 15.9, 16.], f.edge);
    }
    k.block([0.2, 15.8, hi, hi + 0.7, 13.4, 16.], f.edge);
}
fn display(k: &mut Kit<'_>, pp: &[&Plot]) {
    let f = k.p;
    k.block([0.4, 15.6, 0., 1.3, 0.4, 15.6], f.dark);
    k.block([0.8, 15.2, 1.3, 5.6, 1., 15.], f.body);
    k.block([0.3, 15.7, 5.6, 6.35, 0.3, 15.7], f.edge);
    for x in [0.8, 14.5] {
        for z in [0.8, 14.5] {
            k.block([x, x + 0.65, 6.35, 13.6, z, z + 0.65], f.edge);
        }
    }
    k.block([0.3, 15.7, 13.6, 14.35, 0.3, 15.7], f.cap);
    // The authentic cabinet illustration fills a thin framed front panel.
    k.block([1.3, 14.7, 6.4, 13.6, 14.5, 14.75], f.dark);
    full_front(k, pp, 1.55, 13.5, 14.78, 1.0);
}
fn crib(k: &mut Kit<'_>) {
    let f = k.p;
    for x in [1., 13.5] {
        for z in [1., 13.5] {
            k.block([x, x + 1.1, 0., 10.8, z, z + 1.1], f.edge);
        }
    }
    k.block([1.5, 14.6, 1.8, 3.5, 1.5, 14.6], f.body);
    k.block([2., 14., 3.5, 4.5, 2., 14.], f.glow);
    for z in [1.2, 14.0] {
        for x in [3., 5., 7., 9., 11., 13.] {
            k.block([x, x + 0.36, 4.5, 10.3, z, z + 0.5], f.body);
        }
        k.block([0.8, 15.1, 10.2, 10.8, z, z + 0.5], f.edge);
    }
    for x in [1.2, 14.0] {
        k.block([x, x + 0.5, 10.2, 10.8, 0.8, 15.1], f.edge);
    }
}
fn horse(k: &mut Kit<'_>) {
    let f = k.p;
    // The rocking toy rests on two curved wooden runners; carve the chest,
    // head and saddle from its actual 2x2 source footprint.
    for z in [5., 11.] {
        for (x, y) in [
            (2., 1.5),
            (4., 0.6),
            (6., 0.25),
            (8., 0.25),
            (10., 0.6),
            (12., 1.5),
        ] {
            k.block([x, x + 2.0, y, y + 0.6, z, z + 0.55], f.edge);
        }
    }
    for x in [4., 10.] {
        for z in [6.2, 9.3] {
            k.block([x, x + 0.9, 1., 6.0, z, z + 0.9], f.body);
        }
    }
    k.ring(
        [8., 8.],
        &[
            (3.25, 5.7, f.body),
            (3.8, 6.4, f.cap),
            (3.4, 8.6, f.body),
            (2.3, 9.2, f.edge),
            (0., 9.3, f.edge),
        ],
    );
    k.block([3.0, 5.75, 7.5, 12., 6.5, 9.5], f.cap);
    k.block([1.75, 4.35, 9.0, 10.8, 6.8, 9.2], f.body);
    k.block([3.3, 3.85, 12., 13.3, 7.1, 7.65], f.dark);
    k.block([3.3, 3.85, 12., 13.3, 8.35, 8.9], f.dark);
    k.block([8., 10.5, 9.1, 9.6, 6.9, 9.1], f.dark);
}
fn haunt(k: &mut Kit<'_>) {
    let f = k.p;
    k.block([1., 15., 0., 1.5, 1., 15.], f.dark);
    k.block([2., 14., 1.5, 3.2, 2., 14.], f.body);
    let spectral = [0.28, 0.78, 0.85];
    k.ring(
        [8., 8.],
        &[
            (5.2, 3.2, f.dark),
            (5.3, 4.1, f.edge),
            (3.2, 4.6, spectral),
            (3.8, 8.2, spectral),
            (2.0, 11.0, [0.58, 0.91, 1.]),
            (0., 13.3, [0.83, 0.97, 1.]),
        ],
    );
}
fn veneer(k: &mut Kit<'_>, [x0, x1, z0, z1]: [f32; 4], h: f32) {
    // Polished oak/burl veneer: irregular thin inlays alternate lengths on
    // the actual upper planes, without separate raised geometry or Z fighting.
    for (i, z) in [0.13, 0.26, 0.41, 0.61, 0.79, 0.87].into_iter().enumerate() {
        let z = z0 + (z1 - z0) * z;
        let a = x0 + (x1 - x0) * (0.07 + (i % 3) as f32 * 0.08);
        let b = x1 - (x1 - x0) * (0.11 + (i % 4) as f32 * 0.07);
        k.face(
            [
                [a, h + 0.006, z],
                [a, h + 0.006, z + 0.08],
                [b, h + 0.006, z + 0.09],
                [b, h + 0.006, z],
            ],
            if i % 2 == 0 {
                [0.40, 0.19, 0.11]
            } else {
                [0.22, 0.10, 0.065]
            },
        );
    }
}
fn cap(k: &mut Kit<'_>, lo: f32, hi: f32, [x0, x1, z0, z1]: [f32; 4]) {
    let inlay = [0.56, 0.29, 0.13];
    let dark = [0.25, 0.10, 0.06];
    let a = [[x0, lo, z0], [x1, lo, z0], [x1, lo, z1], [x0, lo, z1]];
    let b = [
        [x0 + 0.40, hi, z0 + 0.40],
        [x1 - 0.40, hi, z0 + 0.40],
        [x1 - 0.40, hi, z1 - 0.40],
        [x0 + 0.40, hi, z1 - 0.40],
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        k.face([a[i], b[i], b[j], a[j]], inlay);
    }
    k.face([b[0], b[3], b[2], b[1]], dark);
    veneer(k, [x0 + 0.45, x1 - 0.45, z0 + 0.45, z1 - 0.45], hi);
}
// The railing follows the long axis of the divider. Continuous caps
// and recessed balusters leave a clear view into the other rooms.
fn partition(k: &mut Kit<'_>, vertical: bool) {
    let side = if vertical { stacks::Aisle::East } else { stacks::Aisle::South };
    let walnut = [0.212, 0.068, 0.033];
    let oak = [0.42, 0.139, 0.065];
    let gilt = [0.86, 0.486, 0.126];
    let mut beam = |b, c| side.block(k, b, c);
    beam([0., 16., 0., 1.45, 3.65, 12.35], walnut);
    beam([0., 16., 1.45, 4.85, 5.2, 10.8], oak);
    beam([0., 16., 4.85, 5.48, 4.6, 11.4], gilt);
    beam([0., 16., 5.48, 6.07, 4.4, 11.6], walnut);
    for i in 0..6 {
        let x = 1.75 + i as f32 * 2.5;
        beam([x - 0.31, x + 0.31, 6.07, 13., 7.47, 8.53], walnut);
        for y in [6.5, 11.5] {
            beam([x - 0.51, x + 0.51, y, y + 0.68, 7.2, 8.8], oak);
        }
        beam([x - 0.46, x + 0.46, 8.62, 9.45, 7.36, 8.64], gilt);
    }
    beam([0., 16., 12.96, 14.1, 6.1, 9.9], oak);
    beam([0., 16., 14.1, 14.6, 5.89, 10.11], gilt);
    for (a, b) in [(0., 1.15), (14.85, 16.)] {
        beam([a, b, 1.45, 15.44, 5.55, 10.45], walnut);
        beam([a, b, 15.44, 16.24, 5.28, 10.72], gilt);
    }
}


// The native north perimeter is a continuous first row of authored wall,
// organ, sconce, art-glass, portrait and shaft source quarters. Previously
// only the freestanding modeled/art fixtures supplied the rear silhouette,
// leaving a black void between their backs and at their different heights.
// The backing here stays on that exact rear row, BEHIND every visible front.
// A shallow cutaway remains open overhead and at both sides.
fn rear_architecture(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot], p: &Plan) {
    if !matches!(
        p.map.as_str(),
        "MnDuluthManorHall" | "MnDuluthManorGallery" | "MnDuluthManorAttic"
    ) {
        return;
    }
    let f = finish(&p.style);
    for &plot in plots {
        if plot.z != 0
            || !matches!(plot.role, b'n' | b'v' | b'O' | b'm' | b'k' | b'f' | b'T')
            || !own(mesh, g, &plot)
        {
            continue;
        }
        let (w, _, n, _) = g.bounds(plot.column, plot.row);
        let (_, e, _, s) = g.bounds(plot.column + 1, plot.row + 1);
        let start = mesh.solid.positions.len();
        let mut k = Kit {
            mesh,
            grid: g,
            plot,
            p: f,
            origin: [w, n],
            scale: [(e - w) / 16., g.tile_height / 8., (s - n) / 16.],
        };
        // The original stairs remain open below the lintel. No added wall,
        // even a paper-thin one, may close the north stair shaft.
        let shaft = match p.map.as_str() {
            "MnDuluthManorHall" => plot.x == 20,
            "MnDuluthManorGallery" => matches!(plot.x, 2 | 20),
            "MnDuluthManorAttic" => plot.x == 2,
            _ => false,
        };
        let bottom = if shaft { 29.5 } else { 0. };
        // A continuous matte wall course with a quiet dark ochre upper field.
        // Solid backing is narrower than the organ's rear inset; the front
        // windows, paintings, clock, organ and sconces remain unchanged.
        let plaster = [0.28, 0.21, 0.18];
        let wainscot = [0.25, 0.12, 0.075];
        let oak = [0.37, 0.18, 0.095];
        let trim = [0.48, 0.28, 0.14];
        if !shaft {
            k.block([0., 16., bottom, 23.5, 0., 0.035], wainscot);
        }
        k.block([0., 16., 23.5_f32.max(bottom), 39., 0., 0.035], plaster);
        // Slim picture rail and continuous three-course crown above the
        // tallest modeled display (organ 33.5). They join across the actual
        // source cell edges, without covering any artwork face.
        if !shaft {
            k.block([0., 16., 23.5, 24.0, 0.035, 0.11], oak);
        }
        k.block([0., 16., 36.7, 37.05, 0.035, 0.18], oak);
        k.block([0., 16., 37.05, 37.35, 0.035, 0.25], trim);
        k.block([0., 16., 37.35, 39.0, 0.035, 0.32], oak);
        k.block([0., 16., 39.0, 39.35, 0.0, 0.37], wainscot);
        // Narrow framing on alternate bays, only behind the display group.
        if plot.x % 2 == 0 && !shaft {
            k.block([0.25, 0.82, 24.0, 36.7, 0.035, 0.12], oak);
        }
        k.mesh
            .solid
            .cutaway_ranges
            .push(start..k.mesh.solid.positions.len());
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let p = &plans()[first.plan];
    if !p.map.starts_with("MnDuluthManor") {
        return;
    }
    rear_architecture(mesh, g, plots, p);
    let f = finish(&p.style);
    // Actual paired shafts: floor 1/2 use x20, floor 2/3 x2.
    // The walkable warp and landing at y2/y3 are NOT owned here.
    let shafts: &[(usize, u8, bool)] = match p.map.as_str() {
        "MnDuluthManorHall" => &[(20, b'T', true)],
        "MnDuluthManorGallery" => &[(2, b'T', true), (20, b'n', false)],
        "MnDuluthManorAttic" => &[(2, b'n', false)],
        _ => &[],
    };
    let mut modeled_shafts = Vec::new();
    for &(x, role, up) in shafts {
        if let Some(pp) = rect(mesh, g, plots, role, x, 0, 1, 2) {
            let start = mesh.solid.positions.len();
            signature::stair_head(&mut kit(mesh, g, &pp, f), up);
            mesh.solid
                .cutaway_ranges
                .push(start..mesh.solid.positions.len());
            modeled_shafts.push(x);
        }
    }
    // The original hall's west-parlor divider is four solid by two solid
    // native squares. Its hearth faces the existing southern parlor, backed
    // by the existing dividing wall rather than claiming a new obstruction.
    let mut hearth = false;
    if p.map == "MnDuluthManorHall" {
        if let Some(pp) = rect(mesh, g, plots, b'q', 2, 8, 4, 2) {
            let sb = mesh.solid.positions.len();
            let tb = mesh.textured.positions.len();
            signature::fireplace(&mut kit(mesh, g, &pp, f));
            mesh.solid
                .cutaway_ranges
                .push(sb..mesh.solid.positions.len());
            mesh.textured
                .cutaway_ranges
                .push(tb..mesh.textured.positions.len());
            hearth = true;
        }
    }
    for x in 0..p.width {
        if modeled_shafts.contains(&x) {
            continue;
        }
        if let Some(pp) = rect(mesh, g, plots, b'n', x, 0, 1, 2) {
            let sb = mesh.solid.positions.len();
            let tb = mesh.textured.positions.len();
            walnut(&mut kit(mesh, g, &pp, f), &pp);
            mesh.solid
                .cutaway_ranges
                .push(sb..mesh.solid.positions.len());
            mesh.textured
                .cutaway_ranges
                .push(tb..mesh.textured.positions.len());
        }
    }
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            let role = p.role(x, z);
            if hearth && z == 8 && (x == 2 || x == 4) {
                continue;
            }
            let size = match role {
                b'k' if z == 0 => (2, 4),
                b'f' if z == 0 && x == 10 => (4, 4),
                b'f' if z == 0 && x == 16 => (2, 2),
                b'm' | b'g' | b'r' | b'i' | b'u' | b'o' | b'p' | b'q' | b'v' => (2, 2),
                b'w' if x == 18 && z == 12 => (4, 4),
                _ => continue,
            };
            let Some(pp) = rect(mesh, g, plots, role, x, z, size.0, size.1) else {
                continue;
            };
            let sb = mesh.solid.positions.len();
            let tb = mesh.textured.positions.len();
            let mut k = kit(mesh, g, &pp, f);
            match role {
                b'k' => clock(&mut k, &pp),
                b'f' => portrait(&mut k, &pp),
                b'm' => candle(&mut k, z == 0),
                b'g' => display(&mut k, &pp),
                b'r' => horse(&mut k),
                b'i' => crib(&mut k),
                b'u' => haunt(&mut k),
                b'v' => signature::art_glass(&mut k),
                b'w' => signature::manor_dining(&mut k),
                b'p' => estate::upholstery(&mut k, p.map == "MnDuluthManorGallery"),
                b'o' => {
                    if let Some(kind) = manor_trunks::source(p, x, z) {
                        manor_trunks::fixture(&mut k, kind);
                    } else {
                        estate::cabinet(&mut k, &p.map);
                    }
                }
                b'q' => {
                    let vertical = z.checked_sub(2).is_some_and(|z| p.role(x, z) == b'q')
                        || p.role(x, z + 2) == b'q';
                    partition(&mut k, vertical);
                }
                _ => {}
            }
            mesh.solid
                .cutaway_ranges
                .push(sb..mesh.solid.positions.len());
            if tb != mesh.textured.positions.len() {
                mesh.textured
                    .cutaway_ranges
                    .push(tb..mesh.textured.positions.len());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manor_rear_course_closes_exact_owned_row_leaving_native_shafts_open() {
        for (name, shafts) in [
            ("MnDuluthManorHall", &[20][..]),
            ("MnDuluthManorGallery", &[2, 20][..]),
            ("MnDuluthManorAttic", &[2][..]),
        ] {
            let (id, p) = plans()
                .iter()
                .enumerate()
                .find(|(_, p)| p.map == name)
                .unwrap();
            let g = GridGeometry {
                width: p.width * 2,
                height: p.height * 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let plots: Vec<_> = (0..p.width)
                .map(|x| Plot {
                    column: x * 2,
                    row: 0,
                    x,
                    z: 0,
                    role: p.role(x, 0),
                    plan: id,
                })
                .collect();
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; g.width * g.height],
                footing_heights: vec![0.; g.width * g.height],
                ..Default::default()
            };
            for pp in &plots {
                for i in pp.indices(g.width) {
                    mesh.authored_cells[i] = Some("northstar/room-relief");
                }
            }
            let ownership = mesh.authored_cells.clone();
            rear_architecture(&mut mesh, &g, &plots, p);
            assert_eq!(mesh.solid.cutaway_ranges.len(), p.width);
            for (x, range) in mesh.solid.cutaway_ranges.iter().enumerate() {
                let verts = &mesh.solid.positions[range.clone()];
                let (w, _, n, _) = g.bounds(x * 2, 0);
                let (_, e, _, _) = g.bounds(x * 2 + 1, 1);
                assert!(
                    verts
                        .iter()
                        .all(|v| v[0] >= w && v[0] <= e && v[2] >= n && v[2] <= n + 0.38)
                );
                let low = verts.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
                let high = verts.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
                assert_eq!(low, if shafts.contains(&x) { 29.5 } else { 0. });
                assert_eq!(high, 39.35);
            }
            assert_eq!(mesh.authored_cells, ownership);
            assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
            // A changed source quarter or competing owner cannot gain backing.
            mesh.authored_cells[0] = None;
            mesh.solid = Default::default();
            rear_architecture(&mut mesh, &g, &plots, p);
            assert_eq!(mesh.solid.cutaway_ranges.len(), p.width - 1);
        }
    }

    #[test]
    fn manor_stair_architectures_leave_every_native_landing_open() {
        for (name, x, required) in [
            ("MnDuluthManorHall", 20, b'T'),
            ("MnDuluthManorGallery", 2, b'T'),
            ("MnDuluthManorGallery", 20, b'n'),
            ("MnDuluthManorAttic", 2, b'n'),
        ] {
            let p = plans().iter().find(|p| p.map == name).unwrap();
            assert_eq!(p.role(x, 0), required);
            assert_eq!(p.role(x, 1), required);
            // Source warp and arrival tile remain outside relief ownership.
            assert_eq!(p.role(x, 2), b'.');
            assert_eq!(p.role(x, 3), b'.');
        }
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthManorHall")
            .unwrap();
        assert!((8..10).all(|z| (2..6).all(|x| p.role(x, z) == b'q')));
        assert!((12..16).all(|z| (18..22).all(|x| p.role(x, z) == b'w')));
    }
}
