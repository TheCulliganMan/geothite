//! Purpose-built geometry for the League's original authored room art. The
//! room, metatile and four subtile collision guard in the parent module owns
//! every square. These are actual 2D features, not decorative obstacle fill.
use super::*;

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let f = k.p;
    match role {
        // The original image remains beneath the complete rear wall, hearth,
        // or plinth. A camera crop cannot leave half an upright sculpture.
        b'N' | b'U' | b'E' => k.top(0.01),
        b'K' => {
            // Groundcover and three asymmetrical wildflower stalks, just as
            // painted in Fern's botanical bays. No extra forest or tall wall.
            k.top(0.02);
            let stems = [(4.0, 5.2, 5.4), (9.2, 8.6, 7.1), (12.0, 12.2, 4.6)];
            for (i, (x, z, h)) in stems.into_iter().enumerate() {
                let h = h + ((k.plot.x + k.plot.z + i) % 3) as f32 * 0.6;
                k.block([x - 0.23, x + 0.23, 0.02, h, z - 0.23, z + 0.23], f.body);
                k.face(
                    [[x, 2., z], [x - 2., 4.5, z - 0.7], [x, 3.0, z], [x, 2., z]],
                    f.cap,
                );
                k.face(
                    [[x, 3., z], [x + 2.0, 4.7, z + 0.8], [x, 4.0, z], [x, 3., z]],
                    f.cap,
                );
                k.ring(
                    [x, z],
                    &[
                        (0.45, h - 0.3, f.body),
                        (1.25, h, f.glow),
                        (0.75, h + 0.45, f.cap),
                        (0., h + 0.65, f.glow),
                    ],
                );
            }
        }
        b'H' => {
            // The grate in front of the two kilns is a recessed iron course;
            // leave its source pixels as the actual grill, with a single low lip.
            k.top(0.01);
            for x in [0.8, 4.75, 8.7, 12.65] {
                k.block([x, x + 0.75, 0.02, 0.65, 0.25, 15.75], f.dark);
            }
            for z in [0.1, 15.15] {
                k.block([0.1, 15.9, 0.02, 0.75, z, z + 0.65], f.edge);
            }
        }
        b'Q' => {
            // A continuous shallower-than-deck ornamental pool. All touching
            // source-water cells share the same plane. Only its TRUE edge has
            // a side wall and cap; no checkerboard walls between tiles.
            k.top(-3.2);
            k.block([0., 16., -3.8, -3.23, 0., 16.], f.dark);
            let p = &plans()[k.plot.plan];
            let x = k.plot.x;
            let z = k.plot.z;
            let neighbor = |dx: isize, dz: isize| {
                x.checked_add_signed(dx)
                    .zip(z.checked_add_signed(dz))
                    .is_some_and(|(x, z)| p.role(x, z) == b'Q')
            };
            for (dx, dz, foot, cap) in [
                (
                    -1,
                    0,
                    [0., 0.6, -3.2, 0., 0., 16.],
                    [0., 1.0, -0.45, 0.10, 0., 16.],
                ),
                (
                    1,
                    0,
                    [15.4, 16., -3.2, 0., 0., 16.],
                    [15., 16., -0.45, 0.10, 0., 16.],
                ),
                (
                    0,
                    -1,
                    [0., 16., -3.2, 0., 0., 0.6],
                    [0., 16., -0.45, 0.10, 0., 1.0],
                ),
                (
                    0,
                    1,
                    [0., 16., -3.2, 0., 15.4, 16.],
                    [0., 16., -0.45, 0.10, 15., 16.],
                ),
            ] {
                if !neighbor(dx, dz) {
                    k.block(foot, f.body);
                    k.block(cap, f.edge);
                }
            }
        }
        _ => return false,
    }
    true
}

