//! Town marts and their street displays. Winona has a separate atlas lot.

use bevy::math::{Quat, Vec3};

use super::street_model::{self, Front};
use super::Facade;
use crate::mesh::housewares::{self, Prop};
use crate::mesh::{GridGeometry, SurfaceMeshData, TEXTURED_SHADE, append_quad};
use crate::model_storage::{Source, include_model};

struct Market {
    town: &'static str,
    door: [i32; 2],
    stock: [&'static str; 2],
    model: Front,
}

impl Market {
    const fn new(
        town: &'static str,
        door: [i32; 2],
        stock: [&'static str; 2],
        source: Source<'static>,
    ) -> Self {
        Self { town, door, stock, model: Front::new(source, [64., 64.]) }
    }

    fn display(&self) -> Option<[Prop; 2]> {
        let [left, right] = self.stock;
        Some([
            Prop::merchandise(left, [42.183, 5.361, -5.169])?.turned(-0.127, 0.714),
            Prop::merchandise(right, [52.581, 5.361, -5.437])?.turned(0.092, 0.714),
        ])
    }
}

// Pairs come from the native shelf stock in rooms-v01/public-woodwork.json.
static MARKETS: [Market; 15] = [
    Market::new(
        "MnBemidji", [41, 19], ["storeLantern", "storePack"],
        include_model!("models/northstar_furnishings/bemidjimart.glb"),
    ),
    Market::new(
        "MnBrainerd", [19, 21], ["storeFlasks", "storeChest"],
        include_model!("models/northstar_furnishings/brainerdmart.glb"),
    ),
    Market::new(
        "MnDetroitLakes", [39, 17], ["storePack", "storeFlasks"],
        include_model!("models/northstar_furnishings/detroitmart.glb"),
    ),
    Market::new(
        "MnDuluth", [79, 39], ["storeLantern", "storeLetters"],
        include_model!("models/northstar_furnishings/duluthmart.glb"),
    ),
    Market::new(
        "MnEly", [27, 27], ["storeRolls", "storePack"],
        include_model!("models/northstar_furnishings/elymart.glb"),
    ),
    Market::new(
        "MnGrandMarais", [21, 9], ["storePreserves", "storeBread"],
        include_model!("models/northstar_furnishings/maraismart.glb"),
    ),
    Market::new(
        "MnGrandRapids", [29, 29], ["storePack", "storeLantern"],
        include_model!("models/northstar_furnishings/rapidsmart.glb"),
    ),
    Market::new(
        "MnInternationalFalls", [23, 9], ["storeRolls", "storeFlasks"],
        include_model!("models/northstar_furnishings/fallsmart.glb"),
    ),
    Market::new(
        "MnMankato", [33, 21], ["storeBread", "storeHarvest"],
        include_model!("models/northstar_furnishings/mankatomart.glb"),
    ),
    Market::new(
        "MnMinneapolis", [71, 25], ["mplsMist", "mplsBallPair"],
        include_model!("models/northstar_furnishings/minneapolismart.glb"),
    ),
    Market::new(
        "MnMoorhead", [25, 11], ["storeHarvest", "storeFlowers"],
        include_model!("models/northstar_furnishings/moorheadmart.glb"),
    ),
    Market::new(
        "MnRochester", [29, 9], ["storeFlasks", "storePreserves"],
        include_model!("models/northstar_furnishings/rochestermart.glb"),
    ),
    Market::new(
        "MnStCloud", [15, 9], ["storeLetters", "storePreserves"],
        include_model!("models/northstar_furnishings/stcloudmart.glb"),
    ),
    Market::new(
        "MnStPaul", [21, 33], ["storeChest", "storeLetters"],
        include_model!("models/northstar_furnishings/stpaulmart.glb"),
    ),
    Market::new(
        "MnStPaul", [7, 59], ["storeFlasks", "storeLetters"],
        include_model!("models/northstar_furnishings/rivershop.glb"),
    ),
];

pub(super) fn install_at(
    out: &mut SurfaceMeshData,
    town: &str,
    door: [i32; 2],
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
) -> bool {
    let Some(site) = MARKETS.iter().find(|lot| (lot.town, lot.door) == (town, door)) else {
        return false;
    };
    let (Some(parts), Some(display)) = (site.model.parts(), site.display()) else {
        return false;
    };
    let first=out.positions.len();
    if !display.iter().all(Prop::ready)
        || !street_model::shell(out, parts, anchor, unit, snow, ["Merchant", "MerchantSnow"])
    {
        return false;
    }
    if let Some(fit)=street_model::LotReliefFit::merchant(town,door,snow) { fit.apply(out,first,anchor,unit); }
    for goods in display {
        goods.install(out, anchor, unit);
    }
    if let Some(dial) = parts.get("BorderDial") {
        let face = anchor + Vec3::new(32., 45.562, -1.888) * unit;
        housewares::dial(out, dial, face, unit, Quat::IDENTITY, 0., 6.336);
    }
    if let Some(flag) = parts.get("MerchantFlag") {
        housewares::pennant(out, flag, anchor, unit, Quat::IDENTITY, 46.331, 16.254);
    }
    if let Some(sails) = parts.get("Sails") {
        // The four sails share a journal. Only the vector in the plane
        // of the wheel rotates, including for the prepass and motion vectors.
        street_model::axle(out, sails, anchor, unit, [32., 64.], 86_756.);
    }
    true
}

/// Grand Marais carries its original emblem and storefront miniature on
/// two enamel panels. The ironwork and paint share the lane clearance.
pub(super) fn paint_gate(
    out: &mut SurfaceMeshData,
    grid: &GridGeometry,
    site: Facade,
    anchor: Vec3,
    unit: Vec3,
) {
    for ([x, y, w, h], low, high) in [
        ([site.door, 2, 2, 2], 19.442, 27.682),
        ([0, 4, site.width, 4], 14.781, 17.857),
    ] {
        let (u0, _, v0, _) = grid.uv(site.left + x, site.top + y);
        let (_, u1, _, v1) = grid.uv(site.left + x + w - 1, site.top + y + h - 1);
        let point = |x, y| (anchor + Vec3::new(x, y, -0.671) * unit).to_array();
        append_quad(
            out,
            [point(52.261, low), point(60.501, low), point(60.501, high), point(52.261, high)],
            Vec3::Z.to_array(),
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            TEXTURED_SHADE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_merchant_foundation_and_snow_edges_fit_without_moving_street_stock() {
        for (town,door,snow,part,outside) in [
            ("MnMankato",[33,21],false,"Merchant",36),
            ("MnMoorhead",[25,11],true,"MerchantSnow",68),
        ] {
            let site=MARKETS.iter().find(|s|s.town==town&&s.door==door).unwrap();
            let parts=site.model.parts().expect("native merchant lot");
            let mut mesh=SurfaceMeshData::default();
            housewares::place(&mut mesh,&parts[part],Vec3::ZERO,Vec3::ONE,Quat::IDENTITY,false);
            let original=mesh.clone();
            let invalid=|p:&[f32;3]| p[0]<0. || p[0]>64. || p[2]< -64. || p[2]>0. || (town=="MnMankato"&&p[1]<0.);
            assert_eq!(original.positions.iter().filter(|p|invalid(p)).count(),outside);
            let fit=street_model::LotReliefFit::merchant(town,door,snow).unwrap();
            fit.apply(&mut mesh,0,Vec3::ZERO,Vec3::ONE);
            assert!(mesh.positions.iter().all(|p|!invalid(p)));
            assert_eq!(mesh.indices,original.indices);assert_eq!(mesh.colors,original.colors);assert_eq!(mesh.uvs,original.uvs);
            for (p,q) in original.positions.iter().zip(&mesh.positions) {
                assert_eq!(p[2],q[2]);assert!((q[0]-p[0]).abs()<0.281 && (q[1]-p[1]).abs()<0.0205);
                if town=="MnMoorhead" {assert_eq!(p[1],q[1]);}
                if town=="MnMankato" {assert_eq!(p[0],q[0]); if p[1]>=0.{assert_eq!(p,q);} }
            }
            assert!(street_model::LotReliefFit::merchant(town,[door[0]+2,door[1]],snow).is_none());
        }
        assert!(street_model::LotReliefFit::merchant("MnMoorhead",[25,11],false).is_none());
    }
    #[test]
    fn merchants_keep_both_seasons_on_the_matched_lot() {
        for market in &MARKETS {
            for snow in [false, true] {
                let mut out = SurfaceMeshData::default();
                assert!(install_at(
                    &mut out, market.town, market.door, Vec3::ZERO, Vec3::ONE, snow,
                ), "{}", market.town);
                assert!(out.normals.iter().flatten().all(|n| n.is_finite()));
                for &[x, y, z] in &out.positions {
                    assert!(
                        (0.0..=64.).contains(&x) && (-64.0..=0.).contains(&z) && y.is_finite(),
                        "{}: {x}, {y}, {z}", market.town,
                    );
                    if market.town == "MnMankato" {
                        assert!((0.0..48.).contains(&y));
                    }
                }
                match market.town {
                    "MnMoorhead" => assert!(out.uvs.iter().any(|p| p[0] == 86_756.)),
                    "MnDetroitLakes" => assert!(out.uvs.iter().any(|p| p[0] == 86_742.)),
                    "MnInternationalFalls" => assert!(out.uvs.iter().any(|p| {
                        (p[0] - 86_800.).abs() <= 16. && (p[1] - 85_600.).abs() <= 16.
                    })),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn a_door_alone_does_not_claim_a_storefront() {
        for (town, door) in [("MnMankato", [21, 11]), ("MnRochester", [33, 21])] {
            let mut out = SurfaceMeshData::default();
            assert!(!install_at(&mut out, town, door, Vec3::ZERO, Vec3::ONE, false));
            assert!(out.positions.is_empty());
        }
    }
}
