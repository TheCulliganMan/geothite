//! Native desktop controls. Only explicit save commands write game progress.
use super::*;
#[cfg(feature = "standalone")]
use crate::desktop_update::{self, Request};
use bevy::window::MonitorSelection;
use std::{path::PathBuf, time::Instant};
#[cfg(feature = "standalone")]
mod launch;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(feature = "standalone")]
mod panel;
#[cfg(feature = "standalone")]
mod saves;
mod state;
mod store;
#[cfg(feature = "voxel-view")]
use state::Camera;
use state::{Action, Preferences};

// Bevy UI coordinates start at the physical camera viewport, while
// window pointer positions include the black bars.
#[cfg(feature = "standalone")]
fn panel_bounds(window: &Window, expanded: bool) -> (Vec2, Vec2) {
    #[cfg(feature = "fullscreen-scaling")]
    if DESKTOP_LCD && !expanded {
        let view = fullscreen_battle_viewport(window.physical_size().as_vec2(), 1.0);
        return (
            view.physical_position.as_vec2(),
            view.physical_size.as_vec2() / window.scale_factor(),
        );
    }
    (Vec2::ZERO, window.size())
}

#[derive(Resource)]
pub(super) struct DesktopSettings {
    state: Preferences,
    #[cfg(feature = "standalone")]
    panel: panel::Panel,
    #[cfg(feature = "standalone")]
    saves: saves::Manager,
    #[cfg(feature = "standalone")]
    pub(super) block_game: bool,
    path: Option<PathBuf>,
    changed: Option<Instant>,
}

impl DesktopSettings {
    pub(super) fn gain(&self) -> f32 {
        self.state.gain()
    }

    fn flush(&mut self) {
        if self.changed.take().is_some()
            && let Some(path) = &self.path
            && let Err(error) = store::save(path, self.state)
        {
            bevy::log::warn!("save desktop settings: {error}");
        }
    }
}

impl Drop for DesktopSettings {
    fn drop(&mut self) {
        self.flush();
    }
}

struct MenuHost {
    #[cfg(target_os = "macos")]
    native: Option<macos::NativeMenus>,
    defaults: Preferences,
    mirrored: Preferences,
}

