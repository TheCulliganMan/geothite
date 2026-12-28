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
    for y in [1.0,3.8,6.4] {k.block([0.85,15.15,y,y+0.58,1.0,14.9],HONEY);}
    for x in [2.1,6.0,10.0] {for y in [1.58,2.18] {
        k.block([x,x+3.4,y,y+0.52,7.0,14.2],WOOL);
        k.block([x+0.18,x+3.22,y+0.52,y+0.57,13.55,13.95],PALE);
    }}
    // Top-side visible wool bundles and hot tea supply.
    for (x,z) in [(2.1,2.0),(2.8,2.4)] {
        let y=if x<2.5 {6.98}else{7.48};
        k.block([x,x+4.7,y,y+0.49,z,z+7.3],WOOL);
        k.block([x+0.2,x+4.5,y+0.49,y+0.55,z+6.55,z+6.9],PALE);
    }
    k.ring([10.4,5.2],&[(1.13,6.98,OAK),(1.15,7.42,PALE),(1.10,8.55,PALE),(0.82,8.8,OAK),(0.89,9.05,HONEY),(0.02,9.06,HONEY)]);
    for x in [10.1,13.05] {
        k.ring([x,11.1],&[(0.69,6.98,PALE),(0.82,7.8,PALE),(0.82,8.1,OAK),(0.65,8.2,PALE),(0.60,7.8,DARK)]);
        k.block([x+0.65,x+1.0,7.45,7.8,10.9,11.3],OAK);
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
