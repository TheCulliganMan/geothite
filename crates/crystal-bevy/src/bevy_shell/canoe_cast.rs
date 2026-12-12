//! The last contextual A action, after interactions and field moves.
use anyhow::Result;
use crystal_core::battle::start;
use crystal_core::world::fishing;
use crystal_runtime::RuntimeShellSnapshot;

use super::{BevyRuntimeShell, safari_visible};

pub(super) fn try_cast(
    shell: &mut BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    permission: u8,
) -> Result<bool> {
    let data = shell.shell.runtime().data();
    let session = shell.shell.session();
    let state = session.state();
    let world = session.overworld();
    if !data.is_canoe_mounted(state, &world.map.name, world.player.mode)
        || world.forced_movement_direction().is_some()
        || shell.visible_fishing_animation.is_some()
        || safari_visible::owns(shell)
        || (snapshot.safari.is_none() && start::first_available_battle_party_index(state).is_none())
    {
        return Ok(false);
    }
    let target = super::facing_runtime_tile(snapshot)?;
    if !super::field_move_rule_allows_surf_target(&shell.shell, permission)?
        || shell.shell.contextual_surf_direction_is_blocked()?
        || world.visible_object_at_checked(target)?.is_some()
    {
        return Ok(false);
    }

    let Some(item_id) = selected_rod(shell)? else {
        return Ok(false);
    };
    let item_id = item_id.to_owned();
    super::use_visible_field_bag_item_by_id(shell, item_id)?;
    Ok(true)
}

/// Choose a carried rod that has a local table, without changing Select.
pub(super) fn selected_rod(shell: &BevyRuntimeShell) -> Result<Option<&str>> {
    let data = shell.shell.runtime().data();
    let session = shell.shell.session();
    let state = session.state();
    let catalog = &data.fishing;
    let Some(group) = fishing::resolve_group_token(
        data.map_fishing_group(&session.overworld().map.name)?,
        Some(state),
        Some(catalog),
    )
    .and_then(|token| catalog.groups.get(&token)) else {
        return Ok(None);
    };

    let usable = catalog.rod_items.iter().filter(|&(id, rod)| {
        group.rod_tables.contains_key(rod)
            && data
                .items
                .get(id)
                .is_some_and(|item| item.field_usable && state.bag.has_item(item))
    });
    let rod = usable.max_by_key(|&(id, rod)| {
        let registered = state.registered_key_item.as_ref() == Some(id);
        let rank = fishing::FISHING_RODS
            .iter()
            .position(|&tier| tier == rod.as_str());
        (registered, rank)
    });
    Ok(rod.map(|(id, _)| id.as_str()))
}
