//! Common text compiler for pack authoring and the runtime cabin encounter.
use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct AuthoredDialoguePage {
    pub lines: Vec<String>,
}

pub(crate) fn compile(pages: &[AuthoredDialoguePage]) -> Result<Value> {
    ensure!(!pages.is_empty(), "dialogue needs at least one page");
    let mut commands = Vec::new();
    for (page_index, page) in pages.iter().enumerate() {
        ensure!(
            (1..=2).contains(&page.lines.len()),
            "native page needs one or two lines"
        );
        for (line_index, line) in page.lines.iter().enumerate() {
            ensure!(
                !line.is_empty()
                    && line.is_ascii()
                    && line.len() <= 18
                    && !line
                        .chars()
                        .any(|c| c.is_control() || matches!(c, '"' | '<' | '>')),
                "invalid native dialogue line: {line:?}"
            );
            let opcode = if line_index == 1 {
                "line"
            } else if page_index == 0 {
                "text"
            } else {
                "para"
            };
            commands.push(json!({"command": opcode, "args": [format!("\"{line}\"")]}));
        }
    }
    commands.push(json!({"command":"done","args":[]}));
    Ok(Value::Array(commands))
}
