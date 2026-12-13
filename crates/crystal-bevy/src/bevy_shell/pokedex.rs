// Alphabetical order from pokecrystal/data/pokemon/dex_order_alpha.asm.
const POKEDEX_ALPHA_ORDER: &[&str] = &[
    "ABRA",
    "AERODACTYL",
    "AIPOM",
    "ALAKAZAM",
    "AMPHAROS",
    "ARBOK",
    "ARCANINE",
    "ARIADOS",
    "ARTICUNO",
    "AZUMARILL",
    "BAYLEEF",
    "BEEDRILL",
    "BELLOSSOM",
    "BELLSPROUT",
    "BLASTOISE",
    "BLISSEY",
    "BULBASAUR",
    "BUTTERFREE",
    "CATERPIE",
    "CELEBI",
    "CHANSEY",
    "CHARIZARD",
    "CHARMANDER",
    "CHARMELEON",
    "CHIKORITA",
    "CHINCHOU",
    "CLEFABLE",
    "CLEFAIRY",
    "CLEFFA",
    "CLOYSTER",
    "CORSOLA",
    "CROBAT",
    "CROCONAW",
    "CUBONE",
    "CYNDAQUIL",
    "DELIBIRD",
    "DEWGONG",
    "DIGLETT",
    "DITTO",
    "DODRIO",
    "DODUO",
    "DONPHAN",
    "DRAGONAIR",
    "DRAGONITE",
    "DRATINI",
    "DROWZEE",
    "DUGTRIO",
    "DUNSPARCE",
    "EEVEE",
    "EKANS",
    "ELECTABUZZ",
    "ELECTRODE",
    "ELEKID",
    "ENTEI",
    "ESPEON",
    "EXEGGCUTE",
    "EXEGGUTOR",
    "FARFETCH_D",
    "FEAROW",
    "FERALIGATR",
    "FLAAFFY",
    "FLAREON",
    "FORRETRESS",
    "FURRET",
    "GASTLY",
    "GENGAR",
    "GEODUDE",
    "GIRAFARIG",
    "GLIGAR",
    "GLOOM",
    "GOLBAT",
    "GOLDEEN",
    "GOLDUCK",
    "GOLEM",
    "GRANBULL",
    "GRAVELER",
    "GRIMER",
    "GROWLITHE",
    "GYARADOS",
    "HAUNTER",
    "HERACROSS",
    "HITMONCHAN",
    "HITMONLEE",
    "HITMONTOP",
    "HO_OH",
    "HOOTHOOT",
    "HOPPIP",
    "HORSEA",
    "HOUNDOOM",
    "HOUNDOUR",
    "HYPNO",
    "IGGLYBUFF",
    "IVYSAUR",
    "JIGGLYPUFF",
    "JOLTEON",
    "JUMPLUFF",
    "JYNX",
    "KABUTO",
    "KABUTOPS",
    "KADABRA",
    "KAKUNA",
    "KANGASKHAN",
    "KINGDRA",
    "KINGLER",
    "KOFFING",
    "KRABBY",
    "LANTURN",
    "LAPRAS",
    "LARVITAR",
    "LEDIAN",
    "LEDYBA",
    "LICKITUNG",
    "LUGIA",
    "MACHAMP",
    "MACHOKE",
    "MACHOP",
    "MAGBY",
    "MAGCARGO",
    "MAGIKARP",
    "MAGMAR",
    "MAGNEMITE",
    "MAGNETON",
    "MANKEY",
    "MANTINE",
    "MAREEP",
    "MARILL",
    "MAROWAK",
    "MEGANIUM",
    "MEOWTH",
    "METAPOD",
    "MEW",
    "MEWTWO",
    "MILTANK",
    "MISDREAVUS",
    "MOLTRES",
    "MR__MIME",
    "MUK",
    "MURKROW",
    "NATU",
    "NIDOKING",
    "NIDOQUEEN",
    "NIDORAN_F",
    "NIDORAN_M",
    "NIDORINA",
    "NIDORINO",
    "NINETALES",
    "NOCTOWL",
    "OCTILLERY",
    "ODDISH",
    "OMANYTE",
    "OMASTAR",
    "ONIX",
    "PARAS",
    "PARASECT",
    "PERSIAN",
    "PHANPY",
    "PICHU",
    "PIDGEOT",
    "PIDGEOTTO",
    "PIDGEY",
    "PIKACHU",
    "PILOSWINE",
    "PINECO",
    "PINSIR",
    "POLITOED",
    "POLIWAG",
    "POLIWHIRL",
    "POLIWRATH",
    "PONYTA",
    "PORYGON",
    "PORYGON2",
    "PRIMEAPE",
    "PSYDUCK",
    "PUPITAR",
    "QUAGSIRE",
    "QUILAVA",
    "QWILFISH",
    "RAICHU",
    "RAIKOU",
    "RAPIDASH",
    "RATICATE",
    "RATTATA",
    "REMORAID",
    "RHYDON",
    "RHYHORN",
    "SANDSHREW",
    "SANDSLASH",
    "SCIZOR",
    "SCYTHER",
    "SEADRA",
    "SEAKING",
    "SEEL",
    "SENTRET",
    "SHELLDER",
    "SHUCKLE",
    "SKARMORY",
    "SKIPLOOM",
    "SLOWBRO",
    "SLOWKING",
    "SLOWPOKE",
    "SLUGMA",
    "SMEARGLE",
    "SMOOCHUM",
    "SNEASEL",
    "SNORLAX",
    "SNUBBULL",
    "SPEAROW",
    "SPINARAK",
    "SQUIRTLE",
    "STANTLER",
    "STARMIE",
    "STARYU",
    "STEELIX",
    "SUDOWOODO",
    "SUICUNE",
    "SUNFLORA",
    "SUNKERN",
    "SWINUB",
    "TANGELA",
    "TAUROS",
    "TEDDIURSA",
    "TENTACOOL",
    "TENTACRUEL",
    "TOGEPI",
    "TOGETIC",
    "TOTODILE",
    "TYPHLOSION",
    "TYRANITAR",
    "TYROGUE",
    "UMBREON",
    "UNOWN",
    "URSARING",
    "VAPOREON",
    "VENOMOTH",
    "VENONAT",
    "VENUSAUR",
    "VICTREEBEL",
    "VILEPLUME",
    "VOLTORB",
    "VULPIX",
    "WARTORTLE",
    "WEEDLE",
    "WEEPINBELL",
    "WEEZING",
    "WIGGLYTUFF",
    "WOBBUFFET",
    "WOOPER",
    "XATU",
    "YANMA",
    "ZAPDOS",
    "ZUBAT",
];

