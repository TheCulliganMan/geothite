//! Civic landmarks in the same reveal group as their building. Match the
//! real threshold in the owning map, even when this is a connected view.

mod civic;
mod industry;
mod roof;
mod shore;

use bevy::prelude::Vec3;

use self::roof::{BRASS, COPPER, LAKE, Roof, SNOW, VERMILION};
use super::SurfaceMeshData;

/// Build a ridge installation at the exact map-local threshold. The parent
/// links it to the roof and the entrance for both cutaway and terrace height.
pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    owner: &str,
    door: [i32; 2],
    ridge: [f32; 3],
    unit: f32,
) {
    let mut roof = Roof {
        mesh,
        ridge: Vec3::from_array(ridge),
        unit,
    };
    match (owner, door) {
        ("MnStPaul", [40, 11]) => roof.dome(),
        ("MnStPaul", [8, 7]) => roof.union_depot(),
        ("MnStPaul", [18, 9]) => roof.conservatory(),
        ("MnMinneapolis", [22, 9]) => roof.silos(),
        ("MnMinneapolis", [10, 21]) => roof.foundry(),
        ("MnMinneapolis", [25, 33]) => roof.semaphore(),
        ("MnMinneapolis", [25, 55]) => roof.conservatory(),
        ("MnMinneapolis", [64, 33]) => roof.switchyard(),
        ("MnMinneapolis", [54, 35]) => roof.tank(VERMILION),
        ("MnDuluth", [72, 41]) => roof.lift_bridge(),
        ("MnDuluth", [48, 31]) => roof.ice_star(),
        ("MnDuluth", [100, 9]) => roof.telescope(),
        ("MnDuluth", [18, 37]) => roof.ore_crane(),
        ("MnDuluth", [106, 83]) => roof.sailboat(VERMILION),
        ("MnGrandMarais", [15, 27]) => roof.beacon(VERMILION),
        ("MnR11C00R02", [51, 3]) => roof.beacon(BRASS),
        ("MnRainyRiverIcefields", [9, 27])
        | ("MnR12C00R00", [49, 45])
        | ("MnR17C00R00", [45, 49]) => roof.hearth(),
        ("MnWinona", [11, 5]) => roof.semaphore(),
        ("MnWinona", [18, 19]) => roof.telescope(),
        ("MnRochester", [23, 9]) => roof.fossil(),
        ("MnMankato", [10, 11]) => roof.ore_crane(),
        ("MnMoorhead", [25, 11]) => roof.windmill(),
        ("MnStCloud", [37, 5]) => roof.winged_wheel(),
        ("MnStCloud", [8, 27]) => roof.wind_sock(),
        ("MnDetroitLakes", [11, 5]) => roof.signals(),
        ("MnStaplesRailJunction", [13, 7]) => roof.semaphore(),
        ("MnGrandRapids", [21, 23]) => roof.lookout(),
        ("MnInternationalFalls", [23, 9]) => roof.survey_beacon(),
        ("MnBemidji", [10, 9]) => roof.winter_garden(),
        ("MnBrainerd", [12, 35]) => roof.sailboat(COPPER),
        ("MnLeechLake", [9, 35]) => roof.compass_rose(),
        ("MnBoundaryWaters", [43, 19]) => roof.canoe(),
        ("MnMaraisCedarApproach", [30, 9]) => roof.moth_lantern(),
        ("MnEly", [25, 13]) => roof.league_cup(),
        ("MnStateFairgrounds", [11, 17]) => roof.midway(),
        ("MnStateFairgrounds", [7, 51]) => {
            roof.windmill();
            roof.pennant(-5.8, 2.62, LAKE);
            roof.pennant(3.83, 2.62, VERMILION);
        }
        ("MnStateFairgrounds", [75, 51]) => roof.tank(SNOW),
        _ => {}
    }
}

/// Retain the existing skyline and settle powder only on the exact
/// Weather Study's exposed radial metal turntable. The optical barrel,
/// aperture, moving cradle and original clear geometry remain untouched.
pub(super) fn append_weathered(
    mesh:&mut SurfaceMeshData, owner:&str, door:[i32;2], ridge:[f32;3], unit:f32, snow:bool,
) {
    append(mesh,owner,door,ridge,unit);
    if snow && (owner,door)==("MnDuluth",[100,9]) {
        let mut roof=Roof{mesh,ridge:Vec3::from_array(ridge),unit};
        // Physical ring above the existing y=.88 top plate. The aperture
        // and telescope's own central hardware remain clear.
        roof.course(0.,[0.88,0.962],[0.93,0.962],[0.69,0.82,0.89]);
        roof.course(0.,[0.93,0.962],[0.93,0.57],SNOW);
        roof.course(0.,[0.93,0.57],[0.88,0.57],[0.69,0.82,0.89]);
    }
}

#[cfg(test)]
mod tests {
    use super::{SurfaceMeshData, append, append_weathered};

    #[test]
    fn weather_study_snow_is_an_annular_upper_plate_not_the_optics() {
        let mut clear=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();
        let ridge=[20.,40.,-30.];let unit=8.;
        append_weathered(&mut clear,"MnDuluth",[100,9],ridge,unit,false);
        append_weathered(&mut snow,"MnDuluth",[100,9],ridge,unit,true);
        let n=clear.positions.len();assert!(n>0);
        assert_eq!(&snow.positions[..n],clear.positions.as_slice());
        assert_eq!(&snow.colors[..n],clear.colors.as_slice());
        assert_eq!(snow.positions.len()-n,12*3*4);
        assert!(snow.positions[n..].iter().all(|p|{
            let r=((p[0]-ridge[0]).powi(2)+(p[2]-ridge[2]).powi(2)).sqrt()/unit;
            (0.56..0.97).contains(&r) && p[1]>=ridge[1]+0.87*unit && p[1]<=ridge[1]+0.94*unit
        }));
        assert_eq!(snow.normals[n..].iter().filter(|n|n[1]>0.99).count(),48);
        let mut unrelated=SurfaceMeshData::default();
        append_weathered(&mut unrelated,"MnDuluth",[100,10],ridge,unit,true);
        assert!(unrelated.positions.is_empty());
    }

