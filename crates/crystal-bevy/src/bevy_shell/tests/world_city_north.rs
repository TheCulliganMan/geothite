//! Local actual-door, exhibit, vendor and save/Continue verification for the
//! seven public northern districts. Never a campaign traversal.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{collision, fixture, talk, travel, walk};
use super::minneapolis::capture;
use super::r10_gallery::continue_save;
use super::winona::{enter_room, finish, press};
use anyhow::Result;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton::{self, A, B, Down, Left, Right, Up};
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

fn point(v: &Value) -> (i16, i16) {
    (v[0].as_i64().unwrap() as i16, v[1].as_i64().unwrap() as i16)
}
fn direction(from: (i16, i16), to: (i16, i16)) -> GameButton {
    match (to.0 - from.0, to.1 - from.1) {
        (0, -1) => Up,
        (0, 1) => Down,
        (-1, 0) => Left,
        (1, 0) => Right,
        _ => panic!("adjacent northern exhibit"),
    }
}
fn approach(r: &CrystalRuntime, map: &str, at: (i16, i16)) -> (i16, i16) {
    let m = &r.data().maps[map];
    [
        (at.0, at.1 + 1),
        (at.0 + 1, at.1),
        (at.0 - 1, at.1),
        (at.0, at.1 - 1),
    ]
    .into_iter()
    .find(|p| {
        collision(r, m, *p) == Some("FLOOR")
            && !m.objects.iter().any(|a| (a.x as i16, a.y as i16) == *p)
    })
    .expect("public north exhibit approach")
}
fn shop(c: &mut VisibleShellController, face: GameButton, stock: &[String]) {
    super::northstar_ice_lair::talk(c, face);
    for _ in 0..60 {
        if let Some(m) = c.snapshot().unwrap().pending_shop {
            assert_eq!(m.inventory, stock);
            return;
        }
        press(c, A);
    }
    panic!("northern specialized native stock not opened");
}
#[test]
#[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
fn world_city_north_actual_doors_exhibits_shops_continue_and_return() -> Result<()> {
    let path = std::path::PathBuf::from(std::env::var("CRYSTAL_CINEMATIC_STORY_PACK")?);
    let root = AssetRoot::new(path.parent().unwrap());
    let r = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let plans: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/towns/world-city-north/room-plans.json"
    ))?;
    for plan in plans {
        let town = plan["town"].as_str().unwrap();
        let room = plan["name"].as_str().unwrap();
        let (x, y) = point(&plan["door"]);
        let outside = (x, y + 1);
        let mut c = fixture(&root, &r, town, outside);
        c = capture(c, "NORTHSTAR_CITY_NORTH_QA_DIR", &format!("{room}-facade"))?;
        enter_room(&mut c, Up, room);
        assert_eq!(c.snapshot()?.overworld.map_name, room);
        c = capture(c, "NORTHSTAR_CITY_NORTH_QA_DIR", &format!("{room}-inside"))?;
        for (i, exhibit) in plan["signs"].as_array().unwrap().iter().enumerate() {
            let p = point(&exhibit["at"]);
            let a = approach(&r, room, p);
            walk(&mut c, &r, a);
            let text = talk(&mut c, p);
            assert!(
                text.contains(&format!("{room}Read{i}Text")),
                "{room} exhibit {i} dispatch: {text}"
            );
        }
        let host = point(&plan["residents"][0]["at"]);
        let a = approach(&r, room, host);
        walk(&mut c, &r, a);
        let stock = plan["shop"]["stock"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        shop(&mut c, direction(a, host), &stock);
        c = capture(c, "NORTHSTAR_CITY_NORTH_QA_DIR", &format!("{room}-service"))?;
        if town == "MnMoorhead" {
            // Buy a real native specialty item at the grain exchange through
            // the field shop controller before continuing the saved journey.
            let item = &r.data().items[&stock[0]];
            let state = c.shell.shell.session_mut().state_mut();
            state.money = 10_000;
            let before = state.bag.quantity(item);
            mark_runtime_snapshot_dirty(&mut c.shell);
            for _ in 0..30 {
                if c.shell.shop_top_cursor.is_some()
                    && c.shell.shop_welcome_seen
                    && c.shell.shop_notice.is_none()
                {
                    break;
                }
                press(&mut c, A);
            }
            press(&mut c, A); // Buy
            press(&mut c, A); // first stock item
            assert_eq!(
                c.shell.shop_quantity.as_ref().map(|q| q.item_id.as_str()),
                Some(stock[0].as_str())
            );
            press(&mut c, A); // quantity
            press(&mut c, A); // confirm
            assert_eq!(
                c.shell.shell.session().state().bag.quantity(item),
                before + 1
            );
        }
        for _ in 0..12 {
            if c.snapshot()?.pending_shop.is_none() {
                break;
            }
            press(&mut c, B);
        }
        finish(&mut c);
        let mut c = continue_save(root.clone(), r.clone(), &mut c);
        travel(&mut c, &r, town);
        assert_eq!(c.snapshot()?.overworld.map_name, town);
        assert_eq!(
            (
                c.snapshot()?.overworld.tile.x,
                c.snapshot()?.overworld.tile.y
            ),
            outside
        );
    }
    Ok(())
}
