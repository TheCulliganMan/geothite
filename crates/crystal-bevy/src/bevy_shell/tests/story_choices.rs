//! Drive the named field actions, including fixtures for earlier pack editions.
use crystal_core::input::GameButton;

use super::{choice, page};
use crate::bevy_shell::tests::minnesota_research_access::choices;
use crate::bevy_shell::tests::winona::press;
use crate::bevy_shell::{VisibleShellController, visible_field_dialogue_is_entirely_consumed};

pub struct Action(&'static str, &'static str, [&'static str; 2]);

pub const SLIP: Action = Action(
    "MnBlueSlipMenuText",
    "MnBlueSlipAskText",
    ["GIVE BACK", "KEEP SLIP"],
);
pub const ROLL: Action = Action(
    "MnBlueRollMenuText",
    "MnBlueRollAskText",
    ["NAMES", "12A AND 12B"],
);
pub const TAPE: Action = Action(
    "MnBlueTapeMenuText",
    "MnBlueTapeAskAirText",
    ["BROADCAST", "KEEP PRIVATE"],
);
pub const FIRST: Action = Action("MnGrandFirstMenuText", "MnGrandFirstText", ["NOD", "WAIT"]);
pub const SECOND: Action = Action("MnGrandSecondMenuText", "MnGrandSecondText", ["NOD", "WAIT"]);
pub const HOLD: Action = Action(
    "MnGrandHoldMenuText",
    "MnGrandHoldText",
    ["OPEN HAND", "KEEP CLOSED"],
);
pub const SOLO: Action = Action(
    "MnGrandSilenceMenuText",
    "MnGrandSilenceText",
    ["SING WITH HER", "STAY QUIET"],
);
pub const CELL: Action = Action(
    "MnCellHelpText",
    "MnAssistCellAskText",
    ["ASK PARTNER", "GO ALONE"],
);
pub const ROPE: Action = Action(
    "MnRopeHelpText",
    "MnAssistRopeAskText",
    ["ASK PARTNER", "GO ALONE"],
);

pub fn installed(c: &VisibleShellController, label: &str) -> bool {
    let shell = &c.shell.shell;
    let runtime = shell.runtime();
    let present = runtime.data().maps[shell.current_map_name()].scripts.contains_key(label);
    if runtime.modpack().id().split('+').any(|id| id == "northstar-mille-lacs-basin-v1") {
        assert!(present, "missing Basin action {label}");
    }
    present
}

pub fn wait(c: &mut VisibleShellController) -> Vec<String> {
    for _ in 0..64 {
        c.wait_frames(128).expect("field action");
        let raw = c.shell.shell.presentation_snapshot().expect("action prompt");
        assert!(raw.ui.pending_yes_no.is_none(), "expected named actions");
        if visible_field_dialogue_is_entirely_consumed(&c.shell, &raw)
            && let Some(rows) = choices::menu_rows(c)
        {
            return rows;
        }
        press(c, GameButton::A);
    }
    panic!("field action did not open");
}

impl Action {
    pub fn label(&self, c: &VisibleShellController) -> &'static str {
        if installed(c, self.0) { self.0 } else { self.1 }
    }

    pub fn show(&self, c: &mut VisibleShellController) {
        let label = self.label(c);
        page(c, label);
    }

    pub fn cancel(&self, c: &mut VisibleShellController) {
        self.show(c);
        assert_eq!(wait(c), self.2);
        choices::select(c, None);
    }

    pub fn pick(&self, c: &mut VisibleShellController, row: &str) {
        self.show(c);
        assert!(self.2.contains(&row));
        if self.label(c) == self.1 {
            choice(c, row == self.2[0]);
            return;
        }
        let rows = wait(c);
        if self.2[0] == "ASK PARTNER" && rows.len() == 3 {
            assert_eq!(rows, ["SEND", "NEXT PARTNER", "GO ALONE"]);
            choices::select(c, Some(if row == "ASK PARTNER" { "SEND" } else { row }));
        } else {
            assert_eq!(rows, self.2);
            choices::select(c, Some(row));
        }
    }
}
