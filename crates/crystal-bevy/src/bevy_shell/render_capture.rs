//! Automated captures share a GPU session and finish on readback, not a timer.
use super::*;
// Location-test startup is also available in local browser builds.
use bevy::platform::time::Instant;
use std::sync::{Arc, Mutex};

fn image_capture_target(value: Option<&str>, live: bool) -> Result<bool> {
    match value {
        None => Ok(!live && !cfg!(target_arch = "wasm32")),
        Some("image") => Ok(true),
        Some("window") => Ok(false),
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_CAPTURE_TARGET must be window or image"),
    }
}

pub(super) fn requested_image_target(live: bool) -> Result<bool> {
    match std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_TARGET") {
        Ok(value) => image_capture_target(Some(&value), live),
        Err(std::env::VarError::NotPresent) => image_capture_target(None, live),
        Err(_) => anyhow::bail!("CRYSTAL_RENDER_TEST_CAPTURE_TARGET must be window or image"),
    }
}

type Completion = Arc<Mutex<Option<Result<(), String>>>>;

// Only passive, paired visual verification holds simulation. Live reviews,
// movement and same-view temporal checks keep the production clock running.
#[derive(Resource, Default)]
pub(super) struct PairedCaptureHold {
    pub(super) frozen: bool,
}

#[derive(Resource)]
struct EntryFrameHold {
    after: u16,
    held: bool,
    throw_frame: bool,
}

fn requested_entry_after(value: Option<&str>) -> Result<Option<u16>> {
    value
        .map(|value| {
            let frame: u16 = value
                .parse()
                .context("entry hold must be an integer source frame")?;
            anyhow::ensure!((2..=180).contains(&frame), "entry hold frame must be 2–180");
            Ok(frame)
        })
        .transpose()
}

fn install_entry_hold(app: &mut App, after: Option<u16>) {
    if let Some(after) = after {
        app.insert_resource(EntryFrameHold { after, held: false, throw_frame: false })
            .add_systems(
                PreUpdate,
                hold_presented_entry
                    .after(bevy::input::InputSystems)
                    .before(super::render_walk::drive),
            );
    }
}

fn install_throw_hold(app: &mut App, frame: Option<u16>) {
    if let Some(after) = frame {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1. / 60.)))
            .insert_resource(EntryFrameHold { after, held: false, throw_frame: true })
            .add_systems(PreUpdate, hold_presented_entry.after(bevy::input::InputSystems).before(super::render_walk::drive));
    }
}

fn hold_presented_entry(
    mut request: ResMut<EntryFrameHold>,
    runtime: Res<BevyRuntimeShell>,
    battle: Option<Res<crystal_render_api::VisualBattleFrame>>,
    mut walk: Option<ResMut<super::render_walk::RenderWalk>>,
    mut hold: ResMut<PairedCaptureHold>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    if request.held {
        return;
    }
    let Some(walk) = walk.as_mut() else {
        eprintln!("entry capture requires --walk and ordinary production input");
        exit.write(AppExit::error());
        return;
    };
    if request.throw_frame {
        let Some(animation) = runtime.visible_trainer_exit_animation.as_ref().filter(|a|
            walk.started() && a.send_out_after && a.side == crate::core::battle::turn::BattleSide::Player)
        else { return; };
        if u16::from(animation.frame) != request.after { return; }
        let expected = f32::from(animation.frame) / f32::from(animation.total_frames().saturating_sub(1).max(1));
        if !battle.as_ref().is_some_and(|frame| frame.active && !frame.use_source_scene
            && frame.trainers[0].as_ref().is_some_and(|t| t.visible && t.release_progress == Some(expected))) {
            return;
        }
        eprintln!("trainer release native hold: frame={} fraction={expected}", animation.frame);
    } else {
        let Some(transition) = runtime.visible_battle_transition.filter(|_| walk.started()) else { return; };
        if request.after >= northstar_transition::duration(&runtime,&transition) {
            eprintln!("entry hold lies beyond this source transition");
            exit.write(AppExit::error());
            return;
        }
        if transition.frame < request.after { return; }
    }
    // Pin the actually observed frame; never manufacture or rewind the clock.
    if let Err(error) = walk.hold_for_source_capture() {
        eprintln!("entry capture could not pin its source frame: {error:#}");
        exit.write(AppExit::error());
        return;
    }
    request.held = true;
    keys.reset_all();
    hold.frozen = true;
    virtual_time.pause();
}

#[derive(Resource)]
struct SendOutFrameHold {
    target: u8,
    held: Option<HeldSendOut>,
}

struct HeldSendOut {
    animation: VisibleSendOutAnimation,
    presented: crystal_render_api::VisualBattleFrame,
    checksum: StateChecksum,
    lcd_frame: u64,
}

fn requested_send_out_frame(value: Option<&str>) -> Result<Option<u8>> {
    match value {
        None => Ok(None),
        Some("4") => Ok(Some(4)),
        Some("5") => Ok(Some(5)),
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_HOLD_SEND_OUT_FRAME must be 4 or 5"),
    }
}

fn presented_send_out_matches(
    target: u8,
    animation: Option<&VisibleSendOutAnimation>,
    frame: &crystal_render_api::VisualBattleFrame,
) -> bool {
    let Some(animation) = animation else {
        return false;
    };
    let side = if animation.side == crate::core::battle::turn::BattleSide::Player {
        VisualBattleSide::Player
    } else {
        VisualBattleSide::Enemy
    };
    animation.frame == target
        && frame.active
        && !frame.use_source_scene
        && frame.validate().is_ok()
        && frame
            .source
            .as_ref()
            .is_some_and(|source| source.frame == u16::from(target))
        && frame.cues.iter().any(|cue| {
            cue.kind == VisualBattleCueKind::SendOut
                && cue.side == side
                && cue.move_id.as_ref() == "SEND_OUT"
        })
}

fn install_send_out_hold(app: &mut App, target: Option<u8>) {
    if let Some(target) = target {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(SendOutFrameHold { target, held: None })
        .add_systems(
            PreUpdate,
            hold_presented_send_out
                .after(bevy::input::InputSystems)
                .before(super::render_walk::drive),
        );
    }
}

fn hold_presented_send_out(
    mut request: ResMut<SendOutFrameHold>,
    runtime: Res<BevyRuntimeShell>,
    frame: Res<crystal_render_api::VisualBattleFrame>,
    mut walk: Option<ResMut<super::render_walk::RenderWalk>>,
    mut hold: ResMut<PairedCaptureHold>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    if request.held.is_some() {
        return;
    }
    let Some(walk) = walk.as_mut() else {
        eprintln!("send-out capture requires --walk and an ordinary input route");
        exit.write(AppExit::error());
        return;
    };
    if !walk.started()
        || !presented_send_out_matches(
            request.target,
            runtime.visible_send_out_animation.as_ref(),
            &frame,
        )
    {
        return;
    }
    let pinned = (|| -> Result<HeldSendOut> {
        walk.hold_for_source_capture()?;
        Ok(HeldSendOut {
            animation: runtime.visible_send_out_animation.as_ref().unwrap().clone(),
            presented: frame.clone(),
            checksum: runtime.shell.snapshot()?.state_checksum,
            lcd_frame: runtime.lcd_animation_frame,
        })
    })();
    match pinned {
        Ok(pinned) => {
            request.held = Some(pinned);
            keys.reset_all();
            hold.frozen = true;
            virtual_time.pause();
        }
        Err(error) => {
            eprintln!("send-out capture could not pin its presented state: {error:#}");
            exit.write(AppExit::error());
        }
    }
}

#[derive(PartialEq)]
pub(super) struct PairedState {
    checksum: StateChecksum,
    lcd_frame: u64,
    actors: Vec<crystal_render_api::VisualActor>,
}

#[derive(Default)]
struct StablePairedState {
    last: Option<PairedState>,
    repetitions: u8,
}
impl StablePairedState {
    fn observe(&mut self, state: PairedState) -> Option<PairedState> {
        self.repetitions = if self.last.as_ref() == Some(&state) {
            self.repetitions.saturating_add(1)
        } else {
            1
        };
        if self.repetitions >= 3 {
            self.last = None;
            Some(state)
        } else {
            self.last = Some(state);
            None
        }
    }
}

pub(super) fn paired_state(
    runtime: &BevyRuntimeShell,
    frame: &crystal_render_api::VisualWorldFrame,
) -> Result<PairedState> {
    Ok(PairedState {
        checksum: runtime.shell.snapshot()?.state_checksum,
        lcd_frame: runtime.lcd_animation_frame,
        // The 3D Surf mount has no separate counterpart in the classic view.
        actors: frame
            .actors
            .iter()
            .filter(|actor| actor.id != crystal_render_api::VisualActorId::SurfMount)
            .cloned()
            .collect(),
    })
}

// Startup and post-route readback have independent bounded waits. A finite
// ordinary input route can include long battles/credits and owns its duration.
fn capture_timeout_elapsed(
    startup: Instant,
    readback_started: &mut Option<Instant>,
    route: Option<(bool, bool)>,
    now: Instant,
) -> Option<std::time::Duration> {
    match route {
        Some((true, false)) => None,
        Some((true, true)) => Some(now.duration_since(*readback_started.get_or_insert(now))),
        _ => Some(now.duration_since(startup)),
    }
}

#[test]
fn capture_deadline_gives_a_long_completed_route_its_full_readback_window() {
    let startup = Instant::now();
    let later = startup + std::time::Duration::from_secs(500);
    let mut readback = None;
    assert_eq!(
        capture_timeout_elapsed(startup, &mut readback, Some((true, false)), later),
        None
    );
    assert_eq!(
        capture_timeout_elapsed(startup, &mut readback, Some((true, true)), later),
        Some(std::time::Duration::ZERO)
    );
    assert_eq!(
        capture_timeout_elapsed(
            startup,
            &mut readback,
            Some((true, true)),
            later + std::time::Duration::from_secs(61)
        ),
        Some(std::time::Duration::from_secs(61))
    );
}

#[test]
fn capture_deadline_still_bounds_static_and_unstarted_route_startup() {
    let startup = Instant::now();
    let later = startup + std::time::Duration::from_secs(61);
    for route in [None, Some((false, false))] {
        let mut readback = None;
        assert_eq!(
            capture_timeout_elapsed(startup, &mut readback, route, later),
            Some(std::time::Duration::from_secs(61))
        );
        assert!(readback.is_none());
    }
}

// GPU readback, not scene/entity status alone, must show the world. A
// partial frame can already contain trees and an animated actor while the
// central floor and foreground are still the clear target. Inspect those
// regions independently, not just a whole-frame color histogram.
#[derive(Clone, Copy, Debug)]
struct WorldRegionCoverage {
    coarse: f32,
    detail: f32,
}

