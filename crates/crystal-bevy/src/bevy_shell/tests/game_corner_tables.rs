//! One script interaction, multiple cabinets, one Coin Case across Continue.

use crystal_core::input::GameButton::{A, B, Down, Right, Select, Up};
use crystal_runtime::RuntimeShellPhase;

use super::{ROOM, press, ready};
use crate::bevy_shell::VisibleShellController;

fn read(c: &mut VisibleShellController, label: &str) -> (u16, String) {
    let s = c.snapshot().expect("machine and wallet snapshot");
    assert_eq!(s.overworld.map_name, ROOM);
    assert_eq!((s.overworld.tile.x, s.overworld.tile.y), (5, 6));
    assert_eq!(s.phase, RuntimeShellPhase::Text);
    assert!(s.ui.text_window_open && s.ui.menu.is_none() && s.ui.pending_yes_no.is_none());
    let text = s.ui.text.expect("cabinet owns text");
    assert_eq!(text.label, format!("visible-shell:{label}"));
    (s.trainer.coins, text.asm_text.expect("cabinet controls"))
}

fn check_wallet(c: &mut VisibleShellController, expected: u16) {
    let s = c.snapshot().expect("closed Game Corner");
    assert_eq!(s.phase, RuntimeShellPhase::Overworld);
    assert!(!s.ui.text_window_open && s.ui.text.is_none());
    assert!(!c.has_pending_script_work());
    assert_eq!(s.trainer.coins, expected);
    assert!(
        s.bag
            .key_items
            .iter()
            .any(|item| item.item_id == "COIN_CASE" && item.quantity == 1)
    );
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_game_corner_controller_blackjack_switches_and_saves_one_return() {
    let mut c = ready((5, 6));
    press(&mut c, Right);
    press(&mut c, A);
    assert_eq!(read(&mut c, "slots").0, 20);
    press(&mut c, Select);
    assert!(read(&mut c, "game_corner").1.contains("> SLOTS"));
    press(&mut c, Down);
    assert!(read(&mut c, "game_corner").1.contains("> BLACKJACK"));
    press(&mut c, A);
    press(&mut c, Right);
    let (coins, bet) = read(&mut c, "blackjack");
    assert_eq!(coins, 20);
    assert!(bet.contains("BET 4") && bet.contains("A DEAL"));
    press(&mut c, A);
    let (coins, deal) = read(&mut c, "blackjack");
    let stood = deal.contains("B STAND");
    if stood {
        assert_eq!(coins, 16);
        assert!(deal.contains("hidden"));
        press(&mut c, B);
    }
    // Both naturals settle on the deal. A regular hand must reach the
    // decision first, and standing can never collect the natural bonus.
    let (balance, result) = read(&mut c, "blackjack");
    assert!(
        result.contains("A BETS") && !result.contains("hidden"),
        "{result}"
    );
    let expected = if result.contains("PUSH") {
        20
    } else if stood && (result.contains("DEALER BUST") || result.contains("YOU WIN!")) {
        24
    } else if !stood && result.contains("BLACKJACK!") {
        26
    } else {
        let loss = if stood {
            "DEALER WINS"
        } else {
            "DEALER BLACKJACK"
        };
        assert!(result.contains(loss), "{result}");
        16
    };
    assert_eq!(balance, expected, "{result}");
    c.wait_frames(240).expect("hold the settled hand");
    assert_eq!(read(&mut c, "blackjack"), (balance, result));
    press(&mut c, A);
    assert_eq!(read(&mut c, "blackjack").0, balance);
    press(&mut c, B);
    assert!(read(&mut c, "game_corner").1.contains("> BLACKJACK"));

    // Cycle through both other floors before leaving the original map event.
    for button in [Up, Select, A] {
        press(&mut c, button);
    }
    assert_eq!(read(&mut c, "card_flip").0, balance);
    for button in [Select, Select, Select, A] {
        press(&mut c, button);
    }
    assert_eq!(read(&mut c, "slots").0, balance);
    press(&mut c, Select);
    press(&mut c, B);
    check_wallet(&mut c, balance);

    let path = std::env::temp_dir().join(format!(
        "geothite-blackjack-{}.crystalsave",
        std::process::id()
    ));
    c.save(&path).expect("save the settled wallet");
    let loaded = VisibleShellController::load_save(
        c.shell.asset_root.clone(),
        c.shell.runtime.clone(),
        path.clone(),
        None,
    );
    crystal_core::save::erase_save_game(path).expect("remove test save and backup");
    let mut continued = loaded.expect("continue after changing cabinets");
    check_wallet(&mut continued, balance);
    press(&mut continued, Down);
    if continued.snapshot().expect("face south").overworld.tile.y == 6 {
        press(&mut continued, Down);
    }
    let tile = continued.snapshot().expect("walk away").overworld.tile;
    assert_eq!((tile.x, tile.y), (5, 7));
}
