//! Atlas trees grow on existing blocked plots. The forest library owns the
//! instance transform, trunk fit, reveal group, and seasonal ground cover.
use std::collections::HashMap;
use std::sync::OnceLock;

use bevy::prelude::{Quat, Vec3};

use super::{SurfaceMeshData, atlas_art};
use crate::foliage::Tree;
use crate::minnesota::habitat::Habitat;

/// Choose only after the authored snow line has been applied. Each clear
/// habitat uses the Atlas palette, with native flowering trees, tall pines
/// and waterside species retained where they define the landscape.
pub(crate) fn pick(map: &str, area: Habitat, seed: f32, stand: f32) -> Tree {
    // The revised route art differentiates real conifer stands from
    // deciduous pockets. Keep the public town canopy choices below intact.
    let region = crate::minnesota::chunk(map).unwrap_or(map);
    if matches!(region, "MnR01" | "MnR05") && area == Habitat::Bluffs {
        return if seed > 0.61 {
            Tree::Birch
        } else if stand < -0.40 {
            Tree::AtlasOak
        } else if stand > 0.51 {
            Tree::AtlasMaple
        } else if seed < -0.45 {
            Tree::WhitePine
        } else if stand > 0.04 {
            Tree::AtlasCedar
        } else {
            Tree::AtlasSpruce
        };
    }
    if matches!(region, "MnR07" | "MnR08") && area == Habitat::Lakes {
        return if stand < -0.64 {
            Tree::Willow
        } else if seed > 0.60 {
            Tree::Birch
        } else if stand > 0.44 {
            Tree::WhitePine
        } else if stand < -0.11 {
            Tree::AtlasSpruce
        } else {
            Tree::AtlasCedar
        };
    }
    match area {
        Habitat::Town if seed > 0.39 => Tree::Crabapple,
        Habitat::Town if stand < -0.52 => Tree::AtlasOak,
        Habitat::Town if seed < -0.65 => Tree::AtlasAspen,
        Habitat::Town if stand > 0.16 => Tree::AtlasElm,
        Habitat::Town => Tree::AtlasMaple,

        Habitat::Prairie if seed < -0.58 => Tree::Oak,
        Habitat::Prairie if stand > 0.49 => Tree::Crabapple,
        Habitat::Prairie if stand > 0.15 => Tree::AtlasElm,
        Habitat::Prairie if stand < -0.22 => Tree::AtlasAspen,
        Habitat::Prairie => Tree::AtlasOak,
        Habitat::Bluffs if seed > 0.63 => Tree::Birch,
        Habitat::Bluffs if stand < -0.38 => Tree::AtlasOak,
        Habitat::Bluffs if stand > 0.25 => Tree::AtlasAspen,
        Habitat::Bluffs => Tree::AtlasMaple,

        Habitat::Bottomland if stand.abs() < 0.23 => Tree::Willow,
        Habitat::Bottomland if stand < -0.45 => Tree::AtlasMaple,
        Habitat::Bottomland if seed > 0.49 => Tree::AtlasAspen,
        Habitat::Bottomland => Tree::AtlasElm,
        Habitat::Fen if stand < -0.57 => Tree::Willow,
        Habitat::Fen | Habitat::Tamarack if stand.abs() < 0.22 => Tree::Tamarack,
        Habitat::Fen | Habitat::Tamarack if stand > 0.37 => Tree::AtlasSpruce,
        Habitat::Fen | Habitat::Tamarack => Tree::AtlasCedar,

        // Retain the compact thicket and the wind-exposed white pines on
        // the Superior trail. The harbor towns have lower planted canopies.
        Habitat::Thicket if seed.abs() < 0.24 => Tree::Spruce,
        Habitat::Thicket => Tree::AtlasSpruce,
        Habitat::Superior if matches!(map, "MnGrandMarais" | "MnDuluth") => {
            if seed > 0.67 {
                Tree::AtlasElm
            } else if stand < -0.15 {
                Tree::AtlasCedar
            } else {
                Tree::AtlasSpruce
            }
        }
        Habitat::Superior | Habitat::Granite if seed > 0.64 => Tree::WhitePine,
        Habitat::Superior | Habitat::Granite if stand < -0.16 && seed > 0. => Tree::Spruce,
        Habitat::Superior | Habitat::Granite if stand < -0.16 => Tree::AtlasCedar,
        Habitat::Superior | Habitat::Granite => Tree::AtlasSpruce,

        Habitat::Lakes if stand < -0.46 => Tree::Willow,
        Habitat::Lakes if seed > 0.5 => Tree::AtlasElm,
        Habitat::Lakes if stand > 0.13 => Tree::AtlasAspen,
        Habitat::Lakes => Tree::AtlasCedar,
        Habitat::Iron if seed > 0.27 => Tree::AtlasAspen,
        Habitat::Pine | Habitat::Iron if stand > 0.42 => Tree::Birch,
        Habitat::Pine | Habitat::Iron if seed < -0.69 => Tree::WhitePine,
        Habitat::Pine | Habitat::Iron if stand < -0.12 => Tree::AtlasSpruce,
        Habitat::Pine | Habitat::Iron => Tree::AtlasCedar,
    }
}

