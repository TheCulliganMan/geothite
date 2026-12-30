# Shared optional artwork

This folder contains the runtime scenery, Kenney character rigs and NPC
texture paintings. Git LFS supplies the same inputs to every build.

Install Git LFS, then run from the repository root:

```sh
git lfs install --local
git lfs pull --include='assets/open-models/**'
export CRYSTAL_OPEN_MODEL_ROOT="$PWD/assets/open-models"
```

Native development clients and character reviews use that environment variable.
The standalone download built with `cargo desktop --release` embeds the artwork
from this checkout. It uses the same 512 × 512 paintings as the browser and
reads them on demand without requiring an external art directory. The browser
build `sh tools/new-bark-3d-web.sh` selects this directory automatically unless
an explicit `CRYSTAL_OPEN_MODEL_ROOT` overrides it. It validates and bundles
these assets into ignored build output using the existing Rust tools.

Game content packs, ROMs, saves, source download archives, generated bundles,
and review renders remain external and ignored. A compatible user-supplied
content pack is still required; this directory does not contain game content.

Outdoor trees use the shared Rust grove renderer. The retired imported tree
meshes and texture cards are no longer bundled or loaded.

## Provenance

- `interiors/`: converted Kenney Furniture Kit geometry (CC0), plus the original
  four-leg `domestic_table.mesh.json`. Its editable source is
  `art/johto/source/domestic-table.blend`; regenerate with
  `tools/build-domestic-table.py`.
- `people/kenney/`: adapted Kenney Animated Characters Protagonists and Retro
  rigs (version 1.1, CC0), retaining authored animation clips.
- `people/npc-textures/`: project-specific image-generated costume paintings.

Original publisher license notices are in `licenses/`. Conversion utilities
remain in `tools/`; original source packs are not included in this runtime set.
