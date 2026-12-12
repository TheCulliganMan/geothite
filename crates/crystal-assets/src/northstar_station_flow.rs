//! Make Glacier Line return trips quick to choose and board.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_town_geometry::{kind, reachable};
use crate::glacier_line_service::{ServiceSource, Station};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, authored_town_publication};

/// Updates the five installed conductors and their native movement and menus.
/// Returns an error if their current routes, visit checks or map anchors drift.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let source: ServiceSource = serde_json::from_str(include_str!(
        "../../../planning/minnesota/transit/glacier-current-v01/service.json"
    ))?;
    ensure!(
        source.stations.len() == 5 && source.schema_version == 1,
        "expected the five Glacier Line stops"
    );
    for (origin, stop) in source.stations.iter().enumerate() {
        let mut room = pack
            .data
            .maps
            .get(&stop.map)
            .with_context(|| format!("station missing: {}", stop.map))?
            .clone();
        let destinations = source
            .stations
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != origin)
            .collect::<Vec<_>>();
        update_movement(pack, &mut room, stop)?;
        update_service(&mut room, stop, &destinations)?;
        update_menus(&mut room, &stop.prefix(), &destinations)?;
        crate::ely_league_rooms::finish(pack, &mut room)?;
        room.script_audio_commands = crate::parse_script_audio_commands(&room.id, &room.scripts)?;
        room.script_menu_definitions =
            crate::parse_script_menu_definitions(&room.id, &room.scripts)?;
        room.script_vertical_menus = crate::parse_script_vertical_menus(
            &room.id,
            &room.scripts,
            &room.script_menu_definitions,
        )?;
        authored_town_publication::replace(pack, room)?;
    }
    Ok(())
}

fn movement_rows(steps: &[String]) -> Vec<Value> {
    steps
        .iter()
        .map(|direction| c("step", &[direction]))
        .chain(std::iter::once(c("step_end", &[])))
        .collect()
}

fn update_movement(pack: &CompiledGamePack, room: &mut MapModule, stop: &Station) -> Result<()> {
    let [x, y] = stop.conductor_core;
    ensure!(
        room.attributes.map_constant.as_deref() == Some(stop.constant.as_str())
            && room.objects.iter().any(|actor| {
                actor.script == stop.conductor_script && [actor.x, actor.y] == [x, y]
            })
            && stop.approach_core == [x, y + 1]
            && kind(pack, room, stop.approach_core)? == "FLOOR",
        "changed conductor approach: {}",
        room.id
    );
    let public = reachable(pack, room, stop.public_arrival_core, false)?;
    ensure!(
        [[x, y - 1], [x - 1, y], [x + 1, y]]
            .iter()
            .all(|at| !public.contains(at)),
        "boarding requires one publicly reachable side of the conductor: {}",
        room.id
    );

    let near = stop.other_train_door_core;
    let [platform_x, platform_y] = stop.platform_core;
    ensure!(
        platform_x == x
            && platform_y == y - 2
            && near[1] < platform_y
            && platform_x.abs_diff(near[0]) < platform_x.abs_diff(stop.train_door_core[0]),
        "expected nearer door to face the platform: {}",
        room.id
    );
    let sideways = if near[0] < platform_x {
        "LEFT"
    } else {
        "RIGHT"
    };
    let steps = std::iter::repeat_n("UP", 3)
        .chain(std::iter::repeat_n(
            sideways,
            usize::from(platform_x.abs_diff(near[0])),
        ))
        .chain(std::iter::repeat_n("UP", usize::from(platform_y - near[1])))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let original = movement_rows(&stop.player_board_steps);
    let prefix = stop.prefix();
    for (label, steps) in [
        (format!("{prefix}ConductorOpen"), &stop.conductor_open_steps),
        (
            format!("{prefix}ConductorReset"),
            &stop.conductor_restore_steps,
        ),
    ] {
        ensure!(
            room.scripts.get(&label).and_then(Value::as_array) == Some(&movement_rows(steps)),
            "unexpected conductor path: {label}"
        );
    }
    ensure!(
        steps.len() < stop.player_board_steps.len(),
        "boarding should be shorter"
    );
    crate::glacier_line_geometry::validate_boarding(pack, room, stop, &steps, near)?;
    replace_rows(
        room,
        &format!("{prefix}PlayerBoard"),
        &original,
        movement_rows(&steps),
    )
}