fn owned(mesh: &TerrainMeshData, g: &GridGeometry, p: &Plot) -> bool {
    p.indices(g.width)
        .iter()
        .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
}
fn exact_rect<'a>(
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    plots: &'a [Plot],
    role: u8,
    x: usize,
    z: usize,
    w: usize,
    h: usize,
) -> Option<Vec<&'a Plot>> {
    let out: Vec<_> = plots
        .iter()
        .filter(|p| {
            p.role == role
                && (x..x + w).contains(&p.x)
                && (z..z + h).contains(&p.z)
                && owned(mesh, g, p)
        })
        .collect();
    (out.len() == w * h).then_some(out)
}
fn kit<'a>(
    mesh: &'a mut TerrainMeshData,
    g: &'a GridGeometry,
    pp: &[&Plot],
    paint: Finish,
) -> Kit<'a> {
    let first = *pp[0];
    let x0 = pp.iter().map(|p| p.column).min().unwrap();
    let x1 = pp.iter().map(|p| p.column).max().unwrap() + 2;
    let y0 = pp.iter().map(|p| p.row).min().unwrap();
    let y1 = pp.iter().map(|p| p.row).max().unwrap() + 2;
    let (w, _, n, _) = g.bounds(x0, y0);
    let (_, e, _, s) = g.bounds(x1 - 1, y1 - 1);
    Kit {
        mesh,
        grid: g,
        plot: first,
        p: paint,
        origin: [w, n],
        scale: [(e - w) / 16., g.tile_height / 8., (s - n) / 16.],
    }
}
fn rear(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot], plan: &Plan, f: Finish) {
    // Extract an unbroken vertical bay from the actual original upper three
    // source rows. Preserve the entire window and arch panorama in one plane;
    // never repeat each source square as a separate cube. The door's lower
    // actual walkable opening is excluded and its two-row arch is respected.
    for x in 0..plan.width {
        let height = (0..3).take_while(|&z| plan.role(x, z) == b'N').count();
        if height < 2 {
            continue;
        }
        let Some(pp) = exact_rect(mesh, g, plots, b'N', x, 0, 1, height) else {
            continue;
        };
        let top = pp.iter().min_by_key(|p| p.row).unwrap();
        let last = pp.iter().max_by_key(|p| p.row).unwrap();
        let (w, _, _, _) = g.bounds(top.column, top.row);
        let (_, e, _, s) = g.bounds(last.column + 1, last.row + 1);
        let (u0, _, v0, _) = g.uv(top.column, top.row);
        let (_, u1, _, v1) = g.uv(last.column + 1, last.row + 1);
        let scale = g.tile_height / 8.;
        let h = if height == 3 { 30. } else { 25. } * scale;
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        // Physical cutaway framing stays completely behind the open arena.
        architecture_box(&mut mesh.solid, [w, e, 0., h, s - 3.0 * scale, s], f.body);
        architecture_box(
            &mut mesh.solid,
            [w, e, h - 0.8 * scale, h + 0.6 * scale, s - 3.2 * scale, s],
            f.edge,
        );
        append_quad(
            &mut mesh.textured,
            [
                [w, 0.45 * scale, s + 0.002],
                [e, 0.45 * scale, s + 0.002],
                [e, h - 0.85 * scale, s + 0.002],
                [w, h - 0.85 * scale, s + 0.002],
            ],
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
        let sr = first_s..mesh.solid.positions.len();
        let tr = first_t..mesh.textured.positions.len();
        mesh.solid.cutaway_ranges.push(sr.clone());
        mesh.textured.cutaway_ranges.push(tr.clone());
        mesh.camera_wall_solid_ranges.push((sr, [0., 1., s]));
        mesh.camera_wall_textured_ranges.push((tr, [0., 1., s]));
    }
}
fn forge(k: &mut Kit<'_>) {
    let f = k.p;
    let iron = [0.14, 0.12, 0.11];
    let ember = [0.77, 0.22, 0.055];
    let fire = [1., 0.62, 0.13];
    // One broad continuous firebox per side, dark cavity behind short flames.
    k.block([0.1, 15.9, 0., 3.0, 0.2, 15.8], f.dark);
    k.block([0.4, 15.6, 3., 4.2, 0.4, 15.6], f.edge);
    k.block([0.1, 2.15, 4.2, 17., 0.4, 13.8], f.body);
    k.block([13.85, 15.9, 4.2, 17., 0.4, 13.8], f.body);
    k.block([2., 14., 4.2, 15.8, 0.5, 3.1], iron);
    for z in [1., 5., 9.] {
        k.block([1.3, 14.7, 15.8, 17.2, z, z + 3.8], f.cap);
    }
    k.block([0.1, 15.9, 17.2, 18.6, 0.1, 14.4], f.edge);
    for i in 0..8 {
        let x = 2.4 + i as f32 * 1.49;
        k.block([x, x + 1.3, 4.3, 5.4, 9., 13.4], ember);
        let h = 9. + (i % 3) as f32 * 1.55;
        k.ring(
            [x + 0.62, 12.15],
            &[
                (0.72, 5.4, ember),
                (0.63, 6.4, fire),
                (0.33, h - 1.6, f.glow),
                (0., h, fire),
            ],
        );
    }
}
fn champion_plinth(k: &mut Kit<'_>, brazier: bool) {
    let f = k.p;
    let marble = [0.32, 0.40, 0.43];
    let crystal = [0.47, 0.78, 0.87];
    k.block([0.3, 15.7, 0., 1.3, 0.3, 15.7], f.dark);
    k.block([1., 15., 1.3, 3.0, 1., 15.], marble);
    k.block([2., 14., 3., 4.2, 2., 14.], f.edge);
    if brazier {
        // Solid bronze bowl, sculpted feet and three facets of flame.
        k.ring(
            [8., 8.],
            &[
                (3.3, 4.2, f.dark),
                (4.8, 6., f.edge),
                (6., 8.2, f.edge),
                (5.15, 8.2, f.dark),
                (4.6, 7.1, [0.52, 0.18, 0.07]),
                (0., 7.1, f.dark),
            ],
        );
        for (x, z, h) in [(5.8, 8., 11.2), (8., 7.3, 14.4), (10.2, 8.45, 12.2)] {
            k.ring(
                [x, z],
                &[
                    (1.3, 7.2, [0.85, 0.25, 0.08]),
                    (1., 9., [1., 0.59, 0.17]),
                    (0.48, h - 1.4, [1., 0.82, 0.38]),
                    (0., h, [1., 0.71, 0.23]),
                ],
            );
        }
    } else {
        // Inset diamond standing on an engraved stone socle. The four gold
        // pins visibly support the jewel instead of floating in the corridor.
        k.ring(
            [8., 8.],
            &[
                (3.8, 4.2, f.dark),
                (4.8, 5.0, f.edge),
                (3.4, 6., marble),
                (1.3, 6.3, f.edge),
                (0.8, 7., f.edge),
                (4.2, 10.4, crystal),
                (2.8, 12.2, [0.72, 0.89, 0.94]),
                (0., 15.1, [0.88, 0.96, 1.]),
            ],
        );
        for (x, z) in [(5., 5.), (11., 5.), (5., 11.), (11., 11.)] {
            k.block([x - 0.3, x + 0.3, 4.2, 6.1, z - 0.3, z + 0.3], f.edge);
        }
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let plan = &plans()[first.plan];
    if !plan.map.starts_with("MnLeague") {
        return;
    }
    let f = finish(&plan.style);
    rear(mesh, g, plots, plan, f);
    if plan.style == "flint" {
        for x in [2, plan.width - 6] {
            if let Some(pp) = exact_rect(mesh, g, plots, b'U', x, 5, 4, 3) {
                let first = mesh.solid.positions.len();
                forge(&mut kit(mesh, g, &pp, f));
                mesh.solid
                    .cutaway_ranges
                    .push(first..mesh.solid.positions.len());
            }
        }
    } else if plan.style == "champion" {
        for x in [2, plan.width - 4] {
            for z in [4, 10, 16] {
                if let Some(pp) = exact_rect(mesh, g, plots, b'E', x, z, 2, 2) {
                    let start = mesh.solid.positions.len();
                    champion_plinth(&mut kit(mesh, g, &pp, f), z == 10);
                    mesh.solid
                        .cutaway_ranges
                        .push(start..mesh.solid.positions.len());
                }
            }
        }
    }
}
