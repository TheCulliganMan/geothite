//! Shared color portraits for unmodified Minnesota trainer banks.

use sha2::{Digest, Sha256};

use crate::cast_pixels;

struct Revision {
    id: &'static str,
    hashes: &'static [[u8; 32]],
    color_hash: Option<[u8; 32]>,
    art: &'static [u8],
}

const REVISIONS: &[Revision] = include!(concat!(env!("OUT_DIR"), "/trainer_portraits.rs"));
const WARDROBE_COLORS: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/wardrobe_colors.rs"));

// The first Cast edition included opaque paper under arms and in props,
// and transparent ink on clothing. Match the decoded RGBA, including
// alpha, so an author's own corrections always take priority.
fn original_color(id: &str, hash: &sha2::digest::Output<Sha256>) -> bool {
    let previous_ice = match id {
        "mn_portrait_ice_agent" => Some("e68bf90d5906bb61cb96d23f5afb49796e675056c983a6e2c9958145b0a36e22"),
        "mn_portrait_ice_operative" => Some("cbdb51aba71dfde36a193e022d5e735f897f5ec0940204077cbad7cbc8bf6204"),
        "mn_portrait_ice_enforcer" => Some("85ec58aac29cab1e650ed8caece906fb0f085d095e796a9b71160269c5220db2"),
        _ => None,
    };
    if previous_ice.is_some_and(|expected| format!("{hash:x}") == expected) {
        return true;
    }
    let expected = match id {
        "mn_elite_fern" => "c0439c9d8c7e552d787e595f7e98e31394d6230b7be847e5b80ec698d0abbd62",
        "mn_elite_halden" => "994e10c86d206e04d757e11feae4bec73ed2cde267c2859c2b4183b484cb999b",
        "mn_elite_veil" => "51ea84c1cee9b4c348a75d07a3457014e60b407463d4c22059770689def37a5b",
        "mn_leader_avrin" => "2d844e801907943c195b1c5f384490bac996ecd51c2b193c2d9877743aaf3d06",
        "mn_leader_brannic" => "c5df8c3c3c6f15346d3ad5602a19da748d73760ef11dda3a8aff1f019e677103",
        "mn_leader_orlis" => "0ec064e92f53d9887eb63389446e8e84adc96c14ee2849f814ad05017d4e6aec",
        "mn_leader_sivren" => "f543ccbd8fdc970ebe093ccfc4e202d7992b3c2556a628309af2bff036921349",
        "mn_leader_torven" => "339194dd5a7a83a70c3f3a13fc93e0d623e403c804449d48d1328bdb2ce9266e",
        "mn_leader_varel" => "85fe41c483e87fdd63cb13a31dc4feb345769ad3642307f4403c0dfc6507fa64",
        "mn_portrait_beauty" => "5343c27040019c0eb8edf1f9edeea7cea939336d717bd810ca0cbff6d7796002",
        "mn_portrait_bird_keeper" => {
            "ed8ca935e022a6437fa7113b848393edbb5ee1a3ca4084943638dbc87d9a5dcb"
        }
        "mn_portrait_boarder" => "5d2f7d8da075f419705506d7ebed01934e2624f5d5ddcbb5c0d30a8694c1247a",
        "mn_portrait_bug_catcher" => {
            "d0b02044044782901eb3b22541b8636bf2cddf2d71d6648b8fc3ef0e08166947"
        }
        "mn_portrait_city_cyclist_f" => {
            "36c5815115723d1c5d9fa05aa1163f1cc3d4c2ffe616511247b484ee92b68da8"
        }
        "mn_portrait_city_cyclist_m" => {
            "c5740c7dbef5c0c8c818f401b3f9d1464e2674a490bc67a3ff6e77d7a3d4880d"
        }
        "mn_portrait_cooltrainer_f" => {
            "b7583f611f39b302097859a2f76db364b452ee543aeb9514e4d6216a12e0d370"
        }
        "mn_portrait_cooltrainer_m" => {
            "4f93ddccabe4219b605685fb1ab08d8aec5d538e17a0f82792b069aa2acd7806"
        }
        "mn_portrait_firebreather" => {
            "21ce3437e2d6a6b1d3b81bf7fc80d749717ceab9643ba8da17a69950de1b0d91"
        }
        "mn_portrait_fisher" => "a91a7f7bda11833450786dde47250573ab065f0cb2fe1807bbbc43560fd61b4f",
        "mn_portrait_gentleman" => {
            "3478de2121d1c32046094a8bfebc2f90f56b4f966f6e5d838ef49ec862bb445a"
        }
        "mn_portrait_ice_enforcer" => {
            "6f74a82dc90ef673da30485307f934d7e7f2a9e723d81cf14962ae31a32143d1"
        }
        "mn_portrait_ice_operative" => {
            "09b1624149deb010851b6758b3de72d07683ffcf8aa30dffa3c7abae9542ed01"
        }
        "mn_portrait_juggler" => "5500b81876d5c88f2951ccc084049694d800cc363fc69dab603ec75324d8c750",
        "mn_portrait_lass" => "1fcef405bef1dd3acbd96cc1fe0b983741c3127dfaf5798440f1c5dcca3a301f",
        "mn_portrait_lode" => "a764815ccd2c7cf5c182b339c59aab195c4bd2701a868317930b2fa718223883",
        "mn_portrait_officer" => "54082760acc9ab6445a432674a8b15a7b80f1ef3d3701951104d251acf9f7d5c",
        "mn_portrait_picnicker" => {
            "7e38a4a25ec782292b3a73003ad87655d6e861bf9838dd4d955eb92525c2a6a3"
        }
        "mn_portrait_pokefan_f" => {
            "e21cfa05d2139e6b0ef39c743084088051f5f7764aefb204644667a8d816929e"
        }
        "mn_portrait_pokefan_m" => {
            "fa05445cdf963687659f148b7657e734367a01e9be28ea95de43fc7a7646bbe0"
        }
        "mn_portrait_pokemaniac" => {
            "d4cb32195ea8cb3e6f76cc9ccfbf9ffb57b75d08c362731413a6ce55a30d98f8"
        }
        "mn_portrait_sailor" => "34f9cab21bb8980a00ceda64a6b31ad8f97d72799abd26f82e45bb79aae8fc83",
        "mn_portrait_schoolboy" => {
            "fbcf19d8c6f0acf8c9d6d68244ab1a5d9a7ee7f75d55156f32e6b20b77cdff39"
        }
        "mn_portrait_scientist" => {
            "4d95e056031c3ce2237e675399914fb7565533be68c8fd565113170b154f749d"
        }
        "mn_portrait_super_nerd" => {
            "484bbfda717e0cab89afca830d2c0bdd35077542f136d3811ef00f68edff639a"
        }
        "mn_portrait_teacher" => "bd020b88f018a8dabaa7a14e044c55ea124e8e9463ddedb0cdaf2c9846a17184",
        "mn_portrait_youngster" => {
            "2f00a0d92197614b56a577e598b943c81c4deb06168020f86d4f25e8d598539f"
        }
        "mn_rival_reed" => "106b3a6db4060cda1b5f9951d31fda8911690c9f56b28f2837a4558f251ffc37",
        "mn_timekeeper" => "094429482ec417dba8cf4ee21d5b36417c983f3757c45ed3dd8a8c406ffc6458",
        // Friend's transparent three-ink companion.
        "mn_trail_photographer" => {
            "4b2b470800dada6e6ffc1c04fd4c4d499d2e482b12da095efa3edf7e24a82648"
        }
        _ => return false,
    };
    format!("{hash:x}") == expected
}

