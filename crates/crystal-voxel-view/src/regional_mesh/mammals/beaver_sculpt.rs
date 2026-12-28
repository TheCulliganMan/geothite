//! Editable original Blender fossil-beaver family, evaluated closed parts
//! attached to the existing Northstar beaver skin and four-ink palette.
use super::super::super::{BODY, HEAD, Model};
use crate::regional_species::{BRUSH, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
use bevy::prelude::Vec3;

#[derive(serde::Deserialize)]
struct Asset {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    species: String,
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static BEAVERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/beaver-family.json"
    ))
    .expect("checked original fossil beaver family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "brush" => BRUSH,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("invalid fossil-beaver native skin joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in BEAVERS.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed beaver anatomy");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(p.pigments.iter().map(|w| {
            let w = Vec3::from_array(*w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(owner, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{owner}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}
#[cfg(test)]
#[test]
fn original_beaver_family_preserves_native_teeth_plates_paddle_and_all_skin_owners() {
    use crate::regional_mesh::Gaze;
    for species in ["castorock", "castoroar"] {
        let parts: Vec<_> = BEAVERS
            .parts
            .iter()
            .filter(|p| p.species == species)
            .collect();
        assert_eq!(parts.len(), 38);
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "separate ivory chisel incisor" && p.joint == "head")
                .count(),
            2
        );
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "overlapping fractured dorsal shield" && p.joint == "body")
                .count(),
            6
        );
        let paddle = parts
            .iter()
            .find(|p| p.name == "flattened diamond-scaled fossil paddle")
            .unwrap();
        assert_eq!(paddle.joint, "brush");
        let span = |p: &Part, axis: usize| {
            p.positions
                .iter()
                .map(|v| v[axis])
                .fold(f32::NEG_INFINITY, f32::max)
                - p.positions
                    .iter()
                    .map(|v| v[axis])
                    .fold(f32::INFINITY, f32::min)
        };
        assert!(span(paddle, 2) > 45. && span(paddle, 1) < 18. && span(paddle, 0) > 30.);
        assert!(paddle.positions.iter().all(|p| p[1] > 8.));
        for p in &parts {
            assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                p.normals
                    .iter()
                    .all(|&n| (Vec3::from_array(n).length() - 1.).abs() < 0.002)
            );
            assert!(
                p.pigments
                    .iter()
                    .all(|w| w.iter().all(|v| (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001)
            );
            assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
            let mut edges = std::collections::BTreeMap::new();
            for tri in p.indices.chunks_exact(3) {
                for i in 0..3 {
                    let (a, b) = (tri[i], tri[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                }
            }
            assert!(edges.values().all(|&n| n == 2));
        }
        let mut m = Model::new(
            [[255; 3], [189, 164, 123], [99, 82, 66], [0; 3]],
            Gaze::for_species(species),
        );
        append(&mut m, species);
        assert_eq!(m.parts.len(), parts.len());
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        for owner in [
            BODY, HEAD, BRUSH, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
        ] {
            assert!(m.owners.contains(&owner));
        }
        for p in &m.parts {
            assert!(
                m.owners[p.vertices.clone()]
                    .iter()
                    .all(|j| *j == m.owners[p.vertices.start])
            );
        }
    }
    let tooth_y = |species: &str| {
        BEAVERS
            .parts
            .iter()
            .filter(|p| p.species == species && p.name == "separate ivory chisel incisor")
            .flat_map(|p| p.positions.iter().map(|v| v[1]))
            .fold(f32::INFINITY, f32::min)
    };
    assert!(tooth_y("castoroar") < tooth_y("castorock") - 5.);
}


#[cfg(test)]
#[test]
fn castoroar_mineral_chisels_dorsal_armor_and_planted_paw_roots() {
    let parts:Vec<_>=BEAVERS.parts.iter().filter(|p|p.species=="castoroar").collect();
    let torso=parts.iter().find(|p|p.name=="continuous low fossil-beaver torso").unwrap();
    let muzzle=parts.iter().find(|p|p.name=="broad blunt chisel muzzle").unwrap();
    let skull=parts.iter().find(|p|p.name=="rounded stone skull with sloping forehead").unwrap();
    let inside=|part:&Part,v:[f32;3]| {
        let q=Vec3::from_array(v); let d=Vec3::new(0.214,0.955,0.24).normalize();
        let mut hits=0;
        for t in part.indices.chunks_exact(3) {
            let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
            let ab=b-a; let ac=c-a;
            let h=d.cross(ac); let det=ab.dot(h);
            if det.abs()<1e-6 {continue;}
            let s=q-a;let u=s.dot(h)/det;let v=d.dot(s.cross(ab))/det;let t=ac.dot(s.cross(ab))/det;
            if u>0. && v>0. && u+v<1. && t>1e-5 {hits+=1;}
        }
        hits%2==1
    };
    for tooth in parts.iter().filter(|p|p.name=="separate ivory chisel incisor") {
        assert!(tooth.positions.iter().filter(|&&v|inside(muzzle,v)||inside(skull,v)).count()>70);
        assert_eq!(tooth.positions.last().unwrap()[1],10.);
        assert!(tooth.pigments.iter().filter(|w|w[1]>0.5).count()>100);
    }
    let shields:Vec<_>=parts.iter().filter(|p|p.name=="overlapping fractured dorsal shield").collect();
    for shield in shields {
        assert!(shield.positions.iter().filter(|&&v|inside(torso,v)).count()>60);
        assert!(shield.pigments.iter().filter(|w|w[2]>0.7).count()>150);
        // Broad pale fractured planes on both exposed side faces,
        // not merely a faint dorsal groove hidden under battle lighting.
        assert!(shield.pigments.iter().filter(|w|w[0]>0.35).count()>200);
        assert!(shield.pigments.iter().filter(|w|w[1]>0.35).count()>200);
    }
    for leg in parts.iter().filter(|p|p.name=="weight-bearing forelimb"||p.name=="rounded rear haunch") {
        let paw=parts.iter().find(|p|p.joint==leg.joint&&p.name=="low broad grounded palm").unwrap();
        assert!(leg.positions.iter().filter(|&&v|inside(paw,v)).count()>20);
        assert!(leg.positions.iter().filter(|&&v|inside(torso,v)).count()>50);
        // All three angular distal toe stones remain connected to the
        // actual support palm through their complete animated owner.
        let toes: Vec<_> = parts.iter().filter(|p|p.joint==leg.joint && p.name=="separate webbed fossil digit").collect();
        assert_eq!(toes.len(),3);
        assert_eq!(paw.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min),0.);
        assert!(paw.pigments.iter().filter(|w|w[0]>0.35).count()>100);
        assert!(paw.pigments.iter().filter(|w|w[2]>0.7).count()>120);
        for toe in toes {
            assert!(toe.positions.iter().filter(|&&v|inside(paw,v)).count()>27);
        }
    }
}
