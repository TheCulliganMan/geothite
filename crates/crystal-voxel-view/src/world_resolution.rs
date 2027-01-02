//! Resolve the post-processed field into the native overlay before its first draw.
//! The main world always sees the real window, including for projection, cursor
//! coordinates, UI layout, captures and the camera's world-space streaming bounds.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use bevy::asset::load_internal_asset;
use bevy::camera::{CameraMainTextureUsages, CameraOutputMode, ClearColorConfig, RenderTarget};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core2d, Core2dSystems};
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::render_resource::binding_types::{sampler, texture_2d};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    CachedRenderPipelineId, FilterMode, FragmentState, PipelineCache, RenderPassDescriptor,
    RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
    TextureFormat, TextureSampleType, TextureUsages, TextureViewId, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::sync_world::RenderEntity;
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems};

use crate::{VoxelViewStatus, VoxelWorldCamera, WorldOverlayCamera};

const SHADER: Handle<Shader> = Handle::Uuid(
    bevy::asset::uuid::Uuid::from_u128(0xf127_93ba_7782_43f2_b936_f4b5_7017_82e2),
    std::marker::PhantomData,
);

#[derive(Resource, Default)]
struct Cameras {
    pair: Option<(Entity, Entity)>,
    settled: bool,
    window: bool,
}

fn extract(
    field: Extract<Query<(RenderEntity, &Camera, &RenderTarget), With<VoxelWorldCamera>>>,
    ui: Extract<Query<(RenderEntity, &Camera, &RenderTarget), With<WorldOverlayCamera>>>,
    status: Extract<Option<Res<VoxelViewStatus>>>,
    battle: Extract<Option<Res<crate::BattleViewStatus>>>,
    mut cameras: ResMut<Cameras>,
) {
    *cameras = Cameras::default();
    let Ok((ui, overlay, output)) = ui.single() else {
        return;
    };
    if battle.as_ref().is_some_and(|s| s.active) {
        cameras.window = overlay.is_active && matches!(output, RenderTarget::Window(_));
        return;
    }
    if let Ok((field, camera, target)) = field.single()
        && camera.is_active
        && overlay.is_active
        && camera.order < overlay.order
        && camera.viewport.is_none()
        && overlay.viewport.is_none()
        && matches!(overlay.clear_color, ClearColorConfig::None)
    {
        cameras.pair = Some((field, ui));
        cameras.window = matches!(target, RenderTarget::Window(_));
        cameras.settled = status.as_ref().is_some_and(|s| {
            s.active && !s.progressive && !s.terrain_pending && !s.warming_field && !s.scene_held
        });
    }
}

#[derive(Resource)]
struct Resolution {
    fixed: Option<f32>,
    adaptive: bool,
    paced: bool,
    output: UVec2,
    step: u8,
    last: Option<Instant>,
    changed: Instant,
    samples: Vec<Duration>,
}

impl Resolution {
    fn new() -> Self {
        let policy = std::env::var("CRYSTAL_WORLD_RESOLUTION").unwrap_or_default();
        let fixed = match policy.as_str() {
            "native" => Some(1.),
            _ => policy
                .parse::<f32>()
                .ok()
                .filter(|scale| (0.375..=1.).contains(scale)),
        };
        let paced = match std::env::var("CRYSTAL_3D_PACING").as_deref() {
            Ok("60") => true,
            Ok("off") => false,
            _ => cfg!(target_os = "macos"),
        };
        Self {
            fixed,
            adaptive: policy == "adaptive" || (policy.is_empty() && cfg!(target_os = "macos")),
            paced,
            output: UVec2::ZERO,
            step: 0,
            last: None,
            changed: Instant::now(),
            samples: Vec::with_capacity(90),
        }
    }

    fn extent(&mut self, size: UVec2) -> UVec2 {
        if size != self.output {
            self.output = size;
            self.step = 0;
            self.samples.clear();
            self.changed = Instant::now();
        }
        let pixels = size.x as f32 * size.y as f32;
        let ceiling = (1_024_000. / pixels).sqrt().clamp(0.375, 1.);
        let scale = self
            .fixed
            .unwrap_or(ceiling * (1. - f32::from(self.step) / 8.));
        (size.as_vec2() * scale.max(0.375))
            .round()
            .as_uvec2()
            .max(UVec2::ONE)
    }

