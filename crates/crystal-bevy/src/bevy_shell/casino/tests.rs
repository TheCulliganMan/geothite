use std::path::PathBuf;
use std::time::Duration;

use crystal_core::input::GameButton;
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};

use super::{
    Cabinet, Lobby, Session, Table, Wallet, baccarat, blackjack, cards, club, dice, high_low,
    pachinko, pinball, poker, reels, roulette, slots,
};
use crate::bevy_shell::ring_toss;

fn cabinet(table: Table, random: u64) -> Session {
    Session {
        table,
        random,
        desk: None,
        notice: None,
        clock: Default::default(),
    }
}

fn press(session: &mut Session, coins: &mut u16, key: GameButton) {
    if !session.pace_input(key) {
        let mut wallet = Wallet::new(coins, &mut session.random);
        assert!(!session.table.play(key, &mut wallet).1);
    }
    let _ = session.table.take_cue();
}

fn frame_duration(frame: u64, fps: u64) -> Duration {
    let end = |i: u64| (i * 1_000_000_000).div_ceil(fps);
    Duration::from_nanos(end(frame + 1) - end(frame))
}

/// Isolated LCD sequences at 30 fps. The identical frame deltas feed the
/// cabinet clock for both games. Neither clip reads the field or a save.
pub(in crate::bevy_shell) fn pace_previews() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let mut clips = Vec::new();
    for (name, table) in [
        ("pinball", Table::Pinball(pinball::Game::new())),
        ("pachinko", Table::Pachinko(pachinko::Game::new())),
    ] {
        let mut session = cabinet(table, 123);
        let mut coins = 20;
        let mut frames = Vec::new();
        let mut still = 0;
        for frame in 0..270 {
            let key = match frame {
                0..=11 => None,
                12 => Some(A),
                _ => match &session.table {
                    Table::Pinball(game) if game.flippers_active() => game.preview_tap(),
                    _ if still == 17 => Some(A),
                    _ => None,
                },
            };
            if let Some(key) = key {
                press(&mut session, &mut coins, key);
            }
            let ticks = session.paced_ticks(frame_duration(frame, 30));
            let moving = session.tick(ticks);
            still = if moving { 0 } else { still + 1 };
            let _ = session.table.take_cue();
            frames.push(match &session.table {
                Table::Pinball(game) => game.render(coins, session.clock.pace),
                Table::Pachinko(game) => game.render(coins),
                _ => unreachable!("the two rolling ball cabinets"),
            });
        }
        clips.push((name, frames));
    }
    clips
}

#[test]
fn real_time_pacing_is_independent_of_frame_rate_and_discards_stalls() {
    for fps in [30, 60, 90, 120, 144] {
        let mut session = cabinet(Table::Pinball(pinball::Game::new()), 17);
        let mut coins = 12;
        press(&mut session, &mut coins, A);
        for (choice, expected) in [(None, 30), (Some(Left), 20), (Some(Left), 60)] {
            if let Some(key) = choice {
                press(&mut session, &mut coins, Start);
                press(&mut session, &mut coins, key);
                assert_eq!(session.paced_ticks(Duration::from_secs(2)), 0);
                press(&mut session, &mut coins, A);
            }
            let n = (0..fps)
                .map(|frame| session.paced_ticks(frame_duration(frame, fps)))
                .sum::<usize>();
            assert_eq!(n, expected);
            assert_eq!(session.paced_ticks(Duration::from_secs(2)), 0);
            assert!(session.paced_ticks(Duration::from_millis(99)) <= 2);
            assert_eq!(session.paced_ticks(Duration::ZERO), 0);
            assert_eq!(coins, 11);
        }
    }
}

#[test]
fn pace_menu_cannot_respin_or_repay_a_pachinko_ball() {
    let mut session = cabinet(Table::Pachinko(pachinko::Game::new()), 27);
    let mut coins = 4;
    press(&mut session, &mut coins, A);
    let committed = (session.table.clone(), coins, session.random);
    press(&mut session, &mut coins, Start);
    press(&mut session, &mut coins, Left);
    assert!(session.clock.lines().contains("RELAXED"));
    assert!(!session.tick(100));
    assert_eq!(session.paced_ticks(Duration::from_millis(20)), 0);
    press(&mut session, &mut coins, A);
    assert_eq!((session.table.clone(), coins, session.random), committed);
    assert_eq!(session.paced_ticks(Duration::from_millis(40)), 1);
}

#[test]
fn wallet_rejects_unfunded_bets_and_caps_actual_credits() {
    let mut coins = 1;
    let mut random = 0;
    let mut wallet = Wallet::new(&mut coins, &mut random);
    assert!(!wallet.bet(2));
    assert!(!wallet.bet(0));
    assert!(wallet.bet(1));
    assert!(!wallet.bet(1));
    assert_eq!(wallet.pay(9900), 9900);
    assert_eq!(wallet.pay(500), 99);
    assert_eq!(wallet.pay(3), 0);
    assert_eq!(wallet.coins(), 9999);
}

