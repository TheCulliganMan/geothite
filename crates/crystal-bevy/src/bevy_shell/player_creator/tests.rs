use super::{Designer, Edit, GameButton, PlayerAppearance};

#[test]
fn player_creator_exercises_every_option_and_renders_matching_choices() {
    let mut draft = Designer::default();
    let original = draft;
    assert_eq!(draft.input(GameButton::Right, true), Edit::ChangeBase(1));
    let mut remaining = vec![true; PlayerAppearance::CHOICES.len()];
    for i in super::studio::ORDER {
        assert!(remaining[i]);
        remaining[i] = false;
        draft.input(GameButton::Down, true);
        for choice in PlayerAppearance::CHOICES[i] {
            assert_eq!(draft.appearance.choice(i), *choice);
            assert!(draft.appearance.is_valid());
            let lines = draft.lines(Some("GIRL"));
            let selected = lines
                .iter()
                .find(|line| line.starts_with("> "))
                .expect("focused row");
            assert_eq!(
                selected,
                &format!("> {}  {choice}", PlayerAppearance::LABELS[i])
            );
            let pixels = draft.render(Some("GIRL")).expect("creator frame");
            assert_eq!(pixels.len(), 160 * 144 * 4);
            assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
            draft.input(GameButton::Right, true);
            assert_ne!(*choice, draft.appearance.choice(i));
            assert_ne!(pixels, draft.render(Some("GIRL")).expect("updated frame"));
        }
        assert_eq!(draft.appearance, original.appearance);
    }
    assert!(!remaining.contains(&true));
    draft.input(GameButton::Down, true);
    assert_eq!(draft.row, 0);
    draft.input(GameButton::Up, true);
    draft.input(GameButton::Left, true);
    assert_eq!(draft.appearance.choice(17), "NONE");
    draft.input(GameButton::Select, true);
    assert_ne!(draft.appearance, original.appearance);
    assert_eq!(draft.input(GameButton::B, true), Edit::Reset);
    assert_eq!(draft.appearance, original.appearance);
    assert_eq!(draft.input(GameButton::B, false), Edit::Cancel);
    assert_eq!(draft.input(GameButton::A, true), Edit::Apply);
}

#[test]
fn outfits_keep_identity_and_support_cancel_and_undo() {
    use super::studio::{Panel, SETS};
    use GameButton::*;
    let mut draft = Designer::default();
    for key in [Right, Down, Right, Start, Down] {
        draft.input(key, false);
    }
    let before = draft.appearance;
    for _ in &SETS {
        draft.input(Right, false);
        let next = draft.preview();
        assert_eq!(next.skin, before.skin);
        assert_eq!(next.hair_style, before.hair_style);
        assert!(next.is_valid());
        assert_eq!(draft.appearance, before);
        draft.render(None).expect("outfit preview");
    }
    draft.input(Right, false);
    draft.input(B, false);
    assert_eq!(draft.appearance, before);
    for key in [Start, Down, A] {
        draft.input(key, false);
    }
    assert_eq!(draft.panel, Panel::Look);
    assert_ne!(draft.appearance, before);
    for key in [Start, Down, Down, Down, A] {
        draft.input(key, false);
    }
    assert_eq!(draft.appearance, before);
}

#[test]
fn invalid_codes_are_recoverable_without_losing_an_edit() {
    use super::studio::Panel;
    use GameButton::*;
    let mut draft = Designer::default();
    for key in [Right, Start, A] {
        draft.input(key, false);
    }
    let before = draft.appearance;
    for _ in 0..11 {
        draft.input(A, false);
    }
    draft.input(Right, false);
    draft.input(A, false);
    assert_eq!(draft.panel, Panel::Code);
    draft.render(None).expect("code error");
    assert!(draft.lines(None).contains(&"INVALID CODE".to_string()));
    draft.input(B, false);
    assert_eq!(draft.length, 11);
    draft.input(Start, false);
    draft.input(B, false);
    assert_eq!(draft.appearance, before);
}

#[test]
fn player_creator_refreshes_both_portraits_and_cached_battle_silhouette() {
    use super::super::{Assets, Image, IntroArtKey, RenderedTilesetArt};
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let mut design = PlayerAppearance::default();
    let mut prior = None;
    for _ in 0..2 {
        let front = super::portrait_id(&mut art, &mut images, Some(design), false, false);
        let back = super::portrait_id(&mut art, &mut images, Some(design), false, true);
        let key = |id: &str| IntroArtKey {
            asset_id: id.into(),
        };
        let frame = &art.intro_cache[&key(front)];
        assert_ne!(prior, Some(frame.handle.id()));
        prior = Some(frame.handle.id());
        let pixels = |id| {
            images
                .get(&art.intro_cache[&key(id)].handle)
                .expect("image")
                .data
                .as_deref()
                .expect("pixels")
        };
        assert_eq!(pixels(front), design.portrait().as_slice());
        assert_eq!(pixels(back), design.back_portrait().as_slice());
        let slide = key(&format!("battle-sliding:{back}"));
        assert!(!art.intro_cache.contains_key(&slide));
        art.intro_cache.insert(slide, frame.clone());
        design.cycle(3, 1);
    }
}

#[test]
fn changing_bases_previews_each_field_lead_and_preserves_personal_edits() {
    let mut draft = Designer::for_base(false);
    let male = draft.appearance;
    draft.rebase(true);
    assert_eq!(draft.appearance.headwear, 2);
    assert_eq!(draft.appearance.hair_style, 4);
    assert_ne!(draft.appearance.portrait(), male.portrait());
    draft.rebase(false);
    assert_eq!(draft.appearance, male);
    draft.input(GameButton::Down, true);
    draft.input(GameButton::Right, true);
    let edited = draft.appearance;
    draft.rebase(true);
    assert_eq!(draft.appearance, edited);
}
