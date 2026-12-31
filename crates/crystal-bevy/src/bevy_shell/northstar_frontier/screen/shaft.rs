//! Cage manifest and return ticket. The same labels describe the current
//! opponent, lead and destination on the text controller.
use crystal_core::northstar::frontier::{FrontierRecords, GOLD_STREAK, SILVER_STREAK, Venue};

use super::super::{art, league, mine};
use super::{
    CORAL, CREAM, DEEP, DENIM, GOLD, ICE, INK, Ink, MINT, Screen, Session, balance, center,
    footer, header, label, medal, prose, short, sprite,
};

pub(super) fn enamel(venue: Venue, best: u32) -> Ink {
    match (venue, best) {
        (Venue::Mine, GOLD_STREAK..) => GOLD,
        (Venue::Mine, SILVER_STREAK..) => ICE,
        _ => art::accent(venue),
    }
}

pub(super) fn book(s: &mut Screen, desk: &FrontierRecords, frame: u64) {
    let record = &desk.results[Venue::Mine as usize];
    let rim = enamel(Venue::Mine, record.best);
    header(s, "SHIFT BOOK", &balance(desk.points), rim);
    let owned = record.medals != 0;
    medal(s, Venue::Mine, 6, 15, 2, owned.then_some(rim), frame);
    label(s, 48, 17, &format!("STREAK {}", record.streak), MINT);
    label(s, 48, 28, &format!("BEST {}", record.best), CREAM);
    label(s, 48, 39, &format!("CLEARS {}", record.medals), ICE);
    label(s, 48, 50, &format!("NEXT PRIZE {} BP", desk.mine_prize()), GOLD);
    let ranks = [
        (7, "PICKAXE", owned),
        (SILVER_STREAK, "SILVER  FLINT", record.best >= SILVER_STREAK),
        (GOLD_STREAK, "GOLD    FLINT", record.best >= GOLD_STREAK),
    ];
    for (i, (target, title, earned)) in ranks.into_iter().enumerate() {
        let y = 64 + i * 13;
        s.rect(3, y - 2, 154, 11, if earned { DENIM } else { DEEP });
        label(s, 6, y, &format!("{target:2}  {title}"), if earned { GOLD } else { ICE });
        if earned {
            label(s, 119, y, "EARNED", MINT);
        } else {
            let left = target.saturating_sub(record.streak);
            label(s, 113, y, &format!("{left:2} LEFT"), CREAM);
        }
    }
    center(s, 103, "ONLY BOUT 7 PAYS BP", GOLD);
    center(s, 113, "KEEP WINNING ACROSS SETS", CREAM);
    center(s, 123, "LOSS OR RETIRE RESETS RUN", CORAL);
    footer(s, "A OR B RETURN TO RULES");
}

pub(super) fn draw(s: &mut Screen, ui: &Session, desk: &FrontierRecords, frame: u64) {
    let Some(round) = &ui.opponent else { return };
    let Some(stop) = round.stop else { return };
    let color = art::accent(Venue::Mine);
    let bout = format!("BOUT {}/{}", stop.index + 1, stop.depths.len());
    header(s, "SOUDAN NO. 8", &bout, color);
    art::shaft(s, stop, frame, ui.cage_departure);
    if s.pixels.is_empty() {
        let levels = stop.depths.map(|n| n.to_string()).join(" ");
        s.labels.push(format!("LEVELS DOWN {levels}"));
    } else {
        for (i, level) in stop.depths.into_iter().enumerate() {
            let ink = match i.cmp(&stop.index) {
                std::cmp::Ordering::Less => MINT,
                std::cmp::Ordering::Equal => GOLD,
                std::cmp::Ordering::Greater => ICE,
            };
            label(s, 3, 37 + i * 10, &format!("{level:02}"), ink);
        }
    }
    label(s, 57, 16, &format!("DOWN TO LEVEL {}", stop.depth()), color);
    label(s, 57, 26, stop.station, CREAM);
    let clue = round.team[0].species.type1.trim_end_matches("_TYPE");
    label(s, 57, 36, &format!("VS {}", short(&round.name, 14)), GOLD);
    label(s, 57, 46, &format!("OPENS {clue}"), ICE);
    let goal = match stop.win {
        SILVER_STREAK => "SILVER MATCH".to_owned(),
        GOLD_STREAK => "GOLD MATCH".to_owned(),
        _ if round.boss => "BOSS  2341 FT".to_owned(),
        _ => format!("CLEAR FOR {} BP", desk.mine_prize()),
    };
    label(s, 57, 56, &goal, MINT);

    for (i, mon) in ui.team.iter().enumerate() {
        let x = 58 + i * 33;
        let here = i == ui.cursor;
        s.rect(x, 66, 29, 21, if here { GOLD } else { DENIM });
        s.rect(x + 1, 67, 27, 19, if here { DENIM } else { DEEP });
        sprite(s, ui, mon, x + 7, 68, if here { frame } else { 0 });
        if i == 0 {
            s.rect(x, 66, 5, 5, MINT);
            s.rect(x + 2, 68, 1, 1, INK);
        }
    }
    let cursor = &ui.team[ui.cursor];
    label(s, 57, 90, &format!("> {}", cursor.nickname), GOLD);
    label(s, 57, 100, &format!("LEAD {}", ui.team[0].nickname), MINT);
    let record = &desk.results[Venue::Mine as usize];
    s.rect(0, 109, 160, 10, DEEP);
    center(s, 110, &format!("STREAK {}   BEST {}", record.streak, record.best), ICE);
    center(s, 121, "L/R PICK  A LEAD SEL TEAM", CREAM);
    footer(s, "START BATTLE      B PAUSE");
}

