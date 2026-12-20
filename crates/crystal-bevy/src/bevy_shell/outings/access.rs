//! A postcard describes a place. Only the current visit or an existing
//! record can open its activities. No map, position or travel flag is written.
use super::{
    BevyRuntimeShell, Destination, Visit, angling, city, daybook::Shortcut, northstar_frontier,
    nursery,
};
use crystal_core::state::GameState;

pub(super) const GUIDE: &str = "MN_OUTINGS_GUIDE";

pub(super) fn gear(state: &GameState) -> bool {
    state.link_session.link_mode == 0
        && state
            .flags
            .is_engine_flag_set("ENGINE_POKEGEAR")
            .unwrap_or(false)
}

pub(super) fn deed(map: &str) -> Option<usize> {
    ["MnBemidji", "MnDuluth", "MnBrainerd"]
        .iter()
        .position(|name| map.starts_with(name))
}

impl Destination {
    pub(super) fn locked(
        self,
        shell: &BevyRuntimeShell,
        v: &Visit,
        spot: angling::Spot,
    ) -> Option<&'static str> {
        use Destination::*;
        let state = shell.shell.session().state();
        let flags = |key: &str| state.flags.is_event_flag_set(key).unwrap_or(false);
        let log = &state.northstar;
        let map = shell.shell.current_map_name();
        if !gear(state) || map != v.map || !map.starts_with("Mn") {
            return Some("OPEN GEAR IN MINNESOTA");
        }
        let partner = state
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .any(|p| !p.is_egg);
        let delivered = flags("EVENT_MN_DELIVERED_ROCHESTER_PARCEL");
        let started = flags("EVENT_MN_STARTER_RECEIVED")
            || delivered
            || state.badges.johto.iter().any(|&b| b);
        match self {
            Camp | Partners if !partner => Some("BRING A HATCHED PARTNER"),
            Forecast => None,
            Cabin if log.cabin.owned => None,
            Angling if log.fishing.landed > 0 || log.fishing.pending.iter().any(|&p| p > 0) => None,
            Camera if !log.photos.is_empty() || log.challenges != 0 => None,
            Nursery
                if !log.families.is_empty()
                    || nursery::waiting(state).is_some()
                    || state
                        .day_care_locations
                        .values()
                        .any(|d| d.man.pokemon.is_some() || d.lady.pokemon.is_some()) =>
            {
                None
            }
            Frontier if !northstar_frontier::available(state) => Some("ENTER ELY HALL OF FAME"),
            Frontier => None,
            City if city::district(map).is_none() => Some("VISIT A TOWN IN PERSON"),
            City if log.mail_route.is_some() => None,
            _ if !started => Some("MEET YOUR FIRST PARTNER"),
            Camp if !map.starts_with("MnR01C")
                && !flags("EVENT_MN_R01_PARCEL_RECEIVED")
                && !delivered
                && log.meals == 0
                && log.recipes == 0 =>
            {
                Some("HEAD TO ROUTE 1")
            }
            Camera if !flags("EVENT_MN_R01_PARCEL_RECEIVED") && !delivered => {
                Some("PICK UP THE ROUTE 1 MAIL")
            }
            Angling if !spot.local() => Some("FACE WATER WITH A ROD"),
            Cabin if !delivered => Some("TAKE THE PARCEL TO IVY"),
            Cabin if deed(map).is_none() => Some("BEMIDJI DULUTH BRAINERD"),
            Nursery if !matches!(map, "MnMankatoDayCare" | "MnBemidjiDayCare") => {
                Some("VISIT MANKATO DAY CARE")
            }
            _ => None,
        }
    }
}

impl Shortcut {
    pub(super) fn stop(&self) -> Option<Destination> {
        use Shortcut::*;
        Some(match self {
            Book(d) => *d,
            Cook => Destination::Camp,
            Fetch | Finds => Destination::Partners,
            Log | Derby => Destination::Angling,
            Album | Jobs => Destination::Camera,
            Visits => Destination::Cabin,
            Pair | Eggs => Destination::Nursery,
            Schedule => Destination::City,
            Later => Destination::Forecast,
            Trophies => return None,
        })
    }
}