fn world_region_coverage(
    image: &image::RgbImage,
    [x0, y0, x1, y1]: [u32; 4],
) -> WorldRegionCoverage {
    let mut bins = [0u32; 4096];
    let mut samples = 0u32;
    let mut edges = 0u32;
    let mut detail = 0u32;
    for y in (y0 + 4..y1).step_by(8) {
        for x in (x0 + 4..x1).step_by(8) {
            let [r, g, b] = image.get_pixel(x, y).0;
            let index = ((r as usize >> 4) << 8) | ((g as usize >> 4) << 4) | (b as usize >> 4);
            bins[index] += 1;
            samples += 1;
            for (nx, ny) in [(x + 8, y), (x, y + 8)] {
                if nx >= x1 || ny >= y1 {
                    continue;
                }
                let [nr, ng, nb] = image.get_pixel(nx, ny).0;
                // Small spatial changes reveal material detail in a low-
                // contrast snow or ice surface. Pure fine-bin diversity alone
                // would also admit a smooth empty sky/clear-target gradient.
                detail += u32::from(r.abs_diff(nr).max(g.abs_diff(ng)).max(b.abs_diff(nb)) >= 3);
                edges += 1;
            }
        }
    }
    let dominant = bins.into_iter().max().unwrap_or(0);
    WorldRegionCoverage {
        coarse: 1. - dominant as f32 / samples.max(1) as f32,
        detail: detail as f32 / edges.max(1) as f32,
    }
}

fn world_coverage(image: &image::RgbImage) -> Result<f32, String> {
    let (w, h) = image.dimensions();
    if w < 640 || h < 576 {
        return Err(format!("target too small: {w}x{h}"));
    }
    let whole = world_region_coverage(image, [0, 0, w, h]);
    let center = world_region_coverage(image, [w / 4, h / 4, 3 * w / 4, 3 * h / 4]);
    let lower = world_region_coverage(image, [0, h / 2, w, h]);
    // Actual partial Gym frames: whole .211, center .050, lower .084.
    // Full native readbacks: whole .759, center .663, lower .607.
    // The outline pass can finish before the terrain material. At the
    // Baptism headwaters that gave .117 whole coverage and .172 detail
    // for several consecutive frames of silhouettes on a clear target.
    // Require broader spatial detail on near-monochrome frames. Snow and
    // ice can sit entirely in one color bin and still have textured ground.
    let region_ready = |region: WorldRegionCoverage| region.coarse >= 0.12 || region.detail >= 0.14;
    if !region_ready(center)
        || !region_ready(lower)
        || (whole.coarse < 0.18 && whole.detail < 0.25)
    {
        return Err(format!(
            "incomplete world GPU target: whole {:.1}%/{:.1}%, center {:.1}%/{:.1}%, lower {:.1}%/{:.1}% (coarse/detail)",
            whole.coarse * 100., whole.detail * 100.,
            center.coarse * 100., center.detail * 100.,
            lower.coarse * 100., lower.detail * 100.,
        ));
    }
    Ok(whole.coarse)
}

// Unlike field coverage, modeled battle HUD occupies both top and bottom.
// Sample only two combatant-side arena regions and the near ground below
// them, never the bright UI, waterfall alone, or a floating shadow/effect.
// Actual Kettlurk readbacks with absent terrain: lower .000-.056/.000-.054;
// complete same-camera readbacks: lower .53-.54/.79-.81.
fn battle_arena_coverage(image: &image::RgbImage) -> Result<f32, String> {
    let (w, h) = image.dimensions();
    if w < 640 || h < 576 {
        return Err(format!("battle target too small: {w}x{h}"));
    }
    let left = world_region_coverage(image, [w / 4, h * 30 / 100, w / 2, h * 58 / 100]);
    let right = world_region_coverage(image, [w / 2, h * 30 / 100, 3 * w / 4, h * 58 / 100]);
    let floor = world_region_coverage(image, [w / 4, h * 58 / 100, 3 * w / 4, h * 70 / 100]);
    let ready = |region: WorldRegionCoverage| region.coarse >= 0.12 || region.detail >= 0.14;
    if !ready(left) || !ready(right) || !ready(floor) {
        return Err(format!(
            "incomplete battle GPU arena: left {:.1}%/{:.1}%, right {:.1}%/{:.1}%, near ground {:.1}%/{:.1}% (coarse/detail)",
            left.coarse * 100., left.detail * 100., right.coarse * 100., right.detail * 100.,
            floor.coarse * 100., floor.detail * 100.,
        ));
    }
    Ok(floor.coarse)
}

// Opt-in, exact 1024x576 MnDevilsKettle Kettlurk mirror recording fixture.
// These are the independently checked actual native body regions, not a
// general color/visibility heuristic for other models or ordinary gameplay.
fn kettlurk_mirror_body_coverage(image: &image::RgbImage) -> Result<(), String> {
    let (w, h) = image.dimensions();
    if (w, h) != (1024, 576) {
        return Err(format!("Kettlurk mirror GPU fixture target must be 1024x576, got {w}x{h}"));
    }
    let fraction = |[x0, y0, x1, y1]: [u32; 4]| {
        let mut count = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b] = image.get_pixel(x, y).0.map(u16::from);
                if b >= g + 10 && b >= r + 30 && g >= r + 12 && b >= 70 {
                    count += 1;
                }
            }
        }
        count as f32 / ((x1 - x0) * (y1 - y0)) as f32
    };
    let left = fraction([335, 267, 490, 345]);
    let right = fraction([540, 250, 700, 320]);
    // A real failed 1024x576 native idle frame had no model color pass
    // but a blue blanket over the arena: both old body masks were >99.9%
    // and the unoccupied near-floor control region was 100% blue. For
    // 255 body-visible frames from the same exact idle/action capture,
    // this floor region was 0..0.204% blue, including action effects.
    // Only this exact mirror diagnostic uses a conservative 10% ceiling.
    let near_floor = fraction([256, 350, 768, 400]);
    if left < 0.12 || right < 0.12 || near_floor > 0.10 {
        return Err(format!(
            "incomplete Kettlurk mirror body GPU target: left {:.1}%, right {:.1}%, near-floor blue {:.1}% (each body >=12%, floor <=10%)",
            left * 100., right * 100., near_floor * 100.,
        ));
    }
    Ok(())
}

fn recording_battle_gpu_coverage(image: &image::RgbImage, kettlurk_mirror: bool) -> Result<f32, String> {
    let arena = battle_arena_coverage(image)?;
    if kettlurk_mirror {
        kettlurk_mirror_body_coverage(image)?;
    }
    Ok(arena)
}

fn kettlurk_mirror_source_ready(frame: &crystal_render_api::VisualBattleFrame) -> bool {
    frame.active && !frame.use_source_scene && frame.map_id.as_ref() == "MnDevilsKettle"
        && frame.doubles.is_none()
        && frame.battlers.iter().all(|b| b.as_ref().is_some_and(|b|
            b.visible && b.species_id.as_ref() == "KETTLURK"))
}

const RECORDING_READY_READBACKS: u8 = 3;

#[derive(Default)]
struct RecordingWorldWarmup {
    started: Option<Instant>,
    requested: bool,
    accepted: bool,
    ready_readbacks: u8,
    completion: Arc<Mutex<Option<Result<f32, String>>>>,
}

impl RecordingWorldWarmup {
    // Reset the channel too: a previously submitted asynchronous screenshot
    // may complete after a target resize or a new terrain/profile warmup.
    fn invalidate(&mut self) {
        *self = Self {
            started: self.started,
            ..Default::default()
        };
    }

    fn observe_readback(&mut self, result: Result<f32, String>) {
        self.observe_readback_for(result, "world");
    }

    fn observe_readback_for(&mut self, result: Result<f32, String>, surface: &str) {
        self.requested = false;
        match result {
            Ok(coverage) => {
                self.ready_readbacks = (self.ready_readbacks + 1).min(RECORDING_READY_READBACKS);
                self.accepted = self.ready_readbacks == RECORDING_READY_READBACKS;
                println!(
                    "recording warmup verified actual {surface} GPU image {}/{} ({:.1}% non-dominant color coverage)",
                    self.ready_readbacks, RECORDING_READY_READBACKS, coverage * 100.
                );
            }
            Err(error) => {
                eprintln!("recording warmup retry: {error}");
                self.ready_readbacks = 0;
                self.accepted = false;
            }
        }
    }
}

#[derive(Resource)]
pub(super) struct Capture {
    path: PathBuf,
    second: Option<PathBuf>,
    same_second_view: bool,
    partner_hop: Option<std::ops::Range<f32>>,
    frame: u32,
    requested: bool,
    completion: Completion,
    started: Instant,
    timeout_seconds: u64,
    route_readback_started: Option<Instant>,
    live: bool,
    idle: bool,
    first_path: PathBuf,
    second_path: Option<PathBuf>,
    request_path: PathBuf,
    previous: Option<(String, image::RgbImage)>,
    identity: String,
    image_target_mode: bool,
    recording_target_only: bool,
    recording_world_warmup: Option<RecordingWorldWarmup>,
    recording_battle_warmup: Option<RecordingWorldWarmup>,
    recording_kettlurk_mirror: bool,
    recording_persistent_mirror: bool,
    preserve_alpha: bool,
    image_target: Option<bevy::camera::ImageRenderTarget>,
    image_size: UVec2,
    paired_state: Option<PairedState>,
    // Keep the complete 3D roster, including any mount, for visual diagnostics.
    world_actor_sources: Option<serde_json::Value>,
    paired_stability: StablePairedState,
}

