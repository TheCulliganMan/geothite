//! Cozy authentic Falls warming-house furniture, in the four original
//! solid 2x2 source lots (including the mixed shelf/display cabinet).
use super::super::*;
use super::Kind;
const DARK:Paint=[0.12,0.055,0.043];
const OAK:Paint=[0.47,0.25,0.12];
const HONEY:Paint=[0.75,0.49,0.23];
const WOOL:Paint=[0.54,0.17,0.31];
const PALE:Paint=[0.86,0.69,0.50];
const IRON:Paint=[0.10,0.14,0.18];
const STEEL:Paint=[0.29,0.34,0.39];
const STONE:Paint=[0.35,0.33,0.29];
const EMBER:Paint=[0.94,0.35,0.07];
const FLAME:Paint=[1.0,0.76,0.24];

pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.09,0.,16.],DARK);
    for z in 0..4 {
        let v=z as f32*4.;
        let wood=if z%2==0{[0.72,0.43,0.21]}else{[0.67,0.39,0.19]};
        k.block([0.06,15.94,0.09,0.13,v+0.06,v+3.94],wood);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

fn bench(k:&mut Kit<'_>) {
    // Broad two-person warming bench with a visibly layered wool throw.
    for x in [1.0,13.4] {for z in [2.,13.] {
        k.block([x,x+1.6,0.13,5.5,z,z+1.5],OAK);
    }}
    k.block([0.8,15.2,2.25,2.8,1.7,14.7],DARK);
    k.block([0.6,15.4,5.35,6.25,1.3,15.1],HONEY);
    k.block([0.9,15.1,6.25,12.4,1.55,2.7],OAK);
    k.block([0.75,15.25,12.4,12.85,1.35,2.85],HONEY);
    for x in [0.75,14.1] {
        k.block([x,x+1.05,6.25,9.05,2.6,13.6],OAK);
        k.block([x-0.07,x+1.12,9.05,9.38,2.45,13.75],HONEY);
    }
    k.block([2.1,13.8,6.25,6.95,3.0,13.5],PALE);
    k.block([4.1,11.8,6.95,7.29,3.7,13.45],WOOL);
    k.block([4.1,11.8,5.0,7.29,13.45,14.0],WOOL);
    for x in [4.6,6.3,8.0,9.7,11.4] {
        k.block([x,x+0.32,7.29,7.34,4.,13.48],PALE);
        k.block([x,x+0.32,5.10,7.34,14.0,14.06],PALE);
        k.block([x,x+0.12,4.70,5.2,13.65,14.05],PALE);
    }
    k.block([4.1,11.8,7.34,7.74,4.0,7.4],WOOL);
    k.block([4.25,11.65,7.74,7.80,4.2,4.52],PALE);
}

fn stove(k:&mut Kit<'_>) {
    // Thick noncombustible pad, genuine iron firebox and raised flue.
    // Stone and wood remain physical geometry within the original plot.
    k.block([0.4,15.6,0.13,0.72,0.55,15.45],STONE);
    k.block([0.55,15.45,0.72,0.96,0.7,15.3],[0.59,0.54,0.45]);
    for x in [3.0,10.0] {for z in [3.0,11.3] {
        k.block([x,x+1.0,0.96,2.1,z,z+1.0],IRON);
    }}
    k.block([2.2,11.8,2.1,3.0,2.25,13.0],IRON);
    k.block([2.65,11.35,3.0,12.25,2.75,12.45],IRON);
    k.block([2.35,11.65,12.25,12.8,2.45,12.75],STEEL);
    k.block([2.8,11.2,12.8,13.1,2.8,12.4],IRON);
    // Two cast-iron cooktop rings and a thermal kettle on the upper face.
    k.ring([5.0,6.1],&[(1.35,13.1,STEEL),(1.35,13.27,IRON),(0.94,13.31,STEEL),(0.03,13.31,IRON)]);
    k.ring([9.1,6.1],&[(1.25,13.1,STEEL),(1.25,13.28,IRON),(0.96,13.31,STEEL),(0.03,13.31,IRON)]);
    k.ring([5.0,6.1],&[(0.85,13.31,IRON),(1.05,13.85,STEEL),(0.87,14.35,IRON),(0.45,14.55,STEEL),(0.12,14.58,IRON)]);
    k.block([4.87,5.15,14.55,14.85,5.95,6.23],IRON);
    k.block([5.78,6.4,14.0,14.19,5.82,6.28],STEEL);
    // Raised iron pipe with rim at its collar, tall vertical flue and top
    // supports. Its entire extent stays inside the stove's native lot.
    k.ring([8.4,3.8],&[(1.25,13.1,IRON),(1.20,13.5,STEEL),(0.83,13.6,IRON),(0.83,24.0,IRON),(0.97,24.12,STEEL),(0.97,24.45,STEEL),(0.01,24.46,IRON)]);
    // Actual heated glass compartment, grate and warm ember tongues are
    // solid insets behind a thick iron front door (not a pixel decal).
    k.block([3.5,10.55,4.0,10.6,12.45,12.85],STEEL);
    k.block([3.75,10.3,4.3,10.3,12.85,12.99],IRON);
    k.block([4.25,9.75,5.0,9.5,12.99,13.08],[0.30,0.14,0.08]);
    for (x,h,lean) in [(4.7,2.1,0.15),(6.2,3.35,-0.10),(7.95,2.65,0.29)] {
        k.face([[x,5.5,13.10],[x+1.25,5.5,13.10],[x+0.68+lean,5.5+h,13.10],[x+0.28,6.65,13.10]],EMBER);
        k.face([[x+0.18,5.8,13.12],[x+0.94,5.8,13.12],[x+0.61+lean,5.8+h*0.58,13.12],[x+0.37,6.45,13.12]],FLAME);
    }
    for (x,h) in [(4.6,0.26),(6.1,0.40),(8.0,0.30)] {
        k.block([x,x+1.42,5.0,5.0+h,13.08,13.18],DARK);
        k.block([x+0.12,x+1.30,5.0+h,5.04+h,13.08,13.18],EMBER);
    }
    k.block([9.9,10.5,7.0,7.45,13.08,13.45],STEEL);
    // Small split-log reserve in an iron basket beside the hearth.
    k.block([12.15,15.0,0.96,1.3,7.3,14.65],IRON);
    for z in [7.9,9.8,11.7] {for y in [1.3,2.45] {
        k.block([12.4,14.8,y,y+1.0,z,z+1.65],OAK);
        k.block([12.37,12.49,y+0.12,y+0.88,z+0.18,z+1.47],HONEY);
    }}
    for x in [12.08,14.95] {k.block([x,x+0.16,1.3,4.12,7.15,14.75],IRON);}
}

fn scarf(k:&mut Kit<'_>) {
    // Open table with a footwell, drawer front and vintage sewing machine.
    for x in [1.,13.7] {for z in [1.8,13.0] {k.block([x,x+1.1,0.13,6.3,z,z+1.1],OAK);}}
    k.block([0.7,15.3,6.05,6.85,0.8,15.2],HONEY);
    k.block([3.0,12.9,5.03,6.02,13.2,14.5],OAK);
    k.block([6.7,9.0,5.42,5.67,14.5,14.68],DARK);
    k.block([1.4,9.65,6.85,7.2,3.0,12.3],IRON);
    k.block([7.3,8.95,7.2,11.5,4.2,9.15],IRON);
    k.block([3.15,8.95,10.5,11.5,4.0,7.15],IRON);
    k.block([3.1,4.7,9.5,10.55,4.0,7.15],STEEL);
    k.block([3.72,4.0,7.55,9.48,6.75,7.02],STEEL);
    k.block([2.65,5.5,7.2,7.34,6.3,8.45],STEEL);
    k.ring([7.7,5.4],&[(0.38,11.5,IRON),(0.38,11.7,STEEL),(0.27,11.8,WOOL),(0.27,12.55,WOOL),(0.40,12.6,PALE),(0.01,12.62,PALE)]);
    k.block([8.92,9.52,8.55,10.0,5.55,7.1],STEEL);
    k.block([9.48,9.72,8.98,9.56,7.03,7.25],IRON);
    // Folded scarves remain beside the original reading sign, and a
    // half-spread strip lies under the needle rather than on the floor.
    k.block([2.75,5.65,7.34,7.42,6.32,10.5],WOOL);
    for z in [7.0,8.3,9.6] {k.block([2.85,5.55,7.42,7.46,z,z+0.22],PALE);}
    for (x,y,z) in [(10.15,6.85,3.2),(10.55,7.28,6.6),(10.8,7.7,9.2)] {
        k.block([x,14.5,y,y+0.38,z,z+3.6],WOOL);
        k.block([x+0.18,14.3,y+0.38,y+0.44,z+0.3,z+0.54],PALE);
    }
}

fn supply(k:&mut Kit<'_>) {
    // Low open cupboard keeps the hot stove directly behind it visible
    // from the native camera, rather than creating a tall sight-blocker.
    k.block([0.85,15.15,0.13,1.0,0.65,14.9],DARK);
    k.block([0.9,15.1,1.0,6.4,0.8,2.0],OAK);
    for x in [0.85,14.25] {k.block([x,x+0.9,1.,6.4,2.0,14.8],OAK);}
    for y in [1.0,3.8] {k.block([0.85,15.15,y,y+0.58,1.0,14.9],HONEY);}
    // Half-depth upper rail exposes lower textile bins instead of hiding
    // them beneath a solid full-depth counter. Preserve the upper supplies.
    k.block([0.85,15.15,6.4,6.98,1.0,9.2],HONEY);
    k.block([0.85,15.15,6.4,6.92,14.15,14.9],OAK);
    for x in [5.6,9.5] {k.block([x,x+0.45,1.58,6.4,7.75,14.4],OAK);}

    for x in [2.1,6.0,10.0] {for y in [1.58,2.18] {
        k.block([x,x+3.4,y,y+0.52,7.0,14.2],WOOL);
        k.block([x+0.18,x+3.22,y+0.52,y+0.57,13.55,13.95],PALE);
    }}
    // Top-side visible wool bundles and hot tea supply.
    for (x,z) in [(2.1,2.0),(2.8,2.4)] {
        let y=if x<2.5 {6.98}else{7.48};
        k.block([x,x+4.7,y,y+0.49,z,z+6.6],WOOL);
        k.block([x+0.2,x+4.5,y+0.49,y+0.55,z+5.95,z+6.27],PALE);
    }
    k.ring([10.4,5.2],&[(1.13,6.98,OAK),(1.15,7.42,PALE),(1.10,8.55,PALE),(0.82,8.8,OAK),(0.89,9.05,HONEY),(0.02,9.06,HONEY)]);
    for x in [10.1,13.05] {
        k.ring([x,11.1],&[(0.69,4.38,PALE),(0.82,5.2,PALE),(0.82,5.5,OAK),(0.65,5.6,PALE),(0.60,5.2,DARK)]);
        k.block([x+0.65,x+1.0,4.85,5.2,10.9,11.3],OAK);
    }
    k.block([1.9,6.6,4.38,4.75,7.3,14.1],WOOL);
    k.block([2.15,6.4,4.75,4.81,13.1,13.52],PALE);
}

pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnInternationalFallsWarmingHouse" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {
        Kind::WarmingBench=>bench(k),
        Kind::WarmingStove=>stove(k),
        Kind::WarmingScarfTable=>scarf(k),
        Kind::WarmingSupply=>supply(k),
        _=>return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}

