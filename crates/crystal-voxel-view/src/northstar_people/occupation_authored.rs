//! Blender-authored reusable occupational equipment. Exact native semantic
//! role IDs choose each asset; palette roles retain the original costume.
//! Geometry is in the shared human bind space and skin weights are attached
//! before the normal proportions fitter. No player/hero wardrobe changes.
use super::designs::{Design, Hat, Mark};
use super::surface::{CHEST, Figure, HEAD, HIPS, SHOULDERS, SPINE, pigment, shade};
use crate::model_storage;
use bevy::math::{Mat4, Vec3};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gear {
    Hardhat,
    Ranger,
    Cook,
    Angler,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Binding {
    Head,
    Shoulder,
    Chest,
    Hips,
    Soft,
}
#[derive(Clone, Copy)]
enum ColorRole {
    Fixed([f32; 4]),
    Shell,
    ShellEdge,
    Trim,
    Accent,
    Cloth,
}
struct Piece {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
    bind: Binding,
    paint: ColorRole,
    lamp: bool,
}
impl Gear {
    fn source(self) -> model_storage::Source<'static> {
        match self {
            Self::Hardhat => {
                model_storage::include_model!("models/northstar_occupations/hardhat.glb")
            }
            Self::Ranger => {
                model_storage::include_model!("models/northstar_occupations/ranger.glb")
            }
            Self::Cook => model_storage::include_model!("models/northstar_occupations/cook.glb"),
            Self::Angler => {
                model_storage::include_model!("models/northstar_occupations/angler.glb")
            }
        }
    }
}
fn model(gear: Gear) -> Option<&'static [Piece]> {
    static H: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static R: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static C: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static A: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    let cache = match gear {
        Gear::Hardhat => &H,
        Gear::Ranger => &R,
        Gear::Cook => &C,
        Gear::Angler => &A,
    };
    cache.get_or_init(|| decode(gear)).as_deref()
}
fn decode(gear: Gear) -> Option<Vec<Piece>> {
    let bytes = model_storage::decode_bytes(gear.source()).ok()?;
    let glb = gltf::Gltf::from_slice_without_validation(&bytes).ok()?;
    let blob = glb.blob.as_deref()?;
    let scene = glb.default_scene().or_else(|| glb.scenes().next())?;
    fn visit(node: gltf::Node<'_>, parent: Mat4, blob: &[u8], out: &mut Vec<Piece>) -> Option<()> {
        let matrix = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if !matrix.is_finite() || matrix.determinant().abs() < 0.00001 {
            return None;
        }
        let normal = matrix.inverse().transpose();
        if let Some(mesh) = node.mesh() {
            let name = node.name().unwrap_or("");
            let bind = if name.starts_with("HEAD") {
                Binding::Head
            } else if name.starts_with("CHEST") {
                Binding::Chest
            } else if name.starts_with("HIPS") {
                Binding::Hips
            } else if name.starts_with("SHOULDER") {
                Binding::Shoulder
            } else if name.starts_with("SOFT") {
                Binding::Soft
            } else {
                return None;
            };
            for p in mesh.primitives() {
                if p.mode() != gltf::mesh::Mode::Triangles {
                    return None;
                }
                let mat = p.material();
                let color = mat.pbr_metallic_roughness().base_color_factor();
                let paint = match mat.name().unwrap_or("") {
                    "role shell" => ColorRole::Shell,
                    "role shell edge" => ColorRole::ShellEdge,
                    "role trim" => ColorRole::Trim,
                    "role accent" => ColorRole::Accent,
                    "role cloth" => ColorRole::Cloth,
                    _ => ColorRole::Fixed(color),
                };
                let reader = p.reader(|b| (b.index() == 0).then_some(blob));
                let positions: Vec<_> = reader
                    .read_positions()?
                    .map(|p| matrix.transform_point3(Vec3::from_array(p)).to_array())
                    .collect();
                let normals: Vec<_> = reader
                    .read_normals()?
                    .map(|n| {
                        normal
                            .transform_vector3(Vec3::from_array(n))
                            .normalize_or_zero()
                            .to_array()
                    })
                    .collect();
                let mut indices: Vec<_> = reader.read_indices()?.into_u32().collect();
                if positions.len() != normals.len()
                    || indices.len() % 3 != 0
                    || indices.iter().any(|&i| i as usize >= positions.len())
                    || positions.iter().any(|&[x, y, z]| {
                        !x.is_finite()
                            || !y.is_finite()
                            || !z.is_finite()
                            || x.abs() > 1.0
                            || z.abs() > 1.1
                            || !(0.8..=4.10).contains(&y)
                    })
                    || normals.iter().any(|&n| {
                        !Vec3::from_array(n).is_finite()
                            || Vec3::from_array(n).length_squared() < 0.5
                    })
                {
                    return None;
                }
                if matrix.determinant() < 0. {
                    for tri in indices.chunks_exact_mut(3) {
                        tri.swap(1, 2);
                    }
                }
                out.push(Piece {
                    positions,
                    normals,
                    indices,
                    bind,
                    paint,
                    lamp: name.starts_with("HEAD_LAMP"),
                });
            }
        }
        for c in node.children() {
            visit(c, matrix, blob, out)?;
        }
        Some(())
    }
    let mut out = Vec::new();
    for n in scene.nodes() {
        visit(n, Mat4::IDENTITY, blob, &mut out)?;
    }
    if out.is_empty() || out.iter().map(|p| p.positions.len()).sum::<usize>() > 12000 {
        return None;
    }
    Some(out)
}
fn weights(bind: Binding, y: f32) -> ([u16; 4], [f32; 4]) {
    let rigid = match bind {
        Binding::Head => Some(HEAD),
        Binding::Chest => Some(CHEST),
        Binding::Hips => Some(HIPS),
        Binding::Shoulder => Some(SHOULDERS),
        Binding::Soft => None,
    };
    if let Some(bone) = rigid {
        return ([bone, 0, 0, 0], [1., 0., 0., 0.]);
    }
    // Same exact torso bind bands as clothes::bind; apron and harness
    // bend naturally over hips/spine/chest while the rigid props follow
    // their own anchors. No alteration to the shared actor skeleton.
    let (a, b, t) = if y < 1.718 {
        (HIPS, SPINE, ((y - 1.415) / 0.303).clamp(0., 1.))
    } else if y < 2.05 {
        (SPINE, CHEST, (y - 1.718) / 0.332)
    } else {
        (CHEST, SHOULDERS, ((y - 2.05) / 0.224).clamp(0., 1.))
    };
    ([a, b, 0, 0], [1. - t, t, 0., 0.])
}
fn append(m: &mut Figure, d: &Design, gear: Gear, shell: u32) -> bool {
    let Some(pieces) = model(gear) else {
        return false;
    };
    let start = m.positions.len();
    for piece in pieces {
        if piece.lamp && d.mark != Mark::Lamp {
            continue;
        }
        let color = match piece.paint {
            ColorRole::Fixed(color) => color,
            ColorRole::Shell => pigment(shell),
            ColorRole::ShellEdge => pigment(shade(shell, 0.77)),
            ColorRole::Trim => pigment(d.trim),
            ColorRole::Accent => pigment(d.accent),
            ColorRole::Cloth => pigment(d.top),
        };
        let base = m.positions.len() as u32;
        for (&position, &normal) in piece.positions.iter().zip(&piece.normals) {
            let mut p = position;
            // Map-carrying rangers have a fuller native outer jacket.
            // Seat the same identical equipment on its real front surface.
            if gear == Gear::Ranger && d.mark == Mark::Map && p[2] > 0.27 {
                p[2] += ((p[2] - 0.27) * 0.5).min(0.075);
            }
            let (ids, w) = weights(piece.bind, p[1]);
            m.positions.push(p);
            m.normals.push(normal);
            m.colors.push(color);
            m.joints.push(ids);
            m.weights.push(w);
        }
        m.indices.extend(piece.indices.iter().map(|i| base + *i));
    }
    m.positions.len() > start
}
/// Exact decoded native vertex order and lamp ownership, used by the
/// field-only fit to locate the same authenticated helmet in a prepared body.
/// This does not infer a face/helmet from pixel color or from a bounding box.
pub(super) fn hardhat_field_source(d: &Design) -> Option<Vec<([f32; 3], bool)>> {
    if d.hat != Hat::Hardhat || d.semantic_source() != "mn_var_miner" {
        return None;
    }
    let pieces = model(Gear::Hardhat)?;
    Some(pieces.iter().filter(|p| !p.lamp || d.mark == Mark::Lamp)
        .flat_map(|p| p.positions.iter().copied().map(move |v| (v, p.lamp))).collect())
}

