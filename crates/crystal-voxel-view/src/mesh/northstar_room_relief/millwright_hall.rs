//! Grand Rapids. The host's repair receipt opens the demonstration sluice.
//! The hands, wheel and water stay in their original cutaway groups.

use bevy::math::{Quat, Vec3};

use super::super::{Kit, plans};
use super::Kind;
use crate::mesh::housewares::{self, Suite};
use crate::scenery_finish::{ATLAS_PAINT_UV, rotor};

pub(super) fn floor(k: &mut Kit<'_>) {
    let start = k.mesh.solid.positions.len();
    k.block([0., 16., 0., 0.08, 0., 16.], [0.11, 0.08, 0.055]);
    for row in 0..4 {
        let z = row as f32 * 4.;
        let oak = if row % 2 == 0 { [0.66, 0.39, 0.20] } else { [0.59, 0.34, 0.17] };
        k.block([0.08, 15.92, 0.08, 0.12, z + 0.08, z + 3.92], oak);
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
}

// The 4 × 2 flume and 2 × 2 workstations share the same source-pixel
// scale. Using the normalized fixture width for both would stretch the wheel.
pub(super) fn fixture(k: &mut Kit<'_>, kind: Kind) -> bool {
    if plans()[k.plot.plan].map != "MnGrandRapidsMillwrightHall" {
        return false;
    }
    let suite = Suite::MillTable;
    let (base, fittings): (&str, &[&str]) = match kind {
        Kind::MillwrightModel => ("Flume", &["ModelWheel", "Gate"]),
        Kind::MillwrightGauge => ("Regulator", &["Needle"]),
        Kind::MillwrightBench => ("Service", &[]),
        Kind::MillwrightSpares => ("Spares", &[]),
        _ => return false,
    };
    if !fittings.iter().all(|name| suite.has(name)) {
        return false;
    }
    let at = Vec3::from_array(k.point([8., 0.127, 8.]));
    let unit = housewares::unit(k.grid);
    let out = &mut k.mesh.solid;
    if !suite.attach(out, base, at, unit, Quat::IDENTITY) {
        return false;
    }
    for &name in fittings {
        let Some(piece) = suite.piece(name) else { continue };
        piece.append(out, at, unit, Quat::IDENTITY, |local, _, pigment, _| {
            let lever = |x: f32, y: f32| {
                Vec3::new(local.x - x * unit.x, 0., local.y - y * unit.y) * 4.
            };
            let role = match name {
                "ModelWheel" => rotor(86_759., lever(-13.231, 16.852)),
                "Gate" => [86_761., 4.196 * unit.y],
                "Needle" => rotor(86_762., lever(0., 20.757)),
                _ => ATLAS_PAINT_UV,
            };
            (pigment, role)
        });
    }
    true
}
