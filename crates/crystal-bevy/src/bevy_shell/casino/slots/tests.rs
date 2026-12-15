use crystal_core::systems::special_routines;

use super::{Animation, Phase, VisibleSlotActor, VisibleSlotMachine};

fn machine(offsets: [usize; 3]) -> VisibleSlotMachine {
    VisibleSlotMachine {
        phase: Phase::Betting,
        animation: Animation::None,
        yes_no_index: 0,
        bet: 3,
        coins: 20,
        payout: 0,
        offsets,
        spin_ticks: [0; 3],
        spinning: [false; 3],
        next_reel: 1,
        actor: None,
        secondary_actor: None,
        background_y_offset: 0,
        windows: special_routines::slot_windows_named(offsets),
        message: "BET 3".into(),
    }
}

pub(super) fn frames() -> Vec<(&'static str, Vec<u8>)> {
    let mut spin = machine([9, 3, 12]);
    spin.phase = Phase::Spinning;
    spin.animation = Animation::Spinning {
        start_delay: 0,
        requested_stop: false,
    };
    spin.next_reel = 2;
    spin.spin_ticks = [0, 2, 1];
    spin.spinning = [false, true, true];
    spin.coins = 17;
    let mut hit = machine([0, 14, 13]);
    hit.phase = Phase::Result;
    hit.animation = Animation::AwaitResult;
    hit.message = "WIN 300".into();
    hit.coins = 317;
    vec![
        ("slots", super::render(&machine([14; 3]))),
        ("slots-spin", super::render(&spin)),
        ("slots-win", super::render(&hit)),
    ]
}

#[test]
fn bet_unlocks_rows_then_diagonals_and_only_a_paid_line_is_lit() {
    for (offsets, cost, line) in [
        ([14; 3], 1, [1; 3]),
        ([0; 3], 2, [0; 3]),
        ([13; 3], 2, [2; 3]),
        ([0, 14, 13], 3, [0, 1, 2]),
        ([13, 14, 0], 3, [2, 1, 0]),
    ] {
        let mut game = machine(offsets);
        assert_eq!(super::awarded(&game), None, "unpaid idle symbols");
        game.phase = Phase::Result;
        game.animation = Animation::AwaitResult;
        game.message = "WIN 300".into();
        for bet in 1..=3 {
            game.bet = bet;
            assert_eq!(super::awarded(&game), (bet >= cost).then_some(line));
            assert_eq!(super::lines(&game).contains("*SEVEN"), bet >= cost);
            assert_eq!(super::render(&game).len(), 160 * 144 * 4);
        }
    }
}

#[test]
fn spinning_reel_scrolls_inside_its_window_before_the_next_stop() {
    let mut game = machine([9, 3, 12]);
    game.phase = Phase::Spinning;
    game.animation = Animation::Spinning {
        start_delay: 0,
        requested_stop: false,
    };
    game.next_reel = 3;
    game.spinning = [false, false, true];
    let start = super::render(&game);
    for tick in 1..=3 {
        game.spin_ticks[2] = tick;
        let rolling = super::render(&game);
        assert_ne!(rolling, start);
        for (row, (a, b)) in start
            .as_chunks::<640>()
            .0
            .iter()
            .zip(rolling.as_chunks::<640>().0)
            .enumerate()
        {
            if (super::TOP..super::BOTTOM).contains(&row) {
                assert_eq!(&a[..4 * 103], &b[..4 * 103], "locked reels");
            } else {
                assert_eq!(a, b, "clip at cabinet edges");
            }
        }
    }
    assert!(super::lines(&game).contains("A STOP REEL"));
    assert!(!super::lines(&game).contains("SELECT GAMES"));
}

#[test]
fn betting_and_replay_prompts_follow_the_wallet_and_cursor() {
    let mut game = machine([14; 3]);
    let idle = super::lines(&game);
    assert!(idle.contains("SEVEN 300"));
    assert!(idle.contains("SELECT GAMES"));
    assert!(!idle.contains("WIN"));
    game.coins = 2;
    assert!(super::lines(&game).contains("DOWN BET"));
    game.phase = Phase::PlayAgain;
    let yes = super::render(&game);
    assert!(super::lines(&game).contains(">YES"));
    game.yes_no_index = 1;
    assert!(super::lines(&game).contains(">NO"));
    assert_ne!(super::render(&game), yes);
}

#[test]
fn jackpot_stays_visible_after_the_counter_reaches_zero() {
    let mut game = machine([14; 3]);
    game.phase = Phase::Result;
    game.animation = Animation::Payout {
        remaining: 1,
        frames_until_coin: 1,
        delay_counter: 598,
    };
    game.payout = 1;
    game.coins = 9_999;
    game.message = "WIN 300".into();
    let paying = super::lines(&game);
    assert!(paying.contains("PAYING OUT"));
    assert!(!paying.contains("A CONTINUE"));
    let before = super::render(&game);
    game.animation = Animation::AwaitResult;
    game.payout = 0;
    let paid = super::lines(&game);
    assert!(paid.contains("WIN 300"));
    assert!(paid.contains("A CONTINUE"));
    assert_ne!(super::render(&game), before);
}

#[test]
fn each_paytable_entry_fits_the_result_and_full_case_labels() {
    let mut game = machine([14; 3]);
    game.phase = Phase::Result;
    game.animation = Animation::AwaitResult;
    game.coins = special_routines::GAME_CORNER_MAX_COINS;
    for symbol in super::icons::SYMBOLS {
        for window in &mut game.windows {
            window[1] = special_routines::slot_symbol_name(symbol).into();
        }
        game.message = format!("WIN {}", special_routines::slot_symbol_payout(symbol));
        let (status, action) = super::prompts(&game);
        assert!(status.ends_with(&game.message));
        assert!(status.chars().count() <= 26 && action.chars().count() <= 26);
        super::render(&game);
    }
}

#[test]
fn bonus_coins_cannot_paint_over_the_wallet_or_buttons() {
    let mut game = machine([12, 10, 14]);
    let before = super::render(&game);
    for (x, y_offset) in [(96, -112), (96, -63), (159, 0), (170, 0)] {
        game.actor = Some(VisibleSlotActor::Golem {
            x,
            y_offset,
            frame: 0,
            frame_tick: 0,
            flip_x: false,
            flip_y: false,
        });
        let after = super::render(&game);
        assert_eq!(&before[..super::TOP * 640], &after[..super::TOP * 640]);
        assert_eq!(
            &before[super::BOTTOM * 640..],
            &after[super::BOTTOM * 640..]
        );
    }
}