    fn observe(&mut self, interval: Duration) {
        // A doorway, cold upload or OS pause must never trigger a resize.
        // Change at most one step per dwell period, only on sustained pressure.
        if !self.adaptive || self.changed.elapsed() < Duration::from_secs(5) {
            return;
        }
        self.samples.push(interval);
        if self.samples.len() < 90 {
            return;
        }
        self.samples.sort_unstable();
        let next = if self.samples[45] > Duration::from_micros(14_500) {
            (self.step + 1).min(2)
        } else if self.samples[81] < Duration::from_millis(10) {
            self.step.saturating_sub(1)
        } else {
            self.step
        };
        self.samples.clear();
        if next != self.step {
            self.step = next;
            self.changed = Instant::now();
        }
    }
}

#[derive(Resource)]
struct Resolve {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    vertex: VertexState,
    formats: HashMap<TextureFormat, CachedRenderPipelineId>,
    active: Option<CachedRenderPipelineId>,
    bindings: Vec<(TextureViewId, BindGroup)>,
}

pub(super) fn register(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    load_internal_asset!(app, SHADER, "world_resolve.wgsl", Shader::from_wgsl);
    app.sub_app_mut(RenderApp)
        .init_resource::<Cameras>()
        .insert_resource(Resolution::new())
        .add_systems(RenderStartup, initialize)
        .add_systems(ExtractSchedule, extract)
        .add_systems(
            Render,
            (
                resize
                    .after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::CreateViews),
                pace.after(RenderSystems::Cleanup),
            ),
        )
        .add_systems(Core2d, composite.before(Core2dSystems::Prepass));
}

fn initialize(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
) {
    commands.insert_resource(Resolve {
        layout: BindGroupLayoutDescriptor::new(
            "field_resolve",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                ),
            ),
        ),
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        vertex: fullscreen.to_vertex_state(),
        formats: HashMap::new(),
        active: None,
        bindings: Vec::new(),
    });
}

fn resize(
    cameras: Res<Cameras>,
    mut resolution: ResMut<Resolution>,
    mut resolve: ResMut<Resolve>,
    cache: Res<PipelineCache>,
    mut focus: Query<&mut crate::render_quality::TiltShift>,
    mut views: Query<(
        &mut ExtractedCamera,
        &mut ExtractedView,
        &mut CameraMainTextureUsages,
        &Msaa,
    )>,
) {
    resolve.active = None;
    let Some((field, ui)) = cameras.pair else {
        resolve.bindings.clear();
        return;
    };
    let Ok(
        [
            (mut camera, mut view, mut usage, msaa),
            (overlay, dest, dest_usage, samples),
        ],
    ) = views.get_many_mut([field, ui])
    else {
        return;
    };
    let Some(output) = camera.physical_target_size else {
        return;
    };
    if output.min_element() == 0
        || overlay.physical_target_size != Some(output)
        || camera.target != overlay.target
        || camera.target.is_none()
        || *msaa != Msaa::Off
        || *samples != Msaa::Off
        || view.target_format != dest.target_format
        || dest_usage.0.contains(TextureUsages::COPY_DST)
    {
        return;
    }
    let size = resolution.extent(output);
    if size == output {
        return;
    }
    let format = dest.target_format;
    let resolve = &mut *resolve;
    let id = *resolve.formats.entry(format).or_insert_with(|| {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("field_resolve".into()),
            layout: vec![resolve.layout.clone()],
            vertex: resolve.vertex.clone(),
            fragment: Some(FragmentState {
                shader: SHADER,
                entry_point: Some("fragment".into()),
                targets: vec![Some(format.into())],
                ..default()
            }),
            ..default()
        })
    });
    // Keep the already functional native path during asynchronous compilation.
    if cache.get_render_pipeline(id).is_none() {
        return;
    }
    // Bevy shares main textures by target, usage, format and sample count.
    // Different usage isolates the field pair without changing its output ID.
    // Both cameras and their original usage flags are extracted anew each frame.
    usage.0 |= TextureUsages::COPY_DST;
    camera.physical_target_size = Some(size);
    camera.physical_viewport_size = Some(size);
    camera.output_mode = CameraOutputMode::Skip;
    view.viewport.z = size.x;
    view.viewport.w = size.y;
    // The aperture is expressed in output pixels, and a one-texel contour
    // covers more screen area at lower resolutions. Adjust only this frame's
    // freshly extracted uniform before Bevy prepares its GPU buffer.
    if let Ok(mut lens) = focus.get_mut(field) {
        let pixel_scale = size.y as f32 / output.y as f32;
        lens.band.w *= pixel_scale;
        lens.lens.w *= pixel_scale;
    }
    resolve.active = Some(id);
}

