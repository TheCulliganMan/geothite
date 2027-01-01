//! Brainerd signal lockworks: verified physical teaching exhibits and
//! actual source relay/parts stations, on their original solid footprints.
use super::super::*;
use super::Kind;
use crate::mesh::park_fountain_basin;
const DARK:Paint=[0.09,0.12,0.16];const STEEL:Paint=[0.30,0.38,0.45];
const LIGHT:Paint=[0.66,0.73,0.76];const IRON:Paint=[0.18,0.24,0.29];
const BRASS:Paint=[0.83,0.56,0.22];const WOOD:Paint=[0.66,0.42,0.23];
const RED:Paint=[0.89,0.20,0.14];const GREEN:Paint=[0.24,0.74,0.40];
const SHOAL:Paint=[0.36,0.66,0.74];
const STONE:Paint=[0.43,0.48,0.48]; const WHITE:Paint=[0.84,0.88,0.83];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..2 {
        let v=z as f32*8.;
        k.block([0.1,15.9,0.08,0.12,v+0.1,v+7.9],STEEL);
        for x in [0.7,15.0] {k.block([x,x+0.15,0.12,0.15,v+0.8,v+1.0],LIGHT);}
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
// Thick arbitrary horizontal beam (actual oriented lock gate): the four
// vertical faces and top show a true gate rather than the former stamp.
fn beam(k:&mut Kit<'_>,a:[f32;2],b:[f32;2],w:f32,bottom:f32,top:f32,c:Paint) {
    let d=[b[0]-a[0],b[1]-a[1]];
    let len=(d[0]*d[0]+d[1]*d[1]).sqrt();let n=[-d[1]*w/len,d[0]*w/len];
    let p=|p:[f32;2],s:f32,y:f32|[p[0]+n[0]*s,y,p[1]+n[1]*s];
    let v=[p(a,-1.,bottom),p(b,-1.,bottom),p(b,1.,bottom),p(a,1.,bottom),
        p(a,-1.,top),p(b,-1.,top),p(b,1.,top),p(a,1.,top)];
    for f in [[4,7,6,5],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]] {k.face(f.map(|i|v[i]),c);}
}
fn signal(k:&mut Kit<'_>) {
    k.block([0.4,15.6,0.13,1.0,0.85,14.85],DARK);
    k.block([0.65,15.35,1.0,10.0,1.0,14.65],STEEL);
    k.block([0.4,15.6,10.0,10.6,0.85,14.85],LIGHT);
    // Demonstrator faces are visibly separate and attached to the mounting
    // rail. Two red/green relay paths reflect the existing sign.
    k.block([0.8,15.2,10.6,18.2,1.5,2.6],IRON);
    k.block([0.65,15.35,18.2,18.7,1.3,2.85],LIGHT);
    for (x,active) in [(2.4,RED),(6.1,GREEN),(9.9,RED),(13.6,GREEN)] {
        k.block([x-1.03,x+1.03,11.6,17.6,2.6,4.6],DARK);
        // Hooded lenses with real octagonal body, projecting from the rail.
        for (y,col) in [(15.7,DARK),(13.4,active)] {
            k.block([x-0.78,x+0.78,y-0.82,y+0.82,4.6,4.95],STEEL);
            k.block([x-0.63,x+0.63,y-0.65,y+0.65,4.95,5.16],DARK);
            for n in 0..12 {
                let a=std::f32::consts::TAU*n as f32/12.;
                let b=std::f32::consts::TAU*(n+1) as f32/12.;
                let point=|a:f32|[x+0.57*a.cos(),y+0.57*a.sin(),5.17];
                k.face([[x,y,5.17],point(a),point(b),[x,y,5.17]],col);
            }
            k.block([x-0.87,x+0.87,y+0.72,y+1.02,4.65,5.30],IRON);
        }
        k.block([x-0.18,x+0.18,10.6,11.6,3.26,3.62],BRASS);
        k.block([x-0.78,x+0.78,10.6,11.4,10.3,11.85],DARK);
        beam(k,[x,11.05],[x+0.34,9.7],0.12,11.4,13.15,STEEL);
        k.block([x+0.06,x+0.58,13.15,13.45,9.44,9.95],active);
    }
    k.block([1.2,14.8,10.6,10.72,6.3,6.56],WHITE);
    for x in [2.4,6.1,9.9,13.6] {k.block([x-0.12,x+0.12,10.6,10.81,4.9,6.3],WHITE);}
    for x in [2.,8.2] {k.block([x,x+5.6,2.0,8.9,14.65,14.96],DARK);k.block([x+0.22,x+5.38,2.25,8.62,14.96,15.04],STEEL);}
}
fn lock(k:&mut Kit<'_>) {
    // Authentic double-gated teaching channel with visibly distinct water
    // elevations, banks, gate hinges and adjacent scale marks.
    for x in [0.75,14.0] {for z in [1.2,13.65] {k.block([x,x+1.25,0.13,4.0,z,z+1.12],DARK);}}
    k.block([0.55,15.45,3.8,4.7,0.55,15.45],STEEL);
    k.block([0.3,15.7,4.7,5.08,0.3,15.7],LIGHT);
    k.block([0.65,15.35,5.08,5.45,0.8,15.2],DARK);
    for x in [0.75, 15.] {
        k.block([x, x + 0.25, 5.45, 7.3, 4., 12.], IRON);
    }
    for z in [1.0,12.0] {
        k.block([0.8,15.2,5.45,8.05,z,z+3.0],STONE);
        k.block([0.75,15.25,8.05,8.42,z,z+3.0],LIGHT);
        for i in 0..9 {let x=1.15+i as f32*1.52;k.block([x,x+0.08,8.42,8.47,z+0.35,z+2.6],STEEL);}
    }
    for x in [4.5,11.4] {
        beam(k,[x,4.02],[x+0.65,8.0],0.15,5.45,8.25,IRON);
        beam(k,[x+0.65,8.0],[x,11.98],0.15,5.45,8.25,IRON);
        for z in [3.86,12.14] {
            k.ring([x,z],&[(0.48,8.42,STEEL),(0.56,8.58,BRASS),(0.35,10.0,IRON),(0.5,10.22,STEEL),(0.02,10.24,STEEL)]);
        }
        k.block([x+0.43,x+0.83,8.25,8.6,7.75,8.25],BRASS);
    }
    k.block([0.8,15.2,5.08,5.35,15.2,15.38],BRASS);
    // Height legend and staged adjacent chamber profile in front fascia.
    for (i,y) in [(0,4.0),(1,4.26),(2,4.55)] {
        let x=2.0+i as f32*4.4;k.block([x,x+3.8,y,y+0.1,15.45,15.54],SHOAL);
    }
    tug(k);
}