// Species order from pokecrystal/data/pokemon/dex_order_new.asm.
const POKEDEX_NEW_ORDER: &[&str] = &[
    "CHIKORITA",
    "BAYLEEF",
    "MEGANIUM",
    "CYNDAQUIL",
    "QUILAVA",
    "TYPHLOSION",
    "TOTODILE",
    "CROCONAW",
    "FERALIGATR",
    "PIDGEY",
    "PIDGEOTTO",
    "PIDGEOT",
    "SPEAROW",
    "FEAROW",
    "HOOTHOOT",
    "NOCTOWL",
    "RATTATA",
    "RATICATE",
    "SENTRET",
    "FURRET",
    "PICHU",
    "PIKACHU",
    "RAICHU",
    "CATERPIE",
    "METAPOD",
    "BUTTERFREE",
    "WEEDLE",
    "KAKUNA",
    "BEEDRILL",
    "LEDYBA",
    "LEDIAN",
    "SPINARAK",
    "ARIADOS",
    "GEODUDE",
    "GRAVELER",
    "GOLEM",
    "ZUBAT",
    "GOLBAT",
    "CROBAT",
    "CLEFFA",
    "CLEFAIRY",
    "CLEFABLE",
    "IGGLYBUFF",
    "JIGGLYPUFF",
    "WIGGLYTUFF",
    "TOGEPI",
    "TOGETIC",
    "SANDSHREW",
    "SANDSLASH",
    "EKANS",
    "ARBOK",
    "DUNSPARCE",
    "MAREEP",
    "FLAAFFY",
    "AMPHAROS",
    "WOOPER",
    "QUAGSIRE",
    "GASTLY",
    "HAUNTER",
    "GENGAR",
    "UNOWN",
    "ONIX",
    "STEELIX",
    "BELLSPROUT",
    "WEEPINBELL",
    "VICTREEBEL",
    "HOPPIP",
    "SKIPLOOM",
    "JUMPLUFF",
    "PARAS",
    "PARASECT",
    "POLIWAG",
    "POLIWHIRL",
    "POLIWRATH",
    "POLITOED",
    "MAGIKARP",
    "GYARADOS",
    "GOLDEEN",
    "SEAKING",
    "SLOWPOKE",
    "SLOWBRO",
    "SLOWKING",
    "ODDISH",
    "GLOOM",
    "VILEPLUME",
    "BELLOSSOM",
    "DROWZEE",
    "HYPNO",
    "ABRA",
    "KADABRA",
    "ALAKAZAM",
    "DITTO",
    "PINECO",
    "FORRETRESS",
    "NIDORAN_F",
    "NIDORINA",
    "NIDOQUEEN",
    "NIDORAN_M",
    "NIDORINO",
    "NIDOKING",
    "YANMA",
    "SUNKERN",
    "SUNFLORA",
    "EXEGGCUTE",
    "EXEGGUTOR",
    "SUDOWOODO",
    "WOBBUFFET",
    "VENONAT",
    "VENOMOTH",
    "SCYTHER",
    "SCIZOR",
    "PINSIR",
    "HERACROSS",
    "KOFFING",
    "WEEZING",
    "GRIMER",
    "MUK",
    "MAGNEMITE",
    "MAGNETON",
    "VOLTORB",
    "ELECTRODE",
    "AIPOM",
    "SNUBBULL",
    "GRANBULL",
    "VULPIX",
    "NINETALES",
    "GROWLITHE",
    "ARCANINE",
    "STANTLER",
    "MARILL",
    "AZUMARILL",
    "DIGLETT",
    "DUGTRIO",
    "MANKEY",
    "PRIMEAPE",
    "MEOWTH",
    "PERSIAN",
    "PSYDUCK",
    "GOLDUCK",
    "MACHOP",
    "MACHOKE",
    "MACHAMP",
    "TYROGUE",
    "HITMONLEE",
    "HITMONCHAN",
    "HITMONTOP",
    "GIRAFARIG",
    "TAUROS",
    "MILTANK",
    "MAGBY",
    "MAGMAR",
    "SMOOCHUM",
    "JYNX",
    "ELEKID",
    "ELECTABUZZ",
    "MR__MIME",
    "SMEARGLE",
    "FARFETCH_D",
    "NATU",
    "XATU",
    "QWILFISH",
    "TENTACOOL",
    "TENTACRUEL",
    "KRABBY",
    "KINGLER",
    "SHUCKLE",
    "STARYU",
    "STARMIE",
    "SHELLDER",
    "CLOYSTER",
    "CORSOLA",
    "REMORAID",
    "OCTILLERY",
    "CHINCHOU",
    "LANTURN",
    "SEEL",
    "DEWGONG",
    "LICKITUNG",
    "TANGELA",
    "EEVEE",
    "VAPOREON",
    "JOLTEON",
    "FLAREON",
    "ESPEON",
    "UMBREON",
    "HORSEA",
    "SEADRA",
    "KINGDRA",
    "GLIGAR",
    "DELIBIRD",
    "SWINUB",
    "PILOSWINE",
    "TEDDIURSA",
    "URSARING",
    "PHANPY",
    "DONPHAN",
    "MANTINE",
    "SKARMORY",
    "DODUO",
    "DODRIO",
    "PONYTA",
    "RAPIDASH",
    "CUBONE",
    "MAROWAK",
    "KANGASKHAN",
    "RHYHORN",
    "RHYDON",
    "MURKROW",
    "HOUNDOUR",
    "HOUNDOOM",
    "SLUGMA",
    "MAGCARGO",
    "SNEASEL",
    "MISDREAVUS",
    "PORYGON",
    "PORYGON2",
    "CHANSEY",
    "BLISSEY",
    "LAPRAS",
    "OMANYTE",
    "OMASTAR",
    "KABUTO",
    "KABUTOPS",
    "AERODACTYL",
    "SNORLAX",
    "BULBASAUR",
    "IVYSAUR",
    "VENUSAUR",
    "CHARMANDER",
    "CHARMELEON",
    "CHARIZARD",
    "SQUIRTLE",
    "WARTORTLE",
    "BLASTOISE",
    "ARTICUNO",
    "ZAPDOS",
    "MOLTRES",
    "RAIKOU",
    "ENTEI",
    "SUICUNE",
    "DRATINI",
    "DRAGONAIR",
    "DRAGONITE",
    "LARVITAR",
    "PUPITAR",
    "TYRANITAR",
    "LUGIA",
    "HO_OH",
    "MEWTWO",
    "MEW",
    "CELEBI",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum VisiblePokedexMode {
    #[default]
    New,
    Old,
    Alphabetical,
    Caught,
}

impl VisiblePokedexMode {
    fn index(self) -> usize {
        match self {
            Self::New => 0,
            Self::Old => 1,
            Self::Alphabetical => 2,
            Self::Caught => 3,
        }
    }
}

#[derive(Clone, Debug, Default, Hash)]
struct VisiblePokedexControls {
    mode: VisiblePokedexMode,
    previous_entry: Option<usize>,
    option_cursor: Option<usize>,
    search_cursor: Option<usize>,
    search_types: [usize; 2],
    search_results: Option<Vec<usize>>,
    search_backup: Option<(usize, usize)>,
    search_not_found: bool,
    entry_action: usize,
    area_region: Option<bool>,
    regional_areas: Vec<regional_dex_areas::Area>,
    area_cursor: usize,
    area_frames: u8,
    area_show_player: bool,
    printer_open: bool,
    stats_open: bool,
    stats_matchups: bool,
    unown_cursor: Option<usize>,
    return_to_start: bool,
    search_animation: Option<(u16, Vec<usize>)>,
    not_found_frames: u16,
}

impl VisiblePokedexControls {
    fn close_stats(&mut self) -> bool {
        self.stats_matchups = false;
        std::mem::take(&mut self.stats_open)
    }
}

fn move_regional_area_cursor(controls: &mut VisiblePokedexControls, delta: isize) {
    controls.area_cursor = controls
        .area_cursor
        .saturating_add_signed(delta)
        .min(controls.regional_areas.len().saturating_sub(1));
}

fn visible_pokedex_number(
    snapshot: &RuntimeShellSnapshot,
    species: &crate::RuntimePokemonCatalogSnapshot,
) -> u16 {
    if minnesota_map_active(snapshot) {
        return species.minnesota_dex_number.unwrap_or(species.int_id);
    }
    species.int_id
}

fn regional_pokedex(snapshot: &RuntimeShellSnapshot) -> bool {
    minnesota_map_active(snapshot)
        && snapshot
            .pokemon
            .iter()
            .any(|p| p.minnesota_dex_number.is_some())
}

fn visible_pokedex_counts(snapshot: &RuntimeShellSnapshot) -> (usize, usize) {
    let progress = &snapshot.progression;
    if regional_pokedex(snapshot) {
        let regional = snapshot
            .pokemon
            .iter()
            .filter(|p| p.minnesota_dex_number.is_some());
        return regional.fold((0, 0), |(seen, owned), p| {
            (
                seen + usize::from(progress.pokedex_seen_species.contains(&p.species_id)),
                owned + usize::from(progress.pokedex_caught_species.contains(&p.species_id)),
            )
        });
    }
    (progress.pokedex_seen, progress.pokedex_owned)
}

fn visible_pokedex_order(snapshot: &RuntimeShellSnapshot, mode: VisiblePokedexMode) -> Vec<usize> {
    let mut order: Vec<usize> = (0..snapshot.pokemon.len()).collect();
    if regional_pokedex(snapshot) {
        // Only the full index reserves rows for undiscovered species.
        let progress = &snapshot.progression;
        order.retain(|&i| {
            let species = &snapshot.pokemon[i];
            species.minnesota_dex_number.is_some()
                && match mode {
                    VisiblePokedexMode::New | VisiblePokedexMode::Alphabetical => {
                        progress.pokedex_seen_species.contains(&species.species_id)
                    }
                    VisiblePokedexMode::Old => true,
                    VisiblePokedexMode::Caught => progress
                        .pokedex_caught_species
                        .contains(&species.species_id),
                }
        });
        if mode == VisiblePokedexMode::Alphabetical {
            order.sort_by_key(|&i| &snapshot.pokemon[i].species_id);
        } else {
            order.sort_by_key(|&i| snapshot.pokemon[i].minnesota_dex_number);
        }
        return order;
    }
    match mode {
        VisiblePokedexMode::New | VisiblePokedexMode::Caught => order.sort_by_key(|&i| {
            (
                POKEDEX_NEW_ORDER
                    .iter()
                    .position(|&id| id == snapshot.pokemon[i].species_id)
                    .unwrap_or(usize::MAX),
                snapshot.pokemon[i].int_id,
            )
        }),
        VisiblePokedexMode::Old => order.sort_by_key(|&i| snapshot.pokemon[i].int_id),
        VisiblePokedexMode::Alphabetical => {
            order.retain(|&i| {
                snapshot
                    .progression
                    .pokedex_seen_species
                    .contains(&snapshot.pokemon[i].species_id)
            });
            order.sort_by_key(|&i| {
                (
                    POKEDEX_ALPHA_ORDER
                        .iter()
                        .position(|&id| id == snapshot.pokemon[i].species_id)
                        .unwrap_or(usize::MAX),
                    snapshot.pokemon[i].species_id.clone(),
                )
            });
            return order;
        }
    }
    let end = order
        .iter()
        .rposition(|&i| {
            snapshot
                .progression
                .pokedex_seen_species
                .contains(&snapshot.pokemon[i].species_id)
        })
        .map_or(0, |i| i + 1);
    order.truncate(end);
    order
}

fn regional_pokedex_active(shell: &BevyRuntimeShell) -> bool {
    shell.shell.session().overworld().map.name.starts_with("Mn")
        && shell
            .shell
            .runtime()
            .data()
            .minnesota_dex_members()
            .next()
            .is_some()
}

fn pokedex_mode_labels(shell: &BevyRuntimeShell) -> &'static [&'static str] {
    const CLASSIC: &[&str] = &[
        "NEW #DEX MODE",
        "OLD #DEX MODE",
        "A to Z MODE",
        "UNOWN MODE",
    ];
    if regional_pokedex_active(shell) {
        return &["DISCOVERIES", "FULL INDEX", "A-Z", "CAUGHT"];
    }
    let flags = &shell.shell.session().state().flags.engine_flags;
    if flags.get("ENGINE_UNOWN_DEX") == Some(&true) {
        CLASSIC
    } else {
        &CLASSIC[..3]
    }
}