pub(super) fn install(app: &mut App, requested_view: Option<bool>) {
    let policy = *app.world().resource::<renderer_policy::RendererPolicy>();
    let defaults = Preferences {
        // Keep Minnesota's camera and portrait policy when the player opts
        // into 3D, but start new installations in classic pixel art.
        view_3d: !cfg!(feature = "standalone") && policy.default_3d,
        #[cfg(feature = "voxel-view")]
        camera: app
            .world()
            .get_resource::<crystal_voxel_view::VoxelViewSettings>()
            .map(|view| Camera {
                zoom: view.camera.zoom_step,
                rotation: view.camera.rotation_step,
                pitch: view.camera.pitch_degrees,
                first_person: view.camera.first_person,
            })
            .unwrap_or_default(),
        ..Preferences::default()
    };
    let path = crate::desktop_paths::save_root().map(|root| root.with_file_name("settings.json"));
    let mut prefs = path
        .as_ref()
        .map(|path| store::load(path, defaults))
        .transpose()
        .unwrap_or_else(|error| {
            bevy::log::warn!("load desktop settings: {error}");
            None
        })
        .unwrap_or(defaults);
    prefs.view_3d = policy.voxel_allowed && requested_view.unwrap_or(prefs.view_3d);
    #[cfg(feature = "voxel-view")]
    if let Some(mut view) = app
        .world_mut()
        .get_resource_mut::<crystal_voxel_view::VoxelViewSettings>()
    {
        view.enabled = prefs.view_3d;
        view.camera = camera_controls(prefs.camera);
    }
    let mut windows = app
        .world_mut()
        .query_filtered::<&mut Window, With<bevy::window::PrimaryWindow>>();
    if let Ok(mut window) = windows.single_mut(app.world_mut()) {
        // There is no current monitor before Winit creates the window.
        apply_fullscreen(&mut window, prefs.fullscreen, MonitorSelection::Primary);
    }
    #[cfg(feature = "standalone")]
    {
        if std::env::args_os().len() == 1 {
            if prefs.auto_updates {
                desktop_update::check(Request::Scheduled);
            }
            // A handheld can stay open for days or start without Wi-Fi.
            app.add_systems(
                Update,
                scheduled_update.run_if(bevy::time::common_conditions::on_real_timer(
                    Duration::from_secs(30),
                )),
            );
        }
        #[cfg(feature = "fullscreen-scaling")]
        app.init_resource::<ExpandedField>().add_systems(
            PostUpdate,
            select_field_view
                .after(sync_actual_settings)
                .before(sync_fullscreen_scaling)
                .before(panel::draw),
        );
        app.init_resource::<launch::Launch>().add_systems(
            PostUpdate,
            (launch::draw, panel::draw)
                .chain()
                .after(sync_actual_settings),
        );
        app.configure_sets(
            Update,
            handheld_input::WindowAndCameraInput
                .after(apply_actions)
                .run_if(|prefs: Res<DesktopSettings>| !prefs.block_game),
        );
        // While the panel owns input, handle its shortcuts there. Keep
        // scrolling or pressing keys in the panel from steering the camera.
        #[cfg(feature = "voxel-view")]
        app.configure_sets(
            Update,
            crystal_voxel_view::VoxelCameraInput
                .run_if(|prefs: Res<DesktopSettings>| !prefs.block_game),
        );
    }
    app.insert_resource(DesktopSettings {
        #[cfg(feature = "standalone")]
        panel: panel::Panel::default(),
        #[cfg(feature = "standalone")]
        saves: saves::Manager::default(),
        #[cfg(feature = "standalone")]
        block_game: false,
        state: prefs,
        path,
        changed: None,
    })
    .insert_non_send(MenuHost {
        #[cfg(target_os = "macos")]
        native: None,
        defaults,
        mirrored: prefs,
    })
    .add_systems(
        Update,
        apply_actions
            .after(handheld_input::gather_input)
            .before(apply_keyboard_input)
            .before(play_pending_audio)
            .before(crystal_render_api::WorldRenderSet::PresentationExtract),
    )
    .add_systems(PostUpdate, sync_actual_settings);
}

#[cfg(all(feature = "standalone", feature = "fullscreen-scaling"))]
fn select_field_view(
    prefs: Res<DesktopSettings>,
    runtime: Res<BevyRuntimeShell>,
    rendered: Res<RenderedViewport>,
    #[cfg(feature = "voxel-view")] battle: Option<Res<crystal_voxel_view::BattleViewStatus>>,
    mut field: ResMut<ExpandedField>,
) {
    #[cfg(feature = "voxel-view")]
    let modeled = prefs.state.view_3d
        && (!fullscreen_battle_active(&runtime) || battle.is_some_and(|view| view.active));
    #[cfg(not(feature = "voxel-view"))]
    let modeled = false;
    // A modeled field and its battle HUD use the full window. Keep the
    // independent 2D framing preference for the next switch back. The
    // title and move-learning pointer always use one centered LCD.
    field.0 = !rendered.title_active
        && runtime.title_menu.is_none()
        && !battle_move_learning::active(&runtime)
        && (modeled
            || (prefs.state.expanded_overworld
                && rendered.map_name.is_some()
                && runtime.pending_name_input.is_none()
                && !fullscreen_modal_active(&runtime, &rendered)));
}

#[cfg(feature = "standalone")]
fn scheduled_update(prefs: Res<DesktopSettings>) {
    if prefs.state.auto_updates {
        desktop_update::check(Request::Scheduled);
    }
}

#[cfg(feature = "voxel-view")]
fn camera_controls(camera: Camera) -> crystal_voxel_view::VoxelCameraControls {
    crystal_voxel_view::VoxelCameraControls::with_pose(
        camera.zoom,
        camera.rotation,
        camera.pitch,
        camera.first_person,
    )
}