fn update_service(
    room: &mut MapModule,
    stop: &Station,
    destinations: &[(usize, &Station)],
) -> Result<()> {
    let prefix = stop.prefix();
    let welcome = format!("{prefix}WelcomeText");
    let tree = format!("{prefix}Choose0_0");
    let greet = vec![
        c("faceplayer", &[]),
        c("opentext", &[]),
        c("sjump", &[&tree]),
    ];
    let mut old_greeting = greet.clone();
    old_greeting.splice(2..2, [c("writetext", &[&welcome]), c("waitbutton", &[])]);
    replace_rows(room, &stop.conductor_script, &old_greeting, greet)?;

    let cancel = format!("{prefix}Cancel");
    let cancel_text = format!("{cancel}Text");
    let close = vec![c("closetext", &[]), c("end", &[])];
    let mut old_cancel = vec![c("writetext", &[&cancel_text]), c("waitbutton", &[])];
    old_cancel.extend(close.clone());
    replace_rows(room, &cancel, &old_cancel, close)?;

    for &(index, destination) in destinations {
        let boarding = format!("{prefix}Board{index}Text");
        let ride = format!("{prefix}Ride{index}");
        let rows = room
            .scripts
            .get_mut(&ride)
            .and_then(Value::as_array_mut)
            .with_context(|| format!("missing Glacier Line ride: {ride}"))?;
        ensure!(
            rows.starts_with(&[
                c("checkevent", &[&destination.visited_flag]),
                c("iffalse", &[&format!("{prefix}Unknown")]),
                c("writetext", &[&boarding]),
                c("waitbutton", &[]),
                c("closetext", &[]),
            ]),
            "expected the installed visit guard and boarding dialogue: {ride}"
        );
        rows.drain(2..4);
        room.scripts.remove(&boarding);
    }
    room.scripts.remove(&welcome);
    room.scripts.remove(&cancel_text);
    Ok(())
}

fn update_menus(
    room: &mut MapModule,
    prefix: &str,
    destinations: &[(usize, &Station)],
) -> Result<()> {
    for mask in 1..(1 << destinations.len()) {
        let menu = format!("{prefix}Menu{mask}");
        let header = format!("{menu}Header");
        let data = format!("{menu}Data");
        let start = [
            c("loadmenu", &[&header]),
            c("verticalmenu", &[]),
            c("closewindow", &[]),
        ];
        let close = c("sjump", &[&format!("{prefix}Cancel")]);
        let mut old_rows = start.to_vec();
        let mut rows = start.to_vec();
        let mut old_options = vec![c("db", &["STATICMENU_CURSOR"]), c("db", &["5"])];
        let mut options = Vec::new();
        for (bit, (index, destination)) in destinations.iter().enumerate() {
            let ride = format!("{prefix}Ride{index}");
            old_rows.push(c("ifequal", &[&(bit + 1).to_string(), &ride]));
            let visited = mask & (1 << bit) != 0;
            let old_suffix = if visited { "" } else { " X" };
            old_options.push(c(
                "db",
                &[&format!("\"{}{old_suffix}@\"", destination.menu_label)],
            ));
            if visited {
                rows.push(c("ifequal", &[&(options.len() + 1).to_string(), &ride]));
                options.push(c("db", &[&format!("\"{}@\"", destination.menu_label)]));
            }
        }
        old_rows.push(close.clone());
        rows.push(close);
        replace_rows(room, &menu, &old_rows, rows)?;
        let cancel = c("db", &["\"CANCEL@\""]);
        old_options.push(cancel.clone());
        options.push(cancel);
        let count = options.len();
        options.splice(
            0..0,
            [
                c("db", &["STATICMENU_CURSOR"]),
                c("db", &[&count.to_string()]),
            ],
        );
        replace_rows(room, &data, &old_options, options)?;

        let header_rows = |bottom: &str| {
            vec![
                c("db", &["MENU_BACKUP_TILES"]),
                c("menu_coords", &["0", "0", "19", bottom]),
                c("dw", &[&data]),
                c("db", &["1"]),
            ]
        };
        replace_rows(
            room,
            &header,
            &header_rows("12"),
            header_rows(&(2 + count * 2).to_string()),
        )?;
    }
    Ok(())
}

fn replace_rows(
    room: &mut MapModule,
    label: &str,
    expected: &[Value],
    next: Vec<Value>,
) -> Result<()> {
    ensure!(
        room.scripts
            .get(label)
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            == Some(expected),
        "unexpected Glacier Line program {}/{label}",
        room.id
    );
    room.scripts.insert(label.into(), Value::Array(next));
    Ok(())
}
