//! Offline visual QA: the same GPU skins and costumes as the game, without a controller.
use crate::{
    VOXEL_RENDER_LAYER,
    new_bark_actors::{ModeledActor, actor_props},
    new_bark_actors::character_meshes::{CharacterKind, SOURCE_KINDS},
    new_bark_actors::trainer_motion::{TrainerPose, review::{Cell, Sequence}},
    open_people_skin::{FieldPresentation, PeopleGpu, Person},
};
use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::{
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::{
        mesh::skinning::SkinnedMeshInverseBindposes,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::PrimaryWindow,
    winit::{UpdateMode, WinitSettings},
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Resource)]
struct Review {
    output: PathBuf,
    kinds: Vec<CharacterKind>,
    index: usize,
    roots: Vec<Entity>,
    people: Vec<Person>,
    run_phase: Option<f32>,
    stride_view: Option<usize>,
    motion_view: Option<(usize, Sequence)>,
    cells: Option<[Cell; 8]>,
    idle_view: Option<usize>,
    trainer: Option<TrainerPose>,
    idle_seconds: f32,
    bicycle: bool,
    canoe: bool,
    run_weight: f32,
    run_blend: f32,
    uniform: Option<[u8; 3]>,
    head_scale: Option<f32>,
    hand_scale: Option<f32>,
    unlit: bool,
    clay: bool,
    albedo_fill: Option<f32>,
    gpu: PeopleGpu,
    frame: u32,
    pending: bool,
    blank_attempts: u32,
    drape_applied: bool,
    skin_applied: bool,
    result: Arc<Mutex<Option<Result<CaptureOutcome, String>>>>,
}

impl Review {
    /// Keep both tires and the airborne ball inside their respective cells.
    /// A batch shares one lens so rider heights stay comparable.
    fn spacing(&self) -> f32 {
        if self.canoe || matches!(self.motion_view, Some((_, Sequence::Throw))) {
            2.88
        } else if self.bicycle && self.kinds.iter().any(|&k| crate::bicycle::frame_scale(k) > 1.) {
            1.76
        } else {
            1.6
        }
    }
}

enum CaptureOutcome {
    Saved,
    Blank,
}

#[derive(Resource)]
struct ReviewTarget(Option<Handle<Image>>);

fn all_angles() -> bool {
    std::env::var_os("CRYSTAL_PEOPLE_REVIEW_ALL_ANGLES").is_some()
        || std::env::var_os("CRYSTAL_PEOPLE_REVIEW_STRIDE_VIEW").is_some()
        || std::env::var_os("CRYSTAL_PEOPLE_REVIEW_MOTION_VIEW").is_some()
        || std::env::var_os("CRYSTAL_PEOPLE_REVIEW_IDLE_VIEW").is_some()
}

const ORBIT_YAWS: [f32; 8] = {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    [
        0.,
        -FRAC_PI_4,
        -FRAC_PI_2,
        -3. * FRAC_PI_4,
        PI,
        3. * FRAC_PI_4,
        FRAC_PI_2,
        FRAC_PI_4,
    ]
};

