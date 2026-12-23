//! Fit the reception hall to Ely's existing pair of doors. Registration
//! and the run reset remain the installed League's scripts and callbacks.

use anyhow::{Context, Result};
use serde_json::json;

use crate::GameDataSet;

#[path = "league_lobby_services.rs"]
mod services;

const LOBBY: &str = "MnLeagueLobby";
const ID: &str = "MN_LEAGUE_LOBBY";
const GATEHOUSE: [u16; 20] = [
    73, 74, 75, 76, 73, 77, 78, 79, 80, 77, 81, 77, 77, 77, 82, 77, 83, 84, 85, 77,
];

// The private League sheet already has a PC, counters, two single-lane
// south carpets and the required floor shapes. Keep its collision intact.
// The public carpet leads straight to both gate leaves. The two recessed
// service bays have staff space behind their counters (0x4f). Registration
// has its own return at the right jamb (0x4e), clear of the stairs.
const HALL: [[u8; 12]; 9] = [
    [0x49; 12],
    [0x49; 12],
    [
        0x49, 0x49, 0x4d, 0x49, 0x4d, 0x4d, 0x4d, 0x4e, 0x49, 0x4d, 0x4d, 0x49,
    ],
    [
        0x49, 0x4f, 0x4f, 0x49, 0x4d, 0x4d, 0x4d, 0x4d, 0x49, 0x4f, 0x4f, 0x49,
    ],
    [
        0x2c, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x49,
    ],
    [
        0x4d, 0x4d, 0x49, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x49, 0x4d, 0x49, 0x49,
    ],
    [
        0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d, 0x4d,
    ],
    [
        0x49, 0x4d, 0x4d, 0x49, 0x4d, 0x4d, 0x4d, 0x4d, 0x49, 0x4d, 0x4d, 0x49,
    ],
    [
        0x49, 0x49, 0x49, 0x49, 0x4d, 0x25, 0x26, 0x4d, 0x49, 0x49, 0x49, 0x49,
    ],
];

impl GameDataSet {
    pub(super) fn materialize_league_lobby(&mut self) -> Result<()> {
        let Some(room) = self.maps.get(LOBBY) else {
            return Ok(());
        };
        // Do not replace a modded lobby, its residents or its shop.
        if room.attributes.tileset_name != "mn_echo_league"
            || (room.attributes.width, room.attributes.height) != (5, 4)
            || room.blocks != GATEHOUSE
            || room.objects.len() != 1
            || room.objects[0].script != "MnElyRegister"
            || !room.events.bg_events.is_empty()
            || !room.events.coord_events.is_empty()
            || room.events.warps.len() != 6
            || self.marts.0.contains_key("MART_MN_LEAGUE")
        {
            return Ok(());
        }
        let mut lobby = room.clone();
        let mut rows = lobby
            .map_event_section_commands
            .iter_mut()
            .filter(|r| r.command == "warp_event");
        // Ely #3 and #4 and the retreat from Fern already address #5 and
        // #6. A street approach steps onto the matched carpet, while an
        // indoor retreat stays one pace inside. Keep all six warp IDs.
        let exits = [(11, 17), (12, 17), (11, 5), (12, 5), (11, 16), (12, 16)];
        for (i, (warp, (x, y))) in lobby.events.warps.iter_mut().zip(exits).enumerate() {
            let Some(row) = rows.next() else {
                return Ok(());
            };
            if usize::from(warp.index) != i + 1
                || warp.target_map_constant != "MN_ELY"
                || warp.target_warp_id != 7 + (i % 2) as i16
                || row.args.len() != 4
            {
                return Ok(());
            }
            (warp.x, warp.y) = (x, y);
            row.args[0] = x.to_string();
            row.args[1] = y.to_string();
        }
        let (width, height) = (HALL[0].len() as u16, HALL.len() as u16);
        lobby.attributes.width = width;
        lobby.attributes.height = height;
        lobby.blocks = HALL.as_flattened().iter().copied().map(u16::from).collect();
        services::install(self, &mut lobby)?;

        let attributes = &lobby.attributes;
        let metadata = self
            .runtime_map_metadata
            .get_mut(ID)
            .context("Ely League metadata")?;
        metadata.width = width;
        metadata.height = height;
        self.map_dimensions
            .insert(ID.into(), json!({ "width": width, "height": height }));
        self.map_attributes.insert(LOBBY.into(), attributes.clone());
        let label = attributes
            .blocks_label
            .as_ref()
            .context("League hall layout")?;
        self.map_blocks.insert(
            label.clone(),
            crate::encode_base64_bytes(HALL.as_flattened()),
        );
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            LOBBY,
            attributes
                .map_scripts_label
                .as_deref()
                .context("League scripts")?,
            attributes
                .map_events_label
                .as_deref()
                .context("League events")?,
            &lobby,
        )?;
        self.maps.insert(LOBBY.into(), lobby);
        Ok(())
    }
}
