//! Read-only control reference from the Pause screen. Keep the parent cursor
//! alive underneath so leaving does not advance the field or move the cursor.

use super::northstar_lcd::{CREAM, GOLD, LAKE, NIGHT, Screen};
use super::{BevyRuntimeShell, keyboard_bindings, mark_runtime_presentation_dirty};
use anyhow::Result;
use bevy::prelude::KeyCode;

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.start_menu_cursor.is_some() && shell.keybindings_open
}

pub(super) fn open(shell: &mut BevyRuntimeShell) {
    shell.keybindings_open = true;
    mark_runtime_presentation_dirty(shell);
}

pub(super) fn close(shell: &mut BevyRuntimeShell) -> bool {
    if !active(shell) {
        return false;
    }
    shell.keybindings_open = false;
    mark_runtime_presentation_dirty(shell);
    true
}

const PAD: bool = cfg!(not(target_arch = "wasm32"));

fn pad(logical: KeyCode) -> &'static str {
    #[cfg(not(target_arch = "wasm32"))]
    {
        super::handheld_input::button_label(logical)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = logical;
        ""
    }
}

struct Row {
    action: &'static str,
    key: String,
    pad: &'static str,
}

fn rows(run: bool) -> Vec<Row> {
    let key = keyboard_bindings::physical_label;
    let mut rows = vec![Row {
        action: "MOVE",
        key: "ARROWS".into(),
        pad: "D-PAD",
    }];
    for (action, logical) in [
        ("CONFIRM", KeyCode::KeyZ),
        ("BACK", KeyCode::KeyX),
        ("PAUSE", KeyCode::Enter),
    ] {
        rows.push(Row {
            action,
            key: key(logical).into(),
            pad: pad(logical),
        });
    }
    if run {
        rows.push(Row {
            action: "RUN",
            key: key(KeyCode::KeyX).into(),
            pad: pad(KeyCode::KeyX),
        });
    }
    rows.push(Row {
        action: "ITEM (2D)",
        key: "R SHIFT".into(),
        pad: pad(KeyCode::ShiftRight),
    });
    rows
}

fn notes(run: bool, free_move: bool) -> Vec<String> {
    let mut hints = Vec::new();
    if run {
        hints.push("RUN: HOLD WHILE MOVING".to_owned());
    }
    if PAD || free_move {
        hints.push(
            match (PAD, free_move) {
                (true, true) => "MOVE: WASD OR LEFT STICK",
                (true, false) => "MOVE: LEFT STICK ALSO",
                (false, true) => "MOVE: WASD ALSO",
                _ => unreachable!(),
            }
            .to_owned(),
        );
    }
    hints.push(format!(
        "ITEM: {} ALSO",
        keyboard_bindings::physical_label(KeyCode::ShiftRight)
    ));
    hints
}

fn run_available(shell: &BevyRuntimeShell) -> bool {
    shell.shell.runtime().data().running_shoes != Some(false)
}

pub(super) fn entries(shell: &BevyRuntimeShell) -> Vec<String> {
    let run = run_available(shell);
    let mut entries = vec!["KEYBINDINGS".into()];
    entries.extend(rows(run).into_iter().map(|row| {
        if PAD {
            format!("{}: {} / {}", row.action, row.key, row.pad)
        } else {
            format!("{}: {}", row.action, row.key)
        }
    }));
    entries.extend(notes(run, shell.natural_movement.enabled));
    entries.push(">BACK".into());
    entries
}

pub(super) fn render(shell: &BevyRuntimeShell) -> Result<Vec<u8>> {
    Ok(paint(run_available(shell), shell.natural_movement.enabled)?.pixels())
}

fn paint(run: bool, free_move: bool) -> Result<Screen> {
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 144, CREAM);
    lcd.header("KEYBINDINGS", "PAUSE", true)?;
    lcd.rect(0, 16, 160, 13, LAKE);
    lcd.text(7, 19, "ACTION", CREAM)?;
    lcd.text(70, 19, "KEYBOARD", CREAM)?;
    if PAD {
        lcd.text(123, 19, "PAD", CREAM)?;
    }

    for (i, row) in rows(run).into_iter().enumerate() {
        let y = 29 + 11 * i;
        if i % 2 == 0 {
            lcd.rect(0, y, 160, 11, [221, 233, 213]);
        }
        lcd.text(7, y + 2, row.action, NIGHT)?;
        lcd.text(70, y + 2, &row.key, NIGHT)?;
        if PAD {
            lcd.text(123, y + 2, row.pad, NIGHT)?;
        }
    }
    lcd.rect(0, 96, 160, 1, LAKE);
    for (i, line) in notes(run, free_move).into_iter().enumerate() {
        lcd.text(7, 99 + i * 10, &line, NIGHT)?;
    }
    let key = keyboard_bindings::physical_label(KeyCode::KeyX);
    if PAD {
        lcd.footer("> BACK", &format!("{key} / {}", pad(KeyCode::KeyX)))?;
    } else {
        lcd.footer("> BACK", key)?;
    }
    lcd.rect(0, 128, 160, 1, GOLD);
    Ok(lcd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_bindings_match_the_live_adapter_and_fit_the_lcd() -> Result<()> {
        let enabled = rows(true);
        assert_eq!(enabled[1].key, "X");
        assert_eq!(enabled[2].key, "Z");
        assert_eq!(enabled[4].key, enabled[2].key);
        assert_eq!(enabled[5].action, "ITEM (2D)");
        assert_eq!(rows(false).len(), 5);
        assert!(notes(true, true).iter().any(|line| line.contains("WASD")));
        if PAD {
            assert_eq!(enabled[1].pad, "SOUTH");
            assert_eq!(enabled[2].pad, "EAST");
        }
        for (run, free_move) in [(false, false), (true, false), (true, true)] {
            let image = paint(run, free_move)?.pixels();
            assert_eq!(image.len(), 160 * 144 * 4);
        }
        Ok(())
    }
}