pub fn run() -> AppExit {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-hair") {
        crate::hair_curtain::validation::supplied_long_hair_keeps_closed_cuts_and_bends_between_head_and_back();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-shoulders") {
        crate::arm_surface::root_shape::validation::validate();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-cuffs") {
        crate::painted_torso::cuffs::validation::validate();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-arms") {
        crate::kimono_sleeves::tests::supplied_kimono_sleeves_preserve_skin_rig_and_unrelated_characters();
        crate::arm_surface::tests::supplied_joined_arm_roots_round_without_opening_texture_seams();
        crate::arm_deformation::validation::validate();
        crate::arm_skin::validation::supplied_cast_arms_remain_outward_through_production_motion();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-live-roster") {
        crate::garment_drape_trial::live::validate_roster();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-live-drape") {
        crate::garment_drape_trial::live::validate();
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-faces") {
        crate::head_surface::review_validation::validate();
        crate::face_volume::validate_cast();
        eprintln!(
            "Anime face-volume checks passed for all 75 people: preserved frontal coordinates, artwork, skinning, body and anchors; finite outward shading, nose/chin depth and prepared vertex budgets."
        );
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-drape") {
        crate::garment_drape_trial::validate_support();
        eprintln!(
            "Drape geometry checks passed: exact hull slices, support-plane radii and reachable-hem clipping. Frozen art trials still require mapped and collision review."
        );
        return AppExit::Success;
    }
    if std::env::args().nth(1).as_deref() == Some("--validate-hands") {
        crate::hand_pose::validation::native_fingers_relax_and_close_without_wrist_or_skin_drift();
        eprintln!(
            "Native hand checks passed: resting curl, loose running fists, pinned wrists, fixed bone lengths and skinned bounds."
        );
        return AppExit::Success;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--validate-instances") {
        crate::open_people_skin::tests::validate_instances();
        eprintln!(
            "Production character instance checks passed: spawn poses, independent joint palettes, stable proportions, mounted grips and pedal contacts."
        );
        return AppExit::Success;
    }
    if std::env::args().nth(1).as_deref() == Some("--validate-idle") {
        crate::human_idle::validation::validate();
        eprintln!(
            "Human idle checks passed: relaxed silhouettes, planted soles, stable bones, smooth clocks, distinct identities and walk transitions."
        );
        return AppExit::Success;
    }
    if std::env::args().nth(1).as_deref() == Some("--validate-walk") {
        crate::human_locomotion::validation::validate();
        eprintln!(
            "Human locomotion checks passed for every identity: rounded limb seams, character gaits, arm follow-through, contacts, ground speed, bone lengths, loop seams, shoe floor and culling bounds."
        );
        return AppExit::Success;
    }
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .expect("supply an ignored review output directory");
    std::fs::create_dir_all(&output).expect("create review directory");
    let mut kinds: Vec<_> = SOURCE_KINDS.iter().map(|&(_, kind)| kind).collect();
    kinds.push(CharacterKind::Outdoorsman);
    // Dedicated field sheets start with the North Star pair. Preserve
    // the existing stock catalog for a plain, unfiltered costume sheet.
    let selected = std::env::args().nth(2).or_else(|| {
        [
            "CRYSTAL_PEOPLE_REVIEW_BICYCLE",
            "CRYSTAL_PEOPLE_REVIEW_CANOE",
            "CRYSTAL_PEOPLE_REVIEW_MOTION_VIEW",
            "CRYSTAL_PEOPLE_REVIEW_IDLE_VIEW",
        ]
        .iter()
        .any(|var| std::env::var_os(var).is_some())
        .then(|| "mn_player_m,mn_player_f".to_owned())
    });
    if let Some(filter) = &selected {
        kinds.retain(|&kind| {
            filter
                .split(',')
                .any(|key| key == crate::npc_appearance::look(kind).texture_key)
        });
        // Explicit filters also accept the extended regional model catalog.
        for source in filter.split(',').map(str::trim) {
            if let Some(kind) = crate::new_bark_actors::character_meshes::kind_for_source(source)
                && !kinds.contains(&kind)
            {
                kinds.push(kind);
            }
        }
        assert!(!kinds.is_empty(), "filter selected no characters");
    }
    let uniform = std::env::var("CRYSTAL_PEOPLE_REVIEW_UNIFORM_RGB")
        .ok()
        .map(|value| {
            let channels: Vec<u8> = value
                .split(',')
                .map(|v| {
                    v.trim()
                        .parse()
                        .expect("uniform RGB channels must be bytes")
                })
                .collect();
            assert!(
                kinds
                    .iter()
                    .all(|&kind| crate::npc_uniform::supported(kind)),
                "uniform review requires source-palette clothing roles"
            );
            <[u8; 3]>::try_from(channels).expect("uniform RGB requires three channels")
        });
    let expected: Vec<_> = kinds
        .iter()
        .map(|&kind| {
            output.join(format!(
                "{}.png",
                crate::npc_appearance::look(kind).texture_key
            ))
        })
        .collect();
    for path in &expected {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("remove stale review capture {}: {error}", path.display()),
        }
    }
    let run_phase = std::env::args().nth(3).map(|value| {
        let phase: f32 = value
            .parse()
            .expect("run phase must be a number from 0 to 1");
        assert!(
            phase.is_finite() && (0.0..=1.0).contains(&phase),
            "run phase must be from 0 to 1"
        );
        phase * std::f32::consts::TAU
    });
    let sources = || selected.as_deref().unwrap_or_default().split(',').map(str::trim);
    let bicycle = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_BICYCLE").is_some()
        || sources().any(|source| {
            source.starts_with("mn_")
                && actor_props::prop_kind_for_source(source).is_some_and(actor_props::PropKind::is_bicycle)
        });
    let canoe = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_CANOE").is_some()
        || sources().any(crate::new_bark_actors::is_canoe_source);
    if canoe {
        assert!(!bicycle && !kinds.contains(&CharacterKind::Biker), "choose one mount");
    }
    let stride_view = review_view("CRYSTAL_PEOPLE_REVIEW_STRIDE_VIEW");
    if stride_view.is_some() {
        assert!(run_phase.is_some(), "stride view needs a starting phase");
        assert!(single_view().is_none(), "stride view uses all eight cells");
    }
    let idle_view = review_view("CRYSTAL_PEOPLE_REVIEW_IDLE_VIEW");
    if idle_view.is_some() {
        assert!(
            run_phase.is_none() && !bicycle && !canoe && !kinds.contains(&CharacterKind::Biker),
            "idle view needs an unmounted actor without a stride"
        );
    }
    let trainer = std::env::var("CRYSTAL_PEOPLE_REVIEW_SPEECH_SECONDS")
        .ok()
        .map(|value| {
            let seconds: f32 = value.parse().expect("speech seconds must be numeric");
            assert!(seconds.is_finite() && seconds >= 0.);
            let mut pose = TrainerPose::default();
            pose.converse(true, seconds);
            pose
        })
        .or_else(|| stride_view.or(idle_view)
            .filter(|_| !canoe && !bicycle)
            .map(|_| TrainerPose::default()));
    let motion_view = review_view("CRYSTAL_PEOPLE_REVIEW_MOTION_VIEW").map(|view| {
        assert!(
            trainer.is_none() && run_phase.is_none() && single_view().is_none()
                && (bicycle || !kinds.contains(&CharacterKind::Biker)),
            "motion view uses all eight cells without a fixed stride or speech"
        );
        let name = std::env::var("CRYSTAL_PEOPLE_REVIEW_MOTION").unwrap_or_else(|_| "turn".into());
        (view, Sequence::new(&name, canoe, bicycle))
    });
    assert!(
        std::env::var_os("CRYSTAL_PEOPLE_REVIEW_DRAPE_TRIAL").is_none()
            || (!bicycle && std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_RUN_SWEEP").is_none()),
        "frozen drape trial requires a single unmounted pose, without a run sweep"
    );
    if bicycle {
        assert!(
            kinds.iter().all(|&kind| match kind {
                CharacterKind::Trainer | CharacterKind::TrainerFemale | CharacterKind::Biker => true,
                CharacterKind::Northstar(model) => matches!(
                    model.design().semantic_source(),
                    "mn_player_m" | "mn_player_f" | "mn_city_cyclist_m" | "mn_city_cyclist_f"
                ),
                _ => false,
            }),
            "bicycle review requires a player or cyclist"
        );
    }
    // Export precisely the production paintings, never a legacy source face.
    if std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_ATLASES").is_some() {
        let atlases = output.join("atlases");
        std::fs::create_dir_all(&atlases).expect("create atlas review directory");
        for &kind in &kinds {
            let look = crate::npc_appearance::look(kind);
            let painting = crate::npc_textures::get(look.texture_key)
                .expect("required production character painting");
            let size = painting.size;
            let pixels = uniform
                .map(|color| crate::npc_uniform::painting_for(kind, &painting.rgba, size, color));
            let pixels = pixels.as_ref().unwrap_or(&painting.rgba);
            image::save_buffer(
                atlases.join(format!("{}.png", look.texture_key)),
                &pixels,
                size.0,
                size.1,
                image::ColorType::Rgba8,
            )
            .expect("write review atlas");
        }
    }
    let headless = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_HEADLESS").is_some();
    assert!(
        !headless || std::env::var_os("CRYSTAL_PEOPLE_REVIEW_IMAGE_TARGET").is_some(),
        "headless review requires the image target"
    );
    assert!(
        !all_angles() || single_view().is_none(),
        "all-angle sheets cannot be combined with a single detail view"
    );
    let plugins = DefaultPlugins
        .build()
        .set(bevy::render::RenderPlugin {
            synchronous_pipeline_compilation: true,
            ..default()
        })
        .set(WindowPlugin {
            primary_window: (!headless).then(|| Window {
                title: "NPC angle review".into(),
                resolution: (1600, if all_angles() { 1050 } else { 600 }).into(),
                ..default()
            }),
            exit_condition: if headless {
                bevy::window::ExitCondition::DontExit
            } else {
                bevy::window::ExitCondition::OnAllClosed
            },
            ..default()
        });
    let plugins = if headless {
        plugins.disable::<bevy::winit::WinitPlugin>()
    } else {
        plugins
    };
    let mut app = App::new();
    if headless {
        app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_millis(16),
        ));
    }
    app
        // Offline captures must wait for their render pipelines; counting
        // update frames alone can finish before asynchronous compilation.
        .add_plugins(plugins)
        // Screenshot batches must keep settling and reading back when another
        // window has focus; this setting belongs only to the offline reviewer.
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        })
        .insert_resource(Review {
            output,
            kinds,
            index: 0,
            roots: vec![],
            people: vec![],
            run_phase,
            stride_view,
            motion_view,
            cells: None,
            idle_view,
            canoe,
            trainer,
            uniform,
            idle_seconds: std::env::var("CRYSTAL_PEOPLE_REVIEW_IDLE_SECONDS")
                .ok()
                .map(|value| {
                    let seconds: f32 = value.parse().expect("idle seconds must be numeric");
                    assert!(
                        seconds.is_finite() && seconds >= 0.,
                        "idle seconds must be finite and nonnegative"
                    );
                    seconds
                })
                .unwrap_or(0.),
            bicycle,
            run_blend: std::env::var("CRYSTAL_PEOPLE_REVIEW_RUN_BLEND")
                .ok()
                .map(|value| {
                    let blend: f32 = value.parse().expect("review run blend must be numeric");
                    assert!(
                        blend.is_finite() && (0.0..=1.0).contains(&blend),
                        "review run blend must be from 0 to 1"
                    );
                    blend
                })
                .unwrap_or(0.0),
            run_weight: std::env::var("CRYSTAL_PEOPLE_REVIEW_RUN_WEIGHT")
                .ok()
                .map(|value| {
                    let weight: f32 = value.parse().expect("review run weight must be numeric");
                    assert!(
                        weight.is_finite() && (0.0..=1.0).contains(&weight),
                        "review run weight must be from 0 to 1"
                    );
                    weight
                })
                .unwrap_or(1.0),
            head_scale: std::env::var("CRYSTAL_PEOPLE_REVIEW_HEAD_SCALE")
                .ok()
                .map(|value| {
                    let scale: f32 = value.parse().expect("head scale must be a number");
                    assert!(
                        scale.is_finite() && (0.5..=1.0).contains(&scale),
                        "review head scale must be from 0.5 to 1.0"
                    );
                    scale
                }),
            hand_scale: std::env::var("CRYSTAL_PEOPLE_REVIEW_HAND_SCALE")
                .ok()
                .map(|value| {
                    let scale: f32 = value.parse().expect("hand scale must be a number");
                    assert!(
                        scale.is_finite() && (0.5..=1.0).contains(&scale),
                        "review hand scale must be from 0.5 to 1.0"
                    );
                    scale
                }),
            unlit: std::env::var_os("CRYSTAL_PEOPLE_REVIEW_UNLIT").is_some(),
            clay: std::env::var_os("CRYSTAL_PEOPLE_REVIEW_CLAY").is_some(),
            albedo_fill: std::env::var("CRYSTAL_PEOPLE_REVIEW_ALBEDO_FILL")
                .ok()
                .map(|value| {
                    let fill: f32 = value.parse().expect("albedo fill must be a number");
                    assert!(
                        fill.is_finite() && (0.0..=0.5).contains(&fill),
                        "albedo fill must be from 0.0 to 0.5"
                    );
                    fill
                }),
            gpu: default(),
            frame: 0,
            pending: false,
            blank_attempts: 0,
            drape_applied: false,
            skin_applied: false,
            result: default(),
        })
        .add_systems(Startup, setup)
        .add_systems(Update, capture);
    #[cfg(not(target_arch = "wasm32"))]
    crate::garment_drape_trial::live::register(&mut app);
    if std::env::var_os("CRYSTAL_PEOPLE_REVIEW_TRACE").is_some() {
        app.get_sub_app_mut(bevy::render::RenderApp)
            .expect("review requires the render app")
            .add_systems(
                bevy::render::Render,
                trace_render_state.in_set(bevy::render::RenderSystems::PostCleanup),
            );
    }
    let exit = app.run();
    if matches!(exit, AppExit::Success) {
        for path in expected {
            if !path.is_file() {
                eprintln!(
                    "NPC capture failed: renderer exited without {}",
                    path.display()
                );
                return AppExit::error();
            }
        }
    }
    exit
}

