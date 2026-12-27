//! Manor's named painted fixtures are distinct whole objects, not one
//! vessel/cabinet for each raw 16px source square. Upper architecture and
//! framed portraits sample the actual native illustrated wall art.
use super::*;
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
    ) {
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
fn lower_front(k: &mut Kit<'_>, pp: &[&Plot], y0: f32, y1: f32, z: f32, x0: f32, x1: f32) {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 1;
    let y = pp.iter().map(|p| p.row).max().unwrap();
    let s = y + 1;
    let (u0, _, v0, _) = k.grid.uv(x, y);
    let (_, u1, _, v1) = k.grid.uv(e, s);
    let points = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]].map(|v| k.point(v));
    append_quad(
        &mut k.mesh.textured,
        points,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}
fn top_illustration(k: &mut Kit<'_>, pp: &[&Plot], h: f32) {
    let x = pp.iter().map(|p| p.column).min().unwrap();
    let e = pp.iter().map(|p| p.column).max().unwrap() + 1;
    let y = pp.iter().map(|p| p.row).min().unwrap();
    let s = y + 1;
    let (u0, _, v0, _) = k.grid.uv(x, y);
    let (_, u1, _, v1) = k.grid.uv(e, s);
    let a = k.point([1.0, h, 1.4]);
    let b = k.point([15., h, 13.6]);
    append_top(
        &mut k.mesh.textured,
        [a[0], b[0], a[2], b[2]],
        a[1],
        (u0, u1, v0, v1),
    );
}
fn chest(k: &mut Kit<'_>, pp: &[&Plot], upholstered: bool) {
    let f = k.p;
    let dark = [0.12, 0.055, 0.04];
    let walnut = [0.28, 0.115, 0.067];
    let brass = [0.71, 0.46, 0.22];
    for x in [1.2, 13.5] {
        for z in [1.3, 13.7] {
            k.block([x, x + 1.1, 0., 1.7, z, z + 1.1], dark);
        }
    }
    k.block([0.5, 15.5, 1.7, 2.5, 0.65, 15.35], walnut);
    let h = if upholstered { 6.4 } else { 10.0 };
    k.block([0.8, 15.2, 2.5, h - 0.8, 1., 14.6], f.body);
    k.block([0.35, 15.65, h - 0.8, h - 0.32, 0.5, 15.2], walnut);
    cap(k, h - 0.32, h + 0.45, [0.35, 15.65, 0.5, 15.2]);
    lower_front(k, pp, 2.65, h - 0.95, 14.602, 0.85, 15.15);
    for x in [0.85, 14.75] {
        k.block([x, x + 0.35, 2.45, h - 0.8, 14.65, 15.0], brass);
    }
    k.block([1.2, 14.8, 2.45, 2.75, 14.65, 15.0], brass);
    if upholstered {
        // Raised real cushions keep the original cloth palette instead of
        // replacing the patterned seat with broad brown wooden squares.
        k.block(
            [0.85, 15.15, h + 0.46, h + 1.4, 1.25, 13.8],
            [0.24, 0.38, 0.36],
        );
        top_illustration(k, pp, h + 1.42);
    } else {
        top_illustration(k, pp, h + 0.48);
        for x in [3.0, 11.3] {
            k.block([x, x + 1.4, 4.1, 4.45, 14.65, 15.25], brass);
        }
    }
    // Explicit raised side panels: two recessed panels framed with brass
    // beading and warm grain rather than a blank solid cube.
    for x in [0.79, 15.21] {
        let mut face = [
            [x, 3.1, 2.3],
            [x, 3.1, 13.3],
            [x, h - 1.4, 13.3],
            [x, h - 1.4, 2.3],
        ];
        if x > 8. {
            face.swap(1, 3);
        }
        k.face(face, walnut);
        for z in [2.0, 13.2] {
            k.block([x - 0.12, x + 0.12, 2.9, h - 1.2, z, z + 0.27], brass);
        }
    }
}
fn partition(k: &mut Kit<'_>, pp: &[&Plot], vertical: bool) {
    let f = k.p;
    let dark = [0.16, 0.062, 0.041];
    let walnut = [0.28, 0.12, 0.07];
    let trim = [0.63, 0.36, 0.16];
    // Carved wall panel with actual top plane and reveals. A solid obstacle
    // is a waist-high partition, not a furniture slab four quarters wide.
    let b = if vertical {
        [2.6, 13.4, 0.5, 15.5]
    } else {
        [0.5, 15.5, 2.6, 13.4]
    };
    k.block([b[0], b[1], 0., 1.4, b[2], b[3]], dark);
    k.block(
        [
            b[0] + 0.30,
            b[1] - 0.30,
            1.4,
            13.5,
            b[2] + 0.30,
            b[3] - 0.30,
        ],
        walnut,
    );
    cap(k, 13.5, 14.4, b);
    let z = b[3] - 0.298;
    lower_front(k, pp, 1.8, 13.3, z, b[0] + 0.35, b[1] - 0.35);
    for y in [1.5, 6.3, 11.7] {
        k.block([b[0] + 0.03, b[1] - 0.03, y, y + 0.45, z, z + 0.25], trim);
    }
    for x in [b[0] + 0.45, b[1] - 0.9] {
        k.block([x, x + 0.42, 1.65, 13.4, z, z + 0.24], trim);
    }
    // The long axis faces the room; finish both visible side panels, with
    // low plinth and top rail so the camera never sees an unexplained slab.
    for x in [b[0] + 0.27, b[1] - 0.27] {
        for y in [2., 7.5, 11.9] {
            k.block(
                [x - 0.12, x + 0.12, y, y + 0.4, b[2] + 0.3, b[3] - 0.3],
                f.edge,
            );
        }
    }
}

