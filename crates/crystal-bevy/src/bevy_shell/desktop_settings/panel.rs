//! The game stays mounted while this panel owns the controls.
use super::state::SaveAction;
use super::{Action, DesktopSettings, Preferences, saves};
use crate::bevy_shell::handheld_input::HandheldInput;
use crate::desktop_update::{self, Status};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Quieter,
    Louder,
    Mute,
    Fullscreen,
    #[cfg(feature = "voxel-view")]
    Graphics,
    #[cfg(feature = "fullscreen-scaling")]
    Overworld,
    Automatic,
    Check,
    Later,
    Saves(SaveAction),
    Back,
    Cancel,
    Reset,
    Done,
}

const SAVE_ROWS: [Control; 6] = [
    Control::Saves(SaveAction::SaveNow),
    Control::Saves(SaveAction::Snapshot),
    Control::Saves(SaveAction::NextBackup),
    Control::Saves(SaveAction::RestoreBackup),
    Control::Saves(SaveAction::OpenFolder),
    Control::Back,
];
const CONFIRM_ROWS: [Control; 2] = [Control::Cancel, Control::Saves(SaveAction::RestoreBackup)];
const ROWS: &[Control] = &[
    Control::Louder,
    Control::Mute,
    Control::Fullscreen,
    Control::Automatic,
    Control::Check,
    #[cfg(feature = "voxel-view")]
    Control::Graphics,
    #[cfg(feature = "fullscreen-scaling")]
    Control::Overworld,
    Control::Saves(SaveAction::ManageSaves),
    Control::Reset,
    Control::Done,
];

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Panel {
    pub(super) open: bool,
    row: usize,
    saves: bool,
    confirming: bool,
}

impl Panel {
    pub(super) fn show(&mut self, action: Action) {
        self.open = true;
        self.saves = matches!(action, Action::Save(_));
        self.confirming = false;
        self.row = 0;
        if action == Action::CheckUpdates {
            self.row = ROWS
                .iter()
                .position(|c| *c == Control::Check)
                .expect("update control");
        }
    }

    pub(super) fn confirm(&mut self, confirming: bool) {
        if confirming != self.confirming {
            self.row = 0;
        }
        self.confirming = confirming;
    }

    fn rows(&self) -> &'static [Control] {
        if self.confirming {
            &CONFIRM_ROWS
        } else if self.saves {
            &SAVE_ROWS
        } else {
            ROWS
        }
    }

    fn close(&mut self, input: &mut HandheldInput) {
        self.open = false;
        // Include partially deflected sticks that don't produce a directional key.
        input.require_controller_release();
    }

    pub(super) fn input(
        &mut self,
        input: &mut HandheldInput,
        clicked: Option<Control>,
        volume: u8,
        actions: &mut Vec<Action>,
    ) {
        let keys = &input.keys;
        let shortcut = keys.just_pressed(KeyCode::F2)
            || (keys.just_pressed(KeyCode::Comma)
                && keys.any_pressed([
                    KeyCode::SuperLeft,
                    KeyCode::SuperRight,
                    KeyCode::ControlLeft,
                    KeyCode::ControlRight,
                ]));
        if shortcut {
            if self.open {
                self.close(input);
            } else {
                self.show(Action::ShowSettings);
            }
            return;
        }
        if !self.open {
            return;
        }
        #[cfg(feature = "voxel-view")]
        if keys.just_pressed(KeyCode::F3) && !self.saves {
            actions.push(Action::Toggle3d);
            return;
        }
        // The keyboard adapter has already mapped physical X/Z to the game's
        // internal Z/X buttons, shared with gamepad south (A) and east (B).
        if keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyX]) {
            if self.confirming {
                actions.push(Action::Save(SaveAction::ManageSaves));
            } else if self.saves {
                self.show(Action::ShowSettings);
            } else {
                self.close(input);
            }
            return;
        }
        let rows = self.rows();
        if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS, KeyCode::Tab]) {
            self.row = (self.row + 1) % rows.len();
        } else if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
            self.row = (self.row + rows.len() - 1) % rows.len();
        }
        let current = rows[self.row];
        let control = if let Some(button) = clicked {
            self.row = rows.iter().position(|c| *c == button).unwrap_or(0);
            button
        } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::KeyZ, KeyCode::Space]) {
            current
        } else if current == Control::Louder
            && keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA])
        {
            Control::Quieter
        } else if current == Control::Louder
            && keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD])
        {
            Control::Louder
        } else {
            return;
        };
        actions.push(match control {
            Control::Quieter => Action::Volume(volume.saturating_sub(10)),
            Control::Louder => Action::Volume(volume.saturating_add(10).min(100)),
            Control::Mute => Action::Mute,
            Control::Fullscreen => Action::Fullscreen,
            #[cfg(feature = "voxel-view")]
            Control::Graphics => Action::Toggle3d,
            #[cfg(feature = "fullscreen-scaling")]
            Control::Overworld => Action::Overworld,
            Control::Automatic => Action::AutomaticUpdates,
            Control::Saves(request) => Action::Save(request),
            Control::Cancel => Action::Save(SaveAction::ManageSaves),
            Control::Back => Action::ShowSettings,
            Control::Check => Action::CheckUpdates,
            Control::Later => return,
            Control::Reset => Action::Reset,
            Control::Done => {
                self.close(input);
                return;
            }
        });
    }
}

