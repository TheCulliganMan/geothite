//! A title-only surface. Never take focus just because a download finished.
use super::panel::Control;
use super::{BevyRuntimeShell, DesktopSettings, panel_bounds};
use crate::bevy_shell::VisibleTitlePhase;
use crate::bevy_shell::handheld_input::HandheldInput;
use crate::desktop_update::{self, Request, Status};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Resource)]
pub(super) struct Launch {
    pub(super) status: Status,
    pub(super) title: bool,
    pub(super) save_failed: bool,
    visible: bool,
    focused: bool,
    dismissed: Option<Status>,
}

impl Default for Launch {
    fn default() -> Self {
        Self {
            status: Status::Idle,
            title: false,
            save_failed: false,
            visible: false,
            focused: false,
            dismissed: None,
        }
    }
}

impl Launch {
    pub(super) fn input(
        &mut self,
        input: &mut HandheldInput,
        clicked: Option<Control>,
        restart: &mut bool,
    ) -> bool {
        if !self.visible || !actionable(self.status) {
            return false;
        }
        let keys = &input.keys;
        if keys.just_pressed(KeyCode::F2) {
            self.focused = false;
            return false;
        }
        if keys.any_just_pressed([KeyCode::Tab, KeyCode::ShiftRight]) {
            self.focused = !self.focused;
            return true;
        }
        if clicked == Some(Control::Later)
            || (self.focused && keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyX]))
        {
            self.dismissed = Some(self.status);
        } else if clicked == Some(Control::Check)
            || (self.focused
                && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space, KeyCode::KeyZ]))
        {
            if matches!(self.status, Status::Ready(_)) {
                *restart = true;
            } else {
                desktop_update::check(Request::Manual);
            }
        } else {
            return self.focused;
        }
        self.focused = false;
        input.require_controller_release();
        true
    }
}

fn actionable(status: Status) -> bool {
    matches!(
        status,
        Status::Ready(_)
            | Status::Failed
            | Status::Rejected
            | Status::NoSpace
            | Status::RestartFailed
    )
}

pub(super) fn progress(bytes: u64, percent: Option<u8>) -> String {
    let amount = if bytes < 1024 * 1024 {
        format!("{} KB", bytes.div_ceil(1024))
    } else {
        format!("{:.1} MB", bytes as f64 / 1048576.)
    };
    percent.map_or_else(|| amount.clone(), |n| format!("{amount} / {n}%"))
}

#[derive(PartialEq)]
pub(super) struct View(Status, bool, bool, f32);

