//! Short errands between two stops in Minnesota. The map object still owns
//! dialogue, collision and rendering. A timetable only selects its next step.

use super::collision::{TilesetCollision, permissions, sample_collision};
use super::map::{Direction, OverworldMapData, TilePosition};
use crate::map::{MapEvents, ObjectEvent};

const HORIZONTAL: &str = "SPRITEMOVEDATA_WALK_LEFT_RIGHT";
const VERTICAL: &str = "SPRITEMOVEDATA_WALK_UP_DOWN";

#[derive(Clone, Copy)]
pub(super) struct Walk {
    home: TilePosition,
    outbound: Direction,
    distance: u16,
}

// Start at the published event. Let the angler, the stall keeper and the
// story actors hold their places. The fair already has its own circuits.
fn route(map: &str, actor: &ObjectEvent) -> Option<Walk> {
    use Direction::{Down, Left, Right, Up};
    let (outbound, distance) = match (map, actor.object_identifier.as_deref()?, actor.x, actor.y) {
        ("MnWinona", "MN_W_RIVER_WATCHER", 24, 15) => (Up, 3),
        ("MnWinona", "MN_W_TRAIL_GUIDE", 10, 17) => (Right, 3),
        ("MnRochester", "MN_RC_CITY_GUIDE", 23, 17) => (Left, 4),
        ("MnRochester", "MN_RC_GARDENER", 19, 11) => (Right, 2),
        ("MnMankato", "MN_MK_COACH", 16, 14) => (Right, 4),
        ("MnMankato", "MN_MK_GARDENER", 29, 25) => (Down, 2),
        ("MnStCloud", "MN_ST_CLOUD_STONECUTTER", 18, 13) => (Left, 3),
        ("MnStCloud", "MN_ST_CLOUD_OVERLOOK_ARTIST", 37, 25) => (Left, 3),
        ("MnMinneapolis", "MN_MP_NORTH_GUIDE", 43, 12) => (Left, 2),
        ("MnStPaul", "MN_ST_PAUL_GARDENER", 17, 43) => (Right, 3),
        ("MnStPaul", "MN_ST_PAUL_BLUFF_WALKER", 35, 21) => (Left, 3),
        ("MnStPaul", "MN_ST_PAUL_STREET_READER", 27, 37) => (Up, 2),
        ("MnStPaul", "MN_SPX_MIDWAY_VISITOR", 17, 17) => (Down, 4),
        ("MnStPaul", "MN_SPX_EAST_HARBOR_WALKER", 57, 61) => (Left, 3),
        ("MnBrainerd", "MN_BRAINERD_CAMPER", 9, 12) => (Left, 3),
        ("MnBrainerd", "MN_BRAINERD_WALKER", 36, 25) => (Right, 4),
        ("MnBrainerd", "MN_BRAINERD_GYM_SPECTATOR", 16, 37) => (Right, 3),
        ("MnDetroitLakes", "MN_DETROIT_STATION_STEWARD", 15, 8) => (Left, 3),
        ("MnDetroitLakes", "MN_DETROIT_CLINIC_GARDENER", 35, 11) => (Right, 2),
        ("MnDetroitLakes", "MN_DETROIT_CABIN_NEIGHBOR", 37, 29) => (Right, 3),
        ("MnMoorhead", "MN_MOORHEAD_LEVEE_HELPER", 20, 13) => (Left, 3),
        ("MnMoorhead", "MN_MOORHEAD_GARDENER", 21, 18) => (Left, 2),
        ("MnMoorhead", "MN_MOORHEAD_COMMUTER", 27, 15) => (Up, 3),
        ("MnMoorhead", "MN_MOORHEAD_RIVER_NEIGHBOR", 13, 17) => (Down, 3),
        ("MnLeechLake", "MN_LEECH_SHORE_WALKER", 27, 29) => (Right, 2),
        ("MnGrandRapids", "MN_GR_WORKER", 17, 23) => (Left, 2),
        ("MnGrandRapids", "MN_GR_RIVER_WATCHER", 31, 32) => (Left, 3),
        ("MnBemidji", "MN_BEMIDJI_HERITAGE_HOST", 11, 28) => (Down, 2),
        ("MnBemidji", "MN_BEMIDJI_LAKE_WALKER", 26, 38) => (Left, 4),
        ("MnInternationalFalls", "MN_FALLS_THERMOMETER_KEEPER", 7, 17) => (Up, 2),
        ("MnInternationalFalls", "MN_FALLS_NIGHT_SKIER", 24, 17) => (Up, 3),
        ("MnDuluth", "MN_DULUTH_ISLAND_ARTIST", 76, 58) => (Right, 3),
        ("MnDuluth", "MN_DULUTH_X_OBSERVATION_VIEW", 33, 13) => (Left, 3),
        ("MnDuluth", "MN_DULUTH_X_LINCOLN_LOADER", 17, 42) => (Down, 4),
        ("MnDuluth", "MN_DULUTH_X_POINT_WALKER", 91, 73) => (Up, 3),
        ("MnDuluth", "MN_DULUTH_X_DOCK_HAND", 20, 73) => (Right, 4),
        ("MnGrandMarais", "MNGRANDMARAIS_NPC2", 24, 15) => (Up, 3),
        ("MnGrandMarais", "MNGRANDMARAIS_NPC3", 12, 11) => (Right, 3),
        ("MnGrandMarais", "MNGRANDMARAIS_NPC5", 30, 13) => (Right, 3),
        ("MnGrandMarais", "MNGRANDMARAIS_NPC6", 19, 13) => (Left, 3),
        ("MnEly", "MN_ELY_CHALLENGER", 29, 16) => (Down, 3),
        ("MnBoundaryWaters", "MN_BOUNDARY_PORTAGE_GUIDE", 46, 37) => (Left, 2),
        ("MnLakeItasca", "MN_ITASCA_OBSERVER", 15, 33) => (Left, 3),
        ("MnLakeItasca", "MN_ITASCA_TRAIL_WALKER", 34, 29) => (Right, 4),
        ("MnMilleLacs", "MN_ML_PARK_BOATER", 39, 9) => (Left, 3),
        _ => return None,
    };
    Some(Walk {
        home: super::session::object_tile_position_checked(actor)?,
        outbound,
        distance,
    })
}

