//! Outfitters, stalls and department stores. Shop windows and furniture
//! use the building's door as their origin, including on connected map margins.

use bevy::math::{Quat, Vec3};

use super::street_model::{self, Front};
use super::{Facade, Style};
use crate::mesh::SurfaceMeshData;
use crate::mesh::housewares::{self, Prop};
use crate::model_storage::{Source, include_model};
use crate::scenery_finish::ATLAS_SCOPE_UV;

struct Display(&'static str, [f32; 3], f32, f32);

pub(super) struct Arcade {
    front: Front,
    goods: &'static [Display],
}

const fn outfitter(source: Source<'static>, goods: &'static [Display; 2]) -> Arcade {
    Arcade { front: Front::large(source, [96., 64.], 310_000), goods }
}

static HILL: Arcade = outfitter(
    include_model!("models/northstar_furnishings/hillgear.glb"),
    &[
        Display("storeRolls", [66.863, 5.431, -8.276], -0.114, 0.857),
        Display("storeLantern", [79.285, 5.431, -8.393], 0.163, 0.816),
    ],
);

static LAKE: Arcade = outfitter(
    include_model!("models/northstar_furnishings/lakegear.glb"),
    &[
        Display("storePack", [66.863, 5.431, -8.276], -0.114, 0.857),
        Display("storeFlasks", [79.285, 5.431, -8.393], 0.163, 0.816),
    ],
);

static DOCK: Arcade = outfitter(
    include_model!("models/northstar_furnishings/dockgoods.glb"),
    &[
        Display("storeFlasks", [66.863, 5.431, -8.276], -0.114, 0.857),
        Display("storeLantern", [79.285, 5.431, -8.393], 0.163, 0.816),
    ],
);

static POINT: Arcade = outfitter(
    include_model!("models/northstar_furnishings/pointshop.glb"),
    &[
        Display("storeLantern", [66.863, 5.431, -8.276], -0.114, 0.857),
        Display("storePack", [79.285, 5.431, -8.393], 0.163, 0.816),
    ],
);

static CAMP: Arcade = Arcade {
    front: Front::new(include_model!("models/northstar_furnishings/brainerdgear.glb"), [64., 32.]),
    goods: &[
        Display("storePack", [42.183, 5.361, -5.169], -0.127, 0.714),
        Display("storeChest", [52.581, 5.361, -5.437], 0.092, 0.714),
    ],
};

static FLOWER_MAIL: Arcade = Arcade {
    front: Front::new(include_model!("models/northstar_furnishings/gardenstand.glb"), [64., 32.]),
    goods: &[
        Display("storeFlowers", [42.183, 5.361, -5.169], -0.127, 0.714),
        Display("storePreserves", [52.581, 5.361, -5.437], 0.092, 0.714),
    ],
};

static NORTH_LOOP: Arcade = Arcade {
    front: Front::large(
        include_model!("models/northstar_furnishings/supplycoop.glb"),
        [96., 64.],
        340_000,
    ),
    goods: &[
        Display("storeChest", [16.882, 5.431, -8.523], -0.073, 0.882),
        Display("mplsBallPair", [29.226, 5.431, -8.664], 0.141, 0.886),
    ],
};

static GARDEN: Arcade = Arcade {
    front: Front::large(
        include_model!("models/northstar_furnishings/gardenshop.glb"),
        [96., 64.],
        340_000,
    ),
    goods: &[
        Display("storeFlowers", [16.882, 5.431, -8.523], -0.073, 0.882),
        Display("mplsMist", [29.226, 5.431, -8.664], 0.141, 0.886),
    ],
};

static DEPARTMENT: Arcade = Arcade {
    front: Front::large(
        include_model!("models/northstar_furnishings/department.glb"),
        [160., 224.],
        480_000,
    ),
    goods: &[
        Display("mplsBallPair", [14., 5.96, -8.675], -0.07, 0.74),
        Display("mplsMist", [23.859, 5.96, -8.438], 0.08, 0.74),
        Display("mplsCases", [39.7, 5.96, -8.5], 0.13, 0.78),
        Display("mplsCarbon", [48.836, 5.965, -8.747], -0.18, 0.74),
        Display("storeChest", [95.714, 5.96, -8.555], 0.09, 0.74),
        Display("storePack", [105.394, 5.96, -8.122], -0.11, 0.75),
        Display("storeLantern", [122., 5.96, -8.448], 0.012, 0.732),
        Display("storeRolls", [131.248, 5.96, -8.57], -0.12, 0.691),
        Display("storeFlasks", [141.367, 5.96, -8.854], 0.151, 0.751),
    ],
};

static SOUTH: Arcade = Arcade {
    front: Front::large(
        include_model!("models/northstar_furnishings/southmarket.glb"),
        [128., 96.],
        330_000,
    ),
    goods: &[
        Display("storeBread", [12.941, 5.754, -8.261], -0.06, 0.674),
        Display("storePreserves", [22.921, 5.704, -8.367], 0.04, 0.734),
        Display("storeHarvest", [37.127, 5.743, -8.195], -0.14, 0.71),
        Display("storeFlowers", [46.141, 5.726, -8.266], 0.184, 0.709),
        Display("storeFlasks", [95.625, 5.733, -8.461], -0.067, 0.734),
        Display("storePreserves", [104.973, 5.726, -8.291], -0.127, 0.72),
        Display("storeBread", [114.274, 5.728, -8.391], 0.107, 0.717),
    ],
};

pub(super) fn select(town: &str, door: [i32; 2], site: Facade) -> Option<&'static Arcade> {
    let drawing = (site.style, site.width, site.height, site.roof_rows, site.door);
    match (town, door, drawing) {
        ("MnMinneapolis", [54, 35], (Style::Mill, 20, 28, 4, 8)) => Some(&DEPARTMENT),
        ("MnMinneapolis", [62, 59], (Style::Mill, 16, 12, 4, 8)) => Some(&SOUTH),
        ("MnDuluth", [86, 9], (Style::Harbor, 12, 8, 4, 4)) => Some(&HILL),
        ("MnDuluth", [116, 21], (Style::Harbor, 12, 8, 4, 4)) => Some(&LAKE),
        ("MnDuluth", [12, 77], (Style::Harbor, 12, 8, 4, 4)) => Some(&DOCK),
        ("MnDuluth", [90, 77], (Style::Harbor, 12, 8, 4, 4)) => Some(&POINT),
        ("MnBrainerd", [51, 23], (Style::Timber, 8, 4, 2, 2)) => Some(&CAMP),
        ("MnStPaul", [17, 13], (Style::Timber, 8, 4, 2, 2)) => Some(&FLOWER_MAIL),
        ("MnMinneapolis", [9, 11], (Style::Mill, 12, 8, 4, 6)) => Some(&NORTH_LOOP),
        ("MnMinneapolis", [47, 17], (Style::Mill, 12, 8, 4, 6)) => Some(&GARDEN),
        _ => None,
    }
}