fn pokedex_option_entries(runtime_shell: &BevyRuntimeShell) -> Option<Vec<String>> {
    let cursor = runtime_shell.pokedex_controls.option_cursor?;
    Some(
        pokedex_mode_labels(runtime_shell)
            .iter()
            .enumerate()
            .map(|(i, label)| format!("{}{label}", if i == cursor { ">" } else { " " }))
            .collect(),
    )
}

fn regional_seen_only(snapshot: &RuntimeShellSnapshot, species_id: &str) -> bool {
    let progress = &snapshot.progression;
    regional_pokedex(snapshot)
        && progress.pokedex_seen_species.contains(species_id)
        && !progress.pokedex_caught_species.contains(species_id)
}

fn initial_pokedex_action(snapshot: &RuntimeShellSnapshot, species_id: &str) -> usize {
    // AREA is useful immediately. PAGE becomes the default after capture.
    usize::from(regional_seen_only(snapshot, species_id))
}

fn press_visible_pokedex_select(runtime_shell: &mut BevyRuntimeShell) -> Result<()> {
    if pokedex_input_delay_active(runtime_shell) {
        return Ok(());
    }
    if runtime_shell.pokedex_controls.unown_cursor.is_some()
        || runtime_shell.pokedex_detail_open
        || runtime_shell.pokedex_controls.search_cursor.is_some()
        || runtime_shell.pokedex_controls.search_results.is_some()
    {
        return Ok(());
    }
    runtime_shell.pokedex_controls.option_cursor =
        if runtime_shell.pokedex_controls.option_cursor.is_some() {
            None
        } else {
            Some(runtime_shell.pokedex_controls.mode.index())
        };
    record_visible_runtime_action(runtime_shell, "pokedex:options")?;
    Ok(())
}

