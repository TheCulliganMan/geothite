//! Specialize destination and arena materials in Bevy's ordinary caches.
mod battle;
mod field;
pub(crate) mod overlay;
pub(super) use battle::BattleWarmup;

use crate::{
    VoxelActorCard, VoxelMaterial, VoxelScene, VoxelViewStatus, occluder_fade, render_quality,
};
use bevy::{
    asset::AssetId,
    material::{
        MaterialProperties, OpaqueRendererMethod, RenderPhaseType,
        key::{ErasedMaterialKey, ErasedMaterialPipelineKey, ErasedMeshPipelineKey},
    },
    mesh::MeshVertexBufferLayoutRef,
    pbr::{
        LightKeyCache, MaterialPipelineSpecializer, MeshPipelineKey, PreparedMaterial,
        PrepassFragmentShader, PrepassPipelineSpecializer, PrepassVertexShader, ViewKeyCache,
        ViewKeyPrepassCache, alpha_mode_pipeline_key,
    },
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        erased_render_asset::ErasedRenderAssets,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        mesh::RenderMesh,
        render_asset::RenderAssets,
        render_resource::{AsBindGroup, SpecializedMeshPipelines},
        view::ExtractedView,
    },
};
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

#[derive(Component, Clone, ExtractComponent)]
#[extract_app(RenderApp)]
pub(super) struct WarmupView;

/// Root of the bounded staged destination whose materials can be warmed.
#[derive(Component)]
pub(super) struct HiddenDestination;

