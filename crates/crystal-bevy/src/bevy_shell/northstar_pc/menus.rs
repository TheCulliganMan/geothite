//! PC service directory, house PC, decoration choices and League records.
use anyhow::{Context, Result};
use crystal_core::models::{MAX_BOX_MONS, PARTY_SIZE, PC_ITEM_CAPACITY};
use crystal_runtime::RuntimeShellSnapshot;

use super::art;
use crate::bevy_shell::battle_panel::{GOLD, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    self as ui, BevyRuntimeShell, VISIBLE_BILL_PC_ACTIONS, VisibleBillPcAction,
    VisibleDecorationMenuPhase, VisiblePcConfirmation, VisiblePcHubAction, VisiblePlayerPcAction,
};

const BOX: [u8; 7] = [62, 99, 127, 65, 93, 65, 127];
const LETTER: [u8; 7] = [0, 127, 99, 85, 73, 65, 127];
const STAR: [u8; 7] = [8, 42, 28, 127, 28, 42, 8];
const POWER: [u8; 7] = [8, 42, 73, 73, 65, 34, 28];
const HOUSE: [u8; 7] = [8, 28, 62, 127, 54, 54, 54];
const TO_PC: [u8; 7] = [8, 28, 62, 8, 8, 65, 127];
const TO_BAG: [u8; 7] = [127, 65, 8, 8, 62, 28, 8];
const DEX: [u8; 7] = [127, 73, 127, 65, 93, 65, 127];

/// Transfer and connection text can be the only live part of the PC. Keep a
/// complete background here, including in 3D where the field is hidden.
pub(super) fn connection(s: &RuntimeShellSnapshot, shell: &BevyRuntimeShell) -> Result<Panel> {
    let boundary = shell.special_boundary.as_ref().map(|b| b.label.as_str());
    let oak = matches!(
        shell.pc_confirmation,
        Some(VisiblePcConfirmation::OakRating)
    ) || matches!(
        boundary,
        Some("ProfOaksPcBoot" | "PokecenterOaksPCText" | "OakPCShutdown")
    );
    let (title, status, glyph, rows) = if oak {
        (
            "PROF.OAK'S PC",
            "POKÉDEX",
            DEX,
            [
                ("SEEN", s.progression.pokedex_seen_species.len().to_string()),
                (
                    "CAUGHT",
                    s.progression.pokedex_caught_species.len().to_string(),
                ),
            ],
        )
    } else if shell.player_pc_action_cursor.is_some() || shell.decoration_menu.is_some() {
        (
            "PERSONAL PC",
            "HOME",
            HOUSE,
            [
                (
                    "ITEMS",
                    format!("{}/{PC_ITEM_CAPACITY}", s.bag.pc_items.len()),
                ),
                ("LETTERS", s.mailbox.len().to_string()),
            ],
        )
    } else {
        let pc_box = ui::visible_storage_box(s, shell)?;
        let (title, status, glyph) = if shell.bill_pc_session_open {
            ("BILL'S PC", "STORAGE", BOX)
        } else {
            ("PC NETWORK", "NORTHSTAR", POWER)
        };
        (
            title,
            status,
            glyph,
            [
                ("PARTY", format!("{}/{PARTY_SIZE}", s.party.slots.len())),
                ("BOX", format!("{}/{MAX_BOX_MONS}", pc_box.count)),
            ],
        )
    };
    let mut p = art::heading(title, status);
    art::terminal(&mut p, glyph);
    art::card(&mut p, 52, 25, 105, 51, NIGHT);
    p.rect(60, 50, 88, 1, art::TEAL);
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 35 + i * 22;
        p.label(60, y, label, MINT);
        p.title(148 - value.len() * 7, y, value, PAPER);
    }
    p.rect(0, 95, 160, 49, NIGHT);
    Ok(p)
}

