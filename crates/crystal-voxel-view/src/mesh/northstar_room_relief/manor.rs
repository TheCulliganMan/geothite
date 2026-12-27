//! Manor's named painted fixtures are distinct whole objects, not one
//! vessel/cabinet for each raw 16px source square. Upper architecture and
//! framed portraits sample the actual native illustrated wall art.
use super::*;
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if !matches!(role, b'n' | b'm' | b'k' | b'f' | b'g' | b'r' | b'i' | b'u') {
        return false;
    }
    // Keep the complete painted ground backing for clipping/camera cutaway.
    k.top(0.02);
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
    k.block([0., 16., 1.5, 25., 14., 16.], f.body);
    k.block([0., 16., 25., 26.8, 13.5, 16.], f.edge);
    full_front(k, pp, 1.55, 24.9, 16.002, 0.02);
}
fn candle(k: &mut Kit<'_>, rear: bool) {
    let f = k.p;
    let brass = [0.71, 0.43, 0.17];
    let cream = [0.94, 0.79, 0.51];
    let fire = [1., 0.77, 0.26];
    let z = if rear { 13. } else { 8. };
    let base = if rear { 9. } else { 1.7 };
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
                (1.4, base, brass),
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
fn clock(k: &mut Kit<'_>, pp: &[&Plot]) {
    let f = k.p;
    k.block([0.6, 15.4, 0., 2., 1., 15.], f.dark);
    k.block([1.3, 14.7, 2., 24., 2., 14.7], f.body);
    k.block([0.5, 15.5, 24., 25.4, 1.4, 15.4], f.edge);
    k.block([1., 15., 25.4, 26.4, 2., 14.8], f.cap);
    full_front(k, pp, 2.2, 23.9, 14.72, 1.5);
    for x in [1.1, 14.2] {
        k.block([x, x + 0.7, 2.1, 24., 14.6, 15.2], f.edge);
    }
    // Original face is mapped whole; brass pendulum bob and shaft visibly
    // sit behind its lower raised wood bezel, not twelve repeated clock boxes.
    k.block([7.87, 8.13, 4.0, 12., 14.75, 15.0], f.edge);
    k.block([6.5, 9.5, 3.4, 4.4, 14.7, 15.1], f.edge);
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
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let p = &plans()[first.plan];
    if !p.map.starts_with("MnDuluthManor") {
        return;
    }
    let f = finish(&p.style);
    for x in 0..p.width {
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
            let size = match role {
                b'k' if z == 0 => (2, 4),
                b'f' if z == 0 && x == 10 => (4, 4),
                b'f' if z == 0 && x == 16 => (2, 2),
                b'm' | b'g' | b'r' | b'i' | b'u' => (2, 2),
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