struct Vertex {
    position: Vec3,
    normal: Vec3,
    color: [f32; 4],
}

struct Crown {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

// Bake the cooler lower boughs and the warm new growth into each of the six
// prototypes. Use local height so a tree on a bluff keeps the same palette.
fn canopy_paint(mut pigment: [f32; 4], y: f32, evergreen: bool) -> [f32; 4] {
    let top = if evergreen { 3.42 } else { 4.13 };
    let level = ((y / top - 0.24) / 0.76).clamp(0., 1.);
    let light = level * level * (3. - 2. * level);
    for (channel, (shade, sun)) in
        pigment[..3]
            .iter_mut()
            .zip([(0.76, 1.12), (0.84, 1.08), (0.94, 1.01)])
    {
        *channel = (*channel * (shade + light * (sun - shade))).min(1.);
    }
    pigment
}

impl Crown {
    // Terrain uses padded quads. Forest prototypes use indexed triangles, so
    // discard the padding and share coincident vertices of each leaf cluster.
    // Keep the individually painted faces of the conifer whorls sharp.
    fn load(key: &str, evergreen: bool) -> Option<Self> {
        let mut faces = SurfaceMeshData::default();
        if !atlas_art::append(&mut faces, key, [0.; 3], [1.; 3], 0.) {
            return None;
        }
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices = Vec::new();
        let mut shared = HashMap::new();
        for triangle in faces.indices.chunks_exact(3) {
            // A single authored triangle occupies [a,b,c,a] in a terrain quad.
            if faces.positions[triangle[0] as usize] == faces.positions[triangle[2] as usize] {
                continue;
            }
            for &index in triangle {
                let i = index as usize;
                let position = faces.positions[i];
                let color = faces.colors[i];
                let normal = Vec3::from_array(faces.normals[i]);
                let next = vertices.len() as u32;
                // Paired triangles can share the two vertices on their
                // diagonal. Never smooth across a conifer's facet boundary.
                let facet = if evergreen {
                    normal.to_array()
                } else {
                    [0.; 3]
                };
                let key = (
                    position.map(f32::to_bits),
                    color.map(f32::to_bits),
                    facet.map(f32::to_bits),
                );
                let vertex = *shared.entry(key).or_insert(next);
                if vertex == next {
                    vertices.push(Vertex {
                        position: Vec3::from_array(position),
                        normal,
                        color,
                    });
                } else if !evergreen {
                    vertices[vertex as usize].normal += normal;
                }
                indices.push(vertex);
            }
        }
        for vertex in &mut vertices {
            vertex.normal = vertex.normal.try_normalize()?;
            vertex.color = canopy_paint(vertex.color, vertex.position.y, evergreen);
        }
        Some(Self { vertices, indices })
    }
}

/// Append one model to a shared prototype or a directly meshed canopy.
/// Missing art falls through to the native branches on the same roots.
pub(crate) fn append(
    mesh: &mut SurfaceMeshData,
    tree: Tree,
    root: Vec3,
    width: f32,
    height: f32,
    yaw: f32,
) -> bool {
    static CACHE: [OnceLock<Option<Crown>>; 6] = [const { OnceLock::new() }; 6];
    let (slot, key, evergreen) = match tree {
        Tree::AtlasSpruce => (0, "spruce", true),
        Tree::AtlasCedar => (1, "cedar", true),
        Tree::AtlasAspen => (2, "aspen", false),
        Tree::AtlasMaple => (3, "maple", false),
        Tree::AtlasElm => (4, "elm", false),
        Tree::AtlasOak => (5, "oak", false),
        _ => return false,
    };
    let Some(crown) = CACHE[slot].get_or_init(|| Crown::load(key, evergreen)) else {
        return false;
    };
    // The broadleaf trunk has a 0.01-unit buried foot. Bring this ring up
    // to the planted terrace so every vertex stays above its source ground.
    let (radius, rise, foot) = if evergreen {
        (width * 0.70, height / 3.42, 0.)
    } else {
        (width * 0.48, height / 4.14, 0.01)
    };
    let scale = Vec3::new(radius, rise, radius);
    let turn = Quat::from_rotation_y(yaw);
    let first = mesh.positions.len() as u32;
    mesh.positions.reserve(crown.vertices.len());
    mesh.normals.reserve(crown.vertices.len());
    mesh.colors.reserve(crown.vertices.len());
    mesh.uvs.reserve(crown.vertices.len());
    for vertex in &crown.vertices {
        let local = vertex.position + Vec3::Y * foot;
        mesh.positions
            .push((root + turn * (local * scale)).to_array());
        mesh.normals
            .push((turn * (vertex.normal / scale).normalize()).to_array());
        mesh.colors.push(vertex.color);
        // Tree::append supplies wind strength for the whole rooted group.
        mesh.uvs.push([0.; 2]);
    }
    mesh.indices
        .extend(crown.indices.iter().map(|&i| first + i));
    true
}

#[cfg(test)]
mod tests {
    use super::{SurfaceMeshData, Tree, Vec3, append, canopy_paint};