impl Arcade {
    pub(super) fn install(
        &self,
        out: &mut SurfaceMeshData,
        anchor: Vec3,
        unit: Vec3,
        snow: bool,
    ) -> bool {
        let Some(parts) = self.front.parts() else { return false };
        let goods: Option<Vec<_>> = self.goods.iter().map(|&Display(label, at, angle, scale)| {
            Some(Prop::merchandise(label, at)?.turned(angle, scale))
        }).collect();
        let Some(goods) = goods else { return false };
        if !goods.iter().all(Prop::ready)
            || !street_model::shell(out, parts, anchor, unit, snow, ["Merchant", "MerchantSnow"])
        {
            return false;
        }
        for item in goods {
            item.install(out, anchor, unit);
        }
        if let (Some(drum), Some(pinion)) = (parts.get("Drum"), parts.get("Pinion")) {
            street_model::axle(out, drum, anchor, unit, [36.187, 51.264], 86_757.);
            street_model::axle(out, pinion, anchor, unit, [13.442, 51.264], 86_749.);
        }
        if let Some(sock) = parts.get("Tailwind") {
            housewares::pennant(out, sock, anchor, unit, Quat::IDENTITY, 67.645, 22.175);
        }
        if let Some(glass) = parts.get("WaterfallGlass") {
            // Sweep the five bent glass tubes from the lip to the spill.
            // The scope material shares the reduced-motion switch with water.
            glass.append(out, anchor, unit, Quat::IDENTITY, |local, _, ink, _| {
                let p = local / unit;
                let t = (52.3 - p.y) * 0.073 + (p.x - 40.).abs() * 0.025;
                (ink, [ATLAS_SCOPE_UV[0], t])
            });
        }
        if let Some(dial) = parts.get("ArcadeDial") {
            let face = anchor + Vec3::new(148.546, 43.914, -6.189) * unit;
            housewares::dial(out, dial, face, unit, Quat::IDENTITY, 0., 7.716);
        }
        true
    }
}
