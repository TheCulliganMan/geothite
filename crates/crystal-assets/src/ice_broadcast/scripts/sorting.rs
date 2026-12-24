//! Each grant has one source. The return paths always work, including
//! when a player walks back onto the pad they just left.
use super::super::{MEDIC, PASS, POWER, ROOK};
use super::{Scripts, op, put, say, unless, when};

pub(super) fn install(s: &mut Scripts) {
    for (label, flag, x, y) in [
        ("MnRadioSortingDoors", PASS, "24", "16"),
        ("MnRadioExchangeDoors", POWER, "20", "18"),
        ("MnRadioVaultDoors", PASS, "20", "16"),
    ] {
        let mut steps = Vec::new();
        if label == "MnRadioVaultDoors" {
            steps.extend(unless(POWER, "MnRadioVaultPass"));
            steps.extend([
                op("changeblock", &["14", "6", "1"]),
                op("sjump", &["MnRadioVaultPass"]),
            ]);
            put(s, label, steps);
            steps = Vec::new();
        }
        steps.extend(unless(flag, "MnRadioDone"));
        steps.extend([op("changeblock", &[x, y, "1"]), op("endcallback", &[])]);
        put(
            s,
            if label == "MnRadioVaultDoors" {
                "MnRadioVaultPass"
            } else {
                label
            },
            steps,
        );
    }
    for (name, flag, callback) in [
        ("PAX", PASS, "MnRadioVaultCrew"),
        ("ROOK", ROOK, "MnRadioExchangeCrew"),
    ] {
        let id = format!("MN_RADIO_{name}");
        let mut seen = vec![op("faceplayer", &[])];
        seen.extend(when(flag, "MnRadioEnd"));
        if name == "ROOK" {
            seen.extend(unless(PASS, "MnRadioPassDoor"));
        }
        seen.extend(say(&format!("MnRadio{name}SeenText")));
        seen.extend([
            op(
                "winlosstext",
                &[
                    &format!("MnRadio{name}WonText"),
                    &format!("MnRadio{name}LostText"),
                ],
            ),
            op("loadtrainer", &["GRUNTM", &id]),
            op("startbattle", &[]),
            op("reloadmapafterbattle", &[]),
            op("setevent", &[flag]),
            op("disappear", &[&id]),
        ]);
        if flag == PASS {
            seen.extend([op("changeblock", &["20", "16", "1"]), op("refreshmap", &[])]);
        }
        seen.push(op("jumptext", &[&format!("MnRadio{name}AfterText")]));
        put(s, &id, seen);
        put(
            s,
            callback,
            [
                op("checkevent", &[flag]),
                op("iffalse", &["MnRadioDone"]),
                op("disappear", &[&id]),
                op("endcallback", &[]),
            ],
        );
    }
    for label in [
        "MnRadioDirectory",
        "MnRadioPost",
        "MnRadioTube",
        "MnRadioFiles",
        "MnRadioRoster",
        "MnRadioMedicBay",
        "MnRadioLitGrid",
        "MnRadioPassRead",
        "MnRadioSorterReady",
        "MnRadioPowered",
        "MnRadioRookFirst",
    ] {
        put(s, label, [op("jumptext", &[&format!("{label}Text")])]);
    }
    for (label, flag, open) in [
        ("MnRadioAid", POWER, "MnRadioMedicBay"),
        ("MnRadioGrid", POWER, "MnRadioLitGrid"),
        ("MnRadioPassDoor", PASS, "MnRadioPassRead"),
        ("MnRadioVaultGate", PASS, "MnRadioPassRead"),
        ("MnRadioCut", POWER, "MnRadioLitGrid"),
        ("MnRadioPowerFirst", POWER, "MnRadioLitGrid"),
    ] {
        put(
            s,
            label,
            [
                op("checkevent", &[flag]),
                op("iftrue", &[open]),
                op("jumptext", &[&format!("{label}Text")]),
            ],
        );
    }
    put(
        s,
        "MN_RADIO_SORTER",
        [
            op("checkevent", &[POWER]),
            op("iftrue", &["MnRadioSorterReady"]),
            op("checkevent", &[PASS]),
            op("iftrue", &["MnRadioSorterPass"]),
            op("jumptextfaceplayer", &["MnRadioSorterText"]),
        ],
    );
    put(
        s,
        "MnRadioSorterPass",
        [op("jumptextfaceplayer", &["MnRadioSorterPassText"])],
    );
    let mut breaker = Vec::new();
    breaker.extend(when(POWER, "MnRadioLitGrid"));
    breaker.extend(unless(PASS, "MnRadioPassDoor"));
    breaker.extend(unless(ROOK, "MnRadioRookFirst"));
    breaker.extend([
        op("opentext", &[]),
        op("writetext", &["MnRadioBreakerText"]),
        op("yesorno", &[]),
        op("iffalse", &["MnRadioStay"]),
        op("closetext", &[]),
        op("setevent", &[POWER]),
        op("changeblock", &["20", "18", "1"]),
        op("refreshmap", &[]),
        op("sjump", &["MnRadioPowered"]),
    ]);
    put(s, "MnRadioBreaker", breaker);

    // This attendant is locked on the wrong side of the exchange. Once
    // released she has one emergency kit, even across Continue.
    let mut medic = vec![op("faceplayer", &[])];
    medic.extend(unless(POWER, "MnRadioCut"));
    medic.extend(when(MEDIC, "MnRadioMedicDone"));
    medic.extend([
        op("opentext", &[]),
        op("writetext", &["MnRadioMedicText"]),
        op("yesorno", &[]),
        op("iffalse", &["MnRadioStay"]),
        op("special", &["HealParty"]),
        op("setevent", &[MEDIC]),
        op("writetext", &["MnRadioHealedText"]),
        op("waitbutton", &[]),
        op("closetext", &[]),
        op("end", &[]),
    ]);
    put(s, "MN_RADIO_MEDIC", medic);
    put(
        s,
        "MnRadioMedicDone",
        [op("jumptext", &["MnRadioEmptyText"])],
    );
}
