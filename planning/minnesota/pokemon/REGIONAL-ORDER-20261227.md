# Regional Dex numbering: encounter-led authoring pass

The prior 225-species sequence was structurally correct but no longer told the story of the region. The original early routes already offered Podlet (#59), Dewdant (#62), Midgebit (#113) and Clinklaw (#115). Route 1's cave contained Hushbat (#201) and Tactunnel (#211), and R2 contained Knotlet (#181). These are not late discoveries.

## Method and evidence

Review the actual 2603 native World Guide's `guide/v1/encounters` records, joined to each room's map view and chapter. Read the practical gates in `acquisition-v01/encounter-progression-v01/README.md` and the specific fossil and western-field acquisition records. Cave floors count as land; basic fishing, Surf, Headbutt, gifts and special encounters are not interchangeable. In particular, a listed Surf encounter in an opening map does not mean a player can capture it before Rochester. Surf becomes available from the Capitol-qualified St Paul handoff. The two Rochester fossil revivals are available after Care; Castorock is a separate Strength-gated discovery. Preserve nearby related families despite rare time-slot or one-off exceptions.

This follows the effective design distinction of Crystal's New Pokédex (whole evolution families clustered together, displayed ordering independent of species ID) and Emerald's regional early-route family grouping. It does not reproduce those games' ordering or enforce chronological encounter order for every individual species. Regional ecology and chapter access are stronger signals than the internal addition dates of the artwork.

| Actual family / early source | Previous | New |
| --- | ---: | ---: |
| Podlet, R1 day grass | 59 | 13 |
| Midgebit, R1 night grass | 113 | 26 |
| Hushbat, R1 cave and new night grass | 201 | 33 |
| Tactunnel, R1 cave | 211 | 36 |
| Clinklaw, R1 cave | 115 | 37 |
| Snugslug, new R1 early morning grass/cave | 187 | 41 |
| Knotlet, R2 prairie | 181 | 72 |
| Pendulop, new R2 prairie morning | 214 | 75 |
| Settkit, new R2 prairie day | 215 | 76 |
| Hissip, R3 river valley | 130 | 86 |
| Velvawn, R3 valley grass | 140 | 89 |
| Burrowbill, R3 ecology addition | 204 | 93 |
| Pucklet, Fair and new R4 grass | 165 | 137 |
| Kensigard, gated optional R16 | 104 | 178 |

Starter partners remain #001–009. Ordinary families progress from Driftless/seep/cave to Rochester fossils, prairie, river valley, Twin Cities/Fair, return waterways and pine/lakes, western excursions, northwoods, Iron Range, Superior coast, northern winter. Wrigglet through Vergloom remain #218–225, exactly as before. The ordinary archived families' relative order and the special-tail archive groups remain intact, and none take a live number.

The complete old/new mapping is in `regional-order-20261227-receipt.json`. No source identity, runtime species ID, evolution, catch slot, type, stat, asset path, save schema or quest flag is changed by this pass. Only the `MN_DEX_MEMBER_*` display-marker values are rewritten on the selected runtime, using the same canonical method the web export independently checks against its JSON family order. This keeps save ownership and party identity independent of numbering. Native targeted prior-checkpoint test must pass before release, along with the existing catalog parity checks; Python authoring checks already pass 8/8. No campaign replay.
