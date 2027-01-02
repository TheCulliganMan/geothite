//! A tilted focal plane and silhouette ink on the world camera before tonemapping.
use bevy::{
    asset::load_internal_asset,
    core_pipeline::{FullscreenShader, schedule::Core3d, tonemapping::tonemapping},
    post_process::bloom::bloom,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderAdapterInfo, RenderContext, RenderDevice, ViewQuery},
        settings::Backends,
        view::{ViewDepthStencilTexture, ViewTarget},
    },
};
use std::collections::HashMap;

const SHADER: Handle<Shader> = Handle::Uuid(
    bevy::asset::uuid::Uuid::from_u128(0x9f26_15d2_114c_4b83_a25d_8514_1f0c_780a),
    std::marker::PhantomData,
);

#[derive(Component, Clone, Copy, PartialEq, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct TiltShift {
    // Trainer row, sharp reach above/below it, maximum aperture radius in pixels.
    pub band: Vec4,
    // Reciprocal trainer depth, row and reverse-Z coefficients, contour strength.
    pub lens: Vec4,
    pub entry: Vec4,
    pub entry_rows: [Vec4; 36],
    pub black_cells: [UVec4; 3],
    pub trainer_cells: [UVec4; 3],
    pub trainer_pixels: UVec4,
    pub trainer_palette: [Vec4; 4],
}

impl TiltShift {
    pub fn entry_only(effect: &crystal_render_api::VisualWorldEntryEffect) -> Self {
        Self {
            band: Vec4::new(0.5, 0.5, 0.5, 0.),
            lens: Vec4::new(0., 1., 0., 0.),
            entry: Vec4::ZERO,
            entry_rows: [Vec4::ZERO; 36],
            black_cells: [UVec4::ZERO; 3],
            trainer_cells: [UVec4::ZERO; 3],
            trainer_pixels: UVec4::ZERO,
            trainer_palette: [Vec4::ZERO; 4],
        }
        .with_entry(effect)
    }

    pub fn with_entry(mut self, effect: &crystal_render_api::VisualWorldEntryEffect) -> Self {
        self.entry = Vec4::new(
            effect.dark,
            effect.light,
            if effect.active { 1. } else { 0. },
            0.,
        );
        self.entry_rows = std::array::from_fn(|row| {
            Vec4::from_array(std::array::from_fn(|lane| {
                f32::from(effect.line_x_offsets[row * 4 + lane])
            }))
        });
        self.black_cells = effect.black_cells;
        self.trainer_cells = effect.trainer_cells;
        self.trainer_pixels = effect.trainer_pixels;
        self.trainer_palette = effect.trainer_palette;
        self
    }

    /// Keep wall fixtures and small objects legible in enclosed spaces.
    pub fn enclosed(mut self) -> Self {
        self.band.y = self.band.y.max(0.27);
        self.band.z = self.band.z.max(0.27);
        self.band.w *= 0.34;
        self
    }

    /// Extend only the speaker's side. A conversation must not refocus
    /// the other end of the street every time a text box opens.
    pub fn include_speaker(
        &mut self,
        projection: &Projection,
        camera: &Transform,
        torso: Vec3,
        half_height: f32,
    ) {
        let clip_from_world = projection.get_clip_from_view() * camera.to_matrix().inverse();
        let center = clip_from_world * torso.extend(1.);
        if !center.is_finite() || center.w <= 0. || center.x.abs() > center.w {
            return;
        }
        let span = clip_from_world * (Vec3::Y * half_height).extend(0.);
        let head = center + span;
        let feet = center - span;
        if head.is_finite()
            && feet.is_finite()
            && head.w > 0.
            && feet.w > 0.
            && head.y >= -head.w
            && feet.y <= feet.w
        {
            self.protect(head, 0.032);
            self.protect(feet, 0.032);
        }
    }

