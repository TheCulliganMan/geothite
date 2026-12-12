// Native 16px map coordinates. Each destination starts on clear floor off
// the warp, with room to move beside the landmark or its interior exhibit.
pub(super) struct Stop {
    pub(super) name: &'static str,
    pub(super) detail: &'static str,
    pub(super) map: &'static str,
    pub(super) x: u16,
    pub(super) y: u16,
}

const fn stop(name: &'static str, detail: &'static str, map: &'static str, x: u16, y: u16) -> Stop {
    Stop {
        name,
        detail,
        map,
        x,
        y,
    }
}

pub(super) const STOPS: [Stop; 12] = [
    stop("Winona", "Station square", "MnWinona", 11, 8),
    stop("Minneapolis", "Mill district", "MnMinneapolis", 22, 12),
    stop("St. Paul", "Capitol dome", "MnStPaul", 39, 13),
    stop("Brainerd", "The sailboat roof", "MnBrainerd", 12, 38),
    stop("Duluth", "Lift bridge", "MnDuluth", 71, 43),
    stop("Grand Marais", "Breakwater light", "MnGrandMarais", 15, 29),
    stop("Ely", "League approach", "MnEly", 25, 16),
    stop(
        "Mothlight Lodge",
        "The great hall",
        "MnMothlightLodge",
        11,
        9,
    ),
    stop("Field Station", "Winona", "MnWinonaFieldStation", 5, 4),
    stop("Fossil Lab", "Rochester", "MnRochesterFossilLab", 5, 5),
    stop("Harbor Workshop", "Duluth", "MnDuluthHarborWorkshop", 7, 6),
    stop("League Lobby", "Reception hall", "MnLeagueLobby", 5, 4),
];
pub(super) const TIMES: [(&str, u8); 3] = [("Morning", 8), ("Afternoon", 15), ("Night", 21)];

pub(super) fn arguments(site: &Stop, hour: u8) -> [String; 10] {
    [
        "--map".into(),
        site.map.into(),
        "--x".into(),
        site.x.to_string(),
        "--y".into(),
        site.y.to_string(),
        "--view".into(),
        "3d".into(),
        "--hour".into(),
        hour.to_string(),
    ]
}
