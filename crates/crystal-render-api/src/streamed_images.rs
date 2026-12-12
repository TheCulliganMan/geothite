//! Retain CPU and GPU storage for composed RGBA surfaces and upload changed regions.
use bevy::{
    asset::{AssetEvent, AssetId, Assets, RenderAssetUsages},
    extract::{Extract, ExtractSchedule},
    image::ImageSampler,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_asset::{RenderAssets, prepare_assets},
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
            TextureDimension, TextureFormat, TextureViewDescriptor,
        },
        renderer::{RenderDevice, RenderQueue},
        texture::GpuImage,
    },
};
use std::collections::{HashMap, HashSet};

mod tile_edits;
pub use tile_edits::TileEdits;

const LABEL: &str = "crystal-streamed-rgba";

/// Opt a CPU-readable, nearest-sampled RGBA surface into retained GPU uploads.
/// Ordinary source artwork continues through Bevy's standard image pipeline.
pub fn stream_composed_image(image: &mut Image) {
    assert_eq!(image.texture_descriptor.dimension, TextureDimension::D2);
    assert!(matches!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
    ));
    assert_eq!(image.texture_descriptor.size.depth_or_array_layers, 1);
    assert_eq!(image.texture_descriptor.mip_level_count, 1);
    assert_eq!(image.texture_descriptor.sample_count, 1);
    image.texture_descriptor.label = Some(LABEL);
    image.asset_usage = RenderAssetUsages::MAIN_WORLD;
    image.sampler = ImageSampler::nearest();
}

/// Fixed-size, fixed-format streamed surfaces retain their GPU view on pixel updates.
pub fn is_streamed_image(image: &Image) -> bool {
    image.texture_descriptor.label == Some(LABEL)
}

pub(super) fn install(app: &mut App) {
    app.add_message::<TileEdits>();
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .init_resource::<PendingImages>()
        .init_resource::<ResidentImages>()
        .add_systems(ExtractSchedule, extract_images)
        // Materials depend on standard image preparation. Run before it so
        // they see newly created composed surfaces in the same render frame.
        .add_systems(
            Render,
            upload_images
                .in_set(RenderSystems::PrepareAssets)
                .before(prepare_assets::<GpuImage>),
        );
}

#[derive(Resource, Default)]
struct PendingImages {
    changed: Vec<(AssetId<Image>, Upload)>,
    removed: HashSet<AssetId<Image>>,
}

enum Upload {
    Create,
    Regions(Vec<changed_region::Rect>),
}

#[derive(Resource, Default)]
struct ResidentImages(HashMap<AssetId<Image>, Image>);

impl ResidentImages {
    fn stage(&mut self, id: AssetId<Image>, image: &Image, edits: Option<&TileEdits>) -> Upload {
        let size = image.size();
        let data = image
            .data
            .as_deref()
            .expect("streamed images retain CPU pixels");
        assert_eq!(data.len(), size.x as usize * size.y as usize * 4);
        if let Some(old) = self.0.get_mut(&id)
            && old.size() == size
            && old.texture_descriptor.format == image.texture_descriptor.format
        {
            // Extract owns the render world. Update its mirror in place before
            // releasing the main world, avoiding a full atlas clone per tick.
            let mirror = old.data.as_deref_mut().expect("resident image pixels");
            if let Some(rectangles) = edits.and_then(|e| e.update(mirror, data, size)) {
                return Upload::Regions(rectangles);
            }
            Upload::Regions(changed_region::update(mirror, data, size.x as usize))
        } else {
            self.0.insert(id, image.clone());
            Upload::Create
        }
    }
}

