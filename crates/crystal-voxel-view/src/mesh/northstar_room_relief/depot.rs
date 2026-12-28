//! Geometry for the mail works and abandoned underground railway. Each role
//! is the actual symbol in the native mail/rail authored floor plan, checked
//! against the generated Guide collision and real source block at runtime.
use super::*;

fn tube(
    k: &mut Kit<'_>,
    vertical: bool,
    cross: f32,
    height: f32,
    r: f32,
    color: Paint,
    start: f32,
    end: f32,
) {
    let point = |axis: f32, a: f32| {
        let side = cross + r * a.cos();
        let y = height + r * a.sin();
        if vertical {
            [side, y, axis]
        } else {
            [axis, y, side]
        }
    };
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 8.;
        let mut v = [
            point(start, a),
            point(end, a),
            point(end, b),
            point(start, b),
        ];
        if vertical {
            v.swap(1, 3);
        }
        k.face(v, color);
    }
}
fn slide(k: &mut Kit<'_>, vertical: bool, b: [f32; 6], color: Paint) {
    let [x, e, y, h, z, s] = b;
    let b = if vertical { [z, s, y, h, x, e] } else { b };
    k.block(b, color);
}
fn conveyor(k: &mut Kit<'_>, vertical: bool) {
    let f = k.p;
    k.top(0.015);
    // A connected superstructure: side spars, bed and steel rollers along
    // the same heading as the native source. No tall artificial obstacles.
    for z in [1.0, 13.1] {
        slide(k, vertical, [0., 16., 0., 1.45, z, z + 1.9], f.dark);
        slide(k, vertical, [0., 16., 4.0, 5.25, z, z + 1.9], f.edge);
    }
    slide(k, vertical, [0., 16., 1.45, 3.4, 1.4, 14.6], f.body);
    for x in [1.9, 5.9, 9.9, 13.9] {
        tube(k, !vertical, x, 3.7, 0.86, f.cap, 2.7, 13.3);
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let f = k.p;
    match role {
        b'h' | b'v' => conveyor(k, role == b'v'),
        b'x' | b'y' => {
            // Twin copper pneumatic tubes / longitudinal trunk. The visible
            // collars and bearing shoes support every barrel from the floor.
            k.top(0.015);
            let vertical = role == b'y';
            let metal = if plans()[k.plot.plan].style == "exchange" {
                [0.67, 0.31, 0.13]
            } else {
                f.cap
            };
            for (at, r) in [(4.1, 2.0), (11.9, 2.0)] {
                slide(k, vertical, [0., 16., 0., 1.1, at - 2.5, at + 2.5], f.dark);
                tube(k, vertical, at, 3.1, r, metal, 0., 16.);
                for a in [2.0, 13.0] {
                    tube(k, vertical, at, 3.1, r + 0.45, f.edge, a, a + 0.9);
                }
            }
        }
        b't' => {
            // Abandoned tracks sit below platform grade; the two railheads
            // continue between source squares, over their visible sleepers.
            k.top(-1.8);
            k.block([0., 16., -2.4, -1.82, 0., 16.], f.dark);
            for x in [2.0, 9.5] {
                k.block([x, x + 3.0, -1.8, -0.8, 0.3, 15.7], f.body);
            }
            for z in [3.6, 12.4] {
                k.block([0., 16., -0.8, 0.65, z - 0.7, z + 0.7], f.dark);
                k.block([0., 16., 0.65, 1.05, z - 0.63, z + 0.63], f.edge);
            }
        }
        b'b' => {
            // Low structural bulkhead, one continuous heavy steel band. The
            // original stripe and rivets remain on its broad physical cap.
            k.block([0., 16., 0., 1.4, 0., 16.], f.dark);
            k.block([0., 16., 1.4, 5.8, 0., 16.], f.body);
            k.block([0., 16., 5.8, 6.4, 0., 16.], f.edge);
            k.top(6.42);
            k.front([0.25, 15.75, 1.5, 5.65, 16.002]);
        }
        b'a' => {
            // Archival deed cabinets or sorting pigeonholes. Real drawer pulls,
            // shelves and upper ledges; backed by their original label drawing.
            k.block([0.5, 15.5, 0., 1.1, 0.5, 15.5], f.dark);
            k.block([0.8, 15.2, 1.1, 10.3, 0.7, 15.2], f.body);
            k.block([0.2, 15.8, 10.3, 11.4, 0.2, 15.8], f.edge);
            k.front([1.0, 15.0, 1.5, 10.1, 15.21]);
            for y in [4.6, 7.8] {
                k.block([1., 15., y, y + 0.65, 15.1, 15.9], f.cap);
            }
            for x in [3.35, 11.1] {
                k.block([x - 1.0, x + 1., 2.7, 3.4, 15.1, 15.9], f.edge);
            }
        }
        b'c' | b'd' | b'w' | b's' | b'Z' => k.top(0.02),
        _ => return false,
    }
    true
}
fn owned(mesh: &TerrainMeshData, g: &GridGeometry, p: &Plot) -> bool {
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
fn full_front(k: &mut Kit<'_>, pp: &[&Plot], height: f32, bottom: f32, z: f32, margin: f32) {
    let l = pp.iter().map(|p| p.column).min().unwrap();
    let r = pp.iter().map(|p| p.column).max().unwrap() + 1;
    let t = pp.iter().map(|p| p.row).min().unwrap();
    let b = pp.iter().map(|p| p.row).max().unwrap() + 1;
    let (u0, _, v0, _) = k.grid.uv(l, t);
    let (_, u1, _, v1) = k.grid.uv(r, b);
    let v = [
        [margin, bottom, z],
        [16. - margin, bottom, z],
        [16. - margin, height, z],
        [margin, height, z],
    ]
    .map(|p| k.point(p));
    append_quad(
        &mut k.mesh.textured,
        v,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}
fn rotary(k: &mut Kit<'_>, style: &str) {
    let f = k.p;
    k.block([0.3, 15.7, 0., 2.2, 0.3, 15.7], f.dark);
    if style == "exchange" {
        // Brass distributor with four live pipe throats continuing out into
        // the surrounding pneumatic runs. Every pipe ends on the same level.
        for vertical in [false, true] {
            for at in [4., 12.] {
                tube(k, vertical, at, 3.1, 1.45, [0.67, 0.31, 0.13], 0., 16.);
            }
        }
    }
    k.ring(
        [8., 8.],
        &[
            (6.8, 2.2, f.dark),
            (7.1, 3.0, f.body),
            (6.7, 4.9, f.cap),
            (5.9, 5.65, f.edge),
            (4.7, 6.1, f.dark),
            (0., 6.1, f.body),
        ],
    );
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.;
        let (s, c) = a.sin_cos();
        let (x, z) = (8. + 5.0 * c, 8. + 5.0 * s);
        k.block([x - 0.30, x + 0.30, 6.12, 6.8, z - 0.3, z + 0.3], f.edge);
    }
    if style == "uplink" {
        k.ring(
            [8., 8.],
            &[
                (3.1, 6.1, f.dark),
                (3.4, 7.0, f.edge),
                (2.8, 8.4, f.cap),
                (3.3, 9.1, f.edge),
                (2.8, 10.5, f.cap),
                (3.3, 11.1, f.edge),
                (2.4, 12.1, f.cap),
                (0., 12.4, f.dark),
            ],
        );
    } else {
        k.ring(
            [8., 8.],
            &[
                (2.0, 6.1, f.dark),
                (2.5, 6.8, f.edge),
                (2.0, 7.3, f.cap),
                (0., 7.3, f.cap),
            ],
        );
    }
}
fn railcar(k: &mut Kit<'_>, p: &[&Plot]) {
    let f = k.p;
    // Bogies, couplings and actual mail-car wall drawing on one transverse
    // car segment. The roof joins neighboring cars along the existing track.
    for z in [1.55, 14.45] {
        for x in [3.2, 12.8] {
            k.block([x - 0.75, x + 0.75, 0., 2.1, z - 0.75, z + 0.75], f.dark);
        }
    }
    k.block([0., 16., 2.1, 3.5, 1., 15.], f.dark);
    k.block([0.2, 15.8, 3.5, 12.4, 1.05, 14.95], [0.16, 0.30, 0.29]);
    k.block([0., 16., 12.4, 13.6, 0.8, 15.2], f.cap);
    k.block([0.2, 15.8, 13.6, 14.0, 1.1, 14.9], f.edge);
    for x in [0.4, 15.0] {
        k.block([x, x + 0.6, 3.7, 12.2, 0.85, 15.15], f.dark);
    }
    full_front(k, p, 12.2, 3.7, 14.965, 0.2);
}
fn gantry(k: &mut Kit<'_>) {
    let f = k.p;
    k.block([0.2, 15.8, 0., 1.0, 0.2, 15.8], f.dark);
    for x in [0.8, 13.8] {
        k.block([x, x + 1.4, 1., 17., 1.2, 14.8], f.body);
        k.block([x - 0.25, x + 1.65, 1., 2.3, 0.85, 15.15], f.edge);
    }
    for z in [1.2, 12.8] {
        k.block([0.5, 15.5, 16., 18., z, z + 2.], f.dark);
    }
    k.block([1., 15., 15.3, 16.3, 7.3, 8.7], f.edge);
    for x in [5.2, 10.8] {
        k.block([x - 0.19, x + 0.19, 7.3, 15.3, 7.8, 8.2], f.edge);
    }
    k.block([4.1, 11.9, 3.9, 7.3, 4., 12.], f.body);
    k.block([3.8, 12.2, 7.3, 7.8, 3.7, 12.3], f.edge);
    for z in [4.4, 11.1] {
        k.block([4.3, 11.7, 4.3, 5.25, z, z + 0.6], f.dark);
    }
}
fn instrument(k: &mut Kit<'_>, p: &[&Plot]) {
    let f = k.p;
    k.block([0.3, 15.7, 0., 1.3, 0.4, 15.6], f.dark);
    k.block([0.7, 15.3, 1.3, 10.9, 0.9, 14.8], f.body);
    k.block([0.2, 15.8, 10.9, 11.7, 0.4, 15.2], f.edge);
    full_front(k, p, 10.65, 1.6, 14.815, 0.7);
    // Top seams and front feet are continuous across each twin instrument.
    for x in [1., 14.4] {
        k.block([x, x + 0.42, 1.5, 10.9, 14.8, 15.1], f.cap);
    }
}
const VAULT_NAVY: Paint=[0.11,0.19,0.28];
const VAULT_DARK: Paint=[0.062,0.105,0.17];
const VAULT_STEEL: Paint=[0.37,0.51,0.58];
const VAULT_SILVER: Paint=[0.68,0.75,0.72];
const VAULT_BRASS: Paint=[0.85,0.51,0.15];
const VAULT_HONEY: Paint=[0.99,0.72,0.29];

// Four original strongroom blocks are 64 source pixels across. The vertical
// axis of this four-square model uses half the horizontal scale. Compensate
// explicitly so the actual door and handle are round, not a squashed ellipse.
fn vault_ring(k:&mut Kit<'_>,cx:f32,cy:f32,profile:&[(f32,f32,Paint)]) {
    for q in profile.windows(2) {
        let (r,z,c)=q[0];let (s,t,_)=q[1];
        for i in 0..40 {
            let a=std::f32::consts::TAU*i as f32/40.;
            let b=std::f32::consts::TAU*(i+1)as f32/40.;
            let p=|r:f32,z:f32,a:f32|[cx+r*a.cos(),cy+2.*r*a.sin(),z];
            k.face([p(r,z,a),p(r,z,b),p(s,t,b),p(s,t,a)],c);
        }
    }
}
fn vault_handle(k:&mut Kit<'_>,a:f32) {
    let p=|r:f32,t:f32,z:f32|[8.+r*a.cos()-t*a.sin(),14.+2.*(r*a.sin()+t*a.cos()),z];
    // Solid steel-brass handle spokes extending from the circular hub to
    // the real outer brass wheel. The original wheel is not a flat decal.
    let c=VAULT_BRASS;let s=VAULT_HONEY;
    k.face([p(0.66,-0.19,14.95),p(2.3,-0.19,14.95),p(2.3,0.19,14.95),p(0.66,0.19,14.95)],s);
    for j in [-0.19,0.19] {
        k.face([p(0.66,j,14.56),p(2.3,j,14.56),p(2.3,j,14.95),p(0.66,j,14.95)],c);
    }
}
fn vault_source(p:&Plan)->bool {
    p.map=="MnDepotVault" && p.bank=="mn_depot_vault" && (p.width,p.height)==(34,26)
        && (4..8).all(|z|(16..20).all(|x| {
            let expected=match (x<18,z<6) {(true,true)=>0x1f,(false,true)=>0x20,(true,false)=>0x21,_=>0x22};
            p.cell(x,z)==Some((expected,b'Z'))
        }))
}
fn strongroom_door(k:&mut Kit<'_>) {
    k.block([0.35,15.65,2.1,25.1,0.45,12.8],VAULT_NAVY);
    k.block([0.15,15.85,25.1,26.2,0.15,13.45],VAULT_STEEL);
    k.block([0.52,15.48,2.35,24.85,12.8,13.20],VAULT_DARK);
    // Original gray square plate and four actual corner fasteners.
    k.block([0.85,15.15,2.85,24.35,13.2,13.40],VAULT_STEEL);
    k.block([1.1,14.9,3.3,23.9,13.4,13.55],VAULT_NAVY);
    for (x,y) in [(1.45,4.1),(14.55,4.1),(1.45,23.),(14.55,23.)] {
        vault_ring(k,x,y,&[(0.39,13.53,VAULT_DARK),(0.39,13.65,VAULT_STEEL),(0.29,13.78,VAULT_SILVER),(0.,13.78,VAULT_SILVER)]);
    }
    // Thick concentric steel annulus, bevel and deeply coloured door disk.
    // Modelled 40-sided full faces and extrusion replace enlarged pixels.
    vault_ring(k,8.,14.,&[(5.17,13.47,VAULT_DARK),(5.17,13.74,VAULT_STEEL),(4.96,13.9,VAULT_SILVER),(4.60,14.05,VAULT_SILVER),(4.37,14.04,VAULT_STEEL),(4.23,13.93,VAULT_DARK),(3.66,13.96,VAULT_STEEL),(3.52,14.04,VAULT_NAVY),(0.,14.04,VAULT_NAVY)]);
    for i in 0..12 {
        let a=i as f32*std::f32::consts::TAU/12.;
        let x=8.+3.94*a.cos();let y=14.+7.88*a.sin();
        vault_ring(k,x,y,&[(0.14,14.02,VAULT_DARK),(0.14,14.15,VAULT_STEEL),(0.,14.18,VAULT_SILVER)]);
    }
    // Hinges on the native right edge and locking lugs around the rim.
    for y in [7.2,18.4] {
        k.block([13.2,14.65,y,y+2.8,13.52,14.33],VAULT_DARK);
        k.block([13.35,14.4,y+0.35,y+2.45,14.33,14.62],VAULT_STEEL);
        k.block([13.7,14.09,y-0.12,y+2.92,14.62,14.79],VAULT_SILVER);
    }
    // Four spokes, round center and a separate raised handle rim.
    vault_ring(k,8.,14.,&[(2.69,14.39,VAULT_DARK),(2.69,14.77,VAULT_BRASS),(2.58,14.97,VAULT_HONEY),(2.28,14.97,VAULT_BRASS),(2.16,14.79,VAULT_DARK),(2.16,14.42,VAULT_DARK)]);
    for i in 0..4 {vault_handle(k,i as f32*std::f32::consts::FRAC_PI_2);}
    vault_ring(k,8.,14.,&[(0.74,14.28,VAULT_DARK),(0.74,14.86,VAULT_BRASS),(0.58,15.06,VAULT_HONEY),(0.44,15.13,VAULT_BRASS),(0.,15.13,VAULT_HONEY)]);
}
fn big_machine(k: &mut Kit<'_>, _pp: &[&Plot], vault: bool) {
    let f = k.p;
    k.block([0.15, 15.85, 0., 2.1, 0.15, 15.85], f.dark);
    if vault {
        strongroom_door(k);
    } else {
        // A single broad transformer/rotor in the power exchange bay.
        k.block([1., 15., 2.1, 6.0, 1., 15.], f.body);
        k.block([0.5, 15.5, 6., 7.1, 0.5, 15.5], f.edge);
        k.ring(
            [8., 8.],
            &[
                (6.35, 7.1, f.dark),
                (6.55, 8., f.cap),
                (5.7, 9., f.edge),
                (5.8, 10.5, f.body),
                (4.8, 11.2, f.cap),
                (4.2, 12.6, f.edge),
                (3.6, 13.1, f.dark),
                (0., 13.1, f.body),
            ],
        );
        for (x, z) in [(3.2, 3.2), (12.8, 3.2), (3.2, 12.8), (12.8, 12.8)] {
            k.block([x - 0.4, x + 0.4, 6.9, 11.0, z - 0.4, z + 0.4], f.edge);
        }
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(first) = plots.first() else { return };
    let plan = &plans()[first.plan];
    if !plan.map.starts_with("MnDepot") {
        return;
    }
    let f = finish(&plan.style);
    for z in (0..plan.height).step_by(2) {
        for x in (0..plan.width).step_by(2) {
            let role = plan.role(x, z);
            if !matches!(role, b'c' | b'd' | b'w' | b's') {
                continue;
            }
            let Some(pp) = rect(mesh, g, plots, role, x, z, 2, 2) else {
                continue;
            };
            let sb = mesh.solid.positions.len();
            let tb = mesh.textured.positions.len();
            let mut k = kit(mesh, g, &pp, f);
            match role {
                b'c' => gantry(&mut k),
                b'd' if plan.style == "exchange"
                    && [(4, 4), (18, 6), (12, 10), (16, 14), (4, 20), (26, 20)]
                        .contains(&(x, z)) =>
                {
                    signature::boundary_fixture(&mut k, boundary_plant::Kind::RotaryDistributor)
                }
                b'd' => rotary(&mut k, &plan.style),
                b'w' => railcar(&mut k, &pp),
                b's' => instrument(&mut k, &pp),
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
    // Each map owns at most one four-by-four transformer/strongroom assembly.
    let coords: Vec<_> = (0..plan.height)
        .flat_map(|z| {
            (0..plan.width).filter_map(move |x| (plan.role(x, z) == b'Z').then_some((x, z)))
        })
        .collect();
    if coords.len() != 16 {
        return;
    }
    let x = coords.iter().map(|p| p.0).min().unwrap();
    let z = coords.iter().map(|p| p.1).min().unwrap();
    let Some(pp) = rect(mesh, g, plots, b'Z', x, z, 4, 4) else {
        return;
    };
    let sb = mesh.solid.positions.len();
    let tb = mesh.textured.positions.len();
    if plan.style=="vault" && (!vault_source(plan) || (x,z)!=(16,4)) {return;}
    big_machine(&mut kit(mesh, g, &pp, f), &pp, plan.style == "vault");
    mesh.solid
        .cutaway_ranges
        .push(sb..mesh.solid.positions.len());
    if tb != mesh.textured.positions.len() {
        mesh.textured
            .cutaway_ranges
            .push(tb..mesh.textured.positions.len());
    }
}

#[cfg(test)]
mod vault_tests {
    use super::*;
    #[test]
    fn strongroom_uses_only_the_original_four_quarters() {
        let p=plans().iter().find(|p|p.map=="MnDepotVault").unwrap();
        assert!(vault_source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).filter_map(move|x|(p.role(x,z)==b'Z').then_some((x,z)))).count(),16);
        assert_ne!(p.role(15,4),b'Z');
        assert_ne!(p.role(20,4),b'Z');
    }
}