fn window(k: &mut Kit<'_>, pp: &[&Plot]) {
    let oak = [0.26, 0.12, 0.068];
    let trim = [0.55, 0.32, 0.16];
    let cream = [0.72, 0.57, 0.34];
    k.block([0., 16., 0., 1.4, 13., 16.], oak);
    k.block([0., 16., 1.4, 26.8, 13., 14.6], oak);
    full_front(k, pp, 1.55, 25.6, 14.602, 0.30);
    k.block([0.1, 15.9, 1.4, 2.3, 14.65, 16.], trim);
    for x in [0.25, 15.05] {
        k.block([x, x + 0.70, 2.25, 18.2, 14.7, 15.85], trim);
    }
    k.block([7.7, 8.3, 2.25, 23.6, 14.72, 15.1], trim);
    k.block([0.7, 15.3, 10.40, 11.05, 14.72, 15.4], trim);
    // Two beveled rafters follow the native Gothic pane triangle.
    for (x0, x1) in [(0.55, 8.), (15.45, 8.)] {
        k.face(
            [
                [x0, 17.7, 15.15],
                [x1, 25.35, 15.15],
                [x1, 26.1, 15.15],
                [x0, 18.45, 15.15],
            ],
            cream,
        );
        k.face(
            [
                [x0, 18.45, 14.65],
                [x1, 26.1, 14.65],
                [x1, 26.1, 15.15],
                [x0, 18.45, 15.15],
            ],
            trim,
        );
    }
    cap(k, 26.8, 27.6, [0., 16., 12.8, 16.]);
}
fn dining(k: &mut Kit<'_>) {
    let f = k.p;
    let walnut = [0.28, 0.11, 0.058];
    let cushion = [0.18, 0.34, 0.30];
    for x in [4.4, 11.1] {
        for z in [4.0, 11.0] {
            k.block([x, x + 0.55, 0.03, 8.3, z, z + 0.55], walnut);
        }
    }
    k.block([3.55, 12.4, 8.3, 9.0, 3.0, 12.9], walnut);
    cap(k, 9.0, 9.65, [3.0, 13., 2.6, 13.4]);
    for (x, z) in [(1.2, 5.1), (1.2, 9.4), (13.1, 5.1), (13.1, 9.4)] {
        for dx in [0.1, 1.25] {
            for dz in [0.1, 1.8] {
                k.block(
                    [x + dx, x + dx + 0.22, 0.04, 2.8, z + dz, z + dz + 0.22],
                    walnut,
                );
            }
        }
        k.block([x, x + 1.75, 2.8, 3.45, z, z + 2.25], cushion);
        let back = if x < 8. { x } else { x + 1.45 };
        k.block([back, back + 0.30, 3.45, 7.7, z, z + 2.25], walnut);
        k.block([back - 0.05, back + 0.38, 7.7, 8.25, z, z + 2.25], f.edge);
    }
    for z in [5.0, 10.8] {
        k.ring(
            [8., z],
            &[
                (0.55, 9.66, f.edge),
                (0.37, 10.05, f.edge),
                (0.22, 11.5, [0.82, 0.69, 0.46]),
                (0., 11.8, [0.96, 0.73, 0.26]),
            ],
        );
    }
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
                b'v' => window(&mut k, &pp),
                b'w' => dining(&mut k),
                b'o' | b'p' => chest(&mut k, &pp, role == b'p'),
                b'q' => {
                    let vertical = z.checked_sub(2).is_some_and(|z| p.role(x, z) == b'q')
                        || p.role(x, z + 2) == b'q';
                    partition(&mut k, &pp, vertical);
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
