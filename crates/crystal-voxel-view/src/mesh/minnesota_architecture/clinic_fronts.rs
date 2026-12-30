//! Public recovery rooms on the Minnesota streets. The native two-course
//! locator owns admission. A town, door and exact plan select the artwork.

use bevy::math::{Quat, Vec3};
use crystal_render_api::northern_districts::Kind;

use super::street_model::{self, Front};
use crate::mesh::{GridGeometry, SurfaceMeshData, housewares};
use crate::model_storage::{Source, include_model, pieces};

struct Clinic {
    town: &'static str,
    door: [i32; 2],
    model: Front,
}

pub(super) static LEECH_LAKE: Front = Front::new(
    include_model!("models/northstar_furnishings/leechclinic.glb"),
    [64., 48.],
);

pub(super) static ROCHESTER: Front = Front::new(
    include_model!("models/northstar_furnishings/rochesterclinic.glb"),
    [64., 64.],
);

/// Additional branches occupy ordinary city blocks. Their exact drawings
/// and positions are checked by the district locator before installation.
pub(super) fn branch(kind: Kind) -> Option<&'static Front> {
    static EAST: Front = Front::new(
        include_model!("models/northstar_furnishings/eastclinic.glb"),
        [64., 64.],
    );
    static MILL: Front = Front::new(
        include_model!("models/northstar_furnishings/millclinic.glb"),
        [64., 64.],
    );
    static BREAKWATER: Front = Front::new(
        include_model!("models/northstar_furnishings/breakwaterclinic.glb"),
        [96., 64.],
    );
    match kind {
        Kind::EastAid => Some(&EAST),
        Kind::MillClinic => Some(&MILL),
        Kind::FieldClinic => Some(&BREAKWATER),
        _ => None,
    }
}

impl Front {
    /// Full artwork for both the growing and snow seasons.
    pub(super) fn clinic_ready(&self) -> bool {
        self.parts().is_some_and(|parts| {
            parts.contains_key("Clinic") && parts.contains_key("ClinicSnow")
        })
    }

    /// Place the model relative to the southwest corner of a native lot.
    pub(super) fn place_clinic(
        &self,
        out: &mut SurfaceMeshData,
        grid: &GridGeometry,
        west: f32,
        south: f32,
        snow: bool,
    ) -> bool {
        self.parts().is_some_and(|parts| {
            install(out, parts, Vec3::new(west, 0., south), housewares::unit(grid), snow, None)
        })
    }
}

static CLINICS: [Clinic; 15] = [
    Clinic::new("MnInternationalFalls", [9, 7],
        include_model!("models/northstar_furnishings/fallsclinic.glb")),
    Clinic::new("MnGrandRapids", [9, 21],
        include_model!("models/northstar_furnishings/rapidsclinic.glb")),
    Clinic::new("MnBemidji", [31, 9],
        include_model!("models/northstar_furnishings/bemidjiclinic.glb")),
    Clinic::new("MnEly", [11, 21],
        include_model!("models/northstar_furnishings/elyclinic.glb")),
    Clinic::new("MnMankato", [21, 11],
        include_model!("models/northstar_furnishings/mankatoclinic.glb")),
    Clinic::new("MnMoorhead", [17, 7],
        include_model!("models/northstar_furnishings/moorheadclinic.glb")),
    Clinic::new("MnStCloud", [7, 9],
        include_model!("models/northstar_furnishings/stcloudclinic.glb")),
    Clinic::new("MnStPaul", [13, 41],
        include_model!("models/northstar_furnishings/stpaulclinic.glb")),
    Clinic::new("MnMinneapolis", [63, 25],
        include_model!("models/northstar_furnishings/minneapolisclinic.glb")),
    Clinic::new("MnDuluth", [69, 31],
        include_model!("models/northstar_furnishings/duluthclinic.glb")),
    Clinic::new("MnGrandMarais", [15, 9],
        include_model!("models/northstar_furnishings/maraisclinic.glb")),
    Clinic::new("MnWinona", [17, 7],
        include_model!("models/northstar_furnishings/winonaclinic.glb")),
    Clinic::new("MnDetroitLakes", [33, 9],
        include_model!("models/northstar_furnishings/detroitclinic.glb")),
    Clinic::new("MnBrainerd", [9, 21],
        include_model!("models/northstar_furnishings/brainerdclinic.glb")),
    Clinic::new("MnR11C00R02", [33, 33],
        include_model!("models/northstar_furnishings/splitclinic.glb")),
];

impl Clinic {
    const fn new(town: &'static str, door: [i32; 2], source: Source<'static>) -> Self {
        Self { town, door, model: Front::new(source, [64., 64.]) }
    }
}

fn frontage(town: &str, door: [i32; 2]) -> Option<&'static pieces::Collection> {
    // Streets with a repaint table project Rochester's 90/91/94/95 to
    // the ordinary 18/19/1a/1b clinic. Both drawings use the same door.
    if (town, door) == ("MnRochester", [15, 7]) {
        return ROCHESTER.parts();
    }
    CLINICS.iter().find(|lot| (lot.town, lot.door) == (town, door))?.model.parts()
}

