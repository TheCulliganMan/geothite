# Northstar Cast

The eight Gym Leaders and the four members of the Elite Four each have
their own portrait and walking poses. Casey, Reed, Tavel and Professor
Tamarack complete the named cast. The other 35 designs cover regional
trainer roles, including two Minneapolis cyclists, the Team Lode crew and
the three ICE roles.

The 337 Minnesota trainer records share 50 battle portraits. Tamarack's
portrait appears in the opening. Her walking sprites appear at both the
Winona and Grand Marais stations. This edition adds no professor battle.

## Art sources

The [portraits](portraits) and [field poses](field) are the editable
game artwork. Each 56×56 portrait uses a separate palette. A dark outline
keeps the figures readable over light surfaces. Opaque whites preserve
details such as Torven's hard hat and Norek's storm collar. Each 16×16
field sprite has its own palette and six poses. Look for Sivren's
ponytail and red vest straps, Fern's orange wings and Tavel's trailing
headband as they turn.

The seven reference sheets below were made with the built-in image
generator. The portraits were fitted to the game grid, reduced to
individual palettes and refined pixel by pixel around faces, hands and
props. The field poses were drawn separately on the smaller grid. Only
the JSON artwork and the [earlier four-color banks](../northstar-v01/cast)
are needed to build the sprites.

| Reference sheet | Characters | Prompt |
| --- | --- | --- |
| [Gym Leaders](sheets/leaders.png) | Varel through Norek | [Text](sheets/leaders.txt) |
| [League and story cast](sheets/legends.png) | Fern, Flint, Veil, Halden, Casey, Tamarack, Reed and Tavel | [Text](sheets/legends.txt) |
| [Trail and water](sheets/trails.png) | Eight outdoor trainers | [Text](sheets/trails.txt) |
| [Town](sheets/town.png) | Eight town and school trainers | [Text](sheets/town.txt) |
| [Sport](sheets/sport.png) | Athletes, cyclists and the Guitarist | [Text](sheets/sport.txt) |
| [Events and Team Lode](sheets/show.png) | Fans, entertainers, the Officer and Team Lode | [Text](sheets/show.txt) |
| [ICE](sheets/ice.png) | Agent, Operative and Enforcer | [Text](sheets/ice.txt) |

## Local edition

[Build and check the pair of Cast archives](BUILD.md) from the standard
and hosted Gyms archives. The [launch guide](../../../../docs/game-content.md#northstar-cast)
covers the standard desktop pack. The client starts Minnesota in 3D and
keeps the classic view available with F3. Both views share trainer
identities and game state. The classic view and painted terminal use the
color sprites. The 3D view uses a matching character model when available.
During an opponent's introduction and results, a visible opponent without
a matching model keeps their portrait.
