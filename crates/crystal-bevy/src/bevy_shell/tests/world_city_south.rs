//! Local doorway checkpoints for the five new southern public places. No
//! journey traversal, no trainer battle, and no fixture warp into a new room.
use super::{
    interior_life::{collision, fixture, load, target_name},
    minneapolis::capture,
    rochester_earned::leave_service_room,
    winona::{enter_room, finish},
};
use crate::bevy_shell::mark_runtime_snapshot_dirty;
use crystal_core::input::GameButton;

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with southern districts and optional CRYSTAL_SOUTH_CITY_ART"]
fn world_city_south_public_doors_and_rooms() -> anyhow::Result<()> {
    let (root, r, _) = load();
    for (parent, room) in [
        ("MnRochester", "MnRochesterMobilityLab"),
        ("MnMankato", "MnMankatoSeedHouse"),
        ("MnStCloud", "MnStCloudGraniteWorks"),
        ("MnMinneapolisPulseLab", "MnMinneapolisFlowExchange"),
        ("MnStPaul", "MnStPaulRiverArchive"),
    ] {
        let street = &r.data().maps[parent];
        let entry = street
            .events
            .warps
            .iter()
            .find(|w| target_name(&r, &w.target_map_constant) == room)
            .expect("native public room doorway");
        let (x, y) = (entry.x as i16, entry.y as i16);
        let annex = parent == "MnMinneapolisPulseLab";
        let (at, dir, expected) = if annex {
            ((x + 1, y), GameButton::Left, "WARP_CARPET_LEFT")
        } else {
            ((x, y + 1), GameButton::Up, "DOOR")
        };
        assert_eq!(collision(&r, street, (x, y)), Some(expected));
        assert_eq!(collision(&r, street, at), Some("FLOOR"));
        let mut c = fixture(&root, &r, parent, at);
        // Fixture only declares existing local progression so a city arrival
        // cutscene does not interfere with an isolated doorway review.
        c.set_runtime_journal_enabled(false);
        mark_runtime_snapshot_dirty(&mut c.shell);
        c = capture(c, "CRYSTAL_SOUTH_CITY_ART", &format!("{room}-actual-entry"))?;
        enter_room(&mut c, dir, room);
        finish(&mut c);
        assert_eq!(c.snapshot()?.overworld.map_name, room);
        let module = &r.data().maps[room];
        let actor = module.objects.first().expect("purposeful resident");
        super::minnesota_gyms::interact(&mut c, &r, (actor.x, actor.y));
        assert!(c.snapshot()?.ui.text_window_open);
        c = capture(
            c,
            "CRYSTAL_SOUTH_CITY_ART",
            &format!("{room}-actual-resident"),
        )?;
        finish(&mut c);
        leave_service_room(&mut c, &r, parent);
        finish(&mut c);
        let s = c.snapshot()?;
        assert_eq!(s.overworld.map_name, parent);
        assert_eq!((s.overworld.tile.x, s.overworld.tile.y), at);
    }
    Ok(())
}
