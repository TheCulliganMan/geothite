//! Duluth's street frontages. A door identifies the business, while the
//! matched roof, returns and sill establish its full native footprint.

use std::sync::LazyLock;

use bevy::math::{Quat, Vec3};

use super::street_model::{self, Front};
use super::{Facade, Style};
use crate::mesh::{SurfaceMeshData, housewares};
use crate::model_storage::include_model;
use crate::scenery_finish;

pub(super) mod homes;

struct Axis {
    part: &'static str,
    x: f32,
    depth: f32,
    tag: f32,
}

pub(super) struct Parcel {
    door: [i32; 2],
    // Style, width, depth and the first subtile of the sill.
    facade: (Style, usize, usize, usize),
    pub(super) front: Front,
    drive: Option<Axis>,
}

static LOTS: LazyLock<Vec<Parcel>> = LazyLock::new(|| vec![
    Parcel {
        door: [72, 41],
        facade: (Style::Harbor, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/signalworks.glb"),
            [96., 64.],
        ),
        drive: Some(Axis { part: "Scanner", x: 24., depth: 35., tag: 86_763. }),
    },
    Parcel {
        door: [48, 31],
        facade: (Style::Gym, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/icearena.glb"),
            [96., 64.],
        ),
        drive: None,
    },
    Parcel {
        door: [67, 39],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/timehouse.glb"),
            [64., 64.],
        ).heated(&[[49., 47., 53.]]),
        drive: None,
    },
    Parcel {
        door: [75, 31],
        facade: (Style::Harbor, 12, 8, 6),
        front: Front::new(
            include_model!("models/northstar_furnishings/pianohouse.glb"),
            [96., 64.],
        ).heated(&[[80., 41., 57.]]),
        drive: None,
    },
    Parcel {
        door: [113, 35],
        facade: (Style::Harbor, 12, 8, 6),
        front: Front::new(
            include_model!("models/northstar_furnishings/blueglass.glb"),
            [96., 64.],
        ).heated(&[[72., 44., 53.588], [81.795, 44., 53.588]]),
        drive: None,
    },
    Parcel {
        door: [106, 57],
        facade: (Style::Harbor, 24, 24, 4),
        front: Front::large(
            include_model!("models/northstar_furnishings/mailship.glb"),
            [192., 192.], 260_000,
        ).heated(&[[116., 137., 114.196], [138., 137., 114.196]]),
        drive: None,
    },
    Parcel {
        door: [19, 23],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/twill.glb"),
            [64., 64.],
        ).heated(&[[14., 42., 54.728]]),
        drive: None,
    },
    Parcel {
        door: [25, 23],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/litho.glb"),
            [64., 64.],
        ).heated(&[[51., 43., 66.497]]),
        drive: None,
    },
    Parcel {
        door: [18, 37],
        facade: (Style::Mill, 24, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/oreworks.glb"),
            [192., 96.],
        ).heated(&[[21., 67., 84.47], [21., 46., 75.47]]),
        drive: None,
    },
    Parcel {
        door: [13, 35],
        facade: (Style::Warehouse, 12, 12, 6),
        front: Front::new(
            include_model!("models/northstar_furnishings/orebins.glb"),
            [96., 96.],
        ),
        drive: None,
    },
    Parcel {
        door: [6, 29],
        facade: (Style::Mill, 20, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/shiftbook.glb"),
            [160., 96.],
        ).heated(&[[140., 71., 70.28]]),
        drive: None,
    },
    Parcel {
        door: [8, 65],
        facade: (Style::Mill, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/dispatch.glb"),
            [96., 64.],
        ),
        drive: None,
    },
    Parcel {
        door: [24, 43],
        facade: (Style::Mill, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/toolbench.glb"),
            [96., 64.],
        ).heated(&[[18., 43., 55.691]]),
        drive: None,
    },
    Parcel {
        door: [6, 51],
        facade: (Style::Mill, 16, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/workout.glb"),
            [128., 64.],
        ),
        drive: None,
    },
    Parcel {
        door: [19, 55],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/railflat.glb"),
            [64., 64.],
        ),
        drive: Some(Axis { part: "RailSet", x: 32., depth: 32., tag: 86_764. }),
    },
    Parcel {
        door: [3, 43],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/hillclimb.glb"),
            [64., 64.],
        ).heated(&[[14., 44., 52.697]]),
        drive: None,
    },
    Parcel {
        door: [23, 57],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/hotdish.glb"),
            [64., 64.],
        ).kitchen(&[[14., 36., 54.238]]),
        drive: None,
    },
    Parcel {
        door: [8, 9],
        facade: (Style::Harbor, 12, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/ridgelodge.glb"),
            [96., 96.],
        ).heated(&[[19., 66., 67.292]]),
        drive: None,
    },
    Parcel {
        door: [46, 9],
        facade: (Style::Harbor, 16, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/chartroom.glb"),
            [128., 96.],
        ).heated(&[[31., 67., 72.219]]),
        drive: None,
    },
    Parcel {
        door: [100, 9],
        facade: (Style::Harbor, 12, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/weatherscope.glb"),
            [96., 96.],
        ),
        drive: Some(Axis { part: "Anemometer", x: 21., depth: 53., tag: 86_765. }),
    },
    Parcel {
        door: [72, 9],
        facade: (Style::Harbor, 16, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/hillhostel.glb"),
            [128., 96.],
        ).heated(&[[15., 66., 75.996]]),
        drive: None,
    },
    Parcel {
        door: [74, 19],
        facade: (Style::Harbor, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/nightkitchen.glb"),
            [96., 64.],
        ).kitchen(&[[14., 39., 47.196], [74., 39., 56.718]]),
        drive: None,
    },
    Parcel {
        door: [19, 9],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/fogkiln.glb"),
            [64., 32.],
        ).kitchen(&[[49.542, 16.874, 52.613]]),
        drive: None,
    },
    Parcel {
        door: [53, 15],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/rhubarb.glb"),
            [64., 32.],
        ).kitchen(&[[53., 22., 47.348]]),
        drive: None,
    },
    Parcel {
        door: [30, 9],
        facade: (Style::Harbor, 12, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/echohall.glb"),
            [96., 64.],
        ),
        drive: None,
    },
    Parcel {
        door: [9, 19],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/trailpost.glb"),
            [64., 64.],
        ).heated(&[[12., 39., 52.839]]),
        drive: None,
    },
    Parcel {
        door: [41, 31],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/snowbank.glb"),
            [64., 64.],
        ).heated(&[[43., 42., 49.184]]),
        drive: None,
    },
    Parcel {
        door: [111, 9],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/eastwind.glb"),
            [64., 64.],
        ).heated(&[[13., 41., 49.293]]),
        drive: None,
    },
    Parcel {
        door: [39, 7],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/carrots.glb"),
            [64., 64.],
        ).heated(&[[10., 41., 49.332]]),
        drive: None,
    },
    Parcel {
        door: [119, 9],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/applebutter.glb"),
            [64., 64.],
        ).kitchen(&[[52., 39., 53.176]]),
        drive: None,
    },
    Parcel {
        door: [97, 83],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/beanpole.glb"),
            [64., 32.],
        ).heated(&[[49., 23., 45.714]]),
        drive: None,
    },
    Parcel {
        door: [97, 23],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/banded.glb"),
            [64., 64.],
        ).heated(&[[49., 41., 57.367]]),
        drive: None,
    },
    Parcel {
        door: [51, 49],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/crossingbell.glb"),
            [64., 32.],
        ),
        drive: None,
    },
    Parcel {
        door: [39, 51],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/lowbrass.glb"),
            [64., 64.],
        ).heated(&[[46., 41., 64.147]]),
        drive: None,
    },
    Parcel {
        door: [102, 37],
        facade: (Style::Mill, 16, 8, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/steambend.glb"),
            [128., 64.],
        ).kitchen(&[[14., 42., 55.376], [67.741, 2.797, 16.747]]),
        drive: None,
    },
    Parcel {
        door: [20, 69],
        facade: (Style::Harbor, 16, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/lastdeal.glb"),
            [128., 96.],
        ).heated(&[[108., 71., 72.425]]),
        drive: None,
    },
    Parcel {
        door: [87, 77],
        facade: (Style::Timber, 8, 8, 6),
        front: Front::new(
            include_model!("models/northstar_furnishings/soundings.glb"),
            [64., 64.],
        ).heated(&[[55., 40., 50.197]]),
        drive: None,
    },
    Parcel {
        door: [23, 81],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/slipline.glb"),
            [64., 32.],
        ),
        drive: None,
    },
    Parcel {
        door: [106, 83],
        facade: (Style::Harbor, 16, 12, 4),
        front: Front::new(
            include_model!("models/northstar_furnishings/regatta.glb"),
            [128., 96.],
        ).heated(&[[20., 71., 68.144]]),
        drive: None,
    },
    Parcel {
        door: [81, 71],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/darn.glb"),
            [64., 64.],
        ).kitchen(&[[47., 42., 54.176], [45., 2.628, 16.747]]),
        drive: None,
    },
    Parcel {
        door: [99, 77],
        facade: (Style::Timber, 8, 4, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/dunewalk.glb"),
            [64., 32.],
        ),
        drive: None,
    },
    Parcel {
        door: [117, 85],
        facade: (Style::Timber, 8, 8, 2),
        front: Front::new(
            include_model!("models/northstar_furnishings/firstlight.glb"),
            [64., 64.],
        ).heated(&[[13., 43., 50.617]]),
        drive: None,
    },
]);