const CHAMBER: f32 = 6.42;

// The lock sign describes a boat rising between the two gates. Set the
// waterline through the hull and keep the bow clear of both gate leaves.
fn tug(k: &mut Kit<'_>) {
    let deck = CHAMBER + 1.06;
    for (a, b, half) in [(6.1, 9.55, 1.65), (9.55, 9.95, 1.3), (9.95, 10.32, 0.83)] {
        k.block([a,b,CHAMBER-0.22,deck-0.24,8.-half,8.+half], RED);
        k.block([a,b,deck-0.24,deck,8.-half,8.+half], WHITE);
    }
    k.block([7.56,9.18,deck,deck+1.18,6.77,9.23], WHITE);
    k.block([7.56,9.18,deck+1.18,deck+2.12,6.76,9.24], DARK);
    for x in [7.56, 8.3, 9.05] {
        k.block([x,x+0.13,deck+1.18,deck+2.12,6.73,9.27], WHITE);
    }
    k.block([7.42,9.32,deck+2.12,deck+2.51,6.48,9.52], BRASS);
    k.ring([6.96,8.], &[(0.39,deck,IRON),(0.39,deck+2.57,RED),
        (0.42,deck+2.62,IRON),(0.42,deck+3.1,DARK),(0.01,deck+3.1,DARK)]);
}

