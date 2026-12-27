//! Stationary waterworks equipment, not the live puzzle switches. Every
//! selected block must match its original source bank/id/collision quarters.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Exchanger,
    IntakePipe,
    Condenser,
    RotaryDistributor,
}

#[derive(Clone, Copy)]
struct Fixture {
    rect: [usize; 4],
    role: u8,
    block: u16,
    kind: Kind,
}
fn fixtures(map: &str) -> &'static [Fixture] {
    use Kind::*;
    match map {
        "MnBoundaryLanding" => &[
            Fixture {
                rect: [70, 26, 6, 2],
                role: b'C',
                block: 0x11,
                kind: Exchanger,
            },
            Fixture {
                rect: [70, 30, 6, 2],
                role: b'C',
                block: 0x11,
                kind: Exchanger,
            },
            Fixture {
                rect: [18, 18, 2, 4],
                role: b'I',
                block: 0x17,
                kind: IntakePipe,
            },
        ],
        "MnBoundaryReservoir" => &[Fixture {
            rect: [30, 34, 2, 2],
            role: b'I',
            block: 0x38,
            kind: Condenser,
        }],
        _ => &[],
    }
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    let p = &plans()[k.plot.plan];
    if fixtures(&p.map).iter().any(|f| {
        let [x, z, w, h] = f.rect;
        role == f.role
            && (x..x + w).contains(&k.plot.x)
            && (z..z + h).contains(&k.plot.z)
            && p.cell(k.plot.x, k.plot.z) == Some((f.block, f.role))
    }) {
        // Full original painted plate is a conservative cropped fallback.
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
        if !pp
            .iter()
            .all(|q| p.cell(q.x, q.z) == Some((f.block, f.role)))
        {
            continue;
        }
        let start = mesh.solid.positions.len();
        signature::boundary_fixture(&mut link::model(mesh, g, &pp, finish(&p.style)), f.kind);
        mesh.solid
            .cutaway_ranges
            .push(start..mesh.solid.positions.len());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stationary_waterworks_fixtures_own_only_unchanging_blocks() {
        let mut cells = 0;
        for p in plans() {
            for f in fixtures(&p.map) {
                let [x, z, w, h] = f.rect;
                assert!(
                    (z..z + h).all(|z| (x..x + w).all(|x| p.cell(x, z) == Some((f.block, f.role))))
                );
                cells += w * h;
            }
        }
        assert_eq!(cells, 36);
    }
}
