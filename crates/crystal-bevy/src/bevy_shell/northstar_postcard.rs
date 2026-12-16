//! Landmark art for arrival signs and the open space below short field lists.
use bevy::prelude::{Color, Component, Query, Res, Sprite, With};

use super::battle_panel::{LAKE, Panel};
use super::{
    BevyRuntimeShell, RuntimeShellSnapshot, VisibleMapNameSign, keepsakes_illustrations,
    minnesota_atlas_routes, northstar_journal, visible_pokegear_player_landmark,
};

const STRIDE: usize = 160 * 4;
// Zero is the last displayed frame on the shared 60 Hz sign clock.
const FIRST_FRAME: u8 = 119;

#[derive(Component)]
pub(super) struct Fade;

/// Only the opacity changes. Keep the field and the print's texture cached.
pub(super) fn fade(shell: Res<BevyRuntimeShell>, mut prints: Query<&mut Sprite, With<Fade>>) {
    let Some(sign) = &shell.visible_map_name_sign else {
        return;
    };
    let Ok(mut sprite) = prints.single_mut() else {
        return;
    };
    let color = Color::srgba(1., 1., 1., opacity(sign.frames_remaining));
    if sprite.color != color {
        sprite.color = color;
    }
}

fn opacity(left: u8) -> f32 {
    (f32::from(FIRST_FRAME - left + 1) / 8.)
        .min(f32::from(left + 1) / 14.)
        .min(1.)
}

pub(super) fn panorama(snapshot: &RuntimeShellSnapshot) -> Vec<u8> {
    let landmark =
        visible_pokegear_player_landmark(snapshot).map_or("", |place| place.constant.as_str());
    northstar_journal::panorama(landmark).pixels
}

/// Show the horizon, even in the narrow gap left by a nearly full list.
pub(super) fn landscape(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    left: usize,
    top: usize,
    width: usize,
    bottom: usize,
) {
    let height = bottom.saturating_sub(top).min(41);
    if height < 10 {
        return;
    }
    let scene = panorama(snapshot);
    let source_y = (41 - height) * 2 / 3;
    let source_x = (160 - width) / 2;
    let y = top + (bottom - top - height) / 2;
    for row in 0..height {
        let from = (source_y + row) * STRIDE + source_x * 4;
        let to = (y + row) * STRIDE + left * 4;
        panel.pixels[to..to + width * 4].copy_from_slice(&scene[from..from + width * 4]);
    }
    panel.rect(left, y, width, 1, LAKE);
    panel.rect(left, y + height - 1, width, 1, LAKE);
}

// Keep the title with the destination, even where two places share a
// caught-location ID. A train trip ends in the station before the street.
fn destination(map: &str) -> Option<&str> {
    let base = minnesota_atlas_routes::chunk(map).map_or(map, |(base, ..)| base);
    match base {
        "MnDetroitLakesStation" => Some("MnDetroitLakes"),
        "MnStaplesStation" => Some("MnStaplesRailJunction"),
        "MnStCloudStation" => Some("MnStCloud"),
        "MnStPaulUnionDepot" => Some("MnStPaul"),
        "MnWinonaStation" => Some("MnWinona"),
        _ if route_number(base).is_some() || place_name(base).is_some() => Some(base),
        _ => None,
    }
}

fn route_number(area: &str) -> Option<usize> {
    let number = area.strip_prefix("MnR")?.parse().ok()?;
    (1..=minnesota_atlas_routes::CONNECTIONS.len())
        .contains(&number)
        .then_some(number)
}

fn place_name(area: &str) -> Option<&'static str> {
    match area {
        "MnBoundarySafari" => Some("BOUNDARY PRESERVE"),
        "MnStaplesRailJunction" => Some("STAPLES JUNCTION"),
        "MnStateFairgrounds" => Some("STATE FAIR"),
        _ => minnesota_atlas_routes::town_name(area)
            .or_else(|| minnesota_atlas_routes::branch_name(area)),
    }
}

