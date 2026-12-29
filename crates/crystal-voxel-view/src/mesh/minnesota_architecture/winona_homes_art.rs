//! Three original Winona neighborhood identities, using exact source plans.
use bevy::math::{Vec2, Vec3};

use crate::hatchery_swimmers::{Mode, Specimen, Swim};
use crate::mesh::TerrainMeshData;
use crate::mesh::housewares::{Prop, Suite};

pub(super) use crystal_core::northstar::winona_lots::BANK;
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    crystal_core::northstar::winona_lots::house(x, y).expect("native house phase")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Net,
    Quilt,
    Roost,
}
pub(super) fn home(door: [i32; 2]) -> Option<Kind> {
    match door {
        [19, 13] => Some(Kind::Net),
        [7, 15] => Some(Kind::Quilt),
        [21, 7] => Some(Kind::Roost),
        _ => None,
    }
}

impl Kind {
    fn parts(self, snow: bool) -> impl Iterator<Item = Prop> {
        let (suite, building, winter, summer, furnishing) = match self {
            Self::Net => (
                Suite::Netmender, "Mender", "MenderSnow", "MenderBloom",
                Some(Prop::new(Suite::Netmender, "Braid", [0.; 3])),
            ),
            Self::Quilt => (
                Suite::Quilthouse, "Quilter", "QuilterSnow", "QuilterBloom",
                Some(Prop::new(Suite::Quiltworks, "LakeCompass", [45.527, 33.581, -3.52])),
            ),
            Self::Roost => (Suite::Skywatch, "Skywatch", "SkywatchSnow", "SkywatchBloom", None),
        };
        [building, if snow { winter } else { summer }]
            .into_iter()
            .map(move |node| Prop::new(suite, node, [0.; 3]))
            .chain(furnishing)
    }

    pub(super) fn ready(self) -> bool {
        [true, false].into_iter().all(|snow| self.parts(snow).all(|p| p.ready()))
    }

    pub(super) fn install(
        self,
        mesh: &mut TerrainMeshData,
        anchor: Vec3,
        unit: Vec3,
        doorway: Vec2,
        snow: bool,
    ) {
        for part in self.parts(snow) {
            part.install(&mut mesh.solid, anchor, unit);
        }
        if snow {
            let pot = match self {
                Self::Net => [53.213, 40.443, 42.466],
                Self::Quilt => [50.711, 47.113, 47.797],
                Self::Roost => [54.855, 46.18, 43.593],
            };
            crate::mesh::housewares::flue(mesh, anchor, unit, doorway, pot);
        }
        if self == Self::Roost {
            let shelf = anchor + Vec3::new(9.632, 14.001, -3.198) * unit;
            mesh.hatchery_swimmers.push(Specimen {
                mesh: crate::regional_mesh::residents::at_roost(unit.min_element()),
                support: Some(doorway.to_array()),
                swim: Swim {
                    mode: Mode::NightPerch,
                    center: shelf.to_array(),
                    heading: -0.188,
                    lane: [0.; 2],
                    phase: 0.342,
                    rate: 0.782,
                    bob: 0.,
                },
            });
        }
    }
}
