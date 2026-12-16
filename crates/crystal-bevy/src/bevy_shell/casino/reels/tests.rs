use crystal_core::input::GameButton::{A, B, Down, Right, Up};
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::cascade::{Cascade, FLASH, Wave};
use super::{Cue, Game, Phase, Reels, Wallet, stop};

// Find small reproducible examples through the same bounded draws as play.
fn loobit_seed() -> u64 {
    (0..65_536)
        .find(|&seed| {
            let mut random = seed;
            let mut coins = 1;
            let mut wallet = Wallet::new(&mut coins, &mut random);
            wallet.draw(7) == 0 && wallet.draw(7) == 0 && wallet.draw(7) != 0 && wallet.draw(7) == 0
        })
        .expect("a pair of Loobit followed by a third")
}

fn cascade_seed() -> u64 {
    (0..4096)
        .find(|&seed| {
            let mut random = seed;
            let mut coins = 1;
            let mut cascade = Cascade::new();
            cascade.spin(&mut Wallet::new(&mut coins, &mut random));
            cascade.waves.get(1).is_some_and(|wave| wave.prize > 0)
        })
        .expect("a paid second wave")
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut coins = 20;
    let mut random = loobit_seed();
    let mut wallet = Wallet::new(&mut coins, &mut random);
    let mut lake = Game::hold();
    let mut shots = vec![("loobit-lock", lake.render(wallet.coins()))];
    for key in [A, A, A, Right, A] {
        lake.input(key, &mut wallet);
    }
    shots.push(("loobit-hold", lake.render(wallet.coins())));
    lake.input(Down, &mut wallet);
    lake.tick(usize::MAX);
    shots.push(("loobit-win", lake.render(wallet.coins())));
    let mut random = cascade_seed();
    let mut wallet = Wallet::new(&mut coins, &mut random);
    let mut party = Game::cascade();
    shots.push(("party-rush", party.render(wallet.coins())));
    party.input(A, &mut wallet);
    party.tick(stop(4) + 5);
    shots.push(("party-hit", party.render(wallet.coins())));
    party.tick(FLASH + 5);
    shots.push(("party-drop", party.render(wallet.coins())));
    shots
}

#[test]
fn no_credit_no_spin_and_no_second_charge_during_reveal() {
    for mut game in [Game::hold(), Game::cascade()] {
        let mut random = 19;
        let mut coins = 0;
        let mut wallet = Wallet::new(&mut coins, &mut random);
        assert!(!game.tick(1));
        game.input(A, &mut wallet);
        assert_eq!(game.phase, Phase::Betting);
        assert_eq!(*wallet.random, 19);
        assert!(game.lines(0).contains("NEED 1 COIN"));
        *wallet.coins = 3;
        game.input(Down, &mut wallet);
        assert_eq!(game.bet, 3);
        game.input(Up, &mut wallet);
        assert_eq!(game.bet, 1);
        game.input(A, &mut wallet);
        assert_eq!(game.take_cue(), Some(Cue::Spin));
        assert_eq!(game.take_cue(), None);
        let committed = (wallet.coins(), *wallet.random);
        let mut skipped = game.clone();
        assert!(!skipped.input(B, &mut wallet));
        let end = game.end;
        let start = game.render(wallet.coins());
        assert!(game.tick(stop(0)));
        assert_eq!(game.take_cue(), Some(Cue::Stop));
        assert_ne!(game.render(wallet.coins()), start);
        for _ in stop(0)..end {
            game.tick(1);
            assert_eq!(game.render(wallet.coins()).len(), 160 * 144 * 4);
        }
        assert_eq!(game, skipped);
        assert!(!game.tick(usize::MAX));
        assert_eq!(committed, (wallet.coins(), *wallet.random));
    }
}

#[test]
fn two_holds_keep_the_pair_for_one_free_draw_or_bank_without_a_draw() {
    for bank in [false, true] {
        let mut coins = 1;
        let mut seed = loobit_seed();
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::hold();
        for key in [A, A, A, Right, A, Right, A] {
            game.input(key, &mut wallet);
        }
        assert_eq!(wallet.coins(), 0);
        assert_eq!(game.phase, Phase::Hold);
        assert!(game.lines(0).contains("B BANK 2"));
        let Reels::Lake(lake) = &game.reels else { unreachable!() };
        assert_eq!(lake.held, [true, true, false]);
        let before = *wallet.random;
        assert!(!game.input(if bank { B } else { Down }, &mut wallet));
        assert_eq!(before == *wallet.random, bank);
        game.tick(usize::MAX);
        assert_eq!(game.take_cue(), Some(Cue::Win));
        assert_eq!(wallet.coins(), if bank { 2 } else { 18 });
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), if bank { 2 } else { 18 });
    }
}

#[test]
fn runs_pay_once_and_columns_fall_without_reordering_survivors() {
    let rows = [[0, 0, 0, 1, 2], [2, 3, 3, 3, 3], [4; 5]];
    let first = Wave::new(rows, false);
    assert_eq!(first.prize, 3 + 6 + 20);
    assert_eq!(Wave::new(rows, true).prize, 2 * first.prize);
    let mut coins = 0;
    let mut seed = 8;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let next = first.refill(&mut wallet);
    assert_eq!(next[2][0], 2);
    assert_eq!(&next[2][3..], &[1, 2]);
    let middle = Wave::new([[1, 2, 3, 4, 5], [5; 5], [0, 1, 2, 3, 4]], false);
    let next = middle.refill(&mut wallet);
    assert_eq!(next[1], middle.grid[0]);
    assert_eq!(next[2], middle.grid[2]);
}

#[test]
fn double_wave_reveals_without_overfilling_the_case() {
    let mut coins = GAME_CORNER_MAX_COINS;
    let mut seed = cascade_seed();
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::cascade();
    game.input(A, &mut wallet);
    assert_eq!(wallet.coins(), GAME_CORNER_MAX_COINS);
    game.tick(stop(4) + FLASH);
    assert_eq!(game.take_cue(), Some(Cue::Bonus));
    game.input(A, &mut wallet);
    assert_eq!(game.phase, Phase::Settled(1));
    assert!(game.lines(wallet.coins()).contains("WAVE 2 WON"));
    assert!(game.lines(wallet.coins()).contains("CASE FULL   PAID 1"));
    game.input(A, &mut wallet);
    assert_eq!(game.phase, Phase::Betting);
    assert_eq!(wallet.coins(), GAME_CORNER_MAX_COINS);
}
