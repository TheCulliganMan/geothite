//! Transparent inventory miniatures. The same silhouettes must read on both
//! the shop's dark shelves and the Pack's bright selected row.
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::{Filling, Pie};
use crystal_runtime::RuntimeItemCatalogSnapshot;

use super::{CORAL, EDGE, GOLD, Ink, LAKE, MINT, PAPER, Panel, SKY};

const CRUST: Ink = [181, 87, 42];
const BERRY: Ink = [148, 118, 224];

type Stamp = [&'static str; 10];

const HONEYBERRIES: Stamp = [
    "...##..##.",
    "..#mm##m#.",
    "...#mlm#..",
    "..##ll##..",
    ".#ha##ha#.",
    ".#ha##ha#.",
    ".#aa##ad#.",
    ".#ad##ad#.",
    ".#dd#.##..",
    "..##......",
];

const BRAMBLE: Stamp = [
    "....#.....",
    ".##.#.###.",
    ".#mm#mm#..",
    "..#mlm#...",
    "..#hah#...",
    ".#hahaa#..",
    ".#adahad#.",
    "#hadadad#.",
    ".#ddddd#..",
    "..#####...",
];

const CLUSTER: Stamp = [
    ".###...##.",
    ".#mm#.#m#.",
    "..#mm#m#..",
    "..###l###.",
    ".#haa#haa#",
    ".#aad#aad#",
    ".#dd#haad#",
    "..##haad#.",
    "....#dd#..",
    ".....##...",
];

// Curl the steam above a broad crust so the tin stays shallow at ten pixels.
const PIE: Stamp = [
    "...w..w...",
    "..w..w....",
    "...w..w...",
    "..######..",
    ".#wgagag#.",
    "#gaagdaag#",
    "#wggwggwg#",
    "#ogogogoo#",
    ".#ststst#.",
    "..######..",
];

// The original single blueberry serving has a cut face and a raised heel.
const SLICE: Stamp = [
    "..........",
    ".......##.",
    "....###wg#",
    "..##wgggo#",
    ".#wgogoao#",
    "#ggoahaao#",
    "#ahaadaoo#",
    "#googoo##.",
    ".#####....",
    "..........",
];

const BUN: Stamp = [
    "..........",
    "...####...",
    "..#aagg#..",
    ".#ggwaaog#",
    "#gwooggag#",
    "#agogwaao#",
    "#oagaaago#",
    ".#ooggoo#.",
    "..######..",
    "..........",
];

const SOUP: Stamp = [
    "...w..w...",
    "..w..w....",
    "...w..w...",
    "..######..",
    ".#gmogmg#.",
    "#wwwwwwww#",
    ".#waaaal#.",
    ".#waaall#.",
    "..#lll##..",
    "...###....",
];

const TUB: Stamp = [
    "..##.##...",
    ".#gg#gg##.",
    "#gwgogwgg#",
    "#ogwggogo#",
    ".#wwwwww#.",
    ".#awawaw#.",
    ".#awawaw#.",
    "..#wawa#..",
    "..#llla#..",
    "...####...",
];

const CONE: Stamp = [
    "...####...",
    "..#wwwa#..",
    ".#wwwaaa#.",
    ".#wwaaao#.",
    ".##aaao##.",
    "..#ggog#..",
    "...#og#...",
    "...#go#...",
    "....#g#...",
    "....##....",
];

const STICK: Stamp = [
    "......###.",
    ".....#waa#",
    "....#waao#",
    "...#aagoo#",
    "..#aagao#.",
    "..#agao#..",
    "..#ooo#...",
    "..#g##....",
    ".#g#......",
    ".##.......",
];

const MUG: Stamp = [
    ".##.###...",
    "#ww#www#..",
    "#wwwwww#..",
    "#awaaaw##.",
    "#awaao#w#.",
    "#awawo#.#.",
    "#awaoo#w#.",
    "#aaaoo##..",
    "#wwwww#...",
    ".#####....",
];

const PRETZEL: Stamp = [
    "..........",
    ".###..###.",
    "#gaa##aag#",
    "#a.#go#.a#",
    "#a.#ag#.g#",
    "#g#a##a#a#",
    "#oa#..#ao#",
    ".#gaggag#.",
    "..######..",
    "..........",
];

const FISH: Stamp = [
    "..........",
    "...####...",
    "..#aaaa#.#",
    ".#awwwwa##",
    "#w#ggggaa#",
    "#wgggggo##",
    ".#oooao#.#",
    "..###a#...",
    ".....#....",
    "..........",
];

const BOTTLE: Stamp = [
    "...####...",
    "...#gg#...",
    "...#ww#...",
    "..#waaa#..",
    ".#waaaal#.",
    ".#awwwwl#.",
    ".#awggwl#.",
    ".#waaaal#.",
    "..#alll#..",
    "...####...",
];

const SPRAY: Stamp = [
    "..#######.",
    ".#waaaag#.",
    ".###ll###.",
    ".#.#ww#...",
    "..#waaa#..",
    ".#waaaal#.",
    ".#wawwal#.",
    ".#aawwal#.",
    ".#aaaall#.",
    "..######..",
];

const FRUIT: Stamp = [
    "..##..###.",
    ".#mm##mm#.",
    "..#mlml#..",
    "..######..",
    ".#awaaaa#.",
    "#awwaaaal#",
    "#aaaaaaal#",
    ".#aaaall#.",
    "..#alll#..",
    "...####...",
];

const ROD: Stamp = [
    "...#####..",
    "..#ggaaa#.",
    "..#a###.w.",
    ".#a#....w.",
    ".#a#....w.",
    ".#a###..w.",
    ".#g#mw#.#.",
    "#go#ll#rar",
    "#o#.##..r.",
    "##........",
];

const CANOE: Stamp = [
    "........#.",
    ".......#g#",
    "......#g#.",
    ".....#g#..",
    ".#..#g#..#",
    "#a##g####a",
    "#gwaaaaag#",
    ".#aooooa#.",
    "..######..",
    ".mm..mmmm.",
];

const BICYCLE: Stamp = [
    "......###.",
    "......#ww#",
    ".###..#...",
    "..#a##a#..",
    "..#aaaa#..",
    ".##a#a###.",
    "#ww#ag#ww#",
    "#lga##agl#",
    "#ll#..#ll#",
    ".##....##.",
];

const DEVICE: Stamp = [
    ".......#..",
    "......#g#.",
    "..######..",
    ".#wwwwwa#.",
    ".#wlllla#.",
    ".#wlmmla#.",
    ".#wlllla#.",
    ".#aaagra#.",
    ".#llllll#.",
    "..######..",
];

const ROPE: Stamp = [
    "...####...",
    "..#gagag#.",
    ".#ga###g#.",
    ".#ag#g#a#.",
    ".#ga#a#g#.",
    ".#ag#g#a#.",
    ".#ga###g#.",
    "..#agaga#.",
    "...####ag#",
    ".......##.",
];

const MAIL: Stamp = [
    "..........",
    "..........",
    "##########",
    "#awwwwwwa#",
    "#waawwaaw#",
    "#wwwaawww#",
    "#wwaggaww#",
    "#waawwaaw#",
    "##########",
    "..........",
];

const GEM: Stamp = [
    "...###....",
    "..#waw##..",
    ".#wawwaa#.",
    ".#waawal#.",
    "#awaagal#.",
    "#aawaall#.",
    "#aaaalll#.",
    ".#allll#..",
    "..####....",
    "..........",
];

const CANDY: Stamp = [
    ".......##.",
    "......#aa#",
    "...####wa#",
    "..#wwaa##.",
    "..#waaal#.",
    "..#aaall#.",
    ".##alll#..",
    "#aw####...",
    "#aa#......",
    ".##.......",
];

const CAPSULE: Stamp = [
    ".....###..",
    "....#waa#.",
    "...#waaal#",
    "..#waaal#.",
    ".#wwaal#..",
    "#wwwwl#...",
    "#wwww#....",
    "#wwl#.....",
    ".###......",
    "..........",
];

const CAN: Stamp = [
    "....###...",
    "...##aa#..",
    "..######..",
    "..#wwwa#..",
    "..#wall#..",
    "..#wawa#..",
    "..#wall#..",
    "..#waaa#..",
    "..#wwwa#..",
    "..######..",
];

fn miniature(item: &RuntimeItemCatalogSnapshot) -> Option<(&'static Stamp, Ink)> {
    Some(match item.item_id.as_str() {
        "MN_BUTTER_ROLL" => (&BUN, GOLD),
        "MN_CARDAMOM_BUN" => (&BUN, CRUST),
        "MN_WILD_RICE_SOUP" => (&SOUP, MINT),
        "FAIR_HOTDISH" => (&SOUP, CORAL),
        "FAIR_COOKIE_PAIL" | "FAIR_MINI_DONUTS" => (&TUB, CORAL),
        "FAIR_CHEESE_CURDS" | "FAIR_FUNNEL_CAKE" => (&TUB, SKY),
        "FAIR_KETTLE_CORN" => (&TUB, MINT),
        "FAIR_ICE_CREAM" => (&CONE, [255, 153, 170]),
        "FAIR_CORN_STICK" | "FAIR_PRONTO_PUP" => (&STICK, [241, 143, 53]),
        "FAIR_PICKLE" => (&STICK, [126, 196, 64]),
        "FAIR_FRIED_CANDY" => (&STICK, CRUST),
        "FAIR_ROOT_BEER" | "ROOT_BEER" => (&MUG, CRUST),
        "FAIR_BEER" | "LEMONADE" => (&MUG, GOLD),
        "BERRY_JUICE" => (&MUG, BERRY),
        "FAIR_WALLEYE" => (&FISH, MINT),
        "FAIR_PRETZEL" => (&PRETZEL, CRUST),
        "FAIR_HONEY" => (&BOTTLE, GOLD),
        "OLD_ROD" => (&ROD, CRUST),
        "GOOD_ROD" => (&ROD, CORAL),
        "SUPER_ROD" => (&ROD, SKY),
        "CANOE" => (&CANOE, CORAL),
        "BICYCLE" => (&BICYCLE, MINT),
        "ITEMFINDER" => (&DEVICE, CORAL),
        "ESCAPE_ROPE" => (&ROPE, CRUST),
        "POTION" => (&SPRAY, BERRY),
        "SUPER_POTION" => (&SPRAY, CORAL),
        "HYPER_POTION" => (&SPRAY, [221, 120, 195]),
        "MAX_POTION" => (&SPRAY, SKY),
        "FULL_RESTORE" => (&SPRAY, MINT),
        "FRESH_WATER" => (&BOTTLE, SKY),
        "SODA_POP" => (&CAN, CORAL),
        "MOOMOO_MILK" => (&BOTTLE, PAPER),
        "FIRE_STONE" | "SUN_STONE" => (&GEM, CORAL),
        "THUNDERSTONE" => (&GEM, GOLD),
        "WATER_STONE" => (&GEM, SKY),
        "LEAF_STONE" => (&GEM, MINT),
        "MOON_STONE" => (&GEM, BERRY),
        "GOLD_BERRY" | "YLW_APRICORN" => (&FRUIT, GOLD),
        "MINT_BERRY" | "GRN_APRICORN" => (&FRUIT, MINT),
        "MIRACLEBERRY" | "ICE_BERRY" | "BLU_APRICORN" => (&FRUIT, SKY),
        id if id.ends_with("BERRY") || id.ends_with("_APRICORN") => (&FRUIT, CORAL),
        id if id.ends_with("MAIL") => (&MAIL, CORAL),
        _ if item.rare_candy_level_gain.is_some() => (&CANDY, SKY),
        _ if item.vitamin_stat.is_some() => (&CAPSULE, CORAL),
        _ if item.battle_stat_boost_stat.is_some() => (&CAPSULE, MINT),
        _ if item.pp_restore_scope.is_some() => (&BOTTLE, BERRY),
        _ if item.repel_steps.is_some() => (&CAN, SKY),
        _ => return None,
    })
}

/// Match the Pack's full-size filling to the small shelf and inventory icons.
pub(in crate::bevy_shell) fn pie_inks(pie: Pie) -> [Ink; 3] {
    match pie.filling {
        Filling::Pair(_, flavor) => flavor.fruit()[0],
        _ => Pie::HOUSE.iter()
            .find(|(house, _)| house.id == pie.id)
            .map_or(Berry::Blueberry, |(_, row)| row[0]),
    }.colors()
}

pub(super) fn draw(
    panel: &mut Panel,
    item: &RuntimeItemCatalogSnapshot,
    x: usize,
    y: usize,
) -> bool {
    let (stamp, [shine, tint, shade]) = match Berry::from_item(&item.item_id) {
        Some(berry) => {
            let stamp = match berry {
                Berry::Haskap => &HONEYBERRIES,
                Berry::Thimbleberry | Berry::Cloudberry | Berry::Raspberry | Berry::Blackberry
                | Berry::ArcticRaspberry | Berry::BlackRaspberry | Berry::Dewberry
                | Berry::WildStrawberry => &BRAMBLE,
                _ => &CLUSTER,
            };
            (stamp, berry.colors())
        }
        None => {
            if let Some(pie) = Pie::from_item(&item.item_id) {
                (&PIE, pie_inks(pie))
            } else if item.item_id == "MN_BLUEBERRY_SLICE" {
                (&SLICE, Berry::Blueberry.colors())
            } else {
                let Some((stamp, tint)) = miniature(item) else {
                    return false;
                };
                (stamp, [PAPER, tint, EDGE])
            }
        }
    };
    for (dy, row) in stamp.iter().enumerate() {
        for (dx, pixel) in row.bytes().take(10).enumerate() {
            let ink = match pixel {
                b'#' => EDGE,
                b'w' => PAPER,
                b'h' => shine,
                b'd' => shade,
                b'a' => tint,
                b'o' => CRUST,
                b'g' => GOLD,
                b'm' => MINT,
                b'l' => LAKE,
                b'r' => CORAL,
                b's' => SKY,
                b't' => [66, 97, 145],
                _ => continue,
            };
            panel.rect(x + dx, y + dy, 1, 1, ink);
        }
    }
    true
}