pub(super) fn hardhat(m: &mut Figure, d: &Design, paint: u32) -> bool {
    d.hat == Hat::Hardhat
        && matches!(
            d.semantic_source(),
            "mn_var_miner"
                | "mn_var_tunnel_engineer"
                | "mn_var_ore_surveyor"
                | "mn_var_rockhound"
                | "mn_var_quarry_worker"
        )
        && append(m, d, Gear::Hardhat, paint)
}
pub(super) fn ranger(m: &mut Figure, d: &Design) -> bool {
    matches!(
        d.semantic_source(),
        "mn_var_field_ranger"
            | "mn_var_wildlife_ranger"
            | "mn_var_park_ranger"
            | "mn_var_backcountry_guide"
            | "mn_var_river_warden"
            | "mn_var_night_naturalist"
            | "mn_var_fire_lookout"
    ) && append(m, d, Gear::Ranger, d.accent)
}
pub(super) fn cook(m: &mut Figure, d: &Design) -> bool {
    d.semantic_source() == "mn_var_camp_cook" && append(m, d, Gear::Cook, d.accent)
}
pub(super) fn angler(m: &mut Figure, d: &Design) -> bool {
    matches!(
        d.semantic_source(),
        "mn_var_ice_angler"
            | "mn_var_ice_angler_f"
            | "mn_var_fisher_cedar"
            | "mn_var_fisher_ochre"
            | "mn_var_fisher_lake"
    ) && append(m, d, Gear::Angler, d.accent)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::northstar_people::Model;
    #[test]
    fn occupational_glb_assets_keep_native_role_palette_and_joint_bindings() {
        for (name, gear) in [
            ("mn_var_miner", Gear::Hardhat),
            ("mn_var_quarry_worker", Gear::Hardhat),
            ("mn_var_ore_surveyor", Gear::Hardhat),
            ("mn_var_tunnel_engineer", Gear::Hardhat),
            ("mn_var_field_ranger", Gear::Ranger),
            ("mn_var_park_ranger", Gear::Ranger),
            ("mn_var_camp_cook", Gear::Cook),
            ("mn_var_ice_angler", Gear::Angler),
            ("mn_var_ice_angler_f", Gear::Angler),
            ("mn_var_fisher_lake", Gear::Angler),
        ] {
            let d = Model::find(name).unwrap().design();
            let mut f = Figure::default();
            let ok = match gear {
                Gear::Hardhat => hardhat(&mut f, d, d.accent),
                Gear::Ranger => ranger(&mut f, d),
                Gear::Cook => cook(&mut f, d),
                Gear::Angler => angler(&mut f, d),
            };
            assert!(ok, "actual authored equipment {name}");
            let n = f.positions.len();
            assert!(n > 180 && n < 12000, "{name}: {n}");
            assert_eq!(f.normals.len(), n);
            assert_eq!(f.weights.len(), n);
            assert_eq!(f.joints.len(), n);
            assert!(f.indices.iter().all(|&i| (i as usize) < n));
            for (j, w) in f.joints.iter().zip(&f.weights) {
                assert!((w.iter().sum::<f32>() - 1.).abs() < 0.00001);
                assert!(j.iter().all(|&b| b <= HEAD));
                if gear == Gear::Hardhat {
                    assert_eq!(j[0], HEAD);
                }
                if gear == Gear::Angler {
                    assert_eq!(j[0], HIPS);
                }
            }
            if matches!(gear, Gear::Cook | Gear::Ranger) {
                assert!(f.weights.iter().any(|w| w[1] > 0.05 && w[1] < 0.95));
            }
            assert!(f.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                f.normals
                    .iter()
                    .all(|&n| Vec3::from_array(n).is_normalized())
            );
        }
        let miner = Model::find("mn_var_miner").unwrap().design();
        let qu = Model::find("mn_var_quarry_worker").unwrap().design();
        let mut a = Figure::default();
        let mut b = Figure::default();
        assert!(hardhat(&mut a, miner, miner.accent) && hardhat(&mut b, qu, qu.accent));
        assert!(
            a.positions.len() > b.positions.len(),
            "headlamp only belongs to authenticated lamp roles"
        );
        let hero = Model::find("mn_leader_torven").unwrap().design();
        let mut none = Figure::default();
        assert!(!hardhat(&mut none, hero, hero.accent));
        assert!(!ranger(&mut none, hero) && !cook(&mut none, hero) && !angler(&mut none, hero));
    }
}