    #[test]
    fn crown_paint_is_bounded_and_keeps_alpha() {
        let pigment = [0.28, 0.64, 0.99, 0.73];
        for evergreen in [true, false] {
            let foot = canopy_paint(pigment, -0.01, evergreen);
            let tip = canopy_paint(pigment, 4.13, evergreen);
            assert!(foot[0] < pigment[0] && tip[0] > pigment[0]);
            assert!(tip[1] > foot[1]);
            assert!(tip.iter().all(|x| (0.0..=1.0).contains(x)));
            assert_eq!(foot[3], pigment[3]);
            assert_eq!(tip[3], pigment[3]);
        }
    }

    #[test]
    fn forest_indexing_keeps_every_atlas_triangle() {
        for (tree, count) in [
            (Tree::AtlasSpruce, 188),
            (Tree::AtlasCedar, 188),
            (Tree::AtlasAspen, 1424),
            (Tree::AtlasMaple, 1424),
            (Tree::AtlasElm, 1424),
            (Tree::AtlasOak, 1424),
        ] {
            let mut mesh = SurfaceMeshData::default();
            assert!(append(&mut mesh, tree, Vec3::ZERO, 2., 5., 0.62));
            assert_eq!(mesh.indices.len(), 3 * count, "{tree:?}");
            assert!(mesh.positions.len() < 1000, "{tree:?}");
            assert!(mesh.positions.len() < mesh.indices.len(), "{tree:?}");
            assert!(mesh.normals.iter().all(|&n| Vec3::from(n).is_normalized()));
        }
    }
}