fn composite(
    view: ViewQuery<(Entity, &ViewTarget)>,
    views: Query<&ViewTarget>,
    cameras: Res<Cameras>,
    mut resolve: ResMut<Resolve>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (entity, dest) = view.into_inner();
    let Some((field, overlay)) = cameras.pair else {
        return;
    };
    if entity != overlay {
        return;
    }
    let Some(pipeline) = resolve.active.and_then(|id| cache.get_render_pipeline(id)) else {
        return;
    };
    let Ok(source) = views.get(field) else { return };
    let color = source.main_texture_view();
    // The post-process chain can leave either half of the ping-pong pair current.
    let resolve = &mut *resolve;
    if !resolve.bindings.iter().any(|(id, _)| *id == color.id()) {
        resolve
            .bindings
            .retain(|(id, _)| *id == source.main_texture_other_view().id());
        resolve.bindings.push((
            color.id(),
            ctx.render_device().create_bind_group(
                "field_resolve",
                &cache.get_bind_group_layout(&resolve.layout),
                &BindGroupEntries::sequential((color, &resolve.sampler)),
            ),
        ));
    }
    let Some((_, group)) = resolve.bindings.iter().find(|(id, _)| *id == color.id()) else {
        return;
    };
    let diagnostics = ctx.diagnostic_recorder();
    let recorder = diagnostics.as_deref();
    let span = recorder.time_span(ctx.command_encoder(), "field_resolve");
    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("field_resolve"),
                color_attachments: &[Some(dest.get_color_attachment())],
                ..default()
            });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
    span.end(ctx.command_encoder());
}

fn pace(cameras: Res<Cameras>, mut resolution: ResMut<Resolution>) {
    if !cameras.settled && !cameras.window {
        resolution.last = None;
        resolution.samples.clear();
        return;
    }
    let now = Instant::now();
    if let Some(previous) = resolution.last {
        if cameras.settled {
            resolution.observe(now.duration_since(previous));
        } else {
            resolution.samples.clear();
        }
        if cameras.window && resolution.paced {
            let deadline = previous + Duration::from_nanos(16_666_667);
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
    }
    resolution.last = Some(Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retina_budget_and_native_override_keep_the_output_aspect() {
        let mut policy = Resolution::new();
        policy.fixed = None;
        let display = UVec2::new(2560, 1600);
        assert_eq!(policy.extent(display), UVec2::new(1280, 800));
        let small = UVec2::new(960, 600);
        assert_eq!(policy.extent(small), small);
        policy.fixed = Some(1.);
        assert_eq!(policy.extent(display), display);
    }

    #[test]
    fn a_single_stall_never_changes_the_scale_and_recovery_requires_headroom() {
        let mut policy = Resolution::new();
        policy.adaptive = true;
        policy.changed = Instant::now() - Duration::from_secs(6);
        policy.observe(Duration::from_millis(270));
        for _ in 1..90 {
            policy.observe(Duration::from_millis(12));
        }
        assert_eq!(policy.step, 0);
        for _ in 0..90 {
            policy.observe(Duration::from_millis(19));
        }
        assert_eq!(policy.step, 1);
        assert!(policy.samples.is_empty());
        for ms in [12, 9] {
            policy.changed = Instant::now() - Duration::from_secs(6);
            for _ in 0..90 {
                policy.observe(Duration::from_millis(ms));
            }
            assert_eq!(policy.step, u8::from(ms == 12));
        }
    }
}