type Pair = (AssetId<Mesh>, AssetId<VoxelMaterial>, Option<(bool, bool)>);
struct FadeVariant {
    alpha: AlphaMode,
    key: ErasedMaterialKey,
}
const MAX_PENDING: usize = 4096;
const MAX_SIGNATURES: usize = 1024;
const PAIRS_PER_FRAME: usize = 64;
const PIPELINES_PER_FRAME: usize = 2;
const MAX_CARD_PAIRS: usize = 64;
const MAX_CARD_WORK: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Pass {
    Color,
    Shadow,
    CameraPrepass,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Signature {
    key: ErasedMaterialPipelineKey,
    layout: MeshVertexBufferLayoutRef,
    pass: Pass,
}
struct Work {
    signature: Signature,
    properties: Arc<MaterialProperties>,
}
#[derive(Resource, Default)]
struct Queue {
    frame: u64,
    current_filter_only: bool,
    initial_field_frames: u8,
    field_layouts: Option<[MeshVertexBufferLayoutRef; 3]>,
    field_material: Option<AssetId<VoxelMaterial>>,
    warmed_field: Option<field::ViewKeys>,
    battle: Option<battle::Inputs>,
    sky: Option<(AssetId<Mesh>, AssetId<crate::sky::SkyMaterial>)>,
    pending: VecDeque<(Pair, u64, Option<FadeVariant>)>,
    pairs: HashSet<Pair>,
    signatures: HashSet<Signature>,
    work: VecDeque<Work>,
    // Only the actual shared actor quad and genuine current masked card materials.
    card_pairs: Vec<(AssetId<Mesh>, AssetId<VoxelMaterial>)>,
    card_work: VecDeque<Work>,
}

pub(super) fn register(app: &mut App) {
    if std::env::var("CRYSTAL_DESTINATION_PIPELINES").as_deref() == Ok("off") {
        return;
    }
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    // Even synchronous backends may draw the private arena during loading.
    app.init_resource::<BattleWarmup>();
    overlay::register(app);
    app.add_plugins(ExtractComponentPlugin::<WarmupView>::default());
    app.sub_app_mut(RenderApp)
        .init_resource::<Queue>()
        .add_systems(ExtractSchedule, extract)
        .add_systems(
            Render,
            prepare
                .after(RenderSystems::Specialize)
                .before(RenderSystems::Queue),
        );
}

fn extract(
    mut queue: ResMut<Queue>,
    mut field_presented: Local<bool>,
    status: Extract<Option<Res<VoxelViewStatus>>>,
    adapter: Extract<Option<Res<bevy::render::renderer::RenderAdapterInfo>>>,
    battle: Extract<Option<Res<BattleWarmup>>>,
    domes: Extract<Query<(&Mesh3d, &MeshMaterial3d<crate::sky::SkyMaterial>)>>,
    materials: Extract<Res<Assets<VoxelMaterial>>>,
    groups: Extract<Query<&occluder_fade::OccluderGroup>>,
    roots: Extract<Query<(), With<HiddenDestination>>>,
    parents: Extract<Query<&ChildOf>>,
    scene: Extract<Option<Res<VoxelScene>>>,
    cards: Extract<Query<(&Mesh3d, &MeshMaterial3d<VoxelMaterial>), With<VoxelActorCard>>>,
    meshes: Extract<
        Query<
            (
                Entity,
                &Mesh3d,
                &MeshMaterial3d<VoxelMaterial>,
                &InheritedVisibility,
                Option<&ChildOf>,
            ),
            Or<(
                Changed<Mesh3d>,
                Changed<MeshMaterial3d<VoxelMaterial>>,
                Changed<InheritedVisibility>,
            )>,
        >,
    >,
) {
    // Bevy blocks on pipeline creation on macOS, even with async compilation
    // requested. Only spend that time during the initial field handoff. A
    // streaming rebase can reset active_frames, so remember the first handoff.
    if *field_presented && cfg!(target_os = "macos") {
        return;
    }
    let warm_field = !*field_presented && status.is_some();
    let field_active = warm_field
        && status.as_ref().is_some_and(|view| {
            view.active && !view.progressive && !view.scene_held && !view.terrain_pending
        });
    // The environment map can reach the view a frame after the first mesh.
    // Give both the initial layout and its final lighting key a render pass.
    if field_active
        && queue.initial_field_frames >= 2
        && status.as_ref().is_some_and(|view| {
            !view.warming_field && !view.models_pending && !view.profiles_pending
        })
    {
        *field_presented = true;
        // Release source handles, including any meshes that never reached the
        // device. Bevy keeps the compiled entries for the renderer's lifetime.
        if cfg!(target_os = "macos") {
            *queue = Queue::default();
        } else {
            // Async drivers can still prepare staged destinations later.
            queue.initial_field_frames = 0;
            queue.battle = None;
        }
        return;
    }
    let _trace = crate::loading_trace::span("render.pipeline_extract", || serde_json::json!({}));
    queue.frame += 1;
    queue.initial_field_frames = if field_active {
        queue.initial_field_frames.saturating_add(1)
    } else {
        0
    };
    // The production High camera uses Gaussian filtering indoors and out.
    queue.current_filter_only = status.is_some()
        && render_quality::effective(adapter.as_deref()) == render_quality::Quality::High;
    queue.battle = battle.as_deref().and_then(BattleWarmup::request);
    // The two domes share the same sphere and specialization. Their clock
    // and horizon are uniforms and need no additional shader variants.
    queue.sky = queue.battle.and_then(|_| {
        let (mesh, material) = domes.iter().next()?;
        Some((mesh.0.id(), material.0.id()))
    });
    // This small source snapshot survives GPU asset preparation delays and
    // view-key changes without scanning resident terrain or stale mesh handles.
    queue.card_pairs.clear();
    if let Some(quad) = scene.as_ref().and_then(|scene| scene.actor_quad.as_ref()) {
        for (mesh, material) in &cards {
            if queue.card_pairs.len() >= MAX_CARD_PAIRS {
                break;
            }
            if mesh.0.id() != quad.id() {
                continue;
            }
            if !materials
                .get(&material.0)
                .is_some_and(|m| actual_masked_card(&m.base))
            {
                continue;
            }
            let pair = (mesh.0.id(), material.0.id());
            if !queue.card_pairs.contains(&pair) {
                queue.card_pairs.push(pair);
            }
        }
    }
    // The first visible field also supplies the actual layouts and fade
    // recipes needed when the player walks behind buildings and trees.
    let has_destination = !roots.is_empty();
    if (!has_destination && !warm_field) || queue.pending.len() >= MAX_PENDING {
        return;
    }
    let expires = queue.frame + 600;
    let mut opaque_sources = HashSet::new();
    for (entity, mesh, material, visibility, parent) in &meshes {
        if queue.pending.len() >= MAX_PENDING {
            break;
        }
        if visibility.get() && !warm_field {
            continue;
        }
        let recipe = parent
            .and_then(|parent| groups.get(parent.parent()).ok())
            .map(occluder_fade::OccluderGroup::fade_recipe);
        if visibility.get() {
            // A single real draw per opaque material supplies the mesh layout
            // for its dry, wet and interior variants. Keep fade recipes too.
            if recipe.is_none() && (!opaque_sources.insert(material.0.id())
                || !materials.get(&material.0).is_some_and(|m|
                    m.extension.light == crate::SurfaceLight::Terrain
                    && m.base.alpha_mode == AlphaMode::Opaque)) {
                continue;
            }
        } else if !has_destination
            || !std::iter::once(entity)
                .chain(parents.iter_ancestors(entity))
                .take(32)
                .any(|ancestor| roots.contains(ancestor))
        {
            continue;
        }
        let pair = (mesh.0.id(), material.0.id(), recipe);
        if warm_field && visibility.get()
            && materials.get(&material.0).is_some_and(|m| m.extension.light == crate::SurfaceLight::Terrain)
        {
            queue.field_material = Some(material.0.id());
        }
        if queue.pairs.insert(pair) {
            let fade = recipe
                .and_then(|(coverage, depth)| {
                    materials
                        .get(&material.0)
                        .map(|source| occluder_fade::fade_material(source, coverage, depth))
                })
                .map(|mut material| {
                    // Compile the active reveal, whose nonzero opacity/body
                    // radius can select a different depth/aperture program.
                    material.extension.cutaway.fade.x = 0.5;
                    material.extension.cutaway.bottom_radius.w = 1.;
                    FadeVariant {
                        alpha: material.base.alpha_mode,
                        key: ErasedMaterialKey::new(material.bind_group_data()),
                    }
                });
            queue.pending.push_back((pair, expires, fade));
        }
    }
}

fn actual_masked_card(base: &StandardMaterial) -> bool {
    matches!(base.alpha_mode, AlphaMode::Mask(_)) && base.unlit && base.base_color_texture.is_some()
}

fn main_key(
    view: MeshPipelineKey,
    mesh: MeshPipelineKey,
    properties: &MaterialProperties,
) -> MeshPipelineKey {
    view | mesh
        | properties
            .mesh_pipeline_key_bits
            .downcast::<MeshPipelineKey>()
        | alpha_mode_pipeline_key(
            properties.alpha_mode,
            &Msaa::from_samples(view.msaa_samples()),
        )
}
fn shadow_key(
    light: MeshPipelineKey,
    mesh: MeshPipelineKey,
    properties: &MaterialProperties,
) -> MeshPipelineKey {
    let mut key = light | mesh;
    key.set(
        MeshPipelineKey::MAY_DISCARD,
        matches!(
            properties.alpha_mode,
            AlphaMode::Mask(_)
                | AlphaMode::Blend
                | AlphaMode::Premultiplied
                | AlphaMode::Add
                | AlphaMode::AlphaToCoverage
        ),
    );
    key.set(
        MeshPipelineKey::PREPASS_READS_MATERIAL,
        properties.get_shader(PrepassVertexShader).is_some()
            || properties.get_shader(PrepassFragmentShader).is_some(),
    );
    key
}

fn prepass_key(
    view: MeshPipelineKey,
    mesh: MeshPipelineKey,
    properties: &MaterialProperties,
) -> Option<MeshPipelineKey> {
    if !properties.prepass_enabled
        || properties.reads_view_transmission_texture
        || properties.render_method != OpaqueRendererMethod::Forward
        || !matches!(
            properties.alpha_mode,
            AlphaMode::Opaque | AlphaMode::Mask(_) | AlphaMode::AlphaToCoverage
        )
        || !view.intersects(
            MeshPipelineKey::DEPTH_PREPASS
                | MeshPipelineKey::NORMAL_PREPASS
                | MeshPipelineKey::MOTION_VECTOR_PREPASS,
        )
    {
        return None;
    }
    let mut key = view
        | mesh
        | alpha_mode_pipeline_key(
            properties.alpha_mode,
            &Msaa::from_samples(view.msaa_samples()),
        );
    key.set(
        MeshPipelineKey::PREPASS_READS_MATERIAL,
        properties.get_shader(PrepassVertexShader).is_some()
            || properties.get_shader(PrepassFragmentShader).is_some(),
    );
    Some(key)
}

fn variant_properties(source: &MaterialProperties, variant: FadeVariant) -> Arc<MaterialProperties> {
    Arc::new(MaterialProperties {
        alpha_mode: variant.alpha,
        material_key: variant.key,
        render_phase_type: if source.alpha_mode == variant.alpha {
            source.render_phase_type
        } else if source.reads_view_transmission_texture {
            RenderPhaseType::Transmissive
        } else if matches!(variant.alpha, AlphaMode::Mask(_)) {
            RenderPhaseType::AlphaMask
        } else {
            RenderPhaseType::Transparent
        },
        render_method: source.render_method,
        mesh_pipeline_key_bits: source.mesh_pipeline_key_bits,
        depth_bias: source.depth_bias,
        reads_view_transmission_texture: source.reads_view_transmission_texture,
        material_layout: source.material_layout.clone(),
        draw_functions: source.draw_functions.clone(),
        shaders: source.shaders.clone(),
        bindless: source.bindless,
        base_specialize: source.base_specialize,
        prepass_specialize: source.prepass_specialize,
        user_specialize: source.user_specialize,
        shadows_enabled: source.shadows_enabled,
        prepass_enabled: source.prepass_enabled,
        oit_enabled: source.oit_enabled,
    })
}

fn specialized(world: &World, signature: &Signature) -> bool {
    if signature.pass == Pass::Color {
        world.resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
            .get_pipeline(&signature.key, &signature.layout).is_some()
    } else {
        world.resource::<SpecializedMeshPipelines<PrepassPipelineSpecializer>>()
            .get_pipeline(&signature.key, &signature.layout).is_some()
    }
}

fn prepare(world: &mut World) {
    let _trace = crate::loading_trace::span("render.pipeline_prepare", || serde_json::json!({}));
    world.resource_scope(|world, mut queue: Mut<Queue>| {
        let initial_field = queue.initial_field_frames > 0;
        if !initial_field && queue.battle.is_none() && queue.pending.is_empty() && queue.work.is_empty()
            && queue.card_pairs.is_empty() && queue.card_work.is_empty()
        {
            return;
        }
        let view_entities: Vec<_> = world
            .query_filtered::<&ExtractedView, With<WarmupView>>()
            .iter(world)
            .map(|view| view.retained_view_entity)
            .collect();
        let cache = world.resource::<ViewKeyCache>();
        let current_views: HashSet<_> = view_entities.iter().filter_map(|view| cache.get(view).copied()).collect();
        if current_views.is_empty() {
            return;
        }
        let mut views = current_views.clone();
        if !queue.pending.is_empty() && !queue.current_filter_only {
            // Lower presets can switch shadow filters at an indoor doorway.
            for &view in &current_views {
                let base = view.difference(MeshPipelineKey::SHADOW_FILTER_METHOD_RESERVED_BITS);
                views.insert(base | MeshPipelineKey::SHADOW_FILTER_METHOD_HARDWARE_2X2);
                views.insert(base | MeshPipelineKey::SHADOW_FILTER_METHOD_GAUSSIAN);
            }
        }
        let prepass_cache = world.resource::<ViewKeyPrepassCache>();
        let prepasses: HashSet<_> = view_entities
            .iter()
            .filter_map(|view| prepass_cache.get(view).copied())
            .collect();
        // Directional shadow programs have no camera-position specialization.
        let current_lights: HashSet<_> = world
            .resource::<LightKeyCache>()
            .values()
            .copied()
            .collect();
        if initial_field {
            field::warm_layouts(world, &mut queue, &current_views, &current_lights, &prepasses);
            if let Some(battle) = queue.battle {
                battle.warm_stage(world, &mut queue, &current_lights);
            }
        }
        let mut lights = HashSet::new();
        // The world's directional light can disable its shadow views indoors.
        // Keep its exact Bevy key even when only local shadow lights are active.
        if !queue.pending.is_empty() {
            lights.extend(current_lights.iter().copied());
            lights.insert(
                MeshPipelineKey::DEPTH_PREPASS
                    | MeshPipelineKey::VIEW_PROJECTION_ORTHOGRAPHIC
                    | MeshPipelineKey::UNCLIPPED_DEPTH_ORTHO,
            );
        }
        // Exact actual card program only, not a hypothetical fade or an alternate
        // indoor/outdoor filter. The real actor quad is shared by the proven
        // follower and pickup cards whose cold shader previously stalled rebase.
        for index in 0..queue.card_pairs.len() {
            let pair = queue.card_pairs[index];
            if queue.card_work.len() >= MAX_CARD_WORK { break; }
            let prepared = world.resource::<RenderAssets<RenderMesh>>().get(pair.0)
                .zip(world.resource::<ErasedRenderAssets<PreparedMaterial>>().get(pair.1))
                .map(|(mesh, material)| (mesh.layout.clone(), MeshPipelineKey::from_bits_retain(mesh.key_bits.bits()),material.properties.clone()));
            let Some((layout, mesh, properties)) = prepared else { continue; };
            if !matches!(properties.alpha_mode, AlphaMode::Mask(_)) { continue; }
            let keys = current_views.iter().map(|&view|(Pass::Color,main_key(view,mesh,&properties)))
                .chain(current_lights.iter().filter(|_|properties.shadows_enabled).map(|&light|(Pass::Shadow,shadow_key(light,mesh,&properties))))
                .chain(prepasses.iter().filter_map(|&view|prepass_key(view,mesh,&properties).map(|key|(Pass::CameraPrepass,key))));
            for (pass,mesh_key) in keys {
                if queue.card_work.len() >= MAX_CARD_WORK { break; }
                let signature=Signature {layout:layout.clone(),pass,key:ErasedMaterialPipelineKey {
                    type_id:std::any::TypeId::of::<VoxelMaterial>(),mesh_key:ErasedMeshPipelineKey::new(mesh_key),material_key:properties.material_key.clone()}};
                // The already queued/ready real Bevy cache is authoritative, so
                // changing sprite textures will not repeatedly compile this key.
                if !queue.signatures.contains(&signature) && !specialized(world, &signature) {
                    queue.signatures.insert(signature.clone());
                    queue.card_work.push_back(Work { signature, properties: properties.clone() });
                }
            }
        }
        // During initial Metal loading, drain each available pair once. The
        // synchronous compiler finishes before Bevy presents this frame. Never
        // spin waiting for uploads that require a later render schedule.
        let attempts = if initial_field {
            queue.pending.len()
        } else {
            queue.pending.len().min(PAIRS_PER_FRAME)
        };
        let scan_start = std::time::Instant::now();
        for attempt in 0..attempts {
            // Keep the FIFO intact if this frame's view/light combinations
            // make a single destination expensive. Always try the front pair.
            if queue.work.len() >= MAX_SIGNATURES
                || (!initial_field && attempt > 0 && scan_start.elapsed().as_micros() >= 500)
            {
                break;
            }
            let (pair, expires, fade) = queue.pending.pop_front().unwrap();
            if expires < queue.frame {
                queue.pairs.remove(&pair);
                continue;
            }
            let prepared = world
                .resource::<RenderAssets<RenderMesh>>()
                .get(pair.0)
                .zip(
                    world
                        .resource::<ErasedRenderAssets<PreparedMaterial>>()
                        .get(pair.1),
                )
                .map(|(mesh, material)| {
                    (
                        mesh.layout.clone(),
                        MeshPipelineKey::from_bits_retain(mesh.key_bits.bits()),
                        material.properties.clone(),
                    )
                });
            let Some((layout, mesh, properties)) = prepared else {
                queue.pending.push_back((pair, expires, fade));
                continue;
            };
            queue.pairs.remove(&pair);
            let reveal = fade.map(|fade| variant_properties(&properties, fade));
            let variants = std::iter::once(properties.clone())
                .chain(reveal.iter().cloned())
                .chain(reveal.iter().flat_map(|material| reveal_variants(initial_field, material)))
                .chain(field_variants(initial_field, &properties));
            for properties in variants {
                let keys = views
                    .iter()
                    .map(|&view| (Pass::Color, main_key(view, mesh, &properties)))
                    .chain(
                        lights
                            .iter()
                            .filter(|_| properties.shadows_enabled)
                            .map(|&light| (Pass::Shadow, shadow_key(light, mesh, &properties))),
                    )
                    .chain(prepasses.iter().filter_map(|&view| {
                        prepass_key(view, mesh, &properties).map(|key| (Pass::CameraPrepass, key))
                    }));
                for (pass, mesh_key) in keys {
                    let signature = Signature {
                        layout: layout.clone(),
                        pass,
                        key: ErasedMaterialPipelineKey {
                            type_id: std::any::TypeId::of::<VoxelMaterial>(),
                            mesh_key: ErasedMeshPipelineKey::new(mesh_key),
                            material_key: properties.material_key.clone(),
                        },
                    };
                    if !queue.signatures.contains(&signature) && !specialized(world, &signature) {
                        queue.signatures.insert(signature.clone());
                        queue.work.push_back(Work {
                            signature,
                            properties: properties.clone(),
                        });
                    }
                }
            }
        }
        let budget = if initial_field {
            queue.work.len() + queue.card_work.len() + 5 * usize::from(queue.battle.is_some())
        } else {
            PIPELINES_PER_FRAME
        };
        for slot in 0..budget {
            // Share the existing two-program budget. Preserve original FIFO
            // destination order; the actual card can take one slot, remaining
            // slot stays staged, with empty-slot fallback in either direction.
            let (work,card) = if slot==0 {
                if let Some(card)=queue.card_work.pop_front(){(Some(card),true)}else{(queue.work.pop_front(),false)}
            } else if let Some(staged)=queue.work.pop_front(){(Some(staged),false)}else{(queue.card_work.pop_front(),true)};
            let (work, owner) = if let Some(work) = work {
                let owner = if card {
                    "actual_actor_card"
                } else if work.signature.key.type_id == std::any::TypeId::of::<StandardMaterial>() {
                    "field_skin"
                } else {
                    "staged_destination"
                };
                (work, owner)
            } else if let Some(work) = queue.battle.and_then(|inputs| inputs.next(world, queue.sky)) {
                (work, "battle")
            } else {
                break;
            };
            // A visible draw may have queued the exact key while speculative
            // work waited behind earlier color and shadow variants.
            if specialized(world, &work.signature) {
                continue;
            }
            let Signature { key, layout, pass } = &work.signature;
            let _trace = crate::loading_trace::span(
                "render.preload_material_pipeline",
                || serde_json::json!({"pass":format!("{pass:?}"),"frame":queue.frame,"owner":owner}),
            );
            let result = if *pass != Pass::Color {
                work.properties
                    .prepass_specialize
                    .map(|specialize| specialize(world, key, layout, &work.properties))
            } else {
                work.properties
                    .base_specialize
                    .map(|specialize| specialize(world, key.clone(), layout, &work.properties))
            };
            if result.is_some_and(|result| result.is_err()) {
                // Never retry a failed speculative specialization every frame.
                // The ordinary visible path retains Bevy's normal diagnostics.
                continue;
            }
        }
        // Bevy owns the authoritative specialization cache. Bound our duplicate
        // suppression independently across long games and live profile changes.
        if queue.signatures.len() > MAX_SIGNATURES {
            queue.signatures = queue
                .work
                .iter().chain(queue.card_work.iter())
                .map(|work| work.signature.clone())
                .collect();
        }
    });
}

// Reuse the prepared base material (including its exact texture and alpha bits).
// Only the extension specializes the field shader. No synthetic mesh or draw.
// The coastal walk encounters both plain tree fades and depth-preserving
// building fades on the same layout, with and without a water atlas.
fn reveal_variants(
    initial: bool,
    source: &MaterialProperties,
) -> impl Iterator<Item = Arc<MaterialProperties>> + '_ {
    use crate::SurfaceFamily::{Atlas, Exterior};
    let data = (initial && source.alpha_mode == AlphaMode::Blend)
        .then(|| source.material_key.to_key::<<VoxelMaterial as AsBindGroup>::Data>())
        .filter(|data| {
            data.extension.light == crate::SurfaceLight::Terrain && !data.extension.coverage_fade
        });
    [(Exterior, false), (Exterior, true), (Atlas, true)]
        .into_iter()
        .filter_map(move |(family, smooth)| {
            let mut key = data.clone()?;
            if (key.extension.family, key.extension.smooth_depth_fade) == (family, smooth) {
                return None;
            }
            key.extension.family = family;
            key.extension.smooth_depth_fade = smooth;
            Some(variant_properties(source, FadeVariant {
                alpha: AlphaMode::Blend,
                key: ErasedMaterialKey::new(key),
            }))
        })
}

