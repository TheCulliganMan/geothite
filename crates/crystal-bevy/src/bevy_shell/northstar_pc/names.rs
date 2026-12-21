//! Display names only. Keep the pack's PC services, labels and save identifiers.
use std::borrow::Cow;

use crate::bevy_shell::{BevyRuntimeShell, set_shell_action_status};

pub(in crate::bevy_shell) const PROFESSOR: &str = "PROF. TAMARACK";
pub(in crate::bevy_shell) const STORAGE: &str = "RYAN'S PC";

pub(in crate::bevy_shell) fn storage(map: &str) -> &'static str {
    if map.starts_with("Mn") { "RYAN's PC" } else { "BILL's PC" }
}

pub(in crate::bevy_shell) fn storage_status(shell: &mut BevyRuntimeShell) {
    let title = storage(shell.shell.current_map_name()).to_ascii_uppercase();
    set_shell_action_status(shell, title);
}

pub(in crate::bevy_shell) fn personal(player: &str) -> String {
    if player.eq_ignore_ascii_case("Ryan") {
        "YOUR PC".to_owned()
    } else {
        format!("{player}'s PC")
    }
}

// Translate only the known source strings before inserting any nicknames.
pub(in crate::bevy_shell) fn text<'a>(map: &str, label: &str, source: &'a str) -> Cow<'a, str> {
    if !map.starts_with("Mn") {
        return Cow::Borrowed(source);
    }
    match label {
        "_PokecenterBillsPCText" | "_WasSentToBillsPCText" => {
            source.replace("BILL's PC", storage(map)).into()
        }
        "_PokecenterOaksPCText" => source.replace(
            "PROF.OAK's PC\naccessed.",
            "PROF. TAMARACK's\nPC accessed.",
        ).into(),
        "_OakPCText3" => source.replace("PROF.OAK's", "PROF. TAMARACK's").into(),
        "_OakPCText4" => source.replace(
            "The link to PROF.\nOAK's PC closed.",
            "PROF. TAMARACK's\nPC link closed.",
        ).into(),
        _ => Cow::Borrowed(source),
    }
}