pub(super) fn result(s: &mut Screen, ui: &Session, desk: &FrontierRecords, frame: u64) {
    let Some(card) = &ui.result else { return };
    let Some(stop) = ui.opponent.as_ref().and_then(|r| r.stop) else { return };
    let site = league::site(Venue::Mine);
    let best = desk.results[Venue::Mine as usize].best;
    let ink = enamel(Venue::Mine, best);
    let title = if !card.win {
        "SHIFT ENDED"
    } else if card.champion {
        "SIX MEDALS!"
    } else if card.boss {
        "SHIFT CLEAR"
    } else if card.streak == SILVER_STREAK {
        "SILVER PICKAXE"
    } else if card.streak == GOLD_STREAK {
        "GOLD PICKAXE"
    } else {
        "VICTORY"
    };
    header(s, title, &balance(desk.points), ink);
    if card.win && card.boss {
        medal(s, Venue::Mine, 63, 15, 2, Some(ink), frame);
        let prize = match mine::grade(best) {
            "PICKAXE" => "PICKAXE MEDAL".into(),
            grade => format!("{grade} PICKAXE"),
        };
        center(s, 64, &prize, ink);
        center(s, 75, &format!("+{} BP   STREAK {}", card.payout, card.streak), GOLD);
        let note = match card.streak {
            SILVER_STREAK => "Flint taps your lamp. See you at forty-nine.",
            GOLD_STREAK => "Flint holds the gate. This ride is yours.",
            _ if card.first => site.victory,
            _ => "New shift, fresh draw. Your streak continues.",
        };
        prose(s, 88, 2, note);
        center(s, 109, "LEVEL 27   2341 FT DOWN", MINT);
    } else {
        art::building(s, Venue::Mine, 58, 18, frame);
        center(s, 56, &format!("LEVEL {}   {}", stop.depth(), stop.station), ink);
        center(s, 68, &format!("STREAK {}    BEST {best}", card.streak), GOLD);
        if let Some(next) = stop.next().filter(|_| card.win) {
            center(s, 81, &format!("NEXT DOWN TO LEVEL {next}"), MINT);
            center(s, 94, "HP PP AND ITEMS RESTORED", CREAM);
            center(s, 106, &format!("SHIFT PRIZE {} BP", desk.mine_prize()), GOLD);
            center(s, 119, "PAUSE TO SAVE IN FIELD", ICE);
            footer(s, "A DESCEND  SEL LOG B PAUSE");
            return;
        }
        let note = match stop.win {
            SILVER_STREAK => "Flint folds his gloves. Try a different lead.",
            GOLD_STREAK => "Flint tips his cap. I'll keep a lamp for you.",
            _ => site.defeat,
        };
        prose(s, 80, 3, note);
        center(s, 109, "STREAK RESET   BP KEPT", CORAL);
    }
    center(s, 120, "SELECT MATCH LOG", ICE);
    footer(s, "A RULES START CASE  B MAP");
}