/// One bounded diagnostic snapshot from the render world, opt-in and confined
/// to the offline reviewer. It distinguishes missing camera/output extraction
/// from unfinished or failed pipelines without tracing gameplay or TUI paths.
fn trace_render_state(
    mut frame: Local<u32>,
    cameras: Query<(
        &bevy::render::camera::ExtractedCamera,
        Option<&bevy::render::view::ViewTarget>,
    )>,
    pipelines: Res<bevy::render::render_resource::PipelineCache>,
) {
    *frame += 1;
    if *frame != 30 {
        return;
    }
    use bevy::render::render_resource::CachedPipelineState;
    let mut counts = [0; 4];
    for pipeline in pipelines.pipelines() {
        counts[match &pipeline.state {
            CachedPipelineState::Queued => 0,
            CachedPipelineState::Creating(_) => 1,
            CachedPipelineState::Ok(_) => 2,
            CachedPipelineState::Err(_) => 3,
        }] += 1;
        if let CachedPipelineState::Err(error) = &pipeline.state {
            eprintln!("NPC review pipeline error: {error:?}");
        }
    }
    eprintln!(
        "NPC review pipelines queued={} creating={} ready={} errors={}; cameras={}",
        counts[0],
        counts[1],
        counts[2],
        counts[3],
        cameras.iter().count()
    );
    for (camera, view) in &cameras {
        eprintln!(
            "NPC review camera target={:?} size={:?} viewport={:?} view={} output={}",
            camera.target,
            camera.physical_target_size,
            camera.physical_viewport_size,
            view.is_some(),
            view.is_some_and(|view| view.out_texture().is_some())
        );
    }
}