pub(super) fn install(
    app: &mut App,
    path: PathBuf,
    second: Option<PathBuf>,
    live: bool,
    partner_walk: bool,
) -> Result<()> {
    if let Ok(value) = std::env::var("CRYSTAL_RENDER_TEST_CAMERA") {
        let camera = parse_camera_request(&value)?;
        app.add_systems(
            Startup,
            move |mut settings: ResMut<crystal_voxel_view::VoxelViewSettings>| {
                settings.camera = camera;
            },
        );
    }
    if let Ok(value) = std::env::var("CRYSTAL_RENDER_TEST_FOV_DEGREES") {
        let degrees = value
            .parse::<f32>()
            .context("capture field of view must be a number")?;
        anyhow::ensure!(
            degrees.is_finite() && (30. ..=120.).contains(&degrees),
            "capture field of view must be between 30 and 120 degrees"
        );
        // Tall landmark QA can widen only the active 3D capture camera.
        // Production controls, the paired 2D camera and game state stay intact.
        app.add_systems(
            Update,
            (move |mut cameras: Query<(&Camera, &mut Projection), With<Camera3d>>| {
                for (camera, mut projection) in &mut cameras {
                    if camera.is_active
                        && let Projection::Perspective(p) = &mut *projection
                    {
                        p.fov = degrees.to_radians();
                    }
                }
            })
            .after(crystal_render_api::WorldRenderSet::RenderSync)
            .before(capture),
        );
    }
    let timeout_seconds =
        match std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS") {
            Err(std::env::VarError::NotPresent) => 60,
            Ok(value) => {
                let seconds = value.parse::<u64>().map_err(|_| anyhow::anyhow!(
                "CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS must be an integer between 60 and 300"))?;
                anyhow::ensure!(
                    (60..=300).contains(&seconds),
                    "CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS must be between 60 and 300"
                );
                seconds
            }
            Err(_) => anyhow::bail!(
                "CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS must be an integer between 60 and 300"
            ),
        };
    let same_second_view = match std::env::var("CRYSTAL_RENDER_TEST_SECOND_VIEW") {
        Err(std::env::VarError::NotPresent) => false,
        Ok(value) if value == "toggle" => false,
        Ok(value) if value == "same" => true,
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_SECOND_VIEW must be toggle or same"),
    };
    anyhow::ensure!(
        !same_second_view || !live,
        "same-view temporal captures require one-shot verification mode"
    );
    let image_target_mode = app.world().contains_resource::<crystal_voxel_view::GuideOverviewCapture>() || requested_image_target(live)?;
    anyhow::ensure!(
        !image_target_mode || !live,
        "image-target capture is a one-shot verification mode; live review requires window capture"
    );
    let preserve_alpha = match std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_CHANNELS") {
        Err(std::env::VarError::NotPresent) => false,
        Ok(value) if value == "rgb" => false,
        Ok(value) if value == "rgba" => true,
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_CAPTURE_CHANNELS must be rgb or rgba"),
    };
    #[cfg(not(target_arch = "wasm32"))]
    let send_out_frame = match std::env::var("CRYSTAL_RENDER_TEST_HOLD_SEND_OUT_FRAME") {
        Ok(value) => requested_send_out_frame(Some(&value))?,
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(error).context("read requested send-out frame"),
    };
    #[cfg(target_arch = "wasm32")]
    let send_out_frame = None;
    if send_out_frame.is_some() {
        anyhow::ensure!(
            !live && !same_second_view && second.is_some(),
            "send-out frame verification requires a one-shot matched 3D/2D capture"
        );
        anyhow::ensure!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .quick_save_path
                .is_none(),
            "send-out frame verification requires a disposable session without a save path"
        );
    }
    let state_receipt = path.with_extension("paired-state.txt");
    let partner_hop = match std::env::var("CRYSTAL_RENDER_TEST_WAIT_PARTNER_HOP") {
        Err(std::env::VarError::NotPresent) => None,
        Ok(value) if value == "gather" => Some(-0.16..-0.065),
        Ok(value) if value == "tuck" => Some(0.38..0.54),
        Ok(value) if value == "land" => Some(1.04..1.14),
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_WAIT_PARTNER_HOP must be gather, tuck or land"),
    };
    if partner_hop.is_some() || partner_walk {
        // A slow image readback must not skip the next wingbeat or paw
        // plant. Only the requested hop waits for a specific idle cue.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 30.),
        ));
    }
    let guide_receipt = path.with_extension("guide.json");
    if app.world().contains_resource::<crystal_voxel_view::GuideOverviewCapture>() { match std::fs::remove_file(&guide_receipt) { Ok(())=>{}, Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{}, Err(e)=>return Err(e.into()) } }
    for path in std::iter::once(&path)
        .chain(second.iter())
        .chain(std::iter::once(&state_receipt))
    {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        // A failed capture must never validate a previous run's image.
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    let request_path = path.with_extension("request");
    if live {
        println!(
            "live review: F6 captures again; external trigger: {} (empty, or zoom and orbit numbers)",
            request_path.display()
        );
    }
    app.init_resource::<PairedCaptureHold>()
        .insert_resource(Capture {
            live,
            idle: false,
            first_path: path.clone(),
            second_path: second.clone(),
            request_path,
            previous: None,
            identity: String::new(),
            image_target_mode,
            recording_target_only: false,
            recording_world_warmup: None,
            recording_battle_warmup: None,
            recording_kettlurk_mirror: false,
            recording_persistent_mirror: false,
            preserve_alpha,
            image_target: None,
            image_size: UVec2::ZERO,
            paired_state: None,
            world_actor_sources: None,
            paired_stability: StablePairedState::default(),
            path,
            second,
            same_second_view,
            partner_hop,
            frame: 0,
            requested: false,
            completion: default(),
            started: Instant::now(),
            timeout_seconds,
            route_readback_started: None,
        })
        .add_systems(
            Update,
            (prepare_image_target, capture)
                .chain()
                .after(crystal_render_api::WorldRenderSet::RenderSync),
        );
    let entry_after = requested_entry_after(
        std::env::var("CRYSTAL_RENDER_TEST_HOLD_ENTRY_AFTER")
            .ok()
            .as_deref(),
    )?;
    anyhow::ensure!(
        entry_after.is_none() || send_out_frame.is_none(),
        "choose entry or send-out source hold"
    );
    let throw_after = requested_entry_after(std::env::var("CRYSTAL_RENDER_TEST_HOLD_THROW_AFTER").ok().as_deref())?;
    anyhow::ensure!(throw_after.is_none_or(|frame| frame <= 26)
        && (throw_after.is_none() || (entry_after.is_none() && send_out_frame.is_none() && !live)),
        "throw hold expects a disposable native frame 2-26 and no other capture hold");
    install_send_out_hold(app, send_out_frame);
    install_entry_hold(app, entry_after);
    install_throw_hold(app, throw_after);
    Ok(())
}

// A recording needs the explicit GPU image route, but must not start a
// one-shot capture that freezes the move or waits for the input route to end.
pub(super) fn install_recording_target(app: &mut App, path: PathBuf, field_warmup: bool) -> Result<()> {
    install(app, path, None, false, false)?;
    let mut capture = app.world_mut().resource_mut::<Capture>();
    capture.recording_target_only = true;
    capture.recording_world_warmup = field_warmup.then(RecordingWorldWarmup::default);
    Ok(())
}

// Only the disposable recorder opts this in. Ordinary live battle input,
// real encounter/capture cues, and classic play do not acquire a readback.
pub(super) fn enable_recording_battle_warmup(app: &mut App) -> Result<()> {
    let mirror = match std::env::var("CRYSTAL_CAPTURE_KETTLURK_MIRROR") {
        Ok(value) if value == "1" => true,
        Err(std::env::VarError::NotPresent) => false,
        _ => anyhow::bail!("CRYSTAL_CAPTURE_KETTLURK_MIRROR must be 1 or absent"),
    };
    let mut capture = app.world_mut().resource_mut::<Capture>();
    let route = std::env::var("CRYSTAL_CAPTURE_KETTLURK_READBACK");
    let persistent = match route {
        Ok(value) => requested_persistent_mirror_readback(Some(&value), mirror, capture.image_target_mode)?,
        Err(std::env::VarError::NotPresent) => false,
        Err(error) => return Err(error).context("read Kettlurk diagnostic readback route"),
    };
    anyhow::ensure!(!persistent || std::env::var_os("CRYSTAL_CAPTURE_PACING_PROBE").is_none(),
        "persistent mirror readback is a visual diagnostic, not a performance probe");
    capture.recording_battle_warmup = Some(RecordingWorldWarmup::default());
    capture.recording_kettlurk_mirror = mirror;
    capture.recording_persistent_mirror = persistent;
    Ok(())
}

// Separate diagnostic route only. Transient Screenshot remains the default.
fn requested_persistent_mirror_readback(value: Option<&str>, mirror: bool, image_target: bool) -> Result<bool> {
    match value {
        None => Ok(false),
        Some("persistent") if mirror && image_target && !cfg!(target_arch = "wasm32") => Ok(true),
        _ => anyhow::bail!("persistent Kettlurk readback requires the native exact mirror image target"),
    }
}

pub(super) fn kettlurk_mirror_diagnostic_enabled(capture: Option<&Capture>) -> bool {
    capture.is_some_and(|c| c.recording_kettlurk_mirror)
}

pub(super) fn persistent_mirror_readback_enabled(capture: Option<&Capture>) -> bool {
    capture.is_some_and(|c| c.recording_persistent_mirror)
}

pub(super) fn persistent_mirror_target(capture: Option<&Capture>) -> Option<Handle<Image>> {
    capture.filter(|c| c.recording_persistent_mirror && c.image_size == UVec2::new(1024, 576))
        .and_then(|c| c.image_target.as_ref().map(|target| target.handle.clone()))
}