fn extract_images(
    mut events: Extract<MessageReader<AssetEvent<Image>>>,
    mut edits: Extract<MessageReader<TileEdits>>,
    images: Extract<Res<Assets<Image>>>,
    mut pending: ResMut<PendingImages>,
    mut resident: ResMut<ResidentImages>,
) {
    // Added/recreated images, multiple mutable borrows and ordinary writers
    // must always use the complete comparison. A hint is never an update.
    let mut changes = tile_edits::Changes::new(edits.read());
    for event in events.read() {
        match event {
            AssetEvent::Added { id } => changes.full(*id),
            AssetEvent::Modified { id } => changes.modified(*id),
            AssetEvent::Removed { id } | AssetEvent::Unused { id } => {
                if resident.0.remove(id).is_some() {
                    pending.removed.insert(*id);
                }
            }
            AssetEvent::LoadedWithDependencies { .. } => {}
        }
    }
    for (id, edits) in changes.uploads() {
        if let Some(image) = images.get(id)
            && is_streamed_image(image)
        {
            pending.changed.push((id, resident.stage(id, image, edits)));
        }
    }
}

fn upload_images(
    mut pending: ResMut<PendingImages>,
    resident: Res<ResidentImages>,
    mut gpu_images: ResMut<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    for id in pending.removed.drain() {
        gpu_images.remove(id);
    }
    for (id, upload) in pending.changed.drain(..) {
        let Some(image) = resident.0.get(&id) else {
            continue;
        };
        let size = image.size();
        let data = image
            .data
            .as_ref()
            .expect("streamed images retain CPU pixels");
        if let Upload::Regions(rectangles) = upload
            && let Some(gpu) = gpu_images.get(id)
        {
            for [x, y, width, height] in rectangles {
                let offset = (y * size.x as usize + x) * 4;
                let end = offset + ((height - 1) * size.x as usize + width) * 4;
                queue.write_texture(
                    TexelCopyTextureInfo {
                        texture: &gpu.texture,
                        mip_level: 0,
                        origin: Origin3d {
                            x: x as u32,
                            y: y as u32,
                            z: 0,
                        },
                        aspect: TextureAspect::All,
                    },
                    &data[offset..end],
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(size.x * 4),
                        rows_per_image: None,
                    },
                    Extent3d {
                        width: width as u32,
                        height: height as u32,
                        depth_or_array_layers: 1,
                    },
                );
            }
        } else {
            let texture = device.create_texture_with_data(
                &queue,
                &image.texture_descriptor,
                bevy::render::render_resource::TextureDataOrder::default(),
                data,
            );
            let texture_view = texture.create_view(&TextureViewDescriptor::default());
            let ImageSampler::Descriptor(sampler) = &image.sampler else {
                unreachable!("streamed images require an explicit nearest sampler")
            };
            gpu_images.insert(
                id,
                GpuImage {
                    texture,
                    texture_view,
                    texture_descriptor: image.texture_descriptor.clone(),
                    texture_view_descriptor: image.texture_view_descriptor.clone(),
                    had_data: true,
                    sampler: device.create_sampler(&sampler.as_wgpu()),
                },
            );
        }
    }
}

mod changed_region;

#[cfg(test)]
mod gpu_tests {
    use super::*;