fn field_variants(initial: bool, source: &MaterialProperties) -> impl Iterator<Item = Arc<MaterialProperties>> + '_ {
    use crate::SurfaceFamily::{Atlas, Dry, Exterior};
    let data = (initial && source.alpha_mode == AlphaMode::Opaque)
        .then(|| source.material_key.to_key::<<VoxelMaterial as AsBindGroup>::Data>())
        .filter(|data| data.extension.light == crate::SurfaceLight::Terrain);
    [Atlas, Dry, Exterior].into_iter().filter_map(move |family| {
        let mut data = data.clone()?;
        if family == data.extension.family {
            return None;
        }
        data.extension.family = family;
        Some(variant_properties(source, FadeVariant {
            alpha: source.alpha_mode,
            key: ErasedMaterialKey::new(data),
        }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        app::PluginsState,
        asset::load_internal_asset,
        camera::RenderTarget,
        pbr::{
            MaterialPipelineSpecializer, PrepassPipelineSpecializer,
            SpecializedMaterialPipelineCache, SpecializedPrepassMaterialPipelineCache,
            SpecializedShadowMaterialPipelineCache,
        },
        render::render_resource::{PipelineCache, SpecializedMeshPipelines, TextureFormat},
        window::{ExitCondition, WindowPlugin},
    };

    #[test]
    fn actual_card_warmup_only_accepts_texture_backed_unlit_masks() {
        let mut base = StandardMaterial {
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            base_color_texture: Some(Handle::default()),
            ..default()
        };
        assert!(actual_masked_card(&base));
        base.alpha_mode = AlphaMode::Blend;
        assert!(!actual_masked_card(&base));
        base.alpha_mode = AlphaMode::Opaque;
        assert!(!actual_masked_card(&base));
        base.alpha_mode = AlphaMode::Mask(0.5);
        base.unlit = false;
        assert!(!actual_masked_card(&base));
        base.unlit = true;
        base.base_color_texture = None;
        assert!(!actual_masked_card(&base));
    }

    #[test]
    #[ignore = "requires a native GPU; compiles production hidden material and verifies visible cache reuse"]
    fn hidden_material_compiles_before_visibility_and_visible_draw_reuses_its_pipeline() {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                // A real image render target needs no Windows event loop on a Rust test worker.
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
        );
        load_internal_asset!(
            app,
            crate::VOXEL_SURFACE_SHADER_HANDLE,
            "voxel_surface.wesl",
            Shader::from_wesl
        );
        load_internal_asset!(
            app,
            crate::GRASS_VERTEX_SHADER_HANDLE,
            "grass_vertex.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<VoxelMaterial>::default());
        register(&mut app);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while app.plugins_state() != PluginsState::Ready {
            assert!(std::time::Instant::now() < deadline);
            bevy::tasks::tick_global_task_pools_on_main_thread();
            std::thread::yield_now();
        }
        app.finish();
        app.cleanup();
        let target =
            app.world_mut()
                .resource_mut::<Assets<Image>>()
                .add(Image::new_target_texture(
                    64,
                    64,
                    TextureFormat::Rgba8UnormSrgb,
                    None,
                ));
        let camera = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                bevy::light::ShadowFilteringMethod::Gaussian,
                WarmupView,
                bevy::core_pipeline::prepass::DepthPrepass,
                bevy::core_pipeline::prepass::NormalPrepass,
                Msaa::Off,
                Camera::default(),
                bevy::render::view::Tonemapping::None,
                bevy::render::view::DebandDither::Disabled,
                bevy::camera::visibility::RenderLayers::from_layers(&[
                    0,
                    crate::VOXEL_RENDER_LAYER,
                ]),
                RenderTarget::Image(target.into()),
                Transform::from_xyz(0., 0., 5.).looking_at(Vec3::ZERO, Vec3::Y),
            ))
            .id();
        let mut source = Mesh::from(Cuboid::default());
        source.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![[0.1, 0.4, 0.2, 1.]; source.count_vertices()],
        );
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(source);
        let material = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(crate::solid_terrain_material());
        let entity = app
            .world_mut()
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::Hidden,
                HiddenDestination,
            ))
            .id();
        let mut decoy = crate::solid_terrain_material();
        decoy.extension.smooth_depth_fade = true;
        let decoy_key = ErasedMaterialKey::new(decoy.bind_group_data());
        let decoy = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(decoy);
        app.world_mut().spawn((
            Mesh3d(mesh),
            MeshMaterial3d(decoy),
            Transform::default(),
            Visibility::Hidden,
        ));
        app.world_mut().spawn((
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(2., 4., 3.).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        let main: bevy::render::sync_world::MainEntity = entity.into();
        let (signature, _indoor_id, shadow_id, prepass_id) = loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            let warm = render.resource::<Queue>();
            let ready = warm
                .signatures
                .iter()
                .filter(|s| s.pass == Pass::Color)
                .find_map(|signature| {
                    let id = render
                        .resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
                        .get_pipeline(&signature.key, &signature.layout)?;
                    render.resource::<PipelineCache>().get_render_pipeline(id)?;
                    Some((signature.clone(), id))
                });
            let shadow = warm
                .signatures
                .iter()
                .filter(|s| s.pass == Pass::Shadow)
                .find_map(|signature| {
                    let id = render
                        .resource::<SpecializedMeshPipelines<PrepassPipelineSpecializer>>()
                        .get_pipeline(&signature.key, &signature.layout)?;
                    render.resource::<PipelineCache>().get_render_pipeline(id)?;
                    Some(id)
                });
            let prepass = warm
                .signatures
                .iter()
                .filter(|s| s.pass == Pass::CameraPrepass)
                .find_map(|signature| {
                    let id = render
                        .resource::<SpecializedMeshPipelines<PrepassPipelineSpecializer>>()
                        .get_pipeline(&signature.key, &signature.layout)?;
                    render.resource::<PipelineCache>().get_render_pipeline(id)?;
                    Some(id)
                });
            if let (Some((signature, id)), Some(shadow), Some(prepass)) = (ready, shadow, prepass) {
                if warm.pending.is_empty() && warm.work.is_empty() {
                    break (signature, id, shadow, prepass);
                }
            }
            assert!(
                std::time::Instant::now() < deadline,
                "hidden production material did not compile"
            );
            std::thread::yield_now();
        };
        assert!(
            app.sub_app(RenderApp)
                .world()
                .resource::<Queue>()
                .signatures
                .iter()
                .all(|signature| signature.key.material_key != decoy_key),
            "hidden placeholder actors outside the staged destination must not compile"
        );
        assert!(
            !app.world()
                .get::<InheritedVisibility>(entity)
                .unwrap()
                .get()
        );
        assert!(
            !app.sub_app(RenderApp)
                .world()
                .resource::<SpecializedMaterialPipelineCache>()
                .values()
                .any(|cache| cache.contains_key(&main))
        );
        // The hidden destination is outside, while its live warmup view is
        // still indoors. Its first outdoor draw must reuse an already queued
        // hardware-filter pipeline, rather than compiling at the doorway.
        let mut signature = signature;
        let view = signature.key.mesh_key.downcast::<MeshPipelineKey>();
        signature.key.mesh_key = ErasedMeshPipelineKey::new(
            view.difference(MeshPipelineKey::SHADOW_FILTER_METHOD_RESERVED_BITS)
                | MeshPipelineKey::SHADOW_FILTER_METHOD_HARDWARE_2X2,
        );
        let id = app
            .sub_app(RenderApp)
            .world()
            .resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
            .get_pipeline(&signature.key, &signature.layout)
            .expect("outdoor hardware-filter shader must be warmed while indoor view is Gaussian");
        while app
            .sub_app(RenderApp)
            .world()
            .resource::<PipelineCache>()
            .get_render_pipeline(id)
            .is_none()
        {
            assert!(
                std::time::Instant::now() < deadline,
                "outdoor shader did not compile while hidden"
            );
            app.update();
            std::thread::yield_now();
        }
        app.world_mut()
            .entity_mut(camera)
            .insert(bevy::light::ShadowFilteringMethod::Hardware2x2);
        *app.world_mut().get_mut::<Visibility>(entity).unwrap() = Visibility::Visible;
        loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            let color_ready = render
                .resource::<SpecializedMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main) == Some(&id));
            let shadow_ready = render
                .resource::<SpecializedShadowMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main).is_some_and(|entry| entry.0 == shadow_id));
            let prepass_ready = render
                .resource::<SpecializedPrepassMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main).is_some_and(|entry| entry.1 == prepass_id));
            if color_ready && shadow_ready && prepass_ready {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "visible draw did not reuse warmed production pipeline"
            );
            std::thread::yield_now();
        }
        let render = app.sub_app(RenderApp).world();
        assert_eq!(
            render
                .resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
                .get_pipeline(&signature.key, &signature.layout),
            Some(id)
        );
        assert!(
            render
                .resource::<PipelineCache>()
                .get_render_pipeline(id)
                .is_some()
        );

        // A hidden authored group also warms the exact future player-reveal
        // material without registering a speculative material or drawing it.
        let original = crate::solid_terrain_material();
        let mut future = occluder_fade::fade_material(&original, true, false);
        future.extension.cutaway.fade.x = 0.5;
        future.extension.cutaway.bottom_radius.w = 1.;
        let future_key = ErasedMaterialKey::new(future.bind_group_data());
        let original = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(original);
        let surface = crate::mesh::SurfaceMeshData {
            positions: vec![[-1., -1., 0.], [1., -1., 0.], [1., 1., 0.], [-1., 1., 0.]],
            normals: vec![[0., 0., 1.]; 4],
            uvs: vec![[0.; 2]; 4],
            colors: vec![[0.1, 0.4, 0.2, 1.]; 4],
            indices: vec![0, 1, 2, 0, 2, 3],
            cutaway_ranges: vec![0..4],
            ..default()
        };
        let (_, mut prepared) = occluder_fade::prepare_grove(surface);
        occluder_fade::set_coverage_fade(&mut prepared, true);
        let root = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Hidden, HiddenDestination))
            .id();
        let leaves = app
            .world_mut()
            .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                world.resource_scope(|world, mut materials: Mut<Assets<VoxelMaterial>>| {
                    occluder_fade::spawn_groups(
                        &mut world.commands(),
                        &mut meshes,
                        &mut materials,
                        root,
                        prepared,
                        original,
                        None,
                    )
                })
            });
        app.world_mut().flush();
        assert_eq!(leaves.len(), 1);
        let leaf: bevy::render::sync_world::MainEntity = leaves[0].into();
        let future_id = loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            let ready = render
                .resource::<Queue>()
                .signatures
                .iter()
                .filter(|s| {
                    s.pass == Pass::Color
                        && s.key.material_key == future_key
                        && s.key
                            .mesh_key
                            .downcast::<MeshPipelineKey>()
                            .intersection(MeshPipelineKey::SHADOW_FILTER_METHOD_RESERVED_BITS)
                            == MeshPipelineKey::SHADOW_FILTER_METHOD_HARDWARE_2X2
                })
                .find_map(|signature| {
                    let id = render
                        .resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
                        .get_pipeline(&signature.key, &signature.layout)?;
                    render.resource::<PipelineCache>().get_render_pipeline(id)?;
                    Some(id)
                });
            if let Some(id) = ready {
                break id;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "hidden player-reveal variant did not compile"
            );
            std::thread::yield_now();
        };
        assert!(
            !app.world()
                .get::<InheritedVisibility>(leaves[0])
                .unwrap()
                .get()
        );
        let future = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(future);
        app.world_mut()
            .entity_mut(leaves[0])
            .insert(MeshMaterial3d(future));
        *app.world_mut().get_mut::<Visibility>(root).unwrap() = Visibility::Visible;
        loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            if render
                .resource::<SpecializedMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&leaf) == Some(&future_id))
            {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "player-reveal draw did not reuse its precompiled pipeline"
            );
            std::thread::yield_now();
        }
        // Actual actor quad + actual material constructor (not fabricated
        // specialization). Off-frustum pickup identity has no visible cache
        // entry yet, but its exact real color/prepass/shadow programs must be
        // ready for the current view. No alternate view variant is requested.
        use bevy::ecs::system::RunSystemOnce;
        let quad = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(crate::actor_quad_mesh());
        app.world_mut().insert_resource(VoxelScene {
            actor_quad: Some(quad.clone()),
            ..default()
        });
        let texture =
            app.world_mut()
                .resource_mut::<Assets<Image>>()
                .add(Image::new_target_texture(
                    8,
                    8,
                    TextureFormat::Rgba8UnormSrgb,
                    None,
                ));
        let actor = crystal_render_api::VisualActor {
            id: crystal_render_api::VisualActorId::Object(5),
            source_id: "poke_ball".into(),
            texture,
            center: Vec2::ZERO,
            size: Vec2::splat(16.),
            flip_x: false,
            above_priority: false,
            facing: None,
            model_palette: None,
        };
        let material = app
            .world_mut()
            .run_system_once(move |mut materials: ResMut<Assets<VoxelMaterial>>| {
                crate::actor_material(&actor, &mut crate::ActorIdCache::default(), &mut materials)
            })
            .unwrap();
        let key = ErasedMaterialKey::new(
            app.world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&material)
                .unwrap()
                .bind_group_data(),
        );
        assert!(
            app.sub_app(RenderApp)
                .world()
                .resource::<Queue>()
                .signatures
                .iter()
                .all(|s| s.key.material_key != key),
            "actual pickup mask variant must be unique before spawn"
        );
        let card = app
            .world_mut()
            .spawn((
                Mesh3d(quad),
                MeshMaterial3d(material),
                Transform::from_xyz(5000., 0., 0.),
                Visibility::Visible,
                VoxelActorCard,
            ))
            .id();
        let main: bevy::render::sync_world::MainEntity = card.into();
        let (color, prepass, shadow) = loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            let warm = render.resource::<Queue>();
            let find = |pass| {
                warm.signatures
                    .iter()
                    .filter(|s| s.pass == pass && s.key.material_key == key)
                    .find_map(|s| {
                        let id = if pass == Pass::Color {
                            render
                                .resource::<SpecializedMeshPipelines<MaterialPipelineSpecializer>>()
                                .get_pipeline(&s.key, &s.layout)?
                        } else {
                            render
                                .resource::<SpecializedMeshPipelines<PrepassPipelineSpecializer>>()
                                .get_pipeline(&s.key, &s.layout)?
                        };
                        render.resource::<PipelineCache>().get_render_pipeline(id)?;
                        Some(id)
                    })
            };
            if let (Some(c), Some(p), Some(s)) = (
                find(Pass::Color),
                find(Pass::CameraPrepass),
                find(Pass::Shadow),
            ) {
                break (c, p, s);
            }
            assert!(
                std::time::Instant::now() < deadline,
                "actual actor card programs not ready while off-frustum"
            );
            std::thread::yield_now();
        };
        let render = app.sub_app(RenderApp).world();
        assert!(
            !render
                .resource::<SpecializedMaterialPipelineCache>()
                .values()
                .any(|cache| cache.contains_key(&main))
        );
        assert!(
            render
                .resource::<Queue>()
                .signatures
                .iter()
                .filter(|s| s.pass == Pass::Color && s.key.material_key == key)
                .all(|s| s
                    .key
                    .mesh_key
                    .downcast::<MeshPipelineKey>()
                    .intersection(MeshPipelineKey::SHADOW_FILTER_METHOD_RESERVED_BITS)
                    == MeshPipelineKey::SHADOW_FILTER_METHOD_HARDWARE_2X2)
        );
        app.world_mut()
            .get_mut::<Transform>(card)
            .unwrap()
            .translation = Vec3::ZERO;
        loop {
            app.update();
            let render = app.sub_app(RenderApp).world();
            let c = render
                .resource::<SpecializedMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main) == Some(&color));
            let p = render
                .resource::<SpecializedPrepassMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main).is_some_and(|e| e.1 == prepass));
            let s = render
                .resource::<SpecializedShadowMaterialPipelineCache>()
                .values()
                .any(|cache| cache.get(&main).is_some_and(|e| e.0 == shadow));
            if c && p && s {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "visible actual card did not reuse all real warmed pipelines"
            );
            std::thread::yield_now();
        }
    }
}
