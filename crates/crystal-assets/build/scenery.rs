//! Prepare exact indices for migrating installed miniature drawings at load
//! time. New pixels always come from the same sources as the pack compiler.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

// A glyph is eight rows of eight two-bit ink indices, in reading order.
// Only the affected cells of the original drawings are needed. Slots are
// local to a motif, never VRAM tile numbers or private bank addresses.
const EARLY_SHEETS: &[(&str, &[(usize, u128)])] = &[
    ("loobit-wake", &[
        (0, 0xaaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aabf_aff1),
        (1, 0xaaaa_aaaa_aaab_aaab_aaab_aaaf_fffc_cccf),
        (2, 0xaaaa_ffaa_f7ea_ffff_c3ea_ffaa_3eaa_feaa),
        (3, 0xabcc_aaff_02a0_a955_aa82_aaaa_a02a_aaaa),
        (4, 0xcd3f_ffff_0002_5555_a55a_aa82_aaaa_aaaa),
        (5, 0xfeaa_caaa_a802_56aa_80aa_aaaa_a82a_aaaa),
    ]),
    ("loobit-skim", &[
        (0, 0xaaaa_aaaa_aaaa_afff_ab7f_0a00_a555_aaaa),
        (1, 0xaaaa_bfaa_dffa_ceaa_f2aa_0a02_55aa_aaaa),
    ]),
    ("sunlit-pads", &[
        (0, 0xaaaa_a0aa_a12a_a81f_aa0f_a81d_a127_a0a7),
        (1, 0xaaaa_a02a_804a_40aa_caaa_d02a_e01a_aa0a),
        (2, 0xaaa7_aaa7_aaa7_aaa7_aaab_aaaa_aaaa_aaaa),
        (3, 0xaaaa_aaaa_aaaa_aaaa_aaaa_a0aa_aa8a_aaaa),
    ]),
    ("rillbow-leap", &[
        (0, 0xaaaa_aaaa_aaa8_aa8a_aaaa_aaaa_a8ab_aaad),
        (1, 0xaaaa_aaa2_2a2a_8aa0_affa_f43e_40fa_1faa),
        (2, 0xaaaa_aaaa_aaaa_aaaa_a2aa_aaaa_a0aa_aaaa),
        (3, 0xaab5_aab7_a0be_2a7e_a055_aa00_aaaa_aaaa),
        (4, 0xfaaa_aa5a_02a8_a556_0aaa_0000_a55a_aaaa),
        (5, 0xaaaa_aaaa_00aa_aa0a_02aa_aaaa_aaaa_aaaa),
    ]),
    ("velvawn-tracks", &[
        (0, 0xffff_ffff_ffff_ffff_ffff_ffff_ffcc_ff7b),
        (1, 0xf33f_ddcf_f0ff_c53f_faff_ffff_ffff_3fff),
        (2, 0xffc3_ff14_ffeb_ffff_fffc_fff7_fffc_fff1),
        (3, 0xffff_ffff_ffff_ffff_cfff_73ff_3fff_4fff),
    ]),
    ("vista-seam-spire-k", &[
        (1, 0xbe5a_eaaa_aaaa_febf_5fff_ffff_ffff_ffff),
        (2, 0x5bea_aabf_aa95_f56a_ffdd_fff4_fff4_5fd4),
        (4, 0xabff_fdff_a7bf_aaff_aaff_aaff_faff_5fff),
        (5, 0xfffa_ffaa_febf_ffff_ebff_ebff_afff_afff),
        (6, 0xa754_ab50_f56b_ff56_ffd5_ffd5_eff5_57f5),
        (7, 0x456a_746a_f56a_bfff_baaa_baaa_6aaa_6aab),
        (8, 0xaaff_aaff_aaff_aaff_aaff_ebff_bd7f_96bf),
        (9, 0xbffd_dffd_6bfd_7fff_5aff_d6aa_d56a_f555),
        (10, 0x56f5_56f5_56d5_5ed5_fb55_5d55_b555_5557),
        (11, 0x7afd_6f56_69af_6bf5_7d5a_f6aa_6eaa_ffaa),
        (13, 0xfd55_ffd5_bfff_ea6b_baaa_beaa_eaaf_ebf5),
        (14, 0x555f_5575_ffda_e5aa_abea_fd7f_56aa_aaaa),
    ]),
    ("vista-seal-loobit-u", &[
        (5, 0xaad5_ab55_b555_d555_5555_5555_5555_5555),
        (6, 0x57aa_55ea_555e_5557_7f55_d3fd_ff55_ed55),
        (9, 0xdffd_f33f_7ccf_5fa9_d000_5555_ab55_aad5),
        (10, 0xfd55_dd55_cd55_7555_0557_555e_55ea_57aa),
    ]),
    ("vista-seal-owletch-g", &[
        (5, 0xaad5_ab55_b555_d755_57c0_5714_571c_5701),
        (6, 0x57aa_55ea_555e_55d7_03d5_14d5_34d5_40d5),
        (9, 0x5740_5744_5741_55d0_d57d_b55f_ab55_aad5),
        (10, 0x01d5_41d5_11d5_0755_7d57_f55e_55ea_57aa),
    ]),
    ("vista-loobit-panorama-2-1-u", &[
        (0, 0xffff_d555_d555_d555_d554_d554_d554_d555),
        (1, 0xffff_5555_4015_0005_0001_0001_0001_0005),
        (2, 0xffff_5555_5555_5555_7f55_d3fd_ff55_ed55),
        (4, 0xd555_d555_c054_d555_daa9_d555_d555_ffff),
        (5, 0xdffd_f33f_3ccf_5fa9_6000_5555_5555_ffff),
        (6, 0xfd55_dd55_cd40_7555_0a96_5555_5555_ffff),
    ]),
];

