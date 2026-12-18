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

## The decision (Cam): B, field-serviceable -> B' below

A: split halves at y = 0 - serviceable, existing pipeline, but a seam along the top and bottom of every link and through
the cup. B: one-piece sleeves slid on while the frame is built, captured between drums - no seams on the links (cobot look);
removal means opening a joint. Sheet: lymb-seam-options.png. Render preview: `LYMB_SEAM_PREVIEW=y0`.

## Field removal for B (2026-12-18, Cam: "B, if we can easily take it apart in field somehow")

Measured on both arms (kit frame, modelled). What holds each sleeve in, and what sits under it:

| sleeve | captured by | under it | narrowest bore vs widest frame part it would pass over |
|---|---|---|---|
| upper (J2 -> J3) | J2 drum, upperd sleeve | J3 motor (RS02 dia 78), J3 back flange (r 41) | bore ~46 vs J2 face plate +-62 (lymb) / web +-41 (mini) |
| upperd (J3 -> J4) | upper sleeve, J4 drum | J3 output flange + its 6 bolts, the tube's 2 x M4 cross-bolts at each end | bore ~38-46 vs J4 face plate +-62 (lymb) / +-30 (mini) |
| fore (J4 -> J6) | J4 drum, J6 drum | the forearm tube's 2 x 2 M4 cross-bolts | bore ~34-46 vs J4 output face plate +-62 (lymb) / +-30 (mini) |
| wrist (J6 -> tool) | J6 drum, nub / tool | J7 (RS00 / EL05), J7 flange r 30 | bore ~44 vs J6 output plate +-41 (lymb): 1-3 mm |
| turret | J1 seam, J2 drum in its cup | J2 tower | double-curved: lifts off only once the upper arm is off |

**What this shows: B as drawn (closed rings) doesn't come apart in the field.** Every bolt that opens the upper arm or forearm (the J3 output, the
tubes' cross-bolts) sits under a sleeve that is captured at both ends. The knuckle face plates at the drums are wider than
the sleeve bores, so no sleeve slides off over them. Even the build order doesn't work: a sleeve is longer than its tube (fore 116 vs 83 mm,
upperd 98 vs 76), so it can't be slid aside to reach the cross-bolts. It would have to go on before the face plates are
joined to their walls, and come off only by a full teardown. The only closed ring that comes off is the wrist: J6 caps off, the
J6 output plate's 6 bolts out, unplug J7, then the wrist slides off backwards with 1-3 mm to spare.

**Proposal: B' - one-piece sleeves with one hidden slit.** Each link sleeve stays one print, one part, but is split
along a single line on its inner face: the side toward the base / torso (arm -z), the least seen. It springs open
like a C and comes off sideways over the frame, with nothing unbolted and nothing unplugged.
- Opening it far enough to pass the widest part inside (the J3 flange, about 85 mm) bends a 1.2 mm PA12 wall about 0.3 % - well inside
  PA12's elastic range, so it can be done again and again. To check on a print: the ends flare into the drums, and those double-curved
  roots are stiffer than the barrel.
- Closed by a 2 mm lap (tongue in groove) along the slit and 3-4 dia 6 x 2 magnets, so no tools are needed. The sleeve's own spring
  holds it shut; the drums still hold it axially, and it's keyed on the knuckle.
- Field steps, per link sleeve: pull the lap open from one end, peel the sleeve off sideways, and refit in the reverse order. About 1 min, no tools.
- The only new visible line is one per link, on the inner face. The top and the outside stay seamless. Rendered (`LYMB_SEAM_PREVIEW=slit`,
  sheet lymb-b-slit.png): from the side it's hidden. In the ready 3/4 view there's a short faint line low on the upper arm, and from the front with the arm
  raised a hairline runs up the upper arm's inner face.
- It also fixes the build: the sleeves go on last, after the frame is bolted and wired.

Wrist: it could stay a closed ring (the J6 route above), but give it the slit too, so it's one rule for every sleeve.
Turret: double-curved, so a slit won't open it. It comes off with the upper arm: J2 caps off, J2 output(s) unbolted from
the tower (lymb RS04: 8 bolts; mini twin RS02: 2 x 6), bus unplugged at J2, arm lifted off, then the turret lifted off. That's a
depot job (~20 min), and the turret only covers the J1 / J2 tower.
Drums: the caps come off by their screws, which gives access to the motors and connectors without touching a sleeve.

## Applied (2026-12-18, after Cam chose B')
- **B' slit:** on by default (`LYMB_ID_SLIT`). One 0.5 mm line, 1 mm deep, on each link sleeve's inner face (y = 0, arm -z).
  Its depth is the shell's wall: the solid stands in for the wall, so the structure stays covered.
- **Fix 1 (J3):** the 0.7 mm groove is gone. Each sleeve end has a 0.5 x 45 chamfer instead, so the line reads as one V over the 1.5 mm gap.
- **Fix 2 (forearm / upperd standoff) wasn't needed: I mismeasured it.** The 0.0-0.35 mm readings were the knuckle walls standing at the
  sleeve's open end, by the drum seam (lymb j4o-wall x 364, j6-wall x 452, j4-wall x 236; mini the same). That's the end opening,
  not the wall. Measured radially against the loft, every point outside the drums already clears >= 1.2 mm: a
  station-raising pass found nothing to raise, so I removed it. The turret readings are the same thing at the J1 seam.
- **Fix 3:** the lip now clears everything that turns by 1.2 mm (`LYMB_ID_LIP_GAP`, was 0.8). The fork-insert pockets are 0.5 mm deep (`LYMB_ID_INS_T`, was 0.8).
- **Fix 4 (drum split at the cap-ring groove):** no geometry change; the cap sits inside the groove and the barrel outside it.
- **Fix 5 (chuk ring):** where the wrist's end is smaller than the chuk ring (r 32), the lip ramps out over 3x the step to meet it flush
  (`LYMB_ID_LIP_R`). That's the mini, from 30.5. The lymb and max lip (r 35.8) keeps its 3.8 mm step above the ring, as a deliberate shoulder.
- **J2 saddle carve:** it only runs where the cup really reaches the sleeve. That's the mini, swept to +17; on the lymb it would cut ~0 and leave
  slivers, so it's skipped there. Each arm sweeps to its own J2 top: the RS02 shoulder (mini) to +15, the rest to +10.
