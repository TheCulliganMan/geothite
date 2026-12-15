use super::{Animation, Phase, VisibleCardFlip, Wager, available, drawn, lines, render};

fn fixture() -> VisibleCardFlip {
    VisibleCardFlip {
        phase: Phase::PlaceBet,
        animation: Animation::None,
        yes_no_index: 0,
        which_card: 0,
        bet_x: 2,
        bet_y: 2,
        round: 0,
        face_card: None,
        coins: 17,
        payout: 0,
        deck: (0..24).map(|face| face.to_string()).collect(),
        revealed: vec![false; 24],
        message: String::new(),
    }
}

pub(super) fn frames() -> Vec<(&'static str, Vec<u8>)> {
    let mut game = fixture();
    game.phase = Phase::AskPlay;
    game.coins = 20;
    let mut frames = vec![("flip-intro", render(&game))];
    game.phase = Phase::ChooseCard;
    game.coins -= 3;
    game.animation = Animation::Cycle {
        frames_until_toggle: 4,
    };
    frames.push(("flip-choose", render(&game)));
    game.phase = Phase::PlaceBet;
    game.animation = Animation::None;
    frames.push(("flip-exact", render(&game)));
    game.round = 7;
    game.which_card = 1;
    for index in [0, 2, 5, 6, 9, 10, 12] {
        game.revealed[index] = true;
    }
    game.bet_x = 4;
    game.bet_y = 0;
    frames.push(("flip-color", render(&game)));
    game.bet_x = 1;
    game.bet_y = 5;
    game.animation = Animation::Turn { frame: 7 };
    frames.push(("flip-turn", render(&game)));
    game.phase = Phase::Result;
    game.revealed[15] = true;
    game.face_card = Some((String::new(), 4));
    game.payout = 18;
    game.coins += 9;
    game.animation = Animation::Payout {
        remaining: 9,
        frames_until_coin: 1,
    };
    frames.push(("flip-win", render(&game)));
    frames
}

#[test]
fn displayed_chances_follow_known_discards_and_all_five_bets() {
    let mut game = fixture();
    game.revealed[0] = true;
    game.revealed[5] = true;
    game.revealed[14] = true;
    for (x, y, title, hits, pays) in [
        (2, 2, "1 OF HEARTS", 0, 72),
        (5, 4, "3 OF SPADES", 1, 72),
        (3, 1, "DIAMONDS", 5, 12),
        (2, 0, "RED", 10, 6),
        (5, 0, "BLACK", 11, 6),
        (1, 5, "RANK 4", 3, 18),
        (0, 3, "1-2", 6, 9),
        (0, 6, "5-6", 8, 9),
    ] {
        game.bet_x = x;
        game.bet_y = y;
        let bet = Wager::inspect(&game);
        assert_eq!(bet.title, title);
        assert_eq!(
            (bet.hits, bet.unseen, bet.pays),
            (hits, 21, pays),
            "{title}"
        );
        assert_eq!(available(&game), hits != 0);
        assert!(lines(&game).contains(&format!("{hits}/21")));
    }
}

#[test]
fn hidden_cards_never_leak_through_art_or_text() {
    let mut game = fixture();
    game.round = 5;
    game.which_card = 1;
    game.deck.swap(11, 21);
    game.animation = Animation::Turn { frame: 7 };
    let (before, text) = (render(&game), lines(&game));
    game.deck.swap(11, 3);
    assert_eq!(drawn(&game), None);
    assert_eq!(render(&game), before);
    assert_eq!(lines(&game), text);
    game.phase = Phase::Result;
    game.animation = Animation::AwaitResult;
    game.face_card = Some((String::new(), 1));
    game.revealed[3] = true;
    assert_eq!(drawn(&game), Some(3));
    assert!(lines(&game).contains("1 OF SPADES"));
    assert_ne!(render(&game), before);
}

#[test]
fn quoted_return_accounts_for_coin_case_limit_during_the_whole_count() {
    let mut game = fixture();
    game.coins = 9996;
    assert!(lines(&game).contains("pays 3."));
    game.phase = Phase::Result;
    game.payout = 72;
    for remaining in (0..=72).rev() {
        game.animation = Animation::Payout {
            remaining,
            frames_until_coin: 1,
        };
        if remaining > 69 {
            assert!(lines(&game).contains("WIN 3"));
            game.coins += 1;
        } else {
            assert!(lines(&game).contains("MAX COINS"));
        }
    }
}

#[test]
fn each_reveal_rotates_the_kept_card_about_its_center() {
    let mut game = fixture();
    // Count the card-colored span at the midpoint. Green felt and table
    // shadows have a smaller red channel than the ink outline.
    let width = |pixels: &[u8]| {
        let at = (56 * 160 + 4) * 4;
        pixels[at..at + 50 * 4]
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|rgba| rgba[0] >= super::NIGHT[0])
            .count()
    };
    for side in 0..2 {
        game.which_card = side;
        let mut spans = Vec::new();
        for frame in 0..24 {
            if frame < 12 {
                game.phase = Phase::PlaceBet;
                game.face_card = None;
            } else {
                game.phase = Phase::Result;
                game.face_card = Some((String::new(), 1));
            }
            game.revealed[side] = frame >= 12;
            game.animation = Animation::Turn { frame };
            spans.push(width(&render(&game)));
        }
        assert_eq!((spans[0], spans[11], spans[12], spans[23]), (39, 3, 3, 39));
        assert!(spans[..12].iter().rev().is_sorted());
        assert!(spans[12..].is_sorted());
    }
}

#[test]
fn all_lcd_labels_and_wagers_fit() {
    let mut game = fixture();
    game.coins = 9999;
    game.round = 11;
    for phase in [
        Phase::AskPlay,
        Phase::PlayAgain,
        Phase::NotEnoughCoins,
        Phase::Shuffled,
    ] {
        game.phase = phase;
        game.yes_no_index = 1;
        render(&game);
    }
    game.phase = Phase::PlaceBet;
    for x in 0..6 {
        for y in 0..8 {
            game.bet_x = x;
            game.bet_y = y;
            if available(&game) {
                render(&game);
            }
        }
    }
    for (_, pixels) in frames() {
        assert_eq!(pixels.len(), 160 * 144 * 4);
        assert!(pixels.as_chunks::<4>().0.iter().all(|rgba| rgba[3] == 255));
    }
}
