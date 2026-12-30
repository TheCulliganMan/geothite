//! Blocking for the battle designs from the Northstar trainer sheets.
//! Field-only residents and the professor keep the ordinary field controller.
use super::BattlePortrait;
use crate::new_bark_actors::character_meshes::CharacterKind;
use bevy::math::Vec3;

// Positions are in thousandths of a bind-space unit, +Y up and +Z forward.
// The palms are anatomical left, then right. Angles are in milliradians.
fn pose(
    left: [i16; 3],
    right: [i16; 3],
    [half_stance, stagger]: [i16; 2],
    [turn, tilt]: [i16; 2],
    crouch: i16,
) -> BattlePortrait {
    let units = |value: i16| f32::from(value) * 0.001;
    BattlePortrait {
        hands: [left, right].map(|p| Vec3::from_array(p.map(units))),
        half_stance: units(half_stance),
        stagger: units(stagger),
        turn: units(turn),
        tilt: units(tilt),
        crouch: units(crouch),
    }
}

impl BattlePortrait {
    pub(crate) fn for_kind(kind: CharacterKind) -> Option<Self> {
        let CharacterKind::Northstar(model) = kind else {
            return None;
        };
        Some(match model.source() {
            "mn_leader_varel" => pose(
                [1290, 2470, 540],
                [-223, 2090, 496],
                [446, 65],
                [-90, -50],
                0,
            ),
            "mn_leader_torven" => pose(
                [510, 1620, 300],
                [-910, 2840, 470],
                [410, -39],
                [80, -65],
                0,
            ),
            "mn_leader_avrin" => pose(
                [730, 1670, -60],
                [-880, 2470, 920],
                [550, 230],
                [-44, 105],
                170,
            ),
            "mn_leader_brannic" => pose([53, 1775, 630], [34, 2010, 610], [315, 18], [150, -20], 0),
            "mn_leader_saven" => pose(
                [1180, 2480, 650],
                [-490, 1690, 490],
                [457, 250],
                [190, -100],
                55,
            ),
            "mn_leader_sivren" => pose(
                [510, 1620, 300],
                [-1150, 2550, 700],
                [396, 150],
                [-70, 54],
                0,
            ),
            "mn_leader_orlis" => pose(
                [640, 1310, 230],
                [-820, 2070, 860],
                [380, -50],
                [20, -20],
                0,
            ),
            "mn_leader_norek" => pose([-356, 1940, 432], [321, 2170, 416], [330, 60], [120, 26], 0),
            "mn_elite_fern" => pose(
                [1220, 1840, 340],
                [-1400, 2410, 180],
                [360, 20],
                [-6, -48],
                0,
            ),
            "mn_elite_flint" => pose(
                [-10, 1830, 610],
                [-60, 2070, 600],
                [520, -130],
                [-110, 63],
                82,
            ),
            "mn_elite_veil" => pose(
                [-310, 1970, 530],
                [-690, 2550, 560],
                [270, 70],
                [140, 120],
                0,
            ),
            "mn_elite_halden" => pose(
                [510, 1620, 300],
                [-190, 2170, 570],
                [302, 160],
                [-66, -48],
                0,
            ),
            "mn_casey" => pose(
                [1320, 2060, 300],
                [-910, 2510, 860],
                [380, -170],
                [-90, -53],
                0,
            ),
            "mn_rival_reed" => pose(
                [690, 2020, 680],
                [-560, 1680, 360],
                [420, 150],
                [-60, -110],
                0,
            ),
            "mn_trail_photographer" => pose(
                [241, 1960, 350],
                [-227, 2030, 340],
                [344, 117],
                [65, -72],
                33,
            ),
            "mn_timekeeper" => pose(
                [810, 1730, -180],
                [-910, 2700, 600],
                [458, 250],
                [126, 86],
                0,
            ),
            "mn_portrait_bug_catcher" => pose(
                [660, 2220, 530],
                [-1230, 2080, 410],
                [410, -200],
                [130, 80],
                0,
            ),
            "mn_portrait_camper" => pose(
                [1110, 2380, 680],
                [-600, 1740, 450],
                [450, 190],
                [160, -40],
                0,
            ),
            "mn_portrait_picnicker" => pose(
                [940, 1710, 140],
                [-830, 2660, 580],
                [348, -210],
                [-170, 119],
                0,
            ),
            "mn_portrait_hiker" => pose(
                [560, 1670, 340],
                [-860, 2000, 650],
                [464, -170],
                [-140, 110],
                0,
            ),
            "mn_portrait_fisher" => pose(
                [103, 2140, 510],
                [-660, 2160, 690],
                [430, 180],
                [-170, 95],
                90,
            ),
            "mn_portrait_bird_keeper" => pose(
                [610, 1420, 350],
                [-870, 2610, 590],
                [360, 40],
                [-60, 120],
                0,
            ),
            "mn_portrait_sailor" => pose(
                [510, 1620, 300],
                [-1030, 2810, 435],
                [407, -120],
                [-110, 55],
                0,
            ),
            "mn_portrait_swimmer_f" => pose(
                [920, 1540, 80],
                [-827, 2630, 560],
                [270, -260],
                [120, 80],
                0,
            ),
            "mn_portrait_beauty" => pose(
                [640, 1400, 230],
                [-850, 2370, 610],
                [292, 198],
                [-40, -120],
                0,
            ),
            "mn_portrait_lass" => pose(
                [1017, 2920, 500],
                [-710, 1880, 600],
                [395, 140],
                [150, -120],
                0,
            ),
            "mn_portrait_youngster" => pose(
                [510, 1620, 300],
                [-873, 2500, 610],
                [442, -129],
                [-114, 45],
                0,
            ),
            "mn_portrait_schoolboy" => pose(
                [560, 1530, 240],
                [-730, 2210, 630],
                [290, 100],
                [-93, 102],
                0,
            ),
            "mn_portrait_teacher" => pose(
                [930, 2930, 480],
                [-650, 1420, 220],
                [300, -70],
                [173, -100],
                0,
            ),
            "mn_portrait_scientist" => pose(
                [637, 1820, 565],
                [-971, 2970, 550],
                [420, 140],
                [110, 170],
                0,
            ),
            "mn_portrait_super_nerd" => pose(
                [960, 2170, 680],
                [-450, 2540, 615],
                [483, 150],
                [110, 154],
                0,
            ),
            "mn_portrait_gentleman_wardrobe_faye" => pose(
                [700, 2260, 620], [-440, 1700, 495], [300, 90], [-100, 65], 12,
            ),
            "mn_var_river_warden_wardrobe_noah" => pose(
                [500, 2080, 690], [-800, 2560, 600], [388, -90], [125, -40], 40,
            ),
            "mn_portrait_cooltrainer_f_wardrobe_sol" => pose(
                [1080, 2200, 900], [-440, 1770, 650], [475, -190], [290, -80], 125,
            ),
            "mn_portrait_pokefan_m_wardrobe_max" => pose(
                [780, 2410, 535], [-830, 2430, 550], [365, 20], [-90, 30], 18,
            ),
            "mn_portrait_gentleman" => pose(
                [810, 1820, 330],
                [-730, 2850, 476],
                [302, -67],
                [33, -84],
                0,
            ),
            "mn_portrait_blackbelt_t" => pose(
                [450, 2100, 610],
                [-1270, 2370, 560],
                [570, -250],
                [-193, 74],
                90,
            ),
            "mn_portrait_boarder" => pose(
                [1190, 1940, 0],
                [-740, 1570, 590],
                [510, -210],
                [178, 180],
                143,
            ),
            "mn_portrait_skier" => pose(
                [1049, 1720, -400],
                [-770, 1630, 356],
                [389, 160],
                [-143, -155],
                143,
            ),
            "mn_portrait_cooltrainer_f" => pose(
                [1200, 2510, 480],
                [-840, 2790, 480],
                [479, -110],
                [130, -130],
                0,
            ),
            "mn_portrait_cooltrainer_m" => pose(
                [510, 1620, 300],
                [-830, 2790, 430],
                [443, -190],
                [-141, -107],
                0,
            ),
            "mn_city_cyclist_m_wardrobe_amber" => pose(
                [580, 1880, 560], [-465, 1870, 580], [260, 160], [90, -35], 40,
            ),
            "mn_city_cyclist_m_wardrobe_wine" => pose(
                [510, 1580, 700], [-700, 1950, 630], [490, -150], [245, 100], 190,
            ),
            "mn_city_cyclist_f_wardrobe_braid" => pose(
                [625, 1950, 610], [-235, 1600, 470], [300, 145], [-115, -70], 35,
            ),
            "mn_city_cyclist_f_wardrobe_basket" => pose(
                [790, 2320, 480], [-430, 1820, 585], [285, -145], [130, 65], 15,
            ),
            "mn_city_cyclist_f" => pose(
                [560, 1780, 870],
                [-670, 1930, 850],
                [309, -195],
                [-145, 89],
                89,
            ),
            "mn_city_cyclist_m" => pose(
                [681, 1910, 897],
                [-600, 1750, 840],
                [336, 182],
                [190, -92],
                89,
            ),
            "mn_portrait_guitarist" => {
                pose([890, 2530, 420], [10, 1760, 560], [510, 140], [42, -160], 0)
            }
            "mn_portrait_pokefan_f" => pose(
                [280, 2190, 610],
                [-230, 2240, 580],
                [314, -190],
                [81, 92],
                0,
            ),
            "mn_portrait_pokefan_m" => pose(
                [1030, 2810, 441],
                [-936, 2630, 560],
                [484, 61],
                [-97, -150],
                90,
            ),
            "mn_portrait_pokemaniac" => pose(
                [860, 2180, 530],
                [-1080, 2910, 520],
                [412, 91],
                [156, 111],
                0,
            ),
            "mn_portrait_juggler" => pose(
                [1050, 2020, 560],
                [-970, 2270, 480],
                [345, 140],
                [-151, 130],
                0,
            ),
            "mn_portrait_firebreather" => pose(
                [1010, 2390, 620],
                [-1100, 2960, 410],
                [537, -160],
                [204, -100],
                90,
            ),
            "mn_portrait_officer" => {
                pose([510, 1405, 276], [-558, 2953, 473], [292, 20], [120, 10], 0)
            }
            "mn_portrait_lode" => pose(
                [736, 1411, 210],
                [-857, 2240, 716],
                [422, -154],
                [-148, -107],
                0,
            ),
            "mn_portrait_executive_m" => pose(
                [840, 2450, 810],
                [-430, 2290, 660],
                [369, -156],
                [176, 92],
                0,
            ),
            "mn_portrait_ice_agent" => pose(
                [1290, 2270, 520],
                [-1040, 2840, 220],
                [424, 259],
                [178, -176],
                0,
            ),
            "mn_portrait_ice_operative" => pose(
                [1310, 2520, 462],
                [-757, 2620, 434],
                [542, -142],
                [220, 93],
                0,
            ),
            "mn_portrait_ice_enforcer" => {
                pose([510, 1620, 300], [-648, 2947, 480], [372, 18], [-65, 29], 0)
            }
            _ => return None,
        })
    }
}