const POKEDEX_SEARCH_TYPES: &[&str] = &[
    "----", "NORMAL", "FIRE", "WATER", "GRASS", "ELECTRIC", "ICE", "FIGHTING", "POISON", "GROUND",
    "FLYING", "PSYCHIC", "BUG", "ROCK", "GHOST", "DRAGON", "DARK", "STEEL", "FAIRY",
];

fn visible_pokedex_listing(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Vec<usize> {
    shell
        .pokedex_controls
        .search_results
        .clone()
        .unwrap_or_else(|| visible_pokedex_order(snapshot, shell.pokedex_controls.mode))
}

fn visible_pokedex_listing_height(shell: &BevyRuntimeShell) -> usize {
    if shell.pokedex_controls.search_results.is_some() || regional_pokedex_active(shell) {
        4
    } else {
        7
    }
}

// The cursor stores a catalog index. Scroll tracks a row in the active order,
// which can be much shorter than the catalog or empty before the first catch.
fn focus_visible_pokedex_listing(
    shell: &mut BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    preferred: Option<usize>,
) {
    let order = visible_pokedex_listing(snapshot, shell);
    let position = preferred
        .and_then(|index| order.iter().position(|&i| i == index))
        .unwrap_or(0);
    let regional = regional_pokedex(snapshot);
    if let Some(&index) = order.get(position) {
        shell.pokedex_cursor = index;
    } else if regional
        && snapshot
            .pokemon
            .get(shell.pokedex_cursor)
            .is_none_or(|species| species.minnesota_dex_number.is_none())
        && let Some((_, index)) = snapshot
            .pokemon
            .iter()
            .enumerate()
            .filter_map(|(index, species)| Some((species.minnesota_dex_number?, index)))
            .min()
    {
        shell.pokedex_cursor = index;
    }
    let height = visible_pokedex_listing_height(shell);
    let top = if regional {
        position.saturating_sub(height / 2)
    } else {
        position
    };
    shell.pokedex_scroll = top.min(order.len().saturating_sub(height));
}

fn press_visible_pokedex_start(shell: &mut BevyRuntimeShell) -> Result<()> {
    if pokedex_input_delay_active(shell) {
        return Ok(());
    }
    if shell.pokedex_controls.unown_cursor.is_some()
        || shell.pokedex_detail_open
        || shell.pokedex_controls.option_cursor.is_some()
        || shell.pokedex_controls.search_results.is_some()
    {
        return Ok(());
    }
    if shell.pokedex_controls.search_cursor.take().is_none() {
        shell.pokedex_controls.search_cursor = Some(0);
        if shell.pokedex_controls.search_types[0] == 0 || !regional_pokedex_active(shell) {
            shell.pokedex_controls.search_types = [1, 0];
        }
    }
    shell.pokedex_controls.search_not_found = false;
    record_visible_runtime_action(shell, "pokedex:search")
}

fn change_visible_pokedex_search_type(shell: &mut BevyRuntimeShell, delta: isize) {
    let Some(cursor) = shell.pokedex_controls.search_cursor else {
        return;
    };
    if cursor >= 2 {
        return;
    }
    let minimum = if cursor == 0 { 1 } else { 0 };
    let count = POKEDEX_SEARCH_TYPES.len() - minimum;
    let value = &mut shell.pokedex_controls.search_types[cursor];
    *value = ((*value as isize - minimum as isize + delta).rem_euclid(count as isize)) as usize
        + minimum;
    shell.pokedex_controls.search_not_found = false;
}

fn pokedex_search_entries(shell: &BevyRuntimeShell) -> Option<Vec<String>> {
    let cursor = shell.pokedex_controls.search_cursor?;
    let [first, second] = shell.pokedex_controls.search_types;
    let mut entries = [
        format!("TYPE1 {}", POKEDEX_SEARCH_TYPES[first]),
        format!("TYPE2 {}", POKEDEX_SEARCH_TYPES[second]),
        "BEGIN SEARCH!!".into(),
        "CANCEL".into(),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, s)| format!("{}{s}", if i == cursor { ">" } else { " " }))
    .collect::<Vec<_>>();
    if shell.pokedex_controls.search_not_found {
        entries.push("The specified type".into());
        entries.push("was not found.".into());
    }
    Some(entries)
}