fn message(status: Status, auto: bool) -> String {
    match status {
        Status::Idle if auto => "Updates download at startup.".into(),
        Status::Idle => "Automatic updates off. Check anytime.".into(),
        Status::Checking => "Checking for updates...".into(),
        Status::Downloading {
            version,
            file,
            total,
            percent,
            bytes,
        } => {
            let progress = super::launch::progress(bytes, percent);
            format!("{version} / File {file}/{total} / {progress}")
        }
        Status::Verifying(v) => format!("Verifying version {v}..."),
        Status::Current(time) => format!(
            "Up to date. Checked at {}",
            chrono::DateTime::<chrono::Local>::from(time).format("%H:%M:%S")
        ),
        Status::Ready(v) => format!("{v} ready. Or play now and update next launch."),
        Status::Rejected => "Couldn't verify update. Nothing installed.".into(),
        Status::RestartFailed => "Couldn't restart. Check again to retry.".into(),
        Status::Failed if auto => "Update failed. Retrying in 5 minutes.".into(),
        Status::Failed => "Update failed. Check connection and retry.".into(),
        Status::NoSpace => "Free up disk space, then check again.".into(),
        Status::Unavailable => "Updates are unavailable in this build.".into(),
    }
}

#[derive(PartialEq)]
pub(super) struct View {
    panel: Panel,
    state: Preferences,
    status: Status,
    scale: f32,
    saves: Option<saves::Summary>,
    gamepad_prompts: bool,
    title: bool,
    save_failed: bool,
}

const MINT: Color = Color::srgb(0.46, 0.95, 0.81);
const INK: Color = Color::srgb(0.05, 0.06, 0.07);
const DIM: Color = Color::srgb(0.73, 0.76, 0.8);

