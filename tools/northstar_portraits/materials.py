"""Match the artist's named objects to the native renderer's surface chart.

These are material assignments, independent of coat color. Leave unmarked
objects to the source gloss and the renderer's usual species finish.
"""

from .form import part_name


# Match whole labels to distinguish eyes from fishing line eyes.
FINISHES = {
    "Glass": {
        "Eye", "Eye ring", "Seed eye", "Starlit eye", "Iris", "Pupil", "Sclera",
        "Lustre", "Catchlight", "Point light", "Eye light", "Glacial gaze",
        "Compound eye", "Compound lens", "Lens", "White hot", "Furnace pupil",
        "Pearl", "Clear water", "Fresnel lens", "Diffuser", "Searchlight",
        "Firefly", "Angled eye", "Porcelain membrane", "Resin cradle",
    },
    "Horn": {
        "Claw", "Talon", "Fang", "Tooth", "Ivory fang", "Premolar", "Ivory",
        "Enamel", "Incisor", "Bill", "Lower bill", "Upper bill", "Beak", "Hoof",
        "Antler", "Horn", "Rake root", "Basalt nose", "Nose",
        "Carapace", "Scute", "Fluted shield", "Plastron", "Shell",
    },
    "Fur": {
        "Fur", "Shag", "Ruff", "Breast ruff", "Whisker spot",
        "Pinna", "Ear fluff", "Bobtail", "Cotton",
        "Knit", "Knit crown", "Folded band", "Woven field", "Indigo selvage",
        "North cross", "Mitten", "Pom pom", "Hem stitch",
        "Turnback", "Canvas pack", "Round top", "Rolled seam", "Load strap",
        "Snow cap", "Snow brow", "Windpack", "Steam", "Cloud", "Snow grip",
    },
    "Feather": {
        "Remex", "Flight", "Broken flight", "Primary", "Plume", "Pinion",
        "Feather", "Covert", "Coverts", "Wing cover", "Quill", "Tail fan",
        "Fledgling", "Loon", "Down", "Tail feather",
    },
    "Wax": {
        "Leaf", "Shield leaf", "Leaf glimmer", "Spreading leaf", "Leaf collar",
        "Calyx", "Overlapping calyx", "Fold below hood", "Bract", "Cone bract",
        "Sepal base", "Dorsal sepal", "Back sepal", "Arched orchid hood", "Wax",
        "Wax bead", "Wax cap", "Candle", "Drip pool", "Fruit", "Ballet petal",
        "Lip petal", "Lateral petal", "Bloom", "Sprout", "Bud", "Curd",
    },
    "Scale": {
        "Fin", "Pectoral fin", "Pectoral", "Dorsal", "Anal", "Caudal fork",
        "Operculum", "Gill", "Gill plate", "Rostrum and trunk", "Burbot",
        "Skink", "Pressure chamber", "Reservoir", "Bladder", "Wing case",
    },
    "Ore": {
        "Ore", "Ore core", "Agate", "Tumbled stone", "Shale", "Granite",
        "Basalt", "Salt shard", "Crystal", "Flint", "Obsidian", "Stone",
    },
    "Steel": {
        "Steel", "Steel scale", "Cold edge", "Brass buckle",
        "Snap", "Tail pin", "Finial", "Rivet", "Peened rivet",
        "Coupler", "Axle", "Bolt face", "Bell mouth", "Clapper", "Spindle",
        "Cutting edge", "Escutcheon",
        "Crescent", "Car", "Swept blade", "Split jaw", "Ankle cuff", "Ski",
        "Ferrule", "Cut edge", "Coiled blue steel", "Slat", "Smokestack",
    },
}

BY_PART = {part: finish for finish, parts in FINISHES.items() for part in parts}


def surface(species, label):
    """Choose the material of a whole artist object, including its numbered copies."""
    part, _, detail = part_name(label).partition("/")
    if species == "Kettlurk":
        return None  # Animated water has its own UV chart.
    if part == "Eye" and detail == "kohl":
        return "Fur"  # Keep the painted edge matte against the polished eye.
    if species in {"Wreckquiem", "Trollure", "Crappeller", "Jiglet"}:
        if part in {"Shackle", "Fluke", "Shank", "Link", "Hook", "Spinner", "Line eye"}:
            return "Steel"
    if species in {"Rakehorn", "Marshrack"} and part in {"Palm", "Tine"}:
        return "Horn"
    if species in {"Taconib", "Pelletank", "Taconarch"} and part in {"Scute", "Blade", "Claw"}:
        return "Steel"
    if species == "Voyagear" and part == "Paddle":
        return "Wax"  # Sealed wood beside the matte weave and grip.
    if species in {"Scraplow", "Plowzer"} and part in {"Cheek guard", "Boot", "Lapped steel"}:
        return "Steel"
    if species in {"Snowpip", "Squallfin", "Whitewhirl", "Loobit", "Yodeloon", "Reverloon"}:
        if part in {"Hood", "Breast", "Tail", "Mantle", "Shoulder", "Lift"}:
            return "Feather"
    return BY_PART.get(part)
