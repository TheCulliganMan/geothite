//! Landmark art for arrival signs and the open space below short field lists.
use super::battle_panel::{GOLD, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    RuntimeShellSnapshot, northstar_journal, northstar_window, visible_pokegear_player_landmark,
};

const STRIDE: usize = 160 * 4;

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

/// Keep the original four-tile sign footprint. Split at a word boundary so
/// the atlas route number and the full authored landmark name can coexist.
pub(super) fn arrival(map: &str, landmark: &str, label: &str) -> Vec<u8> {
    let name = label.replace(['_', '\n'], " ").to_uppercase();
    let route = map
        .strip_prefix("MnR")
        .and_then(|rest| rest.get(..2))
        .and_then(|text| text.parse::<u8>().ok());
    let heading = route.map_or_else(|| "MINNESOTA".to_owned(), |n| format!("ROUTE {n:02}"));
    let mut lines = vec![name.as_str()];
    if name.chars().count() > 15
        && let Some((first, last)) = name
            .match_indices(' ')
            .map(|(at, _)| (&name[..at], &name[at + 1..]))
            .min_by_key(|(first, last)| first.len().abs_diff(last.len()))
    {
        lines = vec![first, last];
    }
    let columns = lines.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let seam = 56usize.min(146usize.saturating_sub(columns * 6));
    let scene = northstar_journal::panorama(landmark);
    let (center, top) = scene.focus;
    let mut panel = Panel::new(160, 32);
    panel.rect(0, 0, 160, 32, NIGHT);
    for y in 1..31 {
        let end = seam + y.min(31 - y) / 3;
        let src = (y + top) * STRIDE + (center - seam / 2) * 4;
        let dst = y * STRIDE;
        panel.pixels[dst..dst + end * 4].copy_from_slice(&scene.pixels[src..src + end * 4]);
        panel.rect(end, y, 1, 1, GOLD);
    }
    let left = seam + 8;
    northstar_window::star(&mut panel, left + 3, 6, GOLD);
    panel.label(left + 11, 3, &heading, MINT);
    let rule = left + 16 + heading.len() * 6;
    panel.rect(rule, 6, 156 - rule, 1, LAKE);
    panel.rect(153, 6, 3, 1, GOLD);
    if lines.len() == 1 {
        panel.label(left, 16, &name, PAPER);
    } else {
        panel.label(left, 12, lines[0], PAPER);
        panel.label(left, 21, lines[1], PAPER);
    }
    panel.rect(0, 31, 160, 1, GOLD);
    panel.pixels
}
