# lymb tube skin: manufacturability audit (2026-12-18)

Scope: the tube skin as of rose a6b48d6 / 68e5e2e (round-3 finish), on the `kit` frame (38.1 mm tube links, knuckles),
both arms (`v10` = lymb, `lymb-mini`). All figures are modelled. Process rates are estimates, not quotes.

`skin_print.py` builds the frozen v10.6 / v10.7 skin (ring pucks, rounded-rect sleeves, y = 0 halves with clips over
holder plates). That skin doesn't match the tube design, so this audit comes before any port.

## Per part

| part | proposed material / process | split | fastening | wall | issue found |
|---|---|---|---|---|---|
| upper, upperd, fore, wrist sleeves | MJF PA12, dyed, vapour-smoothed | **open: A or B (see below)** | A: clips + magnets (existing). B: captured between drums, keyed on the knuckle | 0.9 | fore + upperd come within 0.0-0.35 mm of structure in visible spots (lymb fore x 360-456, upperd x 236-240; mini fore x 263-332); a 0.9 wall needs >= 1.2 |
| J3 roll seam | the sleeve ends either side | - | - | 0.9 | **groove 0.7 deep leaves 0.05 mm** over the structure (0.75 mm budget): not buildable as a groove cut into the wall |
| drums J2 / J4 / J6 (`puck-J*`) | J2: turned 6061 black anodised (heat path, V10.8). J4 / J6: PA12 barrel + 6061 caps (V10.8) | **at the cap-ring groove**: cap = dished disc inside the groove, barrel = edge round + land. The capring covers the parting gap, so no new visible line | caps to the motor's own screws (V10.8 spider) | 1.0-1.2 | J2 lymb face budget 1.5 mm at the land (dish clears: it is deepest where there's room). Fine for turned 6061, tight for print |
| cap rings | SLA or turned 6061 trim, dark or orange | - | bonded in the groove (VHB) | 0.3 | none; it doubles as the drum's parting-line cover |
| turret (collar + cup + neck) | MJF PA12 | needs checking: one piece only if it can drop over the tower before the J2 motor; else split at x = 0 (seam up the cup sides) | sits on the J1 output disc (the J1 seam face) | 1.2 | shell must be built from the level set (`level = wall`) - it has no loft for `shell()`; neck hugs the tower plates (structure at the surface) |
| dark inserts in the fork slots | SLA black or PA12 joint-black | - | bonded in 0.8 mm pockets | 0.8 | the pocket is 0.8 deep in a 1.2 wall: leaves 0.4 - make the insert 0.5 or thicken the floor locally inward |
| wrist lip round the nub | part of the wrist sleeve | - | - | 4.5-4.7 | 0.8 mm radial gap to the turning nub is tight for a printed part on an assembled axis: go to 1.2 |
| desk-puck (tulip foot) | MJF PA12 (or turned / spun aluminium later) | none | screws up into the pedestal plate | 1.2 | none found |
| ring-J7 accent | SLA muni orange | - | bonded flush | 1.2 | none (unchanged) |

## Print vs mould

Print (MJF PA12) for now. Every part has an undercut a simple two-plate mould can't pull: the cup saddle, the fork slot,
the cap groove, the J3 detail and the tulip's S-curve. At proto and early volumes MJF is the only sensible route, and the
moulding question can wait for a volume that pays for slides and side actions.

## Fixes to apply once the seam is chosen (they don't depend on it)

1. J3: replace the cut groove with a 0.5 x 45 deg chamfer on each sleeve end. That still reads as one V groove over the
   1.5 mm gap, and needs no wall behind it.
2. fore / upperd: raise their standoff where it's under 1.2 mm (a local `TUBE_M` bump, ~1 mm on the radius at most).
   Width costs no range, but the circle grows both ways, so J4 / J6 get re-measured.
3. Lip radial gap 0.8 -> 1.2 mm. Insert pockets 0.8 -> 0.5 mm deep.
4. Drums split at the cap-ring groove (geometry is already there: cap inside, barrel outside).
5. Tool end vs the chuk tool-changer (gryp session, rose claude/gryp-nub gen_chuk.py): the chuk ring (Ø64, r 32) turns
   with J7 and is now the arm's visible end. No clash with the lip (all of chuk sits at or below the J7 output face, axial gap
   >= 1.5 mm). But the mini's lip (r 30.5) leaves a visible step under the ring: grow it to r 32 so it's flush. The pro's
   lip (r 35.8) sits 3.8 mm proud of the ring: taper it or keep a deliberate step.

## The decision (Cam)

A: split halves at y = 0 - serviceable, existing pipeline, but a seam along the top and bottom of every link and through
the cup. B: one-piece sleeves slid on while the frame is built, captured between drums - no seams on the links (cobot look);
removal means opening a joint. Sheet: lymb-seam-options.png. Render preview: `LYMB_SEAM_PREVIEW=y0`.
