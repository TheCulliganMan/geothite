//! The six cases at the Falls. One case fills four native solid cells.
//! The same rod joints and reels travel with the player after leaving town.

use bevy::math::Vec3;

use super::super::{Kit, hatchery, plans};
use super::Kind;
use crate::mesh::housewares::{self, Prop, Suite};

pub(super) fn floor(k: &mut Kit<'_>) {
    let start = k.mesh.solid.positions.len();
    k.block([0., 16., 0., 0.09, 0., 16.], [0.56, 0.65, 0.55]);
    k.block([0.15, 15.85, 0.09, 0.13, 0.15, 15.85], [0.86, 0.88, 0.68]);
    k.block([4.3, 11.7, 0.13, 0.15, 4.3, 11.7], [0.67, 0.72, 0.58]);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

fn blanks(parts: &mut Vec<Prop>) {
    parts.push(Prop::new(Suite::Castworks, "BlankRack", [0.; 3]));
    for (i, (grip, tip, scale)) in [
        ("Cane", "CaneTip", 0.236),
        ("Glass", "GlassTip", 0.253),
        ("Lacquer", "LacquerTip", 0.262),
        ("Glass", "GlassTip", 0.229),
    ].into_iter().enumerate() {
        let x = (i as f32 - 1.5) * 6.44;
        let h = 1.164 + 17.83 * scale;
        let mount = |name, at| Prop::new(Suite::Shorecast, name, at).turned(0., scale);
        parts.push(mount(grip, [x, h, 3.31]));
        parts.push(mount(tip, [x, h + 14.60 * scale, 3.31]));
        if grip != "Cane" {
            parts.push(mount("Crank", [x - 4.63 * scale, h - 4.3 * scale, 3.31 + 5.42 * scale]));
        }
    }
}

pub(super) fn fixture(k: &mut Kit<'_>, kind: Kind) -> bool {
    if plans()[k.plot.plan].map != "MnInternationalFallsTackleShop" {
        return false;
    }
    let mut parts = Vec::new();
    match kind {
        Kind::TackleTank => {
            hatchery::small_tank(k, hatchery::Display::Falls);
            return true;
        }
        Kind::TackleRodRack => blanks(&mut parts),
        Kind::TackleNets => parts.extend([
            Prop::new(Suite::Outfitter, "nets", [-6.93, 0., -2.]).turned(0., 1.018),
            Prop::new(Suite::Castworks, "LineTins", [7.46, 0., 3.34]),
        ]),
        Kind::TackleOars => parts.push(Prop::new(Suite::Castworks, "Portage", [0.; 3])),
        Kind::TackleLures => parts.push(Prop::new(Suite::Castworks, "Compartment", [0.; 3])),
        Kind::TackleCounter => parts.extend([
            Prop::new(Suite::Castworks, "Order", [0.; 3]),
            Prop::new(Suite::Outfitter, "reel", [-6.958, 0., -6.9]).turned(0.19, 1.053),
            Prop::new(Suite::Outfitter, "reel", [6.961, 0., -6.9]).turned(-0.23, 1.018),
        ]),
        _ => return false,
    }

    let base = Prop::new(Suite::Castworks, "Creel", [0.; 3]);
    if !base.ready() || !parts.iter().all(Prop::ready) {
        return false;
    }
    let origin = Vec3::from_array(k.point([8., 0.15, 8.]));
    let unit = housewares::unit(k.grid);
    base.install(&mut k.mesh.solid, origin, unit);
    let top = origin + Vec3::Y * (7.569 * unit.y);
    for part in parts {
        part.install(&mut k.mesh.solid, top, unit);
    }
    true
}
