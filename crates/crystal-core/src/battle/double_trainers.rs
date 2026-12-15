//! Northstar trainers who send two partners out together.

/// Matches the trainer identities used by both the map and rematch scripts.
///
/// The party can evolve or change levels without changing the format. Matching
/// the class and ID also keeps other trainers on the same map in singles.
pub fn is_double_trainer(trainer_class: &str, trainer_id: &str) -> bool {
    matches!(
        (trainer_class, trainer_id),
        ("YOUNGSTER", "MN_CAVE_DRIFTLESS_ROOKIE")
            | ("COOLTRAINERF", "MN_MP_CLUB_COACH_INEZ")
            | ("LASS", "MN_FAIR_GARDEN_TRAINER")
            | ("PICNICKER", "MN_RIVER_FUN_LOWER_RORY")
            | ("BIRD_KEEPER", "MN_RIVER_FUN_UPSTREAM_WREN")
            | ("PICNICKER", "MN_R19_T01")
            | ("HIKER", "MN_R09_T07")
            | ("COOLTRAINERF", "MN_R12_T10")
    )
}
