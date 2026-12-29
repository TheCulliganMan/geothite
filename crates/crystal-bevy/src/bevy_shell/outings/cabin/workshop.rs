//! Deeds, furnishings and keepsakes. Each purchase is staged on a copy
//! until both the placement and money checks have succeeded.
use crystal_core::northstar::{Cabin, Furniture, Nest};
use crystal_core::state::GameState;

pub(super) const SITES: [(&str, u32, &str); 3] = [
    ("PINE BAY", 2500, "BEMIDJI"),
    ("RED ROCK", 4200, "DULUTH"),
    ("LOOBIT COVE", 6500, "BRAINERD"),
];
pub(super) const ROOMS: [&str; 3] = ["GREAT ROOM", "SUN LOFT", "STUDIO"];
pub(super) const WALLS: [&str; 6] = ["CEDAR", "LAKE", "FERN", "PLUM", "IVORY", "CORAL"];
pub(super) const BOARDS: [&str; 6] = ["HONEY", "BIRCH", "WALNUT", "MOSS", "SLATE", "CHERRY"];
pub(super) const GOODS: [(&str, u32, &str); 24] = [
    ("QUILT BED", 640, "DAILY TEAM NAP"),
    ("READING CHAIR", 260, "SIT WITH YOUR TEAM"),
    ("OAK TABLE", 360, "A PLACE FOR TEA"),
    ("LANTERN", 150, "SWITCH THE LIGHTS"),
    ("BIRCH SHELF", 420, "BROWSE TROPHIES"),
    ("STONE HEARTH", 850, "GLOWING EMBERS"),
    ("RADIO", 475, "HEAR THE STATION"),
    ("WALL CLOCK", 190, "CHECK LOCAL TIME"),
    ("CABIN ARCADE", 1250, "CHECK YOUR BEST"),
    ("TELESCOPE", 500, "24 HOUR FORECAST"),
    ("PORTRAIT STAND", 260, "OPEN YOUR ALBUM"),
    ("TINY OVEN", 600, "COOK A TEAM MEAL"),
    ("POTTED FERN", 135, "NORTHWOODS GREEN"),
    ("MODEL CANOE", 310, "OPEN THE CATCH LOG"),
    ("BALL CUSHION", 180, "A SOFT LANDING"),
    ("SAILBOAT", 250, "A CANVAS SAIL"),
    ("CHAMPION CUP", 0, "ENTER HALL OF FAME"),
    ("FRONTIER STAR", 0, "ALL 6 FRONTIER MEDALS"),
    ("DERBY GOLD", 0, "GOLD DERBY FINISH"),
    ("PIN TABLE", 0, "ALL 6 PIN BOOK STAMPS"),
    ("PHOTO RIBBON", 0, "ALL 8 PHOTO CHALLENGES"),
    ("GOLDEN SPOON", 0, "COOK ALL 4 RECIPES"),
    ("FESTIVAL FLAG", 0, "VISIT 4 FESTIVALS"),
    ("NURSERY BELL", 0, "HATCH A NURSERY EGG"),
];

/// The display case and the workshop use the same milestones. A trainer
/// can meet a goal long before buying a home.
pub(super) fn milestones(state: &GameState) -> [(u32, u32); 8] {
    let log = &state.northstar;
    let champion = state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty();
    let hatched = log
        .families
        .iter()
        .any(|f| matches!(f.nest, Nest::Hatched { .. }));
    [
        (u32::from(champion), 1),
        (log.frontier.medals() as u32, 6),
        (u32::from(log.fishing.medals[2]), 1),
        (log.arcade.stamps.count_ones(), 6),
        (log.challenges.count_ones(), 8),
        (log.recipes.count_ones(), 4),
        (log.festival_stamps.count_ones(), 4),
        (u32::from(hatched), 1),
    ]
}

pub(super) fn award(state: &mut GameState) {
    if !state.northstar.cabin.owned {
        return;
    }
    for (i, (progress, goal)) in milestones(state).into_iter().enumerate() {
        if progress >= goal {
            state.northstar.cabin.goods[16 + i] = 1;
        }
    }
}

pub(super) fn furnished(plot: usize) -> Cabin {
    let mut home = Cabin {
        owned: true,
        rooms: 1,
        plot: plot as u8,
        walls: [[0, 4, 3], [1, 4, 5], [2, 0, 4]][plot],
        boards: [[0, 1, 5], [4, 0, 2], [1, 5, 0]][plot],
        ..Default::default()
    };
    for (x, y, kind) in [
        (0, 0, 0),
        (4, 0, 5),
        (8, 0, 4),
        (3, 2, 1),
        (4, 2, 2),
        (6, 1, 3),
        (1, 3, 12),
        (7, 4, [13, 9, 6][plot]),
    ] {
        home.goods[kind as usize] += 1;
        home.floor.push(Furniture {
            room: 0,
            x,
            y,
            rotation: 0,
            kind,
        });
    }
    home
}

pub(super) fn install(
    home: &mut Cabin,
    money: &mut u32,
    item: Furniture,
    from: Option<usize>,
) -> Result<(), &'static str> {
    let (plan, price) = placement(home, *money, item, from)?;
    *money -= price;
    *home = plan;
    Ok(())
}

pub(super) fn placement(
    home: &Cabin,
    money: u32,
    item: Furniture,
    from: Option<usize>,
) -> Result<(Cabin, u32), &'static str> {
    let mut plan = home.clone();
    if let Some(i) = from {
        if i >= plan.floor.len() {
            return Err("CHECK THE PIECE");
        }
        plan.floor.remove(i);
    }
    let price = if plan.available(item.kind) == 0 {
        if item.kind >= 16 {
            return Err("TROPHY IS LOCKED");
        }
        plan.goods[item.kind as usize] += 1;
        GOODS[item.kind as usize].1
    } else {
        0
    };
    if money < price {
        return Err("NOT ENOUGH MONEY");
    }
    if Cabin::doorway(item.x, item.y) {
        return Err("DOORWAY RESERVED");
    }
    if plan.at(item.room, item.x, item.y).is_some() {
        return Err("TILE OCCUPIED");
    }
    if plan.floor.iter().filter(|p| p.room == item.room).count() >= 15 {
        return Err("15 PIECES PER ROOM");
    }
    plan.floor.push(item);
    plan.validate().map_err(|_| "KEEP A CLEAR PATH")?;
    Ok((plan, price))
}

#[cfg(test)]
mod tests {
    use super::{Furniture, furnished, install};

    #[test]
    fn blocked_placement_keeps_money_and_a_move_never_charges_twice() {
        let mut home = furnished(1);
        let before = home.clone();
        let mut money = 300;
        let piece = Furniture {
            kind: 3,
            room: 0,
            x: 4,
            y: 4,
            rotation: 0,
        };
        assert!(install(&mut home, &mut money, piece, None).is_err());
        assert_eq!(home, before);
        assert_eq!(money, 300);
        let piece = Furniture {
            x: 2,
            y: 2,
            ..piece
        };
        install(&mut home, &mut money, piece, None).expect("second lantern");
        let i = home.floor.len() - 1;
        install(&mut home, &mut money, Furniture { x: 6, ..piece }, Some(i)).expect("move");
        assert_eq!(money, 150);
        assert_eq!(home.goods[3], 2);
    }
}
