# fab-kit: cut files for the kit frame

> **`lymb-mini/` IS SUPERSEDED. DO NOT ORDER ANY OF IT.** Cam chose the folded frame for the mini on 2026-12-22
> (`../lymb_mini_folded.loon`, `../build/MINI-BUILD.md`). The files are kept for reference. lymb and lymb-max keep the kit.

> **DO NOT MAKE these, from the DXF or anything else: they bolt to motor holes that don't exist (2026-12-22).**
>
> | arm | part | fault |
> |---|---|---|
> | lymb | j6-face | RS02 held by its back |
> | lymb-max | j5-back-flange | RS02 held by its back |
> | lymb-mini (superseded) | j2-web, j3-back-flange | RS02 held by its back |
> | lymb-mini (superseded) | j6-face, j7-back-flange | EL05 back holes at 53/127/233/307°; RobStride draws them 90° apart, so two of the four miss |
>
> The RS02 has no M4 threads in its back. The "4 × M4 on Ø52" are the four small screws that hold its back cover on. The only body mount
> RobStride's manual gives is on the front: 9 × M3, 8 mm deep, on Ø73 (RS02 manual 260713, p. 7; same in its STEP, RS02-20261030).
> The motor is also 45.5 mm long, not the 41.5 used in the design. No real motor has been checked yet.
> The parts that mate with these joints need a new design too, so don't order the rest of the lymb or lymb max wrist until that's done.

> **DO NOT MAKE the forearm tubes: wrong geometry in export (2026-12-22).**
> `lymb-mini/forearm-tube.step` and `lymb/forearm-tube.step` have none of their 4 × Ø4.5 cross-holes, and their
> tab slots are to be treated as wrong too (in vcad the second slot removes 1,737 mm³ instead of about 170).

> **DO NOT MAKE these laser parts from their STEP. Cut from the DXF.** All 73 DXFs here match the design (`.loon`), line by line, but that only helps where the design is right: see the two design-fault notes.
>
> | arm | STEPs that are wrong |
> |---|---|
> | lymb-mini | foot, j3-out-flange, pedestal-side, tower-a (slots or window closed or partly closed); j2-web (hole outlines with no walls); j4-wall, j6-wall (one bolt hole double-walled, imports as filled); turret-disc (older revision than its `.loon` and DXF; a fresh export is wrong too, with 91 mm³ of extra metal) |
> | lymb | foot, j3-out-flange, pedestal-side, tower-b (slots or window closed or partly closed); j2-face (4 hole outlines with no walls) |
> | lymb-max | foot, j3-out-flange, j5-out-flange, pedestal-side (slots or window closed or partly closed); j2-web (4 hole outlines with no walls); j6o-face (all 7 hole outlines with no walls) |
>
> vcad main on 2026-12-22 (510680c3) still gets some of these wrong with no warning, and writes some arcs as short straight lines. A clean re-export doesn't clear a note.

> **DO NOT MAKE these necks from the DXF either: the design itself is wrong.**
> - `lymb-mini/upper-neck`: the T-nut slot is 12 mm long in a 12 mm plate, so it cuts the end off as a loose piece.
> - `lymb-max/forearm-neck` and `lymb-max/wrist-neck`: the same slot leaves only 0.34 mm of metal at its end.

- Apart from the motor-mount parts and those necks, no design fault is known in the `.loon` files; the fault is in the STEP. The other STEPs here showed no dropped cuts.
- Nothing here is recorded as quoted, ordered or cut.
- `lymb-mini/j6-face`, `j6-wall` and `j6o-face` are left over from the retired 6-DOF mini. They aren't in `parts.json`; don't cut them.
- **To clear a note:** wait for the vcad fix for that part (each has its own cause), re-export, then check the STEP point by point against the design. Matching volume or open edges isn't enough.