fn menu(
    title: &str,
    status: &str,
    icon: [u8; 7],
    labels: &[String],
    selected: usize,
    hint: &str,
) -> Panel {
    let mut p = art::heading(title, status);
    art::terminal(&mut p, icon);
    let count = labels.len().min(6);
    let first = ui::visible_window_start(selected, labels.len(), count);
    let pitch = if count == 6 { 13 } else { 16 };
    let height = count * pitch;
    let top = 63 - height / 2;
    art::card(&mut p, 51, top - 4, 107, height + 8, PAPER);
    for (i, label) in labels.iter().enumerate().skip(first).take(count) {
        art::row(
            &mut p,
            54,
            top + (i - first) * pitch,
            98,
            pitch,
            label,
            i == selected,
        );
    }
    art::scroll(&mut p, top, height, first, count, labels.len());
    p.rect(0, 110, 160, 1, GOLD);
    p.label(80 - hint.chars().count() * 3, 117, hint, PAPER);
    art::footer(&mut p, "A CHOOSE", "B BACK");
    p
}

pub(in crate::bevy_shell) fn directory(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Result<Panel> {
    let pc_box = ui::visible_storage_box(s, shell)?;
    let status = format!("PARTY {}/{PARTY_SIZE}", s.party.slots.len());
    if shell.pc_hub_cursor.is_some() {
        let choices = ui::visible_pc_hub_actions(s);
        let selected =
            ui::strict_readonly_cursor_index(&shell.pc_hub_cursor, "pc:hub", choices.len())
                .context("PC directory needs a valid cursor")?;
        let (icon, description) = match choices[selected] {
            VisiblePcHubAction::BillsPc => (BOX, "POKÉMON STORAGE"),
            VisiblePcHubAction::PlayerPc => (LETTER, "ITEMS AND MAIL"),
            VisiblePcHubAction::OakPc => (DEX, "POKÉDEX RATING"),
            VisiblePcHubAction::HallOfFame => (STAR, "CHAMPION TEAMS"),
            VisiblePcHubAction::TurnOff => (POWER, "CLOSE THE CONNECTION"),
        };
        let labels = choices
            .iter()
            .map(|action| ui::visible_pc_hub_action_label(s, *action))
            .collect::<Vec<_>>();
        let mut p = menu("WHOSE PC?", &status, icon, &labels, selected, description);
        art::footer(&mut p, "A CONNECT", "B EXIT");
        return Ok(p);
    }
    let choices = VISIBLE_BILL_PC_ACTIONS;
    let selected = ui::strict_readonly_cursor_index(
        &shell.bill_pc_action_cursor,
        "pc:bill-actions",
        choices.len(),
    )
    .context("Bill's PC needs a valid cursor")?;
    let (icon, hint) = match choices[selected] {
        VisibleBillPcAction::Withdraw => (TO_BAG, "ADD TO YOUR PARTY"),
        VisibleBillPcAction::Deposit => (TO_PC, "STORE A PARTY MEMBER"),
        VisibleBillPcAction::ChangeBox => (BOX, "SWITCH, NAME OR PRINT"),
        VisibleBillPcAction::MoveWithoutMail => ([16, 32, 126, 0, 63, 2, 4], "MOVE WITHOUT MAIL"),
        VisibleBillPcAction::SeeYa => (POWER, "RETURN TO THE DIRECTORY"),
    };
    let labels = choices
        .iter()
        .map(|action| match action {
            VisibleBillPcAction::MoveWithoutMail => "MOVE W/O MAIL".into(),
            _ => ui::visible_bill_pc_action_label(*action).replace(" <PK><MN>", ""),
        })
        .collect::<Vec<_>>();
    let mut p = menu("BILL'S PC", &status, icon, &labels, selected, hint);
    art::card(&mut p, 2, 79, 48, 26, NIGHT);
    p.label(5, 83, &art::name(&pc_box.name, 7), MINT);
    p.label(
        11,
        94,
        &format!("{:02}/{MAX_BOX_MONS}", pc_box.count),
        PAPER,
    );
    Ok(p)
}

pub(in crate::bevy_shell) fn player(
    s: &RuntimeShellSnapshot,
    actions: &[VisiblePlayerPcAction],
    selected: usize,
) -> Panel {
    let labels = actions
        .iter()
        .map(|a| ui::visible_player_pc_action_label(*a).to_owned())
        .collect::<Vec<_>>();
    let (icon, hint) = match actions[selected] {
        VisiblePlayerPcAction::WithdrawItem => (TO_BAG, "TAKE ITEMS INTO PACK"),
        VisiblePlayerPcAction::DepositItem => (TO_PC, "STORE ITEMS FROM PACK"),
        VisiblePlayerPcAction::TossItem => ([28, 127, 34, 42, 42, 34, 62], "DISCARD STORED ITEMS"),
        VisiblePlayerPcAction::MailBox => (LETTER, "READ OR TRANSFER MAIL"),
        VisiblePlayerPcAction::Decoration => (HOUSE, "DECORATE YOUR ROOM"),
        VisiblePlayerPcAction::LogOff => (POWER, "RETURN TO THE DIRECTORY"),
        VisiblePlayerPcAction::TurnOff => (POWER, "CLOSE THE CONNECTION"),
    };
    let name = art::name(&s.trainer.player_name, 7);
    let status = format!("{}/{PC_ITEM_CAPACITY}", s.bag.pc_items.len());
    let mut p = menu(
        &format!("{name}'S PC"),
        &status,
        icon,
        &labels,
        selected,
        hint,
    );
    art::card(&mut p, 2, 79, 48, 26, NIGHT);
    p.label(14, 83, "MAIL", MINT);
    p.label(20, 94, &format!("{:02}", s.mailbox.len()), PAPER);
    p
}

pub(in crate::bevy_shell) fn decorations(
    phase: &VisibleDecorationMenuPhase,
    labels: &[String],
    selected: usize,
) -> Panel {
    let (title, hint) = match phase {
        VisibleDecorationMenuPhase::Categories { .. } => ("DECORATION", "CHOOSE A CATEGORY"),
        VisibleDecorationMenuPhase::Decorations { category, .. } => (
            ui::visible_decoration_category_label(*category),
            "CHOOSE A DECORATION",
        ),
        VisibleDecorationMenuPhase::Side { decoration_id, .. } => (
            "ORNAMENT",
            if decoration_id.is_some() {
                "PLACE ON WHICH SIDE?"
            } else {
                "PUT AWAY WHICH SIDE?"
            },
        ),
    };
    menu(title, "ROOM", HOUSE, labels, selected, hint)
}

pub(in crate::bevy_shell) fn hall_of_fame(s: &RuntimeShellSnapshot, index: usize) -> Result<Panel> {
    let records = &s.progression.hall_of_fame.entries;
    let record = records.get(index).context("Hall of Fame record missing")?;
    let mut p = art::heading(
        "HALL OF FAME",
        &format!("{:02}/{:02}", index + 1, records.len()),
    );
    art::terminal(&mut p, STAR);
    art::card(&mut p, 2, 80, 48, 30, NIGHT);
    p.label(17, 85, "WIN", MINT);
    p.title(16, 97, &format!("{:03}", record.win_count), GOLD);
    art::card(&mut p, 51, 20, 107, 104, PAPER);
    for (i, member) in record.team.iter().enumerate() {
        let y = 25 + i * 16;
        if let Some(mon) = member {
            let name = if mon.nickname.trim().is_empty() {
                &mon.species
            } else {
                &mon.nickname
            };
            p.label(56, y + 4, &art::name(name, 10), NIGHT);
            p.label(122, y + 4, &format!("LV{:>3}", mon.level), art::TEAL);
        } else {
            p.label(56, y + 4, "-", art::TEAL);
        }
        if i + 1 < PARTY_SIZE {
            p.rect(56, y + 15, 96, 1, art::STRIPE);
        }
    }
    art::footer(
        &mut p,
        if records.len() > 1 {
            "< > TEAMS"
        } else {
            "CHAMPIONS"
        },
        "B BACK",
    );
    Ok(p)
}
