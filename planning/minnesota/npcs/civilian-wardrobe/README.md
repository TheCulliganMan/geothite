# Full civilian wardrobe pass

This pass adds 184 original field-art designs across 78 civilian role
families. The existing field source remains in rotation. Repeated NPCs
are assigned a stable identity by actor/script key in the same shared
look selector used for game and Guide exports. Named story characters
remain stable and battle actors keep their matched portrait/field banks.
No actor positions, identities, scripts, encounters, or save flags change.

The exact walking renderer now supplies role-specific visual treatment:
white laboratory coats, clinician scrubs and clipboards, varied occupational
headwear, civic badges, elder canes, and child/adult silhouettes. Alternate
identity keys preserve the underlying occupational gesture and prop source.

On the previous candidate's authored Guide actor catalog, the projected
selector pass changes 822 human script-actor looks across 300 rooms,
with 174 alternate designs in use. Script appearance identities increase
from 155 to 323. The generic scientist is retained alongside six alternate
science roles; nurse, teacher, general residents and outdoor staff receive
the same systemic treatment, rather than localized palette substitutions.

Validation: standalone harness compiled from the exact native field renderer,
including the selector tests, verified 184 stable IDs and 1,104 distinct
directional frame buffers, transparency, silhouette continuity, planted
foot and swing-frame motion. Visual review stages use the same native
pixel renderer at 1x and nearest-neighbor 3x. Integration compilation
and candidate Guide export remain the release owner's responsibility.
