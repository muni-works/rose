# fab-kit: cut files for the kit frame

> **DO NOT MAKE the forearm tubes: wrong geometry in export (2026-12-22).**
> `lymb-mini/forearm-tube.step` and `lymb/forearm-tube.step` have none of their 4 × Ø4.5 cross-holes, and their
> tab slots are to be treated as wrong too (in vcad the second slot removes 1,737 mm³ instead of about 170).

> **DO NOT MAKE these laser parts from their STEP. Cut from the DXF.** All 73 DXFs here match the design (`.loon`), line by line.
>
> | arm | STEPs that are wrong |
> |---|---|
> | lymb-mini | foot, j3-out-flange, pedestal-side, tower-a (slots or window closed or partly closed); j2-web (hole outlines with no walls); j4-wall, j6-wall (one bolt hole double-walled, imports as filled); turret-disc (older revision than its `.loon` and DXF) |
> | lymb | foot, j3-out-flange, pedestal-side, tower-b (slots or window closed or partly closed); j2-face (4 hole outlines with no walls) |
> | lymb-max | foot, j3-out-flange, j5-out-flange, pedestal-side (slots or window closed or partly closed); j2-web (4 hole outlines with no walls); j6o-face (all 7 hole outlines with no walls) |

- The design (`.loon`, `parts.json`) is right; the STEP isn't. The other STEPs here showed no dropped cuts.
- Nothing here is recorded as quoted, ordered or cut.
- `lymb-mini/j6-face`, `j6-wall` and `j6o-face` are left over from the retired 6-DOF mini. They aren't in `parts.json`; don't cut them.
- **To clear a note:** wait for the vcad fix for that part (each has its own cause), re-export, then check the STEP point by point against the design. Matching volume or open edges isn't enough.
