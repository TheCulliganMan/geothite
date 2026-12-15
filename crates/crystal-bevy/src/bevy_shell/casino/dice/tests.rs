use crystal_core::input::GameButton::{A, B, Down, Left, Right, Up};
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::{Game, Pick, THROW, Wallet};

// Choose a reproducible series for this isolated wallet, then use the ordinary
// input path for every wager, throw and credit.
fn seed_for(outcomes: &[Pick]) -> u64 {
    (0..16_384)
        .find(|&seed| {
            let mut seed = seed;
            let mut coins = 0;
            let mut wallet = Wallet::new(&mut coins, &mut seed);
            outcomes.iter().all(|pick| {
                let sum = 2 + wallet.draw(6) + wallet.draw(6);
                *pick == Pick::for_sum(sum as u8)
            })
        })
        .expect("short dice sequence in fixture seed range")
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut coins = 20;
    let mut seed = seed_for(&[Pick::Seven]);
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    let betting = game.render(wallet.coins());
    for key in [Right, Up, A] {
        game.input(key, &mut wallet);
    }
    game.tick(16);
    let tumbling = game.render(wallet.coins());
    game.tick(THROW);
    vec![
        ("dice", betting),
        ("dice-roll", tumbling),
        ("dice-win", game.render(wallet.coins())),
    ]
}

#[test]
fn all_sums_have_exactly_one_winner() {
    let mut totals = [0; 3];
    for a in 1..=6 {
        for b in 1..=6 {
            totals[Pick::for_sum(a + b) as usize] += 1;
        }
    }
    assert_eq!(totals, [15, 6, 15]);
}

#[test]
fn credits_once_and_banks_after_a_change_of_pick() {
    let mut coins = 3;
    let mut seed = seed_for(&[Pick::Under, Pick::Over]);
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(Down, &mut wallet);
    assert_eq!(game.bet, 3);
    game.input(Up, &mut wallet);
    assert_eq!(game.bet, 1);
    game.input(A, &mut wallet);
    assert_eq!(wallet.coins(), 4);
    let mut skipped = game.clone();
    assert!(!skipped.input(B, &mut wallet));
    for _ in 0..THROW {
        game.render(wallet.coins());
        game.tick(1);
    }
    assert_eq!(game, skipped);
    assert_eq!(wallet.coins(), 4);
    game.input(Left, &mut wallet);
    assert_eq!(game.pick, Pick::Over);
    game.input(A, &mut wallet);
    game.tick(usize::MAX);
    assert_eq!(wallet.coins(), 6);
    assert!(game.lines(6).contains("A RISK 4 B BANK"));
    assert!(!game.input(B, &mut wallet));
    assert_eq!(game.last, None);
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), 6);
}

#[test]
fn three_sevens_end_the_run_and_a_full_case_suppresses_the_next_wager() {
    for (start, expected, rounds) in [(5, 1_080, 3), (9_998, GAME_CORNER_MAX_COINS, 1)] {
        let mut coins = start;
        let mut seed = seed_for(&[Pick::Seven; 3]);
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::new();
        game.input(Right, &mut wallet);
        game.input(Down, &mut wallet);
        assert_eq!(game.bet, 5);
        for _ in 0..rounds {
            game.input(A, &mut wallet);
            game.render(wallet.coins());
            game.input(A, &mut wallet);
            let (status, controls) = game.prompts(wallet.coins());
            assert!(status.ends_with(&format!("PAID {}", wallet.coins() - (start - 5))));
            assert!(status.chars().count() <= 26 && controls.chars().count() <= 26);
            game.render(wallet.coins());
        }
        assert_eq!(wallet.coins(), expected);
        let text = game.lines(expected);
        assert!(text.contains(if rounds == 3 {
            "PAID 1080"
        } else {
            "CASE FULL   PAID 6"
        }));
        assert!(!text.contains("RISK"));
        game.input(A, &mut wallet);
        assert_eq!(game.last, None);
        assert_eq!(wallet.coins(), expected);
    }
}

#[test]
fn losing_the_last_coin_leaves_the_table_available_to_exit() {
    let mut coins = 1;
    let mut seed = seed_for(&[Pick::Seven]);
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    game.tick(THROW);
    assert!(game.lines(0).contains("LOST 1"));
    assert!(!game.input(A, &mut wallet));
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), 0);
}
