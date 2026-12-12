//! Northstar's text and tool views share the keys accepted by the naming controller.

use super::{NameInputCase, PendingNameInput};
use crate::core::systems::name_entry::NAME_ENTRY_ROWS;

/// WebMCP reports the unmarked rows and cursor separately. Text screens show
/// the cursor around one character or the entire three-column action.
pub(super) fn keyboard(
    case: NameInputCase,
    cursor: Option<(usize, usize)>,
) -> [String; NAME_ENTRY_ROWS] {
    std::array::from_fn(|row| {
        let selected = cursor.filter(|&(y, _)| y == row).map(|(_, x)| x);
        let mut line = String::new();
        if row == super::visible_name_input_bottom_row_index() {
            let actions = super::visible_name_input_actions(case);
            let group = selected.map(super::visible_name_input_bottom_group);
            for (index, label) in actions.into_iter().enumerate() {
                if cursor.is_some() {
                    line.push_str("  ");
                } else if index > 0 {
                    line.push(' ');
                }
                let (left, right) = markers(group == Some(index + 1));
                line.push(left);
                line.push_str(label);
                line.push(right);
                if cursor.is_some() {
                    line.push_str("  ");
                }
            }
        } else {
            let keys = super::visible_name_input_row_chars(case, row);
            for (column, key) in keys.into_iter().enumerate() {
                if cursor.is_some() {
                    let (left, right) = markers(selected == Some(column));
                    line.extend([left, key.unwrap_or(' '), right]);
                } else {
                    if column > 0 {
                        line.push(' ');
                    }
                    line.push(key.unwrap_or(' '));
                }
            }
        }
        line
    })
}

fn markers(selected: bool) -> (char, char) {
    if selected { ('▶', '◀') } else { (' ', ' ') }
}

pub(super) fn lines(input: &PendingNameInput, creator: bool) -> Vec<String> {
    let count = input.value.chars().count();
    let limit = input.max_length;
    let mut lines = vec![
        input.label.replace('\n', " "),
        format!("{:_<limit$}  {count}/{limit}", input.value),
    ];
    lines.extend(keyboard(
        input.case,
        Some((input.cursor_row, input.cursor_column)),
    ));
    let action = super::visible_name_input_action(input);
    let on_end = action == Some(3);
    let blank_creator = creator && count == 0;
    let choose = if on_end && blank_creator {
        "Name required"
    } else if on_end {
        "A/Start confirm"
    } else if action == Some(1) {
        "A case"
    } else if action == Some(2) {
        if count == 0 { "Empty" } else { "A/B delete" }
    } else if count == limit {
        "Name full"
    } else if super::visible_name_input_row_chars(input.case, input.cursor_row)
        .get(input.cursor_column)
        .is_none_or(Option::is_none)
    {
        "Move to a key"
    } else {
        "A type"
    };
    let back = if blank_creator {
        "   B back"
    } else if count > 0 && action != Some(2) {
        "   B delete"
    } else {
        ""
    };
    lines.push(format!("{choose}{back}"));
    lines.push(
        if on_end {
            "Select case"
        } else {
            "Select case   Start to END"
        }
        .into(),
    );
    lines
}

#[cfg(test)]
mod tests {
    use super::{NameInputCase, PendingNameInput};

    #[test]
    fn name_entry_text_marks_the_whole_action_for_each_controller_column() {
        for (column, label) in [
            "abc", "abc", "abc", "DEL", "DEL", "DEL", "END", "END", "END",
        ]
        .into_iter()
        .enumerate()
        {
            let keys = super::keyboard(NameInputCase::Upper, Some((4, column)));
            assert!(keys[4].contains(&format!("▶{label}◀")), "column {column}");
        }
    }

    #[test]
    fn name_entry_text_keeps_the_real_symbol_cells_and_counts_characters() {
        let keys = super::keyboard(NameInputCase::Lower, None);
        assert_eq!(keys[3], "× ( ) : ; [ ]    ");
        assert_eq!(keys[4], " ABC   DEL   END ");
        let mut input = PendingNameInput {
            label: "YOUR NAME?".into(),
            value: "A×v".into(),
            max_length: 7,
            cursor_column: 0,
            cursor_row: 3,
            case: NameInputCase::Lower,
        };
        let rows = super::lines(&input, true);
        assert_eq!(rows[1], "A×v____  3/7");
        assert!(rows[5].starts_with("▶×◀"));
        assert!(rows.iter().all(|line| line.chars().count() <= 30));
        input.cursor_column = 8;
        let inactive = super::lines(&input, true);
        assert!(inactive[5].ends_with("▶ ◀"));
        assert!(inactive[7].starts_with("Move to a key"));
        input.cursor_row = 4;
        input.cursor_column = 4;
        assert_eq!(super::lines(&input, false)[7], "A/B delete");
        input.value.clear();
        input.cursor_column = 8;
        assert!(super::lines(&input, true).contains(&"Name required   B back".into()));
        assert!(super::lines(&input, false).contains(&"A/Start confirm".into()));
    }
}