fn regional_pokedex_matches(
    snapshot: &RuntimeShellSnapshot,
    mode: VisiblePokedexMode,
    types: [usize; 2],
) -> Vec<usize> {
    // Type search always covers all discoveries. Keep alphabetical ordering
    // when selected, otherwise list matches by regional number.
    let order = if mode == VisiblePokedexMode::Alphabetical {
        mode
    } else {
        VisiblePokedexMode::New
    };
    pokedex_matches(
        snapshot,
        order,
        types,
        &snapshot.progression.pokedex_seen_species,
    )
}

fn pokedex_matches(
    snapshot: &RuntimeShellSnapshot,
    mode: VisiblePokedexMode,
    types: [usize; 2],
    eligible: &BTreeSet<String>,
) -> Vec<usize> {
    let mut order = visible_pokedex_order(snapshot, mode);
    order.retain(|&i| {
        let species = &snapshot.pokemon[i];
        eligible.contains(&species.species_id)
            && types.iter().all(|&kind| {
                let name = match POKEDEX_SEARCH_TYPES[kind] {
                    "----" => return true,
                    "PSYCHIC" => "PSYCHIC_TYPE",
                    name => name,
                };
                species.type1 == name || species.type2 == name
            })
    });
    order
}

fn press_visible_pokedex_search_a(shell: &mut BevyRuntimeShell) -> Result<()> {
    match shell.pokedex_controls.search_cursor {
        Some(0 | 1) => change_visible_pokedex_search_type(shell, 1),
        Some(2) => {
            let snapshot = shell.shell.snapshot()?;
            let mode = shell.pokedex_controls.mode;
            let types = shell.pokedex_controls.search_types;
            if regional_pokedex(&snapshot) {
                let results = regional_pokedex_matches(&snapshot, mode, types);
                finish_visible_pokedex_search(shell, results);
                mark_runtime_presentation_dirty(shell);
            } else {
                let results = pokedex_matches(
                    &snapshot,
                    mode,
                    types,
                    &snapshot.progression.pokedex_caught_species,
                );
                shell.pokedex_controls.search_animation = Some((0, results));
            }
        }
        Some(3) => {
            shell.pokedex_controls.search_cursor = None;
            shell.pokedex_controls.search_not_found = false;
        }
        _ => {}
    }
    record_visible_runtime_action(shell, "pokedex:search:confirm")
}