pub(super) fn draw(
    mut commands: Commands,
    mut launch: ResMut<Launch>,
    prefs: Res<DesktopSettings>,
    runtime: Res<BevyRuntimeShell>,
    input: Res<HandheldInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut last: Local<Option<(View, Entity)>>,
) {
    let status = desktop_update::status();
    launch.title = runtime.title_menu.is_some();
    if launch.status != status {
        launch.dismissed = None;
    }
    launch.status = status;
    // Leave the logo and PRESS START clear. The menu owns every input once opened.
    launch.visible = runtime.title_menu.as_ref().is_some_and(|title| {
        matches!(
            title.source_phase(),
            VisibleTitlePhase::Entrance | VisibleTitlePhase::Timer | VisibleTitlePhase::PressStart
        )
    })
        && !prefs.panel.open
        && !runtime.options_menu_open
        && runtime.visible_continue_screen.is_none()
        && runtime.pending_delete_save.is_none()
        && runtime.pending_clock_reset.is_none()
        && !matches!(status, Status::Current(at) if at.elapsed().unwrap_or_default().as_secs() >= 3)
        && launch.dismissed != Some(status)
        && !matches!(status, Status::Idle | Status::Unavailable);
    if !launch.visible || !actionable(status) {
        launch.focused = false;
    }
    let Ok(window) = windows.single() else { return };
    let bounds = panel_bounds(window, false).1;
    let scale = (bounds.x / 640.)
        .min(bounds.y / 480.)
        .clamp(0.65, 1.0)
        .min(bounds.x / 350.);
    let view = View(status, launch.focused, input.gamepad_prompts, scale);
    if launch.visible && last.as_ref().is_some_and(|(old, _)| *old == view) {
        return;
    }
    if let Some((_, entity)) = last.take() {
        commands.entity(entity).despawn();
    }
    if !launch.visible {
        return;
    }
    let ink = Color::srgb(0.045, 0.085, 0.13);
    let mint = Color::srgb(0.46, 0.95, 0.81);
    let dim = Color::srgb(0.76, 0.83, 0.89);
    let ready = matches!(status, Status::Ready(_));
    let accent = if actionable(status) && !ready {
        Color::srgb(1., 0.78, 0.46)
    } else {
        mint
    };
    let size = |n: f32| px((n * scale).round());
    let label = |s: String, n: f32, color| {
        (
            Text::new(s),
            TextFont::from_font_size((n * scale).round()),
            TextColor(color),
        )
    };
    let version = desktop_update::version().unwrap_or_default();
    let headline = match status {
        Status::Current(_) => format!("Up to date  /  v{version}"),
        Status::Checking => "Checking for updates...".into(),
        Status::Downloading { file, total, .. } => format!("Downloading  /  File {file}/{total}"),
        Status::Verifying(v) => format!("Verifying v{v}..."),
        Status::Ready(v) => format!("Update ready  /  v{v}"),
        Status::Failed => "Update unavailable. Play offline.".into(),
        Status::Rejected => "Couldn't verify the update.".into(),
        Status::RestartFailed => "Couldn't start the update.".into(),
        Status::NoSpace => "Free up space to update.".into(),
        _ => return,
    };
    let mut card = commands.spawn((
        GlobalZIndex(990),
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(12),
            left: size(12.),
            padding: UiRect::axes(size(13.), size(9.)),
            border: UiRect::left(size(3.)),
            flex_direction: FlexDirection::Column,
            row_gap: size(7.),
            ..default()
        },
        BorderColor::all(accent),
        BackgroundColor(ink),
    ));
    card.with_children(|card| {
        if !matches!(status, Status::Current(_)) && (!ready || launch.focused) {
            card.spawn(label(
                format!("NORTHSTAR   /   Running v{version}"),
                13.,
                accent,
            ));
        }
        card.spawn(label(headline, 16., Color::WHITE));
        if let Status::Downloading {
            bytes,
            percent: ratio,
            ..
        } = status
        {
            if let Some(n) = ratio {
                card.spawn((
                    Node {
                        height: size(4.),
                        width: percent(100),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.19, 0.26, 0.32)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: percent(n as f32),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(mint),
                    ));
                });
            }
            card.spawn(label(progress(bytes, ratio), 14., dim));
        }
        if actionable(status) {
            let primary = if ready { "Restart to update" } else { "Retry" };
            let hint = match (launch.focused, input.gamepad_prompts) {
                (true, true) => "A  Confirm    B  Later",
                (true, false) => "Enter  Confirm    Esc  Later",
                (false, true) => "Select  Focus update",
                (false, false) => "Tab  Focus update",
            };
            card.spawn(Node {
                column_gap: size(5.),
                ..default()
            })
            .with_children(|row| {
                for (control, name, bg, fg) in [
                    (
                        Control::Check,
                        primary,
                        if launch.focused { Color::WHITE } else { accent },
                        ink,
                    ),
                    (Control::Later, "Later", ink, dim),
                ] {
                    row.spawn((
                        control,
                        Node {
                            padding: UiRect::axes(size(10.), size(8.)),
                            ..default()
                        },
                        BackgroundColor(bg),
                    ))
                    .with_children(|button| {
                        button.spawn(label(name.into(), 15., fg));
                    });
                }
            });
            card.spawn(label(hint.into(), 13., dim));
        }
    });
    *last = Some((view, card.id()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::handheld_input;

    #[test]
    fn launch_requires_focus_and_explicit_confirmation() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_message::<bevy::window::WindowFocused>();
        handheld_input::install(&mut app);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        let mut launch = Launch {
            visible: true,
            status: Status::Ready(2026122203),
            ..default()
        };
        let mut restart = false;
        for button in [GamepadButton::South, GamepadButton::Select, GamepadButton::South] {
            let focused = launch.focused;
            for held in [true, false] {
                let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).expect("test pad");
                if held {
                    gamepad.digital_mut().press(button);
                } else {
                    gamepad.digital_mut().reset_all();
                }
                app.update();
                let mut input = app.world_mut().resource_mut::<HandheldInput>();
                let consumed = launch.input(&mut input, None, &mut restart);
                if held {
                    assert_eq!(consumed, focused || button == GamepadButton::Select);
                    assert_eq!(restart, focused && button == GamepadButton::South);
                }
            }
        }
        assert!(restart);
        launch.focused = true;
        restart = false;
        let mut input = HandheldInput::default();
        input.keys.press(KeyCode::Escape);
        assert!(launch.input(&mut input, None, &mut restart));
        assert_eq!(launch.dismissed, Some(launch.status));
        assert!(!restart);
    }
}
