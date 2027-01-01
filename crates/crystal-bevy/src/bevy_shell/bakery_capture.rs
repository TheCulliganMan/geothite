//! Isolated native frames of the Route 11 counter, only for render_at_location.
//! Start on the walkable tile immediately west of the baker. No save I/O.
use anyhow::{Context, Result, ensure};
use crystal_core::input::GameButton;
use crystal_core::northstar::berries::Berry;

use super::{
    BevyRuntimeShell, FieldPackPocket, VisibleShellController, mark_runtime_snapshot_dirty,
    open_visible_field_pack_pocket, selected_vertical_menu, visible_field_dialogue_is_entirely_consumed,
};

pub(super) fn frame(mut shell: BevyRuntimeShell, request: &str) -> Result<BevyRuntimeShell> {
    ensure!(shell.shell.current_map_name() == "MnNorthShorePieShop", "expected Route 11 bakery");
    let state = shell.shell.session_mut().state_mut();
    state.money = 3250;
    for n in [6, 8] {
        state.flags.event_flags.insert(format!("EVENT_MN_GYM_{n}_DEFEATED"), true);
    }
    for (i, berry) in Berry::ALL.into_iter().enumerate() {
        let fruit = &shell.runtime.data().items[berry.item()];
        ensure!(state.bag.add_item(fruit, 3 + (i % 6) as u16).map_err(anyhow::Error::msg)?, "stock");
    }
    mark_runtime_snapshot_dirty(&mut shell);
    if request == "fruit" {
        open_visible_field_pack_pocket(&mut shell, FieldPackPocket::Custom("FRUIT".into()))?;
        return Ok(shell);
    }
    let mut c = VisibleShellController { shell };
    // Use the same input that turns a player toward the blocked counter.
    // This advances the world clock before the first menu choice.
    c.press(GameButton::Right)?;
    if request == "room" { return Ok(c.shell); }
    c.press(GameButton::A)?;
    select(&mut c, "BAKE PIES", request != "counter")?;
    if request == "counter" { return Ok(c.shell); }
    if request == "mix" {
        for row in ["MIX TWO", "BOLD", "RASPBERRY", "MORE", "TART"] {
            select(&mut c, row, true)?;
        }
        select(&mut c, "JUNEBERRY", false)?;
        return Ok(c.shell);
    }
    select(&mut c, "HOUSE PIES", request != "menu")?;
    if request == "menu" { return Ok(c.shell); }
    select(&mut c, "SPLIT ROCK", request != "house")?;
    if request == "house" { return Ok(c.shell); }
    select(&mut c, "REVIEW ORDER", request != "batch")?;
    if request == "batch" { return Ok(c.shell); }
    select(&mut c, "BAKE", request != "confirm")?;
    if request == "confirm" { return Ok(c.shell); }
    ensure!(matches!(request, "pies" | "give"), "unknown bakery frame {request}");
    // Order four more fillings through the very same clerk. One of them
    // combines two individual berries, the others come from the house book.
    for route in [
        &["MIX TWO", "BOLD", "RASPBERRY", "MORE", "TART", "JUNEBERRY"][..],
        &["HOUSE PIES", "MORE", "TWIN PORTS"][..],
        &["HOUSE PIES", "MORE", "ITASCA"][..],
        &["HOUSE PIES", "MORE", "MORE", "NORTHERN LIGHTS"][..],
    ] {
        select(&mut c, "BAKE PIES", true)?;
        for &row in route { select(&mut c, row, true)?; }
        select(&mut c, "REVIEW ORDER", true)?;
        select(&mut c, "BAKE", true)?;
    }
    select(&mut c, "BAKE PIES", false)?;
    c.press(GameButton::B)?;
    c.wait_frames(8)?;
    for name in ["SPLIT_ROCK", "BREAKAWAY", "TWIN_PORTS", "ITASCA", "NORTHERN_LIGHTS"] {
        ensure!(c.shell.shell.session().state().bag.items.get(&format!("MN_PIE_{name}")) == Some(&1),
            "order for {name} did not reach the Pack");
    }
    open_visible_field_pack_pocket(&mut c.shell, FieldPackPocket::Custom("PIES".into()))?;
    if request == "give" {
        c.press(GameButton::Down)?;
        c.press(GameButton::A)?;
        c.press(GameButton::Down)?;
    }
    Ok(c.shell)
}

fn select(c: &mut VisibleShellController, title: &str, confirm: bool) -> Result<()> {
    for _ in 0..30 {
        c.wait_frames(12)?;
        let snap = c.shell.shell.presentation_snapshot()?;
        if let Some(menu) = snap.ui.menu.as_ref().filter(|m| m.window_open)
            && let Some(cursor) = &c.shell.menu_cursor
            && visible_field_dialogue_is_entirely_consumed(&c.shell, &snap)
        {
            let rows = selected_vertical_menu(menu, &c.shell.menu_cursor)?;
            let index = rows.options.iter().position(|s| s.trim() == title)
                .with_context(|| format!("missing {title} in {:?}", rows.options))?;
            let current = cursor.option_index;
            for _ in current..index { c.press(GameButton::Down)?; }
            for _ in index..current { c.press(GameButton::Up)?; }
            if confirm { c.press(GameButton::A)?; }
            return Ok(());
        }
        c.press(GameButton::A)?;
    }
    anyhow::bail!("did not reach {title}")
}