    #[test]
    #[ignore = "requires a native GPU; renders offscreen without a window"]
    fn linear_phase_mask_keeps_gpu_storage_and_exact_updated_bytes() {
        use bevy::render::render_resource::{
            BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, PollType,
            TexelCopyBufferInfo,
        };
        use bevy::{
            app::PluginsState,
            window::{ExitCondition, WindowPlugin},
        };
        let mut app = App::new();
        let plugins = DefaultPlugins.set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        });
        // This test reads RenderApp directly after each update. A workspace
        // build can enable Bevy's render thread through another package.
        #[cfg(not(target_arch = "wasm32"))]
        let plugins = {
            use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
            if plugins.contains::<PipelinedRenderingPlugin>() {
                plugins.disable::<PipelinedRenderingPlugin>()
            } else {
                plugins
            }
        };
        app.add_plugins(plugins)
            .add_plugins(crate::VisualWorldRenderPlugin);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while app.plugins_state() != PluginsState::Ready {
            assert!(
                std::time::Instant::now() < deadline,
                "GPU initialization timed out"
            );
            bevy::tasks::tick_global_task_pools_on_main_thread();
            std::thread::yield_now();
        }
        app.finish();
        app.cleanup();
        // Cross two upload boundaries and exercise unaligned source rows.
        const WIDTH: usize = 520;
        const STRIDE: usize = WIDTH * 4;
        const PADDED: usize = STRIDE.div_ceil(256) * 256;
        let mut image = Image::new(
            Extent3d {
                width: WIDTH as u32,
                height: 8,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            [128, 64, 32, 255].repeat(WIDTH * 8),
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        stream_composed_image(&mut image);
        let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        for _ in 0..4 {
            app.update();
        }
        let (texture_id, view_id) = {
            let gpu = app
                .sub_app(RenderApp)
                .world()
                .resource::<RenderAssets<GpuImage>>()
                .get(&handle)
                .unwrap();
            assert_eq!(gpu.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            (gpu.texture.id(), gpu.texture_view.id())
        };
        {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            let mut image = images.get_mut(&handle).expect("streamed mask");
            let pixels = image.data.as_mut().expect("CPU mask");
            for offset in [2, STRIDE * 5 + 66, STRIDE * 2 + 1024, STRIDE * 8 - 1] {
                pixels[offset] = 96;
            }
        }
        for _ in 0..2 {
            app.update();
        }
        // Now change two distant tiles through the sparse producer path.
        // The earlier normal edit in the middle must survive byte for byte.
        {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            let mut image = images.get_mut(&handle).expect("streamed mask");
            let pixels = image.data.as_mut().expect("CPU mask");
            pixels[STRIDE * 2 + 1] = 145;
            pixels[STRIDE * 8 - 2] = 29;
        }
        let mut edits = TileEdits::new(handle.id(), UVec2::new(WIDTH as u32 / 8, 1));
        edits.include(0, 0);
        edits.include(WIDTH as u32 / 8 - 1, 0);
        app.world_mut().write_message(edits);
        for _ in 0..2 {
            app.update();
        }
        let render = app.sub_app(RenderApp).world();
        let gpu = render
            .resource::<RenderAssets<GpuImage>>()
            .get(&handle)
            .unwrap();
        assert_eq!(
            gpu.texture.id(),
            texture_id,
            "phase changes must not allocate another texture"
        );
        assert_eq!(
            gpu.texture_view.id(),
            view_id,
            "bound materials must retain their existing view"
        );
        let device = render.resource::<RenderDevice>();
        let queue = render.resource::<RenderQueue>();
        let readback = device.create_buffer(&BufferDescriptor {
            label: Some("phase-mask-test"),
            size: (PADDED * 8) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                texture: &gpu.texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            TexelCopyBufferInfo {
                buffer: &readback,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(PADDED as u32),
                    rows_per_image: None,
                },
            },
            Extent3d {
                width: WIDTH as u32,
                height: 8,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        readback.slice(..).map_async(MapMode::Read, move |result| {
            sender.send(result).unwrap();
        });
        device.poll(PollType::wait_indefinitely()).unwrap();
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        {
            let bytes = readback.slice(..).get_mapped_range().unwrap();
            let images = app.world().resource::<Assets<Image>>();
            let expected = images.get(&handle).unwrap().data.as_ref().unwrap();
            for row in 0..8 {
                assert_eq!(
                    &bytes[row * PADDED..row * PADDED + STRIDE],
                    &expected[row * STRIDE..row * STRIDE + STRIDE]
                );
            }
        }
        readback.unmap();
        // A true format replacement must still create a matching GPU image,
        // even when dimensions and every source byte are identical.
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .get_mut(&handle)
            .unwrap()
            .texture_descriptor
            .format = TextureFormat::Rgba8UnormSrgb;
        for _ in 0..2 {
            app.update();
        }
        let gpu = app
            .sub_app(RenderApp)
            .world()
            .resource::<RenderAssets<GpuImage>>()
            .get(&handle)
            .unwrap();
        assert_ne!(gpu.texture.id(), texture_id);
        assert_eq!(gpu.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb);
    }
}
