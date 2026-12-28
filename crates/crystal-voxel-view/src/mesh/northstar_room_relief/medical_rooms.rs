//! Exact Pulse Lab and Device Works native room equipment. The existing
//! authentic role plan owns every fixture; no furniture on actor lanes,
//! exit thresholds, annex, or the original readable interaction squares.
use super::*;
use city_fixtures::Kind;
const PULSE:&str="MnMinneapolisPulseLab";
const DEVICE:&str="MnMinneapolisDeviceWorks";
const MOBILITY:&str="MnRochesterMobilityLab";
const WHITE:Paint=[0.68,0.78,0.79];
const PEARL:Paint=[0.88,0.91,0.88];
const STEEL:Paint=[0.35,0.47,0.52];
const NAVY:Paint=[0.075,0.16,0.24];
const TEAL:Paint=[0.07,0.40,0.43];
const GREEN:Paint=[0.18,0.39,0.29];
const GLASS:Paint=[0.055,0.26,0.33];
const CYAN:Paint=[0.32,0.88,0.91];
const TRACE:Paint=[0.67,0.91,0.67];
const AMBER:Paint=[0.83,0.38,0.09];
const GOLD:Paint=[0.94,0.64,0.21];

pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool {
    if !matches!(p.map.as_str(),PULSE|DEVICE|MOBILITY) || !matches!(k.plot.role,b'W'|b'M') {return false;}
    let start=k.mesh.solid.positions.len();
    let rear=k.plot.z<2;
    let front=k.plot.z+2>=p.height;
    let side=k.plot.x==0 || k.plot.x+1==p.width;
    if !(rear||front||side) {return false;}
    let mobility=p.map==MOBILITY;
    let pulse=p.map==PULSE||mobility;
    let trim=if pulse{TEAL}else{GREEN};
    let h=if rear {if k.plot.z==0{28.}else{25.}} else if front{2.6}else{5.4};
    k.block([0.,16.,0.,1.4,0.,16.],NAVY);
    k.block([0.,16.,1.4,h-0.75,0.25,15.55],WHITE);
    k.block([0.,16.,h-0.75,h,0.,16.],STEEL);
    if rear {
        // The original wall has large blue (Pulse) or green (Device)
        // glazing at both sides of the wall sign. Physical mullions,
        // broad reflective planes and a separate cleanable baseboard.
        let glazing=if mobility{
            // The two 4-cell Rochester rear windows in its actual 2D source.
            (2..=5).contains(&k.plot.x)||(8..=11).contains(&k.plot.x)
        }else{(1..=4).contains(&k.plot.x)||(p.width-5..=p.width-2).contains(&k.plot.x)};
        k.block([0.25,15.75,2.7,7.2,15.55,15.86],trim);
        if glazing {
            k.block([0.55,15.45,10.,23.5,15.55,15.88],NAVY);
            k.block([1.2,14.8,10.7,22.8,15.88,15.94],if pulse{GLASS}else{[0.11,0.26,0.20]});
            // Long glancing reflected strips in the original pane.
            k.face([[11.5,11.2,15.96],[12.4,11.2,15.96],[2.2,22.6,15.96],[1.3,21.9,15.96]],if pulse{[0.26,0.55,0.62]}else{[0.39,0.63,0.42]});
            for x in [0.4,7.75,15.1] {k.block([x,x+0.45,10.,23.5,15.55,15.96],STEEL);}
            for y in [10.,22.95] {k.block([0.55,15.45,y,y+0.55,15.55,15.99],STEEL);}
        } else {
            k.block([0.4,15.6,9.6,23.3,15.55,15.88],trim);
            k.block([1.0,15.,10.3,22.6,15.88,15.92],if pulse{[0.10,0.32,0.36]}else{[0.25,0.31,0.28]});
            // Exact original sign pixels, mounted on the rear course's
            // front-facing surface. Do not invent new company names.
            let sign=if pulse{(6..=10).contains(&k.plot.x)}else{(7..=12).contains(&k.plot.x)};
            if sign && !mobility && k.plot.z==1 && k.plot.row>=2 {
                let (u0,_,v0,_)=k.grid.uv(k.plot.column,k.plot.row-2);
                let (_,u1,_,v1)=k.grid.uv(k.plot.column+1,k.plot.row-1);
                let pts=[[0.,14.,15.97],[16.,14.,15.97],[16.,22.,15.97],[0.,22.,15.97]].map(|v|k.point(v));
                append_quad(&mut k.mesh.textured,pts,[0.,0.,1.],
                    [[u0,v1],[u1,v1],[u1,v0],[u0,v0]],[1.;4]);
            }
        }
        k.block([0.2,15.8,24.,24.45,15.56,15.92],PEARL);
    } else {
        k.block([0.,16.,1.5,2.2,15.55,15.94],trim);
        if side {
            k.block([2.0,14.,h-1.1,h-0.8,15.55,15.86],CYAN);
        }
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}

fn base(k:&mut Kit<'_>,accent:Paint) {
    for x in [0.8,13.9] {for z in [1.0,13.7] {
        k.block([x,x+1.1,0.15,6.4,z,z+1.1],NAVY);
    }}
    k.block([0.65,15.35,4.6,6.5,1.,15.],WHITE);
    k.block([0.3,15.7,6.5,7.35,0.4,15.6],PEARL);
    k.block([0.5,15.5,5.3,5.75,15.0,15.6],accent);
}
fn cabinet(k:&mut Kit<'_>,accent:Paint) {
    base(k,accent);
    // Full size depth and individual recessed drawer fronts rather than
    // a generic painted tile. All hardware stays in the original lot.
    k.block([0.85,15.15,0.8,5.3,1.3,14.6],STEEL);
    for x in [1.,6.,11.] {
        for y in [1.2,3.25] {
            k.block([x,x+4.,y,y+1.7,14.6,14.9],WHITE);
            k.block([x+0.9,x+3.1,y+0.78,y+1.01,14.9,15.05],NAVY);
        }
    }
}
fn screen(k:&mut Kit<'_>,[x0,x1,y0,y1,z]:[f32;5],tint:Paint,lot:bool) {
    k.block([x0-0.4,x1+0.4,y0-0.35,y1+0.35,z-0.82,z],NAVY);
    k.block([x0,x1,y0,y1,z,z+0.03],GLASS);
    // Low relief linework reads as a real display under oblique camera.
    if lot {
        let unit=(x1-x0)/12.;
        // L2 matches the actual source inspection quest record.
        for (x,y,w,h) in [(1.,1.,0.7,4.5),(1.,1.,3.0,0.65),(5.2,4.9,4.4,0.65),(9.,3.,0.65,2.),(5.2,3.,4.4,0.65),(5.2,1.,0.65,2.),(5.2,1.,4.4,0.65)] {
            let vy=(y1-y0)/6.5;
            k.block([x0+x*unit,x0+(x+w)*unit,y0+y*vy,y0+(y+h)*vy,z+0.035,z+0.08],tint);
        }
    } else {
        let xs=[0.1,0.21,0.32,0.39,0.46,0.52,0.58,0.65,0.75,0.88,0.94];
        let ys=[0.43,0.43,0.54,0.40,0.86,0.16,0.48,0.43,0.43,0.53,0.43];
        for i in 0..10 {
            let ax=x0+(x1-x0)*xs[i];let bx=x0+(x1-x0)*xs[i+1];
            let ay=y0+(y1-y0)*ys[i];let by=y0+(y1-y0)*ys[i+1];
            k.face([[ax,ay-0.10,z+0.05],[bx,by-0.10,z+0.05],[bx,by+0.10,z+0.05],[ax,ay+0.10,z+0.05]],tint);
        }
    }
}
fn monitor(k:&mut Kit<'_>) {
    cabinet(k,TEAL);
    k.block([5.8,10.2,7.35,7.75,5.,10.8],STEEL);
    k.block([7.1,8.9,7.75,9.6,6.6,8.0],NAVY);
    screen(k,[1.6,14.4,9.3,17.2,9.1],CYAN,false);
    for x in [2.2,4.0,5.8,7.6] {k.block([x,x+0.65,8.65,9.1,9.1,9.25],CYAN);}
    // Actual heart monitor accessory housing and keyed sockets.
    k.block([1.2,4.7,7.35,8.65,10.0,14.0],WHITE);
    for x in [1.8,2.8,3.8] {
        k.ring([x,12.1],&[(0.35,8.66,NAVY),(0.35,8.85,TEAL),(0.,8.86,CYAN)]);
    }
}
fn parts(k:&mut Kit<'_>,green:bool) {
    cabinet(k,if green{GREEN}else{AMBER});
    let tone=if green{GREEN}else{AMBER};
    for x in [0.85,5.6,10.35] {
        // Open, raised lip and three individual device housings. Support
        // plate remains below and no bin exceeds its source footprint.
        k.block([x,x+4.8,7.35,7.75,1.3,14.2],NAVY);
        for b in [[x,x+0.32,7.75,10.1,1.3,14.2],[x+4.48,x+4.8,7.75,10.1,1.3,14.2],
            [x,x+4.8,7.75,10.1,1.3,1.65],[x,x+4.8,7.75,9.0,13.9,14.2]] {k.block(b,tone);}
        k.block([x+0.8,x+4.0,7.75,8.38,3.0,12.5],WHITE);
        for z in [4.1,7.5,10.9] {
            k.block([x+1.15,x+3.65,8.38,8.82,z,z+1.65],if green{TEAL}else{GOLD});
            k.block([x+1.5,x+3.3,8.82,8.92,z+0.4,z+0.95],NAVY);
        }
        k.block([x+1.,x+3.8,8.1,8.8,14.22,14.35],PEARL);
    }
}
fn metrology(k:&mut Kit<'_>) {
    cabinet(k,TEAL);
    for x in [4.3,11.7] {
        k.ring([x,7.8],&[(3.0,7.35,NAVY),(3.0,8.1,STEEL),(2.58,8.9,PEARL),(1.92,9.0,GLASS),(1.9,9.15,TEAL),(0.,9.16,GLASS)]);
        // Circular gauge/tuned fixture readout and measured part in nest.
        k.block([x-0.3,x+0.3,9.15,9.55,7.0,8.7],CYAN);
        k.block([x-0.36,x+0.36,9.55,10.2,7.3,8.4],WHITE);
    }
}
fn trace(k:&mut Kit<'_>) {
    cabinet(k,TEAL);
    screen(k,[1.5,9.7,10.0,16.1,9.2],TRACE,true);
    k.block([1.8,9.4,7.4,8.2,10.3,13.8],NAVY);
    for x in [2.5,4.0,5.5,7.0] {k.block([x,x+0.6,8.2,8.36,11.3,12.0],WHITE);}
    // Physical shipping sleeve, roll and lot label beside the scanner.
    k.block([10.5,14.7,7.35,10.4,7.6,13.7],WHITE);
    k.block([11.0,14.2,10.4,10.8,8.1,12.5],NAVY);
    k.block([11.4,13.8,10.81,10.91,9.0,13.5],PEARL);
    for x in [11.6,12.,12.65,13.25] {k.block([x,x+0.14,10.92,10.96,10.6,12.8],NAVY);}
}
fn assembly(k:&mut Kit<'_>) {
    cabinet(k,GREEN);
    // Expansive rear traceability/inspection station, not a duplicate
    // conveyor or a second opaque machine. Open measuring bay, precision
    // clamps, distinct sterile carrier lanes and status controls.
    k.block([0.6,8.4,7.35,19.4,0.7,2.1],WHITE);
    k.block([0.6,8.4,18.8,20.0,0.7,12.2],PEARL);
    for x in [0.6,7.8] {k.block([x,x+0.55,7.35,19.6,1.0,12.0],STEEL);}
    k.block([1.2,7.8,7.35,8.1,2.,12.0],NAVY);
    k.block([1.3,7.7,16.5,17.2,2.,2.9],STEEL);
    k.block([3.8,5.0,10.4,16.7,4.9,6.8],TEAL);
    k.ring([4.4,5.8],&[(0.75,8.2,NAVY),(0.75,9.3,WHITE),(0.38,10.4,STEEL),(0.,10.41,NAVY)]);
    for x in [1.8,3.5,5.2,6.9] {
        k.block([x,x+0.8,8.1,8.6,8.2,10.9],WHITE);
    }
    screen(k,[9.0,15.2,11.,18.,9.7],TRACE,true);
    for z in [1.6,6.2,10.8] {
        k.block([9.0,15.2,7.35,7.8,z,z+3.5],NAVY);
        k.block([9.6,14.6,7.8,8.4,z+0.45,z+3.1],WHITE);
        k.block([11.,13.0,8.4,8.9,z+1.0,z+2.5],GREEN);
    }
}
// Rochester has a separate motion-assessment and orthotic calibration
// facility. Actual four-square worktops are not another cardiac monitor.
fn mobility_scan(k:&mut Kit<'_>){
    cabinet(k,TEAL);
    // Long shallow position-sensing instrument on a cleanable worktop.
    // Its sensor bar, patient brace plate and angled screen are physically
    // independent pieces. All dimensions stay inside the source 4x2 lot.
    k.block([0.7,11.8,7.35,8.1,2.2,13.1],NAVY);
    k.block([1.2,11.1,8.1,8.52,3.2,12.2],STEEL);
    k.block([2.3,10.2,8.52,8.72,4.0,11.4],WHITE);
    for x in [1.3,10.8]{
        k.block([x,x+0.6,8.1,12.8,2.6,3.45],STEEL);
        k.block([x-0.1,x+0.72,12.8,13.2,2.4,3.6],TEAL);
    }
    k.block([1.1,11.55,12.85,13.25,2.4,3.6],STEEL);
    for x in [2.4,5.0,7.6,10.2]{
        k.block([x,x+0.7,12.57,13.06,3.5,4.0],NAVY);
        k.block([x+0.08,x+0.61,12.71,12.98,4.0,4.08],CYAN);
    }
    // Two patient orthotic holders, thick resilient pads and separate
    // tension bars line the actual equipment bay.
    for x in [3.4,7.4]{
        k.block([x,x+2.65,8.72,9.05,5.2,10.7],TEAL);
        k.block([x+0.35,x+2.30,9.05,9.4,5.8,10.15],PEARL);
        k.block([x+0.25,x+2.42,9.28,9.6,7.55,8.05],STEEL);
    }
    screen(k,[12.2,14.85,9.0,14.7,10.0],CYAN,false);
    k.block([12.1,15.0,7.35,8.8,6.4,10.5],WHITE);
}
fn mobility_calibration(k:&mut Kit<'_>){
    cabinet(k,TEAL);
    // Three separately mounted load/angle calibration stations are visible
    // in the source. Each gauge has a ring, needle, measured fixture and
    // keyed adjustment; no enlarged raster clock faces.
    for x in [3.,8.,13.]{
        k.block([x-1.85,x+1.85,7.35,8.1,2.0,13.4],NAVY);
        k.block([x-1.55,x+1.55,8.1,9.4,3.0,8.9],WHITE);
        k.ring([x,5.6],&[(1.12,9.4,STEEL),(1.36,9.65,TEAL),(1.15,10.15,PEARL),(0.9,10.17,NAVY),(0.,10.18,WHITE)]);
        k.block([x-0.10,x+0.10,10.18,10.28,5.1,6.35],NAVY);
        k.block([x-1.3,x+1.3,8.1,8.4,9.45,12.7],STEEL);
        k.block([x-1.05,x-0.55,8.4,9.5,10.0,12.0],TEAL);
        k.block([x+0.55,x+1.05,8.4,9.5,10.0,12.0],TEAL);
        k.block([x-0.48,x+0.48,8.4,8.95,10.6,11.55],PEARL);
        k.block([x-0.65,x+0.65,8.22,8.76,12.7,13.0],AMBER);
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if !matches!(plans()[k.plot.plan].map.as_str(),PULSE|DEVICE|MOBILITY){return false;}
    let start=k.mesh.solid.positions.len();
    match kind {
        Kind::AuxiliaryMonitor=>monitor(k),
        Kind::MobilityScan=>mobility_scan(k),
        Kind::MobilityCalibration=>mobility_calibration(k),
        Kind::PartsAmber=>parts(k,false),
        Kind::PartsGreen=>parts(k,true),
        Kind::InstrumentCabinet=>cabinet(k,TEAL),
        Kind::Metrology=>metrology(k),
        Kind::TraceStation=>trace(k),
        Kind::TraceAssembly=>assembly(k),
        _=>return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
