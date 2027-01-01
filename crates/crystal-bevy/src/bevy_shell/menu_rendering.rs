const TITLE_MAIN_MENU_TIME_BOX_X: usize = 0;
const TITLE_MAIN_MENU_TIME_BOX_Y: usize = 14;
const TITLE_MAIN_MENU_TIME_BOX_WIDTH: usize = 20;
const TITLE_MAIN_MENU_TIME_BOX_HEIGHT: usize = 4;
const TITLE_MAIN_MENU_DAY_STRINGS: [&str; 7] =
    ["SUN", "MON", "TUES", "WEDNES", "THURS", "FRI", "SATUR"];
const BOOT_UI_WHITE: [u8; 4] = [255, 255, 255, 255];

const PACK_SCREEN_WIDTH_TILES: usize = 20;
const PACK_SCREEN_HEIGHT_TILES: usize = 18;
const PACK_BACKGROUND_TILE: u8 = 0x24;
const PACK_TOP_BAR_FIRST_TILE: u8 = 0x28;
const PACK_ICON_FIRST_TILE: u8 = 0x50;
const PACK_ICON_TILES_PER_POCKET: usize = 15;

fn load_visible_field_pack_frame(
    snapshot: &RuntimeShellSnapshot,
    runtime_shell: &BevyRuntimeShell,
    pocket: &FieldPackPocket,
    items: &[(String, u16)],
    selected: usize,
    list_start: usize,
    description: &str,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let assets = runtime_shell.asset_root.runtime_assets();
    let root = assets.join("gfx/pack");
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode Pack font PNG")?
        .to_rgba8();
    let frame = crate::open_runtime_image(assets.join(format!(
        "gfx/frames/{}.png",
        textbox_frame_id(snapshot.trainer.options.frame)
    )))
    .context("decode Pack textbox frame PNG")?
    .to_rgba8();
    let menu_tiles = crate::read_runtime_asset(root.join("pack_menu.2bpp"))
        .context("read canonical Pack menu tiles")?;
    let up_arrow = crate::read_runtime_asset(assets.join("gfx/font/up_arrow.2bpp"))
        .context("read canonical Pack scroll-up glyph")?;
    let female = snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE;
    let icon_tiles =
        crate::read_runtime_asset(root.join(if female { "pack_f.2bpp" } else { "pack.2bpp" }))
            .context("read canonical Pack icon tiles")?;
    let palette_source = crate::read_runtime_asset_to_string(root.join(if female {
        "pack_f.pal"
    } else {
        "pack.pal"
    }))
    .context("read canonical Pack palettes")?;
    let palettes = parse_palette_file(&palette_source, None)?;
    anyhow::ensure!(
        palettes.len() >= 6,
        "Pack palette must contain six palettes"
    );
    anyhow::ensure!(
        menu_tiles.len() == 80 * 16,
        "Pack menu art must contain 80 tiles"
    );
    anyhow::ensure!(
        icon_tiles.len() == 60 * 16,
        "Pack icon art must contain four 15-tile pockets"
    );
    let label_map = crate::read_runtime_asset(root.join("pack_menu.tilemap"))
        .context("read canonical Pack pocket-label tilemap")?;
    anyhow::ensure!(
        label_map.len() == 60,
        "Pack pocket-label tilemap must contain 60 bytes"
    );

    let pocket_index = match pocket {
        FieldPackPocket::TmHm => 3,
        FieldPackPocket::Items => 0,
        FieldPackPocket::KeyItems => 2,
        FieldPackPocket::Balls => 1,
        FieldPackPocket::Custom(pocket_id) => {
            anyhow::bail!("custom Pack pocket {pocket_id} has no canonical ASM pocket art")
        }
    };
    let icon_chunk = [1_usize, 3, 0, 2][pocket_index];
    let mut tilemap =
        vec![NAME_ENTRY_SPACE_TILE; PACK_SCREEN_WIDTH_TILES * PACK_SCREEN_HEIGHT_TILES];
    let mut attrmap = vec![0_u8; tilemap.len()];
    for y in 1..12 {
        for x in 0..PACK_SCREEN_WIDTH_TILES {
            tilemap[y * PACK_SCREEN_WIDTH_TILES + x] = PACK_BACKGROUND_TILE;
        }
    }
    for y in 1..12 {
        for x in 5..PACK_SCREEN_WIDTH_TILES {
            tilemap[y * PACK_SCREEN_WIDTH_TILES + x] = NAME_ENTRY_SPACE_TILE;
        }
    }
    for x in 0..PACK_SCREEN_WIDTH_TILES {
        tilemap[x] = PACK_TOP_BAR_FIRST_TILE + x as u8;
        attrmap[x] = if x < 10 { 1 } else { 2 };
    }
    let label_offset = pocket_index * 15;
    for y in 0..3 {
        for x in 0..5 {
            tilemap[(7 + y) * 20 + x] = label_map[label_offset + y * 5 + x];
            attrmap[(7 + y) * 20 + x] = 4;
        }
    }
    for y in 0..3 {
        for x in 0..5 {
            tilemap[(3 + y) * 20 + x] = PACK_ICON_FIRST_TILE + (y * 5 + x) as u8;
            attrmap[(3 + y) * 20 + x] = 5;
        }
    }
    for y in 2..11 {
        attrmap[y * 20 + 7] = 3;
    }

    let mut write = |x: usize, y: usize, text: &str| -> Result<()> {
        for (offset, token) in tokenize_name_entry_string(text).into_iter().enumerate() {
            if x + offset >= 20 || y >= 18 {
                break;
            }
            tilemap[y * 20 + x + offset] = name_entry_token_tile(&token)
                .with_context(|| format!("unsupported Pack glyph {token:?}"))?;
        }
        Ok(())
    };
    for visible_index in 0..5 {
        let index = list_start + visible_index;
        if index > items.len() {
            break;
        }
        let row = 2 + visible_index * 2;
        write(
            7,
            row,
            if index != selected {
                " "
            } else if runtime_shell.pc_notice.is_some()
                || runtime_shell.field_pack_action_cursor.is_some()
            {
                "▷"
            } else {
                "▶"
            },
        )?;
        if let Some((item_id, quantity)) = items.get(index) {
            let item = snapshot
                .items
                .iter()
                .find(|item| item.item_id == *item_id)
                .with_context(|| {
                    format!("Pack item {item_id} is missing from the source catalog")
                })?;
            if matches!(pocket, FieldPackPocket::TmHm) {
                let number = item.tmhm_index.context("TM/HM has no source number")?;
                let label = if number > 50 {
                    format!("H{}", number - 50)
                } else {
                    format!("{number:02}")
                };
                write(5, row, &label)?;
                let move_id = item.tmhm_move.as_ref().context("TM/HM has no move")?;
                let move_data = snapshot
                    .moves
                    .iter()
                    .find(|entry| entry.move_id == *move_id)
                    .context("TM/HM move is missing from the source catalog")?;
                write(8, row, &move_data.name)?;
            } else {
                write(8, row, &normalize_boot_text(&item.name))?;
            }
            if !matches!(pocket, FieldPackPocket::KeyItems)
                && !item
                    .property
                    .split('|')
                    .any(|flag| flag.trim() == "CANT_TOSS")
            {
                write(17, row + 1, &format!("×{:2}", quantity))?;
            }
        } else {
            write(8, row, "CANCEL")?;
        }
    }
    // Pack pocket headers leave SCROLLINGMENU_DISPLAY_ARROWS clear.

    let northstar = keepsakes_enabled(snapshot);
    let width = 20 * SOURCE_TILE_SIZE;
    let height = 18 * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for (index, tile_id) in tilemap.iter().copied().enumerate() {
        let x = index % 20;
        let y = index / 20;
        let mut palette = *palettes
            .get(usize::from(attrmap[index]))
            .context("Pack LCD attribute selects a missing source palette")?;
        if northstar && x >= 5 && (2..12).contains(&y) {
            let row = list_start + (y - 2) / 2;
            palette[0] = northstar_menu::pack_row(row, selected, items.len());
        }
        let palette = &palette;
        if tile_id == NAME_ENTRY_SPACE_TILE {
            fill_native_tile(&mut data, x, y, palette[0]);
        } else if tile_id >= 0x80 {
            draw_paletted_png_tile(&font, usize::from(tile_id - 0x80), palette, x, y, &mut data)?;
        } else if tile_id == 0x61 {
            draw_paletted_2bpp_tile(&up_arrow, 0, palette, x, y, &mut data)?;
        } else if (PACK_ICON_FIRST_TILE..PACK_ICON_FIRST_TILE + 15).contains(&tile_id) {
            let icon_index = icon_chunk * PACK_ICON_TILES_PER_POCKET
                + usize::from(tile_id - PACK_ICON_FIRST_TILE);
            draw_paletted_2bpp_tile(&icon_tiles, icon_index, palette, x, y, &mut data)?;
        } else {
            draw_paletted_2bpp_tile(&menu_tiles, usize::from(tile_id), palette, x, y, &mut data)?;
        }
    }
    if northstar {
        northstar_menu::pack_header(&mut data, pocket_index, list_start, items.len());
    }
    if matches!(pocket, FieldPackPocket::Balls) {
        // The two tile columns before the arrow are free in the Balls pocket.
        for (row, (ball, _)) in items.iter().skip(list_start).take(5).enumerate() {
            capture_art::icon(&mut data, ball, 41, 17 + row * 16, 14);
        }
    }
    draw_time_set_window(&frame, 0, 12, 20, 6, &mut data)?;
    // ItemDescriptions uses PlaceString/NEXT, which advances two tile rows.
    // Keep the exported source breaks, including deliberate hyphenation.
    let tm_description = if matches!(pocket, FieldPackPocket::TmHm) {
        if let Some((item_id, _)) = items.get(selected) {
            let item = snapshot
                .items
                .iter()
                .find(|item| item.item_id == *item_id)
                .context("TM/HM selection has no catalog item")?;
            let move_id = item
                .tmhm_move
                .as_ref()
                .context("TM/HM selection has no move")?;
            Some(
                load_asm_move_descriptions(&runtime_shell.asset_root, snapshot)?
                    .remove(move_id)
                    .context("TM/HM move description is missing")?,
            )
        } else {
            None
        }
    } else {
        None
    };
    let description = normalize_boot_text(tm_description.as_deref().unwrap_or(description));
    let description_lines = description.lines().collect::<Vec<_>>();
    anyhow::ensure!(
        description_lines.len() <= 2,
        "Pack description exceeds its source textbox"
    );
    for (line_index, line) in description_lines.iter().enumerate() {
        anyhow::ensure!(
            boot_text_tile_len(line) <= 18,
            "Pack description exceeds its source line width"
        );
        draw_time_set_text(&font, line, 8, (14 + line_index * 2) * 8, &mut data)?;
    }
    if let Some(cursor) = runtime_shell.field_pack_action_cursor.as_ref() {
        let actions = visible_selected_pack_item_actions(
            snapshot,
            runtime_shell,
            pocket,
            snapshot.battle.is_some(),
        )?;
        let choice =
            strict_readonly_cursor_index(&Some(cursor.clone()), "pack:actions", actions.len())
                .context("Pack action cursor is invalid")?;
        let top = match actions.len() {
            5 => 1,
            4 => 3,
            3 => 5,
            2 => 7,
            _ => 9,
        };
        draw_time_set_window(&frame, 13, top, 7, 12 - top, &mut data)?;
        if northstar {
            northstar_menu::action(&mut data, 14, top + 1 + choice * 2, 5);
        }
        for (index, action) in actions.iter().enumerate() {
            draw_time_set_text(
                &font,
                &format!(
                    "{}{}",
                    if index == choice { "▶" } else { " " },
                    visible_field_pack_action_label(*action)
                ),
                14 * 8,
                (top + 1 + index * 2) * 8,
                &mut data,
            )?;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn fill_native_tile(target: &mut [u8], tile_x: usize, tile_y: usize, rgb: [u8; 3]) {
    for y in tile_y * 8..tile_y * 8 + 8 {
        for x in tile_x * 8..tile_x * 8 + 8 {
            let offset = (y * 160 + x) * 4;
            target[offset..offset + 3].copy_from_slice(&rgb);
            target[offset + 3] = 255;
        }
    }
}

fn draw_paletted_2bpp_tile(
    source: &[u8],
    tile_index: usize,
    palette: &Palette,
    tile_x: usize,
    tile_y: usize,
    target: &mut [u8],
) -> Result<()> {
    let start = tile_index * 16;
    let tile = source
        .get(start..start + 16)
        .with_context(|| format!("2bpp tile {tile_index} is missing"))?;
    for row in 0..8 {
        let lo = tile[row * 2];
        let hi = tile[row * 2 + 1];
        for col in 0..8 {
            let bit = 7 - col;
            let level = usize::from((lo >> bit) & 1 | (((hi >> bit) & 1) << 1));
            let offset = (((tile_y * 8 + row) * 160) + tile_x * 8 + col) * 4;
            target[offset..offset + 3].copy_from_slice(&palette[level]);
            target[offset + 3] = 255;
        }
    }
    Ok(())
}

fn draw_paletted_png_tile(
    source: &image::RgbaImage,
    tile_index: usize,
    palette: &Palette,
    tile_x: usize,
    tile_y: usize,
    target: &mut [u8],
) -> Result<()> {
    let columns = source.width() as usize / 8;
    anyhow::ensure!(columns > 0, "font tile sheet has no columns");
    let source_x = tile_index % columns * 8;
    let source_y = tile_index / columns * 8;
    anyhow::ensure!(
        source_y + 8 <= source.height() as usize,
        "font tile {tile_index} is missing"
    );
    for row in 0..8 {
        for col in 0..8 {
            let gray = source.get_pixel((source_x + col) as u32, (source_y + row) as u32)[0];
            let level = palette_index_from_gray(gray);
            let offset = (((tile_y * 8 + row) * 160) + tile_x * 8 + col) * 4;
            target[offset..offset + 3].copy_from_slice(&palette[level]);
            target[offset + 3] = 255;
        }
    }
    Ok(())
}

fn load_visible_field_party_frame(
    snapshot: &RuntimeShellSnapshot,
    runtime_shell: &BevyRuntimeShell,
    selected: usize,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if minnesota_map_active(snapshot) {
        let panel = minnesota_battle_party::field::render(snapshot, runtime_shell, selected)?;
        return Ok(trainer_card_sprite_frame(panel.pixels, images));
    }
    let assets = runtime_shell.asset_root.runtime_assets();
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode party-menu font PNG")?
        .to_rgba8();
    let window = crate::open_runtime_image(assets.join(format!(
        "gfx/frames/{}.png",
        textbox_frame_id(snapshot.trainer.options.frame)
    )))
    .context("decode party-menu window frame PNG")?
    .to_rgba8();
    let battle_extra = crate::read_runtime_asset(assets.join("gfx/font/font_battle_extra.2bpp"))
        .context("read party-menu level glyphs")?;
    let text_palette: Palette = [[255, 255, 255], [170, 170, 170], [85, 85, 85], [0, 0, 0]];
    let hp_colors = stats_palette_colors(&runtime_shell.asset_root, "gfx/battle/hp_bar.pal")?;
    anyhow::ensure!(
        hp_colors.len() == 6,
        "party HP palette must contain three color pairs"
    );
    let width = 160;
    let height = 144;
    let mut data = vec![255_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row_index, slot) in snapshot.party.slots.iter().take(6).enumerate() {
        let name_row = 1 + row_index * 2;
        draw_time_set_text(
            &font,
            if selected == row_index {
                if runtime_shell.party_action_cursor.is_some() {
                    "▷"
                } else {
                    "▶"
                }
            } else if runtime_shell.party_switch_cursor.is_some()
                && runtime_shell.party_cursor == row_index
            {
                "▷"
            } else {
                " "
            },
            0,
            name_row * 8,
            &mut data,
        )?;
        // PlacePartyNicknames runs for every slot, including Eggs.
        draw_time_set_text(
            &font,
            &slot.pokemon.nickname,
            3 * 8,
            name_row * 8,
            &mut data,
        )?;
        if !slot.pokemon.is_egg {
            draw_time_set_text(
                &font,
                &format!(
                    "{:>3}/{:>3}",
                    slot.pokemon.hp.min(999),
                    slot.pokemon.max_hp.min(999)
                ),
                13 * 8,
                name_row * 8,
                &mut data,
            )?;
            let status_row = name_row + 1;
            // PlaceNonFaintStatus leaves the three tiles blank when healthy.
            if slot.pokemon.hp == 0 || slot.pokemon.status.is_some() {
                draw_time_set_text(
                    &font,
                    party_status_token(&slot.pokemon),
                    5 * 8,
                    status_row * 8,
                    &mut data,
                )?;
            }
            if slot.pokemon.level < 100 {
                draw_paletted_2bpp_tile(
                    &battle_extra,
                    usize::from(0x6e_u8 - 0x60),
                    &text_palette,
                    8,
                    status_row,
                    &mut data,
                )?;
            }
            draw_time_set_text(
                &font,
                &format!("{:<3}", slot.pokemon.level),
                if slot.pokemon.level < 100 {
                    9 * 8
                } else {
                    8 * 8
                },
                status_row * 8,
                &mut data,
            )?;
            // DrawBattleHPBar: HP:, six fill tiles, then the $6b end cap.
            let fill = usize::from(battle_hud_hp_pixels(slot.pokemon.hp, slot.pokemon.max_hp));
            let zone = usize::from(2 - visible_hp_zone(fill as u16));
            let palette = [
                [255, 255, 255],
                hp_colors[zone * 2],
                hp_colors[zone * 2 + 1],
                [0, 0, 0],
            ];
            for (offset, tile) in [0x60, 0x61]
                .into_iter()
                .enumerate()
                .chain(
                    (0..6).map(|index| (index + 2, 0x62 + fill.saturating_sub(index * 8).min(8))),
                )
                .chain(std::iter::once((8, 0x6b)))
            {
                draw_paletted_2bpp_tile(
                    &battle_extra,
                    tile - 0x60,
                    &palette,
                    11 + offset,
                    status_row,
                    &mut data,
                )?;
            }
        }
    }
    let cancel_row = 1 + snapshot.party.slots.len().min(6) * 2;
    draw_time_set_text(
        &font,
        if selected >= snapshot.party.slots.len() {
            "▶CANCEL"
        } else {
            " CANCEL"
        },
        0,
        cancel_row * 8,
        &mut data,
    )?;
    let northstar = keepsakes_enabled(snapshot);
    if northstar {
        let moving = runtime_shell
            .party_switch_cursor
            .as_ref()
            .map(|_| runtime_shell.party_cursor);
        northstar_menu::party(&mut data, snapshot.party.slots.len().min(6), selected, moving);
    }
    draw_time_set_window(&window, 0, 14, 20, 4, &mut data)?;
    let prompt = if runtime_shell.party_hp_transfer_source.is_some() {
        "Use on which <PK><MN>?"
    } else if runtime_shell.party_switch_cursor.is_some() {
        "Move to where?"
    } else {
        "Choose a POKéMON."
    };
    draw_time_set_text(&font, prompt, 8, 16 * 8, &mut data)?;

    // PokemonActionSubmenu clears the prompt before opening either submenu.
    if runtime_shell.party_action_cursor.is_some() || runtime_shell.party_give_take_cursor.is_some()
    {
        pokegear_fill_rect(&mut data, 160, 8, 15 * 8, 18 * 8, 2 * 8, [255, 255, 255]);
    }
    if let Some(cursor) = runtime_shell.party_action_cursor.as_ref() {
        let actions = visible_party_actions(snapshot, runtime_shell)?;
        let action_selected =
            strict_readonly_cursor_index(&Some(cursor.clone()), "party:actions", actions.len())
                .context("party action cursor is invalid")?;
        // MonSubmenu.GetTopCoord anchors the two-tile-spaced rows at y=17.
        let top = 18 - 2 * (actions.len() + 1);
        draw_time_set_window(&window, 6, top, 14, 18 - top, &mut data)?;
        if northstar {
            northstar_menu::action(&mut data, 7, top + 2 + action_selected * 2, 12);
        }
        for (index, action) in actions.iter().enumerate() {
            let label = party_submenu_action_entry(
                *action,
                if index == action_selected { "▶" } else { " " },
            );
            draw_time_set_text(&font, &label, 7 * 8, (top + 2 + index * 2) * 8, &mut data)?;
        }
    }
    if let Some(cursor) = runtime_shell.party_give_take_cursor.as_ref() {
        let mail_actions = cursor.surface_id == "party:mail-actions";
        let (surface, labels): (&str, &[&str]) = if mail_actions {
            ("party:mail-actions", &["READ", "TAKE", "QUIT"])
        } else {
            ("party:give-take", &["GIVE", "TAKE"])
        };
        let choice = strict_readonly_cursor_index(&Some(cursor.clone()), surface, labels.len())
            .with_context(|| format!("{surface} cursor is invalid"))?;
        let top = 18 - 2 * (labels.len() + 1);
        draw_time_set_window(&window, 12, top, 8, 18 - top, &mut data)?;
        if northstar {
            northstar_menu::action(&mut data, 13, top + 2 + choice * 2, 6);
        }
        for (index, label) in labels.iter().enumerate() {
            draw_time_set_text(
                &font,
                &format!("{}{}", if index == choice { "▶" } else { " " }, label),
                13 * 8,
                (top + 2 + index * 2) * 8,
                &mut data,
            )?;
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn draw_native_hp_bar(target: &mut [u8], x: usize, y: usize, hp: u16, max_hp: u16) {
    let pixels = if max_hp == 0 || hp == 0 {
        0
    } else {
        ((usize::from(hp.min(max_hp)) * 48) / usize::from(max_hp)).max(1)
    };
    let color = if pixels >= 24 {
        [0, 189, 0]
    } else if pixels >= 10 {
        [255, 189, 0]
    } else {
        [255, 0, 0]
    };
    for row in 0..4 {
        for col in 0..48 {
            let offset = ((y + row) * 160 + x + col) * 4;
            target[offset..offset + 3].copy_from_slice(if col < pixels {
                &color
            } else {
                &[180, 180, 180]
            });
            target[offset + 3] = 255;
        }
    }
}

fn load_visible_title_main_menu_frame(
    runtime_shell: &BevyRuntimeShell,
    title: &TitleMenu,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if let Some(opening) = &title.northstar_opening {
        let art = northstar_opening_art::Art::get(rendered_art, &runtime_shell.asset_root)?;
        let pixels = art.menu_pixels(opening, northstar_menu::title(runtime_shell, title)?);
        return Ok(trainer_card_sprite_frame(pixels, images));
    }
    let assets = runtime_shell.asset_root.runtime_assets();
    if rendered_art.title_menu_font_source.is_none() {
        rendered_art.title_menu_font_source = Some(
            crate::open_runtime_image(assets.join("gfx/font/font.png"))
                .context("decode title main-menu font PNG")?
                .to_rgba8(),
        );
    }
    if rendered_art.title_menu_frame_source.is_none() {
        rendered_art.title_menu_frame_source = Some(
            crate::open_runtime_image(assets.join("gfx/frames/1.png"))
                .context("decode title main-menu textbox frame PNG")?
                .to_rgba8(),
        );
    }
    let font = rendered_art
        .title_menu_font_source
        .as_ref()
        .expect("title menu font source initialized");
    let frame = rendered_art
        .title_menu_frame_source
        .as_ref()
        .expect("title menu frame source initialized");

    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[255, 255, 255, 255]);
    }

    draw_time_set_window(
        &frame,
        title.main_menu.left,
        title.main_menu.top,
        title.main_menu.right - title.main_menu.left + 1,
        title.main_menu.bottom - title.main_menu.top + 1,
        &mut data,
    )?;
    let options = visible_title_menu_options(runtime_shell, title);
    let selected = title
        .cursor
        .option_index
        .min(options.len().saturating_sub(1));
    for (index, option) in options.iter().enumerate() {
        let y = visible_title_main_menu_item_tile_y(title, index) * SOURCE_TILE_SIZE;
        if index == selected {
            draw_time_set_text(
                font,
                "▶",
                (title.main_menu.left + 1) * SOURCE_TILE_SIZE,
                y,
                &mut data,
            )?;
        }
        draw_time_set_text(
            font,
            visible_title_menu_option_label(option),
            (title.main_menu.left + 2) * SOURCE_TILE_SIZE,
            y,
            &mut data,
        )?;
    }

    if title_continue_save_path(runtime_shell, title).is_some() {
        draw_time_set_window(
            &frame,
            TITLE_MAIN_MENU_TIME_BOX_X,
            TITLE_MAIN_MENU_TIME_BOX_Y,
            TITLE_MAIN_MENU_TIME_BOX_WIDTH,
            TITLE_MAIN_MENU_TIME_BOX_HEIGHT,
            &mut data,
        )?;
        let snapshot = runtime_shell.shell.snapshot()?;
        let (day_text, period, hour, minute) = visible_title_main_menu_clock(&snapshot);
        let time_text = format!("{period}{hour:<2}:{minute:02}");
        draw_time_set_text(
            font,
            &day_text,
            (TITLE_MAIN_MENU_TIME_BOX_X + 1) * SOURCE_TILE_SIZE,
            (TITLE_MAIN_MENU_TIME_BOX_Y + 1) * SOURCE_TILE_SIZE,
            &mut data,
        )?;
        draw_time_set_text(
            font,
            &time_text,
            (TITLE_MAIN_MENU_TIME_BOX_X + 4) * SOURCE_TILE_SIZE,
            (TITLE_MAIN_MENU_TIME_BOX_Y + 2) * SOURCE_TILE_SIZE,
            &mut data,
        )?;
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn visible_title_main_menu_item_tile_y(title: &TitleMenu, index: usize) -> usize {
    // RunMenuItemPrintingFunction advances HL by two tile rows after every
    // item; STATICMENU_CURSOR uses the same InitVerticalMenuCursor spacing.
    title.main_menu.top + 2 + index * 2
}

fn visible_title_menu_option_label(option: &RuntimeTitleMainMenuItem) -> &str {
    &option.label
}

fn load_visible_continue_screen_frame(
    runtime_shell: &BevyRuntimeShell,
    continue_screen: &VisibleContinueScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if let Some(opening) = runtime_shell
        .title_menu
        .as_ref()
        .and_then(|title| title.northstar_opening.as_ref())
    {
        let art = northstar_opening_art::Art::get(rendered_art, &runtime_shell.asset_root)?;
        let overlay = northstar_menu::resume(runtime_shell, continue_screen)?;
        let pixels = art.menu_pixels(opening, overlay);
        return Ok(trainer_card_sprite_frame(pixels, images));
    }
    let assets = runtime_shell.asset_root.runtime_assets();
    if rendered_art.title_menu_font_source.is_none() {
        rendered_art.title_menu_font_source = Some(
            crate::open_runtime_image(assets.join("gfx/font/font.png"))
                .context("decode Continue-screen font PNG")?
                .to_rgba8(),
        );
    }
    if rendered_art.title_menu_frame_source.is_none() {
        rendered_art.title_menu_frame_source = Some(
            crate::open_runtime_image(assets.join("gfx/frames/1.png"))
                .context("decode Continue-screen frame PNG")?
                .to_rgba8(),
        );
    }
    let font = rendered_art.title_menu_font_source.as_ref().unwrap();
    let frame = rendered_art.title_menu_frame_source.as_ref().unwrap();
    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![255_u8; width * height * 4];
    draw_time_set_window(frame, 0, 0, 16, 10, &mut data)?;
    for (label, x, y) in [("PLAYER", 1, 2), ("BADGES", 1, 4), ("TIME", 1, 8)] {
        draw_time_set_text(
            font,
            label,
            x * SOURCE_TILE_SIZE,
            y * SOURCE_TILE_SIZE,
            &mut data,
        )?;
    }
    if continue_screen.pokedex_count.is_some() {
        draw_time_set_text(
            font,
            "#DEX",
            SOURCE_TILE_SIZE,
            6 * SOURCE_TILE_SIZE,
            &mut data,
        )?;
    }
    draw_time_set_text(
        font,
        &continue_screen.player_name,
        8 * SOURCE_TILE_SIZE,
        2 * SOURCE_TILE_SIZE,
        &mut data,
    )?;
    draw_time_set_text(
        font,
        &format!("{:>2}", continue_screen.badge_count),
        13 * SOURCE_TILE_SIZE,
        4 * SOURCE_TILE_SIZE,
        &mut data,
    )?;
    if let Some(caught) = continue_screen.pokedex_count {
        draw_time_set_text(
            font,
            &format!("{:>3}", caught.min(999)),
            12 * SOURCE_TILE_SIZE,
            6 * SOURCE_TILE_SIZE,
            &mut data,
        )?;
    }
    draw_time_set_text(
        font,
        &format!(
            "{:>3}:{:02}",
            continue_screen.hours.min(999),
            continue_screen.minutes.min(59)
        ),
        9 * SOURCE_TILE_SIZE,
        8 * SOURCE_TILE_SIZE,
        &mut data,
    )?;
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn visible_title_main_menu_clock(snapshot: &RuntimeShellSnapshot) -> (String, &'static str, u8, u8) {
    let time = &snapshot.progression.time;
    let day = TITLE_MAIN_MENU_DAY_STRINGS[usize::from(time.day_of_week % 7)];
    let hour = time.registers.hours;
    let minute = time.registers.minutes;
    let period = if hour < MORN_HOUR {
        "NITE"
    } else if hour < DAY_HOUR {
        "MORN"
    } else if hour < NITE_HOUR {
        "DAY"
    } else {
        "NITE"
    };
    let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    (format!("{day}DAY"), period, hour12, minute)
}

fn spawn_visible_credits_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    credits: &VisibleCreditsScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    if let Some(ceremony) = credits.hall_of_fame.as_ref() {
        let frame =
            render_visible_hall_of_fame_screen(Some(commands), runtime_shell, ceremony, rendered_art, images)?;
        commit_presented_fullscreen_frame(
            commands,
            rendered_art,
            &frame,
            PresentedFullscreenFrameSource::Transient,
            PRESENTED_FULLSCREEN_BASE_Z,
            images,
        )?;
        return Ok(());
    }
    if rendered_art.credits_sources.is_none() && rendered_art.credits_source_error.is_none() {
        match load_visible_credits_sources(&runtime_shell.asset_root) {
            Ok(sources) => rendered_art.credits_sources = Some(sources),
            Err(error) => rendered_art.credits_source_error = Some(format!("{error:#}")),
        }
    }
    if let Some(error) = rendered_art.credits_source_error.as_deref() {
        anyhow::bail!(error.to_string());
    }
    let sources = rendered_art
        .credits_sources
        .as_ref()
        .context("credits render sources are unavailable")?;
    let frame = render_visible_credits_frame_from_sources(sources, credits, images)?;
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

fn spawn_visible_delete_save_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    delete_save: &VisibleDeleteSaveScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let frame = load_delete_save_frame(&runtime_shell.asset_root, delete_save, images)?;
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

fn spawn_visible_mystery_gift_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    mystery_gift: &VisibleMysteryGiftScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let frame = load_mystery_gift_frame(&runtime_shell.asset_root, mystery_gift, images)?;
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

const DELETE_SAVE_PROMPT_BOX_X: usize = 1;
const DELETE_SAVE_PROMPT_BOX_Y: usize = 6;
const DELETE_SAVE_PROMPT_BOX_WIDTH: usize = 18;
const DELETE_SAVE_PROMPT_BOX_HEIGHT: usize = 4;
const DELETE_SAVE_OPTION_BOX_X: usize = 14;
const DELETE_SAVE_OPTION_BOX_Y: usize = 7;
const DELETE_SAVE_OPTION_BOX_WIDTH: usize = 6;
const DELETE_SAVE_OPTION_BOX_HEIGHT: usize = 4;

fn load_delete_save_frame(
    asset_root: &AssetRoot,
    delete_save: &VisibleDeleteSaveScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let assets = asset_root.runtime_assets();
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode delete-save font PNG")?
        .to_rgba8();
    let frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
        .context("decode delete-save textbox frame PNG")?
        .to_rgba8();

    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel[3] = 255;
    }

    draw_time_set_textbox(
        &font,
        &frame,
        "Delete all saved data?",
        DELETE_SAVE_PROMPT_BOX_X,
        DELETE_SAVE_PROMPT_BOX_Y,
        DELETE_SAVE_PROMPT_BOX_WIDTH,
        DELETE_SAVE_PROMPT_BOX_HEIGHT,
        &mut data,
    )?;
    draw_time_set_window(
        &frame,
        DELETE_SAVE_OPTION_BOX_X,
        DELETE_SAVE_OPTION_BOX_Y,
        DELETE_SAVE_OPTION_BOX_WIDTH,
        DELETE_SAVE_OPTION_BOX_HEIGHT,
        &mut data,
    )?;
    let selected = delete_save.selected_index.min(1);
    draw_time_set_text(
        &font,
        if selected == 0 { "▶NO" } else { " NO" },
        (DELETE_SAVE_OPTION_BOX_X + 1) * SOURCE_TILE_SIZE,
        (DELETE_SAVE_OPTION_BOX_Y + 1) * SOURCE_TILE_SIZE,
        &mut data,
    )?;
    draw_time_set_text(
        &font,
        if selected == 1 { "▶YES" } else { " YES" },
        (DELETE_SAVE_OPTION_BOX_X + 1) * SOURCE_TILE_SIZE,
        (DELETE_SAVE_OPTION_BOX_Y + 2) * SOURCE_TILE_SIZE,
        &mut data,
    )?;

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

const MYSTERY_GIFT_BOX_X: usize = 1;
const MYSTERY_GIFT_BOX_Y: usize = 6;
const MYSTERY_GIFT_BOX_WIDTH: usize = 18;
const MYSTERY_GIFT_BOX_MIN_HEIGHT: usize = 6;

fn load_mystery_gift_frame(
    asset_root: &AssetRoot,
    mystery_gift: &VisibleMysteryGiftScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let assets = asset_root.runtime_assets();
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode Mystery Gift font PNG")?
        .to_rgba8();
    let frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
        .context("decode Mystery Gift textbox frame PNG")?
        .to_rgba8();

    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel[3] = 255;
    }

    let line_count = mystery_gift.message.lines().count().max(1);
    let box_height = (line_count + 2).max(MYSTERY_GIFT_BOX_MIN_HEIGHT);
    draw_time_set_window(
        &frame,
        MYSTERY_GIFT_BOX_X,
        MYSTERY_GIFT_BOX_Y,
        MYSTERY_GIFT_BOX_WIDTH,
        box_height,
        &mut data,
    )?;
    draw_time_set_text(
        &font,
        &mystery_gift.message,
        (MYSTERY_GIFT_BOX_X + 1) * SOURCE_TILE_SIZE,
        (MYSTERY_GIFT_BOX_Y + 1) * SOURCE_TILE_SIZE,
        &mut data,
    )?;

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

const TRAINER_CARD_TILE_WIDTH: usize = 20;
const TRAINER_CARD_TILE_HEIGHT: usize = 18;
const TRAINER_CARD_TOP_BORDER_ROWS: usize = 5;
const TRAINER_CARD_BOTTOM_BORDER_TOP: usize = 8;
const TRAINER_CARD_BOTTOM_BORDER_ROWS: usize = 6;
const TRAINER_CARD_PORTRAIT_X: usize = 14;
const TRAINER_CARD_PORTRAIT_Y: usize = 1;
const TRAINER_CARD_PORTRAIT_WIDTH: usize = 5;
const TRAINER_CARD_PORTRAIT_HEIGHT: usize = 7;
const TRAINER_CARD_RIGHT_CORNER_INDEX: u8 = 0x1c;
const TRAINER_CARD_TILE_BASE: u8 = 0x23;
const TRAINER_CARD_STATUS_TILE_BASE: u8 = 0x29;
const TRAINER_CARD_SMALL_COLON_TILE: u8 = TRAINER_CARD_STATUS_TILE_BASE + 5;

fn trainer_card_art_key(
    snapshot: &RuntimeShellSnapshot,
    page: VisibleTrainerCardPage,
    colon_visible: bool,
    badge_frame: u8,
) -> TrainerCardArtKey {
    TrainerCardArtKey {
        appearance: snapshot.trainer.player_appearance,
        page,
        journal: match page {
            VisibleTrainerCardPage::Journal(section) => Some(section.entry(snapshot)),
            _ => None,
        },
        minnesota: if page == VisibleTrainerCardPage::Info {
            snapshot.overworld.map_name.starts_with("Mn")
        } else {
            minnesota_trainer_card(snapshot)
        },
        owned_badges: snapshot.progression.badges.johto,
        badge_frame: if page == VisibleTrainerCardPage::JohtoBadges {
            badge_frame & 0x07
        } else {
            0
        },
        player_name: snapshot.trainer.player_name.clone(),
        player_id: snapshot.trainer.player_id,
        player_gender: snapshot.trainer.player_gender,
        money: snapshot.trainer.money,
        has_pokedex: snapshot
            .progression
            .active_engine_flags
            .contains(ENGINE_POKEDEX_FLAG),
        pokedex_owned: visible_pokedex_counts(snapshot).1,
        game_time_hours: snapshot.progression.time.game_time_hours,
        game_time_minutes: snapshot.progression.time.game_time_minutes,
        colon_visible: page == VisibleTrainerCardPage::Info && colon_visible,
    }
}

fn spawn_trainer_card_screen(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    runtime_shell: &BevyRuntimeShell,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    if let VisibleTrainerCardPage::Designer(draft) = runtime_shell.trainer_card_page {
        let frame = trainer_card_sprite_frame(draft.render(None)?, images);
        commit_presented_fullscreen_frame(
            commands, rendered_art, &frame, PresentedFullscreenFrameSource::Transient, 4.2, images,
        )?;
        #[cfg(feature = "voxel-view")]
        player_creator::live::trainer_card(commands, rendered_art, images, snapshot, runtime_shell);
        return Ok(());
    }
    let key = trainer_card_art_key(
        snapshot,
        runtime_shell.trainer_card_page,
        runtime_shell.trainer_card_colon_visible,
        runtime_shell.trainer_card_badge_frame,
    );
    if !rendered_art.trainer_card_cache.contains_key(&key)
        && !rendered_art.trainer_card_errors.contains_key(&key)
    {
        match load_trainer_card_frame(
            &runtime_shell.asset_root,
            snapshot,
            key.page,
            key.badge_frame,
            key.colon_visible,
            images,
        ) {
            Ok(frame) => {
                rendered_art.trainer_card_errors.remove(&key);
                rendered_art.trainer_card_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .trainer_card_errors
                    .insert(key.clone(), error.to_string());
            }
        }
        retain_bounded_fullscreen_art_key(
            &mut rendered_art.trainer_card_cache,
            &mut rendered_art.trainer_card_errors,
            &mut rendered_art.trainer_card_cache_order,
            key.clone(),
            images,
        );
    }
    let Some(frame) = rendered_art.trainer_card_cache.get(&key).cloned() else {
        let error = rendered_art
            .trainer_card_errors
            .get(&key)
            .cloned()
            .unwrap_or_else(|| "unknown Trainer Card render error".to_string());
        anyhow::bail!("required Trainer Card frame could not be rendered: {error}");
    };
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Cached,
        4.2,
        images,
    )?;
    #[cfg(feature = "voxel-view")]
    player_creator::live::trainer_card(commands, rendered_art, images, snapshot, runtime_shell);
    Ok(())
}

fn load_trainer_card_frame(
    asset_root: &AssetRoot,
    snapshot: &RuntimeShellSnapshot,
    page: VisibleTrainerCardPage,
    badge_frame: u8,
    colon_visible: bool,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if let VisibleTrainerCardPage::Designer(draft) = page {
        return Ok(trainer_card_sprite_frame(draft.render(None)?, images));
    }
    if page == VisibleTrainerCardPage::Info
        && let Some(appearance) = northstar_field::Cache::default().snapshot_portrait(
            asset_root,
            snapshot,
            northstar_field::Portrait::Card,
        )
    {
        let pixels = player_creator::card(asset_root, snapshot, appearance, colon_visible)?;
        return Ok(trainer_card_sprite_frame(pixels, images));
    }
    if let VisibleTrainerCardPage::Journal(section) = page {
        return Ok(trainer_card_sprite_frame(section.entry(snapshot).render(), images));
    }
    if page == VisibleTrainerCardPage::JohtoBadges && minnesota_trainer_card(snapshot) {
        return Ok(trainer_card_sprite_frame(
            minnesota_badges::render(&snapshot.progression.badges.johto, badge_frame),
            images,
        ));
    }
    let assets = asset_root.runtime_assets();
    let trainer_card_dir = assets.join("gfx/trainer_card");
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode Trainer Card font PNG")?
        .to_rgba8();
    let full_font = crate::open_runtime_image(assets.join("gfx/font/english.png"))
        .context("decode Trainer Card full font PNG")?
        .to_rgba8();
    let portrait_stem = if snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE {
        "kris_card"
    } else {
        "chris_card"
    };
    let portrait = crate::open_runtime_image(trainer_card_dir.join(format!("{portrait_stem}.png")))
        .with_context(|| format!("decode Trainer Card portrait PNG {portrait_stem}"))?
        .to_rgba8();
    let trainer_tiles = crate::open_runtime_image(trainer_card_dir.join("trainer_card.png"))
        .context("decode Trainer Card tiles PNG")?
        .to_rgba8();
    let right_corner = crate::open_runtime_image(trainer_card_dir.join("card_right_corner.png"))
        .context("decode Trainer Card right-corner PNG")?
        .to_rgba8();
    let status_tiles = crate::open_runtime_image(trainer_card_dir.join("card_status.png"))
        .context("decode Trainer Card status PNG")?
        .to_rgba8();
    let leaders = if page == VisibleTrainerCardPage::JohtoBadges {
        Some(
            crate::open_runtime_image(trainer_card_dir.join("leaders.png"))
                .context("decode Trainer Card leader portraits PNG")?
                .to_rgba8(),
        )
    } else {
        None
    };
    let badges = if page == VisibleTrainerCardPage::JohtoBadges {
        Some(
            crate::open_runtime_image(trainer_card_dir.join("badges.png"))
                .context("decode Trainer Card badge sprites PNG")?
                .to_rgba8(),
        )
    } else {
        None
    };
    validate_trainer_card_source(&portrait, portrait_stem, 40, 56)?;
    validate_trainer_card_source(&trainer_tiles, "trainer_card", 16, 24)?;
    validate_trainer_card_source(&right_corner, "card_right_corner", 8, 8)?;
    validate_trainer_card_source(&status_tiles, "card_status", 48, 8)?;
    if let Some(leaders) = &leaders {
        validate_trainer_card_source(leaders, "leaders", 80, 72)?;
    }
    if let Some(badges) = &badges {
        validate_trainer_card_source(badges, "badges", 16, 176)?;
    }

    let palettes = load_trainer_card_palettes(asset_root)?;
    let background_palette = trainer_card_tile_palette(snapshot.trainer.player_gender, 0, 0);
    let background = palettes.get(background_palette).with_context(|| {
        format!("Trainer Card background palette {background_palette} is missing")
    })?[0];
    let width = TRAINER_CARD_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TRAINER_CARD_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel[0] = background[0];
        pixel[1] = background[1];
        pixel[2] = background[2];
        pixel[3] = 255;
    }

    let mut tilemap =
        vec![NAME_ENTRY_SPACE_TILE; TRAINER_CARD_TILE_WIDTH * TRAINER_CARD_TILE_HEIGHT];
    seed_trainer_card_page_one_tilemap(&mut tilemap, colon_visible);
    if page == VisibleTrainerCardPage::JohtoBadges {
        seed_trainer_card_badge_tilemap(&mut tilemap);
    }
    let has_pokedex = snapshot
        .progression
        .active_engine_flags
        .contains(ENGINE_POKEDEX_FLAG);
    if !has_pokedex && page == VisibleTrainerCardPage::Info {
        for y in 9..=10 {
            for x in 1..=17 {
                set_trainer_card_tile(&mut tilemap, x, y, NAME_ENTRY_SPACE_TILE);
            }
        }
    }
    draw_trainer_card_static_text(&font, &full_font, &mut data, 2, 2, "NAME/", 5)?;
    draw_trainer_card_static_text(&font, &full_font, &mut data, 2, 6, "MONEY", 5)?;
    if has_pokedex && page == VisibleTrainerCardPage::Info {
        draw_trainer_card_static_text(&font, &full_font, &mut data, 2, 10, "#DEX", 4)?;
    }
    if page == VisibleTrainerCardPage::Info {
        draw_trainer_card_static_text(&font, &full_font, &mut data, 2, 12, "PLAY TIME", 9)?;
        draw_trainer_card_static_text(&font, &full_font, &mut data, 10, 15, "  BADGES▶", 9)?;
    }
    write_trainer_card_text(
        &font,
        &full_font,
        &mut data,
        7,
        2,
        &snapshot
            .trainer
            .player_name
            .chars()
            .take(10)
            .collect::<String>(),
        10,
    )?;
    write_trainer_card_text(
        &font,
        &full_font,
        &mut data,
        5,
        4,
        &format!("{:05}", snapshot.trainer.player_id),
        5,
    )?;
    write_trainer_card_text(
        &font,
        &full_font,
        &mut data,
        7,
        6,
        &format_trainer_card_money(snapshot.trainer.money),
        7,
    )?;
    if has_pokedex && page == VisibleTrainerCardPage::Info {
        write_trainer_card_text(
            &font,
            &full_font,
            &mut data,
            15,
            10,
            &format!("{:>3}", visible_pokedex_counts(snapshot).1.min(999)),
            3,
        )?;
    }
    if page == VisibleTrainerCardPage::Info {
        write_trainer_card_text(
            &font,
            &full_font,
            &mut data,
            11,
            12,
            &format!("{:>4}", snapshot.progression.time.game_time_hours),
            4,
        )?;
        write_trainer_card_text(
            &font,
            &full_font,
            &mut data,
            16,
            12,
            &format!("{:02}", snapshot.progression.time.game_time_minutes.min(59)),
            2,
        )?;
    }

    for y in 0..TRAINER_CARD_TILE_HEIGHT {
        for x in 0..TRAINER_CARD_TILE_WIDTH {
            let tile = tilemap[y * TRAINER_CARD_TILE_WIDTH + x];
            if tile == NAME_ENTRY_SPACE_TILE {
                continue;
            }
            let palette_index = trainer_card_tile_palette(snapshot.trainer.player_gender, x, y);
            let palette = palettes.get(palette_index).with_context(|| {
                format!("Trainer Card tile ({x}, {y}) requires missing palette {palette_index}")
            })?;
            draw_trainer_card_tile(
                &portrait,
                &trainer_tiles,
                &right_corner,
                &status_tiles,
                leaders.as_ref(),
                tile,
                x,
                y,
                palette,
                &mut data,
            )?;
        }
    }

    if let Some(badges) = &badges {
        draw_owned_trainer_card_badges(snapshot, badges, asset_root, badge_frame, &mut data)?;
    }

    if page == VisibleTrainerCardPage::Info && minnesota_trainer_card(snapshot) {
        // An existing save keeps its original card art until the player opts in.
        let mut screen = northstar_lcd::Screen { pixels: data, labels: Vec::new() };
        screen.footer("SELECT EDIT", "A BADGES")?;
        data = screen.pixels();
    }
    Ok(trainer_card_sprite_frame(data, images))
}

fn trainer_card_sprite_frame(data: Vec<u8>, images: &mut Assets<Image>) -> SpriteFrame {
    let width = TRAINER_CARD_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TRAINER_CARD_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    }
}

fn validate_trainer_card_source(
    image: &image::RgbaImage,
    label: &str,
    expected_width: u32,
    expected_height: u32,
) -> Result<()> {
    if image.width() != expected_width || image.height() != expected_height {
        anyhow::bail!(
            "Trainer Card {label} PNG has invalid dimensions {}x{}, expected {}x{}",
            image.width(),
            image.height(),
            expected_width,
            expected_height
        );
    }
    Ok(())
}

fn seed_trainer_card_page_one_tilemap(tilemap: &mut [u8], colon_visible: bool) {
    draw_trainer_card_border(tilemap, 0, TRAINER_CARD_TOP_BORDER_ROWS);
    draw_trainer_card_border(
        tilemap,
        TRAINER_CARD_BOTTOM_BORDER_TOP,
        TRAINER_CARD_BOTTOM_BORDER_ROWS,
    );
    let mut tile_id = 0_u8;
    for dy in 0..TRAINER_CARD_PORTRAIT_HEIGHT {
        for dx in 0..TRAINER_CARD_PORTRAIT_WIDTH {
            set_trainer_card_tile(
                tilemap,
                TRAINER_CARD_PORTRAIT_X + dx,
                TRAINER_CARD_PORTRAIT_Y + dy,
                tile_id,
            );
            tile_id = tile_id.wrapping_add(1);
        }
    }
    set_trainer_card_tiles(tilemap, 2, 4, &[0x27, 0x28]);
    set_trainer_card_tiles(
        tilemap,
        1,
        3,
        &[
            0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x25, 0x26,
        ],
    );
    set_trainer_card_tiles(tilemap, 2, 8, &[0x29, 0x2a, 0x2b, 0x2c, 0x2d]);
    if colon_visible {
        set_trainer_card_tile(tilemap, 15, 12, TRAINER_CARD_SMALL_COLON_TILE);
    }
}

fn seed_trainer_card_badge_tilemap(tilemap: &mut [u8]) {
    for y in TRAINER_CARD_BOTTOM_BORDER_TOP..TRAINER_CARD_TILE_HEIGHT {
        for x in 0..TRAINER_CARD_TILE_WIDTH {
            set_trainer_card_tile(tilemap, x, y, NAME_ENTRY_SPACE_TILE);
        }
    }
    draw_trainer_card_border(
        tilemap,
        TRAINER_CARD_BOTTOM_BORDER_TOP,
        TRAINER_CARD_BOTTOM_BORDER_ROWS,
    );
    set_trainer_card_tiles(tilemap, 2, 8, &[0x79, 0x7a, 0x7b, 0x7c, 0x7d]);

    let mut tile = TRAINER_CARD_STATUS_TILE_BASE;
    for &(start_x, start_y) in &[(2, 10), (6, 10), (10, 10), (14, 10)] {
        tile = place_trainer_card_leader_face(tilemap, start_x, start_y, tile);
    }
    tile = 0x51;
    for &(start_x, start_y) in &[(2, 13), (6, 13), (10, 13), (14, 13)] {
        tile = place_trainer_card_leader_face(tilemap, start_x, start_y, tile);
    }
}

fn place_trainer_card_leader_face(
    tilemap: &mut [u8],
    start_x: usize,
    start_y: usize,
    mut tile: u8,
) -> u8 {
    for (row, width) in [4_usize, 3, 3].into_iter().enumerate() {
        for column in 0..width {
            set_trainer_card_tile(tilemap, start_x + column, start_y + row, tile);
            tile = tile.wrapping_add(1);
        }
    }
    tile
}

fn draw_owned_trainer_card_badges(
    snapshot: &RuntimeShellSnapshot,
    badges: &image::RgbaImage,
    asset_root: &AssetRoot,
    badge_frame: u8,
    target: &mut [u8],
) -> Result<()> {
    const BADGE_POSITIONS: [(usize, usize); 8] = [
        (16, 88),
        (48, 88),
        (80, 88),
        (112, 88),
        (48, 112),
        (16, 112),
        (80, 112),
        (112, 112),
    ];
    const BADGE_FRAMES: [[u8; 8]; 8] = [
        [0x00, 0x20, 0x24, 0xa0, 0x00, 0x20, 0x24, 0xa0],
        [0x04, 0x20, 0x24, 0xa0, 0x04, 0x20, 0x24, 0xa0],
        [0x08, 0x20, 0x24, 0xa0, 0x08, 0x20, 0x24, 0xa0],
        [0x0c, 0x20, 0x24, 0xa0, 0x0c, 0x20, 0x24, 0xa0],
        [0x10, 0x20, 0x24, 0xa0, 0x10, 0x20, 0x24, 0xa0],
        [0x14, 0x20, 0x24, 0xa0, 0x14, 0x20, 0x24, 0xa0],
        [0x18, 0x20, 0x24, 0xa0, 0x18, 0x20, 0x24, 0xa0],
        [0x1c, 0x20, 0x24, 0xa0, 0x9c, 0x20, 0x24, 0xa0],
    ];
    let palette = load_trainer_card_badge_palette(asset_root)?;
    for (index, owned) in snapshot
        .progression
        .badges
        .johto
        .iter()
        .copied()
        .enumerate()
    {
        if !owned {
            continue;
        }
        let (dest_x, dest_y) = BADGE_POSITIONS[index];
        let raw_base = BADGE_FRAMES[index][usize::from(badge_frame & 0x07)];
        let flipped = raw_base & 0x80 != 0;
        let base = usize::from(raw_base & 0x7f);
        let offsets = if flipped { [1, 0, 3, 2] } else { [0, 1, 2, 3] };
        for row in 0..2 {
            for column in 0..2 {
                blit_trainer_card_badge_tile(
                    badges,
                    base + offsets[row * 2 + column],
                    dest_x + column * SOURCE_TILE_SIZE,
                    dest_y + row * SOURCE_TILE_SIZE,
                    &palette,
                    flipped,
                    target,
                );
            }
        }
    }
    Ok(())
}

fn blit_trainer_card_badge_tile(
    source: &image::RgbaImage,
    source_index: usize,
    dest_x: usize,
    dest_y: usize,
    palette: &Palette,
    xflip: bool,
    target: &mut [u8],
) {
    const TARGET_WIDTH: usize = TRAINER_CARD_TILE_WIDTH * SOURCE_TILE_SIZE;
    let tiles_per_row = (source.width() as usize / SOURCE_TILE_SIZE).max(1);
    let source_x = (source_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (source_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        for column in 0..SOURCE_TILE_SIZE {
            let source_column = if xflip {
                SOURCE_TILE_SIZE - 1 - column
            } else {
                column
            };
            let pixel =
                source.get_pixel((source_x + source_column) as u32, (source_y + row) as u32);
            let palette_index = palette_index_from_gray(pixel[0]);
            if pixel[3] == 0 || palette_index == 0 {
                continue;
            }
            let [red, green, blue] = palette[palette_index];
            let offset = ((dest_y + row) * TARGET_WIDTH + dest_x + column) * 4;
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn draw_trainer_card_border(tilemap: &mut [u8], top: usize, rows: usize) {
    for col in 0..TRAINER_CARD_TILE_WIDTH {
        set_trainer_card_tile(tilemap, col, top, TRAINER_CARD_TILE_BASE);
    }
    let mut row = top + 1;
    set_trainer_card_tile(tilemap, 0, row, TRAINER_CARD_TILE_BASE);
    set_trainer_card_tile(
        tilemap,
        TRAINER_CARD_TILE_WIDTH - 2,
        row,
        TRAINER_CARD_RIGHT_CORNER_INDEX,
    );
    set_trainer_card_tile(
        tilemap,
        TRAINER_CARD_TILE_WIDTH - 1,
        row,
        TRAINER_CARD_TILE_BASE,
    );
    row += 1;
    for _ in 0..rows {
        set_trainer_card_tile(tilemap, 0, row, TRAINER_CARD_TILE_BASE);
        set_trainer_card_tile(
            tilemap,
            TRAINER_CARD_TILE_WIDTH - 1,
            row,
            TRAINER_CARD_TILE_BASE,
        );
        row += 1;
    }
    set_trainer_card_tile(tilemap, 0, row, TRAINER_CARD_TILE_BASE);
    set_trainer_card_tile(tilemap, 1, row, TRAINER_CARD_TILE_BASE + 1);
    set_trainer_card_tile(
        tilemap,
        TRAINER_CARD_TILE_WIDTH - 1,
        row,
        TRAINER_CARD_TILE_BASE,
    );
    row += 1;
    for col in 0..TRAINER_CARD_TILE_WIDTH {
        set_trainer_card_tile(tilemap, col, row, TRAINER_CARD_TILE_BASE);
    }
}

fn set_trainer_card_tiles(tilemap: &mut [u8], x: usize, y: usize, tiles: &[u8]) {
    for (index, tile) in tiles.iter().copied().enumerate() {
        set_trainer_card_tile(tilemap, x + index, y, tile);
    }
}

fn set_trainer_card_tile(tilemap: &mut [u8], x: usize, y: usize, tile: u8) {
    if x >= TRAINER_CARD_TILE_WIDTH || y >= TRAINER_CARD_TILE_HEIGHT {
        return;
    }
    tilemap[y * TRAINER_CARD_TILE_WIDTH + x] = tile;
}

fn write_trainer_card_text(
    font: &image::RgbaImage,
    full_font: &image::RgbaImage,
    target: &mut [u8],
    x: usize,
    y: usize,
    text: &str,
    max_len: usize,
) -> Result<()> {
    let mut padded = text.to_string();
    if padded.chars().count() > max_len {
        padded = padded.chars().take(max_len).collect();
    }
    while padded.chars().count() < max_len {
        padded.push(' ');
    }
    draw_trainer_card_text_tiles(
        font,
        full_font,
        &padded,
        x * SOURCE_TILE_SIZE,
        y * SOURCE_TILE_SIZE,
        target,
    )
}

fn draw_trainer_card_static_text(
    font: &image::RgbaImage,
    full_font: &image::RgbaImage,
    target: &mut [u8],
    x: usize,
    y: usize,
    text: &str,
    max_len: usize,
) -> Result<()> {
    write_trainer_card_text(font, full_font, target, x, y, text, max_len)
}

fn draw_trainer_card_text_tiles(
    font: &image::RgbaImage,
    full_font: &image::RgbaImage,
    text: &str,
    x_px: usize,
    y_px: usize,
    target: &mut [u8],
) -> Result<()> {
    let mut cursor_x = x_px;
    for token in tokenize_name_entry_string(text) {
        let tile_id = name_entry_token_tile(&token)
            .with_context(|| format!("unsupported Trainer Card glyph {token:?}"))?;
        if tile_id != NAME_ENTRY_SPACE_TILE {
            draw_trainer_card_font_tile(font, full_font, tile_id, cursor_x, y_px, target)?;
        }
        cursor_x += SOURCE_TILE_SIZE;
    }
    Ok(())
}

fn draw_trainer_card_font_tile(
    font: &image::RgbaImage,
    full_font: &image::RgbaImage,
    tile_id: u8,
    dest_x: usize,
    dest_y: usize,
    target: &mut [u8],
) -> Result<()> {
    if tile_id >= 0x80 {
        let tile_index = usize::from(tile_id - 0x80);
        blit_time_set_tile_image(
            font,
            (tile_index % 16) * SOURCE_TILE_SIZE,
            (tile_index / 16) * SOURCE_TILE_SIZE,
            dest_x,
            dest_y,
            false,
            false,
            true,
            target,
        );
        return Ok(());
    }
    let tile_index = usize::from(tile_id);
    let tiles_per_row = full_font.width() as usize / SOURCE_TILE_SIZE;
    if tiles_per_row == 0 {
        anyhow::bail!(
            "Trainer Card full font has invalid width {}",
            full_font.width()
        );
    }
    blit_time_set_tile_image(
        full_font,
        (tile_index % tiles_per_row) * SOURCE_TILE_SIZE,
        (tile_index / tiles_per_row) * SOURCE_TILE_SIZE,
        dest_x,
        dest_y,
        false,
        false,
        true,
        target,
    );
    Ok(())
}

fn format_trainer_card_money(amount: u32) -> String {
    let digits = format!("{:>6}", amount.min(999_999));
    let first_digit = digits
        .find(|character: char| character.is_ascii_digit())
        .expect("formatted Trainer Card money always contains a digit");
    format!("{}¥{}", &digits[..first_digit], &digits[first_digit..])
}

fn draw_trainer_card_tile(
    portrait: &image::RgbaImage,
    trainer_tiles: &image::RgbaImage,
    right_corner: &image::RgbaImage,
    status_tiles: &image::RgbaImage,
    leaders: Option<&image::RgbaImage>,
    tile: u8,
    dest_tile_x: usize,
    dest_tile_y: usize,
    palette: &Palette,
    target: &mut [u8],
) -> Result<()> {
    let (source, source_index) = if tile < 35 {
        (portrait, usize::from(tile))
    } else if tile == TRAINER_CARD_RIGHT_CORNER_INDEX {
        (right_corner, 0)
    } else if (TRAINER_CARD_TILE_BASE..TRAINER_CARD_TILE_BASE + 6).contains(&tile) {
        (trainer_tiles, usize::from(tile - TRAINER_CARD_TILE_BASE))
    } else if let Some(leaders) = leaders.filter(|_| tile >= TRAINER_CARD_STATUS_TILE_BASE) {
        (leaders, usize::from(tile - TRAINER_CARD_STATUS_TILE_BASE))
    } else if (TRAINER_CARD_STATUS_TILE_BASE..TRAINER_CARD_STATUS_TILE_BASE + 6).contains(&tile) {
        (
            status_tiles,
            usize::from(tile - TRAINER_CARD_STATUS_TILE_BASE),
        )
    } else {
        anyhow::bail!("unsupported Trainer Card tile id 0x{tile:02x}");
    };
    blit_trainer_card_palette_tile(
        source,
        source_index,
        dest_tile_x * SOURCE_TILE_SIZE,
        dest_tile_y * SOURCE_TILE_SIZE,
        palette,
        target,
    );
    Ok(())
}

fn blit_trainer_card_palette_tile(
    source: &image::RgbaImage,
    source_index: usize,
    dest_x: usize,
    dest_y: usize,
    palette: &Palette,
    target: &mut [u8],
) {
    const TARGET_WIDTH: usize = TRAINER_CARD_TILE_WIDTH * SOURCE_TILE_SIZE;
    let tiles_per_row = (source.width() as usize / SOURCE_TILE_SIZE).max(1);
    let source_x = (source_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (source_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        for col in 0..SOURCE_TILE_SIZE {
            let pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            if pixel[3] == 0 {
                continue;
            }
            let palette_index = palette_index_from_gray(pixel[0]);
            let [red, green, blue] = palette[palette_index];
            let offset = ((dest_y + row) * TARGET_WIDTH + dest_x + col) * 4;
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn trainer_card_tile_palette(player_gender: u8, x: usize, y: usize) -> usize {
    if (TRAINER_CARD_PORTRAIT_X..TRAINER_CARD_PORTRAIT_X + TRAINER_CARD_PORTRAIT_WIDTH).contains(&x)
        && (TRAINER_CARD_PORTRAIT_Y..TRAINER_CARD_PORTRAIT_Y + TRAINER_CARD_PORTRAIT_HEIGHT)
            .contains(&y)
    {
        return if player_gender == PLAYER_GENDER_FEMALE {
            1
        } else {
            0
        };
    }
    if x == 18 && y == 1 {
        return if player_gender == PLAYER_GENDER_MALE {
            1
        } else {
            0
        };
    }
    if (11..13).contains(&y) {
        if (2..6).contains(&x) {
            return 1;
        }
        if (6..10).contains(&x) {
            return 2;
        }
        if (10..14).contains(&x) {
            return 3;
        }
        if (14..18).contains(&x) {
            return 4;
        }
    }
    if (14..16).contains(&y) {
        if (2..6).contains(&x) {
            return 5;
        }
        if (6..10).contains(&x) {
            return 6;
        }
        if (10..14).contains(&x) {
            return 7;
        }
        if player_gender == PLAYER_GENDER_FEMALE && (14..18).contains(&x) {
            return 1;
        }
    }
    if player_gender == PLAYER_GENDER_MALE {
        1
    } else {
        0
    }
}

fn load_trainer_card_palettes(asset_root: &AssetRoot) -> Result<Vec<Palette>> {
    const TRAINER_PALETTE_FILES: [&str; 8] = [
        "cal", "falkner", "bugsy", "whitney", "morty", "chuck", "jasmine", "pryce",
    ];
    let trainer_palette_dir = asset_root.runtime_assets().join("gfx/trainers");
    let mut palettes = Vec::with_capacity(TRAINER_PALETTE_FILES.len());
    for stem in TRAINER_PALETTE_FILES {
        let path = trainer_palette_dir.join(format!("{stem}.gbcpal"));
        palettes.push(
            load_gbcpal_palette(&path)
                .with_context(|| format!("load Trainer Card palette {}", path.display()))?,
        );
    }
    Ok(palettes)
}

fn load_trainer_card_badge_palette(asset_root: &AssetRoot) -> Result<Palette> {
    load_named_predef_palette(asset_root, "PREDEFPAL_CGB_BADGE")
}

fn load_named_predef_palette(asset_root: &AssetRoot, palette_name: &str) -> Result<Palette> {
    let path = asset_root.runtime_assets().join("gfx/sgb/predef.pal");
    let text = crate::read_runtime_asset_to_string(&path)
        .with_context(|| format!("read predefined palette {}", path.display()))?;
    let line = text
        .lines()
        .find(|line| {
            line.split_once(';')
                .is_some_and(|(_, comment)| comment.split_whitespace().next() == Some(palette_name))
        })
        .with_context(|| format!("{} has no {palette_name} entry", path.display()))?;
    let rgb = line
        .split_once(';')
        .map(|(rgb, _)| rgb)
        .with_context(|| format!("{palette_name} entry has no comment separator"))?
        .trim()
        .strip_prefix("RGB")
        .with_context(|| format!("{palette_name} entry does not begin with RGB"))?;
    let components = rgb
        .split(',')
        .map(|component| component.trim().parse::<u8>())
        .collect::<std::result::Result<Vec<_>, _>>()
        .with_context(|| format!("parse {palette_name} components"))?;
    if components.len() != 12 || components.iter().any(|component| *component > 31) {
        anyhow::bail!("{palette_name} must contain four RGB5 colors, got {components:?}");
    }
    let mut palette = [[0_u8; 3]; 4];
    for (index, color) in components.chunks_exact(3).enumerate() {
        palette[index] = [
            gbc5_to_u8(color[0]),
            gbc5_to_u8(color[1]),
            gbc5_to_u8(color[2]),
        ];
    }
    Ok(palette)
}

fn spawn_visible_clock_reset_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    clock_reset: &VisibleClockResetScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let frame = load_clock_reset_frame(&runtime_shell.asset_root, clock_reset, images)?;
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

const CLOCK_RESET_PROMPT_BOX_X: usize = 0;
const CLOCK_RESET_PROMPT_BOX_Y: usize = 12;
const CLOCK_RESET_PROMPT_BOX_WIDTH: usize = 20;
const CLOCK_RESET_PROMPT_BOX_HEIGHT: usize = 6;
const CLOCK_RESET_YES_NO_BOX_X: usize = 14;
const CLOCK_RESET_YES_NO_BOX_Y: usize = 7;
const CLOCK_RESET_YES_NO_BOX_WIDTH: usize = 6;
const CLOCK_RESET_YES_NO_BOX_HEIGHT: usize = 5;
const CLOCK_RESET_VALUE_BOX_X: usize = 11;
const CLOCK_RESET_VALUE_BOX_Y: usize = 9;
const CLOCK_RESET_VALUE_BOX_WIDTH: usize = 6;
const CLOCK_RESET_VALUE_BOX_HEIGHT: usize = 4;
const CLOCK_RESET_DAY_NAMES: [&str; 7] = ["SUN", "MON", "TUES", "WEDNES", "THURS", "FRI", "SATUR"];

fn load_clock_reset_frame(
    asset_root: &AssetRoot,
    clock_reset: &VisibleClockResetScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let assets = asset_root.runtime_assets();
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode clock-reset font PNG")?
        .to_rgba8();
    let up_arrow = crate::open_runtime_image(assets.join("gfx/font/up_arrow.png"))
        .context("decode source clock-reset up-arrow PNG")?
        .to_rgba8();
    let frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
        .context("decode clock-reset textbox frame PNG")?
        .to_rgba8();

    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel[3] = 255;
    }

    match clock_reset.phase {
        VisibleClockResetPhase::Confirm => {
            draw_time_set_textbox(
                &font,
                &frame,
                clock_reset.prompt_pages.get(clock_reset.prompt_page).context("clock reset missing authored prompt")?,
                CLOCK_RESET_PROMPT_BOX_X,
                CLOCK_RESET_PROMPT_BOX_Y,
                CLOCK_RESET_PROMPT_BOX_WIDTH,
                CLOCK_RESET_PROMPT_BOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_window(
                &frame,
                CLOCK_RESET_YES_NO_BOX_X,
                CLOCK_RESET_YES_NO_BOX_Y,
                CLOCK_RESET_YES_NO_BOX_WIDTH,
                CLOCK_RESET_YES_NO_BOX_HEIGHT,
                &mut data,
            )?;
            let selected = clock_reset.confirm_selection.min(1);
            draw_time_set_text(
                &font,
                if selected == 0 { "▶NO" } else { " NO" },
                (CLOCK_RESET_YES_NO_BOX_X + 1) * SOURCE_TILE_SIZE,
                (CLOCK_RESET_YES_NO_BOX_Y + 1) * SOURCE_TILE_SIZE,
                &mut data,
            )?;
            draw_time_set_text(
                &font,
                if selected == 1 { "▶YES" } else { " YES" },
                (CLOCK_RESET_YES_NO_BOX_X + 1) * SOURCE_TILE_SIZE,
                (CLOCK_RESET_YES_NO_BOX_Y + 2) * SOURCE_TILE_SIZE,
                &mut data,
            )?;
        }
        VisibleClockResetPhase::SetDay | VisibleClockResetPhase::SetHour | VisibleClockResetPhase::SetMinute => {
            draw_visible_restart_clock_values(&font, &frame, &up_arrow, clock_reset, &mut data)?;
        }
        VisibleClockResetPhase::Password | VisibleClockResetPhase::WrongPassword
        | VisibleClockResetPhase::Requested | VisibleClockResetPhase::TimeConfirm
        | VisibleClockResetPhase::TimeWarning | VisibleClockResetPhase::TimeResetDone => {
            draw_time_set_textbox(&font, &frame,
                clock_reset.prompt_pages.get(clock_reset.prompt_page).context("clock reset missing authored prompt")?,
                0, 12, 20, 6, &mut data)?;
            if clock_reset.phase == VisibleClockResetPhase::Password {
                let digits = clock_reset.password_digits.iter().map(|digit| char::from(b'0' + digit)).collect::<String>();
                draw_time_set_text(&font, &digits, 14 * SOURCE_TILE_SIZE, 15 * SOURCE_TILE_SIZE, &mut data)?;
                blit_time_set_tile_image_clipped(&up_arrow, 0, 0,
                    (14 + clock_reset.password_cursor.min(4)) * SOURCE_TILE_SIZE,
                    16 * SOURCE_TILE_SIZE, false, false, true, None, &mut data);
            }
            if clock_reset.phase == VisibleClockResetPhase::TimeResetDone {
                draw_visible_restart_clock_values(&font, &frame, &up_arrow, clock_reset, &mut data)?;
            }
            if clock_reset.phase == VisibleClockResetPhase::TimeConfirm {
                draw_visible_restart_clock_values(&font, &frame, &up_arrow, clock_reset, &mut data)?;
                draw_time_set_window(&frame, 14, 7, 6, 5, &mut data)?;
                draw_time_set_text(&font, if clock_reset.confirm_selection == 0 { "▶YES" } else { " YES" }, 15 * SOURCE_TILE_SIZE, 8 * SOURCE_TILE_SIZE, &mut data)?;
                draw_time_set_text(&font, if clock_reset.confirm_selection == 1 { "▶NO" } else { " NO" }, 15 * SOURCE_TILE_SIZE, 9 * SOURCE_TILE_SIZE, &mut data)?;
            }
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn draw_clock_reset_value_prompt(
    font: &image::RgbaImage,
    frame: &image::RgbaImage,
    prompt: &str,
    value: &str,
    target: &mut [u8],
) -> Result<()> {
    draw_time_set_textbox(
        font,
        frame,
        prompt,
        CLOCK_RESET_PROMPT_BOX_X,
        CLOCK_RESET_PROMPT_BOX_Y,
        CLOCK_RESET_PROMPT_BOX_WIDTH,
        CLOCK_RESET_PROMPT_BOX_HEIGHT,
        target,
    )?;
    draw_time_set_window(
        frame,
        CLOCK_RESET_VALUE_BOX_X,
        CLOCK_RESET_VALUE_BOX_Y,
        CLOCK_RESET_VALUE_BOX_WIDTH,
        CLOCK_RESET_VALUE_BOX_HEIGHT,
        target,
    )?;
    draw_time_set_text(
        font,
        value,
        (CLOCK_RESET_VALUE_BOX_X + 1) * SOURCE_TILE_SIZE,
        (CLOCK_RESET_VALUE_BOX_Y + 1) * SOURCE_TILE_SIZE,
        target,
    )
}

fn spawn_visible_gender_selection_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    gender: &VisibleGenderSelection,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    anyhow::ensure!(
        gender.selected_index < gender.definition.items.len(),
        "gender selection cursor {} is out of range",
        gender.selected_index
    );
    if let Some(designer) = gender.designer {
        let base = visible_gender_label(visible_gender_selected_gender(gender));
        let mut pixels = designer.render(Some(base))?;
        apply_gender_selection_fade(gender.fade_counter, &mut pixels);
        let frame = trainer_card_sprite_frame(pixels, images);
        commit_presented_fullscreen_frame(
            commands, rendered_art, &frame, PresentedFullscreenFrameSource::Transient,
            PRESENTED_FULLSCREEN_BASE_Z, images,
        )?;
        #[cfg(feature = "voxel-view")]
        player_creator::live::new_game(commands, rendered_art, images, gender, false);
        return Ok(());
    }
    let key = GenderArtKey {
        selected_index: gender.selected_index,
        confirmed: gender.confirmed,
        fade_counter: gender.fade_counter,
    };
    if !rendered_art.gender_cache.contains_key(&key) {
        match load_gender_selection_frame(&runtime_shell.asset_root, gender, images) {
            Ok(frame) => {
                rendered_art.gender_errors.remove(&key);
                rendered_art.gender_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .gender_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    let Some(frame) = rendered_art.gender_cache.get(&key).cloned() else {
        return Ok(());
    };
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Cached,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

const GENDER_QUESTION_TEXT: &str = "ARE YOU A BOY? OR\nARE YOU A GIRL?";

fn load_gender_selection_frame(
    asset_root: &AssetRoot,
    gender: &VisibleGenderSelection,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    load_gender_selection_frame_with_black_fade(asset_root, gender, 0, images)
}

fn load_gender_selection_frame_with_black_fade(
    asset_root: &AssetRoot,
    gender: &VisibleGenderSelection,
    black_alpha: u8,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let assets = asset_root.runtime_assets();
    let font = crate::open_runtime_image(assets.join("gfx/font/font.png"))
        .context("decode gender-selection font PNG")?
        .to_rgba8();
    let frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
        .context("decode gender-selection textbox frame PNG")?
        .to_rgba8();
    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel.copy_from_slice(&BOOT_UI_WHITE);
    }

    let menu = &gender.definition;
    let menu_width = menu.right - menu.left + 1;
    let menu_height = menu.bottom - menu.top + 1;
    draw_time_set_textbox(
        &font,
        &frame,
        GENDER_QUESTION_TEXT,
        0,
        TIME_SET_TEXTBOX_Y,
        TIME_SET_SCREEN_TILE_WIDTH,
        TIME_SET_TEXTBOX_HEIGHT,
        &mut data,
    )?;
    draw_time_set_window(
        &frame,
        menu.left,
        menu.top,
        menu_width,
        menu_height,
        &mut data,
    )?;
    for (index, label) in menu.items.iter().enumerate() {
        let cursor = if index == gender.selected_index {
            '▶'
        } else {
            ' '
        };
        draw_time_set_text(
            &font,
            &format!("{cursor}{}", label.to_uppercase()),
            (menu.left + 1) * SOURCE_TILE_SIZE,
            (menu.top + 1 + index * 2) * SOURCE_TILE_SIZE,
            &mut data,
        )?;
    }
    apply_gender_selection_fade(gender.fade_counter, &mut data);
    if black_alpha > 0 {
        let keep = u16::from(255 - black_alpha);
        for pixel in data.chunks_exact_mut(4) {
            for channel in &mut pixel[0..3] {
                *channel = ((u16::from(*channel) * keep) / 255) as u8;
            }
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn load_gender_selection_background(
    palette_path: &Path,
    tile_path: &Path,
) -> Result<[[u8; 4]; SOURCE_TILE_SIZE * SOURCE_TILE_SIZE]> {
    let text = crate::read_runtime_asset_to_string(palette_path)
        .with_context(|| format!("read {}", palette_path.display()))?;
    let mut colors = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        let Some(rest) = line.strip_prefix("RGB") else {
            continue;
        };
        let parts = rest
            .trim()
            .split(',')
            .map(|part| part.trim().parse::<u8>())
            .collect::<Result<Vec<_>, _>>()
            .with_context(|| format!("parse gender palette line {line:?}"))?;
        if parts.len() == 3 {
            colors.push([
                gbc5_to_u8(parts[0]),
                gbc5_to_u8(parts[1]),
                gbc5_to_u8(parts[2]),
                255,
            ]);
        }
    }
    let palette: [[u8; 4]; 4] = colors.try_into().map_err(|colors: Vec<[u8; 4]>| {
        anyhow::anyhow!(
            "gender palette {} must contain exactly four colors, found {}",
            palette_path.display(),
            colors.len()
        )
    })?;
    let tile = crate::read_runtime_asset(tile_path)
        .with_context(|| format!("read {}", tile_path.display()))?;
    if tile.len() != SOURCE_TILE_SIZE * 2 {
        anyhow::bail!(
            "gender background tile {} must contain exactly {} bytes, found {}",
            tile_path.display(),
            SOURCE_TILE_SIZE * 2,
            tile.len()
        );
    }

    let mut pixels = [[0_u8; 4]; SOURCE_TILE_SIZE * SOURCE_TILE_SIZE];
    for row in 0..SOURCE_TILE_SIZE {
        let lo = tile[row * 2];
        let hi = tile[row * 2 + 1];
        for column in 0..SOURCE_TILE_SIZE {
            let bit = 1 << (7 - column);
            let color_index = (((hi & bit != 0) as usize) << 1) | (lo & bit != 0) as usize;
            pixels[row * SOURCE_TILE_SIZE + column] = palette[color_index];
        }
    }
    Ok(pixels)
}

fn gbc5_to_u8(value: u8) -> u8 {
    (value << 3) | (value >> 2)
}

fn apply_gender_selection_fade(fade_counter: u8, target: &mut [u8]) {
    if fade_counter >= VISIBLE_GENDER_FADE_IN_FRAMES {
        return;
    }
    let alpha = u16::from(VISIBLE_GENDER_FADE_IN_FRAMES - fade_counter);
    let denom = u16::from(VISIBLE_GENDER_FADE_IN_FRAMES);
    for pixel in target.chunks_exact_mut(4) {
        for channel in &mut pixel[0..3] {
            let base = u16::from(*channel);
            *channel = ((base * (denom - alpha) + 255 * alpha) / denom) as u8;
        }
    }
}

fn spawn_visible_time_set_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    time_set: &VisibleTimeSetScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let key = TimeSetArtKey {
        phase: time_set.phase,
        startup_palette_step: time_set.startup_palette_step,
        hour: time_set.hour,
        minute: time_set.minute,
        visible_dialog: visible_time_set_visible_dialog(time_set),
        yes_no_index: time_set.yes_no_index,
    };
    if !rendered_art.time_set_cache.contains_key(&key)
        && !rendered_art.time_set_errors.contains_key(&key)
    {
        match load_time_set_frame(&runtime_shell.asset_root, time_set, images) {
            Ok(frame) => {
                rendered_art.time_set_errors.remove(&key);
                rendered_art.time_set_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .time_set_errors
                    .insert(key.clone(), error.to_string());
            }
        }
        retain_bounded_fullscreen_art_key(
            &mut rendered_art.time_set_cache,
            &mut rendered_art.time_set_errors,
            &mut rendered_art.time_set_cache_order,
            key.clone(),
            images,
        );
    }
    let Some(frame) = rendered_art.time_set_cache.get(&key).cloned() else {
        return Ok(());
    };
    commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Cached,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    Ok(())
}

const TIME_SET_SCREEN_TILE_WIDTH: usize = 20;
const TIME_SET_SCREEN_TILE_HEIGHT: usize = 18;
const TIME_SET_TEXTBOX_Y: usize = 12;
const TIME_SET_TEXTBOX_HEIGHT: usize = 6;
const TIME_SET_HOUR_BOX_X: usize = 3;
const TIME_SET_HOUR_BOX_Y: usize = 7;
const TIME_SET_HOUR_BOX_WIDTH: usize = 17;
const TIME_SET_HOUR_BOX_HEIGHT: usize = 4;
const TIME_SET_MINUTE_BOX_X: usize = 11;
const TIME_SET_MINUTE_BOX_Y: usize = 7;
const TIME_SET_MINUTE_BOX_WIDTH: usize = 9;
const TIME_SET_MINUTE_BOX_HEIGHT: usize = 4;
const TIME_SET_YES_NO_BOX_X: usize = 14;
const TIME_SET_YES_NO_BOX_Y: usize = 7;
const TIME_SET_YES_NO_BOX_WIDTH: usize = 6;
const TIME_SET_YES_NO_BOX_HEIGHT: usize = 4;
const TIME_SET_HOUR_TEXT_X: usize = 4;
const TIME_SET_HOUR_TEXT_Y: usize = 9;
const TIME_SET_MINUTE_TEXT_X: usize = 12;
const TIME_SET_MINUTE_TEXT_Y: usize = 9;
const TIME_SET_HOUR_ARROW_X: usize = 11;
const TIME_SET_MINUTE_ARROW_X: usize = 15;
const TIME_SET_ARROW_TOP_Y: usize = 7;
const TIME_SET_ARROW_BOTTOM_Y: usize = 10;

fn load_time_set_frame(
    asset_root: &AssetRoot,
    time_set: &VisibleTimeSetScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if matches!(
        time_set.phase,
        VisibleTimeSetPhase::StartupDelay | VisibleTimeSetPhase::StartupFadeOut
    ) {
        let black_alpha = if time_set.phase == VisibleTimeSetPhase::StartupFadeOut {
            visible_time_set_palette_black_alpha(
                time_set.startup_palette_step,
                time_set.startup_palette_steps,
                false,
            )
        } else {
            0
        };
        return load_gender_selection_frame_with_black_fade(
            asset_root,
            &time_set.startup_gender,
            black_alpha,
            images,
        );
    }
    let assets = asset_root.runtime_assets();
    let font = boot_font::BootFont::load(asset_root)?;
    let frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
        .context("decode time-set textbox frame PNG")?
        .to_rgba8();
    let up_arrow = crate::open_runtime_image(assets.join("gfx/new_game/up_arrow.png"))
        .context("decode time-set up arrow PNG")?
        .to_rgba8();
    let down_arrow = crate::open_runtime_image(assets.join("gfx/new_game/down_arrow.png"))
        .context("decode time-set down arrow PNG")?
        .to_rgba8();

    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; width * height * 4];
    for pixel in data.chunks_exact_mut(4) {
        pixel.copy_from_slice(&BOOT_UI_WHITE);
    }

    if matches!(
        time_set.phase,
        VisibleTimeSetPhase::StartupLoad | VisibleTimeSetPhase::StartupFadeIn
    ) {
        let black_alpha = if time_set.phase == VisibleTimeSetPhase::StartupLoad {
            255
        } else {
            visible_time_set_palette_black_alpha(
                time_set.startup_palette_step,
                time_set.startup_palette_steps,
                true,
            )
        };
        let keep = u16::from(255 - black_alpha);
        for pixel in data.chunks_exact_mut(4) {
            for channel in &mut pixel[0..3] {
                *channel = ((u16::from(*channel) * keep) / 255) as u8;
            }
        }
    }

    match time_set.phase {
        VisibleTimeSetPhase::StartupDelay
        | VisibleTimeSetPhase::StartupFadeOut
        | VisibleTimeSetPhase::StartupLoad
        | VisibleTimeSetPhase::StartupFadeIn => {}
        VisibleTimeSetPhase::SetHour => {
            draw_time_set_textbox(
                &font,
                &frame,
                &time_set.hour_prompt,
                0,
                TIME_SET_TEXTBOX_Y,
                20,
                TIME_SET_TEXTBOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_window(
                &frame,
                TIME_SET_HOUR_BOX_X,
                TIME_SET_HOUR_BOX_Y,
                TIME_SET_HOUR_BOX_WIDTH,
                TIME_SET_HOUR_BOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_arrows(&up_arrow, &down_arrow, TIME_SET_HOUR_ARROW_X, &mut data);
            draw_time_set_text(
                &font,
                &visible_time_set_hour_display(time_set),
                TIME_SET_HOUR_TEXT_X * SOURCE_TILE_SIZE,
                TIME_SET_HOUR_TEXT_Y * SOURCE_TILE_SIZE,
                &mut data,
            )?;
        }
        VisibleTimeSetPhase::SetMinute => {
            draw_time_set_textbox(
                &font,
                &frame,
                &time_set.minute_prompt,
                0,
                TIME_SET_TEXTBOX_Y,
                20,
                TIME_SET_TEXTBOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_window(
                &frame,
                TIME_SET_MINUTE_BOX_X,
                TIME_SET_MINUTE_BOX_Y,
                TIME_SET_MINUTE_BOX_WIDTH,
                TIME_SET_MINUTE_BOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_arrows(&up_arrow, &down_arrow, TIME_SET_MINUTE_ARROW_X, &mut data);
            draw_time_set_text(
                &font,
                &visible_time_set_minute_display(time_set),
                TIME_SET_MINUTE_TEXT_X * SOURCE_TILE_SIZE,
                TIME_SET_MINUTE_TEXT_Y * SOURCE_TILE_SIZE,
                &mut data,
            )?;
        }
        VisibleTimeSetPhase::HourConfirm | VisibleTimeSetPhase::MinuteConfirm => {
            draw_time_set_textbox(
                &font,
                &frame,
                &visible_time_set_visible_dialog(time_set),
                0,
                TIME_SET_TEXTBOX_Y,
                20,
                TIME_SET_TEXTBOX_HEIGHT,
                &mut data,
            )?;
            draw_time_set_window(
                &frame,
                TIME_SET_YES_NO_BOX_X,
                TIME_SET_YES_NO_BOX_Y,
                TIME_SET_YES_NO_BOX_WIDTH,
                TIME_SET_YES_NO_BOX_HEIGHT,
                &mut data,
            )?;
            let cursor = time_set.yes_no_index.min(1);
            draw_time_set_text(
                &font,
                if cursor == 0 { "▶YES" } else { " YES" },
                (TIME_SET_YES_NO_BOX_X + 1) * SOURCE_TILE_SIZE,
                (TIME_SET_YES_NO_BOX_Y + 1) * SOURCE_TILE_SIZE,
                &mut data,
            )?;
            draw_time_set_text(
                &font,
                if cursor == 1 { "▶NO" } else { " NO" },
                (TIME_SET_YES_NO_BOX_X + 1) * SOURCE_TILE_SIZE,
                (TIME_SET_YES_NO_BOX_Y + 2) * SOURCE_TILE_SIZE,
                &mut data,
            )?;
        }
        VisibleTimeSetPhase::WakeDialogue | VisibleTimeSetPhase::FinalReaction => {
            draw_time_set_textbox(
                &font,
                &frame,
                &visible_time_set_visible_dialog(time_set),
                0,
                TIME_SET_TEXTBOX_Y,
                20,
                TIME_SET_TEXTBOX_HEIGHT,
                &mut data,
            )?;
        }
        VisibleTimeSetPhase::Complete => {}
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn visible_time_set_palette_black_alpha(step: u8, steps: u8, fade_in: bool) -> u8 {
    if steps <= 1 {
        return if fade_in { 0 } else { 255 };
    }
    let progress = u16::from(step.saturating_sub(1).min(steps - 1));
    let denominator = u16::from(steps - 1);
    let alpha = ((255 * progress) / denominator) as u8;
    if fade_in { 255 - alpha } else { alpha }
}

fn draw_time_set_textbox(
    font: &impl boot_font::BootFontSource,
    frame: &image::RgbaImage,
    text: &str,
    x_tiles: usize,
    y_tiles: usize,
    width_tiles: usize,
    height_tiles: usize,
    target: &mut [u8],
) -> Result<()> {
    draw_time_set_window(frame, x_tiles, y_tiles, width_tiles, height_tiles, target)?;
    let max_chars_per_line = width_tiles.saturating_sub(2).max(1);
    let max_lines = height_tiles.saturating_sub(2);
    let lines = wrap_boot_text_for_box(text, max_chars_per_line, max_lines);
    let clip_x = (x_tiles + 1) * SOURCE_TILE_SIZE;
    let clip_y = (y_tiles + 1) * SOURCE_TILE_SIZE;
    let clip_width = width_tiles.saturating_sub(2) * SOURCE_TILE_SIZE;
    let clip_height = height_tiles.saturating_sub(2) * SOURCE_TILE_SIZE;
    for (line_index, line) in lines.iter().enumerate() {
        draw_time_set_text_clipped(
            font,
            line,
            (x_tiles + 1) * SOURCE_TILE_SIZE,
            (y_tiles + 2 + line_index) * SOURCE_TILE_SIZE,
            Some((clip_x, clip_y, clip_width, clip_height)),
            target,
        )?;
    }
    Ok(())
}

fn wrap_boot_text_for_box(text: &str, max_chars_per_line: usize, max_lines: usize) -> Vec<String> {
    if max_chars_per_line == 0 || max_lines == 0 {
        return Vec::new();
    }
    let normalized = normalize_boot_text(text);
    let mut lines = Vec::new();
    for raw_line in normalized.split('\n') {
        if raw_line.is_empty() {
            lines.push(String::new());
            if lines.len() >= max_lines {
                break;
            }
            continue;
        }
        let mut current = String::new();
        for raw_word in raw_line.split_whitespace() {
            let mut word = raw_word.to_string();
            if word.contains('@') {
                if !current.is_empty() {
                    lines.push(current.trim_end().to_string());
                    current.clear();
                    if lines.len() >= max_lines {
                        break;
                    }
                }
                word = word.replace('@', "");
                if word.is_empty() {
                    continue;
                }
            }
            let candidate = if current.is_empty() {
                word.clone()
            } else {
                format!("{current} {word}")
            };
            if boot_text_tile_len(&candidate) <= max_chars_per_line {
                current = candidate;
            } else if boot_text_tile_len(&word) > max_chars_per_line {
                if !current.is_empty() {
                    let available =
                        max_chars_per_line.saturating_sub(boot_text_tile_len(&current) + 1);
                    if available > 0 {
                        let (prefix, remainder) = split_boot_word_prefix(&word, available);
                        current.push(' ');
                        current.push_str(&prefix);
                        word = remainder;
                    }
                    lines.push(current);
                    current = String::new();
                    if lines.len() >= max_lines {
                        break;
                    }
                }
                while boot_text_tile_len(&word) > max_chars_per_line {
                    let (prefix, remainder) = split_boot_word_prefix(&word, max_chars_per_line);
                    lines.push(prefix);
                    word = remainder;
                    if lines.len() >= max_lines {
                        break;
                    }
                }
                if lines.len() >= max_lines {
                    current.clear();
                    break;
                }
                current = word;
            } else {
                if !current.is_empty() {
                    lines.push(current);
                    if lines.len() >= max_lines {
                        current = String::new();
                        break;
                    }
                }
                current = word;
            }
        }
        if lines.len() >= max_lines {
            break;
        }
        if !current.is_empty() {
            lines.push(current);
            if lines.len() >= max_lines {
                break;
            }
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines.truncate(max_lines);
    lines
}

fn split_boot_word_prefix(word: &str, max_tiles: usize) -> (String, String) {
    let mut split_at = 0;
    for (index, ch) in word.char_indices() {
        let end = index + ch.len_utf8();
        if boot_text_tile_len(&word[..end]) > max_tiles {
            break;
        }
        split_at = end;
    }
    if split_at == 0 {
        split_at = word.chars().next().map(char::len_utf8).unwrap_or(0);
    }
    (word[..split_at].to_string(), word[split_at..].to_string())
}

fn normalize_boot_text(text: &str) -> String {
    text.replace("<……>", "……")
        .replace("<POKE>", "#")
        .replace('#', "POKé")
}

fn boot_text_tile_len(text: &str) -> usize {
    tokenize_name_entry_string(text)
        .into_iter()
        .filter(|token| token != "@")
        .count()
}

fn draw_time_set_window(
    frame: &image::RgbaImage,
    x_tiles: usize,
    y_tiles: usize,
    width_tiles: usize,
    height_tiles: usize,
    target: &mut [u8],
) -> Result<()> {
    if frame.width() != (SOURCE_TILE_SIZE * 3) as u32
        || frame.height() != (SOURCE_TILE_SIZE * 2) as u32
    {
        anyhow::bail!(
            "time-set frame must be 24x16, got {}x{}",
            frame.width(),
            frame.height()
        );
    }
    let x_px = x_tiles * SOURCE_TILE_SIZE;
    let y_px = y_tiles * SOURCE_TILE_SIZE;
    for y in y_px + SOURCE_TILE_SIZE..y_px + (height_tiles - 1) * SOURCE_TILE_SIZE {
        for x in x_px + SOURCE_TILE_SIZE..x_px + (width_tiles - 1) * SOURCE_TILE_SIZE {
            put_time_set_pixel(target, x, y, BOOT_UI_WHITE);
        }
    }
    blit_time_set_tile_image(frame, 0, 0, x_px, y_px, false, false, false, target);
    blit_time_set_tile_image(
        frame,
        SOURCE_TILE_SIZE * 2,
        0,
        x_px + (width_tiles - 1) * SOURCE_TILE_SIZE,
        y_px,
        false,
        false,
        false,
        target,
    );
    blit_time_set_tile_image(
        frame,
        SOURCE_TILE_SIZE,
        SOURCE_TILE_SIZE,
        x_px,
        y_px + (height_tiles - 1) * SOURCE_TILE_SIZE,
        false,
        false,
        false,
        target,
    );
    blit_time_set_tile_image(
        frame,
        SOURCE_TILE_SIZE * 2,
        SOURCE_TILE_SIZE,
        x_px + (width_tiles - 1) * SOURCE_TILE_SIZE,
        y_px + (height_tiles - 1) * SOURCE_TILE_SIZE,
        false,
        false,
        false,
        target,
    );
    for column in 1..width_tiles - 1 {
        let x = x_px + column * SOURCE_TILE_SIZE;
        blit_time_set_tile_image(
            frame,
            SOURCE_TILE_SIZE,
            0,
            x,
            y_px,
            false,
            false,
            false,
            target,
        );
        blit_time_set_tile_image(
            frame,
            SOURCE_TILE_SIZE,
            0,
            x,
            y_px + (height_tiles - 1) * SOURCE_TILE_SIZE,
            false,
            false,
            false,
            target,
        );
    }
    for row in 1..height_tiles - 1 {
        let y = y_px + row * SOURCE_TILE_SIZE;
        blit_time_set_tile_image(
            frame,
            0,
            SOURCE_TILE_SIZE,
            x_px,
            y,
            false,
            false,
            false,
            target,
        );
        blit_time_set_tile_image(
            frame,
            0,
            SOURCE_TILE_SIZE,
            x_px + (width_tiles - 1) * SOURCE_TILE_SIZE,
            y,
            false,
            false,
            false,
            target,
        );
    }
    Ok(())
}

fn draw_time_set_arrows(
    up_arrow: &image::RgbaImage,
    down_arrow: &image::RgbaImage,
    x_tiles: usize,
    target: &mut [u8],
) {
    blit_time_set_tile_image(
        up_arrow,
        0,
        0,
        x_tiles * SOURCE_TILE_SIZE,
        TIME_SET_ARROW_TOP_Y * SOURCE_TILE_SIZE,
        false,
        false,
        true,
        target,
    );
    blit_time_set_tile_image(
        down_arrow,
        0,
        0,
        x_tiles * SOURCE_TILE_SIZE,
        TIME_SET_ARROW_BOTTOM_Y * SOURCE_TILE_SIZE,
        false,
        false,
        true,
        target,
    );
}

fn draw_time_set_text(
    font: &impl boot_font::BootFontSource,
    text: &str,
    x_px: usize,
    y_px: usize,
    target: &mut [u8],
) -> Result<()> {
    draw_time_set_text_clipped(font, text, x_px, y_px, None, target)
}

fn draw_time_set_text_clipped(
    font: &impl boot_font::BootFontSource,
    text: &str,
    x_px: usize,
    y_px: usize,
    clip: Option<(usize, usize, usize, usize)>,
    target: &mut [u8],
) -> Result<()> {
    let mut cursor_x = x_px;
    let mut cursor_y = y_px;
    for token in tokenize_name_entry_string(text) {
        if token == "\n" {
            cursor_x = x_px;
            cursor_y += SOURCE_TILE_SIZE;
            continue;
        }
        let tile_id = font
            .token_tile(&token)
            .with_context(|| format!("unsupported boot text glyph {token:?}"))?;
        draw_time_set_font_tile_clipped(font, tile_id, cursor_x, cursor_y, clip, target)?;
        cursor_x += SOURCE_TILE_SIZE;
    }
    Ok(())
}

fn draw_time_set_font_tile_clipped(
    font: &impl boot_font::BootFontSource,
    tile_id: u8,
    dest_x: usize,
    dest_y: usize,
    clip: Option<(usize, usize, usize, usize)>,
    target: &mut [u8],
) -> Result<()> {
    if tile_id == 0 || tile_id == NAME_ENTRY_SPACE_TILE {
        return Ok(());
    }
    let (font, font_index) = font.glyph(tile_id)?;
    let tiles_per_row = font.width() as usize / SOURCE_TILE_SIZE;
    if tiles_per_row == 0 {
        anyhow::bail!("time-set font has invalid width {}", font.width());
    }
    let source_x = (font_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (font_index / tiles_per_row) * SOURCE_TILE_SIZE;
    blit_time_set_tile_image_clipped(
        font, source_x, source_y, dest_x, dest_y, false, false, true, clip, target,
    );
    Ok(())
}

fn put_time_set_pixel(target: &mut [u8], x: usize, y: usize, rgba: [u8; 4]) {
    const TARGET_WIDTH: usize = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    const TARGET_HEIGHT: usize = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    if x >= TARGET_WIDTH || y >= TARGET_HEIGHT {
        return;
    }
    let offset = (y * TARGET_WIDTH + x) * 4;
    target[offset] = rgba[0];
    target[offset + 1] = rgba[1];
    target[offset + 2] = rgba[2];
    target[offset + 3] = rgba[3];
}

fn blit_time_set_tile_image(
    source: &image::RgbaImage,
    source_x: usize,
    source_y: usize,
    dest_x: usize,
    dest_y: usize,
    xflip: bool,
    yflip: bool,
    white_transparent: bool,
    target: &mut [u8],
) {
    blit_time_set_tile_image_clipped(
        source,
        source_x,
        source_y,
        dest_x,
        dest_y,
        xflip,
        yflip,
        white_transparent,
        None,
        target,
    );
}

fn blit_time_set_tile_image_clipped(
    source: &image::RgbaImage,
    source_x: usize,
    source_y: usize,
    dest_x: usize,
    dest_y: usize,
    xflip: bool,
    yflip: bool,
    white_transparent: bool,
    clip: Option<(usize, usize, usize, usize)>,
    target: &mut [u8],
) {
    const TARGET_WIDTH: usize = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    const TARGET_HEIGHT: usize = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let clip_right = clip.map(|(x, _, width, _)| x.saturating_add(width));
    let clip_bottom = clip.map(|(_, y, _, height)| y.saturating_add(height));
    for row in 0..SOURCE_TILE_SIZE {
        for col in 0..SOURCE_TILE_SIZE {
            let sample_x = if xflip {
                SOURCE_TILE_SIZE - 1 - col
            } else {
                col
            };
            let sample_y = if yflip {
                SOURCE_TILE_SIZE - 1 - row
            } else {
                row
            };
            let sx = source_x + sample_x;
            let sy = source_y + sample_y;
            if sx >= source.width() as usize || sy >= source.height() as usize {
                continue;
            }
            let dx = dest_x + col;
            let dy = dest_y + row;
            if dx >= TARGET_WIDTH || dy >= TARGET_HEIGHT {
                continue;
            }
            if let Some((clip_x, clip_y, _, _)) = clip {
                if dx < clip_x
                    || dy < clip_y
                    || clip_right.is_some_and(|right| dx >= right)
                    || clip_bottom.is_some_and(|bottom| dy >= bottom)
                {
                    continue;
                }
            }
            let pixel = source.get_pixel(sx as u32, sy as u32);
            if pixel[3] == 0 {
                continue;
            }
            if white_transparent && pixel[0] > 248 && pixel[1] > 248 && pixel[2] > 248 {
                continue;
            }
            let offset = (dy * TARGET_WIDTH + dx) * 4;
            target[offset] = pixel[0];
            target[offset + 1] = pixel[1];
            target[offset + 2] = pixel[2];
            target[offset + 3] = pixel[3];
        }
    }
}

fn spawn_visible_oak_intro_screen(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    oak_intro: &VisibleOakIntroSequence,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let mut snapshot = runtime_shell.shell.snapshot()?;
    if oak_intro.current_sprite.as_deref() == Some("PLAYER") {
        snapshot.trainer.player_appearance = rendered_art.northstar_field.snapshot_portrait(
            &runtime_shell.asset_root,
            &snapshot,
            northstar_field::Portrait::Front,
        );
    }
    let trainer = &snapshot.trainer;
    let mut key = oak_intro_art_key(oak_intro, trainer.player_gender);
    key.appearance = trainer.player_appearance;
    key.northstar_view = northstar_volume::View::selected(rendered_art.portraits.enabled);
    #[cfg(feature = "voxel-view")]
    let subject = northstar_portrait::Subject::resolve(
        rendered_art, &runtime_shell.asset_root, oak_intro, trainer, images,
    );
    #[cfg(feature = "voxel-view")]
    let layered = subject.is_some();
    #[cfg(not(feature = "voxel-view"))]
    let layered = false;
    let cached = rendered_art.oak_intro_cache.contains_key(&key);
    if !cached && !rendered_art.oak_intro_errors.contains_key(&key) {
        match compose_oak_intro_screen(
            &runtime_shell.asset_root,
            oak_intro,
            trainer,
            rendered_art,
            images,
            layered,
        ) {
            Ok(frame) => {
                rendered_art.oak_intro_errors.remove(&key);
                rendered_art.oak_intro_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .oak_intro_errors
                    .insert(key.clone(), error.to_string());
            }
        }
        retain_bounded_fullscreen_art_key(
            &mut rendered_art.oak_intro_cache,
            &mut rendered_art.oak_intro_errors,
            &mut rendered_art.oak_intro_cache_order,
            key.clone(),
            images,
        );
    }
    let Some(frame) = rendered_art.oak_intro_cache.get(&key).cloned() else {
        let error = rendered_art
            .oak_intro_errors
            .get(&key)
            .cloned()
            .unwrap_or_else(|| "unknown Oak intro frame render error".to_string());
        anyhow::bail!("required Oak intro frame could not be rendered: {error}");
    };
    let presented = commit_presented_fullscreen_frame(
        commands,
        rendered_art,
        &frame,
        PresentedFullscreenFrameSource::Cached,
        PRESENTED_FULLSCREEN_BASE_Z,
        images,
    )?;
    #[cfg(feature = "voxel-view")]
    if let Some(subject) = subject {
        subject.spawn(commands, oak_intro);
        return Ok(());
    }
    // Repaint the moving subject above the cached dialogue. Animation
    // neither recompiles glyphs nor adds time to the text-page cache key.
    if cached && rendered_art.portraits.enabled
        && !oak_intro.wipe_active && !oak_intro.fade_active && oak_intro.fade_alpha == 0
        && let Some(sprite) = oak_intro_sprite_frame(
            rendered_art, &runtime_shell.asset_root, oak_intro, trainer, images,
        )
        && let Some(portrait) = &rendered_art.northstar_portrait
        && portrait.id == sprite.handle.id() && !portrait.still
    {
        let mut image = images.get_mut(&presented.handle).context("retained welcome LCD")?;
        let pixels = image.data.as_mut().context("welcome pixels")?;
        let end = OAK_INTRO_TEXTBOX_Y * SOURCE_TILE_SIZE * TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE * 4;
        portrait.draw(&mut pixels[..end], oak_intro, true);
    }
    Ok(())
}

const OAK_INTRO_SPRITE_X: usize = 48;
const OAK_INTRO_SPRITE_Y: usize = 32;
const OAK_INTRO_TEXTBOX_Y: usize = 12;
const OAK_INTRO_TEXTBOX_HEIGHT: usize = 6;
const OAK_INTRO_PROMPT_ARROW_X: usize = 18 * SOURCE_TILE_SIZE;
const OAK_INTRO_PROMPT_ARROW_Y: usize = 16 * SOURCE_TILE_SIZE;

fn oak_intro_art_key(oak_intro: &VisibleOakIntroSequence, player_gender: u8) -> OakIntroArtKey {
    OakIntroArtKey {
        appearance: None,
        northstar_view: northstar_volume::View::Classic,
        mode: oak_intro.mode,
        scene_state: oak_intro.scene_state.clone(),
        scene_phase: oak_intro.scene_phase,
        current_sprite: oak_intro.current_sprite.clone(),
        player_gender,
        current_text: oak_intro.current_text.clone(),
        visible_chars: oak_intro.visible_chars,
        waiting_for_input: oak_intro.waiting_for_input,
        blink_visible: oak_intro.waiting_for_input && oak_intro.blink_timer < 30,
        wipe_active: oak_intro.wipe_active,
        wipe_window_x: oak_intro.wipe_window_x,
        fade_active: oak_intro.fade_active,
        fade_alpha: oak_intro.fade_alpha,
    }
}

#[cfg(test)]
fn load_oak_intro_screen_frame(
    asset_root: &AssetRoot,
    oak_intro: &VisibleOakIntroSequence,
    trainer: &crate::RuntimeTrainerSnapshot,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    compose_oak_intro_screen(asset_root, oak_intro, trainer, rendered_art, images, false)
}

fn compose_oak_intro_screen(
    asset_root: &AssetRoot,
    oak_intro: &VisibleOakIntroSequence,
    trainer: &crate::RuntimeTrainerSnapshot,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    layered: bool,
) -> Result<SpriteFrame> {
    let assets = asset_root.runtime_assets();
    let font = boot_font::BootFont::load(asset_root)?;
    let designed = trainer.player_appearance.is_some();
    let width = TIME_SET_SCREEN_TILE_WIDTH * SOURCE_TILE_SIZE;
    let height = TIME_SET_SCREEN_TILE_HEIGHT * SOURCE_TILE_SIZE;
    let mut data = vec![255_u8; width * height * 4];

    if layered {
        data.copy_from_slice(northstar_portrait::backdrop().as_raw());
    } else if let Some(sprite_frame) =
        oak_intro_sprite_frame(rendered_art, asset_root, oak_intro, trainer, images)
    {
        let sprite_image = images
            .get(&sprite_frame.handle)
            .context("Oak intro sprite frame image missing from Bevy assets")?;
        if rendered_art.portraits.enabled || designed {
            let id = sprite_frame.handle.id();
            let cached = &mut rendered_art.northstar_portrait;
            if cached.as_ref().is_some_and(|portrait| portrait.id != id) {
                *cached = None;
            }
            let portrait = cached.get_or_insert_with(|| {
                let player = designed && oak_intro.current_sprite.as_deref() == Some("PLAYER");
                northstar_portrait::Portrait::new(id, sprite_image, player)
            });
            portrait.draw(&mut data, oak_intro, rendered_art.portraits.enabled);
        } else {
            blit_sprite_frame_image(
                sprite_image,
                OAK_INTRO_SPRITE_X,
                OAK_INTRO_SPRITE_Y,
                width,
                height,
                &mut data,
            );
        }
    } else if let Some(sprite) = oak_intro.current_sprite.as_deref() {
        let error = oak_intro_art_error(rendered_art, oak_intro, trainer);
        anyhow::bail!("required Oak intro sprite {sprite} could not be rendered: {error}");
    }

    let dialog = format_oak_intro_dialog(oak_intro);
    if designed {
        let pixels = northstar_portrait::welcome(data, oak_intro, &font, &dialog)?;
        return Ok(trainer_card_sprite_frame(pixels, images));
    }
    if !dialog.is_empty() {
        let textbox_frame = crate::open_runtime_image(assets.join("gfx/frames/1.png"))
            .context("decode Oak intro textbox frame PNG")?
            .to_rgba8();
        draw_time_set_textbox(
            &font,
            &textbox_frame,
            &dialog,
            0,
            OAK_INTRO_TEXTBOX_Y,
            TIME_SET_SCREEN_TILE_WIDTH,
            OAK_INTRO_TEXTBOX_HEIGHT,
            &mut data,
        )?;
        if oak_intro.waiting_for_input && oak_intro.blink_timer < 30 {
            let down_arrow = crate::open_runtime_image(assets.join("gfx/new_game/down_arrow.png"))
                .context("decode Oak intro down-arrow PNG")?
                .to_rgba8();
            blit_time_set_tile_image(
                &down_arrow,
                0,
                0,
                OAK_INTRO_PROMPT_ARROW_X,
                OAK_INTRO_PROMPT_ARROW_Y,
                false,
                false,
                true,
                &mut data,
            );
        }
    }

    if oak_intro.wipe_active {
        // The Game Boy window begins at WX - 7. Intro_WipeInFrontpic moves
        // WX left from $77 to $07, revealing the portrait right-to-left.
        let concealed_width = usize::from(oak_intro.wipe_window_x.saturating_sub(7));
        fill_native_rect(&mut data, width, 0, 0, concealed_width, height, 255);
    }
    if oak_intro.fade_active || oak_intro.fade_alpha > 0 {
        fade_native_to_white(&mut data, oak_intro.fade_alpha);
    }

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn blit_sprite_frame_image(
    source: &Image,
    dest_x: usize,
    dest_y: usize,
    target_width: usize,
    target_height: usize,
    target: &mut [u8],
) {
    let source_width = source.texture_descriptor.size.width as usize;
    let source_height = source.texture_descriptor.size.height as usize;
    for row in 0..source_height {
        for col in 0..source_width {
            let dx = dest_x + col;
            let dy = dest_y + row;
            if dx >= target_width || dy >= target_height {
                continue;
            }
            let source_offset = (row * source_width + col) * 4;
            if source_offset + 3 >= source.data.as_ref().expect("CPU image pixels").len() || source.data.as_ref().expect("CPU image pixels")[source_offset + 3] == 0 {
                continue;
            }
            let target_offset = (dy * target_width + dx) * 4;
            target[target_offset] = source.data.as_ref().expect("CPU image pixels")[source_offset];
            target[target_offset + 1] = source.data.as_ref().expect("CPU image pixels")[source_offset + 1];
            target[target_offset + 2] = source.data.as_ref().expect("CPU image pixels")[source_offset + 2];
            target[target_offset + 3] = 255;
        }
    }
}

fn fill_native_rect(
    target: &mut [u8],
    target_width: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    value: u8,
) {
    for row in y..y.saturating_add(height) {
        for col in x..x.saturating_add(width) {
            let offset = (row * target_width + col) * 4;
            if offset + 3 >= target.len() {
                continue;
            }
            target[offset] = value;
            target[offset + 1] = value;
            target[offset + 2] = value;
            target[offset + 3] = 255;
        }
    }
}

fn fade_native_to_white(target: &mut [u8], alpha: u8) {
    let alpha = u16::from(alpha);
    let inv_alpha = 255_u16.saturating_sub(alpha);
    for pixel in target.chunks_exact_mut(4) {
        pixel[0] = ((u16::from(pixel[0]) * inv_alpha + 255 * alpha) / 255) as u8;
        pixel[1] = ((u16::from(pixel[1]) * inv_alpha + 255 * alpha) / 255) as u8;
        pixel[2] = ((u16::from(pixel[2]) * inv_alpha + 255 * alpha) / 255) as u8;
        pixel[3] = 255;
    }
}

const CREDITS_SCREEN_WIDTH: usize = 20 * SOURCE_TILE_SIZE;
const CREDITS_SCREEN_HEIGHT: usize = 18 * SOURCE_TILE_SIZE;
const CREDITS_MON_FRAME_SIZE: usize = 32;
const CREDITS_FRAMES_PER_SCENE: usize = 4;
fn render_visible_credits_frame(
    asset_root: &AssetRoot,
    credits: &VisibleCreditsScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let sources = load_visible_credits_sources(asset_root)?;
    render_visible_credits_frame_from_sources(&sources, credits, images)
}

fn render_visible_credits_frame_from_sources(
    sources: &CreditsRenderSources,
    credits: &VisibleCreditsScreen,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let mut data = vec![0_u8; CREDITS_SCREEN_WIDTH * CREDITS_SCREEN_HEIGHT * 4];
    if credits.exit_clear_frames_remaining.is_some() {
        fill_visible_credits_rect(
            &mut data,
            0,
            0,
            CREDITS_SCREEN_WIDTH,
            CREDITS_SCREEN_HEIGHT,
            credits.program.exit_clear_color,
        );
    } else {
        let palette_set = sources
            .palette_sets
            .get(usize::from(credits.scene_index & 0x03))
            .context("credits palette set missing")?;
        let bg_palette = &palette_set[0];
        let border_palette = &palette_set[1];
        let text_palette = &palette_set[2];
        fill_visible_credits_rect(
            &mut data,
            0,
            0,
            CREDITS_SCREEN_WIDTH,
            CREDITS_SCREEN_HEIGHT,
            bg_palette[0],
        );
        draw_visible_credits_mon_strip(sources, credits, bg_palette, &mut data)?;
        fill_visible_credits_rect(
            &mut data,
            0,
            5 * SOURCE_TILE_SIZE,
            CREDITS_SCREEN_WIDTH,
            12 * SOURCE_TILE_SIZE,
            text_palette[0],
        );
        draw_visible_credits_border_rows(sources, border_palette, &mut data);
        draw_visible_credits_text(sources, credits, text_palette, &mut data)?;
        if credits.displayed_show_the_end {
            draw_visible_credits_the_end(sources, text_palette, &mut data);
        }
        apply_visible_credits_line_scroll(credits, &mut data);
    }
    let mut image = Image::new(
        Extent3d {
            width: CREDITS_SCREEN_WIDTH as u32,
            height: CREDITS_SCREEN_HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(CREDITS_SCREEN_WIDTH as f32, CREDITS_SCREEN_HEIGHT as f32),
    })
}

fn load_visible_credits_sources(asset_root: &AssetRoot) -> Result<CreditsRenderSources> {
    let mut mon_frames = Vec::with_capacity(4 * CREDITS_FRAMES_PER_SCENE);
    for mon_index in 0..4 {
        for frame_index in 0..CREDITS_FRAMES_PER_SCENE {
            mon_frames.push(load_visible_credits_mon_frame_levels(
                asset_root,
                VisibleCreditsBorderFrame {
                    mon_index,
                    frame_index: frame_index as u8,
                },
            )?);
        }
    }
    Ok(CreditsRenderSources {
        palette_sets: load_credits_palette_sets(asset_root)?,
        mon_frames,
        border_tiles: load_visible_credits_border_tiles(asset_root)?,
        font: load_visible_credits_font_tiles(asset_root)?,
        copyright_tiles: load_visible_credits_copyright_tiles(asset_root)?,
        the_end_levels: load_visible_credits_the_end_levels(asset_root)?,
    })
}

fn load_credits_palette_sets(asset_root: &AssetRoot) -> Result<Vec<[Palette; 3]>> {
    let palette_path = asset_root.runtime_assets().join("gfx/credits/credits.pal");
    let content = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read credits palette {}", palette_path.display()))?;
    let palettes = parse_palette_file(&content, None)?;
    if palettes.len() % 3 != 0 {
        anyhow::bail!(
            "credits palette {} should be grouped in threes, got {} palettes",
            palette_path.display(),
            palettes.len()
        );
    }
    let mut sets = Vec::new();
    for chunk in palettes.chunks(3) {
        sets.push([chunk[0], chunk[1], chunk[2]]);
    }
    if sets.len() != 4 {
        anyhow::bail!(
            "credits palettes should contain exactly 4 scene sets, got {}",
            sets.len()
        );
    }
    Ok(sets)
}

fn draw_visible_credits_mon_strip(
    sources: &CreditsRenderSources,
    credits: &VisibleCreditsScreen,
    palette: &Palette,
    target: &mut [u8],
) -> Result<()> {
    let frame_levels = visible_credits_mon_frame_levels(sources, credits)?;
    for x in (0..CREDITS_SCREEN_WIDTH).step_by(CREDITS_MON_FRAME_SIZE) {
        blit_visible_credits_levels(
            target,
            &frame_levels,
            CREDITS_MON_FRAME_SIZE,
            CREDITS_MON_FRAME_SIZE,
            x,
            0,
            palette,
            false,
        );
    }
    Ok(())
}

fn visible_credits_mon_frame_levels(
    sources: &CreditsRenderSources,
    credits: &VisibleCreditsScreen,
) -> Result<Vec<u8>> {
    let mut levels = vec![2_u8; CREDITS_MON_FRAME_SIZE * CREDITS_MON_FRAME_SIZE];
    if let Some(frame) = credits.border_frame_top {
        let frame_levels = cached_visible_credits_mon_frame_levels(sources, frame)?;
        copy_visible_credits_frame_half(&mut levels, &frame_levels, 0);
    }
    if let Some(frame) = credits.border_frame_bottom {
        let frame_levels = cached_visible_credits_mon_frame_levels(sources, frame)?;
        copy_visible_credits_frame_half(&mut levels, &frame_levels, CREDITS_MON_FRAME_SIZE / 2);
    }
    Ok(levels)
}

fn cached_visible_credits_mon_frame_levels(
    sources: &CreditsRenderSources,
    frame: VisibleCreditsBorderFrame,
) -> Result<&[u8]> {
    let mon_index = usize::from(frame.mon_index % 4);
    let frame_index = usize::from(frame.frame_index) % CREDITS_FRAMES_PER_SCENE;
    sources
        .mon_frames
        .get(mon_index * CREDITS_FRAMES_PER_SCENE + frame_index)
        .map(Vec::as_slice)
        .context("cached credits mon frame is unavailable")
}

fn load_visible_credits_mon_frame_levels(
    asset_root: &AssetRoot,
    frame: VisibleCreditsBorderFrame,
) -> Result<Vec<u8>> {
    let mon = match frame.mon_index % 4 {
        0 => "pichu",
        1 => "smoochum",
        2 => "ditto",
        3 => "igglybuff",
        _ => unreachable!(),
    };
    let path = asset_root
        .runtime_assets()
        .join("gfx/credits")
        .join(format!("{mon}.png"));
    let source = crate::open_runtime_image(&path)
        .with_context(|| format!("decode credits mon frame {}", path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    let expected_height = (CREDITS_MON_FRAME_SIZE * CREDITS_FRAMES_PER_SCENE) as u32;
    if width != CREDITS_MON_FRAME_SIZE as u32 || height != expected_height {
        anyhow::bail!(
            "credits mon frame {} must be {}x{}, got {}x{}",
            path.display(),
            CREDITS_MON_FRAME_SIZE,
            expected_height,
            width,
            height
        );
    }
    let frame_index = usize::from(frame.frame_index) % CREDITS_FRAMES_PER_SCENE;
    extract_visible_credits_levels(
        &source,
        0,
        frame_index * CREDITS_MON_FRAME_SIZE,
        CREDITS_MON_FRAME_SIZE,
        CREDITS_MON_FRAME_SIZE,
    )
}

fn copy_visible_credits_frame_half(target: &mut [u8], source: &[u8], target_y: usize) {
    for row in 0..(CREDITS_MON_FRAME_SIZE / 2) {
        for col in 0..CREDITS_MON_FRAME_SIZE {
            let source_index = (target_y + row) * CREDITS_MON_FRAME_SIZE + col;
            let target_index = (target_y + row) * CREDITS_MON_FRAME_SIZE + col;
            if let (Some(target_level), Some(source_level)) =
                (target.get_mut(target_index), source.get(source_index))
            {
                *target_level = *source_level;
            }
        }
    }
}

fn draw_visible_credits_border_rows(
    sources: &CreditsRenderSources,
    palette: &Palette,
    target: &mut [u8],
) {
    draw_visible_credits_border_row(target, &sources.border_tiles, 4, 4, palette);
    draw_visible_credits_border_row(target, &sources.border_tiles, 17, 0, palette);
}

fn load_visible_credits_border_tiles(asset_root: &AssetRoot) -> Result<Vec<Vec<u8>>> {
    let path = asset_root.runtime_assets().join("gfx/credits/border.png");
    let source = crate::open_runtime_image(&path)
        .with_context(|| format!("decode credits border {}", path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width != 24 || height != 24 {
        anyhow::bail!(
            "credits border {} must be 24x24, got {}x{}",
            path.display(),
            width,
            height
        );
    }
    (0..9)
        .map(|index| {
            extract_visible_credits_levels(
                &source,
                (index % 3) * SOURCE_TILE_SIZE,
                (index / 3) * SOURCE_TILE_SIZE,
                SOURCE_TILE_SIZE,
                SOURCE_TILE_SIZE,
            )
        })
        .collect::<Result<Vec<_>>>()
}

fn draw_visible_credits_border_row(
    target: &mut [u8],
    tiles: &[Vec<u8>],
    row: usize,
    base_index: usize,
    palette: &Palette,
) {
    let mut tile_x = 0;
    for _ in 0..(CREDITS_SCREEN_WIDTH / (SOURCE_TILE_SIZE * 4)) {
        for offset in 0..4 {
            if let Some(tile) = tiles.get(base_index + offset) {
                blit_visible_credits_levels(
                    target,
                    tile,
                    SOURCE_TILE_SIZE,
                    SOURCE_TILE_SIZE,
                    tile_x * SOURCE_TILE_SIZE,
                    row * SOURCE_TILE_SIZE,
                    palette,
                    false,
                );
            }
            tile_x += 1;
        }
    }
}

fn draw_visible_credits_text(
    sources: &CreditsRenderSources,
    credits: &VisibleCreditsScreen,
    palette: &Palette,
    target: &mut [u8],
) -> Result<()> {
    for (row, displayed) in &credits.displayed_text_rows {
        if displayed.token == "COPYRIGHT" {
            draw_visible_credits_copyright(sources, *row, palette, target);
            continue;
        }
        let mut draw_x = 0;
        let draw_y = row * SOURCE_TILE_SIZE;
        for tile_id in &displayed.tiles {
            if *tile_id != 0x7f {
                let levels =
                    sources.font.levels.get(tile_id).with_context(|| {
                        format!("credits font tile 0x{tile_id:02x} unavailable")
                    })?;
                blit_visible_credits_levels(
                    target,
                    levels,
                    SOURCE_TILE_SIZE,
                    SOURCE_TILE_SIZE,
                    draw_x,
                    draw_y,
                    palette,
                    false,
                );
            }
            draw_x += SOURCE_TILE_SIZE;
        }
    }
    Ok(())
}

fn draw_visible_credits_copyright(
    sources: &CreditsRenderSources,
    row: usize,
    palette: &Palette,
    target: &mut [u8],
) {
    let draw_y = row * SOURCE_TILE_SIZE;
    for (tile_index, levels) in sources.copyright_tiles.iter().enumerate() {
        blit_visible_credits_levels(
            target,
            levels,
            SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
            (2 + tile_index) * SOURCE_TILE_SIZE,
            draw_y,
            palette,
            false,
        );
    }
}

fn load_visible_credits_copyright_tiles(asset_root: &AssetRoot) -> Result<Vec<Vec<u8>>> {
    let path = asset_root.runtime_assets().join("gfx/splash/copyright.png");
    let source = crate::open_runtime_image(&path)
        .with_context(|| format!("decode credits copyright {}", path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width != 232 || height != SOURCE_TILE_SIZE as u32 {
        anyhow::bail!(
            "credits copyright {} must be 232x8, got {}x{}",
            path.display(),
            width,
            height
        );
    }
    (0..29)
        .map(|tile_index| {
            extract_visible_credits_levels(
                &source,
                tile_index * SOURCE_TILE_SIZE,
                0,
                SOURCE_TILE_SIZE,
                SOURCE_TILE_SIZE,
            )
        })
        .collect()
}

fn draw_visible_credits_the_end(
    sources: &CreditsRenderSources,
    palette: &Palette,
    target: &mut [u8],
) {
    blit_visible_credits_levels(
        target,
        &sources.the_end_levels,
        64,
        16,
        6 * SOURCE_TILE_SIZE,
        9 * SOURCE_TILE_SIZE,
        palette,
        true,
    );
}

fn load_visible_credits_the_end_levels(asset_root: &AssetRoot) -> Result<Vec<u8>> {
    let path = asset_root.runtime_assets().join("gfx/credits/theend.png");
    let source = crate::open_runtime_image(&path)
        .with_context(|| format!("decode credits The End {}", path.display()))?
        .to_rgba8();
    extract_visible_credits_levels(&source, 0, 0, 64, 16)
}

fn load_visible_credits_font_tiles(asset_root: &AssetRoot) -> Result<CreditsFontTiles> {
    let font_root = asset_root.runtime_assets().join("gfx/font");
    let mut levels = BTreeMap::new();
    load_visible_credits_font_png_tiles(&font_root.join("font.png"), 0x80, true, &mut levels)?;
    load_visible_credits_single_font_tile(&font_root.join("space.png"), 0x7f, &mut levels)?;
    load_visible_credits_font_png_tiles(
        &font_root.join("font_battle_extra.png"),
        0x60,
        false,
        &mut levels,
    )?;
    load_visible_credits_font_extra_tiles(&font_root.join("font_extra.png"), &mut levels)?;
    load_visible_credits_single_font_tile(&font_root.join("up_arrow.png"), 0x61, &mut levels)?;
    load_visible_credits_single_font_tile(&font_root.join("phone_icon.png"), 0x62, &mut levels)?;
    load_visible_credits_frame_tiles(asset_root, &mut levels)?;
    Ok(CreditsFontTiles { levels })
}

fn load_visible_credits_font_png_tiles(
    path: &Path,
    base_tile_id: u16,
    store_zero_based_aliases: bool,
    target: &mut BTreeMap<u16, Vec<u8>>,
) -> Result<()> {
    let source = crate::open_runtime_image(path)
        .with_context(|| format!("decode credits font tiles {}", path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width % SOURCE_TILE_SIZE as u32 != 0 || height % SOURCE_TILE_SIZE as u32 != 0 {
        anyhow::bail!(
            "credits font {} has invalid dimensions {}x{}",
            path.display(),
            width,
            height
        );
    }
    let tiles_wide = width as usize / SOURCE_TILE_SIZE;
    let tile_count = tiles_wide * (height as usize / SOURCE_TILE_SIZE);
    for tile_index in 0..tile_count {
        let levels = extract_visible_credits_levels(
            &source,
            (tile_index % tiles_wide) * SOURCE_TILE_SIZE,
            (tile_index / tiles_wide) * SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
        )?;
        target.insert(base_tile_id + tile_index as u16, levels.clone());
        if store_zero_based_aliases {
            target.entry(tile_index as u16).or_insert(levels);
        }
    }
    Ok(())
}

fn load_visible_credits_font_extra_tiles(
    path: &Path,
    target: &mut BTreeMap<u16, Vec<u8>>,
) -> Result<()> {
    let source = crate::open_runtime_image(path)
        .with_context(|| format!("decode credits font extra {}", path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width != 128 || height != 16 {
        anyhow::bail!(
            "credits font extra {} must be 128x16, got {}x{}",
            path.display(),
            width,
            height
        );
    }
    let tiles_wide = width as usize / SOURCE_TILE_SIZE;
    for offset in 0..22 {
        let tile_index = 3 + offset;
        let levels = extract_visible_credits_levels(
            &source,
            (tile_index % tiles_wide) * SOURCE_TILE_SIZE,
            (tile_index / tiles_wide) * SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
        )?;
        target.insert(0x63 + offset as u16, levels);
    }
    Ok(())
}

fn load_visible_credits_single_font_tile(
    path: &Path,
    tile_id: u16,
    target: &mut BTreeMap<u16, Vec<u8>>,
) -> Result<()> {
    let source = crate::open_runtime_image(path)
        .with_context(|| format!("decode credits font tile {}", path.display()))?
        .to_rgba8();
    let levels = extract_visible_credits_levels(&source, 0, 0, SOURCE_TILE_SIZE, SOURCE_TILE_SIZE)?;
    target.insert(tile_id, levels);
    Ok(())
}

fn load_visible_credits_frame_tiles(
    asset_root: &AssetRoot,
    target: &mut BTreeMap<u16, Vec<u8>>,
) -> Result<()> {
    let path = asset_root.runtime_assets().join("gfx/frames/1.png");
    let source = crate::open_runtime_image(&path)
        .with_context(|| format!("decode credits frame tiles {}", path.display()))?
        .to_rgba8();
    let tile_ids = [0x79_u16, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e];
    for (index, tile_id) in tile_ids.iter().copied().enumerate() {
        let levels = extract_visible_credits_levels(
            &source,
            (index % 3) * SOURCE_TILE_SIZE,
            (index / 3) * SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
            SOURCE_TILE_SIZE,
        )?;
        target.insert(tile_id, levels);
    }
    Ok(())
}

fn extract_visible_credits_levels(
    source: &image::RgbaImage,
    source_x: usize,
    source_y: usize,
    width: usize,
    height: usize,
) -> Result<Vec<u8>> {
    if source_x + width > source.width() as usize || source_y + height > source.height() as usize {
        anyhow::bail!("credits source rect exceeds source image dimensions");
    }
    let mut levels = Vec::with_capacity(width * height);
    for row in 0..height {
        for col in 0..width {
            let pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            levels.push(visible_credits_gray_level(
                pixel[0], pixel[1], pixel[2], pixel[3],
            ));
        }
    }
    Ok(levels)
}

fn visible_credits_gray_level(red: u8, green: u8, blue: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        return 0;
    }
    let value = ((u16::from(red) + u16::from(green) + u16::from(blue)) / 3) as u8;
    if value >= 213 {
        0
    } else if value >= 128 {
        1
    } else if value >= 43 {
        2
    } else {
        3
    }
}

fn fill_visible_credits_rect(
    target: &mut [u8],
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: [u8; 3],
) {
    for row in y..(y + height).min(CREDITS_SCREEN_HEIGHT) {
        for col in x..(x + width).min(CREDITS_SCREEN_WIDTH) {
            let offset = (row * CREDITS_SCREEN_WIDTH + col) * 4;
            target[offset] = color[0];
            target[offset + 1] = color[1];
            target[offset + 2] = color[2];
            target[offset + 3] = 255;
        }
    }
}

fn blit_visible_credits_levels(
    target: &mut [u8],
    levels: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    palette: &Palette,
    transparent_zero: bool,
) {
    for row in 0..height {
        for col in 0..width {
            let target_x = x + col;
            let target_y = y + row;
            if target_x >= CREDITS_SCREEN_WIDTH || target_y >= CREDITS_SCREEN_HEIGHT {
                continue;
            }
            let level = usize::from(*levels.get(row * width + col).unwrap_or(&0)).min(3);
            if transparent_zero && level == 0 {
                continue;
            }
            let color = palette[level];
            let offset = (target_y * CREDITS_SCREEN_WIDTH + target_x) * 4;
            target[offset] = color[0];
            target[offset + 1] = color[1];
            target[offset + 2] = color[2];
            target[offset + 3] = 255;
        }
    }
}

fn apply_visible_credits_line_scroll(credits: &VisibleCreditsScreen, target: &mut [u8]) {
    if credits.ly_override == 0 {
        return;
    }
    let source = target.to_vec();
    let shift = if credits.ly_override < 128 {
        i16::from(credits.ly_override)
    } else {
        i16::from(credits.ly_override) - 256
    };
    if shift == 0 {
        return;
    }
    // Credits_LYOverride writes eight consecutive entries, but the final SCX
    // value remains latched for the following scanline. The ROM therefore
    // scrolls nine visible lines at each border (31..=39 and 135..=143).
    for (start, count) in [(0x1f_usize, 9_usize), (0x87_usize, 9_usize)] {
        for y in start..(start + count).min(CREDITS_SCREEN_HEIGHT) {
            for x in 0..CREDITS_SCREEN_WIDTH {
                let source_x = (x as i16 + shift).rem_euclid(CREDITS_SCREEN_WIDTH as i16) as usize;
                let source_offset = (y * CREDITS_SCREEN_WIDTH + source_x) * 4;
                let target_offset = (y * CREDITS_SCREEN_WIDTH + x) * 4;
                target[target_offset..target_offset + 4]
                    .copy_from_slice(&source[source_offset..source_offset + 4]);
            }
        }
    }
}

fn should_despawn_player_facing_entity(
    retain_player_sprite: bool,
    is_retained_player_sprite: bool,
) -> bool {
    !retain_player_sprite || !is_retained_player_sprite
}

fn object_walking_frame(poses: &OverworldDirectionArt, movement_data: &str) -> Option<SpriteFrame> {
    if object_sprite_is_animated(movement_data) {
        return Some(poses.frame(true));
    }
    // A stationary NPC can walk without turning first. Retain the walk pose
    // up front because position-only updates reuse the existing sprite.
    if crate::core::world::session::object_event_starts_fixed_and_sliding(movement_data) {
        return None;
    }
    poses.walking.clone()
}

fn scripted_actor_has_active_jump(
    movement: Option<&VisibleScriptMovement>,
    object_id: &str,
    frames_remaining: u8,
) -> bool {
    frames_remaining > 1
        && movement.is_some_and(|movement| {
            (movement.object_id == object_id && movement.active_jump_duration.is_some())
                || (movement.follower_object_id.as_deref() == Some(object_id)
                    && movement.follower_active_jump_duration.is_some())
        })
}

fn ledge_jump_has_active_shadow(jump: Option<VisibleLedgeJump>) -> bool {
    // The shadow's tracking counter reaches zero and deletes the temporary
    // object on the sixteenth update, before that landing frame is drawn.
    jump.is_some_and(|jump| jump.frame < 15)
}

fn spawn_overworld_jump_shadow(
    commands: &mut Commands,
    shadow: SpriteFrame,
    actor_x: f32,
    actor_ground_y: f32,
    actor_height: f32,
    actor_direction: Direction,
    actor_id: &str,
    actor_depth: f32,
) {
    let (shadow_x, shadow_y) = jump_shadow_position_from_actor_ground(
        actor_x,
        actor_ground_y,
        actor_height,
        shadow.size,
        actor_direction,
    );
    commands.spawn((
        (Sprite { image: shadow.handle,
                custom_size: Some(shadow.size),
                ..default()
            },
Transform::from_xyz(shadow_x, shadow_y, actor_depth - 0.000_001),),
        PlayerFacingMarker,
        JumpShadowMarker {
            actor_id: actor_id.to_string(),
        },
    ));
}

#[derive(Clone, Copy)]
struct VisibleTrackingObjectMovement {
    target: TilePosition,
    from: Option<TilePosition>,
    frames_remaining: u8,
    total_frames: u8,
}

fn visible_emote_target_movement(
    snapshot: &RuntimeShellSnapshot,
    runtime_shell: &BevyRuntimeShell,
    emote_object: &str,
) -> Result<Option<VisibleTrackingObjectMovement>> {
    let object_id = match emote_object {
        "PLAYER" | "PLAYER_OBJECT" => None,
        "LAST_TALKED" => snapshot.script_events.last_talked_object.as_deref(),
        object_id => Some(object_id),
    };
    let Some(object_id) = object_id else {
        let movement = runtime_shell
            .visible_ledge_jump
            .map(|jump| VisibleTrackingObjectMovement {
                target: snapshot.overworld.tile,
                from: Some(jump.from),
                frames_remaining: 16_u8.saturating_sub(jump.frame),
                total_frames: 16,
            })
            .unwrap_or(VisibleTrackingObjectMovement {
                target: snapshot.overworld.tile,
                from: runtime_shell.player_walk_from,
                frames_remaining: runtime_shell.player_walk_frame_ticks,
                total_frames: runtime_shell.player_walk_total_ticks,
            });
        if movement.from.is_some() && movement.total_frames == 0 {
            anyhow::bail!("tracked player movement has a zero-frame duration");
        }
        return Ok(Some(movement));
    };

    let target = snapshot
        .visible_object_runtime_tiles
        .get(object_id)
        .copied()
        .or_else(|| {
            snapshot.visible_objects.iter().find_map(|object| {
                (object.object_identifier.as_deref() == Some(object_id))
                    .then(|| object_tile_position_checked(object))
                    .flatten()
            })
        });
    let Some(target) = target else {
        // ASM StepFunction_TrackingObject deletes itself as soon as the
        // tracked object slot is empty.
        return Ok(None);
    };
    let trainer_origin = runtime_shell
        .trainer_walk_from
        .as_ref()
        .filter(|(walking_id, _)| walking_id == object_id)
        .map(|(_, from)| *from);
    let from = trainer_origin.or_else(|| runtime_shell.object_walk_from.get(object_id).copied());
    let (frames_remaining, total_frames) = if trainer_origin.is_some() {
        (
            runtime_shell.object_walk_frame_ticks,
            runtime_shell.object_walk_total_ticks,
        )
    } else if from.is_some() {
        let frames_remaining = runtime_shell
            .object_walk_frame_ticks_by_id
            .get(object_id)
            .copied()
            .with_context(|| format!("tracked object {object_id} has no remaining-frame timer"))?;
        let total_frames = runtime_shell
            .object_walk_total_ticks_by_id
            .get(object_id)
            .copied()
            .with_context(|| format!("tracked object {object_id} has no total-frame timer"))?;
        (frames_remaining, total_frames)
    } else {
        (0, 1)
    };
    if from.is_some() && total_frames == 0 {
        anyhow::bail!("tracked object {object_id} has a zero-frame duration");
    }
    Ok(Some(VisibleTrackingObjectMovement {
        target,
        from,
        frames_remaining,
        total_frames,
    }))
}

fn visible_credits_screen_lines(credits: &VisibleCreditsScreen) -> Vec<String> {
    if let Some(ceremony) = credits.hall_of_fame.as_ref() {
        return vec![
            format!("HALL OF FAME {:?}", ceremony.sequence.phase()),
            ceremony
                .rating_text
                .chars()
                .take(ceremony.rating_visible)
                .collect(),
        ];
    }
    let mut lines = credits
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect::<Vec<_>>();
    if credits.show_the_end {
        lines.push("THE END".to_string());
    }
    lines
}

/// Query bundle for the retained viewport renderer. Keeping these queries in
/// one SystemParam avoids Bevy's function-system parameter limit while still
/// allowing the incremental path to update player/NPC transforms in place.
#[derive(SystemParam)]
struct RenderEntityQueries<'w, 's> {
    tiles: Query<'w, 's, Entity, With<PlayfieldTile>>,
    map_base_surfaces: Query<'w, 's, Entity, (With<PlayfieldTile>, Without<PlayfieldPriorityTile>, Without<PlayfieldBridgeTile>)>,
    classic_seam_actors: Query<'w, 's, Entity, With<classic_seam_actors::Projected>>,
    seam_history: Local<'s, classic_seam_actors::History>,
    bridge_surfaces: Query<'w, 's, Entity, With<PlayfieldBridgeTile>>,
    map_priority_surfaces: Query<'w, 's, (), (With<PlayfieldTile>, With<PlayfieldPriorityTile>)>,
    map_sprites: Query<
        'w,
        's,
        &'static mut Transform,
        (
            With<PlayfieldTile>,
            Without<PlayerMarker>,
            Without<VisibleObjectSprite>,
            Without<DialogGlyphMarker>,
            Without<JumpShadowMarker>,
        ),
    >,
    players: Query<'w, 's, Entity, Or<(With<PlayerMarker>, With<PlayerFacingMarker>)>>,
    player_sprites: Query<
        'w,
        's,
        (
            &'static mut Transform,
            &'static mut Sprite,
            &'static mut PlayerSpriteFrames,
        ),
        (
            With<PlayerMarker>,
            Without<DialogGlyphMarker>,
            Without<VisibleIntroSurface>,
        ),
    >,
    ledge_shadows: Query<
        'w,
        's,
        (&'static mut Transform, &'static Sprite),
        (
            With<JumpShadowMarker>,
            Without<PlayerMarker>,
            Without<VisibleObjectSprite>,
            Without<PlayfieldTile>,
            Without<DialogGlyphMarker>,
        ),
    >,
    objects: Query<'w, 's, Entity, With<ObjectMarker>>,
    object_sprites: Query<
        'w,
        's,
        (
            Entity,
            &'static mut VisibleObjectSprite,
            &'static mut Transform,
            &'static mut Sprite,
        ),
        (Without<PlayerMarker>, Without<VisibleIntroSurface>),
    >,
    events: Query<'w, 's, Entity, With<EventMarker>>,
    prompts: Query<'w, 's, Entity, With<FieldPromptMarker>>,
    field_commands: Query<'w, 's, Entity, With<FieldCommandMarker>>,
    map_name_signs: Query<'w, 's, (Entity, &'static MapNameSignMarker)>,
    healing_effects: Query<'w,'s,Entity,With<HealMachineWorldSprite>>,
    scene_dialogs: Query<'w, 's, Entity, With<SceneDialogMarker>>,
    dialog_illustrations: Query<'w, 's, &'static northstar_cast::Illustration>,
    dialog_glyphs: Query<
        'w,
        's,
        (
            Entity,
            &'static DialogGlyphMarker,
            &'static mut Transform,
            &'static mut Sprite,
        ),
        (
            With<DialogGlyphMarker>,
            Without<PlayerMarker>,
            Without<VisibleObjectSprite>,
            Without<VisibleIntroSurface>,
        ),
    >,
    dialog_frame_tiles: Query<
        'w,
        's,
        (Entity, Has<SceneDialogTextBoxBackgroundMarker>),
        With<SceneDialogWindowFrameMarker>,
    >,
    dialog_text_box_backgrounds: Query<'w, 's, Entity, With<SceneDialogTextBoxBackgroundMarker>>,
    yes_no_prompts: Query<'w, 's, Entity, With<YesNoPromptMarker>>,
    intro_surfaces: Query<
        'w,
        's,
        (Entity, &'static mut Sprite),
        (With<VisibleIntroSurface>, Without<PlayerMarker>, Without<JumpShadowMarker>),
    >,
    pokemon_pictures: Query<'w, 's, Entity, With<PokemonPictureMarker>>,
    // Generic title cleanup must never remove the one retained LCD entity.
    // Its pixels are committed in place across every full-screen handoff and
    // it is retired explicitly only after a valid overworld frame is staged.
    title_markers: Query<'w, 's, Entity, (With<TitleScreenMarker>, Without<VisibleIntroSurface>)>,
    battlers: Query<'w, 's, Entity, With<BattleBattlerMarker>>,
    battle_commands: Query<'w, 's, Entity, With<BattleCommandMarker>>,
    fixed_battle_canvases: Query<'w, 's, Entity, With<FixedBattleCanvasMarker>>,
}

fn set_overworld_map_scroll(
    map_sprites: &mut Query<
        &mut Transform,
        (
            With<PlayfieldTile>,
            Without<PlayerMarker>,
            Without<VisibleObjectSprite>,
            Without<DialogGlyphMarker>,
            Without<JumpShadowMarker>,
        ),
    >,
    offset: Vec2,
) {
    // The composited viewport has a base layer and a priority layer.  Both
    // are PlayfieldTile entities and must move as one LCD background during
    // camera interpolation.  `get_single_mut` silently stopped scrolling as
    // soon as the priority layer was introduced because this query then
    // matched two entities.
    for mut transform in map_sprites.iter_mut() {
        // The composite is already the complete 640x576 playfield. Centering
        // it at a half-tile offset exposed a 16px strip of ClearColor on the
        // right and bottom edges; only the live camera interpolation belongs
        // in this transform.
        transform.translation.x = offset.x;
        transform.translation.y = offset.y;
    }
}

fn update_player_facing_art_in_place(
    snapshot: &RuntimeShellSnapshot,
    runtime_shell: &BevyRuntimeShell,
    player_art: canoe_shore::PlayerArt,
    effective_time_of_day: &str,
    tileset_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    player_sprites: &mut Query<
        (
            &mut Transform,
            &mut Sprite,
            &mut PlayerSpriteFrames,
        ),
        (
            With<PlayerMarker>,
            Without<DialogGlyphMarker>,
            Without<VisibleIntroSurface>,
        ),
    >,
) -> Result<bool> {
    if snapshot.overworld_player_hidden {
        return Ok(false);
    }
    let Ok((_, mut sprite, mut retained_frames)) = player_sprites.single_mut()
    else {
        return Ok(false);
    };
    let (sprite_id, sprite_token, palette_override) = player_art;
    let palette_id = resolve_visible_object_palette(
        sprite_token,
        palette_override,
        &snapshot.presentation.sprite_palette_defaults,
    );
    let Some(art) = player_field::art(
        tileset_art,
        &runtime_shell.asset_root,
        sprite_id,
        palette_id,
        effective_time_of_day,
        player_field::local(snapshot),
        images,
    ) else {
        return Ok(false);
    };
    let view = art.views.direction(snapshot.overworld.facing);
    let standing = view.frame(false);
    let walking = view.frame(true);
    sprite.image = standing.handle.clone();
    sprite.custom_size = Some(standing.size);
    sprite.flip_x = false;
    #[cfg(feature = "voxel-view")]
    {
        retained_frames.directional_frames = art.views.player_directions();
    }
    if retained_frames.source_id.as_ref() != sprite_id {
        retained_frames.source_id = Arc::from(sprite_id);
    }
    retained_frames.standing = standing.handle;
    retained_frames.walking = Some(walking.handle);
    retained_frames.strides = art.strides.cloned();
    retained_frames.mirror_walking =
        canoe_shore::mirrors_player_stride(sprite_id, snapshot.overworld.facing);
    Ok(true)
}

fn visible_effective_map_time_of_day<'a>(
    map: &'a crate::RuntimeMapCatalogSnapshot,
    live_time_of_day: &'a str,
    flash_active: bool,
) -> &'a str {
    let declared = map.attributes.time_of_day.as_deref();
    if declared.is_some_and(|value| {
        value.eq_ignore_ascii_case("dark") || value.eq_ignore_ascii_case("darkness")
    }) {
        return if flash_active { "nite" } else { "dark" };
    }
    if map.attributes.environment.as_deref().is_some_and(|value| {
        value.eq_ignore_ascii_case("indoor") || value.eq_ignore_ascii_case("gate")
    }) {
        return "indoor";
    }
    declared.unwrap_or(live_time_of_day)
}

fn queue_existing_entity_despawn(
    commands: &mut Commands,
    queued: &mut std::collections::HashSet<Entity>,
    entity: Entity,
) {
    // Render markers intentionally overlap (a glyph can also be a scene or
    // prompt entity). Queue each entity once across the entire render pass so
    // deferred cleanup is idempotent instead of emitting B0003 storms.
    // Browser 2D sprites are children of persistent fullscreen roots. Plain
    // despawn leaves dead IDs in Children; each new glyph then scans a list
    // that grows for the whole battle. Remove the hierarchy link as well.
    if queued.insert(entity) {
        commands.entity(entity).despawn();
    }
}

fn clear_intro_surface_ownership(commands: &mut Commands, entity: Entity,
    queued_despawns: &std::collections::HashSet<Entity>, clear_visible: bool) {
    // Queries still contain an entity retired earlier in this render pass.
    // Its ownership disappears with the entity; do not queue stale removals.
    if queued_despawns.contains(&entity) { return; }
    commands.entity(entity).queue(move |mut surface: EntityWorldMut| {
        surface.remove::<TitleScreenMarker>();
        if clear_visible { surface.remove::<VisibleIntroSurface>(); }
    });
}

fn visual_world_grid_dimensions(_enabled: bool) -> (i16, i16, i16) {
    #[cfg(feature = "voxel-view")]
    if _enabled {
        return (
            VISUAL_WORLD_HALO_TILES,
            VISUAL_WORLD_TILES_X,
            VISUAL_WORLD_TILES_Y,
        );
    }
    (
        CLASSIC_SCROLL_HALO_TILES,
        CLASSIC_SCROLL_TILES_X,
        CLASSIC_SCROLL_TILES_Y,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct VisualWorldWindow {
    origin: IVec2,
    size: UVec2,
}

// The native LCD and the visual-world atlas are separate row-major surfaces.
// A guide overview intentionally has no halo; its LCD still needs the entire
// padded classic rectangle (plots, priority, shadows, transitions). Scanning
// only the atlas compacted LCD slots and selected unrelated building owners.
fn classic_scan_window(start: IVec2) -> VisualWorldWindow {
    VisualWorldWindow {
        origin: start-IVec2::splat(i32::from(CLASSIC_SCROLL_HALO_TILES)),
        size: UVec2::new(CLASSIC_SCROLL_TILES_X as u32,CLASSIC_SCROLL_TILES_Y as u32),
    }
}
fn union_scan_windows(a: VisualWorldWindow,b: VisualWorldWindow) -> VisualWorldWindow {
    let origin=a.origin.min(b.origin);
    let end=(a.origin+a.size.as_ivec2()).max(b.origin+b.size.as_ivec2());
    VisualWorldWindow {origin,size:(end-origin).as_uvec2()}
}
fn inside_scan_window(window: VisualWorldWindow,p: IVec2) -> bool {
    p.cmpge(window.origin).all() && p.cmplt(window.origin+window.size.as_ivec2()).all()
}

fn visual_world_grid_window(enabled: bool, viewport_origin: IVec2) -> VisualWorldWindow {
    let (halo, width, height) = visual_world_grid_dimensions(enabled);
    let native = viewport_origin - IVec2::splat(i32::from(halo));
    if cfg!(feature = "voxel-view") && enabled {
        // A source metatile is 4x4. Retain the complete drawing at every
        // edge; clipped crown cells otherwise survive as floating 2D shards.
        // Fixed dimensions cover all four phases without resizing on a step.
        VisualWorldWindow {
            origin: IVec2::new(native.x.div_euclid(4) * 4, native.y.div_euclid(4) * 4),
            size: UVec2::new((width as u32 + 6) / 4 * 4, (height as u32 + 6) / 4 * 4),
        }
    } else {
        VisualWorldWindow { origin: native, size: UVec2::new(width as u32, height as u32) }
    }
}

// Rooms keep their existing context; the larger resident acreage belongs to
// outdoor views, including forests whose environment is distinct from routes.
fn visual_world_map_window(
    enabled: bool,
    viewport_origin: IVec2,
    map: &crate::RuntimeMapCatalogSnapshot,
) -> VisualWorldWindow {
    let outdoor = map
        .attributes
        .environment
        .as_deref()
        .or_else(|| {
            map.metadata
                .as_ref()
                .map(|metadata| metadata.environment.as_str())
        })
        .is_some_and(|environment| {
            ["town", "route", "forest"]
                .iter()
                .any(|kind| environment.eq_ignore_ascii_case(kind))
        });
    let regional = outdoor && cfg!(not(target_arch = "wasm32")) && map.map_name.starts_with("Mn");
    if enabled && (!outdoor || regional) && cfg!(feature = "voxel-view") {
        // Native outdoor detail is built in a compact neighborhood. The host
        // and renderer each keep a movement reserve inside its 28-cell halo.
        // Live, doorway and streaming composers must agree on the footprint.
        let halo: i16 = if regional {
            28
        } else if cfg!(feature = "fullscreen-scaling") {
            48
        } else {
            32
        };
        let native = viewport_origin - IVec2::splat(i32::from(halo));
        return VisualWorldWindow {
            origin: IVec2::new(native.x.div_euclid(4) * 4, native.y.div_euclid(4) * 4),
            size: UVec2::new(
                (VIEWPORT_TILES_X as u32 + halo as u32 * 2 + 6) / 4 * 4,
                (VIEWPORT_TILES_Y as u32 + halo as u32 * 2 + 6) / 4 * 4,
            ),
        };
    }
    visual_world_grid_window(enabled, viewport_origin)
}

fn retained_field_dialog_structure_matches(
    text_box_background_count: usize,
    frame_tile_count: usize,
    retained_yes_no_prompt: bool,
    desired_yes_no_prompt: bool,
) -> bool {
    let expected_frame_tile_count = battle_window_frame_tile_count(
        FIELD_TEXT_BOX_WIDTH_TILES as usize,
        FIELD_TEXT_BOX_HEIGHT_TILES as usize,
    ) + usize::from(desired_yes_no_prompt)
        * battle_window_frame_tile_count(
            FIELD_YES_NO_WIDTH_TILES as usize,
            FIELD_YES_NO_HEIGHT_TILES as usize,
        );
    text_box_background_count == 1
        && frame_tile_count == expected_frame_tile_count
        && retained_yes_no_prompt == desired_yes_no_prompt
}

fn acknowledge_rendered_field_text(
    runtime_shell: &mut BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
) {
    runtime_shell.rendered_field_text_identity =
        visible_field_dialog_pages(snapshot, runtime_shell).and_then(|pages| {
            let reveal = runtime_shell.field_text_reveal.as_ref()?;
            visible_field_dialogue_is_entirely_consumed(runtime_shell, snapshot).then(|| {
                (
                    reveal.text.clone(),
                    reveal.page_index.min(pages.len().saturating_sub(1)),
                )
            })
        });
}

fn render_playfield(
    mut commands: Commands,
    mut runtime_shell: ResMut<BevyRuntimeShell>,
    mut rendered: ResMut<RenderedViewport>,
    mut tileset_art: ResMut<RenderedTilesetArt>,
    mut images: ResMut<Assets<Image>>,
    entity_queries: RenderEntityQueries,
    #[cfg(feature = "fullscreen-scaling")] field: Option<Res<ExpandedField>>,
    #[cfg(feature = "fullscreen-scaling")] windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    tick_timer: Option<Res<RuntimeTickTimer>>,
    #[cfg(feature = "voxel-view")] voxel_settings: Option<
        Res<crystal_voxel_view::VoxelViewSettings>,
    >,
    #[cfg(feature = "location-tester")] capture_hold: Option<Res<render_capture::PairedCaptureHold>>,
    #[cfg(feature = "voxel-view")] world_status: Option<Res<crystal_voxel_view::VoxelViewStatus>>,
    #[cfg(feature = "voxel-view")] policy: Option<Res<renderer_policy::RendererPolicy>>,
    #[cfg(feature = "voxel-view")] preload: Option<Res<crystal_voxel_view::DestinationPreload>>,
) {
    #[cfg(all(feature = "native-2d-profile", not(target_arch = "wasm32")))]
    let _profile_span = native_profile::playfield();
    #[cfg(feature = "voxel-view")]
    let _playfield = crystal_voxel_view::loading_trace::span("frame.playfield", || serde_json::json!({}));
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    if runtime_shell.visible_battle_transition.is_some() && tileset_art.battle_models.completed() {
        rendered.snapshot_revision = None;
    }
    if runtime_shell.bell_cut.is_some_and(bell_gust::Cut::covering) {
        return;
    }
    if let Err(error) = safari_catch_visible::restore(&mut runtime_shell) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    if let Some(settings) = voxel_settings.as_deref()
        && settings.enabled == rendered.classic_field_visible
    {
        rendered.select_field_output(settings.enabled, world_status.as_deref());
    }
    #[cfg(feature = "voxel-view")]
    let classic_visible = rendered.classic_field_visible;
    #[cfg(not(feature = "voxel-view"))]
    let classic_visible = true;
    #[cfg(feature = "fullscreen-scaling")]
    {
        let expanded = field.is_some_and(|f| f.0);
        let choices = windows.single().is_ok_and(|window| !single_lcd(window, expanded));
        #[cfg(feature = "voxel-view")]
        let choices = choices && (classic_visible || !voxel_settings.as_ref().is_some_and(|s| s.enabled));
        if tileset_art.expanded_choices != choices {
            // A view change can occur while the menu and cursor are idle.
            tileset_art.expanded_choices = choices;
            rendered.snapshot_revision = None;
            rendered.dialog_key = None;
        }
    }
    #[cfg(feature = "voxel-view")]
    let modeled_entry = !classic_visible && voxel_settings.as_ref().is_some_and(|settings| settings.enabled)
        && world_status.as_ref().is_some_and(|status| status.active);
    #[cfg(feature = "voxel-view")]
    {
        // The field camera has no active map at the title. Follow the
        // selected view from the first frame, including a still opening.
        let portraits = voxel_settings.as_ref().is_some_and(|settings| settings.enabled)
            && policy.as_ref().map_or_else(
                || northstar_opening::enabled(&runtime_shell.runtime),
                |policy| policy.default_3d,
            );
        if tileset_art.portraits.enabled != portraits {
            tileset_art.portraits.enabled = portraits;
            rendered.dialog_key = None;
            tileset_art.keepsakes_movie = None;
            tileset_art.northstar_portrait = None;
            rendered.shell_render_key = None;
        }
    }
    #[cfg(not(feature = "voxel-view"))]
    let modeled_entry = false;
    let movement_subframe = tick_timer.map_or(0.0, |timer| timer.presentation_subframe());
    #[cfg(feature = "voxel-view")]
    // Production always installs the setting. Feature-gated extraction tests
    // that invoke this system in isolation intentionally request the complete
    // optional frame by omitting it.
    let visual_world_enabled = voxel_settings.map_or(true, |settings| settings.enabled) || {
        // A passive comparison needs the same source atlas and actor extraction
        // in both views. Preparing that read-only atlas does not enable 3D.
        #[cfg(feature = "location-tester")]
        { capture_hold.as_ref().is_some_and(|hold| hold.frozen) }
        #[cfg(not(feature = "location-tester"))]
        { false }
    };
    #[cfg(not(feature = "voxel-view"))]
    let visual_world_enabled = false;
    let retain_classic_field = !visual_world_enabled && RETAINED_2D_SURFACES;
    #[cfg(feature = "voxel-view")]
    let visual_world_mode_unchanged = rendered.visual_world_enabled == visual_world_enabled
        && (runtime_shell.visible_battle_transition.is_none() || rendered.transition_modeled == modeled_entry);
    #[cfg(not(feature = "voxel-view"))]
    let visual_world_mode_unchanged = true;
    let RenderEntityQueries {
        tiles,
        map_base_surfaces,
        classic_seam_actors,
        mut seam_history,
        map_priority_surfaces,
        bridge_surfaces,
        mut map_sprites,
        players,
        mut player_sprites,
        mut ledge_shadows,
        objects,
        mut object_sprites,
        events,
        prompts,
        field_commands,
        map_name_signs,
        healing_effects,
        scene_dialogs,
        dialog_illustrations,
        mut dialog_glyphs,
        dialog_frame_tiles,
        dialog_text_box_backgrounds,
        yes_no_prompts,
        mut intro_surfaces,
        pokemon_pictures,
        title_markers,
        battlers,
        battle_commands,
        fixed_battle_canvases,
    } = entity_queries;
    let mut queued_despawns = std::collections::HashSet::new();
    if let Some(splash) = runtime_shell.splash_screen.as_ref() {
        let key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(key) { return; }
        match splash_screen_frame(&runtime_shell, splash, &mut images) {
            Ok(frame) => {
                for entity in tiles.iter().chain(players.iter()).chain(objects.iter()).chain(events.iter())
                    .chain(prompts.iter()).chain(field_commands.iter()).chain(scene_dialogs.iter())
                    .chain(pokemon_pictures.iter()).chain(title_markers.iter()).chain(battlers.iter()).chain(battle_commands.iter()) {
                    queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
                }
                if let Err(error) = commit_presented_fullscreen_frame(&mut commands, &mut tileset_art, &frame,
                    PresentedFullscreenFrameSource::Transient, PRESENTED_FULLSCREEN_BASE_Z, &mut images) {
                    record_visible_render_error(&mut commands, &mut runtime_shell, error); return;
                }
                rendered.map_name = None; rendered.tile = None; rendered.state_hash = None;
                rendered.title_active = true; rendered.shell_render_key = Some(key);
            }
            Err(error) => record_visible_render_error(&mut commands, &mut runtime_shell, error),
        }
        return;
    }
    if let Some(current_intro) = runtime_shell.intro_screen.clone() {
        let mut intro = runtime_shell
            .intro_display_screen
            .clone()
            .unwrap_or_else(|| current_intro.clone());
        // VBlank has already copied hSCX, palettes, BG data, and shadow OAM
        // from the preceding CPU step. The LCD STAT callback runs later in
        // the visible frame and reads the LY table and callback pointer after
        // the current scene step has updated them.
        intro.ly_overrides = current_intro.ly_overrides;
        intro.lcdc_pointer = current_intro.lcdc_pointer;
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        if rendered.title_active {
            // Do not despawn the LCD surface between intro frames.  On macOS
            // the queued despawn/spawn pair can be displayed as a black frame
            // before the new texture upload completes.  Replacing the handle
            // leaves the last complete frame on screen until the next one is
            // ready.
            match intro_scene_frame_for_art_with_bundle(
                &mut tileset_art,
                &runtime_shell.asset_root,
                runtime_shell
                    .shell
                    .runtime()
                    .data()
                    .sprite_anim_bundle
                    .as_str(),
                &intro,
                &mut images,
            ) {
                Some(frame) => {
                    if let Ok((_, mut sprite)) = intro_surfaces.single_mut() {
                        sprite.image = frame.handle;
                        // A title/options/debug overlay can still be present
                        // on the first retained title -> intro handoff. Clear
                        // every predecessor except the retained LCD entity;
                        // subsequent intro frames normally find no work here.
                        let mut despawned = std::collections::HashSet::new();
                        for entity in tiles
                            .iter()
                            .chain(players.iter())
                            .chain(objects.iter())
                            .chain(events.iter())
                            .chain(prompts.iter())
                            .chain(field_commands.iter())
                            .chain(scene_dialogs.iter())
                            .chain(pokemon_pictures.iter())
                            .chain(title_markers.iter())
                            .chain(battlers.iter())
                            .chain(battle_commands.iter())
                        {
                            if despawned.insert(entity) {
                                queue_existing_entity_despawn(
                                    &mut commands,
                                    &mut queued_despawns,
                                    entity,
                                );
                            }
                        }
                        rendered.shell_render_key = Some(shell_render_key);
                        return;
                    }
                }
                None => {
                    for entity in scene_dialogs.iter() {
                        queue_existing_entity_despawn(
                            &mut commands,
                            &mut queued_despawns,
                            entity,
                        );
                    }
                    let key = intro_scene_art_key(&intro);
                    let error = tileset_art
                        .intro_scene_errors
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| "unknown intro art load error".to_string());
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!(
                            "required intro scene {} frame {} could not be rendered: {}",
                            intro.scene_name(),
                            intro.scene_frame_counter,
                            error
                        ),
                    );
                    return;
                }
            }
            // A transition from another title surface (or a stale entity) can
            // legitimately leave no intro entity.  Fall through once to make
            // a fresh surface; subsequent animation updates stay retained.
        }
        let mut despawned = std::collections::HashSet::new();
        for entity in tiles
            .iter()
            .chain(players.iter())
            .chain(objects.iter())
            .chain(events.iter())
            .chain(prompts.iter())
            .chain(field_commands.iter())
            .chain(scene_dialogs.iter())
            .chain(pokemon_pictures.iter())
            .chain(title_markers.iter())
            .chain(battlers.iter())
            .chain(battle_commands.iter())
        {
            if despawned.insert(entity) {
                queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
            }
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_intro_screen(
            &mut commands,
            &runtime_shell,
            &intro,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(credits) = runtime_shell.credits_screen.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_credits_screen(
            &mut commands,
            &runtime_shell,
            &credits,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(delete_save) = runtime_shell.pending_delete_save.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_delete_save_screen(
            &mut commands,
            &runtime_shell,
            &delete_save,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(mystery_gift) = runtime_shell.pending_mystery_gift.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_mystery_gift_screen(
            &mut commands,
            &runtime_shell,
            &mystery_gift,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(clock_reset) = runtime_shell.pending_clock_reset.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_clock_reset_screen(
            &mut commands,
            &runtime_shell,
            &clock_reset,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(title) = runtime_shell.title_menu.as_ref() {
        let shell_render_key = shell_render_key(&runtime_shell);
        let animated = !visible_title_main_menu_active(title)
            && tileset_art
                .northstar_opening_art
                .as_ref()
                .zip(title.northstar_opening.as_ref())
                .is_some_and(|(art, opening)| art.needs_frame(opening));
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) && !animated {
            let art = &mut *tileset_art;
            if let Some(opening) = &title.northstar_opening
                && visible_title_main_menu_active(title)
                && let Some(stage) = &mut art.northstar_opening_art
                && let Some(lcd) = &art.intro_presented_surface
            {
                stage.refresh_menu(opening, lcd, &mut images);
            }
            return;
        }
        // The title owns its own material and pose. Release the movie's
        // precomputed runner models before preparing the menu.
        if tileset_art.keepsakes_movie.is_some() {
            tileset_art.keepsakes_movie = None;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_title_screen(
            &mut commands,
            &runtime_shell,
            title,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        if runtime_shell.options_menu_open {
            match runtime_shell.shell.snapshot() {
                Ok(snapshot) => {
                    if let Err(error) = spawn_options_menu_command_window(
                        &mut commands,
                        &snapshot,
                        &runtime_shell,
                        &mut tileset_art,
                        &runtime_shell.asset_root,
                        &mut images,
                    ) {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                    }
                }
                Err(error) => record_visible_render_error(&mut commands, &mut runtime_shell, error),
            }
        }
        return;
    }
    if let Some(oak_intro) = runtime_shell.pending_oak_intro.as_ref() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_oak_intro_screen(
            &mut commands,
            &runtime_shell,
            oak_intro,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(gender) = runtime_shell.pending_gender_selection.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_gender_selection_screen(
            &mut commands,
            &runtime_shell,
            &gender,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    if let Some(time_set) = runtime_shell.pending_time_set.clone() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in players.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in events.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in title_markers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battlers.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in battle_commands.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        if let Err(error) = spawn_visible_time_set_screen(
            &mut commands,
            &runtime_shell,
            &time_set,
            &mut tileset_art,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    let player_name_choice = runtime_shell
        .pending_name_choice
        .as_ref()
        .filter(|_| {
            runtime_shell.pending_standard_capture.is_none()
                && runtime_shell.pending_gift_pokemon_nickname.is_none()
                && runtime_shell.pending_egg_hatch_nickname.is_none()
                && !safari_visible::owns(&runtime_shell)
        })
        .cloned();
    let player_name_input = runtime_shell
        .pending_name_input
        .as_ref()
        .filter(|input| input.label == "YOUR NAME?")
        .cloned();
    if player_name_choice.is_some() || player_name_input.is_some() {
        let shell_render_key = shell_render_key(&runtime_shell);
        if rendered.title_active && rendered.shell_render_key == Some(shell_render_key) {
            return;
        }
        for entity in tiles
            .iter()
            .chain(players.iter())
            .chain(objects.iter())
            .chain(events.iter())
            .chain(prompts.iter())
            .chain(field_commands.iter())
            .chain(scene_dialogs.iter())
            .chain(pokemon_pictures.iter())
            .chain(title_markers.iter())
            .chain(battlers.iter())
            .chain(battle_commands.iter())
        {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        rendered.map_name = None;
        rendered.tile = None;
        rendered.state_hash = None;
        rendered.dialog_key = None;
        rendered.shell_render_key = Some(shell_render_key);
        rendered.title_active = true;
        let result = if let Some(choice) = player_name_choice.as_ref() {
            spawn_visible_name_choice_screen(
                &mut commands,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
                choice,
            )
        } else {
            spawn_visible_name_entry_screen(
                &mut commands,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
                player_name_input
                    .as_ref()
                    .expect("player name input was checked above"),
            )
        };
        if let Err(error) = result {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        return;
    }
    // A freshly spawned base/priority pair is deferred until this system
    // completes. Keep the previous complete LCD presenter through that first
    // field extraction, then retire it on the next update once both layers
    // are independently query-visible. This check precedes the idle fast path
    // so a visually stable field cannot strand the pending presenter.
    // A closed field screen can resume directly into a dialogue-only fast
    // path. Retire its presenter here too: that path never reaches the full
    // compositor's release step. A different map still waits for staging.
    let returning_to_staged_field = rendered.map_name.as_deref()
        == Some(runtime_shell.shell.session().overworld().map.name.as_str());
    if tileset_art.presented_fullscreen_entity.is_some()
        && (tileset_art.presented_fullscreen_release_pending || returning_to_staged_field)
        && !retained_field_fullscreen_active(&runtime_shell)
        && map_base_surfaces.iter().next().is_some()
        && map_priority_surfaces.iter().next().is_some()
    {
        if let Some(entity) = tileset_art.presented_fullscreen_entity {
            queued_despawns.insert(entity);
        }
        remove_presented_fullscreen_entity(&mut commands, &mut tileset_art);
    }
    let object_motion_active = runtime_shell.object_walk_frame_ticks > 0
        || !runtime_shell.object_walk_frame_ticks_by_id.is_empty();
    let object_motion_just_landed = rendered.object_motion_active && !object_motion_active;
    rendered.object_motion_active = object_motion_active;
    // Avoid snapshot/checksum work on idle frames. Gameplay actions bump the
    // revision; walking animation and queued audio are the only visual work
    // that can legitimately require a refresh without a new snapshot.
    if rendered.snapshot_revision == Some(runtime_shell.snapshot_revision)
        && visual_world_mode_unchanged
        && runtime_shell.pending_audio.is_empty()
        && runtime_shell.player_walk_frame_ticks == 0
        && runtime_shell.object_walk_frame_ticks == 0
        && runtime_shell.object_walk_frame_ticks_by_id.is_empty()
        && !object_motion_just_landed
    {
        return;
    }
    #[cfg(feature = "voxel-view")]
    let _field_setup = crystal_voxel_view::loading_trace::span("frame.field_setup", || serde_json::json!({}));
    let Ok(current_snapshot) = cached_runtime_snapshot(&mut runtime_shell) else {
        return;
    };
    if npc_trade::active(&runtime_shell) {
        // One retained, opaque LCD owns the offer, party, consent and movie.
        // Keep the field intact underneath it and retire the NPC's text once.
        for entity in scene_dialogs.iter().chain(field_commands.iter()).chain(prompts.iter()) {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        if let Err(error) = npc_trade::render(
            &mut commands, &runtime_shell, &current_snapshot, &mut tileset_art, &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
        rendered.world_key = None;
        rendered.dialog_key = None;
        return;
    }
    let scripted_movement_snapshot = runtime_shell
        .visible_script_movement_scene
        .clone()
        .unwrap_or(current_snapshot);
    let arrival_snapshot = runtime_shell
        .pending_overworld_warp_scene
        .clone()
        .unwrap_or(scripted_movement_snapshot);
    let field_snapshot = runtime_shell
        .field_notice_scene
        .as_ref()
        .filter(|_| {
            runtime_shell.field_notice.is_some()
                // Fishing commits its battle before Cast/Hook/Pause finish.
                // Keep the original field visible until its bite text is acknowledged.
                || runtime_shell.visible_fishing_animation.is_some()
                || runtime_shell.pending_field_notice_effect_frames.is_some()
                || matches!(
                    runtime_shell.visible_fly_animation,
                    Some(VisibleFlyAnimation {
                        phase: VisibleFlyAnimationPhase::From,
                        ..
                    })
                )
                || (runtime_shell.visible_waterfall_animation.is_some()
                    && runtime_shell.field_notice.is_none())
        })
        .cloned()
        .unwrap_or(arrival_snapshot);
    // The last "used" page can close before its animation starts drawing.
    // The resolved turn may already have brought a Dig/Fly user back.
    let animating_hidden_battler = runtime_shell
        .visible_move_animations
        .front()
        .is_some_and(|animation| animation.started)
        && runtime_shell
            .battle_message_scene
            .as_ref()
            .and_then(|scene| scene.battle.as_ref())
            .is_some_and(|battle| battle.player_semi_invulnerable || battle.enemy_semi_invulnerable);
    // Deferred evolutions may already have narration queued behind the
    // learner's result. Keep its portrait and moves on the current party.
    let retained_battle_presentation = runtime_shell.move_learn_result.is_none()
        && (!runtime_shell.battle_messages.is_empty()
        || animating_hidden_battler
        || runtime_shell
            .battle_exp_tween
            .as_ref()
            .is_some_and(|tween| tween.started)
        || runtime_shell
            .battle_level_stats
            .front()
            .is_some_and(|stats| stats.active));
    if retained_battle_presentation && runtime_shell.battle_message_scene.is_none() {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!("retained battle presentation has no retained battle scene"),
        );
        return;
    }
    if retained_battle_presentation {
        northstar_evolution::retain_original_forms(&mut runtime_shell);
    }
    let mut snapshot = if retained_battle_presentation
        || matches!(
            runtime_shell.visible_blackout_phase,
            Some(VisibleBlackoutPhase::FadeOut | VisibleBlackoutPhase::WhiteHold { .. })
        ) {
        runtime_shell
            .battle_message_scene
            .as_ref()
            .cloned()
            .unwrap_or(field_snapshot)
    } else {
        field_snapshot
    };
    #[cfg(any(feature = "fullscreen-scaling", feature = "voxel-view"))]
    if snapshot.battle.is_none()
        && let Err(error) = object_presentation::expand_shared(&mut snapshot, &runtime_shell)
    {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    if snapshot.battle.is_none() && !runtime_shell.follower_visible_tile_overrides.is_empty() {
        let snapshot = Arc::make_mut(&mut snapshot);
        for (object_id, tile) in &runtime_shell.follower_visible_tile_overrides {
            snapshot
                .visible_object_runtime_tiles
                .insert(object_id.clone(), *tile);
        }
    }
    let shiny_partner_index = northstar_rescue::stage(&mut snapshot, &runtime_shell);
    tileset_art.selected_window_frame_id = textbox_frame_id(snapshot.trainer.options.frame);
    tileset_art.northstar_windows.active = minnesota_map_active(&snapshot);
    // Follow the actually displayed field, including retained warp scenes.
    let desired_sign = field_arrival_sign(&mut rendered, &mut runtime_shell, &snapshot);
    let retain_map_name_sign = desired_sign.as_ref().is_some_and(|desired| {
        let mut signs = map_name_signs.iter();
        signs.next().is_some_and(|(_, marker)| marker == desired)
            && signs.all(|(_, marker)| marker == desired)
    });
    let sign_reconciled = retain_map_name_sign
        || (desired_sign.is_none() && map_name_signs.iter().next().is_none());
    let terminal_battle_scene = retained_battle_presentation
        .then(|| runtime_shell.battle_message_scene.clone())
        .flatten();
    let capture_pokedex_active = runtime_shell.pokedex_menu_open
        && runtime_shell.pokedex_scripted_entry
        && runtime_shell.pending_standard_capture.is_some();
    // A wild encounter is committed before its last walking step finishes.
    // Its pending transition still owns the overworld, even at frame zero.
    // The post-catch Dex owns the whole LCD while the capture remains live.
    let battle_canvas_active = runtime_shell.visible_battle_transition.is_none()
        && !capture_pokedex_active
        && (snapshot.battle.is_some() || terminal_battle_scene.is_some());
    #[cfg(feature = "voxel-view")]
    // Classic battles draw their own LCD. Skip rig and arena extraction for
    // players who have not selected 3D. Capture tools also inspect this frame.
    if !visual_world_enabled && !(cfg!(feature = "location-tester") && battle_canvas_active) {
        commands.insert_resource(crystal_render_api::VisualBattleFrame::default());
    } else if let Err(error) = capture_presented_battle(
        &mut commands,
        &snapshot,
        &runtime_shell,
        battle_canvas_active,
        &mut tileset_art,
        &mut images,
    ) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
    }
    let state_hash = snapshot.visual_state_hash;
    let safari_surface_owned = safari_visible::snapshot_owns(&snapshot);
    let safari_surface_missing = safari_surface_owned && battle_commands.iter().next().is_none();
    runtime_shell.battle_lcd_animation_active = snapshot.battle.is_some();
    let shell_render_key = safari_visible::render_key(
        &snapshot,
        battle_animated_shell_render_key(&snapshot, &runtime_shell),
    );
    let map_block_identity = if cfg!(feature = "voxel-view") && visual_world_enabled {
        rendered.connected_blocks.get(&snapshot.overworld.map_name, &snapshot.maps)
    } else {
        visible_map_block_identity(&snapshot)
    };
    let position_key = overworld_render_position_key(&snapshot);
    let player_art = canoe_shore::player_art(&snapshot, Some((&runtime_shell, movement_subframe)));
    let appearance_key = overworld_render_appearance_key(&snapshot, player_art.0);
    // The cached snapshot can predate a weather change while standing still.
    let ground = outdoor_weather_policy::Ground::at(
        &snapshot.overworld.map_name,
        &runtime_shell.shell.session().state().time,
    );
    let snow = ground == outdoor_weather_policy::Ground::Snow;
    let world_key = overworld_render_world_key_from_parts(
        snapshot.overworld.facing,
        map_block_identity,
        position_key,
        appearance_key,
        ground,
    );
    let scene_dialog_entries = visible_scene_dialog_entries(&snapshot, &runtime_shell);
    let illustration = northstar_cast::Illustration::visible(&snapshot, &runtime_shell);
    let dialog_key = scene_dialog_entries.as_ref().ok().map(|entries| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        entries.hash(&mut hasher);
        illustration.hash(&mut hasher);
        tileset_art.portraits.enabled.hash(&mut hasher);
        // Shop entries describe the complete message, while its pixels
        // come from the typewriter. Do not retain the initial blank page
        // when only the revealed character count has changed.
        if snapshot.pending_shop.is_some() || runtime_shell.pc_notice.is_some() {
            runtime_shell
                .field_text_reveal
                .as_ref()
                .map(|reveal| (&reveal.text, reveal.page_index, reveal.visible_chars))
                .hash(&mut hasher);
            // PC item entries retain the inventory while their overlaid text,
            // quantity and YesNoBox change. Those pixels must invalidate the
            // dialog cache even when the selected inventory row is unchanged.
            runtime_shell.pc_notice.hash(&mut hasher);
            runtime_shell.pc_item_quantity.hash(&mut hasher);
            runtime_shell.pc_confirmation.hash(&mut hasher);
            if runtime_shell.pc_confirmation.is_some() {
                runtime_shell.yes_no_cursor.as_ref().map(|cursor|
                    (&cursor.surface_id,cursor.option_index)).hash(&mut hasher);
            }
        }
        runtime_shell
            .field_text_timing
            .as_ref()
            .map(|timing| timing.frames_remaining)
            .hash(&mut hasher);
        field_dialogue_prompt_arrow_visible(&snapshot, &runtime_shell).hash(&mut hasher);
        strict_readonly_cursor_index(&runtime_shell.yes_no_cursor, "ui:yes-no", 2)
            .hash(&mut hasher);
        hasher.finish()
    });
    let dialog_visible = snapshot.ui.text.is_some()
        || snapshot.ui.pending_yes_no.is_some()
        || runtime_shell.field_notice.is_some()
        || runtime_shell.pc_notice.is_some()
        || visible_pokecenter_pc_text_boundary(&runtime_shell).is_some();
    // A held direction can commit the next tile without a landing frame.
    // Start that step at the last viewport, even at a room edge where the
    // viewport no longer moves. Redraws of the same step keep its origin.
    let same_map = rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name);
    let player_walking = runtime_shell.player_walk_frame_ticks > 0
        || runtime_shell.visible_ledge_jump.is_some();
    if !same_map || rendered.tile != Some(snapshot.overworld.tile) {
        rendered.walk_viewport_origin = if same_map && player_walking {
            rendered.viewport_origin
        } else {
            None
        };
    }
    let camera_offset =
        visible_overworld_camera_offset(&rendered, &runtime_shell, movement_subframe);
    if (object_motion_just_landed || (dialog_visible && object_motion_active))
        && same_map
        && let Some((start_x, start_y)) = rendered.viewport_origin
    {
        // Object authority commits the destination tile before Bevy finishes
        // interpolating the retained transform. The semantic world/position
        // keys stay constant throughout a stride. Finish each visible substep
        // even when the dialog-only update below reuses every world entity.
        let _ = update_overworld_sprite_positions(
            &snapshot,
            rendered.bridge_scene,
            movement_subframe,
            runtime_shell.visible_ledge_jump,
            runtime_shell.player_walk_from,
            runtime_shell.player_walk_frame_ticks,
            runtime_shell.player_walk_total_ticks,
            &runtime_shell.object_walk_from,
            &runtime_shell.object_walk_frame_ticks_by_id,
            &runtime_shell.object_walk_total_ticks_by_id,
            runtime_shell.trainer_walk_from.as_ref(),
            runtime_shell.object_walk_frame_ticks,
            runtime_shell.object_walk_total_ticks,
            camera_offset,
            start_x,
            start_y,
            &mut player_sprites,
            &mut ledge_shadows,
            &mut object_sprites,
        );
    }
    // Script text advances one character at a time and changes the semantic
    // checksum every frame. Rebuilding the entire 20x18 map (tiles, NPC
    // sprites, and images) for each character was the source of the 100%+
    // CPU spikes and the apparent one-FPS runtime. Refresh only the dialog
    // layer when the world itself is unchanged.
    let stale_healing_effects=runtime_shell.visible_heal_machine.is_none()
        &&healing_effects.iter().next().is_some();
    let evolution_canvas = runtime_shell.visible_evolution.as_ref().map(northstar_evolution::Scene::visual_phase);
    if evolution_canvas.is_some() && evolution_canvas == rendered.evolution_canvas {
        return;
    }
    let dialog_only_update = evolution_canvas.is_none()
        && rendered.evolution_canvas.is_none()
        && sign_reconciled && !stale_healing_effects && rendered.title_active == false
        // Capture notices belong to the Safari canvas above the field dialog.
        // Its retained command box must be rebuilt when that notice changes.
        && snapshot.safari_prompt.is_none()
        && snapshot.safari.as_ref().is_none_or(|active|
            matches!(active.phase, crate::core::systems::safari::SafariPhase::Exploring))
        // Returning from a full-LCD PC box list needs one complete field
        // compositor pass. Updating only text leaves its old modal canvas
        // and menu frame alive behind the new source save introduction.
        && intro_surfaces.iter().next().is_none()
        && title_markers.iter().next().is_none()
        && visual_world_mode_unchanged
        && rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name)
        && rendered.tile == Some(snapshot.overworld.tile)
        && rendered.world_key == Some(world_key)
        && snapshot.battle.is_none()
        && (snapshot.ui.menu.is_none()
            || visible_pokecenter_pc_text_boundary(&runtime_shell).is_some())
        && snapshot.pending_shop.is_none()
        && snapshot.ui.active_pokemon_picture.is_none()
        && snapshot.pending_move_learn.is_none()
        // The move-learning chooser uses battle-command sprites even after
        // returning to the field. Remove them in a full pass when it closes.
        && battle_commands.iter().next().is_none()
        && runtime_shell.kurt_apricorn_cursor.is_none()
        && runtime_shell.pending_name_input.is_none()
        && runtime_shell.pending_mail_input.is_none()
        && runtime_shell.pending_name_choice.is_none()
        && runtime_shell.pending_time_set.is_none()
        && runtime_shell.pending_oak_intro.is_none()
        && runtime_shell.pending_gender_selection.is_none()
        && runtime_shell.pending_day_of_week.is_none()
        && runtime_shell.visible_balance_overlay.is_none()
        && runtime_shell.visible_mom_bank.is_none()
        && dialog_visible;
    if dialog_only_update && rendered.dialog_key != dialog_key {
        let retained_yes_no_prompt = yes_no_prompts.iter().next().is_some();
        let desired_yes_no_prompt = scene_dialog_yes_no_active(&snapshot, &runtime_shell);
        // A Northstar speech box owns both markers. Its single texture includes
        // the entire frame. A separate yes/no window still owns individual tiles.
        let retained_dialog_frame_tile_count = dialog_frame_tiles
            .iter()
            .map(|(_, full_box)| {
                if full_box {
                    battle_window_frame_tile_count(
                        FIELD_TEXT_BOX_WIDTH_TILES as usize,
                        FIELD_TEXT_BOX_HEIGHT_TILES as usize,
                    )
                } else {
                    1
                }
            })
            .sum();
        let has_retained_dialog_frame = retained_field_dialog_structure_matches(
            dialog_text_box_backgrounds.iter().count(),
            retained_dialog_frame_tile_count,
            retained_yes_no_prompt,
            desired_yes_no_prompt,
        );
        // Every field dialog owns one 20x6 frame and, while yes/no is active,
        // exactly one additional 6x5 frame. Looking only for any retained
        // frame mistook orphaned YesNoBox tiles for the next field textbox;
        // its blank surface then survived while the text fast path updated no
        // usable glyphs. Validate the complete layer before mutating it.
        // A page can cut from a keepsake to the speaker without closing
        // the text window. Glyph updates alone would leave the old picture.
        let previous_art = dialog_illustrations.iter().next().copied();
        if !has_retained_dialog_frame || previous_art != illustration {
            for entity in scene_dialogs.iter() {
                queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
            }
            if let Err(error) = spawn_scene_dialog(
                &mut commands,
                &snapshot,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            rendered.state_hash = Some(state_hash);
            rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
            rendered.dialog_key = dialog_key;
            rendered.shell_render_key = Some(shell_render_key);
            acknowledge_rendered_field_text(&mut runtime_shell, &snapshot);
            return;
        }
        if has_retained_dialog_frame
            && update_scene_dialog_text_content_in_place(
                &mut commands,
                &snapshot,
                &runtime_shell,
                &mut dialog_glyphs,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            )
        {
            rendered.state_hash = Some(state_hash);
            rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
            rendered.dialog_key = dialog_key;
            rendered.shell_render_key = Some(shell_render_key);
            acknowledge_rendered_field_text(&mut runtime_shell, &snapshot);
            return;
        }
        let retained_dialog_frames = dialog_frame_tiles
            .iter()
            .map(|(entity, _)| entity)
            .chain(dialog_text_box_backgrounds.iter())
            .collect::<HashSet<_>>();
        for entity in scene_dialogs
            .iter()
            .filter(|entity| !retained_dialog_frames.contains(entity))
        {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in field_commands.iter() {
            if !retain_map_name_sign || map_name_signs.get(entity).is_err() {
                queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
            }
        }
        for entity in prompts.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        for entity in pokemon_pictures.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
        let dialog_result = if has_retained_dialog_frame {
            spawn_scene_dialog_text_content(
                &mut commands,
                &snapshot,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            )
        } else {
            spawn_scene_dialog(
                &mut commands,
                &snapshot,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            )
        };
        if let Err(error) = dialog_result {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        rendered.state_hash = Some(state_hash);
        rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
        rendered.dialog_key = dialog_key;
        rendered.shell_render_key = Some(shell_render_key);
        acknowledge_rendered_field_text(&mut runtime_shell, &snapshot);
        return;
    }
    if dialog_only_update && rendered.dialog_key == dialog_key {
        // The runtime checksum can advance while text/script bookkeeping is
        // unchanged visually.  Keep every retained world entity and only
        // acknowledge the new semantic revision.
        rendered.state_hash = Some(state_hash);
        rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
        rendered.shell_render_key = Some(shell_render_key);
        acknowledge_rendered_field_text(&mut runtime_shell, &snapshot);
        return;
    }
    if scene_dialog_entries.is_ok_and(|entries| entries.is_empty()) {
        for entity in scene_dialogs.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
    }
    // Save/menu/script bookkeeping can change the semantic checksum without
    // changing any pixels in the overworld. Retain the existing map, player,
    // and object entities in that case; rebuilding them here was the other
    // major source of frame stalls after the tile layer was composited.
    let world_only_update = rendered.evolution_canvas.is_none()
        && runtime_shell.visible_evolution.is_none()
        && sign_reconciled && !stale_healing_effects && !rendered.title_active
        && !safari_surface_owned
        && battle_commands.iter().next().is_none()
        && visual_world_mode_unchanged
        && rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name)
        && rendered.tile == Some(snapshot.overworld.tile)
        && rendered.world_key == Some(world_key)
        && snapshot.battle.is_none()
        && snapshot.ui.text.is_none()
        && snapshot.ui.pending_yes_no.is_none()
        // Closing a dialog changes no world geometry. Do not let the cheap
        // world-only path retain its now-orphaned textbox entities.
        && scene_dialogs.iter().next().is_none()
        && pokemon_pictures.iter().next().is_none()
        && snapshot.ui.menu.is_none()
        && snapshot.pending_shop.is_none()
        && snapshot.ui.active_pokemon_picture.is_none()
        // These menus are shell-owned overlays and are not represented in
        // the core snapshot UI.  They must force a render so opening Options
        // (or the start/party/gear menus) cannot be swallowed by the cheap
        // world-only acknowledgement path.
        && runtime_shell.start_menu_cursor.is_none()
        && !runtime_shell.options_menu_open
        && !runtime_shell.party_menu_open
        && !runtime_shell.pokedex_menu_open
        && !visible_pokegear_screen_active(&runtime_shell)
        && !runtime_shell.trainer_card_open
        && !visible_field_pack_is_open(&runtime_shell)
        && !runtime_shell.save_menu_open
        && runtime_shell.special_boundary.is_none()
        && snapshot.pending_move_learn.is_none()
        && runtime_shell.pending_name_input.is_none()
        && runtime_shell.pending_mail_input.is_none()
        && runtime_shell.pending_name_choice.is_none()
        && runtime_shell.pending_time_set.is_none()
        && runtime_shell.pending_oak_intro.is_none()
        && runtime_shell.pending_gender_selection.is_none()
        && runtime_shell.last_error.is_none()
        && !runtime_debug_overlays_enabled()
        // A changed shell key means an overlay was opened or closed.  Let the
        // normal rebuild path remove stale command-window entities.
        && rendered.shell_render_key == Some(shell_render_key);
    let mut retained_movement_needs_reconcile = false;
    if world_only_update
        && rendered.player_sprite_facing == Some(snapshot.overworld.facing)
        && rendered.player_sprite_mode == Some(snapshot.overworld.mode)
        && (runtime_shell.player_walk_frame_ticks > 0
            || runtime_shell.object_walk_frame_ticks > 0
            || !runtime_shell.object_walk_frame_ticks_by_id.is_empty()
            || rendered.walk_viewport_origin.is_some())
    {
        // The semantic snapshot stays at the destination tile while the LCD
        // is still showing the in-between walking frames. Move the retained
        // sprites only; rebuilding the map here would reintroduce the black
        // flash this fast path exists to prevent.
        if let Some((start_x, start_y)) = rendered.viewport_origin
            && update_overworld_sprite_positions(
                &snapshot,
                rendered.bridge_scene,
                movement_subframe,
                runtime_shell.visible_ledge_jump,
                runtime_shell.player_walk_from,
                runtime_shell.player_walk_frame_ticks,
                runtime_shell.player_walk_total_ticks,
                &runtime_shell.object_walk_from,
                &runtime_shell.object_walk_frame_ticks_by_id,
                &runtime_shell.object_walk_total_ticks_by_id,
                runtime_shell.trainer_walk_from.as_ref(),
                runtime_shell.object_walk_frame_ticks,
                runtime_shell.object_walk_total_ticks,
                camera_offset,
                start_x,
                start_y,
                &mut player_sprites,
                &mut ledge_shadows,
                &mut object_sprites,
            )
        {
            set_overworld_map_scroll(&mut map_sprites, camera_offset);
            if !player_walking {
                rendered.walk_viewport_origin = None;
            }
            rendered.state_hash = Some(state_hash);
            rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
            rendered.shell_render_key = Some(shell_render_key);
            return;
        }
        // The semantic snapshot can be unchanged even when a retained actor
        // is missing or the roster no longer matches. Reconcile the scene
        // below rather than letting an idle acknowledgement retain a stale
        // camera and partially updated actor transforms for the whole step.
        retained_movement_needs_reconcile = true;
    }
    if world_only_update
        && !retained_movement_needs_reconcile
        && rendered.player_sprite_facing == Some(snapshot.overworld.facing)
        && rendered.player_sprite_mode == Some(snapshot.overworld.mode)
    {
        rendered.state_hash = Some(state_hash);
        rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
        rendered.shell_render_key = Some(shell_render_key);
        return;
    }
    let retain_walking_viewport = rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name);
    let map_layers_were_query_visible =
        map_base_surfaces.iter().next().is_some() && map_priority_surfaces.iter().next().is_some();
    let retained_fixed_battle_canvas = battle_canvas_active
        .then(|| fixed_battle_canvases.iter().next())
        .flatten();
    // The first canvas is spawned through deferred commands below. On a
    // modeled Minnesota handoff the transition already covered this field.
    // Waiting for the canvas query would repaint the entire hidden street
    // and upload its LCD textures on the same frame as the arena reveal.
    let opening_over_staged_field = battle_canvas_active
        && modeled_entry
        && runtime_shell.visible_battle_sliding_intro.is_some()
        && snapshot.overworld.map_name.starts_with("Mn")
        && rendered.world_key.is_some();
    let covered_3d_field = visual_world_enabled
        && visual_world_mode_unchanged
        && (retained_fixed_battle_canvas.is_some() || opening_over_staged_field)
        && retain_walking_viewport
        && rendered.tile == Some(snapshot.overworld.tile)
        && map_layers_were_query_visible
        && runtime_shell.pending_overworld_step_boundary.is_none()
        && runtime_shell.visible_walk_warp_phase.is_none()
        && runtime_shell.visible_fishing_animation.is_none()
        && desired_sign.is_none()
        && !runtime_debug_overlays_enabled();
    if sign_reconciled
        && retain_walking_viewport
        && !safari_surface_missing
        && !retained_movement_needs_reconcile
        && visual_world_mode_unchanged
        && rendered.tile == Some(snapshot.overworld.tile)
        && !opening_over_staged_field
        && (rendered.world_key == Some(world_key)
            || (covered_3d_field && rendered.world_key.is_none()))
        && rendered.state_hash == Some(state_hash)
        && rendered.shell_render_key == Some(shell_render_key)
        && rendered.dialog_key == dialog_key
        && snapshot.ui.active_pokemon_picture.is_none()
    {
        return;
    }

    // Never remove a drawable map merely because an overworld snapshot has
    // changed. A turn, walking commit, or camera scroll updates this same
    // retained LCD surface; tearing it down exposes Bevy's clear colour for
    // a frame before its replacement is available.
    // The two composited map entities are the LCD's persistent background
    // surfaces, including across map-name changes.  Their image handles are
    // updated in place below once the complete destination viewport has been
    // validated and composed.  Queuing their despawn here is not safe: Bevy
    // queries still see deferred-despawn entities later in this system, so the
    // spawn-if-missing branch would observe the old pair and create no
    // replacements.  After command application the destination could then be
    // left with no map surface at all, exposing the window clear colour.
    // A same-map redraw updates the one retained player entity below. Never
    // despawn it merely because facing/mode changed: Commands are deferred,
    // so the voxel/classic camera handoff otherwise sees a frame with no
    // player and repeated steps visibly alternate between present/absent.
    let retain_player_sprite = retain_walking_viewport && player_sprites.iter().count() == 1;
    // UI glyphs and frames intentionally carry several marker components
    // (for example both FieldCommandMarker and SceneDialogMarker). Bevy
    // queries are snapshots, and despawns are deferred, so independently
    // clearing every marker query queued the same entity more than once.
    // Native dialogue then emitted thousands of B0003 warnings and slowed
    // down further on every page. Queue each entity exactly once per frame.
    // PlayerFacingMarker also owns short-lived OAM effects (grass rustle,
    // jump shadows, fishing frames, and the optional facing overlay). Keep
    // only the real PlayerMarker entity on same-map redraws. Retaining every
    // PlayerFacingMarker caused one new grass tile to accumulate on every
    // animation tick until the overlapping sprites formed a giant smear.
    for entity in players.iter() {
        if should_despawn_player_facing_entity(
            retain_player_sprite,
            player_sprites.contains(entity),
        ) {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
    }
    // Same-map object sprites are part of the retained LCD just like the
    // player and map surfaces. Ambient tile animation, follower-only walks,
    // and script bookkeeping all reach this full-render boundary; replacing
    // every NPC there makes the extracted 2D frame intermittently contain no
    // objects while the new entities/textures are prepared. Reconcile the
    // existing entities in place below and only add/remove objects whose
    // actual visible identity changed.
    let retain_object_sprites = retain_walking_viewport;
    if !retain_object_sprites {
        for entity in objects.iter() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
    } else {
        // Temporary effects (including Fly leaves and the bird) also carry
        // ObjectMarker but not the stable VisibleObjectSprite identity used
        // by the reconciler. Retire those every redraw so a multi-frame field
        // animation cannot accumulate prior-frame OAM while the map NPCs stay
        // retained beneath it.
        for entity in objects.iter() {
            if object_sprites.get(entity).is_err() {
                queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
            }
        }
    }
    for entity in events.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    for entity in prompts.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    for entity in field_commands.iter() {
        if !retain_map_name_sign || map_name_signs.get(entity).is_err() {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
    }
    for entity in scene_dialogs.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    for entity in pokemon_pictures.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    for entity in title_markers.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    // The title/intro handoff intentionally retains one opaque LCD entity to
    // avoid a macOS clear-colour flash between boot frames. Once a complete
    // overworld viewport is ready, that continuity surface must be retired as
    // well; it is excluded from `title_markers` above so generic modal cleanup
    // cannot accidentally tear it down during the intro itself.
    for (entity, _) in intro_surfaces.iter_mut() {
        // The same retained entity may already have been adopted as the
        // overworld LCD surface later in this system. Retire only its
        // full-screen ownership markers; despawning it would invalidate the
        // queued map texture/transform updates applied at the command flush.
        clear_intro_surface_ownership(&mut commands, entity, &queued_despawns,
            map_layers_were_query_visible && !retained_field_fullscreen_active(&runtime_shell));
    }
    for entity in battlers.iter() {
        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
    }
    // The opaque LCD canvas is the battle renderer's continuity anchor. Keep
    // one instance alive while battlers, HUD, text, and animation objects are
    // rebuilt around it. A deferred despawn/spawn pair is normally applied in
    // one command flush, but retaining the canvas also protects an already
    // presented battle if required art fails later in this update.
    for entity in battle_commands.iter() {
        if Some(entity) != retained_fixed_battle_canvas {
            queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
        }
    }
    if runtime_shell.visible_evolution.is_some() {
        if let Err(error) = northstar_evolution::render(
            &mut commands, &runtime_shell, &mut tileset_art, &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
        }
        rendered.dialog_key = None;
        rendered.evolution_canvas = evolution_canvas;
        return;
    }
    rendered.evolution_canvas = None;
    if battle_canvas_active && retained_fixed_battle_canvas.is_none() {
        let mut canvas = Sprite {
            custom_size: Some(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)),
            ..default()
        };
        let scene = terminal_battle_scene.as_deref().unwrap_or(&snapshot);
        let motion = if minnesota_map_active(scene) {
            let mine = northstar_frontier::mine_scene(&runtime_shell, scene);
            let (panel, motion) = minnesota_battle_backdrop::render(scene, mine);
            canvas.image = panel.texture(&mut images, &mut tileset_art.battle_panels.canvas);
            motion
        } else {
            tileset_art.battle_panels.canvas = None;
            None
        };
        let mut backdrop = commands.spawn((
            canvas,
            Transform::from_xyz(0.0, 0.0, 2.7),
            BattleCommandMarker,
            FixedBattleCanvasMarker,
        ));
        if let Some(water) = motion {
            backdrop.insert(water);
        }
    }

    let Some(map) = snapshot
        .maps
        .iter()
        .find(|map| map.map_name == snapshot.overworld.map_name)
    else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "active overworld map {} is missing from verified map catalog",
                snapshot.overworld.map_name
            ),
        );
        return;
    };

    let Some(player_render_x) = snapshot
        .overworld
        .tile
        .x
        .checked_mul(RENDER_TILES_PER_RUNTIME_TILE)
    else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "visible viewport x origin overflows render coordinates from player tile {}",
                snapshot.overworld.tile.x
            ),
        );
        return;
    };
    let Some(player_render_y) = snapshot
        .overworld
        .tile
        .y
        .checked_mul(RENDER_TILES_PER_RUNTIME_TILE)
    else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "visible viewport y origin overflows render coordinates from player tile {}",
                snapshot.overworld.tile.y
            ),
        );
        return;
    };
    let Ok((width, height)) =
        render_tile_bounds_i16(&map.map_name, map.attributes.width, map.attributes.height)
    else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "active map {} dimensions {}x{} overflow supported runtime tile bounds",
                map.map_name,
                map.attributes.width,
                map.attributes.height
            ),
        );
        return;
    };
    let Some((start_x, start_y)) = connection_composite_viewport_origin(
        &snapshot,
        map,
        player_render_x,
        player_render_y,
        width,
        height,
    ) else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "connection composite bounds for {} exceed supported render coordinates",
                map.map_name,
            ),
        );
        return;
    };
    let expected_block_count =
        usize::from(map.attributes.width) * usize::from(map.attributes.height);
    if map.blocks.len() != expected_block_count {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "active map {} block count {} does not match declared dimensions {}x{}",
                map.map_name,
                map.blocks.len(),
                map.attributes.width,
                map.attributes.height
            ),
        );
        return;
    }
    let Some(tileset) = snapshot
        .tilesets
        .iter()
        .find(|tileset| tileset.tileset_id == map.attributes.tileset_name)
    else {
        record_visible_render_error(
            &mut commands,
            &mut runtime_shell,
            anyhow::anyhow!(
                "active map {} references missing verified tileset {}",
                map.map_name,
                map.attributes.tileset_name
            ),
        );
        return;
    };
    if let Err(error) = validate_render_map_event_coordinates(map) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    // PALETTE_AUTO is exported as no map-level override.  In Crystal that
    // means the outdoor palette follows the live clock; indoor/gate maps use
    // their separate environment palette even though maps.asm calls them
    // PALETTE_DAY.
    let live_time_of_day = match snapshot.progression.time.time_of_day {
        crystal_core::world::encounters::TimeOfDay::Morning => "morn",
        crystal_core::world::encounters::TimeOfDay::Day => "day",
        crystal_core::world::encounters::TimeOfDay::Night => "nite",
    };
    let flash_active = snapshot
        .progression
        .active_engine_flags
        .contains("STATUSFLAGS_FLASH");
    let effective_time_of_day =
        visible_effective_map_time_of_day(map, live_time_of_day, flash_active);
    let field_hidden = covered_3d_field
        || (retain_classic_field
            && battle_canvas_active
            && desired_sign.is_none()
            && !runtime_debug_overlays_enabled());
    let sign_player_y = if field_hidden {
        #[cfg(feature = "voxel-view")]
        drop(_field_setup);
        runtime_shell.ambient_tileset_animation_active = false;
        None
    } else {
        let objects_above_priority = visible_object_indices_above_priority(&snapshot, map, tileset);
        let tileset_art_key = TilesetArtKey {
            tileset_id: tileset.tileset_id.clone(),
            time_of_day: effective_time_of_day.to_string(),
            palette_map: tileset.palette_map.clone(),
        };
        // Choose the retained spatial basis before resolving the connected
        // source contributors. A desired window shifted by four subtiles
        // can cross a distant map boundary even when the entire old atlas
        // remains valid. Hashing that new contributor set would otherwise
        // misclassify ordinary camera motion as a true source-content edit.
        let mut desired_visual_window = visual_world_map_window(
            visual_world_enabled,
            IVec2::new(i32::from(start_x), i32::from(start_y)),
            map,
        );
        let native_minnesota = cfg!(not(target_arch = "wasm32"))
            && visual_world_enabled
            && map.map_name.starts_with("Mn");
        #[cfg(all(feature = "voxel-view", feature = "location-tester"))]
        let native_minnesota = native_minnesota && !runtime_shell.render_test_guide_overview;
        #[cfg(all(feature = "voxel-view", feature = "location-tester"))]
        if runtime_shell.render_test_guide_overview {
            desired_visual_window=VisualWorldWindow{origin:IVec2::ZERO,size:UVec2::new(u32::from(map.attributes.width)*4,u32::from(map.attributes.height)*4)};
        }
        #[cfg(feature = "voxel-view")]
        let (visual_window, source_basis_retained) = {
            let previous = rendered.visual_world_texture.as_ref().map(|_| VisualWorldWindow {
                origin: rendered.visual_world_grid_origin,
                size: rendered.visual_world_grid_size,
            });
            let valid = visual_world_enabled
                && rendered.visual_world_enabled
                && retain_walking_viewport
                && rendered.visual_tiles_revision.is_some()
                && !rendered.visual_tiles.is_empty();
            // Rooms have no scrolling reserve. An identical snapped grid
            // still covers every cell. Content identity is checked below.
            if valid && native_minnesota && previous == Some(desired_visual_window) {
                (desired_visual_window, true)
            } else {
                source_window::select(previous, desired_visual_window, valid)
            }
        };
        #[cfg(not(feature = "voxel-view"))]
        let visual_window = desired_visual_window;
        // Include both actual surfaces in source resolution. The full-map
        // guide atlas may be smaller than the classic padded LCD on any side.
        let classic_scan=classic_scan_window(IVec2::new(i32::from(start_x),i32::from(start_y)));
        #[cfg(feature = "voxel-view")]
        drop(_field_setup);
        #[cfg(feature = "voxel-view")]
        let mut field_phase = None;
        #[cfg(feature = "voxel-view")]
        crystal_voxel_view::loading_trace::phase(&mut field_phase, "frame.resolve_field");
        let native_field = native_minnesota && visual_window.size == UVec2::splat(80);
        let source_scan=union_scan_windows(visual_window,classic_scan);
        #[cfg(feature = "voxel-view")]
        let source_window_trace = crystal_voxel_view::loading_trace::span("frame.visual_source_window", || serde_json::json!({
            "map": map.map_name.as_str(), "desired_origin": desired_visual_window.origin.to_array(),
            "origin": visual_window.origin.to_array(), "size": visual_window.size.to_array(),
            "basis_retained": source_basis_retained,
        }));
        // Resolve every region inside the preload area, even when several small
        // intervening maps put it beyond the regular connection neighborhood.
        let connected_maps = match if cfg!(feature = "voxel-view") && visual_world_enabled {
            connected_world_sources::placements(
                &map.map_name,
                &snapshot.maps,
                // Match the stream worker. Invisible LCD padding must not
                // change the contributors as the camera moves.
                if native_field { visual_window } else { source_scan },
            )
        } else {
            connected_render_map_placements(&map.map_name, &snapshot.maps)
        } {
            Ok(maps) => maps,
            Err(error) => {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
        };
        let buried = if visual_world_enabled {
            Vec::new()
        } else {
            field_pickups::nearby(&runtime_shell, &snapshot, effective_time_of_day)
        };
        let map_visual_key =
            {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                // Palette tables are immutable pack data, but map blocks are not:
                // callbacks, script changeblock commands, and field moves replace
                // them at runtime. Hash every map that can contribute viewport pixels
                // so the retained 2D surface is recomposed after such a write.
                map.map_name.hash(&mut hasher);
                // A pickup can disappear while the player and camera stay still.
                if !buried.is_empty() {
                    buried.hash(&mut hasher);
                }
                map_block_identity.hash(&mut hasher);
                map.attributes.tileset_name.hash(&mut hasher);
                tileset_art_key.time_of_day.hash(&mut hasher);
                ground.hash(&mut hasher);
                snapshot.seasonal_water.hash(&mut hasher);
                map.attributes.border_block.hash(&mut hasher);
                snapshot
                    .progression
                    .active_engine_flags
                    .contains("ENGINE_FOREST_IS_RESTLESS")
                    .hash(&mut hasher);
                tileset.palette_map.hash(&mut hasher);
                for &(target_map, origin_x, origin_y) in connected_maps.iter().skip(1) {
                    target_map.map_name.hash(&mut hasher);
                    target_map.blocks.hash(&mut hasher);
                    (origin_x,origin_y).hash(&mut hasher);
                    target_map.attributes.tileset_name.hash(&mut hasher);
                    target_map.attributes.border_block.hash(&mut hasher);
                    visible_effective_map_time_of_day(target_map, live_time_of_day, flash_active)
                        .hash(&mut hasher);
                    if let Some(target_tileset) = snapshot.tilesets.iter().find(|candidate| {
                        candidate.tileset_id == target_map.attributes.tileset_name
                    }) { target_tileset.palette_map.hash(&mut hasher); }
                }
                hasher.finish()
            };
        #[cfg(feature = "voxel-view")]
        drop(source_window_trace);
        // A normal walking step changes the player/NPC transforms and can shift
        // the camera by a tile.  Retain the already-created LCD sprite in both
        // cases: despawning it before a replacement GPU texture is available
        // makes macOS present the clear (black) surface for one frame.
        let can_update_positions_in_place = sign_reconciled
            && !rendered.title_active
            && visual_world_mode_unchanged
            && !safari_surface_owned
            && battle_commands.iter().next().is_none()
            && rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name)
            // Position-only retention cannot choose new directional sprite art.
            // A turn must fall through to the retained-player redraw below, which
            // swaps standing/walking image handles without despawning the entity.
            && rendered.player_sprite_facing == Some(snapshot.overworld.facing)
            && rendered.player_sprite_mode == Some(snapshot.overworld.mode)
            && rendered.map_visual_key == Some(map_visual_key)
            && rendered.world_key != Some(world_key)
            && rendered.position_key != Some(position_key)
            && rendered.appearance_key == Some(appearance_key)
            && snapshot.battle.is_none()
            && snapshot.ui.text.is_none()
            && snapshot.ui.pending_yes_no.is_none()
            && snapshot.ui.menu.is_none()
            && snapshot.pending_shop.is_none()
            && snapshot.ui.active_pokemon_picture.is_none()
            && snapshot.pending_move_learn.is_none()
            && runtime_shell.last_error.is_none()
            && runtime_shell.pending_name_input.is_none()
            && runtime_shell.pending_mail_input.is_none()
            && runtime_shell.pending_name_choice.is_none()
            // These effects add independent OAM sprites. The position-only fast
            // path updates player/NPC transforms and returns before spawning
            // them, which otherwise drops their first frame when movement and
            // effect creation occur in the same authoritative tick.
            && runtime_shell.visible_ledge_jump.is_none()
            && runtime_shell.visible_grass_rustle.is_none()
            && runtime_shell.visible_strength_boulder_dust.is_none()
            && !runtime_debug_overlays_enabled();
        // A changed camera origin also changes the pixels behind every sprite.
        // Let the retained texture update below before moving the sprites;
        // returning here left the old viewport in place and caused the subsequent
        // render to tear down the visible playfield.
        if can_update_positions_in_place
            && rendered.viewport_origin == Some((start_x, start_y))
            && update_overworld_sprite_positions(
                &snapshot,
                rendered.bridge_scene,
                movement_subframe,
                runtime_shell.visible_ledge_jump,
                runtime_shell.player_walk_from,
                runtime_shell.player_walk_frame_ticks,
                runtime_shell.player_walk_total_ticks,
                &runtime_shell.object_walk_from,
                &runtime_shell.object_walk_frame_ticks_by_id,
                &runtime_shell.object_walk_total_ticks_by_id,
                runtime_shell.trainer_walk_from.as_ref(),
                runtime_shell.object_walk_frame_ticks,
                runtime_shell.object_walk_total_ticks,
                camera_offset,
                start_x,
                start_y,
                &mut player_sprites,
                &mut ledge_shadows,
                &mut object_sprites,
            )
        {
            set_overworld_map_scroll(&mut map_sprites, camera_offset);
            rendered.tile = Some(snapshot.overworld.tile);
            rendered.world_key = Some(world_key);
            rendered.position_key = Some(position_key);
            rendered.state_hash = Some(state_hash);
            rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
            rendered.shell_render_key = Some(shell_render_key);
            return;
        }
        let ambient_tile_frame_due = runtime_shell.ambient_tileset_animation_active
            && runtime_shell
                .ambient_tileset_animation_schedule
                .iter()
                .any(|(period, offset)| {
                    runtime_shell.lcd_animation_frame >= *offset
                        && (runtime_shell.lcd_animation_frame - *offset) % (*period).max(1) == 0
                });
        let facing_only_update = sign_reconciled && !rendered.title_active
            && visual_world_mode_unchanged
            && rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name)
            && rendered.tile == Some(snapshot.overworld.tile)
            && rendered.viewport_origin == Some((start_x, start_y))
            && rendered.walk_viewport_origin.is_none()
            && rendered.map_visual_key == Some(map_visual_key)
            && rendered.position_key == Some(position_key)
            && rendered.appearance_key == Some(appearance_key)
            && rendered.player_sprite_mode == Some(snapshot.overworld.mode)
            && rendered.player_sprite_facing != Some(snapshot.overworld.facing)
            && runtime_shell.player_walk_frame_ticks == 0
            && runtime_shell.visible_ledge_jump.is_none()
            && runtime_shell.visible_script_movement.is_none()
            && runtime_shell.visible_grass_rustle.is_none()
            && runtime_shell.visible_strength_boulder_dust.is_none()
            && runtime_shell.visible_fly_animation.is_none()
            && runtime_shell.visible_fishing_animation.is_none()
            && runtime_shell.visible_overworld_emote.is_none()
            && snapshot.battle.is_none()
            && snapshot.ui.text.is_none()
            && snapshot.ui.pending_yes_no.is_none()
            && snapshot.ui.menu.is_none()
            && snapshot.pending_shop.is_none()
            && snapshot.ui.active_pokemon_picture.is_none()
            && snapshot.pending_move_learn.is_none()
            && runtime_shell.start_menu_cursor.is_none()
            && !runtime_shell.options_menu_open
            && !runtime_shell.party_menu_open
            && !runtime_shell.pokedex_menu_open
            && !visible_pokegear_screen_active(&runtime_shell)
            && !runtime_shell.trainer_card_open
            && !visible_field_pack_is_open(&runtime_shell)
            && !runtime_shell.save_menu_open
            && runtime_shell.special_boundary.is_none()
            && runtime_shell.last_error.is_none()
            && runtime_shell.pending_name_input.is_none()
            && runtime_shell.pending_mail_input.is_none()
            && runtime_shell.pending_name_choice.is_none()
            && scene_dialogs.iter().next().is_none()
            && pokemon_pictures.iter().next().is_none()
            && !ambient_tile_frame_due
            && !runtime_debug_overlays_enabled();
        if facing_only_update
            && update_overworld_sprite_positions(
                &snapshot,
                rendered.bridge_scene,
                movement_subframe,
                runtime_shell.visible_ledge_jump,
                runtime_shell.player_walk_from,
                runtime_shell.player_walk_frame_ticks,
                runtime_shell.player_walk_total_ticks,
                &runtime_shell.object_walk_from,
                &runtime_shell.object_walk_frame_ticks_by_id,
                &runtime_shell.object_walk_total_ticks_by_id,
                runtime_shell.trainer_walk_from.as_ref(),
                runtime_shell.object_walk_frame_ticks,
                runtime_shell.object_walk_total_ticks,
                Vec2::ZERO,
                start_x,
                start_y,
                &mut player_sprites,
                &mut ledge_shadows,
                &mut object_sprites,
            )
        {
            match update_player_facing_art_in_place(
                &snapshot,
                &runtime_shell,
                player_art,
                effective_time_of_day,
                &mut tileset_art,
                &mut images,
                &mut player_sprites,
            ) {
                Ok(true) => {
                    rendered.tile = Some(snapshot.overworld.tile);
                    rendered.world_key = Some(world_key);
                    rendered.position_key = Some(position_key);
                    rendered.appearance_key = Some(appearance_key);
                    rendered.state_hash = Some(state_hash);
                    rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
                    rendered.shell_render_key = Some(shell_render_key);
                    rendered.player_sprite_facing = Some(snapshot.overworld.facing);
                    rendered.player_sprite_mode = Some(snapshot.overworld.mode);
                    rendered.player_sprite_walking = Some(false);
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    record_visible_render_error(&mut commands, &mut runtime_shell, error);
                    return;
                }
            }
        }
        if !tileset_art.cache.contains_key(&tileset_art_key) {
            tileset_images::load_visible(
                &mut tileset_art, &runtime_shell.asset_root, &tileset_art_key, &mut images,
            );
        }
        if !tileset_art.cache.contains_key(&tileset_art_key) {
            let error = tileset_art
                .errors
                .get(&tileset_art_key)
                .cloned()
                .unwrap_or_else(|| "unknown tileset art load error".to_string());
            record_visible_render_error(
                &mut commands,
                &mut runtime_shell,
                anyhow::anyhow!(
                    "required tileset art {} ({}) could not be rendered: {}",
                    tileset_art_key.tileset_id,
                    tileset_art_key.time_of_day,
                    error
                ),
            );
            return;
        }
        let mut render_sources = Vec::with_capacity(map.attributes.connections.len() + 1);
        render_sources.push(ResolvedRenderSource {
            map,
            tileset,
            art_key: tileset_art_key.clone(),
            origin_x: 0,
            origin_y: 0,
            width: i32::from(width),
            height: i32::from(height),
        });
        for &(target_map, origin_x, origin_y) in connected_maps.iter().skip(1) {
            let Some(target_tileset) = snapshot
                .tilesets
                .iter()
                .find(|candidate| candidate.tileset_id == target_map.attributes.tileset_name)
            else {
                record_visible_render_error(
                    &mut commands,
                    &mut runtime_shell,
                    anyhow::anyhow!(
                        "connection target {} references missing tileset {}",
                        target_map.map_name,
                        target_map.attributes.tileset_name,
                    ),
                );
                return;
            };
            let target_art_key = TilesetArtKey {
                tileset_id: target_tileset.tileset_id.clone(),
                time_of_day: visible_effective_map_time_of_day(
                    target_map,
                    live_time_of_day,
                    flash_active,
                )
                .to_string(),
                palette_map: target_tileset.palette_map.clone(),
            };
            if !tileset_art.cache.contains_key(&target_art_key) {
                tileset_images::load_visible(
                    &mut tileset_art, &runtime_shell.asset_root, &target_art_key, &mut images,
                );
            }
            if !tileset_art.cache.contains_key(&target_art_key) {
                let error = tileset_art
                    .errors
                    .get(&target_art_key)
                    .cloned()
                    .unwrap_or_else(|| "unknown connection tileset art load error".to_string());
                record_visible_render_error(
                    &mut commands,
                    &mut runtime_shell,
                    anyhow::anyhow!(
                        "required connection tileset art {} ({}) could not be loaded: {}",
                        target_art_key.tileset_id,
                        target_art_key.time_of_day,
                        error,
                    ),
                );
                return;
            }
            let target_width =
                i32::from(target_map.attributes.width) * i32::from(RENDER_METATILE_WIDTH);
            let target_height =
                i32::from(target_map.attributes.height) * i32::from(RENDER_METATILE_WIDTH);
            render_sources.push(ResolvedRenderSource {
                map: target_map,
                tileset: target_tileset,
                art_key: target_art_key,
                origin_x,
                origin_y,
                width: target_width,
                height: target_height,
            });
        }

        if let Err(error) = timber_rooms::prepare(&render_sources, &mut tileset_art, &mut images) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        // Resolve immutable tileset art once per source map. The visual halo can
        // contain thousands of subtiles; hashing the complete palette key for every
        // texture, animation and priority lookup dominated walking CPU profiles.
        // Keep exact palette/time identity at this boundary, then borrow that same
        // art throughout this scan without changing source or animation selection.
        #[cfg(feature = "voxel-view")]
        let mut visual_seasonal = std::mem::take(&mut tileset_art.visual_seasonal);
        let source_art_by_map: HashMap<_, _> = render_sources
            .iter()
            .filter_map(|source| {
                let art = tileset_art.cache.get(&source.art_key)?.as_ref();
                // The border resolver can select a neighboring map even
                // outside its bounds. Let the first actual sample prepare
                // that map's scenery, keeping the resolver authoritative.
                let classic = LazyCell::new(move || {
                    minnesota_field_ink::sheet(
                        source, &art.transition_tiles, &art.metatile_layout, ground,
                    )
                });
                Some((source.map.map_name.as_str(), (art, classic)))
            })
            .collect();
        #[cfg(feature = "voxel-view")]
        crystal_voxel_view::loading_trace::phase(&mut field_phase, "frame.prepare_lcd");
        let rochester = LazyCell::new(|| {
            let (_, town) = source_art_by_map.get("MnRochester")?;
            let (_, route) = source_art_by_map.get("MnR01C00R00")?;
            minnesota_field_ink::RochesterJoin::new(&render_sources, town, route)
        });
        let mut field_slots = Vec::new();
        let mut field_priority = Vec::new();
        let mut banks = Vec::new();

        // The visual key includes each source's installed blocks and
        // tileset. A camera step alone cannot change bridge membership.
        if rendered.map_visual_key != Some(map_visual_key) {
            rendered.bridge_scene = match bridge_source_overlay::scene_has_bridge(&render_sources) {
                Ok(enabled) => enabled,
                Err(error) => {
                    record_visible_render_error(&mut commands, &mut runtime_shell, error);
                    return;
                }
            };
        }
        let mut bridge_viewport_tiles = Vec::new();
        let mut prairie_board_tiles = Vec::new();
        let mut transition_tiles = Vec::new();
        // Keep the invisible LCD pair between source refreshes. The visible
        // atlas still advances sparse animation below. Returning to classic
        // forces a complete composite, even at the same camera position.
        // Minnesota overlays the trainer/wild transition on the active 3D
        // camera. Keep projecting animated terrain, but avoid rebuilding
        // the classic LCD underneath every transition cel.
        let modeled_field_transition = modeled_entry
            && northstar_transition::uses_field(&runtime_shell)
            && retain_walking_viewport
            && map_layers_were_query_visible;
        let keep_hidden_lcd = native_minnesota && !classic_visible
            && visual_world_mode_unchanged
            && rendered.map_texture.is_some()
            && rendered.map_priority_texture.is_some()
            && (modeled_field_transition
                || (snapshot.battle.is_none() && runtime_shell.visible_battle_transition.is_none()))
            // Normal doorway fades cover the modeled camera directly. The
            // classic surfaces stay hidden and their frame key is invalidated
            // below, so switching views still paints the new room in full.
            && matches!(
                runtime_shell.visible_walk_warp_phase,
                None | Some(VisibleWalkWarpPhase::FadeOut | VisibleWalkWarpPhase::FadeIn)
            );
        let building_window = !keep_hidden_lcd && rendered.building_pixels.begin(
            map_visual_key, &render_sources, start_x, start_y, snow,
        );
        let carrier_water = if keep_hidden_lcd {
            None
        } else {
            rendered.building_pixels.carrier_water(
                &render_sources, &tileset_art, &images, runtime_shell.lcd_animation_frame,
                || source_art_by_map.get("MnDuluth").map(|(_, classic)| classic.tiles.as_ref()),
            )
        };
        let mut railway = glacier_classic::Window::at(&map.map_name, start_x, start_y)
            .or_else(|| glacier_classic::Window::through_gate(&render_sources, start_x, start_y));
        if map.map_name == "MnStPaul"
            && let Some(track) = &mut railway
            && map.events.warps.iter().any(|w| {
                (w.x, w.y) == (28, 1) && w.target_map == "MN_STATE_FAIRGROUNDS"
            })
        {
            track.foreground_fair_gate();
        }
        if let Some(track) = &mut railway
            && render_sources.iter().any(|s| {
                s.map.map_name == prairie_passage::TOWN
                    && prairie_passage::matches_end(s.map)
            })
        {
            track.foreground_lakes_gate();
        }
        let cave_style = cave_pixels::Style::room(&map.map_name, &map.attributes.tileset_name);
        rendered.cave_pixels.prepare(
            runtime_shell.shell.runtime(), cave_style, &map.attributes.tileset_name,
        );
        let mut cave_overhang = false;
        let lcd_slots = if keep_hidden_lcd {
            0
        } else {
            usize::try_from(CLASSIC_SCROLL_TILES_X * CLASSIC_SCROLL_TILES_Y).unwrap_or_default()
        };
        let mut viewport_tile_handles = Vec::with_capacity(lcd_slots);
        let mut priority_viewport_tiles = Vec::with_capacity(lcd_slots);
        // A real source edit still invalidates all content and recomposes
        // the chosen basis. Its full guard remains intact, so the edit need
        // not also trigger an unrelated spatial rebase or speculative worker.
        #[cfg(feature = "voxel-view")]
        let retain_visual_world = source_basis_retained
            && rendered.map_visual_key == Some(map_visual_key);
        #[cfg(not(feature = "voxel-view"))]
        let retain_visual_world = false;
        let visual_world_tiles_x = visual_window.size.x as i16;
        let visual_world_tiles_y = visual_window.size.y as i16;
        let visual_padding_x = i32::from(start_x) - visual_window.origin.x;
        let visual_padding_y = i32::from(start_y) - visual_window.origin.y;
        // Standalone and browser players can switch views. In 2D avoid
        // projecting every classic tile into a second, unused terrain grid.
        // Minimal-build tests inspect that grid without the renderer plugin.
        #[cfg(any(test, feature = "voxel-view"))]
        let collect_visual_tiles =
            visual_world_enabled || cfg!(all(test, not(feature = "voxel-view")));
        #[cfg(feature = "voxel-view")]
        let reuse_overlap = native_minnesota && !retain_visual_world
            && retain_walking_viewport
            && rendered.visual_tiles_revision.is_some()
            && rendered.map_visual_key == Some(map_visual_key)
            && rendered.visual_world_grid_size == visual_window.size
            && rendered.visual_tiles.len() == visual_window.size.element_product() as usize;
        #[cfg(feature = "voxel-view")]
        let slide = if reuse_overlap && keep_hidden_lcd {
            source_window::Slide::new(
                rendered.visual_world_grid_origin, visual_window,
                rendered.visual_animation_indices.iter().copied(),
            )
        } else {
            None
        };
        #[cfg(any(test, feature = "voxel-view"))]
        let mut visual_tiles = if retain_visual_world {
            std::mem::take(&mut rendered.visual_tiles)
        } else if collect_visual_tiles {
            let capacity = visual_window.size.element_product() as usize;
            #[cfg(feature = "voxel-view")]
            let capacity = slide.as_ref().map_or(capacity, source_window::Slide::refresh_count);
            Vec::with_capacity(capacity)
        } else {
            Vec::new()
        };
        #[cfg(feature = "voxel-view")]
        crystal_voxel_view::loading_trace::phase(&mut field_phase, "frame.project_field");
        // A prediction can cover the entire scan, including the exposed
        // strip after a slide. Resolve drawings only for the first live cell.
        #[cfg(any(test, feature = "voxel-view"))]
        let mut visual_sources = None;
        #[cfg(test)]
        {
            rendered.terrain_scan_count = rendered.terrain_scan_count.saturating_add(1);
        }
        // Static, isolated interiors have no independent frame inputs. The
        // visual key covers map identity, block writes, palette and pickups.
        // Include the source asset generation in case a pack was reloaded.
        let room_key = if retain_classic_field
            && !cfg!(test)
            && map.map_name.starts_with("Mn")
            && map.attributes.environment.as_deref() == Some("INDOOR")
            && render_sources.len() == 1
            && !rendered.bridge_scene
            && !building_window
            && railway.is_none()
            && cave_style.is_none()
            && let Some((art, _)) = source_art_by_map.get(map.map_name.as_str())
            && art.animated_tiles.is_empty()
        {
            art.tile_handles.first().map(|handle| room_surfaces::Key {
                map_visual: map_visual_key,
                origin: (start_x, start_y),
                art: handle.id(),
            })
        } else {
            None
        };
        let restored_room = room_key.and_then(|key| {
            room_surfaces::restore(&mut rendered, key, &mut images)
        });
        let (scan_min, scan_max) = if restored_room.is_some() || (keep_hidden_lcd && retain_visual_world) {
            (IVec2::ZERO, IVec2::ZERO)
        } else {
            // Reused visual atlas needs only the complete LCD. A new one is
            // scanned over the union; each destination retains independent
            // membership and ordering even if either origin is negative.
            let scan = if keep_hidden_lcd { visual_window } else if retain_visual_world { classic_scan } else { source_scan };
            let min=scan.origin-visual_window.origin;
            (min,min+scan.size.as_ivec2())
        };
        #[cfg(feature = "voxel-view")]
        let source_scan_trace = crystal_voxel_view::loading_trace::span("frame.visual_source_scan", || serde_json::json!({
            "map": map.map_name.as_str(), "origin": visual_window.origin.to_array(),
            "scan_min": scan_min.to_array(), "scan_max": scan_max.to_array(),
            "retained": retain_visual_world,
            "slide_refresh_cells": slide.as_ref().map(source_window::Slide::refresh_count),
        }));
        // The arrival worker already projected these source cells. Borrow
        // the immutable tiles directly, leaving animated cells to the live clock.
        #[cfg(feature = "voxel-view")]
        let arrival = if native_minnesota && !retain_visual_world {
            preload.as_deref().and_then(|preload| {
                tileset_art.arrival_art.best(preload, &map.map_name, visual_window, || {
                    destination_preload::drawing_key(&render_sources, &snapshot, ground)
                })
            })
        } else {
            None
        };
        // For a matching static window the preload is already in row order.
        // Do not run the per-cell border and animation tests or walk a hidden LCD.
        #[cfg(feature = "voxel-view")]
        let scan_max = if keep_hidden_lcd
            && slide.is_none()
            && let Some(frame) = arrival
            && frame.grid_origin == visual_window.origin
            && frame.tiles.iter().all(|tile| tile.animation_frames.is_none())
        {
            visual_tiles.extend_from_slice(&frame.tiles);
            scan_min
        } else {
            scan_max
        };
        let restless = snapshot.progression.active_engine_flags.contains("ENGINE_FOREST_IS_RESTLESS");
        #[cfg(feature = "voxel-view")]
        let mut retained_cells = 0;
        #[cfg(all(test, not(feature = "voxel-view")))]
        let retained_cells = 0;
        for visual_y in scan_min.y as i16..scan_max.y as i16 {
            for visual_x in scan_min.x as i16..scan_max.x as i16 {
                #[cfg(feature = "voxel-view")]
                if let Some(plan) = &slide
                    && !plan.needs_refresh(visual_x as usize, visual_y as usize)
                {
                    retained_cells += 1;
                    continue;
                }
                let x = visual_x - visual_padding_x as i16;
                let y = visual_y - visual_padding_y as i16;
                let map_x = i32::from(start_x) + i32::from(x);
                let map_y = i32::from(start_y) + i32::from(y);
                let point=IVec2::new(map_x,map_y);
                let inside_scroll_surface = !keep_hidden_lcd && inside_scan_window(classic_scan, point);
                let inside_visual_surface=inside_scan_window(visual_window,point);
                if !inside_scroll_surface && !inside_visual_surface {continue;}
                if inside_scroll_surface {
                    let local=point-classic_scan.origin;
                    debug_assert_eq!(transition_tiles.len(),local.y as usize*classic_scan.size.x as usize+local.x as usize,
                        "classic slot must use the complete padded viewport origin");
                }
                // The native field has its own complete atlas. Preserve every
                // LCD slot but skip hidden expanded-view overlays beyond the
                // jump margin. A switch to classic invalidates this composite.
                let hidden = native_field && !classic_visible && inside_scroll_surface
                    && (!(-8..VIEWPORT_TILES_X + 8).contains(&x)
                        || !(-8..VIEWPORT_TILES_Y + 8).contains(&y));
                #[cfg(feature = "voxel-view")]
                let reused = inside_visual_surface && (reuse_overlap || arrival.is_some()) && {
                    let slot = |origin: IVec2| {
                        let old = point - origin;
                        (old.min_element() >= 0 && old.as_uvec2().cmplt(visual_window.size).all())
                            .then(|| old.y as usize * visual_window.size.x as usize + old.x as usize)
                    };
                    // The previous window covers the trailing edge while
                    // lookahead can supply the entire newly exposed strip.
                    let previous = reuse_overlap.then(|| slot(rendered.visual_world_grid_origin))
                        .flatten().map(|index| &rendered.visual_tiles[index]);
                    let prior = previous.or_else(|| {
                        let frame = arrival?;
                        Some(&frame.tiles[slot(frame.grid_origin)?])
                    });
                    if let Some(tile) = prior.filter(|tile| tile.animation_frames.is_none()) {
                        visual_tiles.push(crystal_render_api::VisualTile {
                            column: visual_x as u32, row: visual_y as u32, ..tile.clone()
                        });
                        true
                    } else {
                        false
                    }
                };
                #[cfg(not(feature = "voxel-view"))]
                let reused = false;
                if reused && !inside_scroll_surface {
                    continue;
                }
                let visual_only = visual_world_enabled && !inside_scroll_surface;
                let (source, source_x, source_y) = if visual_only {
                    resolved_visual_render_source_at(&render_sources, map_x, map_y)
                } else {
                    resolved_render_source_at(&render_sources, map_x, map_y)
                };
                let sheet = source_art_by_map.get(source.map.map_name.as_str());
                let source_art = sheet.map(|(art, _)| *art);
                let resolved = source_art.context("required tileset art is missing").and_then(|art|
                    source_tile_art(source, art, source_x, source_y, runtime_shell.lcd_animation_frame, restless));
                let (block, sub_x, sub_y, source_tile_index, tile_handle, priority, foreground_bottom) = match resolved {
                    Ok(tile) => tile,
                    Err(error) => {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                        return;
                    }
                };
                if hidden && let Some(art) = source_art {
                    banks.push(None);
                    prairie_board_tiles.push(None);
                    bridge_viewport_tiles.push(None);
                    transition_tiles.push(art.transition_tiles[source_tile_index as usize].clone());
                    viewport_tile_handles.push(tile_handle.clone());
                    priority_viewport_tiles.push(None);
                    if retain_visual_world || reused || !inside_visual_surface {
                        continue;
                    }
                }
                let inside_scroll_surface = inside_scroll_surface && !hidden;
                // Cave shelves have no eaves. Leave the upper floor under boots
                // and the rock face behind a partner hopping on the lower path.
                // Keep explicit foreground objects on mixed blocks.
                let cave_shelf = inside_scroll_surface && foreground_bottom
                    && cave_style.is_some()
                    && source.map.map_name == map.map_name
                    && (sub_y < 2
                        || tileset_collision_tokens(source.tileset, block)
                            .is_some_and(|row| row[2 + sub_x / 2] == "WALL"));
                let mut room_overhang = None;
                if inside_scroll_surface {
                    let (source_tile_index, mut tile_handle) = source_art
                        .and_then(|art| winona_riverbank::tile(
                            source, art, source_x, source_y, runtime_shell.lcd_animation_frame,
                        ))
                        .unwrap_or_else(|| (source_tile_index, tile_handle.clone()));
                    let prairie_underbridge = source.tileset.tileset_id == "mn_prairie_headwaters"
                        && source.map.map_name.starts_with("MnR16")
                        && matches!(block, 0xca | 0xcb)
                        && source_tile_index == 0x14;
                    let bridge = if rendered.bridge_scene && !prairie_underbridge {
                        match bridge_source_overlay::overlay_spec(
                            source.tileset, block, sub_x, sub_y, &tile_handle,
                        ) {
                            Ok(spec) => spec,
                            Err(error) => {
                                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                                return;
                            }
                        }
                    } else {
                        None
                    };
                    prairie_board_tiles.push(if bridge.is_some() {
                        bridge_source_overlay::prairie_board_position(source,block,[source_x,source_y],source_tile_index)
                    } else {None});
                    bridge_viewport_tiles.push(bridge);

                    if let Some((art, classic)) = sheet {
                        let mut source_tile_index = source_tile_index;
                        let bank = floor_light::shore::resolve(
                            source, art, [source_x, source_y], block, source_tile_index, snow,
                        );
                        if let Some(bank) = bank
                            && source_tile_index != floor_light::shore::WATER
                            && let Some(water) = art.tile_handle_at_frame(
                                bank.water, sub_x, sub_y, runtime_shell.lcd_animation_frame, false,
                            )
                        {
                            source_tile_index = floor_light::shore::WATER;
                            tile_handle = water;
                        }
                        banks.push(bank);
                        let mut tile = match art.rooms.classic_drawing(source, source_x, source_y) {
                            Some((drawing, overhang)) => {
                                tile_handle = drawing.texture.clone();
                                if overhang {
                                    room_overhang = Some((drawing.priority.clone(), 0));
                                }
                                drawing.transition.clone()
                            }
                            None => art.transition_tiles[source_tile_index as usize].clone(),
                        };
                        // Animated tiles retain their current frame. Prefer the
                        // source index for equal colours, including colour zero.
                        let animated = art.animated_tiles.contains_key(&(source_tile_index as usize));
                        if animated
                            && let Some(image) = images.get(&tile_handle)
                        {
                            for (index, pixel) in
                                tile.indices.iter_mut().zip(image.data.as_ref().expect("CPU image pixels").chunks_exact(4))
                            {
                                if pixel[..3] != tile.palette[*index as usize] {
                                    if let Some(found) =
                                        tile.palette.iter().position(|rgb| pixel[..3] == *rgb)
                                    {
                                        *index = found as u8;
                                    }
                                }
                            }
                        }
                        // Resolve animation in the original palette first. Keep
                        // bridges on their own clipped texture and colour bank.
                        if bridge_viewport_tiles.last().is_some_and(Option::is_none)
                            && let Some(paint) = minnesota_field_ink::seasonal_water_paint(
                                source,
                                if source.map.map_name == snapshot.overworld.map_name
                                    && snapshot.seasonal_water != crystal_core::northstar::winter_water::Phase::Native {
                                    snapshot.seasonal_water
                                } else if snow {
                                    crystal_core::northstar::winter_water::Phase::Frozen
                                } else { crystal_core::northstar::winter_water::Phase::Open },
                                snow, transition_tiles.len(), block, sub_x, sub_y, source_tile_index,
                                [source_x, source_y], &art.metatile_layout, &mut tile,
                            ).or_else(|| minnesota_field_ink::room_margin(
                                source, source_x, source_y, transition_tiles.len(), &mut tile,
                            )).or_else(|| {
                                let paint = classic.place(
                                    transition_tiles.len(), source_tile_index, block,
                                    [source_x, source_y], animated, &mut tile,
                                );
                                if !animated && !priority
                                    && (source.map.map_name == "MnRochester" && source_x >= source.width - 12
                                        || source.map.map_name == "MnR01C00R00" && source_x < 2)
                                    && let Some(join) = rochester.as_ref()
                                {
                                    return join.draw(
                                        transition_tiles.len(), &source.map.map_name,
                                        [source_x, source_y], block, source_tile_index, &mut tile,
                                    ).or(paint);
                                }
                                paint
                            })
                        {
                            field_slots.push(paint);
                            if priority {
                                field_priority.push(paint);
                            }
                        }
                        if let Some(style) = cave_style
                            && source.map.map_name == map.map_name
                            && (!priority || foreground_bottom)
                            && (!animated || source_tile_index == 0x14)
                        {
                            cave_overhang |= priority && !cave_shelf;
                            let site = cave_pixels::Site::new(
                                style, &source.map.blocks, usize::from(source.map.attributes.width),
                                (source_x, source_y), (block, source_tile_index), &art.metatile_layout,
                                &rendered.cave_pixels.surfaces,
                            );
                            rendered.cave_pixels.paint(transition_tiles.len(), style, site, &mut tile);
                        } else if building_window
                            // The plot mask owns walls, doors and counters even when
                            // their tile numbers inherit an animation from another
                            // sheet. Keep the clipped floor above an eave.
                            && (!foreground_bottom || sub_y >= 2)
                            && bridge_viewport_tiles.last().is_some_and(Option::is_none)
                        {
                            rendered.building_pixels.paint(
                                transition_tiles.len(), (source_x, source_y),
                                &source.art_key.time_of_day, priority, &mut tile,
                                building_pixels::Street {
                                    map: source.map, tileset: source.tileset,
                                    layout: &art.metatile_layout, tiles: &classic.tiles,
                                },
                            );
                        }
                        transition_tiles.push(tile);
                    }
                    viewport_tile_handles.push(tile_handle);
                }
                #[cfg(any(test, feature = "voxel-view"))]
                if collect_visual_tiles && !retain_visual_world && inside_visual_surface && !reused {
                    let (visual_source,sx,sy)=if visual_world_enabled && !visual_only {
                        resolved_visual_render_source_at(&render_sources,map_x,map_y)
                    } else {(source,source_x,source_y)};
                    let source_tileset=visual_source.tileset;
                    let source_sheet = if std::ptr::eq(visual_source, source) {
                        sheet
                    } else {
                        source_art_by_map.get(visual_source.map.map_name.as_str())
                    };
                    let source_art = source_sheet.map(|(art, _)| *art);
                    let resolved=if std::ptr::eq(visual_source,source) && sx==source_x && sy==source_y {
                        Ok((block,sub_x,sub_y,source_tile_index,tile_handle.clone(),priority,foreground_bottom))
                    } else {
                        source_art.context("required visual border art is missing").and_then(|art|
                            source_tile_art(visual_source,art,sx,sy,runtime_shell.lcd_animation_frame,restless))
                    };
                    let (block,sub_x,sub_y,source_tile_index,tile_handle,priority,_)=match resolved {
                        Ok(tile)=>tile,
                        Err(error)=>{record_visible_render_error(&mut commands,&mut runtime_shell,error);return;}
                    };
                    let visual_sources = visual_sources.get_or_insert_with(|| {
                        if !visual_world_enabled {
                            return authored_visual_sources::Projection::default();
                        }
                        #[cfg(feature = "voxel-view")]
                        let _trace = crystal_voxel_view::loading_trace::span("frame.visual_source_projection", || {
                            serde_json::json!({"map": map.map_name.as_str(), "origin": visual_window.origin.to_array()})
                        });
                        #[cfg(feature = "voxel-view")]
                        let drawings = &tileset_art.terrace_cache.drawings;
                        #[cfg(not(feature = "voxel-view"))]
                        let drawings = &authored_visual_sources::DrawingCache::default();
                        authored_visual_sources::Projection::prepare(
                            runtime_shell.shell.runtime(), &render_sources, drawings,
                        )
                    });
                    let mut shape = match visual_sources.source(
                        &runtime_shell.asset_root,
                        &source_tileset.tileset_id,
                        block,
                        sub_x,
                        sub_y,
                        source_tile_index,
                    ) {
                        Ok(source) => source,
                        Err(error) => {
                            record_visible_render_error(&mut commands, &mut runtime_shell, error);
                            return;
                        }
                    };
                    if let Some(art) = source_art {
                        art.rooms.shape(visual_source, sx, sy, &mut shape, block, source_tile_index);
                    }
                    visual_sources.duluth_home(&visual_source.map.map_name, [sx, sy], block, source_tile_index, &mut shape);
                    authored_visual_sources::Projection::farm_plot_source(&visual_source.map.map_name,
                        &source_tileset.tileset_id,sx,sy,block,sub_x,sub_y,source_tile_index,&mut shape);
                    if let Some(art)=source_art {
                        authored_visual_sources::Projection::fallen_cedar_source(visual_source.map, source_tileset,
                            &art.metatile_layout,sx,sy,block,sub_x,sub_y,source_tile_index,&mut shape);
                    }
                    let (source_tile_index, tile_handle) = source_art
                        .and_then(|art| {
                            authored_visual_sources::boundary_water(
                                &source_tileset.tileset_id,
                                art,
                                &shape,
                                source_tile_index,
                                runtime_shell.lcd_animation_frame,
                            )
                        })
                        .unwrap_or((source_tile_index, tile_handle));
                    #[cfg(feature = "voxel-view")]
                    let (tile_handle, seasonal_visual, thaw_frames) = if visual_world_enabled && visual_source.map.map_name.starts_with("Mn") && let Some((art, classic))=source_sheet {
                        let phase = destination_preload::water_phase(visual_source, &snapshot, ground);
                        let changed=art.transition_tiles.get(source_tile_index as usize).and_then(|tile| visual_seasonal.project(visual_source, classic, tile.clone(), block, sub_x, sub_y, source_tile_index, [sx,sy], phase, &mut shape, &mut images));
                        let changed_flag=changed.is_some();
                        if shape.tileset_id.as_ref()=="mn_live_water" {
                            match visual_seasonal.thaw_animation(&visual_source.art_key.time_of_day,runtime_shell.lcd_animation_frame,&runtime_shell.asset_root,&mut images){
                                Ok((texture,family))=>(texture,true,Some(family)),
                                Err(error)=>{record_visible_render_error(&mut commands,&mut runtime_shell,error);return;}
                            }
                        }else{(changed.unwrap_or(tile_handle),changed_flag,None)}
                    }else{(tile_handle,false,None)};
                    #[cfg(not(feature = "voxel-view"))]
                    let (seasonal_visual,thaw_frames)=(false,None);
                    debug_assert_eq!(visual_tiles.len() + retained_cells,visual_y as usize*visual_window.size.x as usize+visual_x as usize,
                        "visual atlas slot must use its exact map-relative origin");
                    visual_tiles.push(crystal_render_api::VisualTile {
                        column: visual_x as u32,
                        row: visual_y as u32,
                        source: shape,
                        texture: tile_handle.clone(),
                        animation_frames: thaw_frames.or_else(|| (!seasonal_visual).then_some(source_art).flatten().and_then(|art| {
                            art.animated_tiles
                                .get(&(source_tile_index as usize))
                                .filter(|animation| !animation.frames.is_empty())
                                .map(|animation| Arc::clone(&animation.frames))
                        })),
                        priority,
                    });
                }
                // Priority masks and railway overlays belong only to the LCD.
                if !inside_scroll_surface {
                    continue;
                }
                let cleared = railway.as_mut().is_some_and(|track| {
                    track.record_tree(
                        &source.map.map_name,
                        &source.tileset.tileset_id,
                        block,
                        [source_x, source_y],
                        priority_viewport_tiles.len(),
                    )
                });
                // Apply the additional grass masks only to the scrolling LCD.
                let short_grass = priority
                    && source_art.is_some_and(|art| {
                        minnesota_grass_priority::classic_ground(
                            source, art, block, sub_x, sub_y, source_tile_index,
                        )
                    });
                // Custom desks end at their own tile. A pair of counters
                // under open floor also matches the facade eave pattern.
                // Never paint that last strip of floor over a clerk's feet.
                let counter_floor = foreground_bottom && sub_y == 1
                    && tileset_collision_tokens(source.tileset, block).is_some_and(|row| {
                        matches!(row[2 + sub_x / 2].as_str(), "COUNTER" | "COUNTER_98")
                    })
                    && source_art.is_some_and(|art| {
                        art.rooms.classic_drawing(source, source_x, source_y).is_some()
                    });
                // An entire fitted room replaces the donor's upper sprites
                // too, including hanging books and the old cabinet fronts.
                let priority_spec = if (priority || room_overhang.is_some())
                    && source.art_key.time_of_day.as_str() != "dark"
                    && place_pixels::homes::layout(source).is_some()
                {
                    None
                } else if room_overhang.is_some() {
                    room_overhang
                } else if priority && !cleared && !short_grass && !cave_shelf && !counter_floor {
                    let Some(handle) = source_art.and_then(|art| {
                        art.rooms
                            .classic_drawing(source, source_x, source_y)
                            .map(|(drawing, _)| drawing.priority.clone())
                            .or_else(|| art.priority_tile_handle(block, sub_x, sub_y))
                    }) else {
                        record_visible_render_error(
                            &mut commands,
                            &mut runtime_shell,
                            anyhow::anyhow!(
                                "required priority art {} missing metatile {} sub-tile ({}, {})",
                                source.art_key.tileset_id,
                                block,
                                sub_x,
                                sub_y,
                            ),
                        );
                        return;
                    };
                    Some((
                        handle,
                        if foreground_bottom && sub_y == 1 {
                            SOURCE_TILE_SIZE / 2
                        } else {
                            0
                        },
                    ))
                } else {
                    None
                };
                if let Some(tile) = transition_tiles.last_mut() {
                    tile.priority_from_row = priority_spec.as_ref().map(|(_, row)| *row as u8);
                }
                priority_viewport_tiles.push(priority_spec);
            }
        }
        #[cfg(feature = "voxel-view")]
        if let Some(plan) = &slide {
            visual_tiles = plan.finish(std::mem::take(&mut rendered.visual_tiles), visual_tiles);
        }
        #[cfg(feature = "voxel-view")]
        crystal_voxel_view::loading_trace::phase(&mut field_phase, "frame.compose_field");
        #[cfg(feature = "voxel-view")]
        drop(source_scan_trace);
        #[cfg(feature = "voxel-view")]
        if retain_visual_world {
            let _trace = crystal_voxel_view::loading_trace::span("frame.resolve_phases", || serde_json::json!({}));
            // Establish shared source families only when a window is reused.
            // Keep the existing resolver for composite and regional animations.
            let view = &mut *rendered;
            let groups = view.visual_animation_groups.get_or_insert_with(|| {
                retained_animation::Groups::bind(&visual_tiles, &view.visual_animation_indices)
            });
            let restless = snapshot
                .progression
                .active_engine_flags
                .contains("ENGINE_FOREST_IS_RESTLESS");
            let animated = &view.visual_animation_indices;
            let revision = view.visual_animation_revision;
            let refresh = groups.refresh(&mut visual_tiles, animated, revision, |tile| {
                let point = visual_window.origin + IVec2::new(tile.column as i32, tile.row as i32);
                let (source, x, y) =
                    resolved_visual_render_source_at(&render_sources, point.x, point.y);
                let art = source_art_by_map
                    .get(source.map.map_name.as_str())
                    .map(|(art, _)| *art)
                    .context("retained source animation art is missing")?;
                let frame = runtime_shell.lcd_animation_frame;
                if tile.source.tileset_id.as_ref()=="mn_live_water" {
                    return visual_seasonal.thaw_animation(&source.art_key.time_of_day,frame,&runtime_shell.asset_root,&mut images).map(|(texture,_)|texture);
                }
                let (_, _, _, index, texture, _, _) =
                    source_tile_art(source, art, x, y, frame, restless)?;
                Ok(authored_visual_sources::boundary_water(
                    &source.tileset.tileset_id,
                    art,
                    &tile.source,
                    index,
                    frame,
                )
                .map_or(texture, |(_, water)| water))
            });
            match refresh {
                Ok(true) => {
                    view.visual_animation_revision = view.visual_animation_revision.wrapping_add(1);
                }
                Ok(false) => {}
                Err(error) => {
                    record_visible_render_error(&mut commands, &mut runtime_shell, error);
                    return;
                }
            }
        }
        let connection_viewport_origin = runtime_shell
            .shell
            .last_frame()
            .and_then(|frame| frame.connection.as_ref())
            .filter(|connection| {
                rendered.map_name.as_deref() == Some(connection.trigger.map_name.as_str())
                    && snapshot.overworld.map_name == connection.destination.map_name
            })
            .and_then(|connection| {
                translate_connection_viewport_origin(rendered.viewport_origin?, connection)
            });
        let previous_viewport_origin = connection_viewport_origin.or(rendered.viewport_origin);
        let minnesota = map.map_name.starts_with("Mn");
        let tile_frame_key = if let Some(frame) = restored_room {
            frame
        } else {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            if cave_style.is_some() {
                // Repeated atlas handles can refer to different parts of the same
                // vein. Include the actual window even on a uniform field of rock.
                (&map.map_name, start_x, start_y, &map.blocks).hash(&mut hasher);
            }
            // Matching tile handles may have different neighbours or inlays.
            (map_visual_key, start_x, start_y).hash(&mut hasher);
            for handle in &viewport_tile_handles {
                handle.id().hash(&mut hasher);
            }
            for spec in &priority_viewport_tiles {
                spec.as_ref()
                    .map(|(handle, clip_top)| (handle.id(), *clip_top))
                    .hash(&mut hasher);
            }
            if let Some(water) = &carrier_water {
                water.phase.hash(&mut hasher);
            }
            rendered.bridge_scene.hash(&mut hasher);
            for spec in &bridge_viewport_tiles {
                spec.as_ref().map(|(handle, row)| (handle.id(), *row)).hash(&mut hasher);
            }
            #[cfg(feature = "voxel-view")]
            if visual_world_enabled && !retain_visual_world && !keep_hidden_lcd {
                for tile in &visual_tiles {
                    tile.texture.id().hash(&mut hasher);
                }
            }
            hasher.finish()
        };
        let facing_only_redraw = visual_world_mode_unchanged
            && rendered.map_name.as_ref() == Some(&snapshot.overworld.map_name)
            && previous_viewport_origin == Some((start_x, start_y))
            && rendered.map_visual_key == Some(map_visual_key)
            && rendered.position_key == Some(position_key)
            && rendered.appearance_key == Some(appearance_key)
            && rendered.player_sprite_mode == Some(snapshot.overworld.mode)
            && rendered.player_sprite_facing != Some(snapshot.overworld.facing)
            && !ambient_tile_frame_due;
        let retained_texture_content = keep_hidden_lcd || restored_room.is_some()
            || (visual_world_mode_unchanged
                && rendered.map_texture.is_some()
                && rendered.map_priority_texture.is_some()
                && rendered.tile_frame_key == Some(tile_frame_key));
        let active_camera_walk = (same_map || connection_viewport_origin.is_some()) && player_walking;
        let next_walk_viewport_origin = next_walk_viewport_origin(
            previous_viewport_origin,
            rendered.walk_viewport_origin,
            Some((start_x, start_y)),
            active_camera_walk,
        );
        // The active base and priority surfaces include a complete four-tile
        // halo, which covers the largest ordinary camera step without exposing
        // an edge or requiring a duplicate texture pair.
        // There is exactly one mutable base-layer LCD image. Keeping its handle on
        // the visible entity lets Bevy draw the previous complete viewport until
        // the replacement upload is ready. A former origin cache stored this same
        // active handle and then mutated it for later camera positions, so every
        // cached entry silently aliased and returned whichever viewport was drawn
        // last. A room hit copies independent pixels into the active images.
        let crossings = minnesota_field_ink::Crossings::new(
            map, tileset, [start_x, start_y], effective_time_of_day, snow,
        );
        let mut landmark_foreground = place_pixels::legends::Foreground::default();
        let viewport_texture = if facing_only_redraw || retained_texture_content {
            rendered
                .map_texture
                .clone()
                .expect("facing-only redraw retains an initialized base texture")
        } else {
            let base = compose_tile_grid(
                &viewport_tile_handles,
                CLASSIC_SCROLL_TILES_X as usize,
                CLASSIC_SCROLL_TILES_Y as usize,
                rendered.map_texture.clone(),
                &mut images,
            );
            if let Some(mut image) = images.get_mut(&base)
                && let Some(data) = image.data.as_mut()
            {
                minnesota_field_ink::blit(&field_slots, &transition_tiles, data);
                rendered.cave_pixels.blit(CLASSIC_SCROLL_TILES_X as usize, data);
                rendered.building_pixels.blit(data, false);
                if let Some(water) = &carrier_water {
                    rendered.building_pixels.animate_carrier_water(
                        water, data, &mut transition_tiles, &mut field_slots,
                    );
                }
                floor_light::paint(
                    &render_sources, &rendered.building_pixels, start_x, start_y, data,
                    &mut transition_tiles, &banks,
                );
                let active_frozen = crystal_core::northstar::winter_water::seasonal_water_map(&map.map_name)
                    && if snapshot.seasonal_water == crystal_core::northstar::winter_water::Phase::Native {
                        snow
                    } else { snapshot.seasonal_water.frozen() };
                let mut surface = minnesota_field_ink::Surface::new(
                    map, tileset, [start_x, start_y], effective_time_of_day, &rendered.building_pixels, active_frozen,
                );
                if minnesota {
                    let ely_layout = source_art_by_map.get("MnElyShorePass").map(|(art, _)| art.metatile_layout.as_slice());
                    place_pixels::paint(&render_sources, start_x, start_y, data, &mut transition_tiles, active_frozen, snow, ely_layout);
                    if surface.outdoors() {
                        for source in &render_sources {
                            let Some((art, _)) = source_art_by_map.get(source.map.map_name.as_str())
                            else { continue };
                            surface.scenery.bind(
                                &render_sources, source, [start_x, start_y], snow, active_frozen,
                                art, &transition_tiles, &rendered.building_pixels, data,
                            );
                        }
                    }
                    surface.scenery.landmarks.draw(&render_sources, [start_x, start_y], data, snow);
                    if !buried.is_empty() {
                        field_pickups::paint(
                            &buried, [start_x, start_y], effective_time_of_day, data, &mut transition_tiles,
                        );
                    }
                }
                if let Some((art, _)) = source_art_by_map.get(map.map_name.as_str())
                    && let Some(source) = render_sources.iter().find(|s| s.map.map_name == map.map_name)
                {
                    place_pixels::homes::finish_home(
                        source, &art.rooms, [start_x, start_y], data, &mut transition_tiles,
                    );
                    place_pixels::stairs::paint(
                        source, [start_x, start_y], data, &mut transition_tiles,
                    );
                }
                // Water reflections and road markings lie below the girders.
                if let Some(track) = &railway {
                    track.paint(data, &mut transition_tiles, effective_time_of_day, snow);
                }
                let beacon = rendered.building_pixels.evening(&render_sources, data);
                let harbor = minnesota_field_ink::HarborView::new(map, start_x, start_y, effective_time_of_day, snow);
                rendered.water_motion.bind(&field_slots, &transition_tiles, beacon, harbor, surface, data);
                landmark_foreground = rendered.water_motion.landmarks().finish(data, &mut transition_tiles);
                rendered.building_pixels.finish_overhead(data, &mut transition_tiles);
                if let Some((art, _)) = source_art_by_map.get(map.map_name.as_str()) {
                    minnesota_field_ink::stcloud_causeway::paint(map,tileset,[start_x,start_y],effective_time_of_day,snow,&art.metatile_layout,data);
                }
            }
            base
        };
        let priority_viewport_texture = if facing_only_redraw || retained_texture_content {
            rendered
                .map_priority_texture
                .clone()
                .expect("facing-only redraw retains an initialized priority texture")
        } else {
            let priority = compose_priority_tile_grid(
                &priority_viewport_tiles,
                CLASSIC_SCROLL_TILES_X as usize,
                CLASSIC_SCROLL_TILES_Y as usize,
                rendered.map_priority_texture.clone(),
                &mut images,
            );
            let canopy = minnesota_field_ink::Canopy::new(
                &snapshot, map, tileset, [start_x, start_y], effective_time_of_day, snow,
            );
            if (rendered.building_pixels.has_eaves
                || canopy.is_some()
                || !landmark_foreground.is_empty()
                || cave_overhang
                || railway.is_some()
                || crossings.covered()
                || !field_priority.is_empty())
                && let Some(mut image) = images.get_mut(&priority)
                && let Some(data) = image.data.as_mut()
            {
                // Match the ledge below without changing the clipped alpha mask
                // that lets actors walk behind its lip.
                minnesota_field_ink::blit(&field_priority, &transition_tiles, data);
                if cave_overhang {
                    rendered.cave_pixels.blit(CLASSIC_SCROLL_TILES_X as usize, data);
                }
                rendered.building_pixels.blit(data, true);
                landmark_foreground.paint(data);
                if let Some(canopy) = canopy {
                    canopy.paint(data);
                }
                if let Some(track) = &railway {
                    track.paint_overhead(data,effective_time_of_day,snow);
                }
                crossings.overhead(data);
            }
            priority
        };
        // Once allocated, retain a transparent surface on ordinary maps. This
        // keeps deferred entities/handles coherent without changing native pixels.
        let bridge_viewport_texture = if keep_hidden_lcd {
            rendered.map_bridge_texture.clone()
        } else if rendered.bridge_scene || rendered.map_bridge_texture.is_some() {
            Some(if facing_only_redraw || retained_texture_content {
                rendered.map_bridge_texture.clone().unwrap_or_else(|| {
                    compose_priority_tile_grid(
                        &bridge_viewport_tiles,
                        CLASSIC_SCROLL_TILES_X as usize,
                        CLASSIC_SCROLL_TILES_Y as usize,
                        None,
                        &mut images,
                    )
                })
            } else {
                compose_priority_tile_grid(
                    &bridge_viewport_tiles,
                    CLASSIC_SCROLL_TILES_X as usize,
                    CLASSIC_SCROLL_TILES_Y as usize,
                    rendered.map_bridge_texture.clone(),
                    &mut images,
                )
            })
        } else {
            None
        };
        if !facing_only_redraw && !retained_texture_content
            && (crossings.active() || prairie_board_tiles.iter().any(Option::is_some))
            && let Some(handle) = &bridge_viewport_texture
            && let Some(mut image) = images.get_mut(handle)
            && let Some(data) = image.data.as_mut()
        {
            crossings.deck(data);
            bridge_source_overlay::paint_prairie_boards(&prairie_board_tiles,data,snow,matches!(effective_time_of_day,"nite"|"night"));
        }
        rendered.map_bridge_texture.clone_from(&bridge_viewport_texture);
        // Retain the background's transition copy with its lighting and artwork.
        if !transition_tiles.is_empty() && !facing_only_redraw && !retained_texture_content {
            if let Some(key) = room_key
                && !crossings.active()
                && rendered.water_motion.static_room()
            {
                let _ = rendered.rooms.remember(
                    key,
                    tile_frame_key,
                    &images,
                    &viewport_texture,
                    &priority_viewport_texture,
                    &transition_tiles,
                );
            }
            rendered.transition_tiles = transition_tiles;
            rendered.transition_bridge_mask = bridge_viewport_tiles.iter().map(Option::is_some).collect();
        }
        rendered.map_texture = Some(viewport_texture.clone());
        rendered.map_priority_texture = Some(priority_viewport_texture.clone());
        #[cfg(feature = "voxel-view")]
        {
            if !visual_world_enabled && rendered.visual_world_texture.is_some() {
                rendered.visual_world_texture = None;
                rendered.visual_world_texture_usage = marais_atlas::Usage::Shared;
                rendered.visual_terrace_datum = None;
                rendered.pending_terrace = None;
                rendered.visual_source_regions = Default::default();
                rendered.visual_jump_ledges = Default::default();
            }
            if visual_world_enabled
                && !retain_visual_world
                && !facing_only_redraw
                && (!retained_texture_content || keep_hidden_lcd)
            {
                // Fullscreen 2D and 2.5D often request exactly the same grid.
                // Reuse its complete image instead of composing and uploading a
                // second identical multi-megabyte atlas on every camera step.
                let _trace = crystal_voxel_view::loading_trace::span("frame.source_atlas", || {
                    serde_json::json!({"map": map.map_name.as_str()})
                });
                let shared = if cave_style.is_none()
                    && field_slots.is_empty()
                    && !building_window
                    && railway.is_none()
                    && visual_world_tiles_x == CLASSIC_SCROLL_TILES_X
                    && visual_world_tiles_y == CLASSIC_SCROLL_TILES_Y
                    && visual_tiles.iter().map(|tile| &tile.texture).eq(viewport_tile_handles.iter())
                {
                    Some(viewport_texture.clone())
                } else {
                    destination_preload::exact_atlas(arrival, visual_window, &visual_tiles, &images)
                };
                let _atlas = crystal_voxel_view::loading_trace::span("world.source_atlas", || {
                    let kind = match &shared {
                        Some(handle) if handle == &viewport_texture => "lcd",
                        Some(_) => "prefetched",
                        None => "composed",
                    };
                    serde_json::json!({"kind": kind, "map": map.map_name.as_str()})
                });
                let (texture, usage) = if let Some(texture) = shared {
                    (texture, marais_atlas::Usage::Shared)
                } else {
                    let usage = rendered.visual_world_texture_usage;
                    let writable = rendered.visual_world_texture.as_ref()
                        .filter(|handle| usage != marais_atlas::Usage::Shared && *handle != &viewport_texture)
                        .map(|handle| marais_atlas::Reuse::Owned {
                            handle: handle.clone(),
                            slide: slide.as_ref().filter(|_| {
                                usage == marais_atlas::Usage::Plain(rendered.visual_world_grid_origin)
                            }),
                        });
                    let (texture, usage) = marais_atlas::compose(
                        &visual_tiles, &render_sources, visual_window, snow, writable, &mut images,
                    );
                    if native_minnesota && let Some(mut source) = images.get_mut(&texture) {
                        crystal_voxel_view::stage_source_atlas(&mut source);
                    }
                    (texture, usage)
                };
                rendered.visual_world_texture_usage = usage;
                rendered.visual_world_texture = Some(texture);
            }
            rendered.visual_world_grid_size =
                UVec2::new(visual_world_tiles_x as u32, visual_world_tiles_y as u32);
            rendered.visual_world_grid_origin = visual_window.origin;
            rendered.visual_world_enabled = visual_world_enabled;
            rendered.transition_modeled = modeled_entry;
        }
        #[cfg(any(test, feature = "voxel-view"))]
        {
            if collect_visual_tiles && !retain_visual_world {
                // The retained map key covers the blocks and placement of every
                // contributing region. A texture phase cannot change collision.
                #[cfg(feature = "voxel-view")]
                let ledges = tileset_art.terrace_cache.edges(
                    &render_sources,
                    runtime_shell.shell.runtime(),
                );
                #[cfg(not(feature = "voxel-view"))]
                let ledges = terrain_ledges::collect(&render_sources, runtime_shell.shell.runtime().data());
                rendered.visual_jump_ledges = match ledges {
                    Ok(ledges) => ledges,
                    Err(error) => {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                        return;
                    }
                };
                rendered.visual_source_regions = visual_source_regions(&render_sources);
            }
            #[cfg(feature="voxel-view")]
            if visual_world_enabled
                && (rendered.visual_tiles_revision.is_none()
                    || !visual_world_mode_unchanged
                    || rendered.map_visual_key != Some(map_visual_key))
            {
                // Full native domains depend on map/connection identity, not on
                // the camera crop or a live water-animation frame.
                let job = match tileset_art.terrace_cache.resolve(
                    &snapshot,
                    &render_sources,
                    runtime_shell.shell.runtime(),
                    &rendered.visual_jump_ledges,
                    visual_sources.as_mut(),
                ) {
                    Ok(datum) => datum,
                    Err(error) => {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                        return;
                    }
                };
                let ready = job.get().cloned();
                rendered.pending_terrace = ready.is_none().then_some(job);
                rendered.visual_terrace_datum = ready.flatten();
            }
            if !retain_visual_world {
                #[cfg(feature = "voxel-view")]
                {
                    // Never restore a publication from another source basis,
                    // even if a later warp lands at the same map coordinates.
                    source_window::retire(std::mem::take(&mut rendered.covered_visual_tiles));
                    if native_minnesota {
                        source_window::retire(std::mem::take(&mut rendered.visual_tiles));
                    }
                    rendered.visual_pending_slide = rendered.visual_tiles_revision.zip(slide);
                    rendered.visual_animation_groups = None;
                }
                rendered.visual_animation_revision = rendered.visual_animation_revision.wrapping_add(1);
                rendered.visual_animation_indices.clear();
                rendered.visual_animation_indices.extend(
                    visual_tiles.iter().enumerate().filter_map(|(index, tile)| {
                        tile.animation_frames.is_some().then_some(index)
                    }),
                );
                rendered.visual_tiles_revision =
                    visual_tile_grid_is_complete(&visual_tiles, visual_window.size).then(|| {
                        visual_terrain_revision(map_visual_key, (start_x, start_y), &visual_tiles)
                    });
            }
            rendered.visual_tiles = visual_tiles;
            // Capture the verified bounds of the map used for THIS terrain build.
            // The live session can already point elsewhere during a retained scene;
            // neither its current map nor the padded viewport defines source bounds.
            rendered.source_map_size_core_tiles = runtime_shell.shell.runtime().data()
                .saved_map_tile_bounds(&map.map_name)
                .filter(|(width, height)| *width > 0 && *height > 0)
                .map(|(width, height)| UVec2::new(u32::from(width), u32::from(height)));
        }
        #[cfg(feature = "voxel-view")]
        {tileset_art.visual_seasonal=visual_seasonal;}
        rendered.viewport_origin = Some((start_x, start_y));
        rendered.walk_viewport_origin = next_walk_viewport_origin;
        #[cfg(feature = "voxel-view")]
        crystal_voxel_view::loading_trace::phase(&mut field_phase, "frame.field_actors");
        rendered.map_visual_key = Some(map_visual_key);
        rendered.tile_frame_key = (!keep_hidden_lcd).then_some(tile_frame_key);
        let mut visible_tileset_art_keys = vec![tileset_art_key.clone()];
        for connection in &map.attributes.connections {
            if let Some(target_map) = snapshot
                .maps
                .iter()
                .find(|candidate| candidate.map_name == connection.target_map)
                && let Some(target_tileset) = snapshot
                    .tilesets
                    .iter()
                    .find(|candidate| candidate.tileset_id == target_map.attributes.tileset_name)
            {
                visible_tileset_art_keys.push(TilesetArtKey {
                    tileset_id: target_tileset.tileset_id.clone(),
                    time_of_day: visible_effective_map_time_of_day(
                        target_map,
                        live_time_of_day,
                        flash_active,
                    )
                    .to_string(),
                    palette_map: target_tileset.palette_map.clone(),
                });
            }
        }
        visible_tileset_art_keys.sort_by(|left, right| {
            left.tileset_id
                .cmp(&right.tileset_id)
                .then_with(|| left.time_of_day.cmp(&right.time_of_day))
                .then_with(|| left.palette_map.cmp(&right.palette_map))
        });
        visible_tileset_art_keys.dedup();
        runtime_shell.ambient_tileset_animation_active = visible_tileset_art_keys.iter().any(|key| {
            tileset_art
                .cache
                .get(key)
                .is_some_and(|art| !art.animated_tiles.is_empty())
        });
        let mut schedule = visible_tileset_art_keys
            .iter()
            .filter_map(|key| tileset_art.cache.get(key))
            .flat_map(|art| {
                art.animated_tiles
                    .values()
                    .filter(|animation| {
                        !animation.requires_forest_restless
                            || snapshot
                                .progression
                                .active_engine_flags
                                .contains("ENGINE_FOREST_IS_RESTLESS")
                    })
                    .flat_map(|animation| {
                        std::iter::once((animation.frame_ticks.max(1), animation.phase_offset))
                            .chain(animation.additional_schedule.iter().copied())
                    })
            })
            .collect::<Vec<_>>();
        schedule.sort_unstable();
        schedule.dedup();
        runtime_shell.ambient_tileset_animation_schedule = schedule;
        let camera_offset =
            visible_overworld_camera_offset(&rendered, &runtime_shell, movement_subframe);
        set_overworld_map_scroll(&mut map_sprites, camera_offset);
        let northstar_entry = northstar_transition::uses_field(&runtime_shell);
        let transition_replaces_map = !northstar_entry
            && runtime_shell
                .visible_battle_transition
                .is_some_and(|transition| {
                    transition.frame >= if transition.trainer_battle { 2 } else { 3 }
                })
                && !matches!(
                    runtime_shell.pending_overworld_step_boundary,
                    Some(PendingOverworldStepBoundary::WildBattle)
                );
        let map_visibility = if transition_replaces_map {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for entity in tiles.iter() {
            commands.entity(entity).insert(map_visibility);
        }
        // Neighbors are children of the scroll surface, so the cheap
        // retained path above moves them without touching the active roster.
        // Reproject on a new viewport origin before the late early return.
        for entity in classic_seam_actors.iter() {
            commands.entity(entity).try_despawn();
        }
        if (!visual_world_enabled || classic_visible) && let Some(parent) = map_base_surfaces.iter().next() {
            classic_seam_actors::spawn(
                &mut seam_history,
                &mut commands, parent, &runtime_shell, &snapshot, &render_sources,
                (start_x, start_y), &mut tileset_art, &mut images,
            );
        }
        if can_update_positions_in_place
            && tiles.iter().count() == 2 + usize::from(rendered.map_bridge_texture.is_some())
            && update_overworld_sprite_positions(
                &snapshot,
                rendered.bridge_scene,
                movement_subframe,
                runtime_shell.visible_ledge_jump,
                runtime_shell.player_walk_from,
                runtime_shell.player_walk_frame_ticks,
                runtime_shell.player_walk_total_ticks,
                &runtime_shell.object_walk_from,
                &runtime_shell.object_walk_frame_ticks_by_id,
                &runtime_shell.object_walk_total_ticks_by_id,
                runtime_shell.trainer_walk_from.as_ref(),
                runtime_shell.object_walk_frame_ticks,
                runtime_shell.object_walk_total_ticks,
                camera_offset,
                start_x,
                start_y,
                &mut player_sprites,
                &mut ledge_shadows,
                &mut object_sprites,
            )
        {
            rendered.tile = Some(snapshot.overworld.tile);
            rendered.world_key = Some(world_key);
            rendered.position_key = Some(position_key);
            rendered.state_hash = Some(state_hash);
            rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
            rendered.shell_render_key = Some(shell_render_key);
            return;
        }
        if tiles.iter().next().is_none() {
            let base = commands.spawn((

    // Image pixel (0, 0) is already the playfield's top-left;
    // center the complete 640x576 composite on the camera.
    (Sprite { image: viewport_texture,
                        custom_size: Some(Vec2::new(CLASSIC_SCROLL_WIDTH, CLASSIC_SCROLL_HEIGHT)),
                        ..default()
                    },
    map_visibility,
    Transform::from_xyz(0.0, 0.0, 0.0),),
                PlayfieldTile,
            )).id();
            if !visual_world_enabled || classic_visible {
                classic_seam_actors::spawn(
                    &mut seam_history,
                    &mut commands, base, &runtime_shell, &snapshot, &render_sources,
                    (start_x, start_y), &mut tileset_art, &mut images,
                );
            }
            commands.spawn((
                (Sprite { image: priority_viewport_texture,
                        custom_size: Some(Vec2::new(CLASSIC_SCROLL_WIDTH, CLASSIC_SCROLL_HEIGHT)),
                        ..default()
                    },
    map_visibility,
    Transform::from_xyz(0.0, 0.0, 2.4),),
                PlayfieldTile,
                PlayfieldPriorityTile,
            ));
        }
        if let Some(texture) = bridge_viewport_texture
            && bridge_surfaces.iter().next().is_none()
        {
            commands.spawn((
                Sprite {
                    image: texture,
                    custom_size: Some(Vec2::new(CLASSIC_SCROLL_WIDTH, CLASSIC_SCROLL_HEIGHT)),
                    ..default()
                },
                map_visibility,
                Transform::from_xyz(camera_offset.x, camera_offset.y, bridge_source_overlay::OVERLAY_DEPTH),
                PlayfieldTile,
                PlayfieldBridgeTile,
            ));
        }
        {
            let mut reconciled_object_entities = std::collections::HashSet::new();
            // `LoadAndSortSprites` in the ASM/TypeScript renderer orders objects by
            // their live runtime Y coordinate, then X. Declaration order is not a
            // rendering order: using it makes NPCs draw in front of characters they
            // should be behind (especially after scripted movement).
            let mut visible_object_indices: Vec<usize> = (0..snapshot.visible_objects.len()).collect();
            visible_object_indices.sort_by_key(|index| {
                let object = &snapshot.visible_objects[*index];
                let tile = object
                    .object_identifier
                    .as_ref()
                    .and_then(|object_id| {
                        snapshot
                            .visible_object_runtime_tiles
                            .get(object_id)
                            .copied()
                    })
                    .or_else(|| object_tile_position_checked(object));
                tile.map(|tile| (tile.y, tile.x))
                    .unwrap_or((i16::MAX, i16::MAX))
            });
            for index in visible_object_indices {
                let object = &snapshot.visible_objects[index];
                if object_presentation::hide_mankato_actor(
                    &snapshot.overworld.map_name,
                    object.object_identifier.as_deref(),
                    &snapshot,
                    Some(&runtime_shell),
                ) {
                    continue;
                }
                let Some(source_object_slot) = snapshot.visible_object_slots.get(index).copied() else {
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!("visible object {index} has no source object slot"),
                    );
                    return;
                };
                let object_tile = object
                    .object_identifier
                    .as_ref()
                    .and_then(|object_id| {
                        snapshot
                            .visible_object_runtime_tiles
                            .get(object_id)
                            .copied()
                    })
                    .or_else(|| object_tile_position_checked(object));
                let Some(object_tile) = object_tile else {
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!(
                            "visible object {:?} on {} has out-of-range runtime coordinates ({}, {})",
                            object.object_identifier,
                            snapshot.overworld.map_name,
                            object.x,
                            object.y
                        ),
                    );
                    return;
                };
                let Some((view_x, view_y)) = runtime_event_view_tile(object_tile, start_x, start_y)
                else {
                    continue;
                };
                let walking_from = object.object_identifier.as_ref().and_then(|object_id| {
                    runtime_shell
                        .trainer_walk_from
                        .as_ref()
                        .filter(|(walking_id, _)| walking_id == object_id)
                        .map(|(_, from)| *from)
                        .or_else(|| runtime_shell.object_walk_from.get(object_id).copied())
                });
                let destination_visible = overworld_object_in_visual_region(view_x, view_y);
                let origin_visible = walking_from
                    .and_then(|from| runtime_event_view_tile(from, start_x, start_y))
                    .is_some_and(|(x, y)| overworld_object_in_visual_region(x, y));
                if !destination_visible && !origin_visible {
                    continue;
                }

                let link_proxy = crystal_assets::link_club::is_link_peer_proxy(&snapshot.overworld.map_name,object);
                let peer_design = if link_proxy {
                    let Some(appearance) = link_peer_look(&runtime_shell) else {continue;};
                    Some(appearance)
                } else {None};
                // Day Care tokens refer to residents, not PNG asset names.
                let resident = match object.sprite.as_str() {
                    "SPRITE_DAY_CARE_MON_1" => Some(&snapshot.day_care.man),
                    "SPRITE_DAY_CARE_MON_2" => Some(&snapshot.day_care.lady),
                    _ => None,
                };
                let resolved_object_sprite = if let Some(resident) = resident {
                    let Some(pokemon) = resident.pokemon.as_ref().filter(|_| resident.active) else {
                        continue;
                    };
                    pokemon.species.id.as_str()
                } else {
                    object.sprite.as_str()
                };
                let mut sprite_id = resolve_visible_object_sprite_asset_id(
                    &runtime_shell.asset_root,
                    resolved_object_sprite,
                    &snapshot.script_events.variable_sprites,
                    &snapshot.presentation.menu_icons,
                );
                if (resident
                    .and_then(|resident| resident.pokemon.as_ref())
                    .is_some_and(visible_pokemon_is_shiny)
                    || shiny_partner_index == Some(index))
                    && let Some(shiny) = pokemon_overworld_art::shiny_variant(&sprite_id)
                {
                    sprite_id = shiny;
                }
                let northstar_models::Field { model: model_source_id, design } = northstar_models::field(
                    runtime_shell.shell.runtime(),
                    &snapshot.overworld.map_name,
                    object,
                    resolved_object_sprite,
                    &sprite_id,
                    &snapshot.script_events.variable_sprites,
                    &snapshot.presentation.menu_icons,
                );
                let model_palette = match visible_map_object_model_palette(
                    &runtime_shell.asset_root, &snapshot.overworld.map_name, object,
                    resolved_object_sprite, &model_source_id,
                    &snapshot.script_events.variable_sprites,
                ) {
                    Ok(palette) => palette,
                    Err(error) => {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                        return;
                    }
                };
                // ASM object_event palette 0 means "use the sprite's compiled
                // default", not palette bank 0.  The TS renderer resolves this
                // before instantiating the animation; doing a raw `pal & 7` here
                // makes most NPCs use the wrong colors.
                let palette_id = resolve_visible_object_palette(
                    &object.sprite,
                    object.pal,
                    &snapshot.presentation.sprite_palette_defaults,
                );
                let direction = object
                    .object_identifier
                    .as_ref()
                    .and_then(|object_id| snapshot.visible_object_facings.get(object_id).copied())
                    .or_else(|| object_event_initial_facing(&object.spritemovedata));
                let Some(direction) = direction else {
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!(
                            "visible object {:?} on {} has no runtime or source-facing direction",
                            object.object_identifier,
                            snapshot.overworld.map_name,
                        ),
                    );
                    return;
                };
                let look = northstar_field::Look::in_world(
                    design, object, &snapshot.overworld.map_name, &snapshot, snow,
                );
                let model_source_id = match look {
                    Some(northstar_field::Look::Berry(tree)) => tree.source(),
                    _ => model_source_id,
                };
                let sprite_art = if let Some(appearance)=peer_design {
                    player_field::art(&mut tileset_art,&runtime_shell.asset_root,
                        "chris",palette_id,effective_time_of_day,player_field::Player::Peer(appearance),&mut images)
                } else {northstar_field::art(
                    &mut tileset_art,
                    &runtime_shell.asset_root,
                    &sprite_id,
                    look,
                    palette_id,
                    effective_time_of_day,
                    &mut images,
                )};
                if let Some(art) = sprite_art {
                    let strides = art.strides.cloned();
                    let poses = art.views.direction(direction);
                    let frame = poses.standing.clone();
                    let walking_frame = object_walking_frame(poses, &object.spritemovedata);
                    let animated = walking_frame.is_some();
                    let alternate_walking = poses.alternate_walking.as_ref().map(|frame| frame.handle.clone());
                    let native_gait = alternate_walking.is_some();
                    // Keep the existing alternate for legacy encounter costumes
                    // without giving their scripted slides a walking cycle.
                    let alternate = if !animated
                        && snapshot.overworld.map_name.starts_with("Mn")
                        && field_life::creature(&model_source_id).is_some()
                    {
                        poses.walking.clone()
                    } else {
                        None
                    };
                    #[cfg(any(test, feature = "voxel-view"))]
                    let directional_frames = [
                        Direction::Down,
                        Direction::Left,
                        Direction::Up,
                        Direction::Right,
                    ]
                    .into_iter()
                    .map(|view_direction| {
                        let view = art.views.direction(view_direction);
                        let walking = object_walking_frame(view, &object.spritemovedata)
                            .map(|frame| frame.handle);
                        let second = view.alternate_walking.as_ref().map(|frame| frame.handle.clone());
                        (view.standing.handle.clone(), walking, second)
                    })
                    .collect();
                    let walk_phase = object
                        .object_identifier
                        .as_ref()
                        .and_then(|object_id| runtime_shell.object_walk_phases.get(object_id).copied());
                    let uses_action_frame = animated
                        && walking_from.is_some()
                        && !scripted_actor_uses_standing_frame(
                            runtime_shell.visible_script_movement.as_ref(),
                            object.object_identifier.as_deref(),
                        )
                        && walk_phase.map_or(
                            !runtime_shell.object_walk_stride,
                            object_walk_uses_action_frame,
                        );
                    let display_frame = if native_gait {
                        use crystal_assets::minnesota_small_sprite::FieldPose;
                        match visible_pokemon_actor_pose(
                            &runtime_shell,
                            object.object_identifier.as_deref(),
                            animated,
                            movement_subframe,
                        ) {
                            FieldPose::Rest => &frame,
                            FieldPose::First => walking_frame.as_ref().unwrap_or(&frame),
                            FieldPose::Second => poses.alternate_walking.as_ref().unwrap_or(&frame),
                        }
                    } else if uses_action_frame {
                        walking_frame.as_ref().unwrap_or(&frame)
                    } else {
                        &frame
                    };
                    let footprint = northstar_field::footprint(
                        &snapshot.overworld.map_name, object, display_frame.size,
                    );
                    let (object_x, object_y) = if let Some(from) = walking_from {
                        let trainer_is_walking =
                            object.object_identifier.as_ref().is_some_and(|object_id| {
                                runtime_shell
                                    .trainer_walk_from
                                    .as_ref()
                                    .is_some_and(|(walking_id, _)| walking_id == object_id)
                            });
                        let (remaining, total_ticks) = if trainer_is_walking {
                            (
                                runtime_shell.object_walk_frame_ticks,
                                runtime_shell.object_walk_total_ticks,
                            )
                        } else {
                            let Some(object_id) = object.object_identifier.as_ref() else {
                                record_visible_render_error(
                                    &mut commands,
                                    &mut runtime_shell,
                                    anyhow::anyhow!("retained object walk has no object identifier"),
                                );
                                return;
                            };
                            let Some(remaining) = runtime_shell
                                .object_walk_frame_ticks_by_id
                                .get(object_id)
                                .copied()
                            else {
                                record_visible_render_error(
                                    &mut commands,
                                    &mut runtime_shell,
                                    anyhow::anyhow!(
                                        "retained object walk {object_id} has no remaining-frame timer"
                                    ),
                                );
                                return;
                            };
                            let Some(total) = runtime_shell
                                .object_walk_total_ticks_by_id
                                .get(object_id)
                                .copied()
                            else {
                                record_visible_render_error(
                                    &mut commands,
                                    &mut runtime_shell,
                                    anyhow::anyhow!(
                                        "retained object walk {object_id} has no total-frame timer"
                                    ),
                                );
                                return;
                            };
                            (remaining, total)
                        };
                        let target = render_tile_playfield_position(view_x, view_y);
                        if total_ticks == 0 {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!("retained object walk has a zero-frame duration"),
                            );
                            return;
                        }
                        let Some((from_view_x, from_view_y)) =
                            runtime_event_view_tile(from, start_x, start_y)
                        else {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!(
                                    "retained object walk origin ({}, {}) overflows viewport coordinates",
                                    from.x,
                                    from.y,
                                ),
                            );
                            return;
                        };
                        // Moving OAM may begin just outside the LCD and enter during
                        // this stride. A static-position viewport clamp here would
                        // collapse that valid offscreen origin to the destination.
                        let from = render_tile_playfield_position(from_view_x, from_view_y);
                        walking_object_sprite_position(
                            from,
                            target,
                            footprint,
                            remaining,
                            total_ticks,
                            movement_subframe,
                        )
                    } else {
                        overworld_sprite_position(view_x, view_y, footprint)
                    };
                    let (image, flip_x) = player_field::stride(
                        &display_frame.handle,
                        !native_gait && uses_action_frame
                            && matches!(direction, Direction::Up | Direction::Down)
                            && walk_phase.map_or(
                                !runtime_shell.object_walk_stride,
                                object_walk_uses_mirrored_action_frame,
                            ),
                        strides.as_ref(),
                        direction,
                    );
                    let next_sprite = Sprite {
                        image: image.clone(),
                        custom_size: Some(display_frame.size),
                        flip_x,
                        ..default()
                    };
                    // Match LoadAndSortSprites: objects farther down the map are
                    // nearer the camera and must draw over objects above them.
                    let next_transform = Transform::from_xyz(
                        object_x + camera_offset.x,
                        object_y + camera_offset.y + (display_frame.size.y - footprint.y) * 0.5,
                        if objects_above_priority.contains(&index) {
                            2.41
                        } else {
                            bridge_source_overlay::actor_depth(
                                overworld_entity_depth(object_tile, Some(source_object_slot), (start_x, start_y)),
                                rendered.bridge_scene,
                                bridge_source_overlay::object_traversal(&object.spritemovedata),
                            )
                        },
                    );
                    if let Some(object_id) = object.object_identifier.as_deref() {
                        let frames_remaining = runtime_shell
                            .visible_script_movement
                            .as_ref()
                            .filter(|movement| movement.object_id == object_id)
                            .map_or_else(
                                || {
                                    runtime_shell
                                        .object_walk_frame_ticks_by_id
                                        .get(object_id)
                                        .copied()
                                        .unwrap_or(0)
                                },
                                |_| runtime_shell.object_walk_frame_ticks,
                            );
                        if scripted_actor_has_active_jump(
                            runtime_shell.visible_script_movement.as_ref(),
                            object_id,
                            frames_remaining,
                        ) {
                            let Some(shadow) = ledge_shadow_frame_for_art(
                                &mut tileset_art,
                                &runtime_shell.asset_root,
                                &mut images,
                            ) else {
                                let error = tileset_art
                                    .ledge_shadow_error
                                    .clone()
                                    .unwrap_or_else(|| "unknown jump shadow load error".to_string());
                                record_visible_render_error(
                                    &mut commands,
                                    &mut runtime_shell,
                                    anyhow::anyhow!(
                                        "required scripted jump shadow could not be rendered: {error}"
                                    ),
                                );
                                return;
                            };
                            spawn_overworld_jump_shadow(
                                &mut commands,
                                shadow,
                                next_transform.translation.x,
                                object_y + camera_offset.y,
                                footprint.y,
                                direction,
                                object_id,
                                next_transform.translation.z,
                            );
                        }
                    }
                    let next_visible = VisibleObjectSprite {
                        #[cfg(any(test, feature = "voxel-view"))]
                        directional_frames,
                        world_facing: direction,
                        object_index: index,
                        object_identifier: object.object_identifier.clone(),
                        // The 3D renderer must use the same selected local wardrobe as the
                        // generated 2D actor. Keep authored native-sheet IDs when a
                        // custom bank was used instead of the generated design.
                        source_id: Arc::from(northstar_models::story_actor(&snapshot.overworld.map_name, object, resolved_object_sprite, &sprite_id, if strides.is_some() {
                            look.and_then(northstar_field::Look::model_source).unwrap_or(model_source_id.as_str())
                        } else { model_source_id.as_str() })),
                        field_design: match look {
                            Some(northstar_field::Look::Person { design, .. } | northstar_field::Look::LinkStaff(design)) if strides.is_some() => {
                                Some(design)
                            }
                            _ => None,
                        },
                        model_palette,
                        above_priority: objects_above_priority.contains(&index),
                        standing: frame.handle.clone(),
                        walking: walking_frame.or(alternate).map(|frame| frame.handle),
                        alternate_walking,
                        strides,
                        mirror_walking: matches!(direction, Direction::Up | Direction::Down),
                        animated,
                    };
                    let retained = retain_object_sprites
                        .then(|| {
                            object_sprites
                                .iter_mut()
                                .find(|(_, rendered, _, _)| rendered.object_index == index)
                        })
                        .flatten();
                    if let Some((entity, mut rendered, mut transform, mut sprite)) =
                        retained
                    {
                        *rendered = next_visible;
                        *transform = next_transform;
                        *sprite = next_sprite;
                        reconciled_object_entities.insert(entity);
                    } else {
                        commands.spawn((next_sprite, next_transform, ObjectMarker, next_visible));
                    }
                } else {
                    let key = SpriteArtKey {
                        sprite_id: sprite_id.clone(),
                        palette_id,
                        time_of_day: normalize_tileset_time_of_day(effective_time_of_day),
                    };
                    let error = tileset_art
                        .sprite_errors
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| "unknown overworld sprite load error".to_string());
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!(
                            "required overworld sprite art {} palette {} could not be rendered: {}",
                            sprite_id,
                            palette_id,
                            error
                        ),
                    );
                    return;
                }
                if runtime_debug_overlays_enabled() {
                    let (object_tile_x, object_tile_y) = render_tile_playfield_position(view_x, view_y);
                    spawn_object_label(&mut commands, object, object_tile_x, object_tile_y, &model_source_id);
                }
            }
            if retain_object_sprites {
                for (entity, _, _, _) in object_sprites.iter_mut() {
                    if !reconciled_object_entities.contains(&entity) {
                        queue_existing_entity_despawn(&mut commands, &mut queued_despawns, entity);
                    }
                }
            }
        }

        if let Some(dust) = runtime_shell.visible_strength_boulder_dust.as_ref() {
            let time_of_day = effective_time_of_day;
            let Some(frames) = boulder_dust_frames_for_art(
                &mut tileset_art,
                &runtime_shell.asset_root,
                time_of_day,
                &mut images,
            ) else {
                let key = normalize_tileset_time_of_day(time_of_day);
                let error = tileset_art
                    .boulder_dust_errors
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| "unknown boulder dust load error".to_string());
                record_visible_render_error(
                    &mut commands,
                    &mut runtime_shell,
                    anyhow::anyhow!("required boulder dust could not be rendered: {error}"),
                );
                return;
            };
            if let Some(target) = snapshot
                .visible_object_runtime_tiles
                .get(&dust.object_id)
                .copied()
            {
                let Some((target_view_x, target_view_y)) =
                    runtime_event_view_tile(target, start_x, start_y)
                else {
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!("Strength boulder target overflows viewport coordinates"),
                    );
                    return;
                };
                let retained_origin = runtime_shell.object_walk_from.get(&dust.object_id).copied();
                let visible = [Some(target), retained_origin]
                    .into_iter()
                    .flatten()
                    .any(|tile| {
                        runtime_event_view_tile(tile, start_x, start_y).is_some_and(|(x, y)| {
                            (0..VIEWPORT_TILES_X).contains(&x) && (0..VIEWPORT_TILES_Y).contains(&y)
                        })
                    });
                if visible {
                    let mut position = render_tile_playfield_position(target_view_x, target_view_y);
                    if let Some(from) = retained_origin {
                        let Some(remaining) = runtime_shell
                            .object_walk_frame_ticks_by_id
                            .get(&dust.object_id)
                            .copied()
                        else {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!("Strength boulder dust has no remaining-frame timer"),
                            );
                            return;
                        };
                        let Some(total) = runtime_shell
                            .object_walk_total_ticks_by_id
                            .get(&dust.object_id)
                            .copied()
                        else {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!("Strength boulder dust has no total-frame timer"),
                            );
                            return;
                        };
                        if total == 0 {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!("Strength boulder dust has a zero-frame duration"),
                            );
                            return;
                        }
                        let Some((from_view_x, from_view_y)) =
                            runtime_event_view_tile(from, start_x, start_y)
                        else {
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!(
                                    "Strength boulder origin overflows viewport coordinates"
                                ),
                            );
                            return;
                        };
                        let from = render_tile_playfield_position(from_view_x, from_view_y);
                        let progress =
                            (f32::from(total) - f32::from(remaining.min(total))) / f32::from(total);
                        position.0 = from.0 + (position.0 - from.0) * progress;
                        position.1 = from.1 + (position.1 - from.1) * progress;
                    }
                    let (offset_x, offset_y) = match dust.direction {
                        Direction::Down => (0.0, -4.0),
                        Direction::Up => (0.0, 8.0),
                        Direction::Left => (6.0, 2.0),
                        Direction::Right => (-6.0, 2.0),
                    };
                    let frame = &frames[usize::from((dust.age / 2) % 2)];
                    let (x, y) = overworld_sprite_position_from_base(
                        position.0 + offset_x * 4.0,
                        position.1 - offset_y * 4.0,
                        frame.size,
                    );
                    commands.spawn((

    // SPRITEMOVEDATA_BOULDERDUST carries LOW_PRIORITY, so
    // keep it immediately behind its tracked boulder.
    (Sprite { image: frame.handle.clone(),
                                custom_size: Some(frame.size),
                                ..default()
                            },
    Transform::from_xyz(
                                x,
                                y,
                                overworld_entity_depth(target, None, (start_x, start_y)) - 0.000_001,
                            ),),
                        ObjectMarker,
                        BoulderDustMarker,
                    ));
                }
            }
        }

        if let Err(error) = spawn_visible_cut_animation(
            &mut commands,
            &runtime_shell,
            &snapshot,
            &mut tileset_art,
            &mut images,
            start_x,
            start_y,
            effective_time_of_day,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        if let Err(error) = spawn_visible_headbutt_animation(
            &mut commands,
            &runtime_shell,
            &snapshot,
            map,
            &mut tileset_art,
            &mut images,
            start_x,
            start_y,
            effective_time_of_day,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        if let Some(emote) = runtime_shell.visible_overworld_emote.clone() {
            let movement = match visible_emote_target_movement(&snapshot, &runtime_shell, &emote.object)
            {
                Ok(movement) => movement,
                Err(error) => {
                    record_visible_render_error(&mut commands, &mut runtime_shell, error);
                    return;
                }
            };
            if let Some(movement) = movement {
                if let Some((x, y)) = visible_tracking_object_playfield_position(
                    movement.target,
                    movement.from,
                    movement.frames_remaining,
                    movement.total_frames,
                    movement_subframe,
                    start_x,
                    start_y,
                    camera_offset,
                ) {
                    match emote_frame_for_art(
                        &mut tileset_art,
                        &runtime_shell.asset_root,
                        &emote.emote,
                        &mut images,
                    ) {
                        Some(frame) => {
                            let (emote_x, emote_y) =
                                overworld_emote_position_from_base(x, y, frame.size);
                            commands.spawn((
                                (Sprite { image: frame.handle,
                                        custom_size: Some(frame.size),
                                        ..default()
                                    },
    Transform::from_xyz(emote_x, emote_y, 3.2),),
                                ObjectMarker,
                            ));
                        }
                        None => {
                            let error = tileset_art
                                .emote_errors
                                .get(&emote.emote)
                                .cloned()
                                .unwrap_or_else(|| "unknown emote load error".to_string());
                            record_visible_render_error(
                                &mut commands,
                                &mut runtime_shell,
                                anyhow::anyhow!(
                                    "required emote art {} could not be rendered: {}",
                                    emote.emote,
                                    error
                                ),
                            );
                            return;
                        }
                    };
                }
            }
        }

        if runtime_debug_overlays_enabled() {
            for warp in &map.events.warps {
                let Some(tile) = warp_tile_position_checked(warp) else {
                    continue;
                };
                spawn_event_marker(
                    &mut commands,
                    start_x,
                    start_y,
                    tile,
                    Color::srgb(0.18, 0.42, 0.96),
                    TILE_SIZE * 0.34,
                    1.1,
                );
                spawn_warp_event_label(&mut commands, start_x, start_y, warp);
            }
            for bg in &map.events.bg_events {
                let Some(tile) = background_event_tile_position_checked(bg) else {
                    continue;
                };
                spawn_event_marker(
                    &mut commands,
                    start_x,
                    start_y,
                    tile,
                    Color::srgb(0.92, 0.92, 0.86),
                    TILE_SIZE * 0.26,
                    1.2,
                );
                spawn_bg_event_label(&mut commands, start_x, start_y, bg);
            }
            for coord in &map.events.coord_events {
                let Some(tile) = coord_event_tile_position_checked(coord) else {
                    continue;
                };
                spawn_event_marker(
                    &mut commands,
                    start_x,
                    start_y,
                    tile,
                    Color::srgb(0.74, 0.42, 0.94),
                    TILE_SIZE * 0.42,
                    1.3,
                );
                spawn_coord_event_label(&mut commands, start_x, start_y, coord);
            }
        }

        let (movement_from, movement_remaining, movement_total) = runtime_shell
            .visible_ledge_jump
            .map(|jump| (Some(jump.from), 16_u8.saturating_sub(jump.frame), 16))
            .unwrap_or((
                runtime_shell.player_walk_from,
                runtime_shell.player_walk_frame_ticks,
                runtime_shell.player_walk_total_ticks,
            ));
        let Some((mut player_x, mut player_y_base)) =
            visible_player_playfield_position_for_duration_with_subframe(
                snapshot.overworld.tile,
                movement_from,
                movement_remaining,
                movement_total,
                movement_subframe,
                start_x,
                start_y,
            )
        else {
            record_visible_render_error(
                &mut commands,
                &mut runtime_shell,
                anyhow::anyhow!(
                    "player tile ({}, {}) is outside the visible render viewport origin ({start_x}, {start_y})",
                    snapshot.overworld.tile.x,
                    snapshot.overworld.tile.y
                ),
            );
            return;
        };
        player_x += camera_offset.x;
        player_y_base += camera_offset.y;
        if let Err(error) = spawn_visible_fly_animation(
            &mut commands,
            &runtime_shell,
            &mut tileset_art,
            &mut images,
            player_x,
            player_y_base,
            effective_time_of_day,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        let female = snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE;
        let (player_sprite_id, player_sprite_token, player_palette_override) = player_art;
        let player_palette_id = resolve_visible_object_palette(
            player_sprite_token,
            player_palette_override,
            &snapshot.presentation.sprite_palette_defaults,
        );
        let player_art = player_field::art(
            &mut tileset_art,
            &runtime_shell.asset_root,
            player_sprite_id,
            player_palette_id,
            effective_time_of_day,
            player_field::local(&snapshot),
            &mut images,
        );
        if snapshot.overworld_player_hidden {
            // `hide_object PLAYER`/special presentation owns this state. The
            // sprite is intentionally absent; it is not an art-load failure.
        } else if let Some(art) = player_art {
            let view = art.views.direction(snapshot.overworld.facing);
            let standing_frame = view.frame(false);
            let walking_frame = Some(view.frame(true));
            let strides = art.strides.cloned();
            #[cfg(feature = "voxel-view")]
            let directional_frames = art.views.player_directions();
            let seated = matches!(player_sprite_id, "mn_canoe_chris" | "mn_canoe_kris");
            let cast = runtime_shell.visible_fishing_animation
                .filter(|_| minnesota)
                .and_then(|animation| {
                    let look = snapshot.trainer.player_appearance.unwrap_or_else(|| {
                        crystal_core::player_appearance::PlayerAppearance::field_lead(female)
                    });
                    let facing = snapshot.overworld.facing;
                    if seated {
                        // Preserve an external canoe drawing with its own rider.
                        let pixels = images.get(&standing_frame.handle)?.data.as_deref()?;
                        if pixels != look.canoe_sprite(facing, false) {
                            return None;
                        }
                    } else if strides.is_none() {
                        return None;
                    }
                    Some(tileset_art.angler.pose(look, facing, seated, animation, &mut images))
                });
            let fishing_frame = if let Some(cast) = &cast {
                Some(cast.actor.clone())
            } else if runtime_shell.visible_fishing_animation.is_some()
                && snapshot.trainer.player_appearance.is_none()
                && strides.is_none()
                && !seated
            {
                match fishing_player_frame(
                    &mut tileset_art,
                    &runtime_shell.asset_root,
                    female,
                    snapshot.overworld.facing,
                    player_palette_id,
                    effective_time_of_day,
                    &mut images,
                ) {
                    Ok(frame) => Some(frame),
                    Err(error) => {
                        record_visible_render_error(&mut commands, &mut runtime_shell, error);
                        return;
                    }
                }
            } else {
                None
            };
            let player_is_moving =
                !runtime_shell
                    .visible_script_movement
                    .as_ref()
                    .is_some_and(|movement| {
                        (movement.object_id == "PLAYER" && movement.active_uses_standing_frame)
                            || (movement.follower_object_id.as_deref() == Some("PLAYER")
                                && movement.follower_active_uses_standing_frame
                                && runtime_shell.player_walk_frame_ticks > 0)
                    })
                    && (runtime_shell.visible_ledge_jump.is_some()
                        || runtime_shell.player_walk_frame_ticks > 0);
            let player_uses_action_frame =
                player_is_moving && player_walk_uses_action_frame(runtime_shell.player_walk_stride);
            let frame = if let Some(frame) = fishing_frame.as_ref() {
                frame
            } else if player_uses_action_frame {
                walking_frame.as_ref().unwrap_or(&standing_frame)
            } else {
                &standing_frame
            };
            let (player_x, player_ground_y) =
                overworld_sprite_position_from_base(player_x, player_y_base, frame.size);
            let fishing_bob = runtime_shell
                .visible_fishing_animation
                .filter(|animation| {
                    cast.is_none() && animation.phase == VisibleFishingPhase::Hook
                        && animation.frame < 32
                        && animation.frame & 1 == 1
                })
                .map_or(0.0, |_| -(TILE_SIZE / SOURCE_TILE_SIZE as f32));
            let player_y = player_ground_y
                + visible_ledge_jump_y_offset(runtime_shell.visible_ledge_jump)
                + fishing_bob;
            let player_depth_tile = runtime_shell.visible_ledge_jump.map_or_else(
                || {
                    runtime_shell
                        .player_walk_from
                        .filter(|_| runtime_shell.player_walk_frame_ticks > 0)
                        .unwrap_or(snapshot.overworld.tile)
                },
                |jump| {
                    if jump.frame < WALK_FRAME_HOLD_TICKS {
                        jump.from
                    } else {
                        TilePosition {
                            x: jump.from.x + (jump.to.x - jump.from.x) / 2,
                            y: jump.from.y + (jump.to.y - jump.from.y) / 2,
                        }
                    }
                },
            );
            let player_has_scripted_jump = scripted_actor_has_active_jump(
                runtime_shell.visible_script_movement.as_ref(),
                "PLAYER",
                runtime_shell.player_walk_frame_ticks,
            );
            if ledge_jump_has_active_shadow(runtime_shell.visible_ledge_jump)
                || player_has_scripted_jump
            {
                let Some(shadow) = ledge_shadow_frame_for_art(
                    &mut tileset_art,
                    &runtime_shell.asset_root,
                    &mut images,
                ) else {
                    let error = tileset_art
                        .ledge_shadow_error
                        .clone()
                        .unwrap_or_else(|| "unknown ledge shadow load error".to_string());
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!("required jump shadow could not be rendered: {error}"),
                    );
                    return;
                };
                spawn_overworld_jump_shadow(
                    &mut commands,
                    shadow,
                    player_x,
                    player_ground_y,
                    frame.size.y,
                    runtime_shell
                        .visible_ledge_jump
                        .and_then(|jump| visible_jump_direction(jump.from, jump.to))
                        .unwrap_or(snapshot.overworld.facing),
                    "PLAYER",
                    bridge_source_overlay::actor_depth(
                            overworld_entity_depth(player_depth_tile, None, (start_x, start_y)),
                            rendered.bridge_scene,
                            snapshot.overworld.mode.traversal_state(),
                        ),
                );
            }
            let mirror_walking =
                canoe_shore::mirrors_player_stride(player_sprite_id, snapshot.overworld.facing);
            let (player_image, player_flip_x) = player_field::stride(
                &frame.handle,
                player_uses_action_frame && runtime_shell.player_walk_mirror_stride && mirror_walking,
                strides.as_ref(),
                snapshot.overworld.facing,
            );
            if retain_player_sprite && runtime_shell.visible_fly_animation.is_none() {
                if let Ok((mut transform, mut sprite, mut frames)) =
                    player_sprites.single_mut()
                {
                    sprite.image = player_image.clone();
                    *transform = Transform::from_xyz(
                        player_x,
                        player_y,
                        bridge_source_overlay::actor_depth(
                            overworld_entity_depth(player_depth_tile, None, (start_x, start_y)),
                            rendered.bridge_scene,
                            snapshot.overworld.mode.traversal_state(),
                        ),
                    );
                    sprite.custom_size = Some(frame.size);
                    sprite.flip_x = player_flip_x;
                    #[cfg(feature = "voxel-view")]
                    {
                        frames.directional_frames = directional_frames;
                    }
                    if frames.source_id.as_ref() != player_sprite_id {
                        frames.source_id = Arc::from(player_sprite_id);
                    }
                    frames.standing = standing_frame.handle.clone();
                    frames.walking = walking_frame.as_ref().map(|frame| frame.handle.clone());
                    frames.strides = strides;
                    frames.mirror_walking = mirror_walking;
                    rendered.player_sprite_facing = Some(snapshot.overworld.facing);
                    rendered.player_sprite_mode = Some(snapshot.overworld.mode);
                }
            } else if !retain_player_sprite && runtime_shell.visible_fly_animation.is_none() {
                commands.spawn((
                    (Sprite { image: player_image.clone(),
                            custom_size: Some(frame.size),
                            flip_x: player_flip_x,
                            ..default()
                        },
    Transform::from_xyz(
                            player_x,
                            player_y,
                            bridge_source_overlay::actor_depth(
                            overworld_entity_depth(player_depth_tile, None, (start_x, start_y)),
                            rendered.bridge_scene,
                            snapshot.overworld.mode.traversal_state(),
                        ),
                        ),),
                    PlayerMarker,
                    PlayerSpriteFrames {
                        source_id: Arc::from(player_sprite_id),
                        #[cfg(feature = "voxel-view")]
                        directional_frames,
                        standing: standing_frame.handle.clone(),
                        walking: walking_frame.as_ref().map(|frame| frame.handle.clone()),
                        strides,
                        mirror_walking,
                    },
                ));
                rendered.player_sprite_facing = Some(snapshot.overworld.facing);
                rendered.player_sprite_mode = Some(snapshot.overworld.mode);
            }
            if let Err(error) = spawn_visible_fishing_animation(
                &mut commands,
                &runtime_shell,
                cast.as_ref().map(|c| &c.tackle),
                snapshot.overworld.facing,
                player_x,
                player_y,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            if let Some(rustle) = runtime_shell.visible_grass_rustle.filter(|_| {
                !matches!(player_sprite_id, "mn_canoe_chris" | "mn_canoe_kris")
                    && runtime_shell
                        .visible_ledge_jump
                        .is_none_or(|jump| jump.frame >= WALK_FRAME_HOLD_TICKS)
            }) {
                let time_of_day = effective_time_of_day;
                let rustle_tileset = winter_render_behavior::rustle_tileset_at(
                    &tileset_art_key.tileset_id,
                    map.attributes.width,
                    &map.blocks,
                    rustle.tile,
                );
                let rustle_tileset = match (snow, winter_render_behavior::grass_cache_style(rustle_tileset)) {
                    (true, None) => "mn_winter_outdoor",
                    (false, Some(_)) => winter_render_behavior::animation_source(rustle_tileset),
                    _ => rustle_tileset,
                };
                let Some(frames) = grass_rustle_frames_for_art(
                    &mut tileset_art,
                    &runtime_shell.asset_root,
                    rustle_tileset,
                    time_of_day,
                    &mut images,
                ) else {
                    let key = grass_rustle_art_key(rustle_tileset, time_of_day);
                    let error = tileset_art
                        .grass_rustle_errors
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| "unknown grass rustle load error".to_string());
                    record_visible_render_error(
                        &mut commands,
                        &mut runtime_shell,
                        anyhow::anyhow!("required grass rustle could not be rendered: {error}"),
                    );
                    return;
                };
                let rustle_frame = &frames[usize::from((rustle.age / 4) % 2)];
                let (rustle_x, rustle_y) = grass_rustle_position_from_player_ground(
                    player_x,
                    player_ground_y,
                    frame.size.y,
                    rustle_frame.size,
                );
                commands.spawn((
                    (Sprite { image: rustle_frame.handle.clone(),
                            custom_size: Some(rustle_frame.size),
                            ..default()
                        },
    Transform::from_xyz(
                            rustle_x,
                            rustle_y,
                            2.5 + f32::from(rustle.tile.y) * 0.001,
                        ),),
                    PlayerFacingMarker,
                    GrassRustleMarker,
                ));
            }
        } else {
            let key = SpriteArtKey {
                sprite_id: player_sprite_id.to_string(),
                palette_id: player_palette_id,
                time_of_day: normalize_tileset_time_of_day(effective_time_of_day),
            };
            let error = tileset_art
                .sprite_errors
                .get(&key)
                .cloned()
                .unwrap_or_else(|| "unknown player sprite load error".to_string());
            record_visible_render_error(
                &mut commands,
                &mut runtime_shell,
                anyhow::anyhow!(
                    "required player sprite art {} palette {} could not be rendered: {}",
                    player_sprite_id,
                    player_palette_id,
                    error
                ),
            );
            return;
        }
        if runtime_debug_overlays_enabled() {
            let (facing_dx, facing_dy) = snapshot.overworld.facing.delta();
            commands.spawn((
                (Sprite {
                        color: Color::srgb(1.0, 0.95, 0.32),
                        custom_size: Some(player_facing_marker_size(facing_dx, facing_dy)),
                        ..default()
                    },
    Transform::from_xyz(
                        player_x + facing_dx as f32 * TILE_SIZE * 0.28,
                        player_y_base - facing_dy as f32 * TILE_SIZE * 0.28,
                        2.2,
                    ),),
                PlayerFacingMarker,
            ));
        }

        if runtime_debug_overlays_enabled() {
            spawn_map_status_label(&mut commands, &snapshot);
            spawn_map_connection_labels(&mut commands, map);
        }

        if let Some(transition) = runtime_shell.visible_battle_transition
            && !modeled_entry
            && !northstar_entry
            && !matches!(
                runtime_shell.pending_overworld_step_boundary,
                Some(PendingOverworldStepBoundary::WildBattle)
            )
        {
            let dark = visible_effective_map_time_of_day(map, live_time_of_day, flash_active)
                .eq_ignore_ascii_case("dark");
            let textures = (|| -> Result<(Handle<Image>, Handle<Image>, Option<Handle<Image>>)> {
                let base = prepare_battle_transition_texture(
                    &runtime_shell.asset_root,
                    transition,
                    &rendered.transition_tiles,
                    camera_offset,
                    dark,
                    false,
                    rendered.transition_texture.clone(),
                    &mut images,
                )?;
                let priority = prepare_battle_transition_texture(
                    &runtime_shell.asset_root,
                    transition,
                    &rendered.transition_tiles,
                    camera_offset,
                    dark,
                    true,
                    rendered.transition_priority_texture.clone(),
                    &mut images,
                )?;
                let bridge = if rendered.bridge_scene {
                    Some(bridge_source_overlay::transition_overlay(
                        &base,
                        &rendered.transition_bridge_mask,
                        camera_offset,
                        rendered.transition_bridge_texture.clone(),
                        &mut images,
                    )?)
                } else {
                    None
                };
                Ok((base, priority, bridge))
            })();
            match textures {
                Ok((texture, priority, bridge)) => {
                    rendered.transition_bridge_texture.clone_from(&bridge);
                    rendered.transition_texture = Some(texture.clone());
                    rendered.transition_priority_texture = Some(priority.clone());
                    let wave_start = (if transition.trainer_battle { 4 } else { 3 }) + 75 + 2;
                    let wave = transition.cave_environment
                        && !transition.stronger_enemy
                        && transition.frame >= wave_start;
                    #[cfg(feature = "fullscreen-scaling")]
                    let fullscreen_transition = fullscreen_regional_battle_transition(&runtime_shell);
                    #[cfg(not(feature = "fullscreen-scaling"))]
                    let fullscreen_transition = false;
                    if (transition_replaces_map || fullscreen_transition) && !wave {
                        for (texture, z) in [(texture.clone(), BATTLE_TRANSITION_BASE_Z), (priority.clone(), 2.4)]
                            .into_iter()
                            .chain(bridge.map(|texture| (texture, BATTLE_TRANSITION_BASE_Z + 0.01)))
                        {
                            commands.spawn((
                                (Sprite { image: texture,
                                        custom_size: Some(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)),
                                        ..default()
                                    },
    Transform::from_xyz(0.0, 0.0, z),),
                                BattleCommandMarker,
                                BattleTransitionMarker,
                            ));
                        }
                    }
                    spawn_visible_battle_transition(
                        &mut commands,
                        transition,
                        Some(texture),
                        Some(priority),
                    );
                }
                Err(error) => record_visible_render_error(&mut commands, &mut runtime_shell, error),
            }
        }
        Some(player_y_base)
    };

    if runtime_shell.visible_battle_transition.is_none()
        && let Some(frame) = runtime_shell.visible_battle_sliding_intro
        && let Some(battle) = &snapshot.battle
    {
        if let Err(error) = spawn_visible_battle_sliding_intro(
            &mut commands,
            &snapshot,
            battle,
            frame,
            &mut tileset_art,
            &runtime_shell,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
    } else if runtime_shell.visible_battle_transition.is_none()
        && !capture_pokedex_active
        && let Some(battle) = &snapshot.battle
    {
        let player_send_out_pending = runtime_shell.battle_player_send_out_pending
            || (runtime_shell.battle_entry_messages_remaining == 0
                && runtime_shell
                    .battle_messages
                    .front()
                    .is_some_and(|message| visible_message_is_player_send_out(message)))
            || runtime_shell
                .visible_trainer_exit_animation
                .as_ref()
                .is_some_and(|animation| {
                    animation.side == crate::core::battle::turn::BattleSide::Player
                });
        let capture_enemy_hidden = runtime_shell
            .visible_capture_animation
            .as_ref()
            .is_some_and(VisibleCaptureAnimation::enemy_hidden);
        let capture_enemy_clip_tiles = runtime_shell
            .visible_capture_animation
            .as_ref()
            .and_then(VisibleCaptureAnimation::enemy_clip_tiles);
        let capture_throw_active = runtime_shell
            .visible_capture_animation
            .as_ref()
            .is_some_and(VisibleCaptureAnimation::throw_active);
        if let Err(error) = spawn_battle_battler_markers(
            &mut commands,
            &snapshot,
            battle,
            runtime_shell.battle_entry_messages_remaining,
            visible_trainer_result_frame(&runtime_shell),
            runtime_shell.battle_enemy_send_out_pending,
            player_send_out_pending,
            capture_enemy_hidden,
            capture_enemy_clip_tiles,
            capture_throw_active,
            runtime_shell.visible_send_out_animation.as_ref(),
            runtime_shell.visible_trainer_exit_animation.as_ref(),
            runtime_shell.visible_frontpic_animation.as_ref(),
            runtime_shell.visible_move_animations.front(),
            double_motion::active(&runtime_shell),
            visible_pending_faint_sides(&runtime_shell),
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        // Party screens replace the HUD; its sprites otherwise bleed through
        // the party background into the names and HP rows.
        if runtime_shell.battle_switch_cursor.is_none()
            && runtime_shell.battle_pack_target_mode.is_none()
            && !runtime_shell.battle_party_summary_open
            && !(snapshot.pending_move_learn.is_some()
                && runtime_shell.move_learn_forget_menu_open)
            && !visible_wild_entrance_animation_active(&runtime_shell)
            && let Err(error) = spawn_battle_hud(
                &mut commands,
                &snapshot,
                battle,
                runtime_shell.battle_entry_messages_remaining,
                runtime_shell.battle_enemy_send_out_pending
                    || visible_trainer_result_frame(&runtime_shell).is_some(),
                player_send_out_pending,
                runtime_shell.visible_trainer_exit_animation.is_some(),
                runtime_shell.battle_hp_tween.as_ref(),
                runtime_shell.battle_exp_tween.as_ref(),
                runtime_shell.shell.runtime().growth_rates(),
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            )
        {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        if !battle.is_double {
            spawn_visible_battle_hud_clear(
                &mut commands,
                &runtime_shell,
                tileset_art.battle_panels.canvas.as_ref(),
            );
        }
        if let Err(error) = spawn_visible_move_animation_objects(
            &mut commands,
            &snapshot,
            &runtime_shell,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        spawn_visible_move_animation_overlay(&mut commands, &runtime_shell);
        if let Err(error) = spawn_battle_command_menu(
            &mut commands,
            &snapshot,
            &runtime_shell,
            battle,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
        if let Err(error) = spawn_visible_send_out_poof(
            &mut commands,
            &snapshot,
            &runtime_shell,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
    } else if runtime_shell.visible_battle_transition.is_none()
        && !capture_pokedex_active
        && let Some(scene) = terminal_battle_scene.as_ref()
    {
        if let Some(battle) = scene.battle.as_ref() {
            if let Err(error) = spawn_battle_battler_markers(
                &mut commands,
                scene,
                battle,
                runtime_shell.battle_entry_messages_remaining,
                visible_trainer_result_frame(&runtime_shell),
                runtime_shell.battle_enemy_send_out_pending,
                runtime_shell.battle_player_send_out_pending,
                runtime_shell
                    .visible_capture_animation
                    .as_ref()
                    .is_some_and(VisibleCaptureAnimation::enemy_hidden),
                runtime_shell
                    .visible_capture_animation
                    .as_ref()
                    .and_then(VisibleCaptureAnimation::enemy_clip_tiles),
                runtime_shell
                    .visible_capture_animation
                    .as_ref()
                    .is_some_and(VisibleCaptureAnimation::throw_active),
                runtime_shell.visible_send_out_animation.as_ref(),
                runtime_shell.visible_trainer_exit_animation.as_ref(),
                runtime_shell.visible_frontpic_animation.as_ref(),
                runtime_shell.visible_move_animations.front(),
                double_motion::active(&runtime_shell),
                visible_pending_faint_sides(&runtime_shell),
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            if !(snapshot.pending_move_learn.is_some()
                && runtime_shell.move_learn_forget_menu_open)
                && !visible_wild_entrance_animation_active(&runtime_shell)
                && let Err(error) = spawn_battle_hud(
                    &mut commands,
                    scene,
                    battle,
                    runtime_shell.battle_entry_messages_remaining,
                    runtime_shell.battle_enemy_send_out_pending
                        || visible_trainer_result_frame(&runtime_shell).is_some(),
                    runtime_shell.battle_player_send_out_pending,
                    runtime_shell.visible_trainer_exit_animation.is_some(),
                    runtime_shell.battle_hp_tween.as_ref(),
                    runtime_shell.battle_exp_tween.as_ref(),
                    runtime_shell.shell.runtime().growth_rates(),
                    &mut tileset_art,
                    &runtime_shell.asset_root,
                    &mut images,
                )
            {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            if !battle.is_double {
                spawn_visible_battle_hud_clear(
                    &mut commands,
                    &runtime_shell,
                    tileset_art.battle_panels.canvas.as_ref(),
                );
            }
            if let Err(error) = spawn_visible_move_animation_objects(
                &mut commands,
                scene,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            spawn_visible_move_animation_overlay(&mut commands, &runtime_shell);
            if let Err(error) = spawn_battle_command_menu(
                &mut commands,
                if snapshot.pending_move_learn.is_some() { &snapshot } else { scene },
                &runtime_shell,
                battle,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
            if let Err(error) = spawn_visible_send_out_poof(
                &mut commands,
                scene,
                &runtime_shell,
                &mut tileset_art,
                &runtime_shell.asset_root,
                &mut images,
            ) {
                record_visible_render_error(&mut commands, &mut runtime_shell, error);
                return;
            }
        }
    } else if visible_pokegear_screen_active(&runtime_shell)
        || (snapshot.pending_move_learn.is_some()
            && runtime_shell.battle_messages.is_empty()
            && runtime_shell.special_boundary.is_none())
        || !scene_dialog_surface_active(&snapshot, &runtime_shell)
    {
        if runtime_debug_overlays_enabled() {
            spawn_field_prompt_marker(
                &mut commands,
                &runtime_shell,
                &snapshot,
                map,
                start_x,
                start_y,
            );
        }
        let mut field_command_render_error = None;
        spawn_field_command_menu(
            &mut commands,
            &snapshot,
            &runtime_shell,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
            &mut field_command_render_error,
        );
        if let Some(error) = field_command_render_error {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
    }
    if capture_pokedex_active {
        if let Err(error) = spawn_field_pokedex_screen(
            &mut commands,
            &snapshot,
            &runtime_shell,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        ) {
            record_visible_render_error(&mut commands, &mut runtime_shell, error);
            return;
        }
    }
    if !retain_map_name_sign
        && let Some(marker) = desired_sign
        && let Some(player_y_base) = sign_player_y
        && let Err(error) = spawn_visible_map_name_sign(
            &mut commands,
            &snapshot,
            marker,
            player_y_base,
            &mut tileset_art,
            &runtime_shell.asset_root,
            &mut images,
        )
    {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    if let Err(error) = spawn_scene_dialog(
        &mut commands,
        &snapshot,
        &runtime_shell,
        &mut tileset_art,
        &runtime_shell.asset_root,
        &mut images,
    ) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    if let Err(error) = spawn_active_pokemon_picture(
        &mut commands,
        &snapshot,
        &mut tileset_art,
        &runtime_shell.asset_root,
        &mut images,
    ) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    if let Err(error) = safari_visible::render(
        &mut commands, &snapshot, &runtime_shell, &mut tileset_art,
        &runtime_shell.asset_root, &mut images,
    ) {
        record_visible_render_error(&mut commands, &mut runtime_shell, error);
        return;
    }
    if runtime_shell.last_error.is_some() {
        spawn_shell_error_banner(&mut commands, &runtime_shell);
    } else if runtime_debug_overlays_enabled() {
        spawn_shell_status_banner(&mut commands, &runtime_shell);
        spawn_audio_status_label(&mut commands, &runtime_shell);
    }

    // Every fallible overworld compositor and overlay has succeeded. Retire
    // the title/full-screen presenter only now, after the destination map,
    // player, objects, and UI have all been staged into this command buffer.
    // Field-owned full-LCD screens keep the presenter until their UI closes.
    // A cold map pair is deferred, so retain one extra extraction unless both
    // layers were already visible at system start. The image allocation stays
    // alive for the next title/credits sequence; only its ECS entity retires.
    if !retained_field_fullscreen_active(&runtime_shell) {
        if map_base_surfaces.iter().next().is_some()
            && map_priority_surfaces.iter().next().is_some()
        {
            remove_presented_fullscreen_entity(&mut commands, &mut tileset_art);
        } else if tileset_art.presented_fullscreen_entity.is_some() {
            tileset_art.presented_fullscreen_release_pending = true;
        }
    }

    rendered.map_name = Some(snapshot.overworld.map_name.clone());
    rendered.visual_lighting = crystal_render_api::VisualWorldLighting::from_source_palette(effective_time_of_day);
    // Rooftops keep native fixed-palette pixels but expose the RTC to the 3D sky.
    rendered.visual_clock_enabled = (map.attributes.time_of_day.is_none()
        && map.attributes.environment.as_deref().is_some_and(|environment| {
            environment.eq_ignore_ascii_case("town")
                || environment.eq_ignore_ascii_case("route")
                || (snapshot.overworld.map_name.starts_with("Mn")
                    && environment.eq_ignore_ascii_case("forest"))
        }))
        || crystal_render_api::is_open_air_rooftop(&snapshot.overworld.map_name,&map.attributes.tileset_name);
    rendered.tile = Some(snapshot.overworld.tile);
    // A battle may have started directly from a save with no staged map.
    // Force full field reconciliation on return even if the player never moved.
    rendered.world_key = (!field_hidden).then_some(world_key);
    rendered.position_key = (!field_hidden).then_some(position_key);
    rendered.appearance_key = (!field_hidden).then_some(appearance_key);
    rendered.state_hash = Some(state_hash);
    rendered.snapshot_revision = Some(runtime_shell.snapshot_revision);
    rendered.dialog_key = dialog_key;
    rendered.shell_render_key = Some(shell_render_key);
    if rendered.title_active {
        tileset_art.northstar_opening_art = None;
        tileset_art.northstar_portrait = None;
    }
    rendered.title_active = false;
    acknowledge_rendered_field_text(&mut runtime_shell, &snapshot);
    #[cfg(feature = "voxel-view")]
    {
        rendered.visual_world_enabled = visual_world_enabled;
        rendered.transition_modeled = modeled_entry;
    }
}

fn next_walk_viewport_origin(
    previous_viewport_origin: Option<(i16, i16)>,
    active_walk_viewport_origin: Option<(i16, i16)>,
    next_viewport_origin: Option<(i16, i16)>,
    walking: bool,
) -> Option<(i16, i16)> {
    if !walking {
        return None;
    }
    if previous_viewport_origin != next_viewport_origin {
        previous_viewport_origin
    } else {
        active_walk_viewport_origin
    }
}

// The connection trigger and destination are the same physical tile in two
// map coordinate systems. Translate the previous camera into the new system
// before interpolating the step; retaining raw source coordinates would pan
// across an entire map, while dropping them makes the scenery jump.
fn translate_connection_viewport_origin(
    origin: (i16, i16),
    connection: &crate::core::world::session::ConnectionTransition,
) -> Option<(i16, i16)> {
    let scale = i32::from(RENDER_TILES_PER_RUNTIME_TILE);
    let translate = |value: i16, source: i16, destination: i16| {
        i16::try_from(i32::from(value) + (i32::from(destination) - i32::from(source)) * scale)
            .ok()
    };
    Some((
        translate(origin.0, connection.trigger.tile.x, connection.destination.tile.x)?,
        translate(origin.1, connection.trigger.tile.y, connection.destination.tile.y)?,
    ))
}

#[derive(Clone, Copy)]
struct VisibleFlyObjectState {
    x: u8,
    y: u8,
    x_offset: i32,
    angle: u8,
}

#[allow(clippy::too_many_arguments)]
fn spawn_visible_fly_animation(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    player_origin_x: f32,
    player_origin_y: f32,
    time_of_day: &str,
) -> Result<()> {
    let Some(animation) = runtime_shell.visible_fly_animation else {
        return Ok(());
    };
    let snapshot = runtime_shell.shell.snapshot()?;
    let actor = snapshot
        .party
        .slots
        .iter()
        .find(|slot| slot.index == animation.actor_party_index)
        .with_context(|| {
            format!(
                "FLY actor party index {} is missing from the retained party",
                animation.actor_party_index
            )
        })?;
    let icon_frames = battle_party_icon_frames(
        &snapshot, &actor.pokemon, rendered_art, &runtime_shell.asset_root, images,
    )
    .context("missing FLY party sprite")?;
    // SPRITE_ANIM_OBJ_RED_WALK runs Frameset_RedWalk over the two 16x16 icon
    // frames: 0, 1, 0, then horizontally flipped 1, eight ticks apiece.
    let icon_cycle = (animation.frame / 8) & 3;
    let icon = icon_frames[usize::from(icon_cycle & 1)].clone();
    let icon_flip_x = icon_cycle == 3;
    let (player_origin_x, player_origin_y) =
        overworld_sprite_position_from_base(player_origin_x, player_origin_y, icon.size);
    let (mut player, origin_y) = match animation.phase {
        VisibleFlyAnimationPhase::From => (
            VisibleFlyObjectState {
                x: 84,
                y: 80,
                x_offset: 0,
                angle: 0,
            },
            80_u8,
        ),
        VisibleFlyAnimationPhase::To => (
            VisibleFlyObjectState {
                x: 84,
                y: 248,
                x_offset: 0,
                angle: 0,
            },
            84_u8,
        ),
    };
    let mut player_delay = 0_u8;
    let mut player_amplitude = match animation.phase {
        VisibleFlyAnimationPhase::From => 0_u8,
        VisibleFlyAnimationPhase::To => 88_u8,
    };
    let mut leaf_counter = 0_u8;
    let mut leaves: Vec<VisibleFlyObjectState> = Vec::new();
    for _ in 0..=animation.frame {
        let previous_counter = leaf_counter;
        leaf_counter = leaf_counter.wrapping_add(1);
        if previous_counter & 7 == 0 {
            let selector = leaf_counter & 24;
            leaves.push(VisibleFlyObjectState {
                x: player.x,
                y: player
                    .y
                    .wrapping_add(selector.wrapping_mul(2))
                    .wrapping_add(64),
                x_offset: 0,
                angle: 0,
            });
        }
        match animation.phase {
            VisibleFlyAnimationPhase::From => {
                if player.y != 0 {
                    let previous_delay = player_delay;
                    player_delay = player_delay.wrapping_add(1);
                    if previous_delay >= 0x40 {
                        player.y = player.y.wrapping_sub(2);
                        if player_amplitude < 0x40 {
                            player_amplitude = player_amplitude.wrapping_add(8);
                        }
                        player.x_offset = visible_battle_anim_sine(
                            player.angle.wrapping_add(0x10),
                            player_amplitude,
                        );
                        player.angle = player.angle.wrapping_add(1);
                    }
                }
            }
            VisibleFlyAnimationPhase::To => {
                if player.y != 84 {
                    player.y = player.y.wrapping_add(2);
                    let amplitude = player_amplitude;
                    if player_amplitude != 0 {
                        player_amplitude = player_amplitude.wrapping_sub(2);
                    }
                    player.x_offset =
                        visible_battle_anim_sine(player.angle.wrapping_add(0x10), amplitude);
                    player.angle = player.angle.wrapping_add(1);
                }
            }
        }
        leaves.retain_mut(|leaf| {
            if leaf.x >= 184 {
                return false;
            }
            leaf.x = leaf.x.wrapping_add(2);
            leaf.y = leaf.y.wrapping_sub(1);
            leaf.x_offset = visible_battle_anim_sine(leaf.angle.wrapping_add(0x10), 0x40);
            leaf.angle = leaf.angle.wrapping_add(1);
            true
        });
    }

    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    for leaf in leaves {
        spawn_visible_field_move_oam(
            commands,
            &snapshot,
            rendered_art,
            &runtime_shell.asset_root,
            images,
            time_of_day,
            "cut_grass",
            "SPRITE_ANIM_OAMSET_LEAF",
            false,
            player_origin_x,
            player_origin_y,
            i32::from(leaf.x) + leaf.x_offset - 84,
            i32::from(leaf.y.wrapping_sub(origin_y) as i8),
        )?;
    }

    let x = player_origin_x + (i32::from(player.x) + player.x_offset - 84) as f32 * scale;
    let y = player_origin_y - i32::from(player.y.wrapping_sub(origin_y) as i8) as f32 * scale;
    commands.spawn((
        (Sprite { image: icon.handle,
                custom_size: Some(icon.size),
                flip_x: icon_flip_x,
                ..default()
            },
Transform::from_xyz(x, y, 3.2),),
        ObjectMarker,
    ));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn spawn_visible_headbutt_animation(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    map: &RuntimeMapCatalogSnapshot,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    start_x: i16,
    start_y: i16,
    time_of_day: &str,
) -> Result<()> {
    let Some(animation) = runtime_shell
        .visible_headbutt_animation
        .as_ref()
        .filter(|_| runtime_shell.field_notice.is_none())
    else {
        return Ok(());
    };
    let Some((target_x, target_y)) =
        runtime_tile_playfield_position(animation.target_tile, start_x, start_y)
    else {
        return Ok(());
    };
    let source_origin_x = target_x - TILE_SIZE * 0.5;
    let source_origin_y = target_y + TILE_SIZE * 0.5;
    let (spawn_x, spawn_y) = match animation.facing {
        Direction::Right => (12_i32, 11_i32),
        Direction::Left => (8, 11),
        Direction::Down => (10, 13),
        Direction::Up => (10, 9),
    };

    let tileset_key = TilesetArtKey {
        tileset_id: map.attributes.tileset_name.clone(),
        time_of_day: time_of_day.to_string(),
        palette_map: snapshot
            .tilesets
            .iter()
            .find(|tileset| tileset.tileset_id == map.attributes.tileset_name)
            .context("HEADBUTT requires the source tileset palette map")?
            .palette_map
            .clone(),
    };
    let grass = rendered_art
        .cache
        .get(&tileset_key)
        .and_then(|art| art.tile_handles.get(5))
        .cloned()
        .context("HEADBUTT requires source background tile $05")?;
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    for (piece_x, piece_y) in [(-8_i32, -8_i32), (0, -8), (-8, 0), (0, 0)] {
        let x = source_origin_x + (spawn_x + piece_x + 4) as f32 * scale;
        let y = source_origin_y - (spawn_y + piece_y + 4) as f32 * scale;
        commands.spawn((
            (Sprite { image: grass.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
Transform::from_xyz(x, y, 3.05),),
            ObjectMarker,
        ));
    }

    let mut frame_index = 0_u8;
    let mut duration = 2_u8;
    for _ in 0..animation.frame.saturating_sub(1) {
        if duration > 0 {
            duration -= 1;
        } else {
            frame_index = (frame_index + 1) % 4;
            duration = 2;
        }
    }
    let (oam_name, xflip) = match frame_index {
        0 | 2 => ("SPRITE_ANIM_OAMSET_TREE_1", false),
        1 => ("SPRITE_ANIM_OAMSET_HEADBUTT_TREE_2", false),
        3 => ("SPRITE_ANIM_OAMSET_HEADBUTT_TREE_2", true),
        _ => unreachable!("HEADBUTT frameset index is modulo four"),
    };
    spawn_visible_field_move_oam(
        commands,
        snapshot,
        rendered_art,
        &runtime_shell.asset_root,
        images,
        time_of_day,
        "headbutt_tree",
        oam_name,
        xflip,
        source_origin_x,
        source_origin_y,
        spawn_x,
        spawn_y,
    )
}

#[allow(clippy::too_many_arguments)]
fn spawn_visible_cut_animation(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    start_x: i16,
    start_y: i16,
    time_of_day: &str,
) -> Result<()> {
    let Some(animation) = runtime_shell
        .visible_cut_animation
        .as_ref()
        .filter(|_| runtime_shell.field_notice.is_none())
    else {
        return Ok(());
    };
    let Some((target_x, target_y)) =
        runtime_tile_playfield_position(animation.target_tile, start_x, start_y)
    else {
        return Ok(());
    };
    let source_origin_x = target_x - TILE_SIZE * 0.5;
    let source_origin_y = target_y + TILE_SIZE * 0.5;
    // The first loop spawns the objects after DoNextFrameForAllSprites; their
    // first OAM does not reach the screen until the following loop/frame.
    let Some(age) = animation.frame.checked_sub(2) else {
        return Ok(());
    };
    if animation.variant.eq_ignore_ascii_case("tree") {
        let oam_name = match age {
            0..=1 => Some("SPRITE_ANIM_OAMSET_TREE_1"),
            2..=18 => Some("SPRITE_ANIM_OAMSET_CUT_TREE_2"),
            19..=20 => Some("SPRITE_ANIM_OAMSET_CUT_TREE_3"),
            21 => Some("SPRITE_ANIM_OAMSET_CUT_TREE_4"),
            _ => None,
        };
        let Some(oam_name) = oam_name else {
            return Ok(());
        };
        let (spawn_x, spawn_y) = match animation.facing {
            Direction::Right => (12_i32, 11_i32),
            Direction::Left => (8, 11),
            Direction::Down => (10, 13),
            Direction::Up => (10, 9),
        };
        return spawn_visible_field_move_oam(
            commands,
            snapshot,
            rendered_art,
            &runtime_shell.asset_root,
            images,
            time_of_day,
            "cut_tree",
            oam_name,
            false,
            source_origin_x,
            source_origin_y,
            spawn_x,
            spawn_y,
        );
    }
    if !animation.variant.eq_ignore_ascii_case("grass") {
        anyhow::bail!(
            "unknown exported CUT animation variant {}",
            animation.variant
        );
    }
    let metatile_x = animation.target_tile.x / METATILE_WIDTH;
    let metatile_y = animation.target_tile.y / METATILE_WIDTH;
    let (player_x, player_y, direction_index) = match animation.facing {
        Direction::Down => (metatile_x, metatile_y - 1, 0_usize),
        Direction::Up => (metatile_x, metatile_y + 1, 4),
        Direction::Left => (metatile_x + 1, metatile_y, 8),
        Direction::Right => (metatile_x - 1, metatile_y, 12),
    };
    const LEAF_COORDS: [(i32, i32); 16] = [
        (11, 12),
        (9, 12),
        (11, 14),
        (9, 14),
        (11, 8),
        (9, 8),
        (11, 10),
        (9, 10),
        (7, 12),
        (9, 12),
        (7, 10),
        (9, 10),
        (11, 12),
        (13, 12),
        (11, 10),
        (13, 10),
    ];
    let parity = usize::from((player_x & 1) != 0) + usize::from((player_y & 1) != 0) * 2;
    let (base_x, base_y) = LEAF_COORDS[direction_index + parity];
    let amplitude = ((u16::from(age) + 1) / 2) as u8;
    for initial_angle in [0_u8, 0x10, 0x20, 0x30] {
        let angle = initial_angle.wrapping_add(age.wrapping_mul(3));
        spawn_visible_field_move_oam(
            commands,
            snapshot,
            rendered_art,
            &runtime_shell.asset_root,
            images,
            time_of_day,
            "cut_grass",
            "SPRITE_ANIM_OAMSET_LEAF",
            false,
            source_origin_x,
            source_origin_y,
            base_x + visible_battle_anim_sine(angle.wrapping_add(0x10), amplitude),
            base_y + visible_battle_anim_sine(angle, amplitude),
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn spawn_visible_field_move_oam(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    images: &mut Assets<Image>,
    time_of_day: &str,
    graphic: &str,
    oam_name: &str,
    frame_xflip: bool,
    source_origin_x: f32,
    source_origin_y: f32,
    object_x: i32,
    object_y: i32,
) -> Result<()> {
    if rendered_art.intro_sprite_bundle_cache.is_none() {
        rendered_art.intro_sprite_bundle_cache = Some(load_intro_sprite_anim_bundle(
            &snapshot.presentation.sprite_anim_bundle,
        )?);
    }
    let oam_set = rendered_art
        .intro_sprite_bundle_cache
        .as_ref()
        .and_then(|bundle| bundle.oam_sets.get(oam_name))
        .with_context(|| {
            format!("field-move OAM set {oam_name} is missing from the packed bundle")
        })?
        .clone();
    for piece in &oam_set.pieces {
        let piece_x = i32::from(piece.x);
        let piece_y = i32::from(piece.y);
        let tile = u8::try_from((piece.tile + oam_set.tile_offset).rem_euclid(256))
            .context("field-move OAM tile exceeds byte range")?;
        let attributes = piece.attributes;
        if attributes & 0x7 != 6 {
            anyhow::bail!(
                "CUT OAM set {oam_name} requires unexpected palette {}",
                attributes & 0x7
            );
        }
        let frame = visible_field_move_tile_frame(
            rendered_art,
            asset_root,
            images,
            time_of_day,
            graphic,
            tile,
        )?;
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let piece_x = if frame_xflip { -8 - piece_x } else { piece_x };
        let x = source_origin_x + (object_x + piece_x + 4) as f32 * scale;
        let y = source_origin_y - (object_y + piece_y + 4) as f32 * scale;
        commands.spawn((
            (Sprite { image: frame.handle.clone(),
                    custom_size: Some(frame.size),
                    ..default()
                },
Transform::from_xyz(x, y, 3.1),),
            ObjectMarker,
        ));
    }
    Ok(())
}

fn visible_field_move_tile_frame(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    images: &mut Assets<Image>,
    time_of_day: &str,
    graphic: &str,
    tile_index: u8,
) -> Result<SpriteFrame> {
    let time = normalize_tileset_time_of_day(time_of_day);
    let key = (graphic.to_string(), time.clone(), tile_index);
    if let Some(frame) = rendered_art.field_move_tile_cache.get(&key) {
        return Ok(frame.clone());
    }
    let path = asset_root
        .runtime_assets()
        .join("gfx/overworld")
        .join(format!("{graphic}.2bpp"));
    let data = crate::read_runtime_asset(&path)
        .with_context(|| format!("read field-move graphics {}", path.display()))?;
    let offset = usize::from(tile_index)
        .checked_mul(16)
        .context("field-move tile offset overflow")?;
    let tile = data.get(offset..offset + 16).with_context(|| {
        format!(
            "field-move tile {tile_index} is missing from {}",
            path.display()
        )
    })?;
    let palettes = load_npc_sprite_palette_bank(asset_root, &time)?;
    let palette = palettes
        .get(6)
        .context("field-move object requires PAL_OW_TREE palette 6")?;
    let mut pixels = vec![0_u8; 8 * 8 * 4];
    for row in 0..8_usize {
        for column in 0..8_usize {
            let bit = 1 << (7 - column);
            let colour = (((tile[row * 2 + 1] & bit != 0) as usize) << 1)
                | (tile[row * 2] & bit != 0) as usize;
            if colour == 0 {
                continue;
            }
            let target = (row * 8 + column) * 4;
            pixels[target..target + 3].copy_from_slice(&palette[colour]);
            pixels[target + 3] = 255;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: 8,
            height: 8,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    let frame = SpriteFrame {
        handle: images.add(image),
        size: Vec2::splat(TILE_SIZE),
    };
    rendered_art
        .field_move_tile_cache
        .insert(key, frame.clone());
    Ok(frame)
}