    #[test]
    fn landmarks_belong_to_specific_doorways_and_keep_valid_faces() {
        let mut mesh = SurfaceMeshData::default();
        for (map, door) in [
            ("MnStPaul", [40, 11]),
            ("MnDuluth", [72, 41]),
            ("MnMinneapolis", [22, 9]),
            ("MnGrandMarais", [15, 27]),
            ("MnWinona", [11, 5]),
            ("MnMankato", [10, 11]),
            ("MnGrandRapids", [21, 23]),
            ("MnRainyRiverIcefields", [9, 27]),
            ("MnStateFairgrounds", [11, 17]),
        ] {
            let first = mesh.positions.len();
            append(&mut mesh, map, [door[0], door[1] + 1], [0.; 3], 8.);
            assert_eq!(mesh.positions.len(), first, "{map} landing");
            append(&mut mesh, map, door, [0.; 3], 8.);
            assert!(mesh.positions.len() > first, "{map}");
        }
        assert!(mesh.normals.iter().flatten().all(|n| n.is_finite()));
        assert!(mesh.positions.iter().all(|p| p[1] >= -11. && p[1] < 44.));
        assert_eq!(mesh.indices.len() * 2, mesh.positions.len() * 3);
        assert!(!crate::city_lights::collect(&mesh).is_empty());
    }

    #[test]
    fn installations_attach_to_the_ridge_and_stay_inside_their_roofs() {
        // Half the width of each source frontage, measured in 8px cells.
        let ridge = [224., 32., -176.];
        let unit = 8.;
        for (owner, door, half) in [
            ("MnStPaul", [8, 7], 14.),
            ("MnMinneapolis", [10, 21], 10.),
            ("MnMinneapolis", [25, 55], 8.),
            ("MnMinneapolis", [64, 33], 6.),
            ("MnMoorhead", [25, 11], 4.),
            ("MnStCloud", [8, 27], 6.),
            ("MnStCloud", [37, 5], 4.),
            ("MnWinona", [11, 5], 4.),
            ("MnWinona", [18, 19], 6.),
            ("MnRochester", [23, 9], 4.),
            ("MnDuluth", [48, 31], 6.),
            ("MnDuluth", [18, 37], 12.),
            ("MnGrandRapids", [21, 23], 6.),
            ("MnInternationalFalls", [23, 9], 4.),
            ("MnDetroitLakes", [11, 5], 4.),
            ("MnBrainerd", [12, 35], 6.),
            ("MnLeechLake", [9, 35], 4.),
            ("MnBoundaryWaters", [43, 19], 4.),
            ("MnBemidji", [10, 9], 6.),
            ("MnMaraisCedarApproach", [30, 9], 16.),
            ("MnEly", [25, 13], 8.),
            ("MnStateFairgrounds", [11, 17], 14.),
        ] {
            let mut mesh = SurfaceMeshData::default();
            append(&mut mesh, owner, door, ridge, unit);
            assert!(
                mesh.positions.iter().any(|p| p[1] < ridge[1]),
                "no footing for {owner}"
            );
            assert!(
                mesh.positions.iter().any(|p| p[1] > ridge[1] + unit),
                "no crown for {owner}"
            );
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| (p[0] - ridge[0]).abs() < half * unit
                        && (p[2] - ridge[2]).abs() < 2.1 * unit),
                "{owner} exceeds its roof"
            );
            assert!(
                mesh.normals.iter().flatten().all(|n| n.is_finite()),
                "{owner}"
            );
            assert_eq!(mesh.positions.len(), mesh.uvs.len());
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let [p, q, r] =
                    [a, b, c].map(|i| bevy::prelude::Vec3::from_array(mesh.positions[i as usize]));
                let n = bevy::prelude::Vec3::from_array(mesh.normals[a as usize]);
                assert!(
                    (q - p).cross(r - p).dot(n) > 0.,
                    "invalid face on {owner} at {p:?}"
                );
            }
        }
    }

    #[test]
    fn fair_wheel_has_twelve_level_lit_cars_and_a_hub() {
        let mut mesh = SurfaceMeshData::default();
        append(&mut mesh, "MnStateFairgrounds", [11, 17], [0.; 3], 8.);
        use super::super::minnesota_architecture::fair_wheel_motion::{CABIN, CABIN_LAMP, decode};
        let lights = crate::city_lights::collect(&mesh);
        // Fixed axle keeps its finite area light; moving cabin lamps are
        // emissive so they do not leave a static light behind as they move.
        assert_eq!(lights.len(), 1);
        assert!(lights[0].position.z > 8.);
        let mut cabins = std::collections::BTreeSet::new();
        let mut lit = std::collections::BTreeSet::new();
        for &uv in &mesh.uvs {
            if uv[0] == CABIN || uv[0] == CABIN_LAMP {
                cabins.insert(uv[1] as u32);
                assert!((decode(uv).length() - 2.21 * 8.).abs() < 0.08);
            }
            if uv[0] == CABIN_LAMP {
                lit.insert(uv[1] as u32);
            }
        }
        assert_eq!(cabins.len(), 12);
        assert_eq!(lit, cabins);
    }
}