fn persistent_mirror_image(bytes: &[u8]) -> Result<Image, String> {
    // Exact RGBA8 target, width*4 is already 256-byte copy-row aligned.
    // No row crop, color conversion, padding removal, or frame substitution.
    if bytes.len() != 1024 * 576 * 4 {
        return Err(format!("invalid persistent mirror byte count {}", bytes.len()));
    }
    let mut image = Image::new_target_texture(1024, 576,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
    image.data = Some(bytes.to_vec());
    Ok(image)
}

pub(super) fn queue_persistent_mirror_readback(
    commands: &mut Commands, handle: Handle<Image>, ticket: String,
    complete: impl FnOnce(Result<Image, String>) + Send + Sync + 'static,
) {
    use bevy::render::gpu_readback::{ReadbackComplete, ReadbackOnce};
    // The locked Bevy 0.20 ReadbackOnce removes the request component at
    // the next First schedule, after this update's render extraction.
    // Readback's GPU copy is submitted after RenderGraph, without replacing
    // ViewTargetAttachments. Screenshot uses a fresh transient attachment.
    let mut complete = Some(complete);
    let completed_ticket = ticket.clone();
    let entity = commands.spawn(ReadbackOnce::texture(handle))
        .observe(move |event: On<ReadbackComplete>, mut commands: Commands| {
            let Some(complete) = complete.take() else {
                eprintln!("persistent mirror duplicate callback {completed_ticket} entity={:?}", event.entity);
                return;
            };
            let image = persistent_mirror_image(&event.data);
            println!("persistent mirror readback complete {completed_ticket} entity={:?} bytes={} valid={}",
                event.entity, event.data.len(), image.is_ok());
            complete(image);
            commands.entity(event.entity).despawn();
        }).id();
    println!("persistent mirror readback request {ticket} entity={entity:?}");
}

pub(super) fn recording_battle_warmup_enabled(capture: Option<&Capture>) -> bool {
    capture.is_some_and(|c| c.recording_battle_warmup.is_some())
}

pub(super) fn recording_battle_readback_ready(capture: Option<&Capture>) -> bool {
    capture.and_then(|c| c.recording_battle_warmup.as_ref()).is_none_or(|w| w.accepted)
}

fn validate_recording_battle(
    capture: &mut Capture,
    status: &crystal_voxel_view::BattleViewStatus,
    frame: &crystal_render_api::VisualBattleFrame,
    modeled_enabled: bool,
    window: Option<Entity>,
    commands: &mut Commands,
    exit: &mut MessageWriter<AppExit>,
) {
    let kettlurk_mirror = capture.recording_kettlurk_mirror;
    let surface = if kettlurk_mirror { "battle arena + Kettlurk mirror bodies" } else { "battle arena" };
    let Some(warmup) = capture.recording_battle_warmup.as_mut() else { return; };
    if warmup.accepted { return; }
    let started = *warmup.started.get_or_insert_with(Instant::now);
    if started.elapsed().as_secs() > capture.timeout_seconds {
        eprintln!("recording rejected: no complete {surface} GPU target before recording");
        exit.write(AppExit::error());
        return;
    }
    if !modeled_enabled || !status.active || status.active_frames < 30 || frame.preparing || !frame.cues.is_empty()
        || (kettlurk_mirror && !kettlurk_mirror_source_ready(frame)) {
        if warmup.requested || warmup.ready_readbacks != 0 { warmup.invalidate(); }
        return;
    }
    let completed = warmup.completion.lock().unwrap().take();
    if let Some(result) = completed {
        warmup.observe_readback_for(result, surface);
        if warmup.accepted { return; }
    }
    if warmup.requested { return; }
    let persistent = persistent_mirror_readback_enabled(Some(capture));
    let target = persistent_mirror_target(Some(capture));
    let screenshot = if persistent { None } else {
        window.and_then(|window| moving_screenshot(Some(capture), window))
    };
    if (persistent && target.is_none()) || (!persistent && screenshot.is_none()) { return; }
    let warmup = capture.recording_battle_warmup.as_mut().unwrap();
    let completion = warmup.completion.clone();
    // Same selected GPU target and readback route as the recorded frames,
    // no PNG encode, no cue delay beyond the unchanged readiness gate.
    if let Some(target) = target {
        let ticket = format!("warmup={}", warmup.ready_readbacks + 1);
        queue_persistent_mirror_readback(commands, target, ticket, move |result| {
            let result = result.and_then(|image| image.try_into_dynamic()
                .map_err(|e| format!("decode persistent battle recording warmup: {e}")))
                .and_then(|image| recording_battle_gpu_coverage(&image.to_rgb8(), kettlurk_mirror));
            *completion.lock().unwrap() = Some(result);
        });
    } else if let Some(screenshot) = screenshot {
        commands.spawn(screenshot).observe(move |event: On<ScreenshotCaptured>| {
            let result = event.image.clone().try_into_dynamic()
                .map_err(|e| format!("decode battle recording warmup: {e}"))
                .and_then(|image| recording_battle_gpu_coverage(&image.to_rgb8(), kettlurk_mirror));
            *completion.lock().unwrap() = Some(result);
        });
    }
    warmup.requested = true;
}

pub(super) fn recording_world_ready(capture: Option<&Capture>) -> bool {
    capture.and_then(|c| c.recording_world_warmup.as_ref()).is_none_or(|w| w.accepted)
}

fn validate_recording_world(capture: &mut Capture, status: &crystal_voxel_view::VoxelViewStatus,
    window: Option<Entity>, commands: &mut Commands, exit: &mut MessageWriter<AppExit>) {
    let Some(warmup) = capture.recording_world_warmup.as_mut() else { return; };
    if warmup.accepted { return; }
    let started = *warmup.started.get_or_insert_with(Instant::now);
    if started.elapsed().as_secs() > capture.timeout_seconds {
        eprintln!("recording rejected: no visible world GPU target before recording");
        exit.write(AppExit::error());
        return;
    }
    if !status.active || status.active_frames < 90
        || status.terrain_pending || status.profiles_pending {
        if warmup.requested || warmup.ready_readbacks != 0 {
            warmup.invalidate();
        }
        return;
    }
    let completed = warmup.completion.lock().unwrap().take();
    if let Some(result) = completed {
        warmup.observe_readback(result);
        if warmup.accepted {
            return;
        }
    }
    if warmup.requested {
        return;
    }
    let Some(screenshot) = window.and_then(|window| moving_screenshot(Some(capture),window)) else { return; };
    let warmup = capture.recording_world_warmup.as_mut().unwrap();
    let completion = warmup.completion.clone();
    // Exactly the same readback route as recording. One asynchronous request
    // at a time, no PNG encode or per-frame synchronization, and no readback
    // after the consecutive ready-world samples have admitted recording.
    commands.spawn(screenshot).observe(move |event: On<ScreenshotCaptured>| {
        let result = event.image.clone().try_into_dynamic()
            .map_err(|e| format!("decode recording warmup: {e}"))
            .and_then(|im| world_coverage(&im.to_rgb8()));
        *completion.lock().unwrap() = Some(result);
    });
    warmup.requested = true;
}

// Moving captures must use the same explicitly selected target and scale as
// the final readback. An unprepared image target never falls back to a window.
pub(super) fn moving_screenshot(capture: Option<&Capture>, window: Entity) -> Option<Screenshot> {
    if let Some(capture) = capture.filter(|capture| capture.image_target_mode) {
        return capture
            .image_target
            .as_ref()
            .map(|target| Screenshot(bevy::camera::RenderTarget::Image(target.clone())));
    }
    Some(Screenshot::window(window))
}

// Explicit verification target, never a retry after a failed window capture.
// Keep production cameras, render order, viewport and projection. Other image
// targets (including battle rows) retain their existing ownership.
fn prepare_image_target(
    mut capture: ResMut<Capture>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut targets: Query<(Entity, &mut bevy::camera::RenderTarget, Has<Camera2d>), With<Camera>>,
    mut commands: Commands,
    overview: Option<Res<crystal_voxel_view::GuideOverviewCapture>>,
    world_camera: Query<(),With<crystal_voxel_view::VoxelWorldCamera>>,
) {
    if !capture.image_target_mode {
        return;
    }
    if let Some(overview)=overview {
        if capture.image_target.is_none() {
            let size=overview.pixels;
            let handle=images.add(Image::new_target_texture(size.x,size.y,bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,None));
            capture.image_target=Some(bevy::camera::ImageRenderTarget{handle,scale_factor:1.0});
            capture.image_size=size;
            capture.frame=0;
        }
        for (entity,mut target,_) in targets.iter_mut() {
            if world_camera.get(entity).is_ok() {
                let image=capture.image_target.as_ref().unwrap();
                if !matches!(&*target,bevy::camera::RenderTarget::Image(current) if current==image) {
                    *target=bevy::camera::RenderTarget::Image(image.clone());
                }
            }
        }
        return;
    }
    let Capture {
        image_target,
        image_size,
        ..
    } = &mut *capture;
    if prepare_image_target_for_cameras(
        image_target,
        image_size,
        &windows,
        &mut images,
        &mut targets,
        &mut commands,
    ) {
        capture.frame = 0;
        if capture.recording_persistent_mirror {
            // This newly allocated exact output exists only for the opt-in
            // fixture. Normal target usages and camera routing stay unchanged.
            let handle = &capture.image_target.as_ref().expect("new diagnostic target").handle;
            let mut image = images.get_mut(handle).expect("new diagnostic target image");
            image.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
        }
        // A callback submitted to an old resized image cannot validate the
        // new target. Once input is admitted the normal recorder owns it.
        if let Some(warmup) = capture.recording_world_warmup.as_mut().filter(|w| !w.accepted) {
            warmup.invalidate();
        }
        if let Some(warmup) = capture.recording_battle_warmup.as_mut().filter(|w| !w.accepted) {
            warmup.invalidate();
        }
    }
}

// Timing validation shares the exact camera routing and scale used by authored
// captures. This always renders the production cameras on the GPU.
pub(super) fn prepare_image_target_for_cameras(
    image_target: &mut Option<bevy::camera::ImageRenderTarget>,
    image_size: &mut UVec2,
    windows: &Query<(Entity, &Window), With<PrimaryWindow>>,
    images: &mut Assets<Image>,
    targets: &mut Query<(Entity, &mut bevy::camera::RenderTarget, Has<Camera2d>), With<Camera>>,
    commands: &mut Commands,
) -> bool {
    let Ok((window_entity, window)) = windows.single() else {
        return false;
    };
    let size = UVec2::new(window.physical_width(), window.physical_height());
    if size.x == 0 || size.y == 0 {
        return false;
    }
    let scale_factor = window.resolution.scale_factor();
    let previous = image_target.clone();
    let resized = image_target.is_none()
        || *image_size != size
        || image_target
            .as_ref()
            .is_some_and(|target| target.scale_factor != scale_factor);
    if resized {
        let handle = images.add(Image::new_target_texture(
            size.x,
            size.y,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        *image_target = Some(bevy::camera::ImageRenderTarget {
            handle,
            scale_factor,
        });
        *image_size = size;
        println!(
            "render-test explicit image target: {}x{} scale {}",
            size.x, size.y, scale_factor
        );
    }
    let Some(image) = image_target.as_ref() else {
        return false;
    };
    for (entity, mut target, is_hud_camera) in targets.iter_mut() {
        let selected = match &*target {
            bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Primary) => true,
            bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(entity)) => {
                *entity == window_entity
            }
            bevy::camera::RenderTarget::Image(current) => previous
                .as_ref()
                .is_some_and(|old| old.handle == current.handle),
            _ => false,
        };
        if selected
            && !matches!(&*target,
            bevy::camera::RenderTarget::Image(current) if current == image)
        {
            *target = bevy::camera::RenderTarget::Image(image.clone());
            if is_hud_camera {
                commands
                    .entity(entity)
                    .insert(crystal_voxel_view::BattleCompositeImageCamera);
            }
        }
    }
    resized
}

fn capture(
    mut capture: ResMut<Capture>,
    mut hold: ResMut<PairedCaptureHold>,
    mut virtual_time: ResMut<Time<Virtual>>,
    runtime: Res<BevyRuntimeShell>,
    walk: Option<Res<render_walk::RenderWalk>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    frame: Res<crystal_render_api::VisualWorldFrame>,
    status: Res<crystal_voxel_view::VoxelViewStatus>,
    battle_status: Res<crystal_voxel_view::BattleViewStatus>,
    battle_frame: Res<crystal_render_api::VisualBattleFrame>,
    review_proofs: (
        Option<Res<SendOutFrameHold>>,
        Option<Res<VerifiedPcLcdCapture>>,
        Option<Res<EntryFrameHold>>,
        Option<Res<crystal_voxel_view::GuideOverviewCapture>>,
        Query<&crystal_render_api::VisualCompanion>,
        Query<&Sprite, With<outings::show::stage::Window>>,
    ),
    mut settings: ResMut<crystal_voxel_view::VoxelViewSettings>,
    primary_window: Query<Entity, With<PrimaryWindow>>,
    move_menu: Query<(), With<CompetitiveMoveMenuMarker>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let (send_out_hold, verified_pc_lcd, entry_hold, overview, companions, ring) = review_proofs;
    if let Some(request) = entry_hold.as_ref().filter(|r| r.throw_frame) {
        if capture.started.elapsed().as_secs() > capture.timeout_seconds {
            eprintln!("trainer release frame {} capture timed out", request.after);
            exit.write(AppExit::error()); return;
        }
        if !request.held { return; }
        if !runtime.visible_trainer_exit_animation.as_ref().is_some_and(|a| a.send_out_after
            && a.side == crate::core::battle::turn::BattleSide::Player && u16::from(a.frame) == request.after) {
            eprintln!("native trainer release source advanced during proof"); exit.write(AppExit::error()); return;
        }
    }
    if let Some(error) = runtime.render_test_error.as_ref() {
        eprintln!("capture rejected after runtime error: {error}");
        exit.write(AppExit::error());
        return;
    }
    if let Some(request) = &send_out_hold {
        if capture.started.elapsed().as_secs() > capture.timeout_seconds {
            eprintln!(
                "send-out frame {} capture timed out; map: {:?}",
                request.target, battle_status.map_scenery_fallback_reason
            );
            exit.write(AppExit::error());
            return;
        }
        let Some(pinned) = &request.held else {
            return;
        };
        let preserved = runtime.visible_send_out_animation.as_ref() == Some(&pinned.animation)
            && *battle_frame == pinned.presented
            && runtime.lcd_animation_frame == pinned.lcd_frame
            && runtime
                .shell
                .snapshot()
                .is_ok_and(|snapshot| snapshot.state_checksum == pinned.checksum);
        if !preserved {
            eprintln!("send-out capture rejected: pinned source or authoritative state changed");
            exit.write(AppExit::error());
            return;
        }
    }
    // Check throughout both readbacks, including their completion update.
    // A late mutation must not be accepted just because requests matched.
    if let Some(first) = &capture.paired_state {
        match paired_state(&runtime, &frame) {
            Ok(current) if first == &current => {}
            Ok(current) => {
                eprintln!(
                    "paired capture rejected: state changed during GPU readback; checksum {:?} -> {:?}; lcd {} -> {}; actors_equal={}, actor_count {} -> {}",
                    first.checksum,
                    current.checksum,
                    first.lcd_frame,
                    current.lcd_frame,
                    first.actors == current.actors,
                    first.actors.len(),
                    current.actors.len()
                );
                for before in &first.actors {
                    let after = current.actors.iter().find(|actor| actor.id == before.id);
                    if after != Some(before) {
                        eprintln!(
                            "paired capture actor changed: before={before:?}; after={after:?}"
                        );
                    }
                }
                exit.write(AppExit::error());
                return;
            }
            Err(error) => {
                eprintln!(
                    "paired capture rejected: state unavailable during GPU readback: {error}"
                );
                exit.write(AppExit::error());
                return;
            }
        }
    }
    if capture.recording_target_only {
        // The explicit mirror fixture must time out even if the entire
        // modeled battle view disappears before admission. Once admitted,
        // normal recording and strict every-frame review own the clip.
        if capture.recording_kettlurk_mirror {
            validate_recording_battle(&mut capture, &battle_status, &battle_frame, settings.enabled,
                primary_window.single().ok(), &mut commands, &mut exit);
        } else if settings.enabled && frame.active && !battle_frame.active
            && walk.as_ref().is_none_or(|walk| !walk.started()) {
            validate_recording_world(&mut capture, &status, primary_window.single().ok(), &mut commands, &mut exit);
        } else if battle_frame.active && settings.enabled {
            validate_recording_battle(&mut capture, &battle_status, &battle_frame, settings.enabled,
                primary_window.single().ok(), &mut commands, &mut exit);
        }
        return;
    }
    if capture.idle {
        let external = match std::fs::read_to_string(&capture.request_path) {
            Ok(value) => {
                let _ = std::fs::remove_file(&capture.request_path);
                Some(value)
            }
            Err(_) => None,
        };
        if !keyboard.just_pressed(KeyCode::F6) && external.is_none() {
            return;
        }
        if let Some(value) = external.filter(|value| !value.trim().is_empty()) {
            match parse_camera_request(&value) {
                Ok(camera) => settings.camera = camera,
                Err(error) => {
                    eprintln!("review request: {error}");
                    return;
                }
            }
        }
        capture.path = capture.first_path.clone();
        capture.second = capture.second_path.clone();
        capture.requested = false;
        capture.frame = 0;
        capture.started = Instant::now();
        capture.route_readback_started = None;
        capture.identity.clear();
        capture.idle = false;
        for path in std::iter::once(&capture.first_path).chain(capture.second_path.iter()) {
            if let Err(error) = std::fs::remove_file(path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("cannot clear previous capture: {error}");
                    exit.write(AppExit::error());
                    return;
                }
            }
        }
        settings.enabled = false;
    }
    let completed = capture.completion.lock().unwrap().take();
    if let Some(result) = completed {
        if let Err(error) = result {
            eprintln!("capture failed: {error}");
            exit.write(AppExit::error());
            return;
        }
        println!(
            "wrote {} in {:.2}s",
            capture.path.display(),
            capture.started.elapsed().as_secs_f64()
        );
        if let Some(second) = capture.second.take() {
            capture.path = second;
            capture.frame = 0;
            capture.requested = false;
            if !capture.same_second_view {
                settings.enabled = !settings.enabled;
            }
        } else if capture.live {
            if let Err(error) = live_comparison(&mut capture) {
                eprintln!("review failed: {error:#}");
                exit.write(AppExit::error());
                return;
            }
            capture.idle = true;
            println!(
                "review ready in {:.2}s; session stays open — F6 to capture again",
                capture.started.elapsed().as_secs_f64()
            );
        } else {
            if let Some(state) = &capture.paired_state {
                let actor_sources = state
                    .actors
                    .iter()
                    .map(|actor| {
                        serde_json::json!({
                            "id":format!("{:?}",actor.id),
                            "source":actor.source_id.as_ref(),
                            "center":[actor.center.x,actor.center.y],
                            "size":[actor.size.x,actor.size.y],
                            "facing":actor.facing.map(|f|[f.x,f.y]),
                        })
                    })
                    .collect::<Vec<_>>();
                let mut receipt = format!(
                    "state_preserved=true\nchecksum={:?}\nlcd_animation_frame={}\nactors={}\nvirtual_seconds={}\nactor_sources={}\n",
                    state.checksum,
                    state.lcd_frame,
                    state.actors.len(),
                    virtual_time.elapsed_secs_f64(),
                    serde_json::Value::Array(actor_sources),
                );
                receipt.push_str(&format!("presentation={}\n", capture.identity));
                if let Some(actors) = &capture.world_actor_sources {
                    receipt.push_str(&format!("world_actor_sources={actors}\n"));
                }
                if let Some(request) = entry_hold.as_ref().filter(|r| r.throw_frame && r.held) {
                    receipt.push_str(&format!("throw_source_frame={}\nsource_clock_hz=60\nthrow_source_preserved=true\n", request.after));
                }
                if let Some(pinned) = send_out_hold
                    .as_ref()
                    .and_then(|request| request.held.as_ref())
                {
                    receipt.push_str(&format!(
                        "source_state_preserved=true\nsource_clock_hz=60\nsend_out_side={:?}\nsend_out_frame={}\nsource_frame={}\n",
                        pinned.animation.side, pinned.animation.frame,
                        pinned.presented.source.as_ref().unwrap().frame));
                }
                if let Err(error) = std::fs::write(
                    capture.first_path.with_extension("paired-state.txt"),
                    receipt,
                ) {
                    eprintln!("paired capture receipt failed: {error}");
                    exit.write(AppExit::error());
                    return;
                }
            }
            exit.write(AppExit::Success);
        }
        return;
    }
    // Bound startup/readback failures; ordinary walking has its own duration.
    let startup = capture.started;
    let elapsed = capture_timeout_elapsed(
        startup,
        &mut capture.route_readback_started,
        walk.as_ref().map(|walk| (walk.started(), walk.settled())),
        Instant::now(),
    );
    if elapsed.is_some_and(|elapsed| elapsed.as_secs() > capture.timeout_seconds) {
        eprintln!("capture timed out: {:?}", status.inactive_reason);
        exit.write(AppExit::error());
        return;
    }
    capture.frame = capture.frame.saturating_add(1);
    if capture.frame % 300 == 0 && std::env::var_os("CRYSTAL_RENDER_TEST_TRACE_FRAME").is_some() {
        eprintln!(
            "capture readiness: battle={battle_status:?}; menu={}; script={}; movement={}; fade={}; hold={}; bgp={:?}",
            !move_menu.is_empty(),
            runtime.pending_scene_script.is_some(),
            runtime.visible_script_movement.is_some(),
            runtime.screen_fade.is_some(),
            hold.frozen,
            battle_frame.source.as_ref().map(|source| source.bgp)
        );
    }
    // Preserve the established 30 active-frame GPU warmup, but drop the
    // unconditional 90-frame startup and 60-frame post-save waits.
    // UI-only reviews can explicitly inspect the renderer's honest source-art
    // fallback. Model/scenery reviews continue requiring an active 3D scene.
    let source_fallback = std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK").as_deref()
        == Ok("1")
        && battle_frame.active
        && !move_menu.is_empty()
        && battle_status
            .map_scenery_fallback_reason
            .is_some_and(|reason| reason != "actual battle groves are warming");
    // PC carried-Pokemon and Mail readers intentionally own the original LCD.
    // A named UI review may capture its actual fullscreen owner after its
    // ordinary inputs have frozen. Scenery reviews still require native world
    // or battle frames; this is not admission of a scenery-art fallback.
    let pc_lcd_review = hold.frozen
        && std::env::var("CRYSTAL_RENDER_TEST_HOLD_MENU_ID")
            .ok()
            .is_some_and(|id| render_walk::pc_lcd_review_ready(&runtime, &id))
        && retained_field_fullscreen_active(&runtime)
        && walk.as_ref().is_some_and(|walk| walk.settled());
    // A bakery order ends in the normal retained Pack. Like other full
    // LCD menus it parks the field camera, in either presentation mode.
    let bakery_pack = std::env::var("CRYSTAL_RENDER_TEST_BAKERY")
        .is_ok_and(|frame| matches!(frame.as_str(), "fruit" | "pies" | "give"))
        && runtime.shell.current_map_name() == "MnNorthShorePieShop"
        && visible_field_pack_is_open(&runtime) && retained_field_fullscreen_active(&runtime);
    let settled = if settings.enabled && bakery_pack {
        capture.frame >= 30
    } else if settings.enabled && runtime.show.is_some() {
        // The show owns a separate 3D camera while the field camera is asleep.
        // Every 3D page must have its live target, including the standings.
        capture.frame >= 60 && retained_field_fullscreen_active(&runtime)
            && ring.single().is_ok_and(|s| s.image != Handle::<Image>::default())
    } else if let Some(overview)=overview.as_ref() {
        settings.enabled && status.active && !status.terrain_pending && !status.profiles_pending && status.active_frames>=30 && overview.fit(&frame).is_some() && capture.image_size==overview.pixels
    } else if settings.enabled {
        (status.active && !status.profiles_pending && status.active_frames >= 30)
            || (battle_status.active && battle_status.active_frames >= 30)
            || source_fallback
            || pc_lcd_review
    } else {
        // A classic start never allocates a voxel scene. Only a switch
        // back from an initialized scene publishes the disabled reason.
        *status == crystal_voxel_view::VoxelViewStatus::default()
            || status.inactive_reason.as_deref() == Some("disabled")
    };
    // Dialogue review can request a readable page before the first matched
    // freeze. This waits on the production printer without acknowledging it.
    if !hold.frozen && std::env::var_os("CRYSTAL_RENDER_TEST_WAIT_FIELD_TEXT").is_some() {
        match runtime.shell.presentation_snapshot() {
            Ok(snapshot) if !visible_field_dialogue_is_fully_revealed(&runtime, &snapshot) => {
                return;
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("dialogue capture snapshot failed: {error:#}");
                exit.write(AppExit::error());
                return;
            }
        }
    }
    if capture.requested
        // Tower source frames advance every 16 ticks. Same-view readbacks
        // need a longer gap than the ordinary paired-view GPU warmup so they
        // can observe an actual pose change rather than two identical poses.
        || capture.frame < if capture.same_second_view && capture.second.is_none() {43} else {12}
        || !settled
        // Existing source groves stream asynchronously. An active battle
        // alone does not mean its retained location has finished loading.
        || (settings.enabled && battle_status.active
            && battle_status.map_scenery_fallback_reason == Some("actual battle groves are warming"))
        || walk.as_ref().is_some_and(|walk| !walk.settled())
    {
        return;
    }
    if let Some(window) = &capture.partner_hop {
        let Some(hop) = companions.single().ok().and_then(|partner| partner.hop) else {
            return;
        };
        if hop.peak <= 0. || !window.contains(&hop.phase) {
            return;
        }
        capture.partner_hop = None;
    }
    // A uniform original background palette is a transient battle flash,
    // unsuitable for comparing scenery. Wait for the next visible source
    // frame before freezing; never advance it after taking the baseline.
    if capture.second.is_some()
        && battle_frame.active
        && battle_frame.source.as_ref().is_some_and(|source| {
            let tone = source.bgp & 3;
            (0..4).all(|index| (source.bgp >> (index * 2)) & 3 == tone)
        })
    {
        return;
    }
    // Original item screens legitimately use only three displayed colors.
    // Keep the general scenery check unchanged; certify this narrow exception
    // only from the live, frozen production LCD owner, never from a file/env claim.
    if pc_lcd_review
        && std::env::var("CRYSTAL_RENDER_TEST_HOLD_MENU_ID")
            .ok()
            .is_some_and(|id| {
                matches!(
                    id.as_str(),
                    "pc:items" | "pc:quantity" | "pc:toss-confirmation" | "pc:toss-closing"
                )
            })
        && let Some(proof) = verified_pc_lcd.as_ref()
    {
        proof.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let screenshot = if capture.image_target_mode {
        let Some(target) = capture.image_target.as_ref() else {
            return;
        };
        // The screenshot's normalized target must also retain the scale.
        // Screenshot::image(handle) creates a distinct scale-1 target.
        Screenshot(bevy::camera::RenderTarget::Image(target.clone()))
    } else {
        let Ok(window) = primary_window.single() else {
            return;
        };
        Screenshot::window(window)
    };
    if !capture.live
        && !capture.same_second_view
        && walk.as_ref().is_none_or(|walk| walk.settled())
        && (capture.second.is_some() || capture.paired_state.is_some())
    {
        // Do not strand entry callbacks or a startup transition. Hold only
        // after the presentation has settled, immediately before readback.
        if runtime.pending_scene_script.is_some()
            || runtime.visible_script_movement.is_some()
            || runtime.screen_fade.is_some()
            || runtime.title_menu.is_some()
            || runtime.intro_screen.is_some()
        {
            return;
        }
        if !hold.frozen {
            // Actor extraction is normally disabled in 2D. Enable the passive
            // hold first, then let the next Update publish the complete actor
            // list before taking the comparison baseline or requesting readback.
            hold.frozen = true;
            virtual_time.pause();
            return;
        }
        let state = match paired_state(&runtime, &frame) {
            Ok(state) => state,
            Err(error) => {
                eprintln!("paired capture state unavailable: {error}");
                exit.write(AppExit::error());
                return;
            }
        };
        if let Some(first) = &capture.paired_state {
            if first != &state {
                eprintln!(
                    "paired capture rejected: authoritative state or actor presentation changed"
                );
                exit.write(AppExit::error());
                return;
            }
        } else {
            // Enabling read-only actor extraction can reconcile newly spawned
            // NPC sprites one update later at the frozen movement subframe.
            // Wait for that presentation to stabilize before either readback.
            let Some(state) = capture.paired_stability.observe(state) else {
                return;
            };
            capture.paired_state = Some(state);
            hold.frozen = true;
            virtual_time.pause();
        }
    }
    if capture.identity.is_empty() {
        capture.identity = if battle_frame.active {
            format!(
                "battle|{}|modeled={:?}|source={:?}|fallback={:?}",
                battle_frame.map_id,
                battle_status.modeled_species,
                battle_status.source_art_species,
                battle_status.map_scenery_fallback_reason
            )
        } else {
            format!("{}|{:?}|{:?}", frame.map_id, frame.center, settings.camera)
        };
        if let Some(transition) = runtime.visible_battle_transition {
            capture
                .identity
                .push_str(&format!("|entry_frame={}", transition.frame));
        }
    }
    if std::env::var_os("CRYSTAL_RENDER_TEST_TRACE_FRAME").is_some() {
        println!(
            "capture frame: map={} center={:?} origin={:?} grid={:?} tile={:?} viewport={:?} camera={:?}",
            frame.map_id,
            frame.center,
            frame.grid_origin,
            frame.grid_size,
            frame.tile_size,
            frame.viewport_size,
            settings.camera
        );
    }
    let path = capture.path.clone();
    if settings.enabled && capture.world_actor_sources.is_none() {
        capture.world_actor_sources = Some(serde_json::Value::Array(frame.actors.iter().map(|actor|
            serde_json::json!({
                "id":format!("{:?}", actor.id), "source":actor.source_id.as_ref(),
                "center":[actor.center.x,actor.center.y], "size":[actor.size.x,actor.size.y],
                "facing":actor.facing.map(|f|[f.x,f.y]),
            })
        ).collect()));
    }
    let guide_receipt=overview.as_ref().map(|guide| {
        let state=runtime.shell.session().state();
        serde_json::json!({"map":frame.map_id.as_ref(),"coreSize":frame.source_map_size_core_tiles.map(|s|s.to_array()),"sourceGrid":frame.grid_size.to_array(),"origin":frame.grid_origin.to_array(),"pixels":guide.pixels.to_array(),"projection":"native-orthographic-north-up","date":state.time.current_date,"hour":state.time.registers.hours,"snowGround":frame.snow_ground,"terrainRevision":frame.terrain_revision})
    });
    let preserve_alpha = capture.preserve_alpha;
    let completion = capture.completion.clone();
    commands
        .spawn(screenshot)
        .observe(move |event: On<ScreenshotCaptured>| {
            let result = (|| -> anyhow::Result<()> {
                crate::capture_archive::archive_existing(&path)?;
                crate::capture_archive::archive_gpu_readback(&path, &event.image)?;
                let image = event
                    .image
                    .clone()
                    .try_into_dynamic()
                    .map_err(|error| anyhow::anyhow!("decode GPU image: {error}"))?;
                crate::capture_archive::archive_capture_image(&path, "original", &image)?;
                // Retain the existing RGB/RGBA latest-image contract while the
                // complete native readback and original alpha remain archived.
                let output = if preserve_alpha {
                    image::DynamicImage::ImageRgba8(image.to_rgba8())
                } else {
                    image::DynamicImage::ImageRgb8(image.to_rgb8())
                };
                crate::capture_archive::write_capture_png(&path, &output)?;
                if let Some(receipt)=&guide_receipt {
                    anyhow::ensure!(receipt["pixels"][0].as_u64()==Some(u64::from(output.width())) && receipt["pixels"][1].as_u64()==Some(u64::from(output.height())), "guide image dimensions mismatch");
                    std::fs::write(path.with_extension("guide.json"),serde_json::to_vec_pretty(receipt)?)?;
                }
                Ok(())
            })()
            .map_err(|error| format!("{error:#}"));
            *completion.lock().unwrap() = Some(result);
        });
    capture.requested = true;
}

fn parse_camera_request(value: &str) -> Result<crystal_voxel_view::VoxelCameraControls> {
    let values = value
        .split_whitespace()
        .map(str::parse::<f32>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    anyhow::ensure!(
        (2..=3).contains(&values.len()) && values.iter().all(|value| value.is_finite()),
        "expected finite zoom, orbit and optional pitch, e.g. 1.0 0.5 45.0"
    );
    let mut camera = crystal_voxel_view::VoxelCameraControls::new(values[0], values[1]);
    if let Some(pitch) = values.get(2) {
        camera.pitch_degrees = pitch.clamp(5.0, 85.0);
    }
    Ok(camera)
}

fn live_comparison(capture: &mut Capture) -> Result<()> {
    let path = capture.first_path.with_extension("compare.png");
    crate::capture_archive::archive_existing(&path)?;
    crate::capture_archive::archive_existing(&capture.first_path)?;
    validate_render_test_screenshot(&capture.first_path)?;
    let second = capture
        .second_path
        .as_ref()
        .context("live review needs paired views")?;
    crate::capture_archive::archive_existing(second)?;
    validate_render_test_screenshot(second)?;
    let current_native = image::open(second)?;
    let reference_native = image::open(&capture.first_path)?;
    crate::capture_archive::archive_capture_image(&path, "current-original", &current_native)?;
    crate::capture_archive::archive_capture_image(&path, "reference-original", &reference_native)?;
    let current = current_native.to_rgb8();
    let reference = reference_native.to_rgb8();
    let previous = capture
        .previous
        .as_ref()
        .filter(|(identity, _)| identity == &capture.identity);
    let mut panels = vec![&reference];
    if let Some((_, previous)) = previous {
        panels.push(previous);
    }
    panels.push(&current);
    let mut sheet = image::RgbImage::new(640 * panels.len() as u32, 576);
    for (index, panel) in panels.iter().enumerate() {
        crate::capture_archive::archive_capture_image(
            &path,
            &format!("panel-{index}-rgb-original"),
            &image::DynamicImage::ImageRgb8((**panel).clone()),
        )?;
        let panel = image::imageops::resize(*panel, 640, 576, image::imageops::FilterType::Nearest);
        crate::capture_archive::archive_capture_image(
            &path,
            &format!("panel-{index}-resized"),
            &image::DynamicImage::ImageRgb8(panel.clone()),
        )?;
        image::imageops::replace(&mut sheet, &panel, index as i64 * 640, 0);
    }
    crate::capture_archive::write_capture_png(&path, &image::DynamicImage::ImageRgb8(sheet))?;
    println!(
        "review {} — 2D reference / {}current 2.5D",
        path.display(),
        if previous.is_some() {
            "previous 2.5D / "
        } else {
            ""
        }
    );
    capture.previous = Some((capture.identity.clone(), current));
    Ok(())
}

#[cfg(test)]
mod image_target_tests {
    use super::*;
    #[test]
    fn recording_battle_arena_requires_complete_near_ground_and_three_real_readbacks() {
        use image::{Rgb, RgbImage};
        let mut im = RgbImage::from_pixel(1024, 576, Rgb([101, 129, 144]));
        // UI alone must not make an incomplete battle scene ready.
        for y in (0..150).chain(415..576) {
            for x in 0..1024 {
                im.put_pixel(x, y, Rgb([((x*3)%255) as u8, ((y*5)%255) as u8, 50]));
            }
        }
        assert!(battle_arena_coverage(&im).is_err());
        // Visible water/spray in both combatant-side regions still does not
        // constitute complete ground. This was the actual idle/action bug.
        for y in 173..333 {
            for x in 256..768 {
                let color = if (x/8+y/8)%2==0 {[20,110,141]} else {[210,238,244]};
                im.put_pixel(x,y,Rgb(color));
            }
        }
        assert!(battle_arena_coverage(&im).is_err());
        for y in 333..403 {
            for x in 256..768 {
                let color = if (x/8+y/8)%2==0 {[67,75,70]} else {[135,130,112]};
                im.put_pixel(x,y,Rgb(color));
            }
        }
        let valid = battle_arena_coverage(&im).expect("actual arena style coverage");
        let mut ready = RecordingWorldWarmup::default();
        ready.observe_readback_for(Ok(valid), "battle arena");
        ready.observe_readback_for(Ok(valid), "battle arena");
        assert!(!ready.accepted);
        ready.observe_readback_for(Err("lost lower arena".into()), "battle arena");
        assert!(!ready.accepted);
        for _ in 0..2 { ready.observe_readback_for(Ok(valid), "battle arena"); }
        assert!(!ready.accepted);
        ready.observe_readback_for(Ok(valid), "battle arena");
        assert!(ready.accepted);
    }

    #[test]
    fn recording_kettlurk_mirror_requires_both_real_body_regions_and_consecutive_arena_reads() {
        use image::{Rgb, RgbImage};
        let mut im = RgbImage::from_pixel(1024, 576, Rgb([101, 129, 144]));
        // Real terrain-like coverage; deliberately NO blue body coverage.
        for y in 173..403 {
            for x in 256..768 {
                let c = if (x/8+y/8)%2==0 { [67,75,70] } else { [135,130,112] };
                im.put_pixel(x, y, Rgb(c));
            }
        }
        assert!(recording_battle_gpu_coverage(&im, false).is_ok(),
            "ordinary arena recording is unchanged");
        assert!(recording_battle_gpu_coverage(&im, true).is_err(),
            "complete terrain/shadows without either body is not readiness");
        let blue = Rgb([25, 86, 135]);
        for y in 267..345 { for x in 335..490 { im.put_pixel(x, y, blue); }}
        assert!(recording_battle_gpu_coverage(&im, true).is_err(), "one body is insufficient");
        for y in 250..320 { for x in 540..700 { im.put_pixel(x, y, blue); }}
        let valid = recording_battle_gpu_coverage(&im, true).expect("both bodies and arena");
        assert!(kettlurk_mirror_body_coverage(&RgbImage::new(1025, 576)).is_err());
        let mut warmup = RecordingWorldWarmup::default();
        warmup.observe_readback_for(Ok(valid), "mirror");
        warmup.observe_readback_for(Ok(valid), "mirror");
        assert!(!warmup.accepted);
        // A disappeared body or stale target resets the consecutive count.
        warmup.observe_readback_for(Err("body disappeared".into()), "mirror");
        let stale = warmup.completion.clone();
        warmup.invalidate();
        *stale.lock().unwrap() = Some(Ok(valid));
        assert!(warmup.completion.lock().unwrap().is_none());
        for _ in 0..2 { warmup.observe_readback_for(Ok(valid), "mirror"); }
        assert!(!warmup.accepted);
        warmup.observe_readback_for(Ok(valid), "mirror");
        assert!(warmup.accepted);
    }

    #[test]
    fn persistent_mirror_diagnostic_is_exact_opt_in_and_decodes_unchanged_rgba() {
        assert!(!requested_persistent_mirror_readback(None, false, false).unwrap());
        assert!(requested_persistent_mirror_readback(Some("persistent"), false, true).is_err());
        assert!(requested_persistent_mirror_readback(Some("persistent"), true, false).is_err());
        assert!(requested_persistent_mirror_readback(Some("unknown"), true, true).is_err());
        if !cfg!(target_arch = "wasm32") {
            assert!(requested_persistent_mirror_readback(Some("persistent"), true, true).unwrap());
        }
        assert!(persistent_mirror_image(&[0; 4]).is_err());
        let mut pixels = vec![0; 1024 * 576 * 4];
        pixels[0..4].copy_from_slice(&[11, 22, 33, 44]);
        pixels[4096..4100].copy_from_slice(&[55, 66, 77, 88]);
        let image = persistent_mirror_image(&pixels).unwrap();
        assert_eq!(image.data.as_ref().unwrap(), &pixels);
        assert_eq!(image.texture_descriptor.format,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb);
        let actual = image.try_into_dynamic().unwrap().to_rgba8();
        assert_eq!(actual.get_pixel(0, 0).0, [11, 22, 33, 44]);
        assert_eq!(actual.get_pixel(0, 1).0, [55, 66, 77, 88]);
    }

    #[test]
    fn exact_kettlurk_mirror_rejects_blue_blanket_even_when_arena_and_body_masks_pass() {
        use image::{Rgb, RgbImage};
        // A textured blue blanket can pass generic arena diversity and
        // fill both model masks while neither creature is visibly present.
        // This reproduces the failed native idle frame's control-region mask.
        let mut im = RgbImage::new(1024, 576);
        for y in 0..576 {
            for x in 0..1024 {
                let color = if (x / 8 + y / 8) % 2 == 0 {
                    [25, 86, 135]
                } else {
                    [84, 153, 184]
                };
                im.put_pixel(x, y, Rgb(color));
            }
        }
        assert!(battle_arena_coverage(&im).is_ok(),
            "generic arena alone cannot identify the blue blanket");
        assert!(recording_battle_gpu_coverage(&im, false).is_ok(),
            "do not change ordinary battle readiness");
        let rejection = recording_battle_gpu_coverage(&im, true)
            .expect_err("same blue color outside the bodies is not valid evidence");
        assert!(rejection.contains("near-floor blue 100.0%"), "{rejection}");
    }

    #[test]
    fn recording_world_coverage_rejects_actor_only_frames_but_accepts_terrain() {
        let mut im = image::RgbImage::from_pixel(960,864,image::Rgb([4,17,35]));
        for y in 400..510 { for x in 463..503 { im.put_pixel(x,y,image::Rgb([235,170,105])); } }
        assert!(world_coverage(&im).is_err(), "bright player alone is not terrain");
        for y in 280..864 { for x in 0..960 {
            im.put_pixel(x,y,if x < 450 { image::Rgb([67,111,40]) } else { image::Rgb([151,122,82]) });
        }}
        assert!(world_coverage(&im).is_ok());
        assert!(world_coverage(&image::RgbImage::new(100,100)).is_err());
    }

    #[test]
    fn recording_world_coverage_rejects_tree_only_and_accepts_quiet_snow_ice() {
        let mut partial = image::RgbImage::from_pixel(1280, 800, image::Rgb([188, 204, 220]));
        // A colorful canopy strip can be >18% of the image, but the center
        // and lower half are still blank. Add a visible player and smooth
        // low-contrast gradient to make this closer to the native failure.
        for y in 0..800 {
            for x in 0..1280 {
                let color = if y < 170 {
                    if (x / 24 + y / 16) % 2 == 0 { [25, 67, 40] } else { [65, 102, 50] }
                } else if (620..660).contains(&x) && (360..430).contains(&y) {
                    [240, 150, 105]
                } else {
                    let shade = (y / 200) as u8;
                    [188 + shade, 204 + shade, 220 + shade]
                };
                partial.put_pixel(x, y, image::Rgb(color));
            }
        }
        assert!(world_region_coverage(&partial, [0, 0, 1280, 800]).coarse >= 0.18);
        assert!(world_coverage(&partial).is_err());
        let blank = image::RgbImage::from_pixel(1280, 800, image::Rgb([188, 204, 220]));
        assert!(world_coverage(&blank).is_err());

        // Quiet, nearly monochrome ice or settled snow: all samples stay
        // inside one coarse RGB bin, yet detail covers the floor and center.
        let snow = image::RgbImage::from_fn(1280, 800, |x, y| {
            let shade = if (x / 16 + y / 16) % 2 == 0 { 0 } else { 4 };
            image::Rgb([200 + shade, 216 + shade, 232 + shade])
        });
        assert!(world_region_coverage(&snow, [0, 0, 1280, 800]).coarse < 0.18);
        assert!(world_coverage(&snow).is_ok());
    }

    #[test]
    fn recording_warmup_requires_three_consecutive_world_readbacks() {
        let mut warmup = RecordingWorldWarmup::default();
        warmup.observe_readback(Ok(0.8));
        warmup.observe_readback(Ok(0.8));
        assert!(!warmup.accepted);
        warmup.observe_readback(Err("partial frame".into()));
        assert_eq!(warmup.ready_readbacks, 0);
        warmup.observe_readback(Ok(0.8));
        let obsolete = warmup.completion.clone();
        warmup.invalidate();
        *obsolete.lock().unwrap() = Some(Ok(0.8));
        assert!(warmup.completion.lock().unwrap().is_none());
        assert_eq!(warmup.ready_readbacks, 0);
        for _ in 0..RECORDING_READY_READBACKS - 1 {
            warmup.observe_readback(Ok(0.8));
            assert!(!warmup.accepted);
        }
        warmup.observe_readback(Ok(0.8));
        assert!(warmup.accepted);
        assert_eq!(warmup.ready_readbacks, RECORDING_READY_READBACKS);
        assert!(!warmup.requested);
    }

    #[test]
    fn automated_native_captures_default_to_offscreen_images() {
        assert_eq!(
            image_capture_target(None, false).unwrap(),
            !cfg!(target_arch = "wasm32")
        );
        assert!(!image_capture_target(None, true).unwrap());
        assert!(image_capture_target(Some("image"), false).unwrap());
        assert!(!image_capture_target(Some("window"), false).unwrap());
        assert!(image_capture_target(Some("invalid"), false).is_err());
    }
    use bevy::{
        camera::RenderTarget,
        window::{WindowRef, WindowResolution},
    };

    #[test]
    fn source_frame_hold_is_opt_in_and_only_accepts_reveal_ticks() {
        assert_eq!(requested_send_out_frame(None).unwrap(), None);
        for tick in ["4", "5"] {
            assert_eq!(
                requested_send_out_frame(Some(tick)).unwrap(),
                tick.parse::<u8>().ok()
            );
        }
        for invalid in ["", "0", "3", "6", "40", "4.0"] {
            assert!(requested_send_out_frame(Some(invalid)).is_err());
        }
        let mut app = App::new();
        install_send_out_hold(&mut app, None);
        assert!(
            !app.world()
                .contains_resource::<bevy::time::TimeUpdateStrategy>()
        );
        assert!(!app.world().contains_resource::<SendOutFrameHold>());
        install_send_out_hold(&mut app, Some(4));
        assert!(
            matches!(app.world().resource::<bevy::time::TimeUpdateStrategy>(),
            bevy::time::TimeUpdateStrategy::ManualDuration(step)
            if *step == std::time::Duration::from_secs_f64(1.0 / 60.0))
        );
        assert!(app.world().resource::<SendOutFrameHold>().held.is_none());
    }

    #[test]
    fn entry_hold_is_opt_in_and_does_not_replace_the_game_clock() {
        assert_eq!(requested_entry_after(None).unwrap(), None);
        assert_eq!(requested_entry_after(Some("110")).unwrap(), Some(110));
        for invalid in ["0", "1", "181", "-1", "no"] {
            assert!(requested_entry_after(Some(invalid)).is_err());
        }
        let mut app = App::new();
        install_entry_hold(&mut app, None);
        assert!(!app.world().contains_resource::<EntryFrameHold>());
        install_entry_hold(&mut app, Some(110));
        assert_eq!(app.world().resource::<EntryFrameHold>().after, 110);
        assert!(!app.world().resource::<EntryFrameHold>().held);
        assert!(
            !app.world()
                .contains_resource::<bevy::time::TimeUpdateStrategy>()
        );
    }

    #[test]
    fn source_frame_hold_requires_the_actual_presented_send_out_without_advancing_it() {
        let animation = VisibleSendOutAnimation {
            side: crate::core::battle::turn::BattleSide::Player,
            frame: 4,
            shiny: false,
        };
        let mut frame = crystal_render_api::VisualBattleFrame {
            active: true,
            map_id: Arc::from("Route29"),
            source: Some(VisualBattleSourceFrame {
                frame: 4,
                bgp: 0xe4,
                battler_bgps: [0xe4; 2],
                battler_palettes: [[[1.0; 4]; 4]; 2],
                battler_textures: [Handle::default(), Handle::default()],
                battler_offsets: [Vec2::ZERO; 2],
                screen_offset: Vec2::ZERO,
                line_x_offsets: None,
                line_y_offsets: None,
                objects: Vec::new(),
                battler_rows: [None; 2],
            }),
            cues: vec![VisualBattleCue {
                kind: VisualBattleCueKind::SendOut,
                side: VisualBattleSide::Player,
                move_id: Arc::from("SEND_OUT"),
                element: Arc::from("NORMAL"),
                progress: 4.0 / 36.0,
                damaging: false,
            }],
            ..default()
        };
        let before = frame.clone();
        assert!(presented_send_out_matches(4, Some(&animation), &frame));
        assert_eq!(frame, before);
        assert_eq!(animation.frame, 4);
        assert!(!presented_send_out_matches(5, Some(&animation), &frame));
        assert!(!presented_send_out_matches(4, None, &frame));
        frame.source.as_mut().unwrap().frame = 5;
        assert!(!presented_send_out_matches(4, Some(&animation), &frame));
        frame.source.as_mut().unwrap().frame = 4;
        frame.cues[0].side = VisualBattleSide::Enemy;
        assert!(!presented_send_out_matches(4, Some(&animation), &frame));
        frame.cues[0].side = VisualBattleSide::Player;
        frame.use_source_scene = true;
        assert!(!presented_send_out_matches(4, Some(&animation), &frame));
    }

    #[test]
    fn moving_capture_retains_explicit_image_target_scale_without_window_fallback() {
        let (mut app, window, _, _, _, _) = fixture(true);
        assert!(moving_screenshot(Some(app.world().resource::<Capture>()), window).is_none());
        app.update();
        let capture = app.world().resource::<Capture>();
        let expected = capture.image_target.as_ref().unwrap();
        let screenshot = moving_screenshot(Some(capture), window).unwrap();
        assert!(matches!(screenshot.0, RenderTarget::Image(ref target) if target == expected));
        assert_eq!(expected.scale_factor, 2.0);
        let (mut app, window, _, _, _, _) = fixture(false);
        app.update();
        assert!(
            matches!(moving_screenshot(Some(app.world().resource::<Capture>()), window)
            .unwrap().0, RenderTarget::Window(WindowRef::Entity(entity)) if entity == window)
        );
    }

    #[test]
    fn paired_baseline_waits_for_npc_interpolation_reconciliation() {
        let state = |x| PairedState {
            checksum: StateChecksum::new(12, 3691618926),
            lcd_frame: 16,
            actors: vec![crystal_render_api::VisualActor {
                id: crystal_render_api::VisualActorId::Object(2),
                source_id: Arc::from("cooltrainer_f"),
                model_palette: None,
                texture: default(),
                center: Vec2::new(x, 128.),
                size: Vec2::splat(64.),
                flip_x: false,
                above_priority: false,
                facing: Some(Vec2::X),
            }],
        };
        let mut stable = StablePairedState::default();
        assert!(stable.observe(state(160.)).is_none());
        // Same authoritative state, but the newly reconciled source sprite
        // moves to its correct frozen interpolation point before capture.
        assert!(stable.observe(state(157.84944)).is_none());
        assert!(stable.observe(state(157.84944)).is_none());
        let baseline = stable.observe(state(157.84944)).unwrap();
        assert!(baseline == state(157.84944));
        assert!(baseline != state(160.));
    }

    fn fixture(enabled: bool) -> (App, Entity, Entity, Entity, Entity, Handle<Image>) {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .insert_resource(Capture {
                path: PathBuf::new(),
                second: None,
                same_second_view: false,
                partner_hop: None,
                frame: 0,
                requested: false,
                completion: default(),
                started: Instant::now(),
                timeout_seconds: 60,
                route_readback_started: None,
                live: false,
                idle: false,
                first_path: PathBuf::new(),
                second_path: None,
                request_path: PathBuf::new(),
                previous: None,
                identity: String::new(),
                image_target_mode: enabled,
                recording_target_only: false,
            recording_world_warmup: None,
            recording_battle_warmup: None,
            recording_kettlurk_mirror: false,
            recording_persistent_mirror: false,
                preserve_alpha: false,
                image_target: None,
                image_size: UVec2::ZERO,
                paired_state: None,
                world_actor_sources: None,
                paired_stability: StablePairedState::default(),
            })
            .add_systems(Update, prepare_image_target);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(640, 576).with_scale_factor_override(2.),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let secondary = app.world_mut().spawn(Window::default()).id();
        let primary_camera = app
            .world_mut()
            .spawn((
                Camera2d,
                Camera {
                    order: 3,
                    viewport: Some(bevy::camera::Viewport {
                        physical_position: UVec2::new(16, 24),
                        physical_size: UVec2::new(320, 288),
                        ..default()
                    }),
                    ..default()
                },
            ))
            .id();
        let secondary_camera = app
            .world_mut()
            .spawn((Camera2d, RenderTarget::Window(WindowRef::Entity(secondary))))
            .id();
        let owned_image =
            app.world_mut()
                .resource_mut::<Assets<Image>>()
                .add(Image::new_target_texture(
                    32,
                    32,
                    bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                    None,
                ));
        let image_camera = app
            .world_mut()
            .spawn((Camera2d, RenderTarget::Image(owned_image.clone().into())))
            .id();
        (
            app,
            window,
            primary_camera,
            secondary_camera,
            image_camera,
            owned_image,
        )
    }

    #[test]
    fn persistent_mirror_copy_src_is_limited_to_the_owned_exact_image_target() {
        use bevy::render::render_resource::TextureUsages;
        for persistent in [false, true] {
            let (mut app, window, camera, secondary, image_camera, owned) = fixture(true);
            app.world_mut().get_mut::<Window>(window).unwrap().resolution
                .set_physical_resolution(1024, 576);
            let mut capture = app.world_mut().resource_mut::<Capture>();
            capture.recording_kettlurk_mirror = persistent;
            capture.recording_persistent_mirror = persistent;
            drop(capture);
            app.update();
            let capture = app.world().resource::<Capture>();
            let target = capture.image_target.as_ref().unwrap();
            let images = app.world().resource::<Assets<Image>>();
            assert_eq!(capture.image_size, UVec2::new(1024, 576));
            assert_eq!(images.get(&target.handle).unwrap().texture_descriptor.usage
                .contains(TextureUsages::COPY_SRC), persistent);
            assert!(!images.get(&owned).unwrap().texture_descriptor.usage
                .contains(TextureUsages::COPY_SRC));
            assert_eq!(persistent_mirror_target(Some(capture)).is_some(), persistent);
            assert!(matches!(app.world().get::<RenderTarget>(camera),
                Some(RenderTarget::Image(image)) if image == target));
            assert!(matches!(app.world().get::<RenderTarget>(secondary),
                Some(RenderTarget::Window(WindowRef::Entity(_)))));
            assert!(matches!(app.world().get::<RenderTarget>(image_camera),
                Some(RenderTarget::Image(image)) if image.handle == owned));
        }
    }

    #[test]
    fn explicit_image_capture_preserves_viewport_scale_and_other_target_ownership() {
        let (mut app, _, camera, secondary, image_camera, owned) = fixture(true);
        app.update();
        let capture = app.world().resource::<Capture>();
        let target = capture.image_target.as_ref().unwrap();
        assert_eq!(target.scale_factor, 2.);
        assert_eq!(capture.image_size, UVec2::new(640, 576));
        assert!(matches!(app.world().get::<RenderTarget>(camera),
            Some(RenderTarget::Image(image)) if image == target));
        assert!(
            app.world()
                .get::<crystal_voxel_view::BattleCompositeImageCamera>(camera)
                .is_some()
        );
        assert!(
            app.world()
                .get::<crystal_voxel_view::BattleCompositeImageCamera>(secondary)
                .is_none()
        );
        assert!(
            app.world()
                .get::<crystal_voxel_view::BattleCompositeImageCamera>(image_camera)
                .is_none()
        );
        let camera = app.world().get::<Camera>(camera).unwrap();
        assert_eq!(camera.order, 3);
        assert_eq!(
            camera.viewport.as_ref().unwrap().physical_position,
            UVec2::new(16, 24)
        );
        assert_eq!(
            camera.viewport.as_ref().unwrap().physical_size,
            UVec2::new(320, 288)
        );
        assert!(matches!(
            app.world().get::<RenderTarget>(secondary),
            Some(RenderTarget::Window(WindowRef::Entity(_)))
        ));
        assert!(matches!(app.world().get::<RenderTarget>(image_camera),
            Some(RenderTarget::Image(image)) if image.handle == owned && image.scale_factor == 1.));
    }

    #[test]
    fn explicit_image_capture_resize_updates_only_its_owned_target() {
        let (mut app, window, camera, _, image_camera, owned) = fixture(true);
        app.update();
        let old = app
            .world()
            .resource::<Capture>()
            .image_target
            .as_ref()
            .unwrap()
            .handle
            .clone();
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set_physical_resolution(800, 600);
        app.update();
        let capture = app.world().resource::<Capture>();
        let target = capture.image_target.as_ref().unwrap();
        assert_ne!(target.handle, old);
        assert_eq!(capture.image_size, UVec2::new(800, 600));
        assert!(matches!(app.world().get::<RenderTarget>(camera),
            Some(RenderTarget::Image(image)) if image == target));
        assert!(matches!(app.world().get::<RenderTarget>(image_camera),
            Some(RenderTarget::Image(image)) if image.handle == owned));
    }

    #[test]
    fn ordinary_window_capture_does_not_create_or_redirect_an_image_target() {
        let (mut app, _, camera, _, _, _) = fixture(false);
        app.update();
        assert!(app.world().resource::<Capture>().image_target.is_none());
        assert!(matches!(
            app.world().get::<RenderTarget>(camera),
            Some(RenderTarget::Window(WindowRef::Primary))
        ));
    }
}
