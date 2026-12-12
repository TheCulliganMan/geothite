//! Apply the verified Harbor score and voices to the two Mothlight Wilds editions.

use anyhow::{Context, Result, ensure};

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, ModpackAudioManifest, northstar_journey_revision,
};

const WILDS: [(&str, &str); 2] = [
    (
        "6f139f064f0190fd22806968cb7da3416ba95a27aac9718e998f6c95b202cabb",
        "2ae10109b934dde995501bce66548e1f3ea9ebebbf19532af2e9701b1c1946de",
    ),
    (
        "09236466a7e9920c689b4d120f98560ecfe5e5089db3e00330311c27e429e20c",
        "a4ddb25252ca98d6e191204d442dc7e7dbe824530cfce6b126db58d9edf438f3",
    ),
];
const HARBOR_CONTENT: &str = "4742f397b16a299a695629520282054e3974039fe2963e9859fde210f27e220e";

/// Build separate standard and hosted editions with their parents' checkpoint policy.
/// The score archive was authored on a different branch. Import only its Minnesota
/// music, cry programs, voice parameters, title cue and map music assignments.
///
/// # Errors
/// Rejects the wrong archives, missing cues, invalid packs or changed hosted overlays.
pub fn build_northstar_harbor_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
    score: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    ensure!(
        score.pack_content_hash()? == HARBOR_CONTENT,
        "expected Harbor V11"
    );
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        WILDS,
        17,
        "northstar-harbor-v1",
        |pack| install(pack, score.pack()),
    )
}

fn install(pack: &mut CompiledGamePack, score: &CompiledGamePack) -> Result<()> {
    let source = score.data();
    let game = &mut pack.data;
    let members = source.minnesota_dex_numbers();
    ensure!(
        members.len() == 225 && members == game.minnesota_dex_numbers(),
        "regional roster changed"
    );
    // Some active species still borrow a classic cry in Wilds. Add their
    // own voices without replacing those shared programs or retired voices.
    for species in members.into_keys() {
        let voice = source
            .pokemon_cries
            .get(species)
            .filter(|v| v.cry.starts_with("CRY_MN_"))
            .with_context(|| format!("missing regional cry for {species}"))?;
        let program = source
            .audio
            .iter()
            .find(|a| a.id == voice.cry)
            .with_context(|| format!("missing audio for {species}"))?;
        if let Some(previous) = game.audio.iter_mut().find(|a| a.id == voice.cry) {
            previous.clone_from(program);
        } else {
            game.audio.push(program.clone());
        }
        game.pokemon_cries
            .get_mut(species)
            .with_context(|| format!("missing species {species}"))?
            .clone_from(voice);
    }
    game.audio.extend(
        source
            .audio
            .iter()
            .filter(|a| a.id.starts_with("MUSIC_MN_"))
            .cloned(),
    );
    game.runtime_title_screen
        .title_music
        .clone_from(&source.runtime_title_screen.title_music);
    for (name, map) in &mut game.maps {
        if !name.starts_with("Mn") {
            continue;
        }
        let cue = source
            .map_music(name)?
            .filter(|id| id.starts_with("MUSIC_MN_"))
            .with_context(|| format!("missing Harbor theme for {name}"))?;
        map.attributes.music = Some(cue.to_owned());
        if let Some(attributes) = game.map_attributes.get_mut(name) {
            attributes.music.clone_from(&map.attributes.music);
        }
    }
    pack.audio_manifest = ModpackAudioManifest::from_assets(&game.audio, &pack.compiled_audio)?;
    Ok(())
}