pub(super) fn draw(
    mut commands: Commands,
    prefs: Res<DesktopSettings>,
    launch: Res<super::launch::Launch>,
    field: Option<Res<super::ExpandedField>>,
    input: Res<HandheldInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut last: Local<Option<(View, Entity)>>,
) {
    if !prefs.panel.open {
        if let Some((_, entity)) = last.take() {
            commands.entity(entity).despawn();
        }
        return;
    }
    let Ok(window) = windows.single() else { return };
    let size = super::panel_bounds(window, field.is_some_and(|f| f.0)).1;
    let scale = (size.x / 492.0)
        .min(size.y / (572.0 + 48.0 * (ROWS.len() - 8) as f32))
        .clamp(0.1, 1.4);
    let state = prefs.state;
    let status = launch.status;
    let summary = &prefs.saves.summary;
    let view = View {
        panel: prefs.panel,
        state,
        status,
        scale,
        saves: prefs.panel.saves.then(|| summary.clone()),
        gamepad_prompts: input.gamepad_prompts,
        title: launch.title,
        save_failed: launch.save_failed,
    };
    if last.as_ref().is_some_and(|(previous, _)| *previous == view) {
        return;
    }
    if let Some((_, entity)) = last.take() {
        commands.entity(entity).despawn();
    }
    let size = |n| px(n * scale);
    let text = |s: String, n, color| {
        (
            Text::new(s),
            TextFont::from_font_size(n * scale),
            TextColor(color),
        )
    };
    let on = |active| if active { "On" } else { "Off" };
    let (back, hints) = if input.gamepad_prompts {
        ("B", "R3  Settings    D-pad  Move    A  Select    B  Back")
    } else {
        ("Esc", "F2  Settings    Arrows  Move    Enter  Select")
    };
    let version = desktop_update::version()
        .map_or_else(|| "Local build".to_string(), |v| format!("Version {v}"));
    let mut root = commands.spawn((
        GlobalZIndex(1000),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.82)),
    ));
    root.with_children(|layer| {
        layer
            .spawn((
                Node {
                    width: size(468.),
                    padding: UiRect::all(size(20.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: size(6.),
                    ..default()
                },
                BackgroundColor(INK),
            ))
            .with_children(|card| {
                let strip = |height| Node {
                    width: percent(100),
                    height: size(height),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                };
                card.spawn(strip(38.)).with_children(|header| {
                    let name = if prefs.panel.confirming {
                        "Restore Backup?"
                    } else if prefs.panel.saves {
                        "Manage Saves"
                    } else {
                        "Desktop Settings"
                    };
                    header.spawn(text(name.into(), 25., Color::WHITE));
                    header.spawn(text(
                        if prefs.panel.saves {
                            "Local saves".into()
                        } else {
                            version
                        },
                        14.,
                        MINT,
                    ));
                });
                if prefs.panel.saves {
                    for (label, desc) in [
                        ("CURRENT SAVE", &summary.current),
                        (
                            if summary.position.is_empty() {
                                "BACKUPS"
                            } else {
                                &summary.position
                            },
                            &summary.source,
                        ),
                    ] {
                        card.spawn(text(label.into(), 13., MINT));
                        card.spawn(text(desc.clone(), 16., Color::WHITE));
                    }
                    let hint = if !summary.notice.is_empty() {
                        &summary.notice
                    } else if prefs.panel.confirming {
                        "A copy of the current save will be kept."
                    } else {
                        "Restore from the title screen."
                    };
                    card.spawn(strip(34.)).with_children(|info| {
                        info.spawn(text(
                            hint.into(),
                            14.,
                            if prefs.panel.confirming {
                                Color::srgb(1., 0.78, 0.42)
                            } else {
                                DIM
                            },
                        ));
                    });
                }
                for (i, control) in prefs.panel.rows().iter().copied().enumerate() {
                    let (label, value) = match control {
                        Control::Louder | Control::Quieter => ("Volume", ""),
                        Control::Mute => ("Mute", on(state.muted)),
                        Control::Fullscreen => ("Fullscreen", on(state.fullscreen)),
                        #[cfg(feature = "voxel-view")]
                        Control::Graphics => (
                            if input.gamepad_prompts { "Graphics" } else { "Graphics (F3)" },
                            if state.view_3d { "3D" } else { "2D" },
                        ),
                        #[cfg(feature = "fullscreen-scaling")]
                        Control::Overworld => (
                            "2D overworld",
                            if state.expanded_overworld {
                                "Expanded"
                            } else {
                                "Classic"
                            },
                        ),
                        Control::Automatic => ("Automatic Updates", on(state.auto_updates)),
                        Control::Check if matches!(status, Status::Ready(_)) => (
                            if launch.title {
                                "Restart to update"
                            } else {
                                "Save and restart to update"
                            },
                            "",
                        ),
                        Control::Check => ("Check for Updates", ""),
                        Control::Later => unreachable!("title action"),
                        Control::Saves(SaveAction::ManageSaves) => ("Manage Saves", ">"),
                        Control::Saves(SaveAction::SaveNow) => ("Save Now", ""),
                        Control::Saves(SaveAction::Snapshot) => ("Back Up Last Save", ""),
                        Control::Saves(SaveAction::NextBackup) => ("Next Backup", ">"),
                        Control::Saves(SaveAction::RestoreBackup) => (
                            if prefs.panel.confirming {
                                "Confirm Restore"
                            } else {
                                "Restore Backup..."
                            },
                            "",
                        ),
                        Control::Saves(SaveAction::OpenFolder) => ("Open Saves Folder", ""),
                        Control::Back => ("Back", back),
                        Control::Cancel => ("Cancel", back),
                        Control::Reset => ("Reset Desktop Settings", ""),
                        Control::Done => ("Done", back),
                    };
                    let focused = prefs.panel.row == i;
                    let fg = if focused { INK } else { Color::WHITE };
                    let bg = if focused {
                        MINT
                    } else {
                        Color::srgb(0.12, 0.13, 0.15)
                    };
                    let mut row = card.spawn((
                        Node {
                            padding: UiRect::horizontal(size(14.)),
                            ..strip(42.)
                        },
                        BackgroundColor(bg),
                    ));
                    if control != Control::Louder {
                        row.insert(control);
                    }
                    row.with_children(|line| {
                        line.spawn(text(label.into(), 18., fg));
                        if control == Control::Louder {
                            line.spawn(Node {
                                width: size(155.),
                                ..strip(38.)
                            })
                            .with_children(|levels| {
                                for (button, symbol) in
                                    [(Control::Quieter, "-"), (Control::Louder, "+")]
                                {
                                    if button == Control::Louder {
                                        levels.spawn(text(format!("{}%", state.volume), 17., fg));
                                    }
                                    levels
                                        .spawn((
                                            button,
                                            Node {
                                                width: size(40.),
                                                justify_content: JustifyContent::Center,
                                                ..strip(34.)
                                            },
                                            BackgroundColor(Color::srgba(0., 0., 0., 0.18)),
                                        ))
                                        .with_children(|b| {
                                            b.spawn(text(symbol.into(), 22., fg));
                                        });
                                }
                            });
                        } else {
                            line.spawn(text(value.into(), 16., if focused { INK } else { MINT }));
                        }
                    });
                    if control == Control::Check {
                        let color = if matches!(status, Status::Failed | Status::NoSpace) {
                            Color::srgb(1., 0.72, 0.4)
                        } else {
                            MINT
                        };
                        card.spawn(strip(28.)).with_children(|info| {
                            if launch.save_failed {
                                info.spawn(text(
                                    "Couldn't save. Retry in the overworld.".into(),
                                    15.,
                                    Color::srgb(1., 0.72, 0.4),
                                ));
                            } else {
                                info.spawn(text(message(status, state.auto_updates), 15., color));
                            }
                        });
                    }
                }
                card.spawn(text(hints.into(), 14., DIM));
            });
    });
    *last = Some((view, root.id()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::handheld_input;

    #[cfg(feature = "voxel-view")]
    #[test]
    fn graphics_row_and_shortcut_share_one_action_and_keep_the_panel_open() {
        let mut panel = Panel::default();
        panel.show(Action::ShowSettings);
        let mut input = HandheldInput::default();
        let mut actions = Vec::new();
        panel.input(&mut input, Some(Control::Graphics), 100, &mut actions);
        assert_eq!(panel.rows()[panel.row], Control::Graphics);
        for key in [KeyCode::Enter, KeyCode::F3] {
            input.keys.reset_all();
            input.keys.press(key);
            panel.input(&mut input, None, 100, &mut actions);
            input.keys.clear();
            panel.input(&mut input, None, 100, &mut actions);
        }
        assert!(panel.open);
        assert_eq!(actions, [Action::Toggle3d; 3]);
    }

    #[test]
    fn handheld_update_controls_match_gameplay_and_wait_for_release() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_message::<bevy::window::WindowFocused>();
        handheld_input::install(&mut app);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        let mut panel = Panel::default();
        let mut actions = Vec::new();
        for button in [
            GamepadButton::RightThumb,
            GamepadButton::DPadDown,
            GamepadButton::DPadDown,
            GamepadButton::DPadDown,
            GamepadButton::South,
            GamepadButton::DPadDown,
            GamepadButton::South,
        ] {
            for held in [true, true, false] {
                let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).expect("test pad");
                if held {
                    gamepad.digital_mut().press(button);
                } else {
                    gamepad.digital_mut().reset_all();
                }
                app.update();
                let mut input = app.world_mut().resource_mut::<HandheldInput>();
                assert!(input.gamepad_prompts);
                panel.input(&mut input, None, 100, &mut actions);
                assert!(panel.open);
            }
        }
        assert_eq!(actions, [Action::AutomaticUpdates, Action::CheckUpdates]);
        let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).expect("test pad");
        gamepad.digital_mut().press(GamepadButton::East);
        gamepad.analog_mut().set(GamepadAxis::LeftStickX, 0.4);
        app.update();
        panel.input(
            &mut app.world_mut().resource_mut::<HandheldInput>(),
            None,
            100,
            &mut actions,
        );
        assert!(!panel.open);
        app.update();
        let input = app.world().resource::<HandheldInput>();
        assert!(!input.keys.pressed(KeyCode::KeyX));
        assert_eq!(input.movement, Vec2::ZERO);
        app.world_mut().entity_mut(pad).insert(Gamepad::default());
        app.update();
        app.world_mut()
            .get_mut::<Gamepad>(pad)
            .expect("test pad")
            .digital_mut()
            .press(GamepadButton::South);
        app.update();
        assert!(
            app.world()
                .resource::<HandheldInput>()
                .keys
                .just_pressed(KeyCode::KeyZ)
        );
    }

    #[test]
    fn keyboard_and_menu_share_update_selection() {
        let mut panel = Panel::default();
        let mut actions = Vec::new();
        for key in [
            KeyCode::F2,
            KeyCode::ArrowUp,
            KeyCode::ArrowUp,
            KeyCode::ArrowUp,
            KeyCode::ArrowUp,
            #[cfg(feature = "fullscreen-scaling")]
            KeyCode::ArrowUp,
            #[cfg(feature = "voxel-view")]
            KeyCode::ArrowUp,
            KeyCode::Enter,
        ] {
            let mut input = HandheldInput::default();
            input.keys.press(key);
            panel.input(&mut input, None, 100, &mut actions);
        }
        assert_eq!(actions, [Action::CheckUpdates]);
        let mut native = Panel::default();
        native.show(Action::CheckUpdates);
        assert!(native.open && native.row == panel.row);
        panel.input(
            &mut HandheldInput::default(),
            Some(Control::Done),
            100,
            &mut actions,
        );
        assert!(!panel.open);
    }
}
