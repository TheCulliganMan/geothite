use super::*;
use bevy::{
    app::PluginsState,
    render::renderer::RenderQueue,
    window::{ExitCondition, WindowPlugin},
};

#[test]
#[ignore = "requires a native GPU for offscreen world focus and entry images"]
fn world_focus_respects_depth_and_preserves_entry_pixels() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
    );
    register(&mut app);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while app.plugins_state() != PluginsState::Ready {
        assert!(std::time::Instant::now() < deadline);
        bevy::tasks::tick_global_task_pools_on_main_thread();
        std::thread::yield_now();
    }
    app.finish();
    app.cleanup();
    app.update();
    let id = {
        let render = app.sub_app(RenderApp).world();
        render.resource::<Pipeline>().queue(
            render.resource::<PipelineCache>(),
            TextureFormat::Rgba8Unorm,
        )
    };
    loop {
        app.update();
        let cache = app.sub_app(RenderApp).world().resource::<PipelineCache>();
        if cache.get_render_pipeline(id).is_some() {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "world focus shader timed out");
        std::thread::yield_now();
    }
    let render = app.sub_app(RenderApp).world();
    let device = render.resource::<RenderDevice>();
    let queue = render.resource::<RenderQueue>();
    let cache = render.resource::<PipelineCache>();
    let pipeline = render.resource::<Pipeline>();
    let uniform = device.create_buffer(&BufferDescriptor {
        label: Some("world_focus_uniform"),
        size: TiltShift::min_size().get(),
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    for (width, height) in [(127u32, 65u32), (320, 257), (1184, 812)] {
        let extent = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let image = |format, usage| {
            device.create_texture(&TextureDescriptor {
                label: Some("world_focus_image"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let sampled = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let source = image(TextureFormat::Rgba8Unorm, sampled);
        let dest = image(
            TextureFormat::Rgba8Unorm,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        );
        // Depth16 allows an exact upload of a known depth discontinuity.
        let depth = image(TextureFormat::Depth16Unorm, sampled);
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let near = x < width / 2;
                let green = if (x + y) % 2 == 0 { 24 } else { 192 };
                let alpha = ((x + y) % 256) as u8;
                pixels.extend(if near { [184, green, 0, alpha] } else { [0, green, 212, alpha] });
            }
        }
        let upload = |texture: &Texture, aspect, bytes: &[u8], pitch| {
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: Origin3d::ZERO,
                    aspect,
                },
                bytes,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
                extent,
            );
        };
        upload(&source, TextureAspect::All, &pixels, width * 4);
        let planes = |far: u16| {
            let row: Vec<_> = (0..width)
                .flat_map(|x| {
                    let z = if x < width / 2 { 32_768_u16 } else { far };
                    z.to_le_bytes()
                })
                .collect();
            upload(
                &depth,
                TextureAspect::DepthOnly,
                &row.repeat(height as usize),
                width * 2,
            );
        };
        planes(8_192);
        let depth_view = depth.create_view(&default());
        let group = pipeline.bind(
            device,
            cache,
            &source.create_view(&default()),
            pipeline.depth.then_some(&depth_view),
            uniform.as_entire_binding(),
        );
        let view = dest.create_view(&default());
        let stride = (width * 4).div_ceil(256) * 256;
        let output = device.create_buffer(&BufferDescriptor {
            label: Some("world_focus_readback"),
            size: u64::from(stride * height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let draw_frame = |settings: &TiltShift| {
            let mut bytes = encase::UniformBuffer::new(Vec::new());
            bytes.write(settings).expect("encode camera uniform");
            queue.write_buffer(&uniform, 0, bytes.as_ref());
            let mut encoder = device.create_command_encoder(&default());
            {
                let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                    label: Some("world_focus"),
                    color_attachments: &[Some(RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: Operations::default(),
                    })],
                    ..default()
                });
                pass.set_pipeline(cache.get_render_pipeline(id).expect("compiled focus pipeline"));
                pass.set_bind_group(0, &group, &[0]);
                pass.draw(0..3, 0..1);
            }
            encoder.copy_texture_to_buffer(
                TexelCopyTextureInfo {
                    texture: &dest,
                    mip_level: 0,
                    origin: Origin3d::ZERO,
                    aspect: TextureAspect::All,
                },
                TexelCopyBufferInfo {
                    buffer: &output,
                    layout: TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: None,
                    },
                },
                extent,
            );
            queue.submit([encoder.finish()]);
            let (send, recv) = std::sync::mpsc::channel();
            output.slice(..).map_async(MapMode::Read, move |result| {
                send.send(result).expect("readback receiver");
            });
            device.poll(PollType::wait_indefinitely()).expect("poll GPU");
            recv.recv_timeout(std::time::Duration::from_secs(10))
                .expect("readback completed")
                .expect("mapped readback");
            let data = output.slice(..).get_mapped_range().expect("mapped pixels").to_vec();
            output.unmap();
            data
        };

        let mut settings = TiltShift::entry_only(&default());
        settings.band = Vec4::new(0.5, 0.16, 0.16, 5.);
        settings.lens = Vec4::new(2., 0.74, 0.40, 0.);
        let focused = draw_frame(&settings);
        let middle = (height / 2 * stride) as usize;
        let split = (width / 2 * 4) as usize;
        for y in 0..height {
            for x in 0..width {
                let i = ((y * width + x) * 4) as usize;
                let p = (y * stride + x * 4) as usize;
                assert_eq!(focused[p + 3], pixels[i + 3], "preserve center alpha");
                if pipeline.depth {
                    assert_eq!(focused[p], pixels[i], "no red fringe on the far side");
                    assert_eq!(focused[p + 2], pixels[i + 2], "no blue fringe on the near side");
                }
                if y == height / 2 && x < width / 2 {
                    assert_eq!(focused[p + 1], pixels[i + 1], "keep the player row crisp");
                }
            }
        }
        assert!((45..175).contains(&focused[17]), "soften distant detail at the edge");
        if pipeline.depth {
            assert!((45..175).contains(&focused[middle + split + 17]), "same row, different depth");
            settings.band.w = 0.;
            settings.lens.w = 1.;
            let ink = draw_frame(&settings);
            assert!(ink[middle + split - 4] < 120, "ink the near silhouette");
            assert_eq!(ink[middle + split + 2], 212, "no outline on the far side");
            assert_eq!(ink[middle + split - 8], 184, "leave the face interior intact");

            // Two nearby branches share a soft boundary high in the frame.
            // The same depth edge through the focal plane stays untouched.
            planes(24_576);
            settings.band.w = 5.;
            settings.lens.w = 0.;
            let branches = draw_frame(&settings);
            assert!(branches[split] > 0 && branches[split - 2] > 0);
            assert_eq!(branches[middle + split], 0);
            assert_eq!(branches[middle + split - 2], 0);
        }
        // Exercise the actual production entry shader with no blur: full-view
        // masks/flash, native SCX direction/wrapping and square-pixel trainer art.
        for case in 0..5 {
            let mut effect = crystal_render_api::VisualWorldEntryEffect {
                active: true,
                ..default()
            };
            match case {
                0 => effect.black_cells = [UVec4::MAX; 3],
                1 => effect.light = 1.,
                2 => effect.line_x_offsets = [1; 144],
                3 => effect.black_cells[2][3] = 1 << 7, // final source cell (19,17)
                4 => {
                    effect.trainer_cells = [UVec4::MAX; 3];
                    effect.trainer_pixels = UVec4::splat(0xe4e4e4e4);
                    effect.trainer_palette = [
                        Vec4::new(1., 0., 0., 1.),
                        Vec4::new(0., 1., 0., 1.),
                        Vec4::new(0., 0., 1., 1.),
                        Vec4::ONE,
                    ];
                }
                _ => unreachable!(),
            }
            if case == 2 && width != 320 {
                continue;
            } // integer two-output-pixel source shift
            let settings = TiltShift::entry_only(&effect);
            let mapped = draw_frame(&settings);
            for y in 0..height {
                for x in 0..width {
                    let offset = (y * stride + x * 4) as usize;
                    let uv = Vec2::new(
                        (x as f32 + 0.5) / width as f32,
                        (y as f32 + 0.5) / height as f32,
                    );
                    let mut expected: [u8; 4] = pixels[((y * width + x) * 4) as usize..][..4]
                        .try_into()
                        .unwrap();
                    match case {
                        0 => expected = [0, 0, 0, 255],
                        1 => expected[..3].fill(255),
                        2 => {
                            let from = ((y * width + (x + width - 2) % width) * 4) as usize;
                            expected = pixels[from..from + 4].try_into().unwrap();
                        }
                        3 if (uv.x * 20.) as u32 == 19 && (uv.y * 18.) as u32 == 17 => {
                            expected = [0, 0, 0, 255]
                        }
                        4 => {
                            let source_x =
                                (x as f32 + 0.5 - width as f32 * 0.5) * 144. / height as f32 + 80.;
                            if (0.0..160.0).contains(&source_x) {
                                expected = [
                                    [255, 0, 0, 255],
                                    [0, 255, 0, 255],
                                    [0, 0, 255, 255],
                                    [255; 4],
                                ][source_x.floor() as usize % 4];
                            }
                        }
                        _ => {}
                    }
                    assert!(
                        mapped[offset..offset + 4]
                            .iter()
                            .zip(expected)
                            .all(|(a, b)| a.abs_diff(b) <= 1),
                        "entry case {case}, {width}x{height}, pixel {x},{y}: {:?} vs {expected:?}",
                        &mapped[offset..offset + 4]
                    );
                }
            }
        }
    }
}