impl Walk {
    fn lane(self) -> (&'static str, u16, u16) {
        // Native walker ranges exclude the boundary itself.
        match self.outbound {
            Direction::Left | Direction::Right => (HORIZONTAL, self.distance + 1, 0),
            Direction::Up | Direction::Down => (VERTICAL, 0, self.distance + 1),
        }
    }

    fn clear(
        self,
        map: &OverworldMapData,
        tileset: &TilesetCollision,
        events: &MapEvents,
        objects: &[ObjectEvent],
    ) -> bool {
        let (dx, dy) = self.outbound.delta();
        let reserved = |x: u16, y: u16| {
            let at = |a, b| (x, y) == (a, b);
            events.warps.iter().any(|e| at(e.x, e.y))
                || events.coord_events.iter().any(|e| at(e.x, e.y))
                || events.bg_events.iter().any(|e| at(e.x, e.y))
                || objects.iter().any(|o| {
                    at(o.x, o.y)
                        && super::session::object_tile_position_checked(o) != Some(self.home)
                })
        };
        let on_circuit = |tile| {
            objects.iter().any(|o| {
                matches!(
                    o.spritemovedata.as_str(),
                    "SPRITEMOVEDATA_PATROL_CLOCKWISE" | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW"
                ) && super::session::object_tile_position_checked(o).is_some_and(|anchor| {
                    super::object_patrol::clockwise_step(
                        anchor,
                        tile,
                        o.move_range_x,
                        o.move_range_y,
                    )
                    .is_some()
                })
            })
        };
        // Check both bypasses in full as well as the two approaches. If a
        // revised town places a door or an event here, keep the original pose.
        for i in 0..=self.distance as i16 {
            let x = self.home.x + dx * i;
            let y = self.home.y + dy * i;
            for side in [-1, 0, 1] {
                let tile = TilePosition::new(x + dy * side, y + dx * side);
                if sample_collision(map, tileset, tile)
                    .is_none_or(|s| s.permission != permissions::FLOOR)
                    || reserved(tile.x as u16, tile.y as u16)
                    || on_circuit(tile)
                {
                    return false;
                }
            }
            if reserved((x + dx) as u16, (y + dy) as u16)
                || reserved((x - dx) as u16, (y - dy) as u16)
            {
                return false;
            }
        }
        true
    }

    pub(super) fn next(
        self,
        frame: u64,
        current: TilePosition,
        player: TilePosition,
    ) -> Option<Direction> {
        // Stay put for a conversation, including its approach frame.
        if current.x.abs_diff(player.x) + current.y.abs_diff(player.y) <= 1 {
            return None;
        }
        let (dx, dy) = self.outbound.delta();
        let x = current.x - self.home.x;
        let y = current.y - self.home.y;
        let progress = x * dx + y * dy;
        if x * dy != y * dx || !(0..=self.distance as i16).contains(&progress) {
            return None;
        }
        // Stagger errands and let residents work at either end of the walk.
        // No cursor to restore, and no consumption of the encounter RNG.
        let seed = self.home.x as u64 * 73 + self.home.y as u64 * 131;
        let leg = 216 + seed % 121;
        let outbound = frame.wrapping_add(seed) % (2 * leg) < leg;
        if outbound && progress < self.distance as i16 {
            Some(self.outbound)
        } else if !outbound && progress > 0 {
            Some(match self.outbound {
                Direction::Down => Direction::Up,
                Direction::Up => Direction::Down,
                Direction::Left => Direction::Right,
                Direction::Right => Direction::Left,
            })
        } else {
            None
        }
    }
}

pub(super) fn assign(
    map: &OverworldMapData,
    tileset: &TilesetCollision,
    events: &MapEvents,
    objects: &mut [ObjectEvent],
) {
    if !map.name.starts_with("Mn") {
        return;
    }
    for index in 0..objects.len() {
        let actor = &objects[index];
        if actor.object_type != "OBJECTTYPE_SCRIPT"
            || actor.event_flag != "-1"
            || !actor.spritemovedata.starts_with("SPRITEMOVEDATA_STANDING_")
        {
            continue;
        }
        if let Some(walk) = route(&map.name, actor)
            && walk.clear(map, tileset, events, objects)
        {
            let (movement, x, y) = walk.lane();
            let actor = &mut objects[index];
            actor.spritemovedata = movement.into();
            actor.move_range_x = x;
            actor.move_range_y = y;
        }
    }
}

pub(super) fn active(map: &str, actor: &ObjectEvent) -> Option<Walk> {
    let movement = actor.spritemovedata.as_str();
    if !matches!(movement, HORIZONTAL | VERTICAL)
        || !map.starts_with("Mn")
        || actor.object_type != "OBJECTTYPE_SCRIPT"
        || actor.event_flag != "-1"
    {
        return None;
    }
    let walk = route(map, actor)?;
    (walk.lane() == (movement, actor.move_range_x, actor.move_range_y)).then_some(walk)
}