fn apply_fullscreen(window: &mut Window, fullscreen: bool, monitor: MonitorSelection) {
    window.mode = if fullscreen {
        bevy::window::WindowMode::BorderlessFullscreen(monitor)
    } else {
        bevy::window::WindowMode::Windowed
    };
}

#[cfg(feature = "standalone")]
#[derive(bevy::ecs::system::SystemParam)]
struct PanelInput<'w, 's> {
    runtime: ResMut<'w, BevyRuntimeShell>,
    launch: ResMut<'w, launch::Launch>,
    field: Option<Res<'w, ExpandedField>>,
    exit: MessageWriter<'w, bevy::app::AppExit>,
    input: ResMut<'w, handheld_input::HandheldInput>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    buttons: Query<
        'w,
        's,
        (
            &'static panel::Control,
            &'static bevy::ui::ComputedNode,
            &'static bevy::ui::UiGlobalTransform,
        ),
    >,
}

fn apply_actions(
    mut prefs: ResMut<DesktopSettings>,
    policy: Res<renderer_policy::RendererPolicy>,
    host: NonSend<MenuHost>,
    #[cfg(feature = "standalone")] mut panel_input: PanelInput,
    frame: Option<Res<crystal_render_api::VisualWorldFrame>>,
    #[cfg(feature = "voxel-view")] mut view: Option<ResMut<crystal_voxel_view::VoxelViewSettings>>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    #[cfg(target_os = "macos")]
    let actions = macos::take_actions();
    #[cfg(not(target_os = "macos"))]
    let actions: Vec<Action> = Vec::new();
    #[cfg(feature = "standalone")]
    let actions = {
        let mut actions = actions;
        let was_open = prefs.panel.open;
        let PanelInput {
            runtime,
            launch,
            field,
            exit,
            input,
            mouse,
            buttons,
        } = &mut panel_input;
        if runtime.desktop_settings_requested {
            runtime.desktop_settings_requested = false;
            actions.push(Action::ShowSettings);
        }
        let clicked = mouse
            .just_pressed(MouseButton::Left)
            .then(|| {
                let window = windows.single().ok()?;
                let point = window.physical_cursor_position()?
                    - panel_bounds(window, field.as_ref().is_some_and(|f| f.0)).0;
                buttons.iter().find_map(|(control, node, transform)| {
                    node.contains_point(*transform, point).then_some(*control)
                })
            })
            .flatten();
        let volume = prefs.state.volume;
        let prior = actions.len();
        let mut restart = false;
        let consumed = !was_open && launch.input(input, clicked, &mut restart);
        if !consumed {
            prefs.panel.input(input, clicked, volume, &mut actions);
            // Only a press on the rendered restart row can restart. In
            // particular, a native Check menu event is never consent.
            if was_open
                && actions.get(prior) == Some(&Action::CheckUpdates)
                && matches!(launch.status, desktop_update::Status::Ready(_))
            {
                actions.remove(prior);
                restart = true;
            }
        }
        if restart && let desktop_update::Status::Ready(target) = launch.status {
            prefs.flush();
            if let Err(error) = saves::before_restart(runtime) {
                bevy::log::warn!("save before restart: {error:#}");
                launch.save_failed = true;
            } else {
                launch.save_failed = false;
                if desktop_update::restart(target) {
                    exit.write(bevy::app::AppExit::Success);
                }
            }
        }
        if !prefs.panel.open {
            launch.save_failed = false;
        }
        // Consume the dismissing press until all game controls return to neutral.
        prefs.block_game = consumed
            || was_open
            || prefs.panel.open
            || (prefs.block_game && input.keys.get_pressed().next().is_some());
        actions
    };
    if actions.is_empty() {
        return;
    }
    let facing = frame
        .as_ref()
        .and_then(|frame| {
            frame
                .actors
                .iter()
                .find(|actor| actor.id == crystal_render_api::VisualActorId::Player)
                .and_then(|actor| actor.facing)
        })
        .unwrap_or(Vec2::NEG_Y)
        .to_array();
    for action in actions {
        #[cfg(feature = "standalone")]
        if let Action::Save(request) = action {
            if request == state::SaveAction::ManageSaves {
                prefs.panel.show(action);
            }
            prefs.saves.run(&mut panel_input.runtime, request);
            let confirming = prefs.saves.summary.confirming;
            prefs.panel.confirm(confirming);
            prefs.block_game = true;
            continue;
        }
        #[cfg(feature = "standalone")]
        if matches!(action, Action::ShowSettings | Action::CheckUpdates) {
            prefs.panel.show(action);
            prefs.block_game = true;
            if action == Action::CheckUpdates {
                desktop_update::check(Request::Manual);
            }
            continue;
        }
        if !policy.voxel_allowed
            && matches!(
                action,
                Action::Toggle3d
                    | Action::ToggleFirstPerson
                    | Action::Camera(_)
                    | Action::ResetCamera
            )
        {
            continue;
        }
        prefs.state.apply(action, facing, host.defaults);
        #[cfg(feature = "standalone")]
        if matches!(action, Action::AutomaticUpdates | Action::Reset) && prefs.state.auto_updates {
            desktop_update::check(Request::Manual);
        }
        prefs.state.view_3d &= policy.voxel_allowed;
        #[cfg(feature = "voxel-view")]
        if let Some(view) = view.as_mut() {
            if matches!(
                action,
                Action::Toggle3d | Action::ToggleFirstPerson | Action::Camera(_) | Action::Reset
            ) {
                view.enabled = prefs.state.view_3d;
            }
            if matches!(
                action,
                Action::ToggleFirstPerson | Action::Camera(_) | Action::ResetCamera | Action::Reset
            ) {
                view.camera = camera_controls(prefs.state.camera);
            }
        }
        if matches!(action, Action::Fullscreen | Action::Reset)
            && let Ok(mut window) = windows.single_mut()
        {
            apply_fullscreen(
                &mut window,
                prefs.state.fullscreen,
                MonitorSelection::Current,
            );
        }
    }
}

