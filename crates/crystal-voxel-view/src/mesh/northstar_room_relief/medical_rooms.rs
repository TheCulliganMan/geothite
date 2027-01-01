//! Exact Pulse Lab and Device Works native room equipment. The existing
//! authentic role plan owns every fixture; no furniture on actor lanes,
//! exit thresholds, annex, or the original readable interaction squares.
use super::*;
use city_fixtures::Kind;
#[path = "medical_rooms/equipment.rs"]
mod equipment;
#[path = "medical_rooms/hospital.rs"]
mod hospital;
#[path = "medical_rooms/interior.rs"]
mod interior;
const PULSE: &str = "MnMinneapolisPulseLab";
const DEVICE: &str = "MnMinneapolisDeviceWorks";
const MOBILITY: &str = "MnRochesterMobilityLab";
const WHITE: Paint = [0.68, 0.78, 0.79];
const PEARL: Paint = [0.88, 0.91, 0.88];
const STEEL: Paint = [0.35, 0.47, 0.52];
const NAVY: Paint = [0.075, 0.16, 0.24];
const TEAL: Paint = [0.07, 0.40, 0.43];
const GREEN: Paint = [0.18, 0.39, 0.29];
const GLASS: Paint = [0.055, 0.26, 0.33];
const CYAN: Paint = [0.32, 0.88, 0.91];
const TRACE: Paint = [0.67, 0.91, 0.67];
const AMBER: Paint = [0.83, 0.38, 0.09];
const GOLD: Paint = [0.94, 0.64, 0.21];

pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !matches!(p.map.as_str(), PULSE | DEVICE | MOBILITY) || !matches!(k.plot.role, b'W' | b'M') {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    let (x, z) = (k.plot.x, k.plot.z);
    if z >= 2 && z + 2 < p.height && x != 0 && x + 1 != p.width {
        return false;
    }
    if z >= 2 && z + 2 < p.height {
        interior::side(k, p.map.as_str(), x == 0);
    } else if p.map == MOBILITY {
        hospital::wall(k);
    } else if z < 2 {
        interior::rear(k, p.map == PULSE, p.width);
    } else {
        interior::sill(k, p.map == PULSE);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}

fn base(k: &mut Kit<'_>, accent: Paint) {
    for x in [0.8, 13.9] {
        for z in [1.0, 13.7] {
            k.block([x, x + 1.1, 0.15, 6.4, z, z + 1.1], NAVY);
        }
    }
    k.block([0.65, 15.35, 4.6, 6.5, 1., 15.], WHITE);
    k.block([0.3, 15.7, 6.5, 7.35, 0.4, 15.6], PEARL);
    k.block([0.5, 15.5, 5.3, 5.75, 15.0, 15.6], accent);
}
fn cabinet(k: &mut Kit<'_>, accent: Paint) {
    base(k, accent);
    // Full size depth and individual recessed drawer fronts rather than
    // a generic painted tile. All hardware stays in the original lot.
    k.block([0.85, 15.15, 0.8, 5.3, 1.3, 14.6], STEEL);
    for x in [1., 6., 11.] {
        for y in [1.2, 3.25] {
            k.block([x, x + 4., y, y + 1.7, 14.6, 14.9], WHITE);
            k.block([x + 0.9, x + 3.1, y + 0.78, y + 1.01, 14.9, 15.05], NAVY);
        }
    }
}
fn screen(k: &mut Kit<'_>, [x0, x1, y0, y1, z]: [f32; 5], tint: Paint, lot: bool) {
    k.block(
        [x0 - 0.4, x1 + 0.4, y0 - 0.35, y1 + 0.35, z - 0.82, z],
        NAVY,
    );
    k.block([x0, x1, y0, y1, z, z + 0.03], GLASS);
    // Low relief linework reads as a real display under oblique camera.
    if lot {
        let unit = (x1 - x0) / 12.;
        // L2 matches the actual source inspection quest record.
        for (x, y, w, h) in [
            (1., 1., 0.7, 4.5),
            (1., 1., 3.0, 0.65),
            (5.2, 4.9, 4.4, 0.65),
            (9., 3., 0.65, 2.),
            (5.2, 3., 4.4, 0.65),
            (5.2, 1., 0.65, 2.),
            (5.2, 1., 4.4, 0.65),
        ] {
            let vy = (y1 - y0) / 6.5;
            k.block(
                [
                    x0 + x * unit,
                    x0 + (x + w) * unit,
                    y0 + y * vy,
                    y0 + (y + h) * vy,
                    z + 0.035,
                    z + 0.08,
                ],
                tint,
            );
        }
    } else {
        let xs = [
            0.1, 0.21, 0.32, 0.39, 0.46, 0.52, 0.58, 0.65, 0.75, 0.88, 0.94,
        ];
        let ys = [
            0.43, 0.43, 0.54, 0.40, 0.86, 0.16, 0.48, 0.43, 0.43, 0.53, 0.43,
        ];
        for i in 0..10 {
            let ax = x0 + (x1 - x0) * xs[i];
            let bx = x0 + (x1 - x0) * xs[i + 1];
            let ay = y0 + (y1 - y0) * ys[i];
            let by = y0 + (y1 - y0) * ys[i + 1];
            k.face(
                [
                    [ax, ay - 0.23, z + 0.12],
                    [bx, by - 0.23, z + 0.12],
                    [bx, by + 0.23, z + 0.12],
                    [ax, ay + 0.23, z + 0.12],
                ],
                tint,
            );
        }
    }
}
fn monitor(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    k.block([5.8, 10.2, 7.35, 7.75, 5., 10.8], STEEL);
    k.block([7.1, 8.9, 7.75, 10., 6.6, 8.6], NAVY);
    screen(k, [1.6, 14.4, 9.3, 17.2, 9.1], CYAN, false);
    k.block([1.3, 14.7, 8.48, 9.4, 8.3, 9.15], NAVY);
    for x in [2.2, 4.0, 5.8, 7.6] {
        k.block([x, x + 0.65, 8.65, 9.1, 9.15, 9.25], CYAN);
    }
    // Actual heart monitor accessory housing and keyed sockets.
    k.block([1.2, 4.7, 7.35, 8.65, 10.0, 14.0], WHITE);
    for x in [1.8, 2.8, 3.8] {
        k.ring(
            [x, 12.1],
            &[(0.35, 8.66, NAVY), (0.35, 8.85, TEAL), (0., 8.86, CYAN)],
        );
    }
}
/// A rolling cart for the pulse lab's recorder, at the foot of the cot.
pub(super) fn bedside_cart(k: &mut Kit<'_>) {
    let start = k.mesh.solid.positions.len();
    for x in [12.2, 15.05] {
        for z in [4.1, 12.] {
            k.block([x, x + 0.4, 0.1, 1.4, z, z + 1.3], NAVY);
            k.block([x + 0.07, x + 0.33, 1.4, 10., z + 0.22, z + 1.08], STEEL);
        }
    }
    k.block([12., 15.65, 2., 2.8, 3.4, 14.], TEAL);
    k.block([12.4, 15.25, 2.8, 5.5, 5., 12.], WHITE);
    k.block([12., 15.65, 9., 10., 3.4, 14.], PEARL);
    k.block([12.3, 15.35, 10., 11., 4., 8.5], NAVY);
    screen(k, [12.68, 15., 11.25, 17., 7.1], CYAN, false);
    k.block([12.4, 14., 10., 10.3, 9., 13.2], WHITE);
    for z in [9.6, 10.5, 11.4] {
        k.block([12.6, 13.75, 10.3, 10.39, z, z + 0.28], STEEL);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

fn parts(k: &mut Kit<'_>) {
    cabinet(k, AMBER);
    let tone = AMBER;
    for x in [0.85, 5.6, 10.35] {
        // Open, raised lip and three individual device housings. Support
        // plate remains below and no bin exceeds its source footprint.
        k.block([x, x + 4.8, 7.35, 7.75, 1.3, 14.2], NAVY);
        for b in [
            [x, x + 0.32, 7.75, 10.1, 1.3, 14.2],
            [x + 4.48, x + 4.8, 7.75, 10.1, 1.3, 14.2],
            [x, x + 4.8, 7.75, 10.1, 1.3, 1.65],
            [x, x + 4.8, 7.75, 9.0, 13.9, 14.2],
        ] {
            k.block(b, tone);
        }
        k.block([x + 0.8, x + 4.0, 7.75, 8.38, 3.0, 12.5], WHITE);
        for z in [4.1, 7.5, 10.9] {
            k.block(
                [x + 1.15, x + 3.65, 8.38, 8.82, z, z + 1.65],
                GOLD,
            );
            k.block([x + 1.5, x + 3.3, 8.82, 8.92, z + 0.4, z + 0.95], NAVY);
        }
        k.block([x + 1., x + 3.8, 8.1, 8.8, 14.22, 14.35], PEARL);
    }
}
fn trace(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    k.block([4.5, 6.4, 7.35, 12., 7.2, 8.9], STEEL);
    screen(k, [1.5, 9.7, 10.0, 16.1, 9.2], TRACE, true);
    k.block([1.8, 9.4, 7.4, 8.2, 10.3, 13.8], NAVY);
    for x in [2.5, 4.0, 5.5, 7.0] {
        k.block([x, x + 0.6, 8.2, 8.36, 11.3, 12.0], WHITE);
    }
    // Physical shipping sleeve, roll and lot label beside the scanner.
    k.block([10.5, 14.7, 7.35, 10.4, 7.6, 13.7], WHITE);
    k.block([11.0, 14.2, 10.4, 10.8, 8.1, 12.5], NAVY);
    k.block([11.4, 13.8, 10.81, 10.91, 9.0, 13.5], PEARL);
    for x in [11.6, 12., 12.65, 13.25] {
        k.block([x, x + 0.14, 10.92, 10.96, 10.6, 12.8], NAVY);
    }
}
pub(super) fn fixture(k: &mut Kit<'_>, kind: Kind) -> bool {
    if !matches!(plans()[k.plot.plan].map.as_str(), PULSE | DEVICE | MOBILITY) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    let pulse = plans()[k.plot.plan].map == PULSE;
    match kind {
        Kind::AuxiliaryMonitor => monitor(k),
        Kind::MobilityScan => hospital::gait_trainer(k),
        Kind::MobilityCalibration => hospital::weights(k),
        Kind::PartsTrays => parts(k),
        Kind::Electrodes => equipment::electrodes(k),
        Kind::CutawayCase => equipment::cutaway_case(k),
        Kind::Consumables => equipment::consumables(k),
        Kind::PulseProbe => equipment::probe(k),
        Kind::LeadKit => equipment::leads(k),
        Kind::LotReader => equipment::reader(k),
        Kind::Coils => equipment::coils(k, false),
        Kind::TestSpools => equipment::coils(k, true),
        Kind::Samples => equipment::samples(k),
        Kind::InstrumentCabinet if plans()[k.plot.plan].map == MOBILITY => hospital::first_aid(k),
        Kind::InstrumentCabinet => equipment::inventory(k, pulse),
        Kind::TraceStation => trace(k),
        Kind::TraceAssembly => equipment::line(k),
        _ => return false,
    }
    equipment::finish(k, kind, start);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
