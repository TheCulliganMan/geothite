//! Native Link Club additions are usable architectural volume, not an image of
//! furniture on original lobby floor. All groups are inside the exact blocked
//! expansion coordinates. The original console platforms and Link warps remain
//! the older, authoritative models; no geometry touches their legacy envelope.
use super::*;
#[path="time_archive.rs"]
mod time_archive;

fn accent(style: &str) -> Paint {
    match style {
        "link-trade" => [0.66, 0.12, 0.13],
        "link-time" => [0.83, 0.51, 0.13],
        "link-battle" => [0.14, 0.35, 0.66],
        _ => [0.10, 0.47, 0.44],
    }
}
const CASE: Paint = [0.125, 0.245, 0.43];
const RED: Paint = [0.66, 0.17, 0.18];
const BRASS: Paint = [0.74, 0.49, 0.22];
const STEEL: Paint = [0.38, 0.53, 0.64];
const DARK: Paint = [0.07, 0.12, 0.19];
const CREAM: Paint = [0.91, 0.82, 0.62];
const SCREEN: Paint = [0.21, 0.75, 0.69];

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let p = &plans()[k.plot.plan];
    if !p.style.starts_with("link-") {
        return false;
    }
    match role {
        // The old dark border is a cutaway thin base/plinth, not six-foot
        // chunks of generic wall covering the front view.
        b'e' | b'f' => {
            let h = if role == b'f' { 2.4 } else { 5.8 };
            k.block([0., 16., 0., 0.8, 0., 16.], DARK);
            k.block([0., 16., 0.8, h - 0.8, 0., 16.], CASE);
            k.block([0., 16., h - 0.8, h, 0., 16.], STEEL);
            // Solid, chamfered architectural cap; no pasted raster border.
            k.block([0.5, 15.5, h, h + 0.14, 0.5, 15.5], STEEL);
        }
        // A complete group is assembled below; clipping retains art at its
        // own feet, never a half object protruding into the opposite aisle.
        _ => {}
    }
    true
}
pub(super) fn group<'a>(
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    plots: &'a [Plot],
    role: u8,
    [x, z, w, h]: [usize; 4],
) -> Option<Vec<&'a Plot>> {
    let members: Vec<_> = plots
        .iter()
        .filter(|p| {
            p.role == role
                && (x..x + w).contains(&p.x)
                && (z..z + h).contains(&p.z)
                && p.indices(g.width)
                    .iter()
                    .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
        })
        .collect();
    (members.len() == w * h).then_some(members)
}
pub(super) fn model<'a>(
    mesh: &'a mut TerrainMeshData,
    g: &'a GridGeometry,
    p: &[&Plot],
    f: Finish,
) -> Kit<'a> {
    let l = p.iter().map(|p| p.column).min().unwrap();
    let r = p.iter().map(|p| p.column).max().unwrap() + 1;
    let t = p.iter().map(|p| p.row).min().unwrap();
    let b = p.iter().map(|p| p.row).max().unwrap() + 1;
    let (x, _, z, _) = g.bounds(l, t);
    let (_, e, _, s) = g.bounds(r, b);
    Kit {
        mesh,
        grid: g,
        plot: *p[0],
        p: f,
        origin: [x, z],
        scale: [(e - x) / 16., g.tile_height / 8., (s - z) / 16.],
    }
}
pub(super) fn wall_picture(k: &mut Kit<'_>, p: &[&Plot], y0: f32, y1: f32, z: f32) {
    framed_picture(k, p, [0.05, 15.95], [y0, y1], z);
}

