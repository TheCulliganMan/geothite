# Early/mid-game storyboard audit (source held after late-story pass)

These scenes already satisfy the requested unavoidable Crystal-style beats, so
their gameplay programs are deliberately unchanged.

| Requirement | Native scene/receipt | Remaining presentation issue addressed |
| --- | --- | --- |
| Report to Tamarack in person, before first gym | Rochester Ivy report hands the player Route 1 east to Winona; `MnN2SouthStationEntry` requires Ivy and sets the real Debrief only through station dialogue. Varel's own guide checks it before badge 1. | Already clear. Keep mandatory return, no phone-in replacement. |
| Ice blocks path from Mankato, visible convoy heads to Minneapolis after gym | Torven walks toward player; both north-road coordinates x24/25,y1 trigger real pushback before Prairie. Existing departure on gym exit moves captain and crew, clears barrier, sends to Route 3/Rail Dispatch. Trailing grunt remains compulsory. | Road block now spoken by actual Ice guards, not a phantom Torven voice. Show threat to prairie fields and freight departure. |
| Meet someone on entry to Minneapolis, learn Ellis missing, ask for help | `MnN2SouthMetroEntry` intercepts real city seams; Jo walks toward player before dialogue. Jo's home scene shows shift papers, sets Search receipt, guard rejects entry until earned. | Explicitly missing after shift, missed supper, last call cut off. House directions align with actual Jo return tile; no claim that NPC physically escorts you when script places her at the house. |
| Kettlurk hideout not ambiguous | Actual released/restored/not-caught ranger approach at (30,31), wake at upper pool, actor is at (20,12); existing native path test proves player can stand (21,12), face Left and press A with no waterfall action. | Arrival, repeat ranger and wake clarify east bank -> upper pool -> east lip -> face west and press A, no Waterfall requirement for encounter. If it dives, leave for Cedar Approach and return. Capture remains optional and not a main-story requirement. |

All eight badges, gates, trigger coordinates, required battles and event IDs
are unchanged. No full playthrough.

Verification: new source-native compiler test checks the exact three Kettle
clue sequences and their action/retry words; existing real Kettle ranger test
adds the exact direction and button requirement. Existing two native Jo
arrival checkpoint tests now require the spoken missing-person sentence while
retaining all actor pose/receipt checks. Existing Mankato guard/convoy and
Tamarack checkpoint tests remain intact.