fn finish_visible_pokedex_search(shell: &mut BevyRuntimeShell, results: Vec<usize>) {
    let controls = &mut shell.pokedex_controls;
    controls.search_not_found = results.is_empty();
    if let Some(&index) = results.first() {
        controls.search_backup = Some((shell.pokedex_cursor, shell.pokedex_scroll));
        shell.pokedex_cursor = index;
        shell.pokedex_scroll = 0;
        controls.search_results = Some(results);
        controls.search_cursor = None;
    } else {
        controls.search_cursor = Some(0);
    }
}

// Local grass habitats must appear in AREA alongside the map's fallback tables.
fn wild_encounters_include_species(
    encounters: &crate::core::world::encounters::WildEncounterData,
    species: &str,
) -> bool {
    encounters
        .grass
        .iter()
        .chain(&encounters.water)
        .chain(encounters.zones.iter().map(|zone| &zone.grass))
        .any(|table| {
            table
                .morning
                .iter()
                .chain(&table.day)
                .chain(&table.night)
                .any(|entry| entry.species == species)
        })
}

fn visible_pokedex_nests(
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    kanto: bool,
) -> Result<Vec<crate::core::models::PokegearLandmark>> {
    let species = &selected_pokedex_catalog_species(snapshot, shell.pokedex_cursor)?.species_id;
    let data = shell.shell.runtime().data();
    let mut maps = std::collections::BTreeSet::new();
    for (map, encounters) in &data.wild_encounters {
        if wild_encounters_include_species(encounters, species) {
            maps.insert(map.clone());
        }
    }
    if !kanto {
        // FindNest checks RoamMon1 and RoamMon2 only, as in Crystal.
        for mon in shell.shell.session().state().roaming_pokemon.iter().take(2) {
            if mon.species.as_ref() == Some(species) {
                if let Some(metadata) = data.runtime_map_metadata.values().find(|map| {
                    map.group_id == u16::from(mon.map_group)
                        && map.map_id == u16::from(mon.map_number)
                }) {
                    maps.insert(metadata.name.clone());
                }
            }
        }
    }
    let mut constants = std::collections::BTreeSet::new();
    for map in maps {
        let module = data
            .maps
            .get(&map)
            .with_context(|| format!("Pokedex nest map {map} is missing"))?;
        if let Some(location) = &module.attributes.location {
            constants.insert(location.clone());
        }
    }
    Ok(snapshot
        .presentation
        .pokegear_landmarks
        .landmarks
        .iter()
        .filter(|landmark| {
            landmark.region == if kanto { "KANTO" } else { "JOHTO" }
                && constants.contains(&landmark.constant)
        })
        .cloned()
        .collect())
}

