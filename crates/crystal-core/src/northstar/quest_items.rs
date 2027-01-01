//! Key items carried between two existing story events. The event names are
//! stable across editions, including saves made before these items were visible.

/// An item is in the player's care from pickup through successful delivery.
pub struct QuestItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub received: &'static str,
    pub delivered: &'static str,
}

/// These items have dedicated slots so a full pocket cannot strand a quest.
pub const ITEMS: &[QuestItem] = &[
    QuestItem {
        id: "BLUE_KITE",
        name: "BLUE KITE",
        description: "Return it to the\nkid by WINONA's\nFIELD STATION.",
        received: "EVENT_MN_SOUTH_KITE_FOUND",
        delivered: "EVENT_MN_SOUTH_KITE_DONE",
    },
    QuestItem {
        id: "RIVER_CHART",
        name: "RIVER CHART",
        description: "Take TAMARACK's\nchart to IVY in\nROCHESTER.",
        received: "EVENT_MN_R01_PARCEL_RECEIVED",
        delivered: "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
    },
    QuestItem {
        id: "IVY_REPORT",
        name: "IVY'S REPORT",
        description: "Bring IVY's river\nreadings back to\nTAMARACK.",
        received: "EVENT_MN_N2_IVY_REPORT_SENT",
        delivered: "EVENT_MN_N2_TAMARACK_DEBRIEF",
    },
    QuestItem {
        id: "FINN_METER",
        name: "FINN'S METER",
        description: "Take it to the\nSURVEY DEPOT in\nGRAND RAPIDS.",
        received: "EVENT_MN_MINE_INSTRUMENT_RECOVERED",
        delivered: "EVENT_MN_DEPOT_CLEARED",
    },
    QuestItem {
        id: "SURVEY_NET",
        name: "SURVEY NET",
        description: "The net that held\nBARBELISK. Give\nit to ANJA.",
        received: "EVENT_MN_WATCH_NET",
        delivered: "EVENT_MN_WATCH_DONE",
    },
    QuestItem {
        id: "NORTH_CORD",
        name: "NORTH CORD",
        description: "Cord from the red\nflag in the fen.\nGive it to ANJA.",
        received: "EVENT_MN_WATCH_NORTH",
        delivered: "EVENT_MN_WATCH_DONE",
    },
    QuestItem {
        id: "EAST_CORD",
        name: "EAST CORD",
        description: "Marker cord from\nthe east pool.\nGive it to ANJA.",
        received: "EVENT_MN_WATCH_EAST",
        delivered: "EVENT_MN_WATCH_DONE",
    },
];

/// Quest items stay in the pack until the recipient accepts them.
pub fn is_quest_item(id: &str) -> bool {
    ITEMS.iter().any(|item| item.id == id)
}
