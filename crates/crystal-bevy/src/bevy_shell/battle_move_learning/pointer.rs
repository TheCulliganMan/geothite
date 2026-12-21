//! Native LCD hit testing. Forward one edge through the regular A/B input path.
use bevy::ecs::system::SystemParam;
use bevy::prelude::{ButtonInput, KeyCode, MouseButton, Query, Res, Vec2, Window, With};
use bevy::window::PrimaryWindow;

use super::BevyRuntimeShell;

#[derive(SystemParam)]
pub(in crate::bevy_shell) struct Pointer<'w, 's> {
    buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl Pointer<'_, '_> {
    pub(in crate::bevy_shell) fn input(
        &self,
        shell: &mut BevyRuntimeShell,
        keys: &ButtonInput<KeyCode>,
    ) -> Option<ButtonInput<KeyCode>> {
        let buttons = self.buttons.as_ref()?;
        if !buttons.any_just_pressed([MouseButton::Left, MouseButton::Right])
            || keys.get_just_pressed().next().is_some()
            || !super::active(shell)
            || !crate::bevy_shell::minnesota_map_active(&shell.shell.presentation_snapshot().ok()?)
            || shell.visible_special_text_pause_frames.is_some()
        {
            return None;
        }
        let window = self.windows.single().ok()?;
        if !window.focused {
            return None;
        }
        let lcd = Vec2::new(160., 144.);
        let size = window.resolution.size();
        let scale = (size / lcd).min_element();
        let pos = (window.cursor_position()? - size * 0.5) / scale + lcd * 0.5;
        if !pos.cmpge(Vec2::ZERO).all() || !pos.cmplt(lcd).all() {
            return None;
        }
        let mut input = keys.clone();
        let key = if buttons.just_pressed(MouseButton::Right) {
            KeyCode::KeyX
        } else {
            select(shell, pos.x as usize, pos.y as usize)?
        };
        input.press(key);
        Some(input)
    }
}

fn select(shell: &mut BevyRuntimeShell, x: usize, y: usize) -> Option<KeyCode> {
    if shell.move_learn_result.is_some() {
        return Some(KeyCode::KeyZ);
    }
    if shell.move_learn_forget_menu_open {
        if y >= 129 && x < 54 {
            return Some(KeyCode::KeyX);
        }
        if !(77..129).contains(&y) || !(2..158).contains(&x) {
            return None;
        }
        shell.party_move_cursor.as_mut()?.option_index = (y - 77) / 13;
    } else if shell.move_learn_decision.is_some() {
        match (x, y) {
            (119..=156, 81..=99) => shell.move_learn_decision_cursor.as_mut()?.option_index = 0,
            (119..=156, 102..=120) => shell.move_learn_decision_cursor.as_mut()?.option_index = 1,
            (91..=150, 128..) => return Some(KeyCode::KeyX),
            (15..=84, 128..) => (),
            _ => return None,
        }
    }
    Some(KeyCode::KeyZ)
}