fn install(
    out: &mut SurfaceMeshData,
    parts: &pieces::Collection,
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
    fit: Option<street_model::LotReliefFit>,
) -> bool {
    let first=out.positions.len();
    if !street_model::shell(out, parts, anchor, unit, snow, ["Clinic", "ClinicSnow"]) {
        return false;
    }
    if let Some(fit)=fit { fit.apply(out,first,anchor,unit); }
    if let Some(flag) = parts.get("ClinicFlag") {
        housewares::pennant(out, flag, anchor, unit, Quat::IDENTITY, 26.167, 16.254);
    }
    true
}

pub(super) fn install_at(
    out: &mut SurfaceMeshData,
    town: &str,
    door: [i32; 2],
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
) -> bool {
    frontage(town, door).is_some_and(|parts| install(out, parts, anchor, unit, snow, street_model::LotReliefFit::clinic(town,door)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_clinic_relief_preimages_fit_without_moving_entry_or_roof() {
        for (town,door,outside) in [
            ("MnBemidji",[31,9],110), ("MnStCloud",[7,9],60),
            ("MnBrainerd",[9,21],4260), ("MnMankato",[21,11],36),
        ] {
            let parts=frontage(town,door).expect("native clinic lot");
            let mut body=SurfaceMeshData::default();
            housewares::place(&mut body,&parts["Clinic"],Vec3::ZERO,Vec3::ONE,Quat::IDENTITY,false);
            let original=body.clone();
            let invalid=|p:&[f32;3]| p[0]<0. || p[0]>64. || p[2]< -64. || p[2]>0.
                || (town=="MnMankato" && p[1]<0.);
            assert_eq!(original.positions.iter().filter(|p|invalid(p)).count(),outside,"{town} exact source preimage");
            let fit=street_model::LotReliefFit::clinic(town,door).unwrap();
            fit.apply(&mut body,0,Vec3::ZERO,Vec3::ONE);
            assert!(body.positions.iter().all(|p|!invalid(p)),"{town} fitted lot");
            assert_eq!(body.indices,original.indices); assert_eq!(body.colors,original.colors); assert_eq!(body.uvs,original.uvs);
            for (p,q) in original.positions.iter().zip(&body.positions) {
                assert!((q[1]-p[1]).abs()<=0.0205 && (q[0]-p[0]).abs()<0.60 && (q[2]-p[2]).abs()<0.203);
                // Keep the actual doorway/core and upper roof untouched.
                if (12. ..36.).contains(&p[0]) && p[1]>=0. && p[1]<12. { assert_eq!(p,q); }
                if town!="MnMankato" { assert_eq!(p[1],q[1]); }
            }
            assert!(street_model::LotReliefFit::clinic(town,[door[0]+2,door[1]]).is_none());
        }
    }
    #[test]
    fn moorhead_keeps_the_red_tower_and_both_cream_barrels() {
        let parts = frontage("MnMoorhead", [17, 7]).expect("Moorhead clinic");
        for snow in [false, true] {
            let mut mesh = SurfaceMeshData::default();
            assert!(install(&mut mesh, parts, Vec3::ZERO, Vec3::ONE, snow, None));
            assert!(mesh.positions.iter().all(|p| p[1] < 53.6));
            assert!(mesh.positions.iter().zip(&mesh.colors).any(|(p, k)| {
                p[0] < 32. && p[1] > 32. && k[0] > 2. * k[1]
            }));
            for center in [39.28, 54.32] {
                assert!(mesh.positions.iter().zip(&mesh.colors).any(|(p, k)| {
                    (p[0] - center).abs() < 2. && p[1] > 46. && k[1] > 0.45
                }));
            }
        }
    }

    #[test]
    fn snow_keeps_the_original_clinic_and_fits_on_its_lot() {
        for site in &CLINICS {
            let main = site.model.parts().expect("clinic artwork");
            let base = &main["Clinic"];
            let mut facade = SurfaceMeshData::default();
            housewares::place(&mut facade, base, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, false);
            assert!(!facade.positions.is_empty());
            let mut cap = SurfaceMeshData::default();
            housewares::place(&mut cap, &main["ClinicSnow"], Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, false);
            assert!(!cap.positions.is_empty(), "{} missing authored seasonal snow layer", site.town);
            if let Some(fit)=street_model::LotReliefFit::clinic(site.town,site.door) {
                fit.apply(&mut facade,0,Vec3::ZERO,Vec3::ONE);
                fit.apply(&mut cap,0,Vec3::ZERO,Vec3::ONE);
            }
            for snow in [false, true] {
                let mut mesh = SurfaceMeshData::default();
                assert!(install(&mut mesh, main, Vec3::ZERO, Vec3::ONE, snow, street_model::LotReliefFit::clinic(site.town,site.door)));
                assert!(mesh.positions.starts_with(&facade.positions));
                // The previous per-clinic shell checked snow iff requested.
                // The new actual GLB parts have an independent seasonal mesh:
                // verify this exact cap, not the occurrence of a white color.
                assert_eq!(mesh.positions[facade.positions.len()..].starts_with(&cap.positions),
                    snow, "{} actual snow cap selection", site.town);
                assert!(mesh.normals.iter().flatten().all(|v| v.is_finite()));
                if site.town == "MnMankato" {
                    assert!(mesh.positions.iter().all(|p| (0.0..51.2).contains(&p[1])));
                }
                for &[x, y, z] in &mesh.positions {
                    assert!((0.0..=64.).contains(&x) && (-64.0..=0.).contains(&z)
                        && y.is_finite(), "{}: {x} {y} {z}", site.town);
                }
            }
        }
    }
}
