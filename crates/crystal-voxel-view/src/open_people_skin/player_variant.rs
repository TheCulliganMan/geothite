//! Share one personalized, articulated model between field and battle without
//! changing the meshes or materials of other actors using the same base rig.

use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::{Assets, Handle, Image, Mesh, StandardMaterial};
use crystal_render_api::PlayerStyle;

use super::Gpu;
use crate::new_bark_actors::character_meshes::CharacterKind;
use crate::northstar_people::Model;
use crate::open_people::PersonRig;

pub(super) struct Variant {
    pub(super) kind: CharacterKind,
    style: PlayerStyle,
    gpu: Gpu,
}

pub(super) fn model(kind: CharacterKind) -> Option<Model> {
    match kind {
        CharacterKind::Northstar(model)
            if matches!(model.source(), "mn_player_m" | "mn_player_f") =>
        {
            Some(model)
        }
        // The surf rider can arrive through the ordinary trainer aliases.
        CharacterKind::Trainer => Model::find("mn_player_m"),
        CharacterKind::TrainerFemale => Model::find("mn_player_f"),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve<'a>(
    cache: &'a mut Option<Variant>,
    base: &Gpu,
    kind: CharacterKind,
    rig: &PersonRig,
    model: Model,
    style: PlayerStyle,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Handle<Image>,
    binds: &mut Assets<SkinnedMeshInverseBindposes>,
) -> &'a Gpu {
    if cache
        .as_ref()
        .is_some_and(|v| v.kind != kind || v.style != style)
    {
        *cache = None;
    }
    let variant = cache.get_or_insert_with(|| {
        let (mut mesh, bounds) = model.player_mesh(rig, style);
        let mut gpu = base.clone();
        let (details, palette) = super::SkinDetails::bind(&mut mesh, rig);
        gpu.details = details;
        gpu.mesh = meshes.add(mesh);
        gpu.bounds = bounds;
        // The regional model has its own weighted hands, head and pack.
        // Preserve the original shoe contacts. A custom eye style can have
        // different moving contours from the stock player.
        gpu.binds = if let Some(palette) = palette {
            binds.add(SkinnedMeshInverseBindposes::from(palette))
        } else {
            base.source_binds.clone()
        };
        gpu.arm_deformation = None;
        gpu.head = None;
        gpu.backpack = None;
        gpu.costume = None;
        if !matches!(kind, CharacterKind::Northstar(_)) {
            let mut material = materials
                .get(&base.material)
                .expect("uploaded trainer material")
                .clone();
            super::apply_finishes(&mut material, finishes);
            gpu.material = materials.add(material);
            let mut remote = materials
                .get(&base.remote)
                .expect("uploaded remote trainer material")
                .clone();
            super::apply_finishes(&mut remote, finishes);
            gpu.remote = materials.add(remote);
        }
        Variant { kind, style, gpu }
    });
    &variant.gpu
}