fn single_view() -> Option<usize> {
    review_view("CRYSTAL_PEOPLE_REVIEW_SINGLE_VIEW")
}

fn review_view(variable: &str) -> Option<usize> {
    std::env::var(variable).ok().map(|value| {
        let view: usize = value.parse().expect("review view must be an integer");
        assert!(view < ORBIT_YAWS.len(), "review view must be from 0 to 7");
        assert!(
            std::env::var_os("CRYSTAL_PEOPLE_REVIEW_IMAGE_TARGET").is_some(),
            "review view requires the image target"
        );
        view
    })
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, review: Res<Review>) {
    // Diagnostic alternative to the window swapchain. It uses the same
    // camera, meshes and materials, and never changes production rendering.
    let detail = single_view().is_some();
    let canoe = review.canoe;
    let sheet_width = 4. * review.spacing();
    let region = std::env::var("CRYSTAL_PEOPLE_REVIEW_DETAIL")
        .ok()
        .map(|value| {
            assert!(
                matches!(
                    value.as_str(),
                    "feet" | "hands" | "head" | "hair" | "torso" | "garment"
                ),
                "supported detail regions are feet, hands, head, hair, torso and garment"
            );
            assert!(detail, "detail review requires a single image-target view");
            value
        });
    let feet = region.as_deref() == Some("feet");
    let hands = region.as_deref() == Some("hands");
    let head = matches!(region.as_deref(), Some("head" | "hair"));
    let close_up = feet || hands || head || matches!(region.as_deref(), Some("torso" | "garment"));
    let image = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_IMAGE_TARGET").map(|_| {
        let (width, height) = if detail {
            (1000, 1000)
        } else if all_angles() {
            (1600, 1050)
        } else {
            (1600, 600)
        };
        images.add(Image::new_target_texture(
            width,
            height,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            None,
        ))
    });
    let target = image
        .clone()
        .map(|handle| bevy::camera::RenderTarget::Image(handle.into()))
        .unwrap_or_default();
    commands.insert_resource(ReviewTarget(image));
    commands.spawn((
        (
            Camera3d::default(),
            Msaa::Off,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: if close_up {
                        0.62
                    } else if detail {
                        if canoe { 2.68 } else { 2.4 }
                    } else {
                        sheet_width
                    },
                    height: if close_up {
                        0.62
                    } else if detail {
                        if canoe { 2.68 } else { 2.4 }
                    } else if all_angles() {
                        sheet_width * (1050. / 1600.)
                    } else {
                        sheet_width * (600. / 1600.)
                    },
                },
                near: 0.1,
                far: 100.,
                ..OrthographicProjection::default_3d()
            }),
            if head {
                let target = Vec3::new(0., 1.15, 0.);
                Transform::from_translation(target + Vec3::new(0., 0.12, 8.))
                    .looking_at(target, Vec3::Y)
            } else if hands {
                let target = if canoe {
                    Vec3::new(0.18, 0.57, 0.18)
                } else if std::env::var_os("CRYSTAL_PEOPLE_REVIEW_BICYCLE").is_some() {
                    Vec3::new(0., 0.72, 0.25)
                } else {
                    Vec3::new(0., 0.48, 0.)
                };
                Transform::from_translation(target + Vec3::new(0., 1.2, 8.))
                    .looking_at(target, Vec3::Y)
            } else if feet {
                Transform::from_xyz(0., 2.5, 8.).looking_at(Vec3::new(0., 0.12, 0.), Vec3::Y)
            } else if canoe {
                let target = Vec3::new(0., 0.46, 0.);
                Transform::from_translation(target + Vec3::new(0., 3.6, 8.))
                    .looking_at(target, Vec3::Y)
            } else {
                let target_y = if all_angles() { 0.75 } else { 0.85 };
                Transform::from_xyz(0., target_y + 0.55, 8.)
                    .looking_at(Vec3::new(0., target_y, 0.), Vec3::Y)
            },
            Camera {
                clear_color: ClearColorConfig::Custom(Color::srgb(0.87, 0.86, 0.82)),
                ..default()
            },
            Tonemapping::None,
            DebandDither::Disabled,
        ),
        RenderLayers::layer(VOXEL_RENDER_LAYER),
        target,
    ));
    commands.spawn((
        (
            DirectionalLight {
                illuminance: 3000.,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(180., 320., 220.).looking_at(Vec3::ZERO, Vec3::Y),
        ),
        RenderLayers::layer(VOXEL_RENDER_LAYER),
    ));
}

