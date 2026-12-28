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
// Cropped arena windows only need their authenticated south wall course.
// The sculpted rear elevation normally owns a complete 10x3 bay; if the
// native camera cannot see all of it this inset segment remains genuine
// architecture, not a flat picture carved into the floor. All depth is
// inside the blocked $00 wall row; it never spans the central gate.
// A built wall instead of a freestanding gallery board. Both full native
// ten-plot murals and the cropped two-plot fallback sit in the original
// blocked rear band. No columns in the arena, no lintel over the live gate.
fn champion_gallery_shell(k:&mut Kit<'_>, bays:usize, front:f32) {
    let slate=[0.092,0.145,0.205];
    let stone=[0.30,0.36,0.41];
    let lighter=[0.43,0.49,0.50];
    let brass=[0.62,0.43,0.18];
    let recess=[0.043,0.091,0.15];
    // Continuous structural backing rising above the original 30px mural.
    // Thick return side and visible top are real geometry; the front
    // construction remains entirely inside the original wall's depth.
    k.block([0.,16.,0.,36.8,front-3.0,front],slate);
    k.block([0.,16.,36.8,38.0,front-3.15,front+0.4],stone);
    k.block([0.,16.,38.0,38.7,front-3.35,front+0.7],lighter);
    k.block([0.,16.,35.8,36.12,front,front+0.17],brass);
    k.block([0.,16.,30.1,30.55,front,front+0.27],stone);
    // Recessed upper clerestory: finely divided cast-metal ribs, subdued
    // blue glass and tiny faceted Northstar emblems repeat as wall joinery.
    for i in 0..bays {
        let a=16.*i as f32/bays as f32;
        let b=16.*(i+1) as f32/bays as f32;
        let dx=(b-a)*0.035;
        k.block([a+dx,b-dx,30.9,35.55,front,front+0.115],recess);
        let c=(a+b)*0.5;
        let r=(b-a)*0.18;
        let z=front+0.125;
        k.face([[c-r,33.1,z],[c,31.12,z],[c+r,33.1,z],[c,35.18,z]],stone);
        k.face([[c-r*0.52,33.1,z+0.012],[c,32.02,z+0.012],
            [c+r*0.52,33.1,z+0.012],[c,34.2,z+0.012]],brass);
        if i+1<bays {
            // Small proud rib on the wall, not a freestanding pillar.
            k.block([b-dx*0.65,b+dx*0.65,30.5,35.8,front,front+0.23],stone);
        }
    }
}