    // Match the shader in homogeneous coordinates. Also cover the untilted
    // projection on adapters that cannot sample the world depth buffer.
    fn protect(&mut self, clip: Vec4, margin: f32) {
        let row = 0.5 - 0.5 * clip.y / clip.w - self.band.x;
        let tilted = row * self.lens.y + (clip.z / clip.w * self.lens.x - 1.) * self.lens.z;
        self.band.y = self.band.y.max(margin - row.min(tilted));
        self.band.z = self.band.z.max(margin + row.max(tilted));
    }

    pub fn for_trainer(
        projection: &Projection,
        camera: &Transform,
        torso: Vec3,
        half_height: f32,
        framebuffer_height: f32,
    ) -> Option<Self> {
        let projection = projection.get_clip_from_view();
        let clip_from_world = projection * camera.to_matrix().inverse();
        let body = clip_from_world * torso.extend(1.);
        let span = clip_from_world * (Vec3::Y * half_height).extend(0.);
        if !body.is_finite() || !span.is_finite() || body.w <= span.w.abs() || body.z <= 0. {
            return None;
        }
        let center = 0.5 - 0.5 * body.y / body.w;
        // In perspective, reverse Z divided by the trainer's reverse Z is
        // eye_distance(trainer) / eye_distance(fragment). Projecting travel
        // along the horizontal camera heading therefore needs only an affine
        // combination of row and reverse Z. Tilt partway toward that vertical
        // plane so high roofs don't get the focus of the hill behind them.
        let down = (-camera.forward().y).clamp(0., 1.);
        let forward = (1. - down * down).sqrt();
        let focal = 0.5 * projection.y_axis.y;
        let tilt = 0.54;
        let row_scale = 1. - tilt * forward * forward;
        let depth_scale = tilt * down * (forward * focal + down * (0.5 - center));
        let mut focus = Self {
            band: Vec4::new(center, 0.16, 0.16, (framebuffer_height * 0.0056).min(6.)),
            lens: Vec4::new(body.w / body.z, row_scale, depth_scale, 1.),
            ..Self::entry_only(&Default::default())
        };
        focus.protect(body + span, 0.055);
        focus.protect(body - span, 0.055);
        Some(focus)
    }
}

pub(super) fn register(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    load_internal_asset!(app, SHADER, "tilt_shift.wesl", Shader::from_wesl);
    // Native art review can tune the aperture alongside the surface shader
    // without rebuilding every crate that embeds the world renderer.
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
    if let Some(path) = std::env::var_os("CRYSTAL_TILT_SHIFT_SHADER_REVIEW") {
        let source = std::fs::read_to_string(path).expect("read the selected focus review shader");
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        let mut shader = shaders
            .get_mut(&SHADER)
            .expect("registered world focus shader");
        *shader = Shader::from_wesl(source, shader.path.clone());
    }
    app.add_plugins((
        ExtractComponentPlugin::<TiltShift>::default(),
        UniformComponentPlugin::<TiltShift>::default(),
    ));
    app.get_sub_app_mut(RenderApp)
        .expect("the render sub-app was present during registration")
        .add_systems(RenderStartup, init_pipeline)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareBindGroups))
        .add_systems(Core3d, draw.after(bloom).before(tonemapping));
}

#[derive(Resource)]
struct Pipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    vertex: VertexState,
    depth: bool,
    formats: HashMap<TextureFormat, CachedRenderPipelineId>,
}

fn init_pipeline(
    mut commands: Commands,
    device: Res<RenderDevice>,
    adapter: Res<RenderAdapterInfo>,
    fullscreen: Res<FullscreenShader>,
) {
    // WebGL's depth sampler only supports comparisons. The same aperture
    // can still use the projected focus band without a depth binding.
    let depth = Backends::from(adapter.backend) != Backends::GL;
    let mut entries = DynamicBindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
            uniform_buffer::<TiltShift>(true),
        ),
    );
    if depth {
        entries = entries.extend_sequential((texture_depth_2d(),));
    }
    commands.insert_resource(Pipeline {
        layout: BindGroupLayoutDescriptor::new("tilt_shift_layout", &entries),
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        vertex: fullscreen.to_vertex_state(),
        depth,
        formats: HashMap::new(),
    });
}

