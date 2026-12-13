use super::{Designer, Edit, GameButton, PlayerAppearance};

#[test]
fn player_creator_previews_live_sprites() {
    use super::super::Direction;
    use image::{RgbaImage, imageops};

    // Check each section, the outfit picker and all three uncommitted looks
    // directly against the sprites used in the field and in battle.
    let mut sheet = RgbaImage::new(480, 432);
    for (i, row) in [0, 3, 5, 12, 17, 0, 0, 0, 0].into_iter().enumerate() {
        let female = i % 2 == 1;
        let mut draft = Designer::for_base(female);
        for _ in 0..row {
            draft.input(GameButton::Down, true);
        }
        if i == 5 {
            for key in [GameButton::Start, GameButton::Down, GameButton::Right] {
                draft.input(key, true);
            }
            assert_ne!(draft.preview(), draft.appearance);
        } else if i >= 6 {
            for key in [GameButton::Start, GameButton::Up, GameButton::Up] {
                draft.input(key, true);
            }
            for _ in 6..i {
                draft.input(GameButton::Right, true);
            }
            assert_eq!(draft.preview(), PlayerAppearance::preset(i - 6));
        }
        let look = draft.preview();
        let base = if female { "GIRL" } else { "BOY" };
        let lcd = draft.render(Some(base)).expect("creator preview");
        let check = |x: usize, y: usize, width: usize, rgba: &[u8]| {
            for (index, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
                if pixel[3] != 0 {
                    let start = ((y + index / width) * 160 + x + index % width) * 4;
                    assert_eq!(&lcd[start..start + 4], pixel, "frame {i}, pixel {index}");
                }
            }
        };
        if draft.page(Some(base)).0 == 1 {
            let front = RgbaImage::from_raw(48, 56, look.portrait().to_vec()).expect("portrait");
            let left = look.portrait_face_x() as u32 - 13;
            let face = imageops::crop_imm(&front, left, 0, 27, 27).to_image();
            let zoom = imageops::resize(&face, 54, 54, imageops::FilterType::Nearest);
            check(5, 21, 54, zoom.as_raw());
        } else {
            check(8, 19, 48, &look.portrait());
        }
        check(8, 77, 48, &look.back_portrait());
        check(66, 107, 16, &look.sprite(Direction::Down, false));
        check(84, 107, 16, &look.sprite(Direction::Right, true));
        check(102, 107, 16, &look.sprite(Direction::Up, false));
        check(120, 107, 16, &look.bike_sprite(Direction::Right, true));
        check(138, 107, 16, &look.canoe_sprite(Direction::Left, false));
        let frame = RgbaImage::from_raw(160, 144, lcd).expect("LCD dimensions");
        imageops::replace(
            &mut sheet,
            &frame,
            (i % 3) as i64 * 160,
            (i / 3) as i64 * 144,
        );
    }
    if let Some(directory) = std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_DIR") {
        std::fs::create_dir_all(&directory).expect("review directory");
        sheet
            .save(std::path::PathBuf::from(directory).join("player-creator.png"))
            .expect("editor review image");
    }
}

#[test]
fn named_looks_are_editable_and_preserve_the_original_draft_until_chosen() {
    use super::studio::Panel;
    use GameButton::{A, B, Down, Left, Right, Start, Up};

    for creating in [false, true] {
        let mut draft = Designer::for_base(true);
        let original = draft.original;
        if creating {
            draft.input(Down, true);
        }
        for key in [Right, Start, Up, Up] {
            draft.input(key, creating);
        }
        let before = draft.appearance;
        for (i, name) in PlayerAppearance::PRESETS.iter().enumerate() {
            let look = PlayerAppearance::preset(i);
            assert_eq!(draft.preview(), look);
            assert_eq!(draft.appearance, before);
            assert!(draft.lines(None).contains(&format!("> LOOK < {name} >")));
            assert_eq!(
                draft.display_code().replace(' ', ""),
                super::code::encode(look)
            );
            draft.input(Right, creating);
        }
        assert_eq!(draft.preview(), PlayerAppearance::preset(0));
        draft.input(Left, creating);
        assert_eq!(draft.preview(), PlayerAppearance::preset(2));
        draft.input(B, creating);
        assert_eq!(draft.panel, Panel::Look);
        assert_eq!(draft.preview(), before);
        for key in [Start, Up, Up, A] {
            draft.input(key, creating);
        }
        assert_eq!(draft.panel, Panel::Look);
        assert_eq!(draft.appearance, PlayerAppearance::preset(2));
        assert_eq!(draft.original, original);
        for key in [Start, Down, Down, Down, A] {
            draft.input(key, creating);
        }
        assert_eq!(draft.appearance, before);
        for key in [Start, Up, Up, Right, Right, A, Right] {
            draft.input(key, creating);
        }
        let mut edited = PlayerAppearance::preset(1);
        edited.cycle(0, 1);
        assert_eq!(draft.appearance, edited);
        assert_eq!(draft.input(A, creating), Edit::Apply);
    }
}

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
            if matches!(i, 0 | 2 | 4 | 5 | 7 | 14 | 15) {
                let x = 68 + 9 * usize::from(draft.appearance.value(i));
                let offset = (96 * 160 + x) * 4;
                assert_eq!(&pixels[offset..offset + 3], &draft.appearance.swatch(i));
            }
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
    let edited = draft;
    assert_eq!(draft.input(GameButton::B, true), Edit::Preview);
    draft.render(Some("GIRL")).expect("reset prompt");
    assert_eq!(draft.input(GameButton::B, true), Edit::Preview);
    assert_eq!(draft, edited);
    draft.input(GameButton::B, true);
    assert_eq!(draft.input(GameButton::A, true), Edit::Reset);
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