// Rear classic source sequence: plain, west drape, pane A/B, east drape,
// plain, clock, framed cloth, portrait, plain. The next row's four sill
// cells are low, leaving the actual rear decor visible from the camera.
pub(super) fn rear_role(x:usize,z:usize)->Option<u8> {
    if x>=10 || z>=2 {return None;}
    Some(if z==0 && x==6 {b'A'} else if z==0 && x==7 {b'D'} else {b'W'})
}
fn rear_course(k:&mut Kit<'_>,x:usize,z:usize) {
    if z==1 {
        // The source lower sill band is a low timber footing, not a second
        // full-height wall occluding the real framed windows and home art.
        k.block([0.,16.,0.,1.05,0.,16.],DARK);
        k.block([0.,16.,1.05,7.5,0.,15.65],OAK);
        for y in [2.15,4.5,6.75] {k.block([0.,16.,y,y+0.42,15.65,15.98],HONEY);}
        if (1..=4).contains(&x) {
            k.block([0.,16.,7.5,8.15,0.,16.],PALE);
            k.block([0.,16.,7.95,8.28,14.85,16.],HONEY);
        } else {
            k.block([0.,16.,7.5,8.08,0.,16.],HONEY);
        }
        return;
    }
    // Whole rear upper course supports actual wood/curtain/frame fixtures;
    // physical wall depth is modest rather than an oversized brown slab.
    k.block([0.,16.,0.,1.0,7.0,15.6],DARK);
    k.block([0.,16.,1.0,27.0,8.0,14.5],OAK);
    for i in 0..10 {
        let y=1.0+i as f32*2.6;
        k.block([0.03,15.97,y,y+2.38,14.5,15.0],if i%2==0{HONEY}else{[0.61,0.35,0.17]});
        k.block([0.05,15.95,y+2.12,y+2.30,15.0,15.08],PALE);
    }
    k.block([0.,16.,27.0,27.65,7.7,15.2],DARK);
    k.block([0.,16.,27.65,28.1,7.5,15.35],HONEY);
    match x {
        1|4=>curtain(k,x==1),
        2|3=>window_pane(k,x==2),
        6=>wall_clock(k),
        7=>cloth_frame(k),
        8=>portrait_frame(k),
        _=>{},
    }
}
fn curtain(k:&mut Kit<'_>,west:bool) {
    // True plum cloth draped along the outer jamb, with folds and tie.
    let (l,r)=if west {(7.9,15.45)}else{(0.55,8.1)};
    k.block([l-0.4,r+0.4,24.8,25.35,15.05,15.88],HONEY);
    for i in 0..4 {
        let a=l+i as f32*(r-l)/4.;let b=a+(r-l)/4.;
        let edge=if west {0.32*i as f32}else{0.32*(3-i)as f32};
        let color=if i%2==0{WOOL}else{[0.39,0.12,0.24]};
        k.face([[a,24.8,15.75],[a+edge,14.6,15.95],[b-edge*0.2,14.6,15.95],[b,24.8,15.75]],color);
        k.face([[a+edge,14.6,15.95],[a,10.4,15.78],[b,10.4,15.78],[b-edge*0.2,14.6,15.95]],color);
    }
    k.block([l+0.2,r-0.2,14.25,15.05,15.55,15.95],PALE);
    k.block([l+0.15,r-0.15,10.4,10.78,15.56,15.86],WOOL);
}
fn window_pane(k:&mut Kit<'_>,west:bool) {
    const GLASS:[f32;3]=[0.83,0.68,0.46];
    const OUTLINE:[f32;3]=[0.34,0.23,0.15];
    // Deep jamb, warm glazing like the actual classic source pane,
    // slender muntins and an angled physical sill.
    k.block([0.25,15.75,10.0,25.0,14.92,15.16],DARK);
    k.block([1.0,15.0,10.78,24.24,15.16,15.27],GLASS);
    for x in [0.35,14.75] {k.block([x,x+0.9,10.0,25.0,15.25,15.85],HONEY);}
    for y in [10.0,24.15] {k.block([0.25,15.75,y,y+0.85,15.24,15.87],PALE);}
    k.block([7.7,8.3,10.78,24.24,15.28,15.68],HONEY);
    // Source pane shows a warm exterior silhouette rather than a blue
    // blank square. Preserve that simple tree-like shadow in the glazing.
    let x=if west{5.0}else{11.2};
    k.block([x-0.55,x+0.55,11.06,17.52,15.28,15.35],OUTLINE);
    for (y,w) in [(14.0,2.05),(15.6,1.63),(17.0,1.05)] {
        k.face([[x-w,y,15.36],[x+w,y,15.36],[x,y+3.2,15.36],[x,y+3.2,15.36]],OUTLINE);
    }
    k.face([[2.0,20.0,15.36],[2.45,22.9,15.36],[3.05,22.9,15.36],[2.58,20.0,15.36]],PALE);
    k.block([0.05,15.95,9.45,10.1,15.12,15.96],HONEY);
}
fn disc_face(k:&mut Kit<'_>,x:f32,y:f32,z:f32,r:f32,c:Paint) {
    for i in 0..16 {
        let a=std::f32::consts::TAU*i as f32/16.;
        let b=std::f32::consts::TAU*(i+1)as f32/16.;
        k.face([[x,y,z],[x+r*a.cos(),y+r*a.sin(),z],[x+r*b.cos(),y+r*b.sin(),z],[x,y,z]],c);
    }
}
fn wall_clock(k:&mut Kit<'_>) {
    let (x,y)=(8.0,18.6);
    disc_face(k,x,y,15.12,6.5,DARK);
    disc_face(k,x,y,15.25,6.05,HONEY);
    disc_face(k,x,y,15.39,5.15,PALE);
    for i in 0..12 {
        let a=std::f32::consts::TAU*i as f32/12.;
        let xx=x+4.37*a.cos();let yy=y+4.37*a.sin();
        k.block([xx-0.19,xx+0.19,yy-0.22,yy+0.22,15.4,15.49],DARK);
    }
    k.block([x-0.26,x+0.26,y,y+3.32,15.49,15.57],DARK);
    k.block([x,x+2.75,y-0.24,y+0.24,15.49,15.57],DARK);
    disc_face(k,x,y,15.62,0.43,DARK);
}
fn frame(k:&mut Kit<'_>,mat:Paint,edge:Paint) {
    k.block([1.7,14.3,11.6,25.0,15.06,15.22],DARK);
    k.block([2.45,13.55,12.35,24.25,15.22,15.34],mat);
    for x in [1.7,13.5] {k.block([x,x+0.8,11.6,25.0,15.34,15.87],edge);}
    for y in [11.6,24.2] {k.block([1.7,14.3,y,y+0.8,15.34,15.87],edge);}
}
fn cloth_frame(k:&mut Kit<'_>) {
    frame(k,PALE,HONEY);
    // Native framed golden cross-stitch, dimensional thread pattern.
    for (x,y) in [(5.,15.),(8.,15.),(11.,15.),(5.,18.),(8.,18.),(11.,18.),(5.,21.),(8.,21.),(11.,21.)] {
        k.face([[x-0.8,y-0.7,15.39],[x-0.53,y-0.94,15.39],[x+0.8,y+0.7,15.39],[x+0.53,y+0.94,15.39]],HONEY);
        k.face([[x-0.8,y+0.7,15.40],[x-0.55,y+0.94,15.40],[x+0.8,y-0.7,15.40],[x+0.55,y-0.94,15.40]],OAK);
    }
}
fn portrait_frame(k:&mut Kit<'_>) {
    frame(k,WOOL,[0.54,0.23,0.38]);
    // Source anonymous portrait: cream face and plum shoulder silhouette.
    disc_face(k,8.,20.5,15.41,2.8,PALE);
    k.block([6.1,9.9,20.55,23.2,15.42,15.49],DARK);
    k.block([7.0,7.35,20.1,20.76,15.49,15.54],DARK);
    k.block([8.65,9.0,20.1,20.76,15.49,15.54],DARK);
    k.face([[4.65,13.0,15.43],[11.35,13.0,15.43],[10.25,17.15,15.43],[5.75,17.15,15.43]],PALE);
    k.block([7.55,8.45,14.0,16.8,15.44,15.51],WOOL);
}
pub(super) fn back_wall(k:&mut Kit<'_>,role:u8)->bool {
    let p=&plans()[k.plot.plan];
    if p.map!="MnInternationalFallsWarmingHouse" || p.width!=10 || p.height!=10 {
        return false;
    }
    let (x,z)=(k.plot.x,k.plot.z);
    if rear_role(x,z)!=Some(role) || p.cell(x,z)!=Some((0x0a,role)) {return false;}
    let start=k.mesh.solid.positions.len();
    rear_course(k,x,z);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