/// Remember the last outdoor destination across local doors and gatehouses.
/// A pending print waits for travel, text or a battle to release the field.
#[derive(Default)]
pub(super) struct Arrivals {
    area: Option<String>,
    pub(super) pending: bool,
}

impl Arrivals {
    pub(super) fn enter(
        &mut self,
        map: &str,
        initial: bool,
        sign: &mut Option<VisibleMapNameSign>,
    ) {
        let area = destination(map);
        if !initial && area.is_some() && area == self.area.as_deref() {
            return;
        }
        *sign = None;
        self.pending = !initial && area.is_some();
        if initial || area.is_some() {
            self.area = area.map(str::to_owned);
        }
    }
}

pub(super) fn sign(snapshot: &RuntimeShellSnapshot) -> Option<VisibleMapNameSign> {
    let area = destination(&snapshot.overworld.map_name)?;
    let landmark = visible_pokegear_player_landmark(snapshot).ok();
    let label = if let Some(name) = place_name(area) {
        name.to_owned()
    } else if let Some(entry) = landmark {
        entry.name.replace(['_', '\n'], " ").to_uppercase()
    } else {
        format!("ROUTE {:02}", route_number(area)?)
    };
    Some(VisibleMapNameSign {
        landmark: landmark
            .map_or("", |entry| entry.constant.as_str())
            .to_owned(),
        label,
        postcard: Some(area.to_owned()),
        frames_remaining: FIRST_FRAME,
    })
}

pub(super) fn arrival(area: &str, label: &str, passport: bool) -> Vec<u8> {
    keepsakes_illustrations::arrival(area, route_number(area), label, passport)
}

#[cfg(test)]
mod tests {
    use super::{Arrivals, FIRST_FRAME, VisibleMapNameSign, destination, place_name};
    use crate::bevy_shell::advance_visible_map_name_sign;

    #[test]
    fn shared_landmarks_and_train_stops_announce_each_destination_once() {
        let mut visits = Arrivals::default();
        let mut sign = None;
        visits.enter("MnMinneapolis", true, &mut sign);
        assert!(!visits.pending);
        for (map, expected) in [
            ("MnR04C00R00", true),
            ("MnStPaul", true),
            ("MnStPaulUnionDepot", false),
            ("MnStCloudStation", true),
            ("MnStCloud", false),
            ("MnStCloudGym", false),
            ("MnStCloud", false),
            ("MnR05C00R00", true),
            ("MnR05C00R01", false),
            ("MnR06C00R00", true),
            ("MnR05C00R01", true),
        ] {
            visits.enter(map, false, &mut sign);
            assert_eq!(std::mem::take(&mut visits.pending), expected, "{map}");
        }
        assert_eq!(place_name("MnStPaul"), Some("ST PAUL"));
        assert_eq!(destination("MnR01Cave1F"), None);
        assert_eq!(
            destination("MnMississippiConfluenceC01R00"),
            Some("MnMississippiConfluence")
        );
    }

    #[test]
    fn chunk_crossing_keeps_the_print_and_its_original_expiry() {
        let mut visits = Arrivals::default();
        let mut sign = None;
        visits.enter("MnR11C00R03", true, &mut sign);
        sign = Some(VisibleMapNameSign {
            landmark: "LANDMARK_MN_NORTH_SHORE".into(),
            label: "NORTH SHORE TRAIL".into(),
            postcard: Some("MnR11".into()),
            frames_remaining: FIRST_FRAME,
        });
        assert!(!advance_visible_map_name_sign(&mut sign, 60));
        visits.enter("MnR11C00R02", false, &mut sign);
        assert!(!visits.pending);
        assert!(!advance_visible_map_name_sign(&mut sign, 59));
        assert!(sign.as_ref().is_some_and(VisibleMapNameSign::is_visible));
        assert!(advance_visible_map_name_sign(&mut sign, 1));
        assert!(sign.is_none());
    }
}