const POKEDEX_UNOWN_WORDS: &[&str] = &[
    "ANGRY", "BEAR", "CHASE", "DIRECT", "ENGAGE", "FIND", "GIVE", "HELP", "INCREASE", "JOIN",
    "KEEP", "LAUGH", "MAKE", "NUZZLE", "OBSERVE", "PERFORM", "QUICKEN", "REASSURE", "SEARCH",
    "TELL", "UNDO", "VANISH", "WANT", "XXXXX", "YIELD", "ZOOM",
];

const POKEDEX_OLD_CURSOR: &[(i16, i16, u8, bool, bool)] = &[
    (63, 8, 0x30, false, false),
    (63, 0, 0x31, false, false),
    (71, 0, 0x32, false, false),
    (79, 0, 0x32, false, false),
    (87, 0, 0x32, false, false),
    (95, 0, 0x33, false, false),
    (118, 0, 0x33, true, false),
    (126, 0, 0x32, true, false),
    (134, 0, 0x32, true, false),
    (142, 0, 0x32, true, false),
    (150, 0, 0x31, true, false),
    (150, 8, 0x30, true, false),
    (63, 16, 0x30, false, true),
    (63, 24, 0x31, false, true),
    (71, 24, 0x32, false, true),
    (79, 24, 0x32, false, true),
    (87, 24, 0x32, false, true),
    (95, 24, 0x33, false, true),
    (118, 24, 0x33, true, true),
    (126, 24, 0x32, true, true),
    (134, 24, 0x32, true, true),
    (142, 24, 0x32, true, true),
    (150, 24, 0x31, true, true),
    (150, 16, 0x30, true, true),
];

const POKEDEX_OLD_TOP_CURSOR: &[(i16, i16, u8, bool, bool)] = &[
    (63, 8, 0x30, false, false),
    (63, 0, 0x34, false, false),
    (71, 0, 0x35, false, false),
    (79, 0, 0x35, false, false),
    (87, 0, 0x35, false, false),
    (95, 0, 0x36, false, false),
    (118, 0, 0x36, true, false),
    (126, 0, 0x35, true, false),
    (134, 0, 0x35, true, false),
    (142, 0, 0x35, true, false),
    (150, 0, 0x34, true, false),
    (150, 8, 0x30, true, false),
    (63, 16, 0x30, false, true),
    (63, 24, 0x31, false, true),
    (71, 24, 0x32, false, true),
    (79, 24, 0x32, false, true),
    (87, 24, 0x32, false, true),
    (95, 24, 0x33, false, true),
    (118, 24, 0x33, true, true),
    (126, 24, 0x32, true, true),
    (134, 24, 0x32, true, true),
    (142, 24, 0x32, true, true),
    (150, 24, 0x31, true, true),
    (150, 16, 0x30, true, true),
];