/// Fit the complete live painting into a case, leaving its mouldings exposed.
pub(super) fn framed_picture(
    k: &mut Kit<'_>,
    p: &[&Plot],
    [x0, x1]: [f32; 2],
    [y0, y1]: [f32; 2],
    z: f32,
) {
    let l = p.iter().map(|p| p.column).min().unwrap();
    let r = p.iter().map(|p| p.column).max().unwrap() + 1;
    let t = p.iter().map(|p| p.row).min().unwrap();
    let b = p.iter().map(|p| p.row).max().unwrap() + 1;
    let (u0, _, v0, _) = k.grid.uv(l, t);
    let (_, u1, _, v1) = k.grid.uv(r, b);
    let points = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]].map(|v| k.point(v));
    append_quad(
        &mut k.mesh.textured,
        points,
        [0., 0., 1.],
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
        [1.; 4],
    );
}
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [3, 4, 5, 5, 3],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'J' => [1, 1, 1, 5, 2],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'Q' => [2, 5, 5, 7, 3],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'X' => [5, 5, 2, 5, 5],
        b'Y' => [5, 5, 2, 2, 2],
        b'Z' => [7, 1, 2, 4, 7],
        b'-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    }
}
// Northstar's widened PC2F native art has separate NETWORK DESK and PC
// plates above their actual service positions, with brass wall ribs between
// the dark blue inset panels. Do not stretch one tiny heading across both.
fn lobby_plate(k:&mut Kit<'_>, [x0,x1]:[f32;2], text:&str, color:Paint) {
    k.block([x0,x1,23.15,30.45,12.9,15.74],DARK);
    k.block([x0,x1,30.15,30.47,15.74,15.97],color);
    k.block([x0,x1,23.15,23.45,15.74,15.97],color);
    for x in [x0,x1-0.05] {k.block([x,x+0.05,23.45,30.15,15.75,15.97],color);}
    let slots=(text.len()*4-1) as f32;
    let step=(1.20*k.scale[1]/k.scale[0]).min((x1-x0-0.38)/slots);
    let left=(x0+x1-slots*step)*0.5;
    for (i,c) in text.bytes().enumerate(){for (row,bits) in glyph(c).into_iter().enumerate(){for j in 0..3 {
        if bits&(4>>j)!=0 {let x=left+(4*i+j) as f32*step;let y=29.75-(row+1) as f32*1.20;k.block([x,x+step,y,y+1.20,15.86,16.0],CREAM);}
    }}}
}
fn lobby_rear(k:&mut Kit<'_>) {
    let p=&plans()[k.plot.plan];debug_assert_eq!(p.map,"Pokecenter2F");
    debug_assert!((0..2).all(|z|(16..26).all(|x|p.cell(x,z)==Some((0,b'a')))));
    k.block([0.,16.,0.,1.25,12.55,16.],DARK);
    k.block([0.,16.,1.25,23.2,13.05,15.6],CASE);
    k.block([0.,16.,30.5,31.0,12.55,16.],STEEL);
    k.block([0.,16.,31.0,31.27,12.4,16.],BRASS);
    // Native 2D blue recessed wall sections and the two gold support ribs.
    for (a,b) in [(0.20,1.55),(3.22,4.7),(4.9,6.35),(6.55,8.0),(8.2,9.65),(9.85,11.12),(12.85,14.1),(14.3,15.82)] {
        k.block([a,b,5.0,22.55,15.62,15.82],DARK);
        k.block([a+0.085,b-0.085,5.4,22.12,15.83,15.92],STEEL);
        k.block([a+0.15,b-0.15,5.8,21.72,15.93,15.97],CASE);
        k.block([a+0.25,b-0.25,18.75,19.12,15.98,16.0],[0.29,0.49,0.63]);
    }
    for (a,b) in [(1.65,3.10),(11.23,12.71)] {
        k.block([a,b,1.3,23.15,12.75,15.80],CASE);
        k.block([a,b,18.0,22.6,15.81,15.92],BRASS);
        for i in 0..5 {let x=a+0.11+i as f32*(b-a-0.22)/5.;k.block([x,x+0.09,18.2,22.4,15.93,16.0],CREAM);}
        k.block([a-0.08,b+0.08,17.4,18.0,15.82,16.0],BRASS);
    }
    k.block([0.,16.,4.45,4.8,15.60,16.],BRASS);
    lobby_plate(k,[0.11,7.88],"NETWORK DESK",[0.15,0.58,0.49]);
    lobby_plate(k,[8.10,12.71],"PC",[0.36,0.65,0.86]);
    // Remaining right header is the original dark blue/gold wall trim,
    // unlabelled rather than a duplicate or made-up destination.
    k.block([12.85,15.90,23.15,30.45,13.05,15.7],CASE);
    k.block([12.85,15.90,30.0,30.3,15.72,16.],BRASS);
}
fn rear(k: &mut Kit<'_>, _p: &[&Plot]) {
    let plan=&plans()[k.plot.plan];
    if plan.style=="link-lobby" {lobby_rear(k);return;}
    let Some(name)=(match plan.map.as_str(){
        "TradeCenter"=>Some("TRADE EXCHANGE"),
        "Colosseum"=>Some("BATTLE GALLERY"),
        "TimeCapsule"=>Some("TIME ARCHIVE"),
        _=>None,
    }) else {return;};
    let tint=accent(&plan.style);
    pod_rear(k,name,tint);
}
fn pod_rear(k:&mut Kit<'_>,name:&str,tint:Paint){
    // Real deep architectural shell as tall as the original source
    // consoles, preserving the old blocked 10..21 rear strip. The 005bc
    // actual capture had a low open wall and isolated title pedestal.
    k.block([0.,16.,0.,1.5,12.4,16.],DARK);
    k.block([0.,16.,1.5,32.8,13.0,15.55],CASE);
    k.block([0.,16.,32.8,33.40,12.6,16.],STEEL);
    k.block([0.,16.,33.40,33.82,12.4,16.],BRASS);
    // Vertically inset navy steel panel bays seen in the original 2D
    // rear arches with alternating gold columns; physical fluted reveals.
    for (a,b) in [(0.2,1.63),(2.93,4.25),(4.42,5.73),(5.97,7.38),(8.78,10.06),(10.30,11.69),(11.89,13.16),(14.57,15.82)] {
        k.block([a,b,5.0,22.55,15.55,15.78],DARK);
        k.block([a+0.075,b-0.075,5.35,22.12,15.78,15.90],STEEL);
        k.block([a+0.13,b-0.13,6.0,21.72,15.91,15.97],CASE);
        k.block([a+0.18,b-0.18,20.0,20.34,15.98,16.],STEEL);
    }
    for (a,b) in [(1.70,2.83),(7.53,8.65),(13.30,14.45)] {
        k.block([a,b,2.0,23.05,12.85,15.82],CASE);
        k.block([a,b,17.3,22.6,15.83,15.95],BRASS);
        for i in 0..5 {let x=a+0.09+i as f32*(b-a-0.18)/5.;k.block([x,x+0.06,17.7,22.4,15.96,16.],CREAM);}
        for y in [16.95,22.6] {k.block([a-0.06,b+0.06,y,y+0.36,15.81,16.],BRASS);}
    }
    k.block([0.,16.,4.4,4.9,15.56,16.],STEEL);
    k.block([0.08,15.92,4.90,5.18,15.56,16.],tint);
    // Actual source title is left-aligned on the right service wall, not
    // centered over every machine. Same readable raised glyph grammar.
    lobby_plate(k,[0.20,8.70],name,tint);
    k.block([8.85,15.92,30.13,30.44,15.56,16.],BRASS);
}
fn sofa(k: &mut Kit<'_>) {
    signature::sofa(k);
}
fn cabinet(k: &mut Kit<'_>, p: &[&Plot], h: f32) {
    k.block([0.3, 15.7, 0.1, 1.25, 1., 15.], DARK);
    k.block([0.3, 15.7, 1.25, h - 1.2, 1.2, 14.9], CASE);
    k.block([0., 16., h - 1.2, h, 0.7, 15.5], CREAM);
    let _ = p;
    let door = [0.37, 0.49, 0.54];
    for x in [0.8, 6.0, 11.15] {
        let right = (x + 4.05_f32).min(15.15_f32);
        k.block([x, right, 1.85, h - 1.6, 14.91, 15.10], DARK);
        k.block([x + 0.23, right - 0.23, 2.1, h - 1.85, 15.1, 15.23], door);
        k.block(
            [x + 0.48, right - 0.48, 2.5, 3.15, 15.24, 15.40],
            accent(&plans()[k.plot.plan].style),
        );
        let handle = (x + right) / 2.;
        k.block(
            [handle - 0.56, handle + 0.56, h - 2.6, h - 2.3, 15.23, 15.48],
            CREAM,
        );
    }
}
fn books(k: &mut Kit<'_>, x: f32, z: f32, base: f32, span: f32) {
    for (i, color) in [CASE, RED, CREAM, [0.14,0.40,0.31], BRASS].into_iter().enumerate() {
        let w=span/5.;
        let left=x+i as f32*w;
        let h=2.1+(i%3) as f32*0.52;
        k.block([left,left+w-0.10,base,base+h,z,z+2.05],color);
        k.block([left+0.12,left+w-0.22,base+0.35,base+0.51,z+2.05,z+2.13],CREAM);
    }
}
fn planter(k: &mut Kit<'_>, x: f32, z: f32, base: f32, bloom: bool) {
    let pot=if bloom {[0.53,0.21,0.12]}else{[0.79,0.70,0.48]};
    k.block([x-1.35,x+1.35,base,base+1.4,z-1.2,z+1.2],pot);
    k.block([x-1.5,x+1.5,base+1.4,base+1.65,z-1.35,z+1.35],CREAM);
    for (dx,dz,h) in [(-0.85,-0.3,2.8),(0.1,0.3,3.6),(0.84,-0.15,2.55)] {
        let y=base+h;
        k.block([x+dx-0.16,x+dx+0.16,base+1.5,y,z+dz-0.15,z+dz+0.15],[0.16,0.32,0.16]);
        k.block([x+dx-0.72,x+dx+0.72,y-0.5,y,z+dz-0.38,z+dz+0.38],[0.23,0.56,0.26]);
        k.block([x+dx-0.37,x+dx+0.37,y,y+0.48,z+dz-0.31,z+dz+0.31],
            if bloom { [0.91,0.34,0.36] } else { [0.38,0.67,0.29] });
    }
}
fn reader(k: &mut Kit<'_>, x: f32, z: f32, base: f32, span: f32) {
    k.block([x,x+span,base,base+0.45,z,z+2.1],DARK);
    k.block([x+0.18,x+span-0.18,base+0.45,base+0.63,z+0.18,z+1.93],CREAM);
    k.block([x+0.40,x+span-0.40,base+0.63,base+0.76,z+0.31,z+1.08],SCREEN);
    for i in 0..3 {
        let a=x+span*(0.18+i as f32*0.23);
        k.block([a,a+span*0.15,base+0.63,base+0.80,z+1.32,z+1.72],CASE);
    }
}
fn service_counter(k: &mut Kit<'_>, tall: bool) {
    let h=if tall {10.2} else {6.5};
    k.block([0.4,15.6,0.05,1.1,0.8,15.2],DARK);
    k.block([0.55,15.45,1.1,h-0.8,1.0,14.95],RED);
    k.block([0.42,15.58,h-0.82,h,0.65,15.35],CREAM);
    // Ivory front panels and brass reveal, directly reflecting the
    // source red/cream counter rather than a generic clinical cabinet.
    for i in 0..3 {
        let a=0.8+i as f32*5.1;
        k.block([a,a+4.25,1.9,h-1.2,14.95,15.12],DARK);
        k.block([a+0.16,a+4.09,2.15,h-1.45,15.12,15.27],CREAM);
        k.block([a+0.43,a+3.82,h-2.1,h-1.77,15.28,15.44],BRASS);
    }
    if tall {
        books(k,0.85,1.1,h,4.0);
        k.block([5.25,8.15,h,h+3.45,0.9,3.5],RED);
        k.block([5.55,7.85,h+0.65,h+2.95,3.51,3.68],DARK);
        k.block([5.80,7.60,h+1.0,h+2.60,3.70,3.84],SCREEN);
        reader(k,5.1,4.15,h,3.2);
        planter(k,10.25,2.1,h,false);
        k.block([13.1,14.7,h,h+0.35,1.35,2.95],BRASS);
        k.block([13.67,14.13,h+0.35,h+3.15,2.0,2.36],DARK);
        k.block([12.72,15.1,h+2.85,h+3.6,1.05,3.35],BRASS);
        k.block([13.05,14.77,h+3.6,h+3.9,1.38,3.02],CREAM);
    } else { reader(k,5.4,5.8,h,5.2); }
}
fn ticket_console(k: &mut Kit<'_>) {
    // The source gold service kiosk in the teal lounge is upright and
    // practical; it must not become another featureless white table.
    k.block([1.1,14.9,0.1,1.4,1.4,14.7],DARK);
    k.block([1.35,14.65,1.4,10.1,1.65,14.4],[0.64,0.34,0.09]);
    k.block([1.1,14.9,10.1,11.2,1.4,14.65],BRASS);
    k.block([2.2,13.8,2.3,9.65,14.42,14.65],BRASS);
    k.block([3.1,12.9,5.6,8.75,14.66,14.88],DARK);
    k.block([3.6,12.4,6.1,8.25,14.90,15.04],CREAM);
    k.block([4.1,11.9,6.6,7.75,15.05,15.18],[0.44,0.22,0.065]);
    k.block([4.15,10.7,3.4,3.82,14.67,15.04],DARK);
    k.block([11.6,12.8,3.1,4.1,14.65,15.15],RED);
}
// The source far-right desk is two different small fixtures: a rooted
// ivory planter at x24 and a red/cream bell counter at x25. Keep the actual
// PC next door independently owned by its native computer renderer.
fn lobby_bell_counter(k:&mut Kit<'_>) {
    let p=&plans()[k.plot.plan];debug_assert_eq!(p.map,"Pokecenter2F");
    debug_assert!((24..26).all(|x|p.cell(x,2)==Some((5,b'g'))));
    let leaf=[0.16,0.39,0.21];let young=[0.42,0.66,0.28];
    k.ring([3.75,8.2],&[(1.6,0.15,DARK),(2.1,0.30,CREAM),(2.4,3.4,CREAM),(2.52,3.68,STEEL),(2.06,3.91,CREAM),(1.83,3.98,[0.24,0.21,0.11]),(0.,3.98,[0.24,0.21,0.11])]);
    for (a,h) in [(0.1_f32,8.6),(1.35,7.5),(2.65,9.2),(3.85,7.8),(5.0,8.7)] {
        let (u,v)=(a.cos(),a.sin());let mid=[3.75+u*1.2,6.35,8.2+v*2.0];let top=[3.75+u*2.2,h,8.2+v*3.2];let root=[3.75,3.9,8.2];
        let l=[mid[0]-v*0.62,mid[1],mid[2]+u*0.62];let r=[mid[0]+v*0.62,mid[1],mid[2]-u*0.62];
        k.face([root,l,top,mid],leaf);k.face([root,mid,top,r],young);
        k.face([mid,top,l,root],leaf);k.face([r,top,mid,root],young);
    }
    k.block([8.1,15.85,0.08,0.85,0.75,15.25],DARK);
    k.block([8.3,15.65,0.85,7.0,0.95,14.95],RED);
    k.block([8.05,15.9,7.0,7.75,0.65,15.35],CREAM);
    k.block([8.55,15.4,1.6,6.55,14.96,15.08],DARK);
    k.block([8.75,15.2,1.9,6.25,15.09,15.25],RED);
    k.block([8.9,15.05,5.85,6.12,15.26,15.42],BRASS);
    // Small metallic service bell, mounted on the native cream counter.
    k.ring([12.,7.45],&[(2.10,7.75,DARK),(2.28,7.95,BRASS),(2.08,8.20,BRASS),(1.65,8.68,[0.83,0.64,0.28]),(1.25,9.40,BRASS),(0.65,9.66,[0.84,0.63,0.27]),(0.22,10.05,DARK),(0.42,10.30,BRASS),(0.,10.32,CREAM)]);
}
fn visitor_seats(k: &mut Kit<'_>) {
    for x in [1.0,8.3] {
        k.block([x,x+6.6,0.1,0.6,2.0,13.9],DARK);
        k.block([x+0.4,x+6.2,0.6,2.7,2.45,13.45],CASE);
        k.block([x+0.1,x+6.5,2.7,4.1,2.0,13.7],RED);
        k.block([x+0.1,x+6.5,2.5,7.35,2.0,3.7],CREAM);
        k.block([x+0.28,x+6.32,6.85,7.55,1.8,3.95],RED);
    }
}
fn lobby_furnishing(k: &mut Kit<'_>, p: &[&Plot], [x,z,_,_]: [usize;4]) {
    match (x,z) {
        (2,12) => {
            cabinet(k,p,5.5);
            planter(k,3.6,5.2,5.5,true);
            planter(k,8.0,6.6,5.5,true);
            planter(k,12.3,5.2,5.5,true);
        }
        (8,12) | (22,10) => {
            cabinet(k,p,6.7);
            books(k,1.3,5.2,6.7,12.9);
        }
        (16,10) => service_counter(k,false),
        (20,12) => visitor_seats(k),
        _ => cabinet(k,p,6.7),
    }
}
// The native Trade Exchange has six ivory/blue storage units, not the
// giant generic white desktop used as fallback. Model their discrete closed
// trays, hinged fronts, label recesses and handles in the exact j rectangle.
fn trade_records(k: &mut Kit<'_>) {
    let p=&plans()[k.plot.plan];
    debug_assert_eq!(p.map,"TradeCenter");
    debug_assert!((10..12).all(|z|(12..18).all(|x|p.cell(x,z)==Some((3,b'j')))));
    k.block([0.28,15.72,0.1,1.0,0.55,15.35],DARK);
    k.block([0.40,15.60,1.0,1.75,0.7,15.2],STEEL);
    for i in 0..6 {
        let x=0.46+i as f32*2.53;
        k.block([x,x+2.42,1.75,10.2,1.1,14.7],CASE);
        k.block([x-0.07,x+2.49,10.2,10.55,0.86,14.92],CREAM);
        for y in [2.15,6.1] {
            k.block([x+0.12,x+2.3,y,y+3.45,14.71,14.93],DARK);
            k.block([x+0.27,x+2.15,y+0.25,y+3.2,14.94,15.02],CREAM);
            k.block([x+0.50,x+1.92,y+0.62,y+2.80,15.03,15.12],STEEL);
            k.block([x+0.65,x+1.77,y+2.15,y+2.43,15.13,15.31],DARK);
            k.block([x+0.77,x+1.65,y+2.20,y+2.37,15.32,15.43],CREAM);
        }
        // Actual source top storage finish is cream with subdued inset blue.
        k.block([x+0.17,x+2.25,10.56,10.7,2.1,13.8],STEEL);
        k.block([x+0.3,x+2.12,10.71,10.82,2.28,13.55],CREAM);
        k.block([x+0.65,x+1.77,10.83,10.91,8.3,10.7],DARK);
    }
}
// Six native teal spectator chairs on the court's existing south row.
// Their solid feet and short backs never occupy the adjacent passable cell.
fn battle_seats(k: &mut Kit<'_>) {
    let p=&plans()[k.plot.plan];
    debug_assert_eq!(p.map,"Colosseum");
    debug_assert!((12..18).all(|x|p.cell(x,10)==Some((0x10,b'j'))&&p.cell(x,11)==Some((0x10,b'.'))));
    let teal=[0.14,0.53,0.48];let aqua=[0.33,0.75,0.66];
    for i in 0..6 {
        let x=0.31+i as f32*2.57;
        for z in [2.2,11.9] {
            k.block([x+0.19,x+0.51,0.1,3.2,z,z+0.5],DARK);
            k.block([x+1.86,x+2.18,0.1,3.2,z,z+0.5],DARK);
        }
        k.block([x+0.10,x+2.28,3.05,3.45,1.2,13.4],STEEL);
        k.block([x+0.02,x+2.36,3.45,4.6,1.0,13.6],teal);
        k.block([x+0.22,x+2.16,4.6,4.79,1.4,12.8],aqua);
        // Spectators face the court to the north; backrest is on the south.
        k.block([x+0.10,x+2.28,4.1,8.7,11.5,13.65],teal);
        k.block([x+0.22,x+2.16,8.7,9.02,11.65,13.48],aqua);
        k.block([x+0.30,x+2.08,4.9,8.2,13.66,13.78],CASE);
        k.block([x+0.46,x+1.92,7.5,8.05,13.79,13.91],aqua);
    }
}
fn console(k: &mut Kit<'_>, _p: &[&Plot], mode: &str) {
    if mode=="link-time" && time_archive::source(&plans()[k.plot.plan],k.plot.x,k.plot.z) {
        floor_material::furnishing_base(k,8,4);
        time_archive::machine(k);
    } else {signature::link_console(k, mode);}
}
fn legacy_upper(k:&mut Kit<'_>, x:usize, title:&str, tint:Paint) {
    // Only existing native WALL front quarters, supported by the actual
    // low 16px enclosure. Northstar's expanded left portal wall is a
    // continuous upper architectural fascia rather than a void.
    k.block([0.,16.,15.85,31.6,1.0,15.1],CASE);
    k.block([0.,16.,31.6,32.15,0.75,15.7],STEEL);
    k.block([0.,16.,32.15,32.5,0.6,16.0],BRASS);
    if x<6 {
        k.block([0.1,15.9,22.2,30.8,15.1,15.7],DARK);
        for y in [22.2,30.45] {k.block([0.1,15.9,y,y+0.35,15.7,15.92],tint);}
        if let Some(c)=title.as_bytes().get(x) {
            for (row,bits) in glyph(*c).into_iter().enumerate(){
                for col in 0..3 {
                    if bits&(4>>col)!=0 {
                        let x=5.2+col as f32*1.82;
                        let y=29.55-(row+1)as f32*1.23;
                        k.block([x,x+1.65,y,y+1.15,15.89,16.0],CREAM);
                    }
                }
            }
        }
    } else if x==7 {
        k.block([2.5,13.5,17.0,29.6,15.1,15.8],BRASS);
        for i in 0..5 {let xx=3.2+i as f32*1.8;k.block([xx,xx+0.44,17.4,29.2,15.82,16.0],CREAM);}
    } else {
        k.block([0.4,15.6,17.2,29.5,15.1,15.79],DARK);
        k.block([0.95,15.05,17.9,28.8,15.79,15.95],STEEL);
        k.block([1.4,14.6,18.3,28.4,15.96,16.],CASE);
    }
}
// Exact packed Pokécenter source upper wall quarters. The Trade/Battle
// doors at x5 and x9 are native DOOR, never a wall model. The actual Time
// entrance lower down and all other original consoles keep their owners.
fn lobby_west_source(p:&Plan,x:usize)->Option<(u16,[u16;4])> {
    if p.map!="Pokecenter2F" || p.bank!="pokecenter" || (p.width,p.height)!=(28,16){return None;}
    let (block,art)=match x {
        0|1=>(0x13,[2,2,2,2]),
        2=>(0x31,[2,2,2,2]),
        3=>(0x31,[22,23,22,23]),
        4=>(0x2b,[8,9,24,25]),
        6|10=>(0x0b,[2,2,2,15]),
        7|11=>(0x0b,[22,23,22,23]),
        8=>(0x0a,[38,39,40,41]),
        12=>(0x18,[6,54,6,54]),
        13=>(0x18,[31,92,45,46]),
        14=>(0x19,[55,7,55,7]),
        15=>(0x19,[22,23,22,23]),
        _=>return None,
    };
    (p.cell(x,0)==Some((block,b'.'))).then_some((block,art))
}
// Exact original upper row door glyphs: same native door, separate visual
// lintel above its clear threshold. No wall base or authored claim here.
fn lobby_portal_source(p:&Plan,x:usize)->Option<(u16,[u16;4])>{
    if p.map!="Pokecenter2F"||p.bank!="pokecenter"||(p.width,p.height)!=(28,16){return None;}
    let id=match x{5=>0x2b,9=>0x0a,_=>return None};
    (p.cell(x,0)==Some((id,b'.'))).then_some((id,[34,35,50,51]))
}
fn lobby_high_lintel(k:&mut Kit<'_>,portal:bool,x:usize,already_wall:bool){
    // The native 2D rear arcade is continuous above the actual service
    // apertures. Connect only the verified existing north row. A header
    // never extends out of the room or descends into the portal.
    if portal {
        k.block([0.,16.,30.55,33.78,0.8,3.0],CASE);
        k.block([0.7,15.3,31.1,33.1,3.0,3.34],DARK);
        k.block([1.05,14.95,31.4,32.8,3.34,3.5],STEEL);
    } else if !already_wall {
        // Another original source owner can legitimately occupy a blocked
        // north square. Restore only the upper architectural panel above
        // its machinery, retaining that owner's lower shape and footing.
        k.block([0.,16.,25.2,33.78,0.8,3.0],CASE);
        k.block([0.75,15.25,26.2,32.55,3.0,3.48],DARK);
        k.block([1.3,14.7,26.65,32.15,3.48,3.6],STEEL);
        k.block([1.85,14.15,27.0,31.8,3.6,3.68],CASE);
        let tint=if x<8{RED}else if x<12{[0.15,0.40,0.76]}else{BRASS};
        k.block([2.05,13.95,27.12,27.48,3.68,3.77],tint);
    }
    // One real cornice across the authenticated wall/door row. Existing
    // source walls rise 33.78; this is only the narrow shared bead.
    k.block([0.,16.,33.78,34.28,0.65,3.5],STEEL);
    k.block([0.,16.,34.28,34.68,0.45,3.8],BRASS);
}
fn lobby_west_bay(k:&mut Kit<'_>,x:usize){
    // Rear architectural strip lies entirely within the original blocked
    // north quarter. Unlike the low sparse partitions this closes the
    // source wall while leaving all actual portal footprints open.
    k.block([0.,16.,0.15,1.2,0.45,3.6],DARK);
    k.block([0.,16.,1.2,32.8,0.8,3.0],CASE);
    k.block([0.,16.,32.8,33.35,0.65,3.5],STEEL);
    k.block([0.,16.,33.35,33.78,0.4,3.8],BRASS);
    if x<4 {
        k.block([0.1,15.9,23.1,31.4,3.03,3.55],DARK);
        for y in [23.1,31.05]{k.block([0.1,15.9,y,y+0.35,3.55,3.68],[0.19,0.43,0.72]);}
        // Physical LINK CLUB (the actual source plaque), clipped between
        // the four authenticated source wall quarters.
        let local=x as f32*16.;
        for (j,c) in b"LINK CLUB".iter().enumerate(){
            for (row,bits) in glyph(*c).into_iter().enumerate(){for col in 0..3 {
                if bits&(4>>col)==0 {continue;}
                let left=8.4+(4*j+col) as f32*1.29-local;
                let a=left.max(0.0);let b=(left+1.23).min(16.);
                if b<=a {continue;}
                let y=30.15-(row+1) as f32*1.2;
                k.block([a,b,y,y+1.1,3.68,3.80],CREAM);
            }}
        }
    }
    if matches!(x,2|6|10|14) {
        // Actual golden fluted capitals in the blue arcade.
        k.block([2.2,13.8,17.5,22.7,3.03,3.50],BRASS);
        for i in 0..6 {let a=3.0+i as f32*1.65;k.block([a,a+0.45,17.7,22.48,3.51,3.72],CREAM);}
        k.block([1.8,14.2,17.05,17.5,3.12,3.8],BRASS);
    } else if x>=4 {
        let tint=if x<8{RED}else if x<12{[0.15,0.40,0.76]}else{BRASS};
        k.block([0.75,15.25,20.0,30.8,3.03,3.48],DARK);
        k.block([1.3,14.7,20.6,30.2,3.48,3.60],STEEL);
        k.block([1.9,14.1,21.2,29.6,3.60,3.66],CASE);
        k.block([2.4,13.6,21.35,21.73,3.66,3.77],tint);
    } else {
        k.block([1.0,15.,6.0,21.9,3.03,3.35],DARK);
        k.block([1.6,14.4,6.55,21.35,3.35,3.52],STEEL);
        k.block([2.2,13.8,7.1,20.8,3.52,3.62],CASE);
    }
}
fn lobby_west_rear(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry,plan:usize) {
    let p=&plans()[plan];
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==28&&s.y==16){return;}
    for x in 0..16 {
        let (id,glyphs,portal)=if let Some((id,glyphs))=lobby_west_source(p,x){(id,glyphs,false)}
            else if let Some((id,glyphs))=lobby_portal_source(p,x){(id,glyphs,true)}
            else{continue;};
        let (Ok(col),Ok(row))=(usize::try_from(x as i32*2-frame.grid_origin.x),usize::try_from(-frame.grid_origin.y))else{continue;};
        if col+1>=g.width || row+1>=g.height {continue;}
        let plot=Plot{column:col,row,x,z:0,role:b'W',plan};
        let raw=plot.indices(g.width).into_iter().enumerate().all(|(i,idx)|{
            let (c,r)=(idx%g.width,idx/g.width);
            let Some(t)=frame.tiles.iter().find(|t|t.column as usize==c&&t.row as usize==r)else{return false;};
            let s=&t.source;
            s.tileset_id.as_ref()=="pokecenter"&&s.metatile_id==id
                && s.subtile_column as usize==2*(x%2)+i%2 && s.subtile_row as usize==i/2
                && s.tile_index==glyphs[i]
        });
        if !raw{continue;}
        let has_warp=frame.boundary_warps.iter().any(|w|(w.x,w.y)==(x as i32,0));
        if has_warp&&!portal{continue;}
        let full=!portal&&plot.indices(g.width).into_iter().all(|idx|
            mesh.authored_cells.get(idx).copied().flatten().is_none_or(|v|
                v.starts_with("pokecenter/cable_club_")||v=="special-room:connected-enclosure"));
        let at_ground=plot.indices(g.width).into_iter().all(|idx|
            mesh.footing_heights.get(idx).is_some_and(|h|h.abs()<=0.05*g.tile_height));
        if !full&&!at_ground{continue;}
        let (w,_,n,_)=g.bounds(col,row);
        let mut k=Kit{mesh,grid:g,plot,p:finish(&p.style),origin:[w,n],scale:[g.tile_width/8.,g.tile_height/8.,g.tile_height/8.]};
        let start=k.mesh.solid.positions.len();
        if full{lobby_west_bay(&mut k,x);}
        lobby_high_lintel(&mut k,portal,x,full);
        let end=k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
pub(super) fn legacy_rear(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry) {
    let Some(plan)=plans().iter().position(|p|p.map==frame.map_id.as_ref())else{return;};
    let p=&plans()[plan];
    if p.map=="Pokecenter2F"{lobby_west_rear(mesh,frame,g,plan);return;}
    let title=match p.map.as_str() {"TradeCenter"=>"TRADE","Colosseum"=>"BATTLE","TimeCapsule"=>"TIME",_=>return};
    if p.bank!="gate" || (p.width,p.height)!=(22,14)
        || !frame.source_map_size_core_tiles.is_some_and(|s|s.x==22&&s.y==14)
    {return;}
    for x in 0..10 {
        if p.cell(x,0)!=Some((0x16,b'.')) {continue;}
        // Actual packed gate $16 upper two graphic rows $5c/$5d and $10.
        // Lower native movement row is FLOOR and must never acquire wall.
        let (Ok(col),Ok(row))=(usize::try_from(x as i32*2-frame.grid_origin.x),usize::try_from(-frame.grid_origin.y))else{continue;};
        if col+1>=g.width || row+1>=g.height {continue;}
        let plot=Plot{column:col,row,x,z:0,role:b'W',plan};
        let live=plot.indices(g.width).into_iter().enumerate().all(|(i,idx)|{
            let (c,r)=(idx%g.width,idx/g.width);
            let Some(t)=frame.tiles.iter().find(|t|t.column as usize==c&&t.row as usize==r)else{return false;};
            let s=&t.source;
            s.tileset_id.as_ref()=="gate" && s.metatile_id==0x16
                && s.subtile_column as usize==2*(x%2)+i%2 && s.subtile_row as usize==i/2
                && s.tile_index==[92,93,16,16][i]
                && mesh.authored_cells.get(idx).copied().flatten()==Some("special-room:connected-enclosure")
        });
        if !live || frame.boundary_warps.iter().any(|w|(w.x,w.y)==(x as i32,0)){continue;}
        let (w,_,n,_)=g.bounds(col,row);
        let mut k=Kit{mesh,grid:g,plot,p:finish(&p.style),origin:[w,n],scale:[g.tile_width/8.,g.tile_height/8.,g.tile_height/8.]};
        let start=k.mesh.solid.positions.len();
        legacy_upper(&mut k,x,title,accent(&p.style));
        let end=k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
// The two existing 2D shared rooms used palette-tinted background pixels
// behind their cable art. In native 005bc these became conspicuous pink /
// green rectangles. Resurface only the exact raw $17 walkable source
// beneath the cable coordinates; leave the original platform, machine,
// threshold, and Time Archive mosaic to their original owners.
pub(super) fn cable_surface(p:&Plan,x:usize,z:usize)->bool {
    if p.bank!="gate" || (p.width,p.height)!=(22,14) || p.cell(x,z)!=Some((0x17,b'.')){return false;}
    match p.map.as_str() {
        "TradeCenter"=>matches!((x,z),(8..=10,5)|(8..=13,6)|(10..=12,7)),
        "TimeCapsule"=>matches!((x,z),(8..=10,5)|(8..=13,6)),
        _=>false,
    }
}
fn cable_rect(a:[f32;2],b:[f32;2],r:f32)->[f32;4] {
    [a[0].min(b[0])-r,a[0].max(b[0])+r,a[1].min(b[1])-r,a[1].max(b[1])+r]
}
fn cable_paths(map:&str)->&'static [(&'static [[f32;2]],Paint)] {
    const TRADE:&[(&[[f32;2]],Paint)]=&[
        (&[[112.,92.5],[156.5,92.5],[156.5,107.5],[208.,107.5]],[0.37,0.28,0.70]),
        (&[[112.,96.5],[173.5,96.5],[173.5,112.5],[207.,112.5],[207.,108.]],[0.26,0.64,0.91]),
        (&[[160.,92.5],[160.,90.],[169.5,90.],[169.5,96.5]],[0.57,0.49,0.83])
    ];
    const TIME:&[(&[[f32;2]],Paint)]=&[
        (&[[112.,92.5],[170.,92.5],[170.,90.5]],[0.17,0.67,0.53]),
        (&[[112.,96.5],[156.5,96.5],[156.5,107.5],[207.,107.5]],[0.93,0.58,0.19])
    ];
    if map=="TradeCenter"{TRADE}else{TIME}
}
pub(super) fn cable_floor(mesh:&mut TerrainMeshData,g:&GridGeometry,col:usize,row:usize,sx:usize,sz:usize,map:&str){
    let unit=g.tile_height/8.;
    // Physical flush rectangular recessed-channel inlay, painted only
    // within each admitted 8px source tile. Exact 2D route right angles.
    let dark=[0.062,0.11,0.21];
    let steel=[0.27,0.39,0.51];
    for (i,&(path,accent)) in cable_paths(map).iter().enumerate(){
        for pair in path.windows(2){
            let a=pair[0];let b=pair[1];
            for (width,height,paint) in [(1.75,0.132,dark),(1.28,0.139,steel),(0.83,0.145,accent)]{
                super::marked_decks::rect(mesh,g,col,row,sx,sz,cable_rect(a,b,width),(height+i as f32*0.0015)*unit,paint);
            }
        }
    }
    // Actual floor junction socket, thin collar on walkable floor, no new
    // actor support. Both ends are inside original (13,6) movement square.
    let b=[205.0,215.5,100.5,111.5];
    super::marked_decks::rect(mesh,g,col,row,sx,sz,b,0.151*unit,dark);
    super::marked_decks::rect(mesh,g,col,row,sx,sz,[206.0,214.5,101.5,110.5],0.16*unit,steel);
    super::marked_decks::rect(mesh,g,col,row,sx,sz,[208.1,212.9,103.7,108.3],0.167*unit,[0.48,0.66,0.77]);
    super::marked_decks::rect(mesh,g,col,row,sx,sz,[208.9,212.1,104.5,105.7],0.172*unit,[0.72,0.89,0.94]);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !p.style.starts_with("link-") {
        return;
    }
    let areas: &[(u8, [usize; 4])] = match p.style.as_str() {
        "link-lobby" => &[
            (b'a', [16, 0, 10, 2]),
            (b'b', [4, 8, 4, 2]),
            (b'c', [18, 8, 4, 2]),
            (b'd', [4, 12, 2, 2]),
            (b'g', [18, 2, 4, 1]),
            (b'g', [24, 2, 2, 1]),
            (b'h', [16, 10, 2, 1]),
            (b'h', [22, 10, 2, 1]),
            (b'h', [20, 12, 2, 1]),
            (b'h', [2, 12, 2, 1]),
            (b'h', [8, 12, 2, 1]),
        ],
        "link-battle" => &[
            (b'a', [10, 0, 12, 2]),
            (b'i', [12, 2, 8, 2]),
            (b'j', [12, 10, 6, 1]),
        ],
        _ => &[
            (b'a', [10, 0, 12, 2]),
            (b'i', [12, 2, 8, 4]),
            (b'j', [12, 10, 6, 2]),
        ],
    };
    for &(role, region) in areas {
        let Some(pp) = group(mesh, g, plots, role, region) else {
            continue;
        };
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        let mut k = model(mesh, g, &pp, finish(&p.style));
        match role {
            b'a' => rear(&mut k, &pp),
            b'b' => sofa(&mut k),
            b'c' if p.style == "link-lobby" => service_counter(&mut k,true),
            b'c' => cabinet(&mut k, &pp, 11.),
            b'd' => ticket_console(&mut k),
            b'g' if region == [18, 2, 4, 1] => signature::link_desk(&mut k),
            b'g' if p.style=="link-lobby" && region==[24,2,2,1] => lobby_bell_counter(&mut k),
            b'g' => cabinet(&mut k, &pp, 8.4),
            b'h' if p.style == "link-lobby" => lobby_furnishing(&mut k,&pp,region),
            b'h' => cabinet(&mut k, &pp, 6.7),
            b'i' => console(&mut k, &pp, &p.style),
            b'j' if p.style == "link-time" => time_archive::records(&mut k),
            b'j' if p.style == "link-trade" => trade_records(&mut k),
            b'j' if p.style == "link-battle" => battle_seats(&mut k),
            b'j' => cabinet(&mut k, &pp, 8.8),
            _ => {}
        }
        // All rear / seating / machine depth fades with the rest of the
        // cutaway when a live actor would be occluded. No gameplay support.
        if k.mesh.solid.positions.len() > first_s {
            k.mesh
                .solid
                .cutaway_ranges
                .push(first_s..k.mesh.solid.positions.len());
        }
        if k.mesh.textured.positions.len() > first_t {
            k.mesh
                .textured
                .cutaway_ranges
                .push(first_t..k.mesh.textured.positions.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lobby_upper_shell_uses_only_native_wall_and_never_door(){
        let p=plans().iter().find(|p|p.map=="Pokecenter2F").unwrap();
        let cells=(0..16).filter(|&x|lobby_west_source(p,x).is_some()).collect::<Vec<_>>();
        assert_eq!(cells,[0,1,2,3,4,6,7,8,10,11,12,13,14,15]);
        assert_eq!(p.cell(5,0),Some((0x2b,b'.')));
        assert_eq!(p.cell(9,0),Some((0x0a,b'.')));
        assert!(lobby_west_source(p,5).is_none()&&lobby_west_source(p,9).is_none());
        assert!(lobby_west_source(p,16).is_none());
        let portal=(0..16).filter(|&x|lobby_portal_source(p,x).is_some()).collect::<Vec<_>>();
        assert_eq!(portal,[5,9]);
        for x in [5,9]{assert_eq!(lobby_portal_source(p,x).unwrap().1,[34,35,50,51]);}
        let plan=plans().iter().position(|p|p.map=="Pokecenter2F").unwrap();
        let grid=GridGeometry{width:2,height:2,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for (portal,already_wall,min_height) in [(true,false,30.55),(false,false,25.2),(false,true,33.78)]{
            let mut mesh=TerrainMeshData::default();
            let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:5,z:0,role:b'W',plan},p:finish("link-lobby"),origin:[0.,0.],scale:[1.;3]};
            lobby_high_lintel(&mut k,portal,5,already_wall);
            assert!(!mesh.solid.positions.is_empty());
            assert!(mesh.solid.positions.iter().all(|p|p[0]>=0.&&p[0]<=16.&&p[2]>=0.&&p[2]<=3.8&&p[1]>=min_height&&p[1]<=34.68));
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
    }
    #[test]
    fn link_cable_replacement_preserves_platform_and_mosaic(){
        for (name,expected) in [("TradeCenter",12),("TimeCapsule",9),("Colosseum",0)]{
            let p=plans().iter().find(|p|p.map==name).unwrap();
            let cells=(0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|cable_surface(p,x,z)).collect::<Vec<_>>();
            assert_eq!(cells.len(),expected);
            assert!(cells.iter().all(|&(x,z)|p.cell(x,z)==Some((0x17,b'.'))&&x>=8&&z>=5&&z<=7));
            assert!(!cable_surface(p,7,6)); // actual legacy octagon
            assert!(!cable_surface(p,12,5)); // machine port
            if name=="TimeCapsule"{assert!(!cable_surface(p,13,7));}
        }
    }
    #[test]
    fn pod_rear_uses_only_exact_upper_source_wall_and_full_expansion(){
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for (name,title) in [("TradeCenter","TRADE EXCHANGE"),("Colosseum","BATTLE GALLERY"),("TimeCapsule","TIME ARCHIVE")]{
            let plan=plans().iter().position(|p|p.map==name).unwrap();let p=&plans()[plan];
            assert_eq!((p.width,p.height),(22,14));
            assert!((0..10).all(|x|p.cell(x,0)==Some((0x16,b'.'))));
            assert!((0..2).all(|z|(10..22).all(|x|p.cell(x,z)==Some((3,b'a')))));
            let mut mesh=TerrainMeshData::default();
            let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:10,z:0,role:b'a',plan},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};
            pod_rear(&mut k,title,accent(&p.style));
            assert!(k.mesh.solid.positions.iter().all(|v|v.iter().all(|n|n.is_finite())&&(0.0..=16.).contains(&v[0])&&(0.0..=16.).contains(&v[2])&&(0.0..=34.).contains(&v[1])));
            assert!(k.mesh.solid.positions.iter().any(|v|v[1]>33.6));
            assert!(k.mesh.authored_cells.is_empty()&&k.mesh.footing_heights.is_empty());
        }
    }
    #[test]
    fn lobby_two_native_service_plates_and_bell_counter_are_distinct() {
        let plan=plans().iter().position(|p|p.map=="Pokecenter2F").unwrap();let p=&plans()[plan];
        assert!((0..2).all(|z|(16..26).all(|x|p.cell(x,z)==Some((0,b'a')))));
        assert!((24..26).all(|x|p.cell(x,2)==Some((5,b'g'))));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for (x,z,role) in [(16,0,b'a'),(24,2,b'g')] {
            let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role,plan},p:finish("link-lobby"),origin:[0.,0.],scale:[1.,1.,1.]};
            if role==b'a' {lobby_rear(&mut k);}else{lobby_bell_counter(&mut k);}
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=32.).contains(&p[1])));
            if role==b'a' {for (a,b) in [(0.0,8.0),(8.0,12.8)] {assert!(mesh.solid.positions.iter().any(|p|p[0]>a&&p[0]<b&&p[1]>25.0&&p[2]>15.8));}}
            else {assert!(mesh.solid.positions.iter().any(|p|p[0]<7.0&&p[1]>8.0));assert!(mesh.solid.positions.iter().any(|p|p[0]>9.0&&p[1]>10.0));}
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
    }
    #[test]
    fn battle_spectator_chairs_remain_on_exact_native_south_row() {
        let plan=plans().iter().position(|p|p.map=="Colosseum").unwrap();
        let p=&plans()[plan];assert!((12..18).all(|x|p.cell(x,10)==Some((0x10,b'j'))&&p.cell(x,11)==Some((0x10,b'.'))));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};let mut mesh=TerrainMeshData::default();
        let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:12,z:10,role:b'j',plan},p:finish("link-battle"),origin:[0.,0.],scale:[1.,1.,1.]};battle_seats(&mut k);
        assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=9.1).contains(&p[1])));
        for i in 0..6 {let x=0.31+i as f32*2.57;assert!(mesh.solid.positions.iter().any(|p|p[0]>x&&p[0]<x+2.36&&p[1]>8.9));}
        assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
    }
    #[test]
    fn trade_record_drawers_are_six_distinct_exact_source_cases() {
        let plan=plans().iter().position(|p|p.map=="TradeCenter").unwrap();
        let p=&plans()[plan];assert!((10..12).all(|z|(12..18).all(|x|p.cell(x,z)==Some((3,b'j')))));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut mesh=TerrainMeshData::default();
        let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:12,z:10,role:b'j',plan},p:finish("link-trade"),origin:[0.,0.],scale:[1.,1.,1.]};
        trade_records(&mut k);
        assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=11.).contains(&p[1])));
        for i in 0..6 {let x=0.46+i as f32*2.53;assert!(mesh.solid.positions.iter().any(|p|p[0]>x&&p[0]<x+2.42&&p[1]>10.8));}
        assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
    }
    #[test]
    fn lobby_fittings_are_distinct_volumes_inside_original_blocked_groups() {
        let plan=plans().iter().position(|p|p.map=="Pokecenter2F").unwrap();
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let variants=[(18,8,b'c'),(4,12,b'd'),(2,12,b'h'),(8,12,b'h'),(22,10,b'h'),(16,10,b'h'),(20,12,b'h')];
        let mut counts=Vec::new();
        for (x,z,role) in variants {
            assert_eq!(plans()[plan].role(x,z),role);
            let mut mesh=TerrainMeshData::default();
            let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role,plan},
                p:finish("link-lobby"),origin:[0.,0.],scale:[1.,1.,1.]};
            match role {
                b'c'=>service_counter(&mut k,true),
                b'd'=>ticket_console(&mut k),
                _=>lobby_furnishing(&mut k,&[],[x,z,2,1]),
            }
            let surface=&mesh.solid;
            assert!(!surface.indices.is_empty());
            assert!(surface.positions.iter().all(|p| p.iter().all(|v|v.is_finite())
                && (0.0..=16.).contains(&p[0]) && (0.0..=16.).contains(&p[2]) && p[1]>=0.));
            assert!(mesh.footing_heights.is_empty() && mesh.authored_cells.is_empty());
            counts.push(surface.positions.len());
        }
        assert_ne!(counts[0],counts[1]);
        assert_ne!(counts[2],counts[3]);
        assert_eq!(counts[3],counts[4]); // matched book stacks in the two lounges
        assert_ne!(counts[5],counts[6]);
    }
}