impl Pipeline {
    fn queue(&self, cache: &PipelineCache, format: TextureFormat) -> CachedRenderPipelineId {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("tilt_shift".into()),
            layout: vec![self.layout.clone()],
            vertex: self.vertex.clone(),
            fragment: Some(FragmentState {
                shader: SHADER,
                shader_defs: if self.depth {
                    vec!["WORLD_DEPTH".into()]
                } else {
                    vec![]
                },
                entry_point: Some("fragment".into()),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        })
    }

    fn bind(
        &self,
        device: &RenderDevice,
        cache: &PipelineCache,
        color: &TextureView,
        depth: Option<&TextureView>,
        uniform: BindingResource<'_>,
    ) -> BindGroup {
        let mut entries = DynamicBindGroupEntries::sequential((color, &self.sampler, uniform));
        if let Some(depth) = depth {
            entries = entries.extend_sequential((depth,));
        }
        device.create_bind_group(
            "tilt_shift_bind_group",
            &cache.get_bind_group_layout(&self.layout),
            &entries,
        )
    }
}

#[derive(Component)]
struct Prepared {
    pipeline: CachedRenderPipelineId,
    uniform: BufferId,
    depth: Option<TextureViewId>,
    a: (TextureViewId, BindGroup),
    b: (TextureViewId, BindGroup),
}

fn prepare(
    mut commands: Commands,
    mut pipeline: ResMut<Pipeline>,
    cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<TiltShift>>,
    device: Res<RenderDevice>,
    views: Query<(Entity, &ViewTarget, &ViewDepthStencilTexture, Option<&Prepared>), With<TiltShift>>,
) {
    let Some(binding) = uniforms.uniforms().binding() else {
        return;
    };
    let Some(buffer) = uniforms.uniforms().buffer() else {
        return;
    };
    for (entity, target, attachment, current) in &views {
        let depth = if pipeline.depth {
            let Some(view) = attachment.attachment.depth_stencil_views().depth_only_view() else {
                commands.entity(entity).remove::<Prepared>();
                continue;
            };
            Some(view)
        } else {
            None
        };
        let depth_id = depth.map(TextureView::id);
        let format = target.main_texture_format();
        let id = if let Some(id) = pipeline.formats.get(&format) {
            *id
        } else {
            let id = pipeline.queue(&cache, format);
            pipeline.formats.insert(format, id);
            id
        };
        let a = target.main_texture_view();
        let b = target.main_texture_other_view();
        // Post-processing can alternate which color texture is current.
        if current.is_some_and(|p| {
            p.pipeline == id
                && p.uniform == buffer.id()
                && p.depth == depth_id
                && ((p.a.0 == a.id() && p.b.0 == b.id()) || (p.a.0 == b.id() && p.b.0 == a.id()))
        }) {
            continue;
        }
        let bind = |texture: &TextureView| {
            (
                texture.id(),
                pipeline.bind(&device, &cache, texture, depth, binding.clone()),
            )
        };
        commands.entity(entity).insert(Prepared {
            pipeline: id,
            uniform: buffer.id(),
            depth: depth_id,
            a: bind(a),
            b: bind(b),
        });
    }
}

fn draw(
    view: ViewQuery<(
        &TiltShift,
        &ViewTarget,
        &DynamicUniformIndex<TiltShift>,
        &Prepared,
    )>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (_, target, index, prepared) = view.into_inner();
    // Never flip a view whose shader is still being compiled.
    let Some(pipeline) = cache.get_render_pipeline(prepared.pipeline) else {
        return;
    };
    let output = target.post_process_write();
    let group = if output.source.id() == prepared.a.0 {
        &prepared.a.1
    } else {
        &prepared.b.1
    };
    let mut pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("tilt_shift_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: output.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..default()
        });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[index.index()]);
    pass.draw(0..3, 0..1);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "tilt_shift_gpu_tests.rs"]
mod gpu_tests;