fn sync_actual_settings(
    mut prefs: ResMut<DesktopSettings>,
    #[cfg(target_os = "macos")] policy: Res<renderer_policy::RendererPolicy>,
    mut host: NonSendMut<MenuHost>,
    #[cfg(feature = "voxel-view")] view: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    // Read actual presentation resources so keyboard, mouse and controller
    // changes stay reflected in the menus and survive a normal app restart.
    #[cfg(feature = "voxel-view")]
    if let Some(view) = view {
        let camera = Camera {
            zoom: view.camera.zoom_step,
            rotation: view.camera.rotation_step,
            pitch: view.camera.pitch_degrees,
            first_person: view.camera.first_person,
        };
        if prefs.state.view_3d != view.enabled || prefs.state.camera != camera {
            prefs.state.view_3d = view.enabled;
            prefs.state.camera = camera;
        }
    }
    if let Ok(window) = windows.single() {
        let fullscreen = window.mode != bevy::window::WindowMode::Windowed;
        if prefs.state.fullscreen != fullscreen {
            prefs.state.fullscreen = fullscreen;
        }
    }
    #[cfg(target_os = "macos")]
    let created = host.native.is_none() && {
        if let Ok(window) = windows.single() {
            host.native = macos::NativeMenus::new(&window.title);
        }
        host.native.is_some()
    };
    #[cfg(target_os = "macos")]
    if (created || host.mirrored != prefs.state)
        && let Some(native) = &host.native
    {
        native.sync(
            prefs.state,
            cfg!(feature = "voxel-view") && policy.voxel_allowed,
        );
    }
    if host.mirrored != prefs.state {
        if std::env::var_os("CRYSTAL_SETTINGS_TRACE").is_some() {
            eprintln!("desktop settings: {:?}", prefs.state);
        }
        host.mirrored = prefs.state;
        prefs.changed = Some(Instant::now());
    }
    // Dragging/looking can change camera pose every frame. Debounce disk writes.
    if prefs
        .changed
        .is_some_and(|time| time.elapsed() >= Duration::from_millis(350))
    {
        prefs.flush();
    }
}
