//! Apply the Ely district and League floorplans to both Northstar Gyms editions.

use anyhow::Result;

use crate::{CompiledGamePack, LoadedCompiledGamePack, ely_lodge, northstar_journey_revision};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];

/// Builds the raw and hosted Ely editions with the Gyms parents' save lineage.
///
/// # Errors
/// Rejects unexpected parents, incompatible save policies, invalid maps or
/// disagreement between the two ways of building the hosted edition.
pub fn build_northstar_ely_lodge(
    raw: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw,
        hosted,
        GYMS,
        18,
        "northstar-ely-lodge-v1",
        ely_lodge::install,
    )
}
