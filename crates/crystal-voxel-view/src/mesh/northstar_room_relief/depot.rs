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
const MAIL_DARK:Paint=[0.09,0.15,0.23];
const MAIL_STEEL:Paint=[0.30,0.40,0.48];
const MAIL_OCHRE:Paint=[0.80,0.43,0.095];
const MAIL_BOX:Paint=[0.96,0.64,0.18];
const MAIL_TAPE:Paint=[1.,0.87,0.50];
const MAIL_LEATHER:Paint=[0.55,0.26,0.15];
const MAIL_PAPER:Paint=[0.84,0.85,0.74];
const MAIL_CITY:Paint=[0.40,0.15,0.16];
const MAIL_AIR:Paint=[0.08,0.39,0.50];
fn mail_kind(p:&Plan,x:usize,z:usize)->Option<(u16,u8)> {
    if p.map!="MnDepotRings" || p.bank!="mn_depot_rings" || (p.width,p.height)!=(48,34){return None;}
    let xy=(x&!1,z&!1);
    let (id,role)=match xy {
        (38,12)|(22,20)|(22,24)=>(0x0b,b'h'),
        (8,10)|(22,10)|(34,10)|(8,18)|(12,18)|(38,18)=>(0x25,b'v'),
        (30,8)|(14,12)|(26,18)|(30,20)|(14,24)=>(0x39,b'a'),
        (6,4)|(14,4)|(6,28)|(22,28)|(38,28)=>(0x3d,b'a'),
        (4,10)|(42,10)|(42,18)|(4,26)|(42,26)=>(0x3e,b'a'),
        (8,4)|(30,28)=>(0x42,b'h'),
        (10,4)|(32,28)=>(0x43,b'h'),
        (24,8)|(18,24)=>(0x46,b'h'),
        (26,8)|(20,24)=>(0x47,b'h'),
        _=>return None,
    };
    (xy.1..xy.1+2).all(|j|(xy.0..xy.0+2).all(|i|p.cell(i,j)==Some((id,role)))).then_some((id,role))
}
fn mail_box(k:&mut Kit<'_>) {
    k.block([4.05,11.95,5.25,9.2,4.1,11.9],MAIL_OCHRE);
    k.block([4.15,11.85,9.2,9.45,4.2,11.8],MAIL_BOX);
    k.block([7.24,8.76,9.45,9.54,4.15,11.85],MAIL_TAPE);
    k.block([4.15,11.85,9.54,9.63,7.15,8.85],MAIL_TAPE);
    k.block([7.24,8.76,5.25,9.45,11.90,11.99],MAIL_TAPE);
    k.block([4.65,6.7,5.85,7.35,11.90,12.0],MAIL_PAPER);
    for y in [6.12,6.68] {k.block([4.85,6.5,y,y+0.18,12.0,12.07],MAIL_DARK);}
}
fn mail_sack(k:&mut Kit<'_>) {
    k.ring([8.,8.],&[(3.0,5.25,MAIL_LEATHER),(3.75,6.0,MAIL_LEATHER),(4.1,7.65,MAIL_LEATHER),(3.4,9.1,MAIL_OCHRE),(1.65,10.2,MAIL_LEATHER),(1.4,10.65,MAIL_TAPE),(1.55,10.95,MAIL_LEATHER),(1.85,11.7,MAIL_OCHRE),(0.,11.7,MAIL_LEATHER)]);
    k.block([5.4,8.3,10.45,10.82,7.8,8.2],MAIL_TAPE);
}
fn mail_letter(k:&mut Kit<'_>) {
    k.block([3.55,12.45,5.25,5.65,4.15,11.85],MAIL_PAPER);
    k.face([[3.6,5.67,4.25],[8.,5.67,8.25],[12.4,5.67,4.25],[12.4,5.67,4.25]],[0.72,0.75,0.68]);
    for (a,b) in [([3.65,4.3],[8.,8.2]),([8.,8.2],[12.35,4.3])] {
        let [x,z]=a;let [y,w]=b;
        k.face([[x-0.11,5.7,z],[y-0.11,5.7,w],[y+0.11,5.7,w],[x+0.11,5.7,z]],MAIL_DARK);
    }
}
fn mail_glyph(c:char)->[u8;5] {match c {
    'A'=>[2,5,7,5,5],'C'=>[7,4,4,4,7],'I'=>[7,2,2,2,7],
    'L'=>[4,4,4,4,7],'M'=>[5,7,7,5,5],'R'=>[6,5,6,5,5],
    'T'=>[7,2,2,2,2],'Y'=>[5,5,2,2,2],_=>[0;5]
}}
fn mail_marquee(k:&mut Kit<'_>,city:bool) {
    let accent=if city {MAIL_CITY}else{MAIL_AIR};
    let ink=if city {MAIL_TAPE}else{[0.67,0.97,1.]};
    for x in [0.6,14.95] {
        k.block([x,x+0.45,5.25,12.1,1.5,2.7],MAIL_STEEL);
        k.block([x-0.2,x+0.65,5.25,5.8,1.3,2.9],MAIL_DARK);
    }
    k.block([0.6,15.4,8.0,12.3,1.5,2.75],MAIL_DARK);
    k.block([0.8,15.2,8.18,12.12,2.75,2.9],accent);
    for y in [8.31,11.88] {k.block([1.0,15.0,y,y+0.16,2.9,3.03],ink);}
    let label=if city {"CITY MAIL"}else{"AIR MAIL"};
    let begin=(16.-label.len()as f32*1.50)/2.;
    for (j,c) in label.chars().enumerate(){
        for (row,mask) in mail_glyph(c).iter().enumerate(){
            for col in 0..3 {
                if mask&(1<<(2-col))!=0 {
                    let x=begin+j as f32*1.5+col as f32*0.38;
                    let y=11.5-row as f32*0.61;
                    k.block([x,x+0.35,y-0.53,y,2.91,3.06],ink);
                }
            }
        }
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if role==b'a' {
        if let Some((id,_))=mail_kind(&plans()[k.plot.plan],k.plot.x,k.plot.z) {
            if matches!(id,0x39|0x3d|0x3e){
                conveyor(k,id==0x3e);
                return true;
            }
        }
    }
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
const UPLINK_BASE:Paint=[0.12,0.21,0.28];
const UPLINK_SHADOW:Paint=[0.045,0.085,0.13];
const UPLINK_FRAME:Paint=[0.43,0.56,0.64];
const UPLINK_RIM:Paint=[0.67,0.78,0.80];
const UPLINK_CYAN:Paint=[0.24,0.81,0.94];
const UPLINK_RED:Paint=[0.74,0.16,0.22];
const UPLINK_LIT:Paint=[1.,0.43,0.47];

fn uplink_dish(k:&mut Kit<'_>) {
    // Five actual red-tipped aerials are visible source landmarks. Build
    // a braced industrial azimuth stand and a tilted parabolic reflector
    // instead of a horizontal silver bowl atop pale square masonry.
    k.block([2.55,13.45,0.,0.7,3.15,12.85],UPLINK_SHADOW);
    k.block([2.85,13.15,0.7,1.05,3.45,12.55],UPLINK_BASE);
    for x in [3.4,12.0]{for z in [4.,11.65]{
        k.block([x-0.3,x+0.3,1.05,1.35,z-0.3,z+0.3],UPLINK_FRAME);
    }}
    k.ring([8.,8.],&[(2.75,1.05,UPLINK_SHADOW),(2.75,1.75,UPLINK_BASE),
        (1.9,2.15,UPLINK_FRAME),(1.2,2.35,UPLINK_BASE),(1.1,5.65,UPLINK_BASE),
        (1.55,6.25,UPLINK_FRAME),(1.03,6.55,UPLINK_SHADOW),(0.,6.55,UPLINK_SHADOW)]);
    for (x,s) in [(4.25,-1.),(11.75,1.)]{
        k.block([x-0.42,x+0.42,1.05,1.5,6.1,9.9],UPLINK_FRAME);
        let pt=|r:f32,y:f32,z:f32|[8.+s*r,y,z];
        k.face([pt(3.75,1.5,7.15),pt(0.95,5.8,7.15),pt(0.95,5.8,8.85),pt(3.75,1.5,8.85)],UPLINK_BASE);
        k.face([pt(3.75,1.5,7.15),pt(3.75,1.5,8.85),pt(3.65,2.,8.85),pt(3.65,2.,7.15)],UPLINK_FRAME);
    }
    // The actual antenna faces an approaching player: front lip is lower
    // and the inner curved silver reflector catches the light. Rolled rim,
    // dark exterior shell and physically raised fine radial ribs.
    let profile=[(0.,6.55,UPLINK_SHADOW),(1.3,6.9,UPLINK_BASE),(2.6,7.6,UPLINK_BASE),
        (4.1,8.8,UPLINK_FRAME),(5.6,10.5,UPLINK_FRAME),(6.2,11.7,UPLINK_RIM),
        (6.0,11.98,UPLINK_RIM),(5.7,11.6,UPLINK_FRAME),(4.2,9.8,[0.51,0.68,0.73]),
        (2.7,8.35,[0.62,0.76,0.79]),(1.3,7.55,UPLINK_FRAME),(0.,7.4,UPLINK_BASE)];
    let pt=|r:f32,h:f32,a:f32|{let z=r*a.sin();[8.+r*a.cos(),h-0.40*z,8.+z]};
    for pair in profile.windows(2) {
        let (r,h,c)=pair[0];let (s,j,_)=pair[1];
        for i in 0..40{
            let a=i as f32*std::f32::consts::TAU/40.;
            let b=(i+1)as f32*std::f32::consts::TAU/40.;
            let mut v=[pt(r,h,a),pt(s,j,a),pt(s,j,b),pt(r,h,b)];
            if r==0.{v.rotate_left(1);}
            k.face(v,c);
        }
    }
    for i in 0..8{
        let a=i as f32*std::f32::consts::TAU/8.;
        // Thin stamped radial seams track the exact inner profile.
        for q in profile[6..].windows(2){
            let (r,h,_)=q[0];let(s,j,_)=q[1];
            if s<0.1{continue;}
            k.face([pt(r,h+0.06,a-0.012),pt(s,j+0.06,a-0.012),
                pt(s,j+0.06,a+0.012),pt(r,h+0.06,a+0.012)],UPLINK_RIM);
        }
    }
    // Under-reflector feedline and bright original red-tipped vertical feed.
    k.block([7.65,8.35,7.45,14.45,7.65,8.35],UPLINK_SHADOW);
    for z in [6.15,9.55]{k.block([7.9,8.1,5.35,6.32,z,z+0.25],UPLINK_FRAME);}
    k.ring([8.,8.],&[(0.65,13.65,UPLINK_SHADOW),(0.65,14.25,UPLINK_FRAME),(0.5,14.5,UPLINK_FRAME),(0.,14.5,UPLINK_FRAME)]);
    k.ring([8.,8.],&[(0.78,14.5,UPLINK_RED),(0.78,15.62,UPLINK_RED),
        (0.6,15.9,UPLINK_LIT),(0.,15.9,UPLINK_LIT)]);
}
fn uplink_power(k:&mut Kit<'_>) {
    // The original 2D high-voltage unit has an unmistakable violet warning
    // plate, tapered edge and five lower contacts. Present the same physical
    // face toward the overhead camera, rather than a huge opaque tan cap.
    let violet=[0.22,0.09,0.21];let ink=[1.,0.90,0.73];
    k.block([0.6,15.4,0.,1.05,0.8,15.2],UPLINK_SHADOW);
    k.block([0.95,15.05,1.05,5.5,1.2,14.8],UPLINK_BASE);
    // Front deck slopes toward the player; sealed casing is a bevelled
    // shell with actual low rear hinge and two longitudinal side frames.
    let y=|z:f32|10.9-0.385*z;
    let v=|x:f32,z:f32,dy:f32|[x,y(z)+dy,z];
    k.face([v(1.05,1.5,0.),v(1.05,14.65,0.),v(14.95,14.65,0.),v(14.95,1.5,0.)],UPLINK_FRAME);
    for x in [1.05,14.95]{
        let mut face=[[x,5.35,1.5],[x,5.35,14.65],v(x,14.65,0.),v(x,1.5,0.)];
        if x>8.{face.reverse();}
        k.face(face,UPLINK_BASE);
    }
    k.block([1.05,14.95,5.35,10.25,1.5,1.75],UPLINK_BASE);
    k.block([1.05,14.95,4.8,5.45,14.65,14.85],UPLINK_FRAME);
    // Black recessed backing and source violet panel. Raised cream
    // lightning zigzag is made of solid face strips, not atlas texture.
    k.face([v(2.1,2.4,0.035),v(2.1,12.15,0.035),v(13.9,12.15,0.035),v(13.9,2.4,0.035)],UPLINK_SHADOW);
    k.face([v(2.58,2.85,0.065),v(2.58,11.6,0.065),v(13.42,11.6,0.065),v(13.42,2.85,0.065)],violet);
    let q=|x,z|v(x,z,0.095);
    k.face([q(8.1,3.3),q(5.35,7.7),q(8.15,7.7),q(10.25,3.3)],ink);
    k.face([q(7.07,7.1),q(5.65,11.0),q(11.1,6.2),q(8.1,6.2)],ink);
    // Physical plate bordering, miniature steel fasteners and insulating
    // copper contacts exactly along the lower source stripe.
    for z in [2.05,12.35]{
        k.face([v(1.85,z,0.05),v(1.85,z+0.18,0.05),v(14.15,z+0.18,0.05),v(14.15,z,0.05)],UPLINK_RIM);
    }
    for x in [1.82,13.98]{
        k.face([v(x,2.15,0.06),v(x,12.5,0.06),v(x+0.17,12.5,0.06),v(x+0.17,2.15,0.06)],UPLINK_RIM);
        for z in [2.35,12.1]{
            k.block([x-0.12,x+0.25,y(z)+0.06,y(z)+0.22,z,z+0.16],UPLINK_RIM);
        }
    }
    for i in 0..5{
        let x=3.25+i as f32*2.22;
        k.block([x-0.38,x+0.38,5.2,5.59,13.05,14.14],UPLINK_SHADOW);
        k.block([x-0.19,x+0.19,5.59,5.82,13.20,13.95],UPLINK_RIM);
    }
    for (x,c) in [(3.,UPLINK_RED),(12.8,UPLINK_CYAN)]{
        let z=1.92;
        k.block([x-0.46,x+0.46,y(z),y(z)+0.33,z-0.25,z+0.25],UPLINK_SHADOW);
        k.block([x-0.28,x+0.28,y(z)+0.33,y(z)+0.5,z-0.16,z+0.16],c);
    }
}
fn uplink_truss(k:&mut Kit<'_>) {
    // Source cyan zig-zag between ON AIR / broadcast plates is a low
    // floor-side bus rack; leave original signs and paths untouched.
    k.block([3.,13.,0.,0.9,0.,16.],UPLINK_SHADOW);
    for x in [3.3,12.1] {
        k.block([x,x+0.6,0.9,4.5,0.,16.],UPLINK_FRAME);
        k.block([x+0.09,x+0.49,4.5,4.75,0.,16.],UPLINK_CYAN);
    }
    for z in [0.2,8.,15.7] {
        k.block([3.7,12.3,0.9,3.5,z-0.15,z+0.15],UPLINK_BASE);
    }
    for (a,b,za,zb) in [(3.8,12.4,0.25,8.),(12.4,3.8,8.,15.75)] {
        k.face([[a-0.20,4.05,za],[b-0.20,4.05,zb],[b+0.20,4.05,zb],[a+0.20,4.05,za]],UPLINK_CYAN);
        k.face([[a-0.20,1.1,za],[a-0.20,4.05,za],[b-0.20,4.05,zb],[b-0.20,1.1,zb]],UPLINK_FRAME);
    }
}
fn uplink_bus_source(p:&Plan,x:usize,z:usize)->bool{
    p.map=="MnDepotUplink"&&p.bank=="mn_depot_uplink"&&(p.width,p.height)==(48,34)&&
    [(28,2),(4,4),(24,4),(8,8),(16,10),(34,12),(20,14),(12,16),(38,18),(8,20),(24,20),(28,24),(32,28)].contains(&(x,z))&&
    (z..z+2).all(|j|(x..x+2).all(|i|p.cell(i,j)==Some((0x28,b'd'))))
}
fn uplink_bus(k:&mut Kit<'_>){
    // These thirteen actual amber ladder-like plates neighbor the violet
    // high-voltage warning cabinets. Six copper conductor bars with
    // ceramic-insulated ends, not the unrelated giant pale rotary cap.
    let copper=[0.66,0.295,0.15];let bright=[0.91,0.51,0.23];
    let glaze=[0.75,0.68,0.55];let dark=[0.26,0.11,0.14];
    k.block([0.7,15.3,0.,0.8,0.7,15.3],UPLINK_SHADOW);
    k.block([1.0,15.0,0.8,1.45,1.0,15.],UPLINK_BASE);
    k.block([1.45,14.55,1.45,1.85,1.45,14.55],dark);
    for x in [1.55,13.2]{
        k.block([x,x+1.25,1.85,4.65,1.4,14.6],UPLINK_BASE);
        k.block([x,x+1.25,4.65,5.05,1.4,14.6],UPLINK_FRAME);
    }
    for z in [1.45,13.75]{
        k.block([2.6,13.4,1.85,3.2,z,z+0.8],UPLINK_SHADOW);
        k.block([2.6,13.4,3.2,3.45,z,z+0.8],UPLINK_RIM);
    }
    for i in 0..6{
        let z=2.60+i as f32*1.82;
        // A flattened copper terminal bar and inset highlight on each
        // stamped strap, with contrasting end sockets.
        k.block([2.9,13.1,2.25,3.34,z-0.42,z+0.42],dark);
        k.block([3.12,12.88,3.34,4.16,z-0.37,z+0.37],copper);
        k.block([3.34,12.66,4.16,4.40,z-0.26,z+0.26],bright);
        k.block([3.55,12.45,4.4,4.45,z-0.16,z-0.045],glaze);
        for x in [3.25,12.75]{
            k.ring([x,z],&[(0.63,1.85,UPLINK_SHADOW),(0.63,2.35,UPLINK_FRAME),
                (0.44,2.55,glaze),(0.36,3.16,dark),(0.49,3.40,copper),
                (0.42,3.65,bright),(0.,3.65,copper)]);
        }
    }
    // Low, legible top rail with the original gray edge cap.
    for (x,z) in [(2.13,1.85),(13.83,1.85),(2.13,14.15),(13.83,14.15)]{
        k.block([x-0.12,x+0.12,5.05,5.18,z-0.15,z+0.15],UPLINK_RIM);
    }
}
fn uplink_kind(p:&Plan,x:usize,z:usize)->Option<u16>{
    if p.map!="MnDepotUplink" || p.bank!="mn_depot_uplink" || (p.width,p.height)!=(48,34){return None;}
    let id=match (x,z) {
        (8,2)|(38,2)|(12,4)|(16,6)|(42,20)=>0x3c,
        (28,4)|(4,6)|(24,6)|(8,10)|(16,12)|(34,14)|(20,16)|(12,18)|(38,20)|(8,22)|(24,22)|(28,26)|(32,30)=>0x29,
        (24,8|10|14|18|26|30)=>0x45,
        _=>return None,
    };
    (z..z+2).all(|j|(x..x+2).all(|i|p.cell(i,j)==Some((id,b's')))).then_some(id)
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
    k.face([p(0.66,-0.19,14.95),p(2.65,-0.19,14.95),p(2.65,0.19,14.95),p(0.66,0.19,14.95)],s);
    for j in [-0.19,0.19] {
        k.face([p(0.66,j,14.56),p(2.65,j,14.56),p(2.65,j,14.95),p(0.66,j,14.95)],c);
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
    // The source shows a massive riveted strongroom with a circular
    // dark steel door, not a pale rectangular machine slab. The shell
    // remains inside the same four authenticated Z16 blocks.
    k.block([0.35,15.65,2.1,23.8,0.45,12.8],VAULT_DARK);
    k.block([0.35,15.65,23.8,24.5,0.45,12.8],VAULT_NAVY);
    let slope=|k:&mut Kit<'_>,x:f32,y:f32,z:f32,a:f32,b:f32,c:f32| {
        k.face([[x,y,z],[a,b,z],[a,b,c],[x,y,c]],VAULT_STEEL)
    };
    slope(k,0.35,24.5,0.45,1.35,26.4,12.8);
    slope(k,14.65,26.4,0.45,15.65,24.5,12.8);
    k.block([1.35,14.65,24.5,26.4,0.45,12.8],VAULT_NAVY);
    k.block([1.56,14.44,26.4,26.58,0.72,12.55],VAULT_DARK);
    // Distinct inset armor courses on the upper shell, each protected by a
    // narrow seam and a visible silver fastener; never a blank tan top.
    for x in [1.94,5.14,8.34,11.54]{
        k.block([x,x+2.52,26.58,26.78,1.1,12.12],VAULT_NAVY);
        k.block([x+0.16,x+2.36,26.78,26.86,1.32,1.48],VAULT_STEEL);
        k.block([x+0.16,x+2.36,26.78,26.86,11.66,11.82],VAULT_STEEL);
        for z in [1.8,5.9,11.1]{
            k.block([x+0.19,x+0.30,26.78,26.96,z,z+0.19],VAULT_SILVER);
            k.block([x+2.22,x+2.33,26.78,26.96,z,z+0.19],VAULT_SILVER);
        }
    }
    // Chamfered front header, silver corners and body side reinforcements.
    k.block([0.45,15.55,24.65,25.08,12.8,13.24],VAULT_STEEL);
    k.block([1.15,14.85,25.08,25.40,12.7,13.0],VAULT_DARK);
    for x in [0.45,15.15]{
        for z in [1.9,5.1,8.3,11.5]{
            k.block([x,x+0.40,2.4,23.9,z,z+0.20],VAULT_STEEL);
            k.block([x,x+0.40,3.0,3.4,z+0.20,z+0.35],VAULT_SILVER);
        }
    }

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
    // Six visible radial dogs on the original steel ring, spaced away
    // from the existing hinges and brass wheel.
    for i in 0..6{
        let a=(i as f32+0.5)*std::f32::consts::TAU/6.;
        let p=|r:f32,t:f32,z:f32|[8.+r*a.cos()-t*a.sin(),14.+2.*(r*a.sin()+t*a.cos()),z];
        k.face([p(4.42,-0.16,14.08),p(4.87,-0.16,14.08),p(4.87,0.16,14.08),p(4.42,0.16,14.08)],VAULT_DARK);
        k.face([p(4.47,-0.12,14.11),p(4.84,-0.12,14.11),p(4.84,0.12,14.11),p(4.47,0.12,14.11)],VAULT_STEEL);
    }
    // The source gold handwheel has six spokes, a raised grip and hub.
    vault_ring(k,8.,14.,&[(2.98,14.39,VAULT_DARK),(2.98,14.77,VAULT_BRASS),(2.86,14.97,VAULT_HONEY),(2.57,14.97,VAULT_BRASS),(2.44,14.79,VAULT_DARK),(2.44,14.42,VAULT_DARK)]);
    for i in 0..6 {vault_handle(k,i as f32*std::f32::consts::TAU/6.);}
    vault_ring(k,8.,14.,&[(0.74,14.28,VAULT_DARK),(0.74,14.86,VAULT_BRASS),(0.58,15.06,VAULT_HONEY),(0.44,15.13,VAULT_BRASS),(0.,15.13,VAULT_HONEY)]);
}
const TRANSFORMER_DARK:Paint=[0.07,0.16,0.20];
const TRANSFORMER_CASE:Paint=[0.22,0.40,0.45];
const TRANSFORMER_METAL:Paint=[0.50,0.62,0.64];
const TRANSFORMER_COPPER:Paint=[0.70,0.30,0.10];
const TRANSFORMER_GOLD:Paint=[0.94,0.56,0.15];
const TRANSFORMER_EDGE:Paint=[0.99,0.77,0.37];
const TRANSFORMER_CYAN:Paint=[0.24,0.82,0.94];
const TRANSFORMER_LIGHT:Paint=[0.72,0.96,1.0];

fn exchange_source(p:&Plan)->bool {
    p.map=="MnDepotExchange" && p.bank=="mn_depot_exchange" && (p.width,p.height)==(34,26)
        && (10..14).all(|z|(28..32).all(|x| {
            let expected=match (x<30,z<12) {(true,true)=>0x1f,(false,true)=>0x20,(true,false)=>0x21,_=>0x22};
            p.cell(x,z)==Some((expected,b'Z'))
        }))
}
// The two original copper bars are long multi-coil banks, running north
// and south on either side of the cyan discharge lane. Compensate for
// the four-square floor group's x/y scaling to make circular windings.
fn exchange_coil(k:&mut Kit<'_>,cx:f32,cy:f32,profile:&[(f32,f32,Paint)]) {
    for pair in profile.windows(2) {
        let (r,z,c)=pair[0];let (s,t,_)=pair[1];
        for i in 0..20 {
            let a=i as f32*std::f32::consts::TAU/20.;
            let b=(i+1)as f32*std::f32::consts::TAU/20.;
            let p=|r:f32,z:f32,a:f32|[cx+r*a.cos(),cy+2.*r*a.sin(),z];
            let mut v=[p(r,z,a),p(r,z,b),p(s,t,b),p(s,t,a)];
            if r==0. {v.rotate_left(1);}
            k.face(v,c);
        }
    }
}
fn exchange_bus(k:&mut Kit<'_>,a:[f32;2],b:[f32;2]) {
    let dx=b[0]-a[0];let dz=b[1]-a[1];
    let l=(dx*dx+dz*dz).sqrt();
    let n=[-dz/l*0.14,dx/l*0.14];
    let p=|v:[f32;2],s:f32,y:f32|[v[0]+n[0]*s,y,v[1]+n[1]*s];
    k.face([p(a,-1.,8.1),p(a,1.,8.1),p(b,1.,8.1),p(b,-1.,8.1)],TRANSFORMER_CYAN);
    for t in [-1.,1.] {k.face([p(a,t,7.6),p(a,t,8.1),p(b,t,8.1),p(b,t,7.6)],TRANSFORMER_LIGHT);}
}
fn exchange_transformer(k:&mut Kit<'_>) {
    k.block([0.6,15.4,2.1,3.25,0.6,15.4],TRANSFORMER_CASE);
    k.block([0.4,15.6,3.25,3.75,0.4,15.6],TRANSFORMER_METAL);
    k.block([1.,15.,3.75,4.1,1.,15.],TRANSFORMER_DARK);
    for cx in [3.85,12.15] {
        for z in [1.7,13.2] {
            k.block([cx-2.05,cx+2.05,4.1,5.5,z,z+1.1],TRANSFORMER_CASE);
            k.block([cx-1.8,cx+1.8,5.5,6.0,z+0.08,z+1.02],TRANSFORMER_METAL);
        }
        let cy=8.0;
        exchange_coil(k,cx,cy,&[(0.,1.2,TRANSFORMER_DARK),(1.65,1.2,TRANSFORMER_METAL),(1.65,1.8,TRANSFORMER_DARK),(1.37,2.05,TRANSFORMER_DARK),(1.37,13.95,TRANSFORMER_DARK),(1.65,14.2,TRANSFORMER_METAL),(1.65,14.8,TRANSFORMER_METAL),(0.,14.8,TRANSFORMER_DARK)]);
        // Six distinct copper winding bands seen in the exact source.
        for j in 0..6 {
            let z=2.18+j as f32*1.83;
            exchange_coil(k,cx,cy,&[(1.38,z,TRANSFORMER_COPPER),(1.66,z+0.12,TRANSFORMER_COPPER),(1.82,z+0.25,TRANSFORMER_GOLD),(1.82,z+1.28,TRANSFORMER_EDGE),(1.70,z+1.46,TRANSFORMER_COPPER),(1.39,z+1.58,TRANSFORMER_COPPER)]);
            exchange_coil(k,cx,cy,&[(1.822,z+0.26,TRANSFORMER_GOLD),(1.822,z+0.41,TRANSFORMER_METAL)]);
        }
        for z in [1.1,14.9] {
            k.block([cx-0.3,cx+0.3,7.65,8.35,z-0.3,z+0.3],TRANSFORMER_COPPER);
        }
    }
    // Source central cyan channel, framed like the original electric bus.
    k.block([6.0,10.,4.1,5.15,0.8,15.2],TRANSFORMER_CASE);
    for x in [6.1,9.35] {
        k.block([x,x+0.55,5.15,8.4,1.,15.],TRANSFORMER_DARK);
        k.block([x+0.05,x+0.5,8.4,8.6,1.,15.],TRANSFORMER_CYAN);
    }
    let path=[[7.0,1.65],[9.0,3.75],[7.0,5.9],[9.0,8.0],[7.0,10.1],[9.0,12.25],[7.0,14.35]];
    for point in path {k.block([point[0]-0.25,point[0]+0.25,5.15,7.65,point[1]-0.25,point[1]+0.25],TRANSFORMER_METAL);}
    for pair in path.windows(2){exchange_bus(k,pair[0],pair[1]);}
    // Original side-fed twin copper tubes enter the outer enclosure
    // from the existing adjacent solid trunk, no extension over aisles.
    for z in [4.1,11.9] {
        k.block([0.,1.9,4.1,6.1,z-0.72,z+0.72],TRANSFORMER_COPPER);
        k.block([0.15,0.65,3.9,6.3,z-0.85,z+0.85],TRANSFORMER_METAL);
    }
}
fn big_machine(k: &mut Kit<'_>, _pp: &[&Plot], vault: bool) {
    let f = k.p;
    k.block([0.15, 15.85, 0., 2.1, 0.15, 15.85], f.dark);
    if vault {
        strongroom_door(k);
    } else if exchange_source(&plans()[k.plot.plan]) {
        exchange_transformer(k);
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
fn append_mail(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot],plan:&Plan) {
    if plan.map!="MnDepotRings"{return;}
    for z in (0..plan.height).step_by(2) {
        for x in (0..plan.width).step_by(2) {
            let Some((id,role))=mail_kind(plan,x,z)else{continue;};
            let wide=match id {
                0x42=>mail_kind(plan,x+2,z)==Some((0x43,b'h')),
                0x46=>mail_kind(plan,x+2,z)==Some((0x47,b'h')),
                0x43|0x47=>continue,
                _=>false,
            };
            if matches!(id,0x42|0x46)&&!wide{continue;}
            let Some(pp)=rect(mesh,g,plots,role,x,z,if wide{4}else{2},2)else{continue;};
            let start=mesh.solid.positions.len();
            let mut k=kit(mesh,g,&pp,finish(&plan.style));
            match id {
                0x0b|0x25=>mail_box(&mut k),
                0x39=>mail_letter(&mut k),
                0x3d|0x3e=>mail_sack(&mut k),
                0x42|0x46=>mail_marquee(&mut k,id==0x42),
                _=>continue,
            }
            let end=k.mesh.solid.positions.len();
            k.mesh.solid.cutaway_ranges.push(start..end);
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
    append_mail(mesh,g,plots,plan);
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
                b'd' if uplink_bus_source(plan,x,z)=>uplink_bus(&mut k),
                b'd' => rotary(&mut k, &plan.style),
                b'w' => railcar(&mut k, &pp),
                b's' => match uplink_kind(plan,x,z){
                    Some(0x3c)=>uplink_dish(&mut k),
                    Some(0x29)=>uplink_power(&mut k),
                    Some(0x45)=>uplink_truss(&mut k),
                    _=>instrument(&mut k,&pp),
                },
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
    if plan.style=="exchange" && (!exchange_source(plan) || (x,z)!=(28,10)) {return;}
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
    fn uplink_models_only_exact_original_instrument_quarters(){
        let p=plans().iter().find(|p|p.map=="MnDepotUplink").unwrap();
        let mut counts=[0;3];
        for z in 0..p.height {for x in 0..p.width {
            if let Some(id)=uplink_kind(p,x,z) {counts[match id{0x3c=>0,0x29=>1,0x45=>2,_=>panic!("unknown device")}]+=1;}
        }}
        assert_eq!(counts,[5,13,6]);
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z)))
            .filter(|&(x,z)|uplink_bus_source(p,x,z)).count(),13);
        assert!(uplink_bus_source(p,4,4));
        assert!(!uplink_bus_source(p,4,6)&&!uplink_bus_source(p,8,2));
        assert_eq!(uplink_kind(p,24,12),None); // existing ON AIR plaque
        assert_eq!(uplink_kind(p,24,16),None); // broadcast signal plaque
    }
    #[test]
    fn actual_ring_mail_preserves_parcels_letters_sacks_and_signs(){
        let p=plans().iter().find(|p|p.map=="MnDepotRings").unwrap();
        let mut counts=[0;4];
        for z in (0..p.height).step_by(2){for x in (0..p.width).step_by(2){
            if let Some((id,_))=mail_kind(p,x,z){counts[match id{
                0x0b|0x25=>0,0x39=>1,0x3d|0x3e=>2,0x42|0x43|0x46|0x47=>3,_=>panic!("unexpected parcel")
            }]+=1;}
        }}
        assert_eq!(counts,[9,5,10,8]);
        assert_eq!(mail_kind(p,8,4),Some((0x42,b'h')));
        assert_eq!(mail_kind(p,10,4),Some((0x43,b'h')));
        assert_eq!(mail_kind(p,4,4),None);
    }
    #[test]
    fn exchange_transformer_uses_the_four_original_coil_plates() {
        let p=plans().iter().find(|p|p.map=="MnDepotExchange").unwrap();
        assert!(exchange_source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).filter_map(move|x|(p.role(x,z)==b'Z').then_some((x,z)))).count(),16);
        assert_ne!(p.role(27,10),b'Z'); // neighboring twin tube trunk
        assert_ne!(p.role(32,10),b'Z'); // external wall
    }
    #[test]
    fn strongroom_uses_only_the_original_four_quarters() {
        let p=plans().iter().find(|p|p.map=="MnDepotVault").unwrap();
        assert!(vault_source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).filter_map(move|x|(p.role(x,z)==b'Z').then_some((x,z)))).count(),16);
        assert_ne!(p.role(15,4),b'Z');
        assert_ne!(p.role(20,4),b'Z');
    }
}
