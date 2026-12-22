# fab-bones: the billet frame, superseded by `../fab-kit/`

> **DO NOT ORDER OR MAKE ANYTHING IN THIS FOLDER (2026-12-22).** vcad can export a wrong part without any message. Until its fix is merged
> and every file is exported again and measured, every part is do-not-make, whether or not it is named below.

> **`lymb-mini/` IS SUPERSEDED by the folded frame (Cam, 2026-12-22). DO NOT ORDER.** See `../build/MINI-BUILD.md`. Files kept for reference.

> **Every lymb and lymb-pro bone that holds an RS04 is wrong too (2026-12-22):** shoulder-bone, j4-body-knuckle, j4-out-knuckle.
>
> **RS04 joints (J1 to J4 on lymb and lymb max).** RobStride's manual (260713, p. 9) and STEP (RS04-20261030) show:
> - The rear 10 × M4 on Ø106 are real, but the back cover inside them is Ø94 and sticks out 13.2 mm behind that ring. Our design has it on the output side.
> - The output has 9 × M5 and 3 raised Ø6 pins, on a 30° grid. We drill 8 holes 45° apart and none for the pins.

> **DO NOT MAKE these at all: they bolt to motor holes that don't exist (2026-12-22).**
>
> | arm | part | fault |
> |---|---|---|
> | lymb, lymb-pro | shoulder-bone, j6-body-knuckle | RS02 held by its back |
> | lymb-mini (superseded) | shoulder-bone | RS02 held by its back |
> | lymb-mini (superseded) | j6-body-knuckle, wrist-l | EL05 back holes at 53/127/233/307°; RobStride draws them 90° apart, so two of the four miss |
>
> The RS02 has no M4 threads in its back. The "4 × M4 on Ø52" are the four small screws that hold its back cover on. The only body mount
> RobStride's manual gives is on the front: 9 × M3, 8 mm deep, on Ø73 (RS02 manual 260713, p. 7; same in its STEP, RS02-20261030).
> The motor is also 45.5 mm long, not the 41.5 used in the design. No real motor has been checked yet.

> **DO NOT EXPORT these with vcad main 510680c3 (2026-12-22).** They have no STEP, and a new one would be wrong or can't be trusted.
> - `lymb/j4-body-knuckle`: 30 open edges.
> - `lymb/j4-out-knuckle`, `lymb-pro/j4-out-knuckle`: 1 to 3 mm³ off near x 367, z 153, not fully explained.
> - `lymb-mini/j4-out-knuckle`, `lymb-mini/j6-body-knuckle`: **DO NOT MAKE, and don't use any STL or STEP already exported from them.** Wall surfaces are missing where the cross-holes go through the tube walls (z about 115 and 145), so the mesh has gaps around the holes. It was the same in all 8 of vcad's exports. vcad prints "returning face unsplit" and still writes the file.
> - `lymb-mini/elbow-bone`: the export didn't finish in 110 s, so it's unchecked.

> **SUSPECT, don't use any existing export (vcad, 2026-12-22): every part with two or more cross-holes through one thin round tube.** That alone can fill a hole or leave gaps around it.
> - All three sizes: `forearm-tube`, `j4-out-knuckle`, `j6-body-knuckle`.
> - `lymb` and `lymb-pro`: `upper-tube`, `j3-out-knuckle`, `j4-body-knuckle`.
> - Also `forearm-tube` in `../fab-kit/lymb` and `../fab-kit/lymb-mini`.

> **DO NOT MAKE these from their STEP: wrong geometry in export (2026-12-22).**
>
> | STEP | what's wrong |
> |---|---|
> | every `forearm-tube` and `upper-tube` (5 files) | plain tubes: none of the 4 × Ø4.5 cross-holes |
> | `lymb/j3-out-knuckle`, `lymb-pro/j3-out-knuckle` | the 2 cross-holes through the socket are missing |
> | `lymb-pro/shoulder-bone` | 4 of the 10 Ø4.5 holes in the J2 face plate are outlines with no walls |

- Apart from the motor-mount parts above, no design fault is known in the `.loon` files; the fault is in the STEP. The nubs and tool discs showed no dropped cuts. The other knuckles have no STEP.
- Nothing here is recorded as quoted, ordered or cut.
- **To clear a note:** wait for the vcad fix for that part (each has its own cause), re-export, then measure every hole and slot in the exported file against the design, not by eye. Matching volume or open edges isn't enough.
