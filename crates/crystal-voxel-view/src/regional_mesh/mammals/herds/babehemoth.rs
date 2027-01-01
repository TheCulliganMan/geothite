//! Original legendary blue ox model evaluated from Blender. Its immense
//! source stature, existing gait, attack clips and normal/shiny pigments
//! remain the same; the new anatomy uses the actual native joint owners.
use crate::regional_mesh::{DARK, INK, Model};
use crate::regional_species::{
    BODY, BRUSH, HEAD, JAW, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND,
};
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
static ART: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../../../models/northstar_species/babehemoth.json"
    ))
    .expect("verified original legendary Babehemoth sculpt");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "brush" => BRUSH,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown legendary ox native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model) {
    m.brush([0, 49, -51]);
    m.jaw([0, 38, 57]);
    for (side, fore, hind) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.hinge(fore, [side * 25, 53, 23]);
        m.hinge(hind, [side * 25, 53, -37]);
    }
    for p in ART.parts.iter().filter(|p| p.species == "babehemoth") {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed legendary ox native anatomy"
        );
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        let ice = p.name == "great upward crescent ivory ox horn";
        m.mesh.colors.extend(p.pigments.iter().enumerate().map(|(i, w)| {
            // The rig blends snow, cobalt and deep blue. Alternate bright
            // faces with blue edges and taper to clear ice at each tip.
            if ice {
                let tip = ((p.positions[i][1] - 86.0) / 28.0).clamp(0.0, 1.0);
                let glint = if p.normals[i][1] > 0.35 { 0.26 } else { 0.0 };
                let white = (0.21 + 0.52 * tip + glint).min(0.98);
                return [white, 1.0 - white, 0.0, 1.0];
            }
            let w = Vec3::from_array(*w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
    // Native separately moving iris and brows sit on the real sloping
    // bovine skull. Two small native nostrils stay on the heavy muzzle.
    m.eyes(HEAD, [0, 60, 64], 18, 6);
    m.pair(HEAD, INK, [7, 44, 84], [3, 2, 2]);
    for s in [-1, 1] {
        m.brow([s * 18, 67, 63], DARK, [11, 3, 6], s * 18);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use std::collections::BTreeMap;
    #[test]
    fn babehemoth_horn_and_white_yoke_roots_are_inside_real_closed_anatomy() {
        let p=&ART.parts;
        let skull=p.iter().find(|p|p.name=="long angular powerful bovine skull").unwrap();
        let neck=p.iter().find(|p|p.name=="strong sloping bovine neck and white shoulder fur").unwrap();
        let body=p.iter().find(|p|p.name=="single muscular ox barrel with snowy shoulder yoke").unwrap();
        assert!(body.positions.iter().zip(&body.pigments).any(|(v,w)|v[1]>93. && w[0]>0.8));
        // Actual closed-surface ray parity: an originally hovering horn
        // or rear fur lock cannot pass simply because two AABBs overlap.
        let inside=|part:&Part,v:[f32;3]| {
            let q=Vec3::from_array(v);
            let d=Vec3::new(0.214,0.955,0.24).normalize();
            let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let ab=b-a; let ac=c-a;
                let h=d.cross(ac); let det=ab.dot(h);
                if det.abs()<1e-6 {continue;}
                let s=q-a; let u=s.dot(h)/det;
                let v=d.dot(s.cross(ab))/det;
                let t=ac.dot(s.cross(ab))/det;
                if u>0. && v>0. && u+v<1. && t>1e-5 {hits+=1;}
            }
            hits%2==1
        };
        for horn in p.iter().filter(|p|p.name=="great upward crescent ivory ox horn") {
            assert!(horn.positions.iter().filter(|&&v|inside(skull,v)||inside(neck,v)).count()>45);
            assert_eq!(horn.positions[0][0].abs(),9.);
            assert_eq!(horn.positions.last().unwrap()[1],114.);
            let depth=horn.positions.iter().map(|v|v[2]).fold(f32::NEG_INFINITY,f32::max)
                -horn.positions.iter().map(|v|v[2]).fold(f32::INFINITY,f32::min);
            assert!(depth<23.);
        }
        for lock in p.iter().filter(|p|p.name=="layered cascading white shoulder fur lock") {
            assert!(lock.positions.iter().filter(|&&v|inside(body,v)||inside(neck,v)).count()>45);
        }
        for leg in p.iter().filter(|p|p.name=="strong rear haunch and hock") {
            let toes:Vec<_>=p.iter().filter(|p|p.joint==leg.joint&&p.name=="individual cloven white blue hoof toe").collect();
            assert_eq!(toes.len(),2);
            assert!(leg.positions.iter().filter(|&&v|toes.iter().any(|t|inside(t,v))).count()>45);
        }
    }

    #[test]
    fn original_babehemoth_horns_white_yoke_split_hooves_and_brush_native_owners() {
        let p = &ART.parts;
        assert_eq!(
            p.iter()
                .filter(|p| p.name == "great upward crescent ivory ox horn" && p.joint == "head")
                .count(),
            2
        );
        assert_eq!(
            p.iter()
                .filter(|p| p.name == "single muscular ox barrel with snowy shoulder yoke")
                .count(),
            1
        );
        assert_eq!(
            p.iter()
                .filter(|p| p.name == "individual cloven white blue hoof toe")
                .count(),
            8
        );
        assert_eq!(
            p.iter()
                .filter(|p| p.name == "white raised tail brush lock" && p.joint == "brush")
                .count(),
            3
        );
        assert!(p.iter().map(|part| part.positions.len()).sum::<usize>() <= 16_500);
        for horn in p.iter().filter(|p|p.name == "great upward crescent ivory ox horn") {
            let outer = horn.positions.iter().map(|v|v[0].abs()).fold(0.0_f32,f32::max);
            let tip = horn.positions.last().unwrap()[0].abs();
            assert!(outer-tip > 32.0, "true inward-curling ivory crescent, not a straight spike");
            assert!(horn.positions.last().unwrap()[1] > 113.0);
        }
        let yoke=p.iter().find(|p|p.name=="single muscular ox barrel with snowy shoulder yoke").unwrap();
        assert!(yoke.pigments.iter().filter(|w|w[0]>0.65).count()>350,
            "broad authentic snow-white mantle on the actual body, not isolated shoulder ornaments");
        assert_eq!(p.iter().filter(|p|p.name=="layered cascading white shoulder fur lock").count(),8);

        for part in p {
            assert_eq!(part.indices.len(), 6 * (part.positions.len() - 2));
            assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(part.pigments.iter().all(|w| {
                w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                    && w.iter().sum::<f32>() <= 1.00001
            }));
            let mut edges = BTreeMap::new();
            let mut volume = 0.;
            for t in part.indices.chunks_exact(3) {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| Vec3::from_array(part.positions[i as usize]));
                let n = (b - a).cross(c - a);
                assert!(n.length_squared() > 0.00000001, "{} degenerate", part.name);
                volume += a.dot(n);
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                }
            }
            assert!(volume > 0. && edges.values().all(|&n| n == 2));
        }
        let mut m = Model::new(
            [[255; 3], [82, 165, 255], [33, 58, 156], [0; 3]],
            Gaze::for_species("babehemoth"),
        );
        sculpt(&mut m);
        assert!(m.mesh.positions.len() <= 20_000);
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        for j in [
            BODY, HEAD, JAW, BRUSH, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
        ] {
            assert!(m.owners.contains(&j));
        }
        for part in m.parts.iter().take(p.len()) {
            assert!(
                m.owners[part.vertices.clone()]
                    .iter()
                    .all(|&j| j == m.owners[part.vertices.start])
            );
        }
        assert!(m.hinges[JAW].is_some() && m.hinges[BRUSH].is_some() && !m.eyes.is_empty());
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }
}