fn champion_gallery_segment(k: &mut Kit<'_>, cells: usize) {
    champion_gallery_shell(k,cells,10.15);
    let stone = [0.66, 0.57, 0.42];
    let brass = [0.70, 0.48, 0.20];
    let dark = [0.055, 0.097, 0.16];
    let glass = [0.08, 0.22, 0.33];
    k.block([0., 16., 0., 29., 10.2, 14.1], dark);
    k.block([0., 16., 0., 1.8, 9.8, 15.5], [0.20, 0.28, 0.34]);
    k.block([0., 16., 1.8, 3.0, 9.4, 15.6], stone);
    k.block([0., 16., 27., 29.8, 9.6, 15.4], stone);
    k.block([0., 16., 28.35, 29.2, 9.15, 15.8], brass);
    for x in [0., 15.4] {
        k.block([x, x + 0.6, 2.9, 27.1, 10.1, 15.15], stone);
    }
    // Dark recessed window field; slender bronze mullions and a real
    // chamfered stone top course give the gallery ceremonial depth.
    let z = 14.24;
    k.face(
        [
            [0.95, 4., z],
            [15.05, 4., z],
            [15.05, 24.6, z],
            [0.95, 24.6, z],
        ],
        glass,
    );
    let ridge = [
        (0.95, 11.7),
        (2.14, 13.8),
        (3.66, 12.5),
        (5.25, 15.7),
        (7.12, 12.8),
        (8.7, 14.4),
        (11.4, 11.65),
        (13.05, 14.7),
        (15.05, 12.4),
    ];
    for v in ridge.windows(2) {
        let [(a, h), (b, j)] = [v[0], v[1]];
        k.face(
            [
                [a, 4.2, z + 0.015],
                [b, 4.2, z + 0.015],
                [b, j, z + 0.015],
                [a, h, z + 0.015],
            ],
            [0.10, 0.29, 0.39],
        );
    }
    let ridge = [
        (0.95, 8.4),
        (3.05, 10.4),
        (5.55, 8.9),
        (8.5, 11.1),
        (11.65, 9.2),
        (15.05, 10.1),
    ];
    for v in ridge.windows(2) {
        let [(a, h), (b, j)] = [v[0], v[1]];
        k.face(
            [
                [a, 4.2, z + 0.032],
                [b, 4.2, z + 0.032],
                [b, j, z + 0.032],
                [a, h, z + 0.032],
            ],
            [0.16, 0.40, 0.50],
        );
    }
    // The original upper pane depicts green aurora over dark lake bluffs;
    // reproduce that motif as a calm tapered ribbon, not a bitmap texture.
    let arc = [
        (0.95, 20.2),
        (3.7, 20.8),
        (6.3, 22.6),
        (9.5, 22.9),
        (12.4, 22.2),
        (15.05, 21.5),
    ];
    for v in arc.windows(2) {
        let [(a, h), (b, j)] = [v[0], v[1]];
        k.face(
            [
                [a, h - 0.55, z + 0.04],
                [b, j - 0.55, z + 0.04],
                [b, j + 0.19, z + 0.04],
                [a, h + 0.19, z + 0.04],
            ],
            [0.24, 0.48, 0.37],
        );
    }
    for i in 1..cells {
        let x = 16. * i as f32 / cells as f32;
        k.block([x - 0.12, x + 0.12, 3.4, 25.8, 14.36, 14.78], stone);
    }
    k.block([0.72, 15.28, 3.45, 4., 13.6, 15.42], stone);
    k.block([0.72, 15.28, 24.6, 25.6, 13.6, 15.42], stone);
    k.block([0.72, 15.28, 26.15, 26.45, 13.65, 15.35], brass);
}
fn rear(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot], plan: &Plan, f: Finish) {
    // Extract an unbroken vertical bay from the actual original upper three
    // source rows. Preserve the entire window and arch panorama in one plane;
    // never repeat each source square as a separate cube. The door's lower
    // actual walkable opening is excluded and its two-row arch is respected.
    let mut champion_bays = Vec::new();
    if plan.style == "champion" {
        for x in [2, 14] {
            if let Some(pp) = exact_rect(mesh, g, plots, b'N', x, 0, 10, 3) {
                let start = mesh.solid.positions.len();
                let mut k=kit(mesh,g,&pp,f);
                champion_gallery_shell(&mut k,10,12.25);
                signature::champion_elevation(&mut k);
                let range = start..mesh.solid.positions.len();
                let south = pp.iter().map(|p| p.row).max().unwrap() + 1;
                let (_, _, _, z) = g.bounds(pp[0].column, south);
                mesh.solid.cutaway_ranges.push(range.clone());
                mesh.camera_wall_solid_ranges.push((range, [0., 1., z]));
                champion_bays.push(x..x + 10);
            }
        }
        // Independent small panels, stable in source coordinates.
        // A clipped boundary is rendered as one intact visible pane,
        // instead of requiring every offscreen tile of the full model.
        for span in [2..12, 14..24] {
            for x in span.clone().step_by(2) {
                if champion_bays.iter().any(|r| r.contains(&x)) {
                    continue;
                }
                // Fixed source pane boundaries, no camera-dependent reflow.
                let Some(pp) = exact_rect(mesh, g, plots, b'N', x, 2, 2, 1) else {
                    continue;
                };
                let first = mesh.solid.positions.len();
                champion_gallery_segment(&mut kit(mesh, g, &pp, f), 2);
                let range = first..mesh.solid.positions.len();
                let (_, _, _, z) = g.bounds(pp[0].column, pp[0].row + 1);
                mesh.solid.cutaway_ranges.push(range.clone());
                mesh.camera_wall_solid_ranges.push((range, [0., 1., z]));
                champion_bays.push(x..x + 2);
            }
        }
    }
    for x in 0..plan.width {
        if champion_bays.iter().any(|r| r.contains(&x)) {
            continue;
        }
        let height = (0..3).take_while(|&z| plan.role(x, z) == b'N').count();
        if height < 2 {
            continue;
        }
        let Some(pp) = exact_rect(mesh, g, plots, b'N', x, 0, 1, height) else {
            continue;
        };
        if plan.style=="champion" && (x<2 || x+2>=plan.width) {
            let start=mesh.solid.positions.len();
            champion_gallery_shell(&mut kit(mesh,g,&pp,f),1,12.8);
            let range=start..mesh.solid.positions.len();
            let south=pp.iter().map(|p|p.row).max().unwrap()+1;
            let (_,_,_,z)=g.bounds(pp[0].column,south);
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.camera_wall_solid_ranges.push((range,[0.,1.,z]));
            continue;
        }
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
// The six side drawings are actual recessed wall alcoves, not the old
// freestanding pillars. Their blocked 2x2 footprint is invariant, including
// the earlier 2D change that deliberately freed the old pillar squares.
fn champion_plinth(k: &mut Kit<'_>, lantern: bool, crest: bool) {
    let left = k.plot.x < 13;
    let xx = |v: f32| if left { v } else { 16. - v };
    let bounds = |a: f32, b: f32| if left { [a, b] } else { [16. - b, 16. - a] };
    let dark = [0.059, 0.11, 0.18];
    let bronze = [0.62, 0.39, 0.14];
    let stone = [0.52, 0.49, 0.43];
    let glass = [0.11, 0.30, 0.41];
    let [a, b] = bounds(0.25, 3.45);
    k.block([a, b, 0., 15.4, 1., 15.], dark);
    let [a, b] = bounds(0.3, 5.1);
    k.block([a, b, 0., 1.1, 0.8, 15.2], stone);
    k.block([a, b, 14.6, 15.15, 0.8, 15.2], stone);
    for z in [1.2, 14.8] {
        let [a, b] = bounds(0.25, 4.8);
        k.block([a, b, 1., 14.85, z - 0.6, z + 0.6], stone);
    }
    let mut wall = [
        [xx(3.47), 1.25, 2.],
        [xx(3.47), 1.25, 14.],
        [xx(3.47), 13.3, 14.],
        [xx(3.47), 13.3, 2.],
    ];
    if left {
        wall.reverse();
    }
    k.face(wall, glass);
    // The face of the metal arch has 10 original-profile voussoirs.
    for i in 0..10 {
        let point = |j: usize, r: f32| {
            let a = j as f32 * std::f32::consts::PI / 10.;
            [xx(4.0), 11.2 + r * 0.63 * a.sin(), 8. + r * a.cos()]
        };
        let mut face = [
            point(i, 6.1),
            point(i, 6.7),
            point(i + 1, 6.7),
            point(i + 1, 6.1),
        ];
        if left {
            face.reverse();
        }
        k.face(face, if i % 2 == 0 { bronze } else { stone });
    }
    let [a, b] = bounds(3.5, 6.3);
    k.block([a, b, 1., 1.7, 3.8, 12.2], bronze);
    let [a, b] = bounds(3.55, 5.8);
    k.block([a, b, 1.7, 2.05, 4.1, 11.9], stone);
    let root = xx(4.72);
    if lantern {
        // The original center alcove contains a warm bronze lantern.
        // Cast bracket, luminous amber body and ringed cap read as a
        // wall fixture, clear of the walkable axial battle arena.
        let [a, b] = bounds(3.5, 6.05);
        k.block([a, b, 12.1, 12.48, 7.45, 8.55], bronze);
        let [a, b] = bounds(4.48, 4.96);
        k.block([a, b, 10.9, 12.12, 7.78, 8.22], bronze);
        k.ring(
            [root, 8.],
            &[
                (1.45, 4.7, bronze),
                (1.7, 5.1, bronze),
                (1.48, 5.35, [0.92, 0.42, 0.08]),
                (1.44, 9.45, [1., 0.67, 0.24]),
                (1.73, 9.7, bronze),
                (1.15, 10.3, bronze),
                (0.52, 11., bronze),
            ],
        );
        for z in [6.74, 9.26] {
            let [a, b] = bounds(4.4, 5.08);
            k.block([a, b, 5.28, 9.55, z - 0.12, z + 0.12], bronze);
        }
    } else if crest {
        // The original southern niche holds the gold regional medallion.
        for i in 0..16 {
            let v = |j: usize, r: f32| {
                let a = j as f32 * std::f32::consts::TAU / 16.;
                [xx(4.2), 7.2 + r * a.sin(), 8. + r * a.cos()]
            };
            let mut face = [v(i, 2.65), v(i, 2.9), v(i + 1, 2.9), v(i + 1, 2.65)];
            if left {
                face.reverse();
            }
            k.face(face, bronze);
        }
        let [a, b] = bounds(3.8, 4.4);
        k.block([a, b, 4.5, 9.9, 7.7, 8.3], bronze);
        k.block([a, b, 6.9, 7.5, 5.3, 10.7], bronze);
    } else {
        // North niche has the original icy crystal on a recessed shelf.
        k.ring(
            [root, 8.],
            &[
                (1.3, 2.05, bronze),
                (1.45, 2.4, bronze),
                (0.8, 3., stone),
                (0.55, 3.5, stone),
                (2.05, 6.95, [0.22, 0.55, 0.74]),
                (0.68, 10.28, [0.49, 0.74, 0.85]),
                (0., 10.95, [0.70, 0.87, 0.96]),
            ],
        );
    }
}

/// Source-authenticated original W side and southern returns. The middle
/// native gate remains empty; this is only invoked for blocked W plots.
pub(super) fn champion_return(k:&mut Kit<'_>,p:&Plan)->bool {
    if p.map!="MnLeagueChampion" {return false;}
    let q=k.plot;
    let slate=[0.095,0.16,0.215];
    let deep=[0.043,0.077,0.12];
    let stone=[0.33,0.38,0.42];
    let bronze=[0.57,0.40,0.17];
    k.block([0.,16.,-0.035,0.025,0.,16.],deep);
    if q.z+2>=p.height {
        if q.z+1==p.height {
            k.block([0.,16.,-3.8,1.25,12.4,16.],slate);
            k.block([0.,16.,1.25,1.62,12.15,16.],stone);
            k.block([0.,16.,0.8,1.0,12.23,12.4],bronze);
        }
        return true;
    }
    let west=q.x==0;
    if !west && q.x+1!=p.width {return true;}
    let low=if west {0.} else {12.5};
    let high=if west {3.5} else {16.};
    let (in0,in1)=if west {(3.5,3.67)} else {(12.33,12.5)};
    // The southern camera cut slowly lowers the side shell. No wall is
    // added over open battle or travel spaces.
    let h=10.5-5.6*q.z as f32/p.height as f32;
    k.block([low,high,-3.8,0.8,0.,16.],deep);
    k.block([low,high,0.8,h-0.9,0.,16.],slate);
    k.block([low,high,h-0.9,h,0.,16.],stone);
    k.block([in0,in1,0.9,1.22,0.,16.],bronze);
    k.block([in0,in1,h-1.25,h-1.0,0.,16.],bronze);
    // Recessed ashlar joints, never columns in the walkable aisle.
    k.block([in0,in1,1.3,h-1.28,7.89,8.11],deep);
    true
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
                signature::forge(&mut kit(mesh, g, &pp, f));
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
                    champion_plinth(&mut kit(mesh, g, &pp, f), z == 10, z == 16);
                    mesh.solid
                        .cutaway_ranges
                        .push(start..mesh.solid.positions.len());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    #[test]
    fn native_champion_side_wall_has_its_own_stone_shell_and_rejects_changed_source() {
        let id=plans().iter().position(|p|p.map=="MnLeagueChampion").unwrap();
        let p=&plans()[id];
        let g=GridGeometry {width:2,height:2,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let frame=VisualWorldFrame {map_id:p.map.as_str().into(),
            source_map_size_core_tiles:Some(UVec2::new(26,24)),grid_origin:IVec2::new(0,8),..Default::default()};
        assert_eq!(p.cell(0,4),Some((0,b'W')));
        let mut tiles=(0..4).map(|i|VisualTile {
            column:(i%2) as u32,row:(i/2) as u32,
            source:VisualTileSource {tileset_id:p.bank.as_str().into(),metatile_id:0,
                subtile_column:(i%2) as u8,subtile_row:(i/2) as u8,tile_index:0},
            texture:Default::default(),animation_frames:None,priority:false,
        }).collect::<Vec<_>>();
        let refs=tiles.iter().collect::<Vec<_>>();
        let mut reserves=vec![false;4];
        let plots=resolve(&frame,&refs,&g,&mut reserves);
        assert_eq!(plots.len(),1);
        let mut mesh=TerrainMeshData {authored_cells:vec![None;4],footing_heights:vec![0.;4],..Default::default()};
        super::super::append(&mut mesh,&g,&plots,&mut [false;4]);
        assert!(super::super::champion_source_shell_complete(&frame,&refs,&g,&mesh));
        assert!(mesh.solid.positions.iter().all(|p|p[0]>=0.&&p[0]<=16.&&p[2]>=0.&&p[2]<=16.));
        assert!(mesh.solid.positions.iter().any(|p|p[1]>8.0));
        assert!(mesh.textured.positions.is_empty(),"no raw brown donor");
        assert_eq!(mesh.footing_heights,vec![0.;4]);
        tiles[0].source.metatile_id=1;
        let changed=tiles.iter().collect::<Vec<_>>();
        assert!(!super::super::champion_source_shell_complete(&frame,&changed,&g,&mesh));
    }

    #[test]
    fn cropped_champion_rear_row_keeps_real_gallery_with_no_gate_or_pillars() {
        // Actual native rightward crop of the lower rear drawing, no
        // complete 10x3 elevation nor upper row. One full pane is visible.
        let id = plans()
            .iter()
            .position(|p| p.map == "MnLeagueChampion")
            .unwrap();
        let p = &plans()[id];
        let g = GridGeometry {
            width: 4,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let tiles = (0..2)
            .flat_map(|r| {
                (0..4).map(move |c| {
                    let (x, z) = (c + 8, r + 4);
                    assert_eq!(p.cell(x / 2, z / 2), Some((0, b'N')));
                    VisualTile {
                        column: c as u32,
                        row: r as u32,
                        source: VisualTileSource {
                            tileset_id: p.bank.as_str().into(),
                            metatile_id: 0,
                            subtile_column: (x % 4) as u8,
                            subtile_row: (z % 4) as u8,
                            tile_index: 0,
                        },
                        texture: Default::default(),
                        animation_frames: None,
                        priority: false,
                    }
                })
            })
            .collect::<Vec<_>>();
        let frame = VisualWorldFrame {
            map_id: p.map.as_str().into(),
            source_map_size_core_tiles: Some(UVec2::new(26, 24)),
            grid_origin: IVec2::new(8, 4),
            ..Default::default()
        };
        let mut reserves = vec![false; 8];
        let plots = resolve(&frame, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserves);
        assert_eq!(plots.len(), 2);
        let mut mesh = TerrainMeshData {
            authored_cells: vec![Some("northstar/room-relief"); 8],
            footing_heights: vec![0.; 8],
            ..Default::default()
        };
        append(&mut mesh, &g, &plots);
        assert_eq!(mesh.camera_wall_solid_ranges.len(), 1);
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 38.));
        // A true upper wall has closed thickness, not a taller billboard.
        let crown=mesh.solid.positions.iter().filter(|p|p[1]>=36.8).collect::<Vec<_>>();
        assert!(crown.iter().any(|v|v[2]<8.));
        assert!(crown.iter().any(|v|v[2]>10.5));
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[0] >= 0. && p[0] <= 32. && p[2] >= 0. && p[2] <= 16.)
        );
        assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
        // A live changed cell is not relieved as a solid wall.
        mesh.authored_cells[0] = None;
        mesh.solid = Default::default();
        mesh.camera_wall_solid_ranges.clear();
        append(&mut mesh, &g, &plots);
        assert!(mesh.solid.positions.is_empty());
    }
}
