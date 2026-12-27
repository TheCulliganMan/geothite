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
    ];
    const DEVICE: &[Fixture] = &[
        f(Fabrication, [2, 2, 8, 2], b'D', [8, 5]),
        f(Fabrication, [10, 2, 8, 2], b'D', [8, 5]),
    ];
    const MOBILITY: &[Fixture] = &[
        f(Cot, [2, 2, 6, 2], b'D', [8, 5]),
        f(Ecg, [10, 2, 4, 2], b'D', [8, 5]),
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
        k.top(0.02);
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
        signature::field_fixture(&mut k, f.kind, f.rect[2], f.rect[3], f.donor);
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
        assert_eq!(count, 100);
    }
}
