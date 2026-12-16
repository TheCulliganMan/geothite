//! Native two-square shelves, workbenches and wall hangings. Coordinates
//! are walking squares in the interior, including any border around the room.

mod keepsakes;

use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};
use keepsakes::Scene;

type Display = (i32, i32, Scene);

fn household(map: &str) -> &'static [Display] {
    use Scene::{
        Art, Bottles, Canoe, Clay, Clock, Falls, Family, Fish, Garden, Hearth, Lake, Letters,
        Magnets, Maps, Mending, Net, Prairie, Press, Quilt, Rails, Supper, Tea, Wheel,
    };
    match map {
        "MnWinonaHome1F" => &[(2, 0, Magnets), (6, 0, Lake)],
        "MnBemidjiHeritageHouse" => &[(2, 0, Family), (10, 0, Rails), (12, 2, Press)],
        "MnBemidjiNorthHouse" => &[(2, 0, Canoe), (7, 0, Lake)],
        "MnBemidjiShelfHouse" => &[(2, 0, Maps), (7, 0, Clock)],
        "MnBoundaryRootBeerCabin" => &[(0, 0, Bottles), (6, 0, Canoe)],
        "MnDetroitLakesCanoeCabin" => &[(2, 0, Canoe), (6, 0, Maps)],
        "MnDetroitLakesRangerCabin" => &[(2, 0, Maps), (6, 0, Lake)],
        "MnDuluthFisherCottage" => &[(4, 2, Fish), (8, 2, Net)],
        "MnDuluthForemanHome" => &[(2, 2, Rails), (6, 2, Clock)],
        "MnDuluthHarborHouse" => &[(0, 0, Family), (6, 0, Lake)],
        "MnDuluthHillGardenHouse" => &[(2, 2, Garden), (6, 2, Prairie)],
        "MnDuluthLakesideHome" => &[(8, 2, Lake)],
        "MnDuluthPotteryHouse" => &[(2, 2, Clay), (6, 2, Wheel), (6, 3, Hearth)],
        "MnGrandMaraisArtistHouse" => &[(0, 0, Art), (3, 0, Lake)],
        "MnGrandMaraisFisherHouse" => &[(4, 0, Net), (6, 0, Fish)],
        "MnLeechLakeFisherHouse" => &[(0, 0, Fish), (6, 0, Press)],
        "MnMinneapolisAnglerHome" => &[(0, 0, Fish), (8, 0, Net)],
        "MnMinneapolisArtsStudio" => &[(0, 0, Clay), (6, 0, Art)],
        "MnMinneapolisDispatcherHouse" => &[(0, 0, Family), (4, 0, Letters), (8, 0, Clock)],
        "MnMinneapolisLakeCabin" => &[(0, 0, Net), (6, 0, Canoe)],
        "MnMinneapolisMillWorkersHouse" => &[(0, 0, Clock), (8, 0, Prairie)],
        "MnMinneapolisPatternStudio" => &[(0, 0, Mending), (3, 0, Quilt)],
        "MnMinneapolisRiverFamilyHome" => &[(0, 0, Family), (6, 0, Supper)],
        "MnR02Farmhouse" => &[(0, 0, Prairie), (8, 0, Supper)],
        "MnR06NeedleCabin" => &[(0, 0, Mending), (6, 0, Tea)],
        "MnR12RangerHut" => &[(2, 0, Maps), (6, 0, Mending)],
        "MnR15LakeCabin" => &[(0, 0, Canoe), (6, 0, Tea)],
        "MnR17RangerHut" => &[(2, 0, Maps), (4, 0, Tea)],
        "MnRainyRiverWarmingHut" => &[(2, 0, Mending), (4, 0, Supper)],
        "MnRochesterClerkHouse" => &[(0, 0, Letters), (6, 0, Clock)],
        "MnRochesterPatientHouse" => &[(0, 0, Garden), (6, 0, Tea)],
        "MnRyansHouse" => &[(0, 0, Falls), (6, 0, Family)],
        "MnStPaulAnglerHouse" => &[(0, 0, Net), (12, 0, Fish)],
        "MnStPaulFairCraftHouse" => &[(0, 0, Quilt), (8, 0, Prairie)],
        "MnStPaulStreetGardenHouse" => &[(0, 0, Garden), (6, 0, Bottles)],
        "MnStPaulTransitHeritageHouse" => &[(0, 0, Rails), (8, 0, Clock), (10, 0, Press)],
        _ => &[],
    }
}

// Leave interactive pictures, bookshelf text, town maps and working windows
// intact. A different pack layout must still have two inert wall squares.
fn wall(source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> bool {
    if !(0..source.width / 2).contains(&x) || !(0..source.height / 2).contains(&y) {
        return false;
    }
    let block = y / 2 * i32::from(source.map.attributes.width) + x / 2;
    let q = (y % 2 * 2 + x % 2) as usize;
    source.map.blocks.get(block as usize)
        .and_then(|&id| tileset_collision_tokens(source.tileset, id))
        .and_then(|cells| cells.get(q))
        .is_some_and(|kind| kind == "WALL")
        && !source.map.events.bg_events.iter().any(|event| {
            i32::from(event.x) == x && i32::from(event.y) == y
        })
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    for &(x, y, scene) in household(&source.map.map_name) {
        let left = col + x * 2;
        let top = row + y * 2;
        if left + 4 <= 0 || left >= COLUMNS as i32 || top + 2 <= 0 || top >= ROWS as i32
            || !wall(source, x, y) || !wall(source, x + 1, y)
        {
            continue;
        }
        let panel = scene.draw();
        let palette = keepsakes::INKS.map(|color| pigment(color, &source.art_key.time_of_day));
        for dy in 0..2 {
            for dx in 0..4 {
                let sx = left + dx;
                let sy = top + dy;
                if !(0..COLUMNS as i32).contains(&sx) || !(0..ROWS as i32).contains(&sy) {
                    continue;
                }
                let Some(tile) = tiles.get_mut(sy as usize * COLUMNS + sx as usize) else {
                    continue;
                };
                if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                    continue;
                }
                let mut colors = [[0; 3]; 64];
                for (i, color) in colors.iter_mut().enumerate() {
                    let u = sx as usize * 8 + i % 8;
                    let v = sy as usize * 8 + i / 8;
                    let start = (v * COLUMNS * 8 + u) * 4;
                    let pixel = &mut data[start..start + 3];
                    let mark = panel[dy as usize * 8 + i / 8][dx as usize * 8 + i % 8];
                    if let Some(ink) = palette.get(usize::from(mark)) {
                        pixel.copy_from_slice(ink);
                    }
                    color.copy_from_slice(pixel);
                }
                cave_pixels::reduce(&colors, tile);
            }
        }
    }
}
