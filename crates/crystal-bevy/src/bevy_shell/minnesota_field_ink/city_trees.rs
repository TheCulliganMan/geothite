//! Street trees use the birch and white pine halves shared with the
//! modeled city. The cliff, railway and service lots keep their own art.
use crystal_core::northstar::lake_groves::Crown;
use crystal_core::northstar::tree_seasons::metro_south::{self, CityTree};

use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Color, Fill, lakeside};

pub(super) fn draw(
    field: &Field<'_>,
    tile: &mut BattleTransitionTile,
    at: [i32; 2],
    light: Light,
    snow: bool,
    lawn: Color,
) -> Fill<'static> {
    let map = field.map.map_name.as_str();
    let stem = |x: i32, y: i32| {
        let block = field.block(x, y)?;
        match map {
            "MnStPaul" => metro_south::paul_at(map, x * 2, y * 2, block),
            "MnMinneapolis" if block == 5 => {
                metro_south::half_at(map, x * 2, y.div_euclid(2) * 4)
            }
            _ => None,
        }
    };
    let pick = |col: i32, row: i32, i: usize| {
        match stem(col * 2 + (i % 2) as i32, row * 2 + (i / 2) as i32) {
            Some(CityTree::Birch) => Crown::Birch,
            _ => Crown::WhitePine,
        }
    };
    Fill::Trees(lakeside::stand(
        tile, at, light, snow, Some(lawn), |x, y| stem(x, y).is_some(), pick,
    ))
}
