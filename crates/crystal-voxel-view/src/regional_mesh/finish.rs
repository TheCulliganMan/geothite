//! Surface response for the creature rigs. A material occupies a
//! single column in a tiny linear-data texture. Its two rows are the exposed
//! and sheltered finishes, interpolated over the existing skinned vertices.
//! The four portrait inks are independent of this chart, including shinies.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{Handle, Image, StandardMaterial};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::Model;
use crate::regional_species::{EYES, Gait};
use crate::species_rig::SpeciesRig;

#[derive(Clone, Copy)]
#[cfg_attr(not(target_arch = "wasm32"), derive(serde::Deserialize))]
enum Surface {
    Fur,
    Feather,
    Wax,
    Scale,
    Horn,
    Ore,
    Steel,
    Glass,
}

// (perceptual roughness on exposed and sheltered faces, metallic fraction).
// Column centres are sampled exactly. Adjacent primitives never share UVs.
const FINISH: [[u8; 3]; 8] = [
    [203, 247, 0],
    [166, 218, 0],
    [122, 192, 0],
    [86, 151, 0],
    [112, 183, 0],
    [135, 219, 42],
    [79, 148, 147],
    [52, 91, 0],
];

pub(crate) fn chart() -> Image {
    let mut pixels = Vec::with_capacity(FINISH.len() * 8);
    for row in 0..2 {
        for strip in FINISH {
            pixels.extend_from_slice(&[255, strip[row], strip[2], 255]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: FINISH.len() as u32,
            height: 2,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

pub(crate) fn material(chart: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        metallic_roughness_texture: Some(chart),
        metallic: 1.,
        perceptual_roughness: 1.,
        reflectance: 0.34,
        ..Default::default()
    }
}

fn coat(name: &str, gait: Gait) -> Surface {
    match name {
        "scraplow" | "plowzer" | "sludgeski" | "tugget" | "lakernaut" | "cartick"
        | "haulgeist" | "rivetqueen" | "taconib" | "pelletank" | "taconarch" => Surface::Steel,
        "cindore" | "pelletor" | "mesablast" | "agatot" | "bandrake" | "fortigard"
        | "kensigard" | "castorock" | "castoroar" => Surface::Ore,
        "snugslug" | "choirbog" | "chorip" | "leechimp" => Surface::Scale,
        "pouchid" | "slipperina" | "cyprielle" | "pasquib" | "thawbonnet" | "vernacape"
        | "riceling" | "reedraft" | "zizalith" | "crispip" | "cidermaw" | "bitterry" => Surface::Wax,
        "driftpeg" | "fencicle" | "rimeguard" | "pucklet" | "skatuff" | "goalossus" => Surface::Horn,
        _ => match gait {
            Gait::Wing => Surface::Feather,
            Gait::Swim | Gait::Slide => Surface::Scale,
            Gait::Hover => Surface::Wax,
            Gait::Hop | Gait::Bound | Gait::Step => Surface::Fur,
        },
    }
}

pub(crate) fn uses_chart(rig: &SpeciesRig) -> bool {
    let name = rig.species.name();
    crate::is_regional_species(name) && name != "kettlurk"
}

fn coordinates(surface: Surface, up: f32, height: f32) -> [f32; 2] {
    let u = (surface as usize as f32 + 0.5) / FINISH.len() as f32;
    let shelter = (0.57 - up * 0.35 - height * 0.20).clamp(0., 1.);
    [u, 0.25 + 0.50 * shelter]
}

/// Contiguous vertices of one painted object in a Minnesota studio figure.
/// Unassigned surfaces use the artist's gloss channel and the species coat.
#[cfg(not(target_arch = "wasm32"))]
#[derive(serde::Deserialize)]
pub(crate) struct StudioPart {
    /// Vertex count in the exported mesh, before smoothing the silhouette.
    pub(crate) vertices: usize,
    /// Stroke width in millionths of a standing height. Zero omits the stroke.
    pub(crate) ink: u16,
    surface: Option<Surface>,
}

/// Assign each part its own chart column before adding curved edges. Both
/// ends of a subdivided edge then carry the same material into the new point.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn studio(
    mesh: &mut crate::mesh::SurfaceMeshData,
    name: &str,
    gait: Gait,
    parts: &[StudioPart],
) {
    if name == "kettlurk" {
        // Flow and foam occupy both UV channels.
        return;
    }
    let body = coat(name, gait);
    let mut first = 0;
    for part in parts {
        let end = first + part.vertices;
        // Source gloss is constant across the artist's object.
        let surface = part.surface.unwrap_or_else(|| match mesh.uvs[first][0] {
            gloss if gloss >= 0.18 => Surface::Glass,
            gloss if gloss >= 0.11 => Surface::Scale,
            gloss if gloss >= 0.06 => Surface::Wax,
            _ => body,
        });
        for i in first..end {
            mesh.uvs[i] = coordinates(surface, mesh.normals[i][1], mesh.positions[i][1]);
        }
        first = end;
    }
}

pub(crate) fn map(model: &mut Model, name: &str, gait: Gait) {
    // Continuous water and foam already have a fitted, animated UV chart.
    if name == "kettlurk" {
        return;
    }
    let body = coat(name, gait);
    for part in &model.parts {
        // Names are emitted as joint/primitive-index by the sculptor.
        let label = part.name.split_once('/').map_or("", |(_, shape)| {
            shape.rsplit_once('-').map_or(shape, |(kind, _)| kind)
        });
        let surface = match label {
            _ if model.owners[part.vertices.start] >= EYES => Surface::Glass,
            "bezel" | "eye-white" | "iris" => Surface::Glass,
            "nose" | "lip" | "gill" | "fin" | "dorsal sail" => Surface::Scale,
            "bill" | "hoof" | "marginal scutes" | "enamel" => Surface::Horn,
            "hull" | "ski" | "snow blade" => Surface::Steel,
            "leaf" | "petal" | "bract" | "calyx" | "sepal" | "slipper" => Surface::Wax,
            "plume" | "vane" | "tail fan" => Surface::Feather,
            "coat" => Surface::Fur,
            _ => body,
        };
        for i in part.vertices.clone() {
            // Rougher under the chin and between the limbs. This is baked in
            // rest space so bending a joint never moves grain across a coat.
            model.mesh.uvs[i] =
                coordinates(surface, model.mesh.normals[i][1], model.mesh.positions[i][1]);
        }
    }
}