/// Follow the posed source cage so child sizes and knee compression remain
/// framed. Source vertices keep before/after cameras identical when a prepared
/// surface or its skinning changes.
#[cfg(not(target_arch = "wasm32"))]
fn detail_frame(
    person: &Person,
    kind: CharacterKind,
    head: bool,
    transforms: &Query<&mut Transform, With<ModeledActor>>,
) -> (Transform, f32) {
    let rig = &person.rig;
    let look = crate::npc_appearance::look(kind);
    let hair = std::env::var("CRYSTAL_PEOPLE_REVIEW_DETAIL").as_deref() == Ok("hair");
    if !head && std::env::var_os("CRYSTAL_PEOPLE_REVIEW_FIXED_TORSO").is_some() {
        // Pose studies must not independently resize/recenter their subject.
        let target = Vec3::new(0., look.height * 0.66, 0.);
        return (
            Transform::from_translation(target + Vec3::new(0., 0.12, 8.))
                .looking_at(target, Vec3::Y),
            look.height * 0.50,
        );
    }
    let scale = Vec3::new(look.width, 1., 1.) * (look.height / rig.height);
    let yaw = ORBIT_YAWS[single_view().unwrap()];
    let rotation = Quat::from_rotation_y(yaw);
    let palette: Vec<_> = person
        .review_skin_palette(transforms)
        .iter()
        .map(Mat4::from_cols_array)
        .collect();
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for ((&p, ids), weights) in rig.mesh.positions.iter().zip(&rig.ids).zip(&rig.weights) {
        let head_weight: f32 = (0..4)
            .filter(|&i| ids[i] as usize == rig.head_joint)
            .map(|i| weights[i])
            .sum();
        let selected = if head {
            head_weight >= 0.5 || (hair && p[0].abs() < 0.5 && p[1] > 1.6)
        } else {
            p[0].abs() < 1.06 && (1.9..2.6).contains(&p[1])
        };
        if !selected {
            continue;
        }
        let posed: Vec3 = (0..4)
            .map(|i| palette[ids[i] as usize].transform_point3(Vec3::from_array(p)) * weights[i])
            .sum();
        let point = rotation * ((posed - Vec3::Y * rig.floor) * scale);
        min = min.min(point);
        max = max.max(point);
    }
    assert!(
        min.is_finite() && max.is_finite(),
        "detail needs a weighted source cage"
    );
    let target = (min + max) * 0.5;
    // Include crown shaping and fitted head accessories beyond the source cage.
    let (margin, padding) = if head { (1.30, 0.12) } else { (1.12, 0.04) };
    let span = ((max - min).max_element() * margin + padding).max(0.62);
    (
        Transform::from_translation(target + Vec3::new(0., 0.12, 8.)).looking_at(target, Vec3::Y),
        span,
    )
}