// Give the inset New/ABC listing two extra pixels of clearance on the right.
const POKEDEX_NEW_CURSOR: &[(i16, i16, u8, bool, bool)] = &[
    (63, 11, 0x30, false, false),
    (63, 3, 0x31, false, false),
    (71, 3, 0x32, false, false),
    (79, 3, 0x32, false, false),
    (87, 3, 0x33, false, false),
    (122, 3, 0x33, true, false),
    (130, 3, 0x32, true, false),
    (138, 3, 0x32, true, false),
    (146, 3, 0x31, true, false),
    (146, 11, 0x30, true, false),
    (63, 19, 0x30, false, true),
    (63, 27, 0x31, false, true),
    (71, 27, 0x32, false, true),
    (79, 27, 0x32, false, true),
    (87, 27, 0x33, false, true),
    (122, 27, 0x33, true, true),
    (130, 27, 0x32, true, true),
    (138, 27, 0x32, true, true),
    (146, 27, 0x31, true, true),
    (146, 19, 0x30, true, true),
];

const POKEDEX_RESULTS_CURSOR: &[(i16, i16, u8, bool, bool)] = &[
    (63, 11, 0x30, false, false),
    (63, 3, 0x31, false, false),
    (71, 3, 0x32, false, false),
    (79, 3, 0x32, false, false),
    (87, 3, 0x32, false, false),
    (95, 3, 0x33, false, false),
    (118, 3, 0x33, true, false),
    (126, 3, 0x32, true, false),
    (134, 3, 0x32, true, false),
    (142, 3, 0x32, true, false),
    (150, 3, 0x31, true, false),
    (150, 11, 0x30, true, false),
    (63, 19, 0x30, false, true),
    (63, 27, 0x31, false, true),
    (71, 27, 0x32, false, true),
    (79, 27, 0x32, false, true),
    (87, 27, 0x32, false, true),
    (95, 27, 0x33, false, true),
    (118, 27, 0x33, true, true),
    (126, 27, 0x32, true, true),
    (134, 27, 0x32, true, true),
    (142, 27, 0x32, true, true),
    (150, 27, 0x31, true, true),
    (150, 19, 0x30, true, true),
];

fn pokedex_input_delay_active(shell: &BevyRuntimeShell) -> bool {
    shell.pokedex_controls.search_animation.is_some()
        || shell.pokedex_controls.not_found_frames != 0
}

fn advance_visible_pokedex_search(shell: &mut BevyRuntimeShell, frames: u32) {
    if !shell.pokedex_menu_open {
        return;
    }
    if let Some((elapsed, results)) = shell.pokedex_controls.search_animation.take() {
        let elapsed = u32::from(elapsed) + frames;
        if elapsed >= 207 {
            finish_visible_pokedex_search(shell, results);
            if shell.pokedex_controls.search_not_found {
                shell.pokedex_controls.not_found_frames =
                    128u32.saturating_sub(elapsed - 207) as u16;
                shell.pokedex_controls.search_not_found =
                    shell.pokedex_controls.not_found_frames != 0;
            }
        } else {
            shell.pokedex_controls.search_animation = Some((elapsed as u16, results));
        }
        mark_runtime_presentation_dirty(shell);
    } else if shell.pokedex_controls.not_found_frames != 0 {
        shell.pokedex_controls.not_found_frames = shell
            .pokedex_controls
            .not_found_frames
            .saturating_sub(frames.min(u32::from(u16::MAX)) as u16);
        if shell.pokedex_controls.not_found_frames == 0 {
            shell.pokedex_controls.search_not_found = false;
            mark_runtime_presentation_dirty(shell);
        }
    }
}

const POKEDEX_SEARCH_LABELS: &[&str] = &[
    "  ----  ", " NORMAL ", "  FIRE  ", " WATER  ", " GRASS  ", "ELECTRIC", "  ICE   ", "FIGHTING",
    " POISON ", " GROUND ", " FLYING ", "PSYCHIC ", "  BUG   ", "  ROCK  ", " GHOST  ", " DRAGON ",
    "  DARK  ", " STEEL  ", " FAIRY  ",
];
