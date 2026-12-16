use crystal_core::northstar::arcade::ArcadeRecords;

use super::super::{Cabinet, pinball};
use super::{Combo, Desk, PAGES, Page, Receipt, Run, Status, ledger, prizes};

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let records = ArcadeRecords {
        stamps: 63,
        cleared: 1,
        week: 53,
        plays: 102,
        wins: 44,
        jackpot: 276,
        jackpots: 1,
        reserve: 225,
        cabinets: 1023,
        best: [6310, 3840, 2150],
        scores: [3470, 2770, 925],
        medals: 95,
        payouts: [10, 18, 36, 15, 2, 9, 54, 100, 126, 14],
        biggest: 126,
        ..Default::default()
    };
    let names = ["club", "cups", "medals", "prizes", "records"];
    let mut desk = Desk {
        cursors: [0, 0, 6, 2, 8],
        frame: 36,
        ..Default::default()
    };
    let mut frames = vec![];
    for (name, page) in names.into_iter().zip(PAGES) {
        desk.page = page;
        frames.push((name, desk.render(368, &records)));
    }
    frames
}

#[test]
fn cups_pay_the_increment_once_per_table_per_week() {
    let mut records = ArcadeRecords::default();
    ledger::begin_week(&mut records, 25);
    let mut notice = super::Notice::default();
    let cup = ledger::Cup::new(25, 1);
    let submit = |score, records: &mut ArcadeRecords| {
        let mut best = records.best;
        best[1] = score;
        let receipt = Receipt {
            pin: Some(Run {
                table: 1,
                score,
                book: pinball::Book::from_records(0b001100, best, 2),
            }),
            ..Default::default()
        };
        receipt.settle(Cabinet::Pinball, records)
    };
    for (i, (_, score)) in cup.field.into_iter().enumerate() {
        notice = submit(score, &mut records).expect("first time reaching the rank");
        assert_eq!(usize::from(notice.rank), i + 1);
        assert_eq!(notice.award, [30, 70, 350][i]);
        assert!(submit(score, &mut records).is_none());
    }
    assert_eq!(notice.rank, 3);
    assert_eq!(records.reserve, 450);
    assert_eq!(records.trophies, [1, 1, 1]);
    let saved = records;
    ledger::begin_week(&mut records, 24);
    assert_eq!(records, saved);
    ledger::begin_week(&mut records, 26);
    assert_eq!(records.scores, [0; 3]);
    assert_eq!(ledger::book(&records), ledger::book(&saved));
    assert_eq!(submit(6200, &mut records).expect("next cup").award, 250);
    assert_eq!(records.trophies, [2, 2, 2]);
    records.validate().expect("consistent records");
}

#[test]
fn a_simultaneous_cup_and_jackpot_survive_a_full_case() {
    let mut records = ArcadeRecords::default();
    let entry = Receipt {
        stake: true,
        ..Default::default()
    };
    assert!(entry.settle(Cabinet::Pinball, &mut records).is_none());
    assert_eq!(ledger::pot(&records), 78);
    let payout = Receipt {
        paid: 150,
        pin: Some(Run {
            table: 2,
            score: 7500,
            book: pinball::Book::from_records(48, [0, 0, 7500], 1),
        }),
        ..Default::default()
    };
    let news = payout
        .settle(Cabinet::Pinball, &mut records)
        .expect("prize");
    assert_eq!(news.award, 78 + 250 + 10 + 75 + 200);
    assert_eq!(ledger::pot(&records), 75);
    assert_eq!(records.jackpots, 1);
    let mut coins = 9998;
    assert_eq!(ledger::collect(&mut records, &mut coins), 1);
    assert_eq!(ledger::collect(&mut records, &mut coins), 0);
    assert_eq!(records.reserve, u32::from(news.award - 1));
    coins = 0;
    assert_eq!(ledger::collect(&mut records, &mut coins), news.award - 1);
    assert_eq!(ledger::collect(&mut records, &mut coins), 0);
    records.validate().expect("valid spillover");
}

#[test]
fn staking_and_respin_have_distinct_receipts() {
    let mut records = ArcadeRecords::default();
    for _ in 0..400 {
        let stake = Receipt {
            stake: true,
            ..Default::default()
        };
        stake.settle(Cabinet::LoobitLock, &mut records);
    }
    assert_eq!(ledger::pot(&records), 999);
    let hit = Receipt {
        paid: 18,
        combo: Some(Combo::ThreeLoobit),
        ..Default::default()
    };
    let news = hit
        .settle(Cabinet::LoobitLock, &mut records)
        .expect("jackpot");
    assert_eq!(news.pot, 999);
    assert_eq!(records.plays, 400);
    assert_eq!(records.wins, 1);
    assert_eq!(records.payouts[6], 18);
    let committed = records;
    assert!(
        Receipt::default()
            .settle(Cabinet::LoobitLock, &mut records)
            .is_none()
    );
    assert_eq!(records, committed);
}

#[test]
fn booth_needs_both_the_medals_and_the_price() {
    let prize = prizes::Prize::at(0, 0);
    assert!(prize.eligible(0, 9999).is_err());
    assert!(prize.eligible(1, prize.cost - 1).is_err());
    assert_eq!(prize.eligible(1, prize.cost), Ok(()));
    assert!(prizes::Prize::at(0, 1).eligible(255, 9999).is_err());
}

#[test]
fn labels_and_glass_fit_at_each_selection() {
    let records = ArcadeRecords {
        jackpot: 924,
        medals: 255,
        reserve: u32::MAX,
        plays: u32::MAX,
        wins: u32::MAX,
        ..Default::default()
    };
    for page in PAGES {
        let mut desk = Desk {
            page,
            ..Default::default()
        };
        for i in 0..page.length() {
            desk.cursors[page as usize] = i;
            assert!(desk.lines(9999, &records).contains(page.name()));
            assert_eq!(desk.render(9999, &records).len(), 160 * 144 * 4);
            if page == Page::Prizes {
                desk.status = Status::Confirm;
                assert!(desk.lines(9999, &records).contains("SPEND"));
                desk.status = Status::Browse;
            }
        }
    }
}
