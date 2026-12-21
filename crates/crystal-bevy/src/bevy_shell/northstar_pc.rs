//! Minnesota PC screens. Keep the controller's windows, retained lists and
//! printer boundaries independent from the style of each graphical surface.

mod art;
mod champions;
mod inventory;
mod menus;
pub(super) mod names;
mod storage;

use super::{
    BevyRuntimeShell, VisiblePcConfirmation, VisiblePlayerPcAction, VisibleSaveFlowOrigin,
    visible_field_pack_is_open, visible_pokecenter_pc_text_boundary,
};

pub(super) use art::{fullscreen, overlay};
pub(super) use inventory::{connection, deposit, items, mailbox, notice};
pub(super) use champions::hall_of_fame;
pub(super) use menus::{decorations, directory, player};
pub(super) use storage::{Roster, boxes, roster};

/// While the PC script is suspended its menu can stay in the snapshot. Its
/// child surfaces must claim the same layer even without a field command pass.
pub(super) enum Modal {
    Records,
    Pack,
    AttachMail,
    Connection,
}

pub(super) fn modal(shell: &BevyRuntimeShell) -> Option<Modal> {
    if shell.hall_of_fame_pc_index.is_some() {
        return Some(Modal::Records);
    }
    if shell.pc_item_action == Some(VisiblePlayerPcAction::DepositItem)
        && visible_field_pack_is_open(shell)
    {
        return Some(Modal::Pack);
    }
    if shell.party_menu_open
        && (shell.mailbox_attach_index.is_some() || shell.mailbox_attach_return_index.is_some())
    {
        return Some(Modal::AttachMail);
    }
    let pc_save = shell.save_flow.as_ref().is_some_and(|flow| {
        matches!(
            flow.origin,
            VisibleSaveFlowOrigin::BillsPcChangeBox { .. } | VisibleSaveFlowOrigin::BillsPcMove
        )
    });
    let pc_text = visible_pokecenter_pc_text_boundary(shell)
        .is_some_and(|boundary| boundary.label != "StartMenuOverwriteWarning" || pc_save);
    let pc_field_notice = shell.field_notice.is_some()
        && (shell.pc_hub_session_open
            || shell.player_pc_action_cursor.is_some()
            || shell.decoration_menu.is_some());
    if pc_save
        || pc_text
        || pc_field_notice
        || matches!(
            shell.pc_confirmation,
            Some(VisiblePcConfirmation::OakRating)
        )
        || (shell.bill_pc_action_cursor.is_some() && shell.pc_notice.is_some())
    {
        return Some(Modal::Connection);
    }
    None
}