fn channel(k: &mut Kit<'_>) {
    // Follow the mitre of each gate at its actual elevation. Both halves
    // of a chamber share a phase, even on the sloping edge of a gate.
    let [cx, _, cz] = k.point([8., CHAMBER, 8.]);
    for (left, right, y) in [(1., 4.5, 5.86), (4.5, 11.4, CHAMBER), (11.4, 15., 7.1)] {
        for (a, b) in [(4., 8.), (8., 12.)] {
            let corner = |x: f32, z: f32| {
                let mitre = if z == 8. && (x == 4.5 || x == 11.4) { 0.65 } else { 0. };
                k.point([x + mitre, y, z])
            };
            let corners = [corner(left, a), corner(left, b), corner(right, b), corner(right, a)];
            park_fountain_basin::basin_surface(&mut k.mesh.solid, corners, [cx, cz], k.scale[1] * 19.);
        }
    }
}
fn bench(k:&mut Kit<'_>) {
    for x in [0.75,14.1] {for z in [1.4,13.45] {k.block([x,x+1.1,0.13,6.7,z,z+1.15],IRON);}}
    k.block([0.45,15.55,6.5,7.25,0.9,15.1],WOOD);
    k.block([1.1,5.65,7.25,7.85,2.2,8.75],STEEL);
    k.block([1.45,5.3,7.85,13.6,2.4,4.25],DARK);
    k.block([1.75,5.0,8.2,13.2,4.25,4.4],STEEL);
    k.block([2.05,4.7,8.65,12.75,4.4,4.47],DARK);
    for (x,y) in [(2.3,10.2),(2.9,10.2),(3.45,11.45),(3.95,9.6),(4.4,10.2)] {k.block([x,x+0.45,y,y+0.12,4.47,4.52],GREEN);}
    for x in [7.3,11.4] {
        k.block([x-1.55,x+1.55,7.25,7.85,3.5,10.7],IRON);
        k.block([x-1.08,x+1.08,7.85,10.0,4.0,10.2],STEEL);
        for z in [5.,6.6,8.2] {
            k.ring([x,z],&[(0.69,10.,DARK),(0.74,10.15,BRASS),(0.54,10.45,STEEL),(0.02,10.46,IRON)]);
        }
        k.block([x-0.85,x+0.85,8.35,8.7,10.2,10.45],BRASS);
    }
    for x in [1.4,6.4,11.4] {k.block([x,x+3.0,7.25,7.46,12.05,13.8],WHITE);}
}
fn cabinet(k:&mut Kit<'_>) {
    k.block([1.0,15.0,0.13,15.7,1.6,14.3],STEEL);
    k.block([0.65,15.35,15.7,16.25,1.25,14.65],LIGHT);
    for x in [1.45,8.2] {
        k.block([x,x+6.35,1.3,15.1,14.3,14.65],DARK);
        k.block([x+0.28,x+6.07,1.6,14.8,14.65,14.85],STEEL);
        k.block([x+0.65,x+5.7,10.0,13.7,14.85,14.99],DARK);
        for y in [10.5,11.6,12.7] {for z in [0.,1.] {
            let xx=x+1.65+z*2.65;
            k.block([xx,xx+0.55,y,y+0.44,14.99,15.08],if z==0.{GREEN}else{RED});
        }}
        k.block([x+3.0,x+3.45,6.8,8.1,14.85,15.15],LIGHT);
    }
}
fn parts(k:&mut Kit<'_>) {
    for x in [1.1,13.3] {for z in [1.8,12.9] {k.block([x,x+1.3,0.13,6.2,z,z+1.25],STEEL);}}
    k.block([0.65,15.35,6.0,6.8,1.1,15.0],WOOD);
    k.block([1.45,7.3,6.8,7.42,2.1,9.1],DARK);
    for x in [2.0,4.4] {for z in [2.8,6.0] {
        k.block([x,x+2.2,7.42,8.2,z,z+2.6],STEEL);
        k.ring([x+1.1,z+1.3],&[(0.62,8.2,BRASS),(0.7,8.4,BRASS),(0.24,8.65,IRON),(0.02,8.67,IRON)]);
    }}
    k.block([9.0,14.0,6.8,7.4,3.2,9.3],IRON);
    for z in [4.2,6.2,8.2] {k.block([9.5,13.5,7.4,7.65,z,z+0.48],BRASS);}
    k.block([8.7,13.9,6.8,7.02,11.1,13.8],WHITE);
    k.block([9.2,12.8,7.02,7.10,12.0,12.12],DARK);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnWcnBrainerdLockworks" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::BrainerdSignal=>signal(k),Kind::BrainerdLock=>lock(k),Kind::BrainerdRelayBench=>bench(k),Kind::BrainerdRelayCabinet=>cabinet(k),Kind::BrainerdParts=>parts(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    if matches!(kind, Kind::BrainerdLock) {
        channel(k);
    }
    true
}