fn glyph(pixels: &Value, slot: usize) -> Option<u128> {
    let rows = pixels.as_array()?;
    let columns = rows.first()?.as_str()?.len() / 8;
    let left = slot.checked_rem(columns)? * 8;
    let top = slot.checked_div(columns)? * 8;
    let mut bits = 0;
    for row in rows.get(top..top + 8)? {
        for &ink in row.as_str()?.as_bytes().get(left..left + 8)? {
            if !(b'0'..=b'3').contains(&ink) {
                return None;
            }
            bits = (bits << 2) | u128::from(ink - b'0');
        }
    }
    Some(bits)
}

pub(super) fn prepare(root: &Path, output: &Path) -> Result<()> {
    let path = root.join("planning/minnesota/revisions/scenery-v01");
    let mut source = String::from("const DRAWINGS: &[Drawing] = &[\n");
    for file in ["landscapes.json", "landmarks.json"] {
        let file = path.join(file);
        println!("cargo:rerun-if-changed={}", file.display());
        let atlas: Value = serde_json::from_slice(&fs::read(&file)?)?;
        for &(name, parts) in EARLY_SHEETS {
            if name.starts_with("vista-") != file.ends_with("landmarks.json") {
                continue;
            }
            let picture = &atlas["motifs"][name];
            let start = match name {
                "loobit-wake" => Some(0),
                "loobit-skim" => Some(6),
                _ => None,
            };
            source.push_str(&format!("Drawing {{ profile: {start:?}, parts: &[\n"));
            for &(slot, old) in parts {
                let current = glyph(&picture["pixels"], slot)
                    .with_context(|| format!("missing scenery glyph {name} at {slot}"))?;
                ensure!(current != old, "redundant scenery migration {name} {slot}");
                source.push_str(&format!("({old}, {current}),\n"));
            }
            source.push_str("]},\n");
        }
    }
    source.push_str("];\n");
    // One address can mean different merchandise in every local bank.
    // Keep a complete signature for each shelf, lamp and mural section.
    let service = root.join("planning/minnesota/landmarks/service-interiors/art.json");
    println!("cargo:rerun-if-changed={}", service.display());
    let atlas: Value = serde_json::from_slice(&fs::read(&service)?)?;
    source.push_str("const SERVICE: &[([u128; 4], &str)] = &[\n");
    for (name, picture) in atlas["motifs"].as_object().context("service drawings")? {
        // The five fabrics share their weaving. Only the palette changes.
        if name.starts_with("valance") && name != "valance3" {
            continue;
        }
        let mut keys = [0; 4];
        for (slot, key) in keys.iter_mut().enumerate() {
            *key = glyph(&picture["rows"], slot)
                .with_context(|| format!("missing service glyph {name} at {slot}"))?;
        }
        let subject = if name == "valance3" { "valance" } else { name.as_str() };
        source.push_str(&format!("({keys:?}, {subject:?}),\n"));
    }
    source.push_str("];\n");
    fs::write(output.join("scenery_tiles.rs"), source)?;
    Ok(())
}
