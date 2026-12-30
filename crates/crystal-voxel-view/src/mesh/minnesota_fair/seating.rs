//! The bench and picnic table sit in the two solid northern squares.
//! The drinking fountain occupies only the northwestern square.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::Lot;
use crate::mesh::housewares;
use crate::model_storage::{include_model, pieces};

fn fittings() -> Option<&'static pieces::Collection> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        let parts = pieces::read(
            include_model!("models/northstar_furnishings/midwayseats.glb"),
            28_000,
        )?;
        ["Bench", "Picnic", "Pedestal", "Thread", "Bowl"]
            .iter()
            .all(|&part| parts.contains_key(part))
            .then_some(parts)
    })
    .as_ref()
}

pub(super) fn available() -> bool {
    fittings().is_some()
}

impl Lot<'_> {
    fn footing(&self) -> (Vec3, Vec3) {
        (Vec3::new(self.x, 0., self.z + 2. * self.unit), Vec3::splat(self.unit / 8.))
    }

    fn fit(&mut self, name: &str) {
        if let Some(piece) = fittings().and_then(|pieces| pieces.get(name)) {
            let (at, scale) = self.footing();
            housewares::place(self.surface, piece, at, scale, Quat::IDENTITY, false);
        }
    }

    pub(super) fn bench(&mut self, address: [i32; 2]) {
        let Some(piece) = fittings().and_then(|parts| parts.get("Bench")) else { return };
        let (mut at, mut scale) = self.footing();
        // The two benches below the Grandstand share their inside ends
        // with a pair of flagpoles. Leave the inner eight pixels free.
        if matches!(address, [16 | 24, 20]) {
            scale.x *= 0.75;
            if address[0] == 24 {
                at.x += self.unit;
            }
        }
        housewares::place(self.surface, piece, at, scale, Quat::IDENTITY, false);
    }

    pub(super) fn picnic(&mut self) {
        self.fit("Picnic");
    }

    pub(super) fn fountain(&mut self, snowy: bool) {
        let Some(parts) = fittings() else { return };
        let (at, scale) = self.footing();
        self.fit("Pedestal");
        if snowy {
            self.fit("Bowl");
            return;
        }
        // Use the park water shader. The origin is the stream's point of
        // impact and its travel coordinate increases along the jet.
        parts["Bowl"].append(self.surface, at, scale, Quat::IDENTITY, |p, _, ink, _| {
            let q = p / scale;
            (ink, [61_000. + (q.x - 8.) / 8., -61_000. + (q.z + 4.933) / 8.])
        });
        parts["Thread"].append(self.surface, at, scale, Quat::IDENTITY, |p, _, ink, _| {
            let t = (p.z / scale.z + 11.293) / 6.36;
            (ink, [70_003., t.clamp(0., 1.)])
        });
    }
}