#[allow(clippy::too_many_arguments)]
fn capture(
    mut commands: Commands,
    mut review: ResMut<Review>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    windows: Query<Entity, With<PrimaryWindow>>,
    target: Res<ReviewTarget>,
    mut transforms: Query<&mut Transform, With<ModeledActor>>,
    mut cameras: Query<(&mut Transform, &mut Projection), (With<Camera3d>, Without<ModeledActor>)>,

    mut exit: MessageWriter<AppExit>,
) {
    let completed = review.result.lock().unwrap().take();
    if let Some(result) = completed {
        match result {
            Ok(CaptureOutcome::Blank) if review.blank_attempts < 60 => {
                review.blank_attempts += 1;
                review.pending = false;
                review.frame = 0;
                return;
            }
            Ok(CaptureOutcome::Blank) => {
                eprintln!("NPC capture failed: renderer remained blank after 60 retries");
                exit.write(AppExit::error());
                return;
            }
            Err(error) => {
                eprintln!("NPC capture failed: {error}");
                exit.write(AppExit::error());
                return;
            }
            Ok(CaptureOutcome::Saved) => {}
        }
        for root in review.roots.drain(..) {
            commands.entity(root).despawn();
        }
        review.people.clear();
        review.index += 1;
        review.drape_applied = false;
        review.skin_applied = false;
        review.pending = false;
        review.frame = 0;
        review.blank_attempts = 0;
    }
    if review.index == review.kinds.len() {
        exit.write(AppExit::Success);
        return;
    }
    // Sample one stride at a fixed angle on the eight-cell sheet. A mounted
    // prop must receive the same phase as the skin in its cell.
    let run_phase = review.run_phase;
    let step = if review.stride_view.is_some() {
        std::f32::consts::TAU / ORBIT_YAWS.len() as f32
    } else {
        0.
    };
    let phase = |index: usize| run_phase.unwrap_or(0.) + step * index as f32;
    let motion_view = review.motion_view;
    if review.roots.is_empty() {
        let kind = review.kinds[review.index];
        review.cells = motion_view.map(|(_, sequence)| sequence.sample(kind));
    }
    let cells = review.cells;
    let idle_view = review.idle_view;
    let start_seconds = review.idle_seconds;
    let seconds = |i: usize| {
        start_seconds + if let Some(samples) = &cells {
            samples[i].seconds
        } else if idle_view.is_some() {
            i as f32 * 0.25
        } else {
            0.
        }
    };
    if review.roots.is_empty() {
        let kind = review.kinds[review.index];
        let look = crate::npc_appearance::look(kind);
        let rig = crate::open_people::get(look.base)
            .expect("review requires the external rig")
            .clone();
        let scale = look.height / rig.height;
        let bicycle = review.bicycle || kind == CharacterKind::Biker;
        let bike = bicycle.then(|| {
            let frame = crate::bicycle::mesh(look.base == "human-female");
            let paint = materials.add(StandardMaterial {
                perceptual_roughness: 0.88,
                ..default()
            });
            (meshes.add(frame.into_mesh()), crate::bicycle::BikeMeshes::new(&mut meshes), paint)
        });
        let boat = review.canoe.then(|| {
            let paint = materials.add(StandardMaterial {
                perceptual_roughness: 0.88,
                reflectance: 0.14,
                ..default()
            });
            let parts = crate::new_bark_actors::canoe::BoatMeshes::new(&mut meshes, &paint);
            // A level reference surface exposes the exact point at which
            // the blade enters and leaves the water.
            let surface = meshes.add(Plane3d::default().mesh().size(2.84, 2.84));
            let water = materials.add(StandardMaterial {
                base_color: Color::srgb(0.18, 0.50, 0.58),
                perceptual_roughness: 0.65,
                ..default()
            });
            (parts, surface, water)
        });
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        let angles: &[f32] = if all_angles() || single_view().is_some() {
            &ORBIT_YAWS
        } else {
            &[0., -FRAC_PI_4, -FRAC_PI_2, PI]
        };
        let mut flight = crate::battle_view::trainers::release::Flight::default();
        let ball = matches!(motion_view, Some((_, Sequence::Throw)))
            .then(|| crate::battle_view::trainers::release::Ball::new(&mut meshes, &mut materials));
        for (i, yaw) in angles.iter().copied().enumerate() {
            let yaw = review.stride_view.or(idle_view).map_or(yaw, |view| ORBIT_YAWS[view]);
            let (yaw, trainer) = if let (Some((view, _)), Some(samples)) = (motion_view, &cells) {
                (ORBIT_YAWS[view] + samples[i].yaw, samples[i].frame.pose)
            } else {
                (yaw, review.trainer)
            };
            let single = single_view();
            if single.is_some_and(|view| view != i) {
                continue;
            }
            let spacing = review.spacing();
            let x = if single.is_some() { 0. } else { (i % 4) as f32 - 1.5 } * spacing;
            let row = if review.canoe { 2.075 } else { spacing * (1050. / 1600.) };
            let y = if !all_angles() { 0. } else if i < 4 { row } else { -row };
            let sample = cells.as_ref().map(|cells| cells[i].frame);
            let canoe = sample.map_or(review.canoe, |frame| frame.afloat.is_some());
            let bicycle = sample.map_or(bicycle, |frame| frame.ride.is_some());
            let bench = if canoe { crate::bicycle::PaddleStroke::BENCH_HEIGHT } else { 0. };
            let strength = if run_phase.is_some() { review.run_weight } else { 0. };
            let lift = sample.and_then(|frame| frame.hop).map_or(0., |(_, arc)| 0.32 * arc);
            let mut transform = Transform::from_xyz(x, y + bench + lift, 0.)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::new(scale * look.width, scale, scale));
            let afloat = canoe.then(|| {
                let stroke = sample.and_then(|frame| frame.afloat).unwrap_or_else(|| {
                    crate::bicycle::PaddleStroke::sample(phase(i), strength)
                });
                stroke.float_rider(&mut transform, 1.);
                stroke
            });
            let ride = sample.and_then(|frame| frame.ride).unwrap_or_else(|| {
                run_phase.map_or_else(crate::bicycle::Ride::default, |_| {
                    crate::bicycle::Ride::at_phase(phase(i))
                })
            });
            if bicycle {
                ride.align(&mut transform, crate::bicycle::frame_scale(kind), None);
            }
            let root = commands.spawn((Visibility::default(), transform)).id();
            let uniform = review.uniform;
            let field = FieldPresentation {
                seconds: seconds(i),
                trainer,
                ride,
                ..default()
            };
            let mut person = review.gpu.spawn_on_layer(
                look.base,
                kind,
                rig.clone(),
                root,
                false,
                bicycle,
                uniform,
                None,
                VOXEL_RENDER_LAYER,
                field,
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut binds,
            );
            if let Some(ball) = &ball
                && let Some(progress) = trainer.and_then(TrainerPose::release_progress)
                && let Some(pose) = flight.sample(&person, progress, None, false)
            {
                let entity = ball.spawn(&mut commands, root, VOXEL_RENDER_LAYER);
                commands.entity(entity).insert((pose, Visibility::Inherited));
            }
            let landing = cells.as_ref().and_then(|cells| cells[i].landing);
            if let Some((parts, surface, water)) = &boat
                && (afloat.is_some() || landing.is_some())
            {
                if let Some(frame) = afloat {
                    let boarding = cells.as_ref().and_then(|cells| cells[i].boarding);
                    parts.review(&mut commands, root, &mut person, frame, boarding, &mut materials);
                } else if let Some(landing) = landing {
                    parts.review_landing(&mut commands, root, person.model_scale, landing, &mut materials);
                }
                let plane = commands.spawn((
                    Mesh3d(surface.clone()),
                    MeshMaterial3d(water.clone()),
                    Transform::from_xyz(x, y, 0.),
                    RenderLayers::layer(VOXEL_RENDER_LAYER),
                )).id();
                review.roots.push(plane);
            } else if let Some((frame, parts, paint)) = bike.as_ref()
                && let Some((mounted, opacity)) = cells.as_ref().map_or(Some((ride, 1.)), |cells| cells[i].bike())
            {
                person.bicycle = bicycle.then_some(ride);
                let entity = commands
                    .spawn((
                        Mesh3d(frame.clone()),
                        MeshMaterial3d(paint.clone()),
                        Transform::from_scale(person.model_scale.recip() * person.bike_scale),
                        RenderLayers::layer(VOXEL_RENDER_LAYER),
                    ))
                    .id();
                commands.entity(root).add_child(entity);
                let mut mechanism = parts.spawn(&mut commands, paint.clone(), entity, mounted);
                mechanism.show(&mut commands, &mut materials, opacity);
            }
            review.people.push(person);
            review.roots.push(root);
        }
        // Albedo-only diagnostic separates painting/UV defects from lighting.
        // Production materials remain unchanged outside this offline reviewer.
        if review.clay {
            for (_, material) in materials.iter_mut() {
                if material.base_color_texture.is_some() {
                    material.base_color_texture = None;
                    material.base_color = Color::srgb(0.65, 0.65, 0.65);
                    material.emissive_texture = None;
                    material.emissive = LinearRgba::BLACK;
                }
            }
        }
        if review.unlit {
            for (_, material) in materials.iter_mut() {
                material.unlit = true;
            }
        }
        // Small painted-color fill retains directional depth, unlike the
        // rejected unlit trial. Restrict this experiment to textured bodies;
        // untextured hats/props keep their ordinary lighting and vertex color.
        if let Some(fill) = review.albedo_fill {
            for (_, material) in materials.iter_mut() {
                if material.base_color_texture.is_some() {
                    material.emissive_texture = material.base_color_texture.clone();
                    material.emissive = LinearRgba::new(fill, fill, fill, 1.);
                }
            }
        }
    }
    let run_weight = review.run_weight;
    let run_blend = review.run_blend;
    let head_scale = review.head_scale;
    let hand_scale = review.hand_scale;
    let texture_key = crate::npc_appearance::look(review.kinds[review.index]).texture_key;
    let kind = review.kinds[review.index];
    let region = std::env::var("CRYSTAL_PEOPLE_REVIEW_DETAIL").unwrap_or_default();
    let frame_detail =
        review.frame > 0 && matches!(region.as_str(), "head" | "hair" | "torso" | "garment");
    let export_pose = review.frame == 29;
    for (index, person) in review.people.iter_mut().enumerate() {
        person.run_blend = run_blend;
        // Optional diagnostic samples the actual production update rather
        // than duplicating the animation or skin-palette implementation.
        // The ordinary capture immediately restores its requested pose.
        #[cfg(not(target_arch = "wasm32"))]
        if export_pose
            && index == 0
            && std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_RUN_SWEEP").is_some()
        {
            let directory = std::path::PathBuf::from(
                std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_MESHES")
                    .expect("run sweep needs mesh export directory"),
            );
            let mut samples = Vec::new();
            for weight in [1.0, 0.85, 0.70, 0.55] {
                for step in 0..32 {
                    person.update(
                        step as f32 / 32.0 * std::f32::consts::TAU,
                        weight,
                        0.0,
                        &mut transforms,
                    );
                    samples.push(serde_json::json!({
                        "weight": weight, "step": step, "steps": 32,
                        "palette": person.review_skin_palette(&transforms),
                    }));
                }
            }
            std::fs::write(
                directory.join(format!("{texture_key}.run-sweep.json")),
                serde_json::to_vec(&samples).expect("encode run sweep"),
            )
            .expect("write run sweep");
        }
        // Every capture must drive the production animation/proportion
        // path, including plain Idle without experimental overrides.
        if let Some(samples) = &cells {
            samples[index].apply(person, seconds(index), &mut transforms);
        } else {
            person.update(
                phase(index),
                if run_phase.is_some() { run_weight } else { 0. },
                seconds(index),
                &mut transforms,
            );
        }
        if let Some(scale) = head_scale {
            person.review_head_scale(scale, &mut transforms);
        }
        if let Some(scale) = hand_scale {
            person.review_hand_scale(scale, &mut transforms);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if index == 0 && frame_detail {
            let (frame, span) = if region == "garment" {
                // Use physical height, not the current hem/leg bounds. Before
                // and candidate poses therefore keep exactly the same camera.
                let height = crate::npc_appearance::look(kind).height;
                let target = Vec3::new(0., height * 0.34, 0.);
                (
                    Transform::from_translation(target + Vec3::new(0., 0.12, 8.))
                        .looking_at(target, Vec3::Y),
                    height * 0.74,
                )
            } else {
                detail_frame(
                    person,
                    kind,
                    matches!(region.as_str(), "head" | "hair"),
                    &transforms,
                )
            };
            let (mut transform, mut projection) =
                cameras.single_mut().expect("detail review camera");
            *transform = frame;
            if let Projection::Orthographic(ortho) = &mut *projection {
                ortho.scaling_mode = ScalingMode::Fixed {
                    width: span,
                    height: span,
                };
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if export_pose && index == 0 {
            if let Some(directory) = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_MESHES") {
                let palette = person.review_skin_palette(&transforms);
                std::fs::write(
                    std::path::PathBuf::from(directory).join(format!("{texture_key}.pose.json")),
                    serde_json::to_vec(&palette).expect("encode review palette"),
                )
                .expect("write review palette");
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if !review.skin_applied
        && review.frame >= 3
        && std::env::var_os("CRYSTAL_PEOPLE_REVIEW_DQ_SKIN").is_some()
    {
        assert!(
            std::env::var_os("CRYSTAL_PEOPLE_REVIEW_DRAPE_TRIAL").is_none(),
            "frozen DQ and garment trials must be reviewed separately"
        );
        let person = &review.people[0];
        let palette: Vec<_> = person
            .review_skin_palette(&transforms)
            .iter()
            .map(Mat4::from_cols_array)
            .collect();
        review.gpu.review_frozen_arm_skin(
            review.kinds[review.index],
            &person.rig,
            &palette,
            &mut meshes,
        );
        review.skin_applied = true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if !review.drape_applied
        && review.frame >= 3
        && !crate::garment_drape_trial::live::enabled()
        && std::env::var_os("CRYSTAL_PEOPLE_REVIEW_DRAPE_TRIAL").is_some()
    {
        let person = &review.people[0];
        let palette: Vec<_> = person
            .review_skin_palette(&transforms)
            .iter()
            .map(Mat4::from_cols_array)
            .collect();
        if let Some(directory) = std::env::var_os("CRYSTAL_PEOPLE_REVIEW_EXPORT_MESHES") {
            std::fs::write(
                std::path::PathBuf::from(directory).join(format!("{texture_key}.pose.json")),
                serde_json::to_vec(&person.review_skin_palette(&transforms))
                    .expect("encode trial palette"),
            )
            .expect("write trial palette before validation");
        }
        review.gpu.review_frozen_drape(
            review.kinds[review.index],
            &person.rig,
            &palette,
            &mut meshes,
        );
        review.drape_applied = true;
    }
    review.frame += 1;
    if review.pending || review.frame < 30 {
        return;
    }
    let key = crate::npc_appearance::look(review.kinds[review.index]).texture_key;
    let path = review.output.join(format!("{key}.png"));
    let completion = review.result.clone();
    let screenshot = if let Some(image) = &target.0 {
        Screenshot::image(image.clone())
    } else {
        let Ok(window) = windows.single() else {
            return;
        };
        Screenshot::window(window)
    };
    commands
        .spawn(screenshot)
        .observe(move |event: On<ScreenshotCaptured>| {
            let result = event
                .image
                .clone()
                .try_into_dynamic()
                .map_err(|e| e.to_string())
                .and_then(|im| {
                    let pixels = im.to_rgb8();
                    // Reject black frames and a lone camera clear color alike.
                    // This only filters unusable flat captures; all model
                    // fitting and art-direction checks still require review.
                    let first = pixels.get_pixel(0, 0).0;
                    if pixels.pixels().all(|pixel| pixel.0 == first) {
                        return Ok(CaptureOutcome::Blank);
                    }
                    pixels.save(&path).map_err(|e| e.to_string())?;
                    Ok(CaptureOutcome::Saved)
                });
            *completion.lock().unwrap() = Some(result);
        });
    review.pending = true;
}