// The radio crew was created later, with its own three native four-ink
// portraits. Match each exact old transparent or indexed native source so
// the colour redesign never overwrites a custom portrait or mask.
fn ice_crew_color(id: &str, rgba: &mut [u8], palette: Option<&[[u8; 3]; 4]>) -> Option<bool> {
    let (color, indexed, art): (_, _, &[u8]) = match id {
        "mn_ice_dax" => ("c0d2dc5846a4f99ff4d0c02532eac9e9b5dcdefa4f02aaa9bf3251d1ddb70e71",
            "53f681202a92db8818283e9465a58b1ec3a25d4d25387197931b7dbff270607f",
            include_bytes!("ice_broadcast/crew/redesign/dax.json")),
        "mn_ice_tova" => ("c517f1d8bba31ba813a89645e411408c7a44b484ffe6e92478952e4c5366d24d",
            "1c4643bdc898a62f4f8ed134a7b345b42e15d2d001d97220ad640e8b7666cec8",
            include_bytes!("ice_broadcast/crew/redesign/tova.json")),
        "mn_ice_bell" => ("abdc029d958b581831df315f61baa2d6186df0f2d3e8cadbdc71375a103cb007",
            "f31be5ec66961e8568cd59a5c76ceb49295841b39b2381fd89755335b6b8b807",
            include_bytes!("ice_broadcast/crew/redesign/bell.json")),
        _ => return None,
    };
    let matched = if let Some(palette) = palette {
        let hash = Sha256::new().chain_update(palette.as_flattened()).chain_update(&rgba[..]).finalize();
        format!("{hash:x}") == indexed
    } else {
        let hash = Sha256::digest(&*rgba);
        format!("{hash:x}") == color
    };
    if matched {
        let pixels = cast_pixels::portrait(id, art).expect("validated Team ICE colour portrait");
        rgba.copy_from_slice(pixels.as_flattened());
    }
    Some(matched)
}
/// Refresh an original 56×56 Minnesota trainer portrait in place.
///
/// Pass the filename stem, the decoded RGBA image and the expanded palette
/// for four-ink banks, or `None` for a color companion. Only exact predecessors
/// are replaced. Returns `false` without changing a custom drawing, palette
/// or mask. Professor Tamarack uses [crate::tamarack_art::Sheet].
///
/// # Panics
/// Panics if the bundled replacement fails its identity or pixel-grid checks.
pub fn refresh(stem: &str, rgba: &mut [u8], palette: Option<&[[u8; 3]; 4]>) -> bool {
    if rgba.len() != 56 * 56 * 4 {
        return false;
    }
    if let Some(matched) = ice_crew_color(stem, rgba, palette) {
        return matched;
    }
    if palette.is_none()
        && let Some((_, expected, art)) = WARDROBE_COLORS.iter().find(|(id, _, _)| *id == stem)
    {
        // Older wardrobes collapsed distinct highlights and shadows into
        // identical RGB values. Recover the authored indices from the grid.
        if format!("{:x}", Sha256::digest(&*rgba)) != *expected {
            return false;
        }
        let pixels = cast_pixels::portrait(stem, art.as_bytes()).expect("validated wardrobe");
        rgba.copy_from_slice(pixels.as_flattened());
        return true;
    }
    let id = match stem {
        "mn_city_cyclist_f" => "mn_portrait_city_cyclist_f",
        "mn_city_cyclist_m" => "mn_portrait_city_cyclist_m",
        other => other,
    };
    let Ok(index) = REVISIONS.binary_search_by_key(&id, |revision| revision.id) else {
        return false;
    };
    let revision = &REVISIONS[index];
    let original = if let Some(palette) = palette {
        let hash: [u8; 32] = Sha256::new()
            .chain_update(palette.as_flattened())
            .chain_update(&rgba[..])
            .finalize()
            .into();
        revision.hashes.contains(&hash)
    } else {
        let hash = Sha256::digest(&*rgba);
        revision.color_hash == Some(hash.into()) || original_color(id, &hash)
    };
    if !original {
        return false;
    }
    let pixels = cast_pixels::portrait(id, revision.art).expect("validated trainer portrait");
    rgba.copy_from_slice(pixels.as_flattened());
    true
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use anyhow::{Context, Result};
    use sha2::{Digest, Sha256};

    use super::{REVISIONS, original_color, refresh};
    use crate::{cast_pixels, minnesota_native_npc, minnesota_pokemon_pixel_art};

    #[test]
    fn wardrobe_highlights_are_opaque_and_preserve_custom_masks() -> Result<()> {
        let id = "mn_var_lass_cedar";
        let (_, _, art) = super::WARDROBE_COLORS.iter().find(|(stem, _, _)| *stem == id)
            .context("cedar lass portrait")?;
        let mut pixels = cast_pixels::portrait(id, art.as_bytes())?;
        let at = |x: usize, y: usize| pixels[y * 56 + x];
        assert_eq!(at(0, 0), [0; 4]);
        assert_eq!(at(15, 45), [0xbf, 0xe7, 0xde, 255]);
        assert_ne!(at(15, 45), at(16, 45));
        assert!(!refresh(id, pixels.as_flattened_mut(), None));
        pixels[0] = [255; 4];
        assert!(!refresh(id, pixels.as_flattened_mut(), None));
        assert_eq!(pixels[0], [255; 4]);
        Ok(())
    }

    #[test]
    fn ice_radio_crew_refreshes_exact_predecessors_but_not_custom_masks() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ice_broadcast/crew");
        for name in ["dax", "tova", "bell"] {
            let id = format!("mn_ice_{name}");
            let old = root.join(format!("{name}.json"));
            let current = root.join(format!("redesign/{name}.json"));
            let expected = cast_pixels::portrait(&id, &fs::read(current)?)?.into_flattened();
            let source = fs::read_to_string(&old)?;
            let files = minnesota_native_npc::compile_with_alpha(&source)?;
            let key = format!("gfx/trainers/{id}.color.png");
            let mut rgba = image::load_from_memory(&files[&key])?.into_rgba8().into_raw();
            let mut custom = rgba.clone();
            custom[3] = 255;
            assert!(!refresh(&id, &mut custom, None), "{id} custom mask replaced");
            assert!(refresh(&id, &mut rgba, None), "{id} known transparent source");
            assert_eq!(rgba, expected);
            assert!(!refresh(&id, &mut rgba, None), "{id} already current");
            check_revision(&old, &id, &expected)?;
        }
        Ok(())
    }
    #[test]
    fn six_ice_slip_portraits_have_distinct_comic_poses_and_intact_bodies() -> Result<()> {
        let crew = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ice_broadcast/crew/redesign");
        let mut silhouettes = std::collections::BTreeSet::new();
        for (id, crew_file, eye, prop) in [
            ("mn_portrait_ice_agent", None, [15, 19], None),
            ("mn_portrait_ice_operative", None, [14, 27], None),
            ("mn_portrait_ice_enforcer", None, [14, 23], None),
            ("mn_ice_dax", Some("dax.json"), [14, 11], Some([4, 35, 11, 42])),
            ("mn_ice_tova", Some("tova.json"), [16, 12], Some([37, 2, 46, 13])),
            ("mn_ice_bell", Some("bell.json"), [13, 26], None),
        ] {
            let rgba = if let Some(file) = crew_file {
                cast_pixels::portrait(id, &fs::read(crew.join(file))?)?
            } else {
                let art = REVISIONS.iter().find(|r| r.id == id).context("ICE revision")?.art;
                cast_pixels::portrait(id, art)?
            };
            assert_eq!(rgba.len(), 56 * 56);
            assert!(rgba.iter().all(|p| p[3] == 0 || p[3] == 255));
            let mask: Vec<bool> = rgba.iter().map(|p| p[3] == 255).collect();
            let occupied = mask.iter().filter(|&&p| p).count();
            assert!((900..=1400).contains(&occupied), "{id} full comedic body area");
            assert!(silhouettes.insert(mask.clone()), "{id} repeated silhouette");
            let mut seen = vec![false; mask.len()];
            let mut components = Vec::new();
            for first in 0..mask.len() {
                if !mask[first] || seen[first] { continue; }
                let mut pending = vec![first];
                seen[first] = true;
                let mut component = Vec::new();
                while let Some(i) = pending.pop() {
                    component.push(i);
                    let (x, y) = (i % 56, i / 56);
                    for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                        if nx < 56 && ny < 56 {
                            let n = ny * 56 + nx;
                            if mask[n] && !seen[n] { seen[n] = true; pending.push(n); }
                        }
                    }
                }
                components.push(component);
            }
            components.sort_by_key(|c| std::cmp::Reverse(c.len()));
            assert!(components[0].len() >= 1000, "{id} disconnected figure");
            assert!(components[0].len() * 100 >= occupied * 93, "{id} fragmented body");
            // Detached panic marks are intentional. Only Dax's dropped capture
            // orb and Tova's airborne radio may be larger separate components.
            let mut props = 0;
            for c in &components[1..] {
                if c.len() <= 12 { continue; }
                let [left, top, right, bottom] = prop.context("unexpected detached ICE object")?;
                assert!((40..=65).contains(&c.len()), "{id} prop size");
                assert!(c.iter().all(|i| {let (x,y)=(i % 56,i / 56); x>=left && x<=right && y>=top && y<=bottom}), "{id} prop boundary");
                props += 1;
            }
            assert_eq!(props, if prop.is_some() { 1 } else { 0 }, "{id} prop count");
            assert_eq!(rgba[eye[1] * 56 + eye[0]], [255, 240, 210, 255], "{id} wide comic eye");
            let [left, top, width, height] = crate::trainer_talking::focus(id).context("ICE talking focal area")?;
            assert!(eye[0] >= left && eye[0] < left + width && eye[1] >= top && eye[1] < top + height, "{id} face crop misses eye");
        }
        assert_eq!(silhouettes.len(), 6);
        Ok(())
    }

    #[test]
    fn costume_whites_and_enclosed_spaces_have_distinct_alpha() -> Result<()> {
        for (name, x, y, alpha) in [
            ("bird_keeper", 40, 44, 0),
            ("bird_keeper", 41, 45, 255),
            ("bug_catcher", 36, 7, 0),
            ("officer", 44, 36, 0),
            ("picnicker", 29, 30, 0),
            ("city_cyclist_f", 27, 19, 255),
            ("city_cyclist_f", 40, 42, 0),
            ("firebreather", 30, 29, 255),
            ("pokefan_m", 29, 23, 255),
            ("juggler", 18, 22, 255),
        ] {
            let id = format!("mn_portrait_{name}");
            let revision = REVISIONS
                .iter()
                .find(|r| r.id == id)
                .context("trainer portrait")?;
            let rgba = cast_pixels::portrait(&id, revision.art)?;
            assert_eq!(rgba[y * 56 + x][3], alpha, "{id} ({x}, {y})");
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the original CRYSTAL_CAST_PACK"]
    fn released_cast_preserves_alpha_repairs_and_uses_current_portraits() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_CAST_PACK").context("original Cast pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let mut corrected = 0;
        let mut opened = 0;
        let mut restored = 0;
        let cast = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../planning/minnesota/npcs/northstar-v02/portraits");
        for revision in REVISIONS {
            let id = revision.id;
            if id == "mn_trail_photographer" {
                continue;
            }
            let key = format!("gfx/trainers/{id}.color.png");
            let bytes = pack.runtime_files().get(&key).context(key)?;
            let mut image = image::load_from_memory(bytes)?.into_rgba8();
            let original = image.clone();
            image.get_pixel_mut(0, 0)[3] = 255;
            assert!(!refresh(id, &mut image, None), "{id} custom mask");
            image.get_pixel_mut(0, 0)[3] = 0;
            refresh(id, &mut image, None);
            let expected = cast_pixels::portrait(id, revision.art)?;
            assert_eq!(image.as_raw().as_slice(), expected.as_flattened(), "{id}");
            assert!(!refresh(id, &mut image, None), "{id} already current");
            // Check Cast's historical alpha-only edits independently of
            // subsequent full redraws, including the ones with new outlines.
            let repaired = cast_pixels::portrait(id, &fs::read(cast.join(format!("{id}.json")))?)?;
            let changed = original.as_raw().as_slice() != repaired.as_flattened();
            assert_eq!(
                original_color(id, &Sha256::digest(original.as_raw())),
                changed,
                "{id}"
            );
            corrected += usize::from(changed);
            for (old, new) in original.as_raw().as_chunks::<4>().0.iter().zip(&repaired) {
                if old == new {
                    continue;
                }
                let ink = match (old[3], new[3]) {
                    (255, 0) => {
                        opened += 1;
                        old
                    }
                    (0, 255) => {
                        restored += 1;
                        new
                    }
                    _ => anyhow::bail!("{id} changed visible color"),
                };
                assert!(ink[..3].iter().all(|c| *c >= 225), "{id} changed dark ink");
            }
        }
        assert_eq!((corrected, opened, restored), (37, 259, 107));
        Ok(())
    }

    #[test]
    fn stock_color_portraits_upgrade_once_and_keep_custom_pixels() -> Result<()> {
        let npcs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota/npcs");
        for id in [
            "mn_trail_photographer",
            "mn_rival_reed",
            "mn_portrait_champion",
            "mn_leader_varel",
            "mn_leader_norek",
            "mn_leader_orlis",
            "mn_elite_flint",
            "mn_portrait_bug_catcher",
            "mn_portrait_camper",
            "mn_portrait_cooltrainer_m",
            "mn_portrait_ice_enforcer",
            "mn_portrait_fisher",
            "mn_portrait_juggler",
            "mn_portrait_picnicker",
            "mn_portrait_schoolboy",
            "mn_portrait_swimmer_f",
        ] {
            let mut rgba = if id == "mn_trail_photographer" {
                let source = fs::read_to_string(npcs.join(
                    "regional-trainers-v01/field-repairs/11-trail-photographer/native-pixels-v2.json",
                ))?;
                let files = minnesota_native_npc::compile_with_alpha(&source)?;
                image::load_from_memory(&files[&format!("gfx/trainers/{id}.color.png")])?
                    .into_rgba8()
                    .into_raw()
            } else {
                let old = npcs.join(format!("northstar-v02/portraits/{id}.json"));
                cast_pixels::portrait(id, &fs::read(old)?)?.into_flattened()
            };
            let source = npcs.join(format!("northstar-v03/portraits/{id}.json"));
            let expected = cast_pixels::portrait(id, &fs::read(source)?)?;
            let visible = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .position(|p| p[3] == 255)
                .context("visible trainer")?;
            for index in [3, visible * 4] {
                let mut custom = rgba.clone();
                custom[index] ^= 1;
                assert!(!refresh(id, &mut custom, None), "{id} custom art");
                custom[index] ^= 1;
                assert_eq!(custom, rgba, "{id} changed custom pixels");
            }
            assert!(refresh(id, &mut rgba, None), "{id} stock art");
            assert_eq!(rgba, expected.as_flattened(), "{id} replacement");
            assert!(!refresh(id, &mut rgba, None), "{id} already current");
        }
        Ok(())
    }

    #[test]
    fn three_major_faces_keep_native_silhouette_and_dark_pupils() -> Result<()> {
        let npcs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota/npcs");
        for (id, y, pupils) in [
            ("mn_elite_flint", 9, [27, 31]),
            ("mn_leader_orlis", 7, [26, 30]),
            ("mn_leader_norek", 10, [25, 30]),
        ] {
            let original = cast_pixels::portrait(id, &fs::read(npcs.join(format!("northstar-v02/portraits/{id}.json")))?)?;
            let revised = cast_pixels::portrait(id, &fs::read(npcs.join(format!("northstar-v03/portraits/{id}.json")))?)?;
            assert_ne!(original, revised);
            assert!(original.iter().zip(&revised).all(|(a,b)| a[3] == b[3]), "{id} silhouette");
            assert_eq!(&original[18 * 56..], &revised[18 * 56..], "{id} body");
            for x in pupils {
                assert_eq!(revised[y * 56 + x], [19,14,43,255], "{id} pupil");
            }
        }
        Ok(())
    }

    fn check_revision(source: &Path, stem: &str, expected: &[u8]) -> Result<()> {
        let art = fs::read_to_string(source)?;
        let files = minnesota_native_npc::compile(&art, None)?;
        let prefix = format!("gfx/trainers/{stem}");
        let bytes = &files[&format!("{prefix}.gbcpal")];
        let words = std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
        let palette: [[u8; 3]; 4] = minnesota_pokemon_pixel_art::colored(&[0, 1, 2, 3], words)
            .try_into()
            .expect("four inks");
        let mut rgba = image::load_from_memory(&files[&format!("{prefix}.png")])?.into_rgba8();
        let mut recolored = palette;
        recolored[1][0] ^= 1;
        assert!(
            !refresh(stem, &mut rgba, Some(&recolored)),
            "{stem} palette edit"
        );
        rgba.get_pixel_mut(0, 0)[3] = 0;
        assert!(
            !refresh(stem, &mut rgba, Some(&palette)),
            "{stem} explicit mask"
        );
        rgba.get_pixel_mut(0, 0)[3] = 255;
        assert!(refresh(stem, &mut rgba, Some(&palette)), "{stem} original");
        assert_eq!(rgba.as_raw().as_slice(), expected, "{stem} color art");
        Ok(())
    }

    #[test]
    fn indexed_cast_and_original_cyclists_match_only_their_own_color_portraits() -> Result<()> {
        let npcs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota/npcs");
        assert_eq!(REVISIONS.len(), 51);
        for revision in REVISIONS {
            let id = revision.id;
            let expected = cast_pixels::portrait(id, revision.art)?;
            if id == "mn_trail_photographer" {
                let source = npcs.join(
                    "regional-trainers-v01/field-repairs/11-trail-photographer/native-pixels-v2.json",
                );
                check_revision(&source, id, expected.as_flattened())?;
                continue;
            }
            let indexed = npcs.join(format!("northstar-v01/cast/{id}.json"));
            check_revision(&indexed, id, expected.as_flattened())?;
            let (old_id, original) = match id {
                "mn_portrait_city_cyclist_m" => {
                    ("mn_city_cyclist_m", "01-commuter/native-pixels-v2.json")
                }
                "mn_portrait_city_cyclist_f" => {
                    ("mn_city_cyclist_f", "02-city-rider/native-pixels-v1.json")
                }
                _ => continue,
            };
            let path = npcs.join("city-cyclists-v01").join(original);
            check_revision(&path, old_id, expected.as_flattened())?;
        }
        Ok(())
    }
}
