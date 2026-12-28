//! Exact source-authenticated Minnesota clinical/heritage furnishings.
//! Every full object first acquires all of its original blocked quarters;
//! gameplay, named signs, trainers and live warp tiles remain native.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Ecg,
    Cot,
    TestBench,
    Fabrication,
    AuxiliaryMonitor,
    MobilityScan,
    MobilityCalibration,
    PartsAmber,
    PartsGreen,
    InstrumentCabinet,
    Metrology,
    TraceStation,
    TraceAssembly,
    Logging,
    Mill,
    RiverArchive,
}

#[derive(Clone, Copy)]
struct Fixture {
    kind: Kind,
    rect: [usize; 4],
    role: u8,
    donor: [usize; 2],
}
const fn f(kind: Kind, rect: [usize; 4], role: u8, donor: [usize; 2]) -> Fixture {
    Fixture {
        kind,
        rect,
        role,
        donor,
    }
}
fn fixtures(map: &str) -> &'static [Fixture] {
    use Kind::*;
    const PULSE: &[Fixture] = &[
        f(Ecg, [2, 2, 4, 2], b'D', [8, 5]),
        f(TestBench, [10, 2, 4, 2], b'D', [8, 5]),
        f(Cot, [2, 6, 6, 2], b'D', [8, 5]),
        f(AuxiliaryMonitor,[6,2,2,2],b'M',[8,5]),
        f(InstrumentCabinet,[14,2,2,2],b'D',[8,5]),
        f(AuxiliaryMonitor,[12,6,2,2],b'D',[8,5]),
        f(PartsAmber,[14,6,2,2],b'D',[8,5]),
        f(AuxiliaryMonitor,[12,8,2,2],b'M',[8,5]),
        f(PartsGreen,[14,8,2,2],b'D',[8,5]),
        f(InstrumentCabinet,[2,10,4,2],b'D',[8,5]),
    ];
    const DEVICE: &[Fixture] = &[
        f(Fabrication, [2, 2, 8, 2], b'D', [8, 5]),
        f(TraceAssembly,[10,2,8,2],b'D',[8,5]),
        f(PartsAmber,[2,6,4,2],b'D',[8,5]),
        f(PartsAmber,[8,6,4,2],b'D',[8,5]),
        f(Metrology,[12,6,2,2],b'M',[8,5]),
        f(Metrology,[2,8,2,2],b'M',[8,5]),
        f(PartsAmber,[4,8,2,2],b'D',[8,5]),
        f(TraceStation,[16,8,2,2],b'D',[8,5]),
        f(InstrumentCabinet,[2,10,4,2],b'D',[8,5]),
    ];
    const MOBILITY: &[Fixture] = &[
        f(Cot, [2, 2, 6, 2], b'D', [8, 5]),
        f(Ecg, [10, 2, 4, 2], b'D', [8, 5]),
        f(MobilityScan,[2,6,4,2],b'D',[8,5]),
        f(MobilityCalibration,[12,6,4,2],b'D',[8,5]),
        f(AuxiliaryMonitor,[2,10,2,2],b'M',[8,5]),
        f(InstrumentCabinet,[14,10,2,2],b'D',[8,5]),
    ];
    const LOGGING: &[Fixture] = &[
        f(Logging, [2, 2, 4, 2], b'S', [6, 5]),
        f(Mill, [8, 2, 4, 2], b'S', [6, 5]),
    ];
    const LIBRARY: &[Fixture] = &[f(RiverArchive, [2, 2, 2, 2], b'D', [4, 5])];
    match map {
        "MnMinneapolisPulseLab" => PULSE,
        "MnMinneapolisDeviceWorks" => DEVICE,
        "MnRochesterMobilityLab" => MOBILITY,
        "MnGrandRapidsLoggingMuseum" => LOGGING,
        "MnGrandRapidsRiverLibrary" => LIBRARY,
        _ => &[],
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if fixtures(&plans()[k.plot.plan].map).iter().any(|f| {
        let [x, z, w, h] = f.rect;
        role == f.role && (x..x + w).contains(&k.plot.x) && (z..z + h).contains(&k.plot.z)
    }) {
        // Retain original complete painted fallback in a cropped view.
        if !floor_material::furnishing_base(k,1,1) { k.top(0.02); }
        true
    } else {
        false
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    for f in fixtures(&p.map) {
        let Some(pp) = link::group(mesh, g, plots, f.role, f.rect) else {
            continue;
        };
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        if medical_rooms::fixture(&mut k,f.kind) {
            floor_material::furnishing_base(&mut k,f.rect[2],f.rect[3]);
        } else {
            signature::field_fixture(&mut k, f.kind, f.rect[2], f.rect[3], f.donor);
        }
        k.mesh
            .solid
            .cutaway_ranges
            .push(first_s..k.mesh.solid.positions.len());
        if first_t != k.mesh.textured.positions.len() {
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
    fn medical_and_museum_fixtures_match_exact_native_room_plans() {
        let mut count = 0;
        for p in plans() {
            for f in fixtures(&p.map) {
                let [x, z, w, h] = f.rect;
                assert!((z..z + h).all(|z| (x..x + w).all(|x| p.role(x, z) == f.role)));
                assert_eq!(p.role(f.donor[0], f.donor[1]), b'.');
                count += w * h;
            }
        }
        assert_eq!(count, 196);
        for name in ["MnMinneapolisPulseLab","MnMinneapolisDeviceWorks","MnRochesterMobilityLab"] {
            let p=plans().iter().find(|p|p.map==name).unwrap();
            for z in 2..p.height-2 {for x in 2..p.width-2 {
                let role=p.role(x,z);
                if matches!(role,b'M'|b'D') {
                    assert_eq!(fixtures(name).iter().filter(|f| {
                        let [l,t,w,h]=f.rect;
                        (l..l+w).contains(&x)&&(t..t+h).contains(&z)&&f.role==role
                    }).count(),1,"{name} {x},{z} entire device footprint");
                }
            }}
        }
    }
}