pub(super) fn select(town: &str, door: [i32; 2], site: Facade) -> Option<&'static Parcel> {
    if town != "MnDuluth" || site.roof_rows != if site.height == 4 { 2 } else { 4 } {
        return None;
    }
    LOTS.iter().find(|lot| {
        lot.door == door && lot.facade == (site.style, site.width, site.height, site.door)
    })
}

impl Parcel {
    pub(super) fn install(
        &self,
        out: &mut SurfaceMeshData,
        anchor: Vec3,
        unit: Vec3,
        snow: bool,
    ) -> bool {
        let Some(parts) = self.front.parts() else {
            return false;
        };
        let clock = if self.door == [67, 39] {
            let (Some(plate), Some(wheel), Some(pinion)) =
                (parts.get("ClockmakerDial"), parts.get("MinuteWheel"), parts.get("Pinion"))
            else {
                return false;
            };
            Some((plate, wheel, pinion))
        } else {
            None
        };
        let rotor = if let Some(axis) = &self.drive {
            let Some(head) = parts.get(axis.part) else {
                return false;
            };
            Some((head, axis))
        } else {
            None
        };
        if !street_model::shell(out, parts, anchor, unit, snow, ["Street", "StreetSnow"]) {
            return false;
        }
        if let Some(cloth) = parts.get("Drape") {
            // Both households clamp their work to a dowel at 24 pixels.
            cloth.append(out, anchor, unit, Quat::IDENTITY, |p, _, ink, _| {
                let drop = (24. - p.y / unit.y) / 16.;
                (ink, [86_754., drop.clamp(0., 1.)])
            });
        }
        if let Some((plate, wheel, pinion)) = clock {
            let at = anchor + Vec3::new(24., 43.099, -6.491) * unit;
            housewares::dial(out, plate, at, unit, Quat::IDENTITY, 0., 8.351);
            // The display case has the co-op's 20 to 12 gear ratio.
            street_model::axle(out, wheel, anchor, unit, [43.5, 15.436], 86_757.);
            street_model::axle(out, pinion, anchor, unit, [52.3, 15.436], 86_749.);
        }
        if let Some((head, axis)) = rotor {
            let pivot = Vec3::new(axis.x, 0., -axis.depth) * unit;
            head.append(out, anchor, unit, Quat::IDENTITY, |p, _, base, _| {
                (base, scenery_finish::rotor(axis.tag, p - pivot))
            });
        }
        true
    }
}