#[test]
fn every_cabinet_is_selectable_from_both_banks() {
    let records = Default::default();
    for origin in [Cabinet::Slots, Cabinet::CardFlip, Cabinet::LoobitLock] {
        let mut lobby = Lobby::new(origin);
        let mut visited = std::collections::HashSet::new();
        for _ in 0..6 {
            for _ in 0..2 {
                assert!(visited.insert(lobby.choice));
                assert!(lobby.lines(0, &records, None).contains("NEED MORE COINS"));
                assert!(lobby.lines(3, &records, None).contains("A PLAY"));
                assert_eq!(lobby.render(9999, &records, None).len(), 160 * 144 * 4);
                let before = lobby.choice;
                for key in [Left, Right, Up, Down, Select, Select, Select] {
                    lobby.navigate(key);
                }
                assert_eq!(lobby.choice, before);
                lobby.navigate(Down);
            }
            lobby.navigate(Right);
        }
        assert_eq!(visited.len(), 12);
        assert_eq!(lobby.choice, origin);
    }
}

#[test]
fn midway_rule_cards_work_with_an_empty_case_and_preserve_the_seat() {
    let records = Default::default();
    for choice in [
        Cabinet::LoobitLock,
        Cabinet::PartyRush,
        Cabinet::Pinball,
        Cabinet::Pachinko,
    ] {
        let mut lobby = Lobby::new(choice);
        let before = lobby.render(0, &records, None);
        assert!(lobby.lines(0, &records, None).contains("START RULES"));
        lobby.navigate(Start);
        assert!(lobby.showing_rules());
        assert!(!lobby.tick(90));
        assert_ne!(lobby.render(0, &records, None), before);
        assert!(lobby.opens_club(Right));
        lobby.navigate(Select);
        lobby.navigate(B);
        assert_eq!(lobby.render(0, &records, None), before);
        assert_eq!(lobby.choice, choice);
    }
}

#[test]
fn opening_lights_stop_without_changing_the_selected_game() {
    let records = Default::default();
    let mut lobby = Lobby::new(Cabinet::Slots);
    for _ in 0..3 {
        let text = lobby.lines(7, &records, None);
        let initial = lobby.render(7, &records, None);
        assert!(lobby.tick(8));
        assert_ne!(initial, lobby.render(7, &records, None));
        assert!(lobby.tick(usize::MAX));
        assert!(!lobby.tick(10));
        assert_eq!(lobby.lines(7, &records, None), text);
        lobby.navigate(Select);
    }
    assert_eq!(lobby.choice, Cabinet::Slots);
}

#[test]
fn only_moving_tables_request_idle_redraws() {
    for table in [
        Table::Blackjack(blackjack::Game::new()),
        Table::Roulette(roulette::Game::new()),
        Table::Dice(dice::Game::new()),
        Table::Poker(poker::Game::new()),
        Table::Baccarat(baccarat::Game::new()),
        Table::HighLow(high_low::Game::new()),
        Table::LoobitLock(reels::Game::hold()),
        Table::PartyRush(reels::Game::cascade()),
        Table::Pachinko(pachinko::Game::new()),
    ] {
        let mut session = cabinet(table, 42);
        assert!(!session.tick(1));
        let mut coins = 20;
        let mut wallet = Wallet::new(&mut coins, &mut session.random);
        if matches!(session.table, Table::HighLow(_)) {
            assert!(!session.table.play(A, &mut wallet).1);
        }
        assert!(!session.table.play(A, &mut wallet).1);
        assert!(!session.tick(0));
        assert!(session.tick(1));
        assert!(session.tick(usize::MAX));
        assert!(!session.tick(1));
    }
}

#[test]
fn illustrated_tables_fill_the_lcd() -> anyhow::Result<()> {
    let output = std::env::var_os("CRYSTAL_CASINO_CAPTURE").map(PathBuf::from);
    let mut game = roulette::Game::new();
    let records = Default::default();
    let mut frames = vec![
        (
            "floor",
            Lobby::new(Cabinet::Roulette).render(20, &records, None),
        ),
        (
            "aurora",
            Lobby::new(Cabinet::Poker).render(20, &records, None),
        ),
        (
            "midway",
            Lobby::new(Cabinet::Pinball).render(20, &records, None),
        ),
        ("roulette", game.render(20)),
    ];
    let mut coins = 20;
    let mut random = 72;
    let mut wallet = Wallet::new(&mut coins, &mut random);
    game.input(Left, &mut wallet);
    game.input(A, &mut wallet);
    game.tick(72);
    frames.push(("wheel", game.render(wallet.coins())));
    game.tick(72);
    frames.push(("pocket", game.render(wallet.coins())));
    frames.extend(slots::previews());
    frames.extend(cards::previews());
    frames.extend(blackjack::previews());
    frames.extend(dice::previews());
    frames.extend(poker::previews());
    frames.extend(baccarat::previews());
    frames.extend(high_low::previews());
    frames.extend(reels::previews());
    frames.extend(pinball::previews());
    frames.extend(pachinko::previews());
    frames.extend(club::previews());
    frames.extend(ring_toss::previews());
    for (name, pixels) in frames {
        assert_eq!(pixels.len(), 160 * 144 * 4, "{name}");
        assert!(
            pixels.as_chunks::<4>().0.iter().all(|rgba| rgba[3] == 255),
            "{name}"
        );
        if let Some(dir) = &output {
            std::fs::create_dir_all(dir)?;
            let frame = image::RgbaImage::from_raw(160, 144, pixels).expect("full LCD");
            image::imageops::resize(&frame, 480, 432, image::imageops::FilterType::Nearest)
                .save(dir.join(format!("{name}.png")))?;
        }
    }
    Ok(())
}
