//! Translate keyboard events at the desktop and browser input boundary.

use bevy::app::{App, PreUpdate};
use bevy::ecs::message::MessageMutator;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::InputSystems;
use bevy::input::keyboard::{KeyCode, KeyboardInput};

pub(super) fn install(app: &mut App) {
    app.add_systems(PreUpdate, map_keyboard_buttons.before(InputSystems));
}

// The shell uses Z, X and Right Shift internally for A, B and Select.
// Translate both edges before Bevy tracks held keys. Gamepads, WebMCP and
// scripted input write shell buttons directly and must not be swapped.
fn map_keyboard_buttons(mut events: MessageMutator<KeyboardInput>) {
    for event in events.read() {
        event.key_code = KEYBOARD_ALIASES
            .iter()
            .find(|(physical, _, _)| *physical == event.key_code)
            .map_or(event.key_code, |(_, logical, _)| *logical);
    }
}

// Bindings list uses the same physical-to-logical aliases as the adapter.
const KEYBOARD_ALIASES: [(KeyCode, KeyCode, &str); 3] = [
    (KeyCode::KeyX, KeyCode::KeyZ, "X"),
    (KeyCode::KeyZ, KeyCode::KeyX, "Z"),
    (KeyCode::Backspace, KeyCode::ShiftRight, "BACKSPACE"),
];

pub(super) fn physical_label(logical: KeyCode) -> &'static str {
    KEYBOARD_ALIASES
        .iter()
        .find(|(_, key, _)| *key == logical)
        .map_or_else(
            || match logical {
                KeyCode::Enter => "ENTER",
                _ => unreachable!("unlisted control {logical:?}"),
            },
            |(_, _, label)| *label,
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::input::GameButton;
    use bevy::ecs::entity::Entity;
    use bevy::input::keyboard::Key;
    use bevy::input::{ButtonInput, ButtonState, InputPlugin};

    fn send(app: &mut App, key_code: KeyCode, logical_key: Key, state: ButtonState) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key,
            state,
            window: Entity::PLACEHOLDER,
            text: None,
            repeat: false,
        });
    }

    fn buttons(app: &App) -> u8 {
        super::super::visible_menu_physical_down(app.world().resource::<ButtonInput<KeyCode>>())
    }

    #[test]
    fn emulator_keys_press_hold_and_release_the_expected_buttons() {
        let mut app = App::new();
        install(&mut app);
        app.add_plugins(InputPlugin);
        for (code, key, button) in [
            (KeyCode::KeyX, Key::Character("x".into()), GameButton::A),
            (KeyCode::KeyZ, Key::Character("z".into()), GameButton::B),
            (KeyCode::Enter, Key::Enter, GameButton::Start),
            (KeyCode::Backspace, Key::Backspace, GameButton::Select),
            (KeyCode::ShiftRight, Key::Shift, GameButton::Select),
            (KeyCode::ArrowUp, Key::ArrowUp, GameButton::Up),
            (KeyCode::ArrowDown, Key::ArrowDown, GameButton::Down),
            (KeyCode::ArrowLeft, Key::ArrowLeft, GameButton::Left),
            (KeyCode::ArrowRight, Key::ArrowRight, GameButton::Right),
        ] {
            send(&mut app, code, key.clone(), ButtonState::Pressed);
            app.update();
            assert_eq!(buttons(&app), button.pad_bit(), "{code:?} pressed");
            assert!(
                app.world()
                    .resource::<ButtonInput<Key>>()
                    .pressed(key.clone())
            );
            app.update();
            assert_eq!(buttons(&app), button.pad_bit(), "{code:?} held");
            send(&mut app, code, key, ButtonState::Released);
            app.update();
            assert_eq!(buttons(&app), 0, "{code:?} released");
        }
    }

    #[test]
    fn running_chord_survives_a_quick_confirm_tap() {
        let mut app = App::new();
        install(&mut app);
        app.add_plugins(InputPlugin);
        send(
            &mut app,
            KeyCode::ArrowRight,
            Key::ArrowRight,
            ButtonState::Pressed,
        );
        send(
            &mut app,
            KeyCode::KeyZ,
            Key::Character("z".into()),
            ButtonState::Pressed,
        );
        app.update();
        let run = GameButton::Right.pad_bit() | GameButton::B.pad_bit();
        assert_eq!(buttons(&app), run);

        for state in [ButtonState::Pressed, ButtonState::Released] {
            send(&mut app, KeyCode::KeyX, Key::Character("x".into()), state);
        }
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.just_pressed(KeyCode::KeyZ));
        assert!(keys.just_released(KeyCode::KeyZ));
        assert_eq!(buttons(&app), run);
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert_eq!(keys.get_just_pressed().count(), 0);
        assert_eq!(buttons(&app), run);
    }
}
