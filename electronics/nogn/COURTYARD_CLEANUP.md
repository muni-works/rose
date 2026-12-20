# Courtyard cleanup list (82 overlaps at 3da41bb, read-only analysis)

Source: board/drc_routed.rpt (courtyards_overlap). Nothing on the board was changed.

## Groups
- J701 (M.2 E-key, 60.7/9.5, back): 42 overlaps with 19 caps, 17 resistors, U20, U30, U704, U706, Y810.
- J31 (M.2 M-key, 20.5/9.5, back): 38 overlaps with 20 caps, D810, F1, J11, J30, L2, L811, L813, Q18, Q19, R21/24/25/31/120/140, U4, U6, U11, U13, U17, U18, U705.
- U1 vs H1/H2 (2): module vs mounting holes.
- Remaining: R25 and H2 related, J30 vs J31.

## Cause
place.py already models J31/J701 as a socket body (-13..13 x -9..6.45) plus a LOWZONE under the card (6.45..32) where only low parts are allowed. The footprint courtyard is the full socket + card outline, so every low part under the card reports as an overlap even though the placer intends it.

## Proposed fix (one change, not 80)
1. In the J31/J701 footprints, split the courtyard: F/B.CrtYd on the socket body only (26 x 15.45), card envelope on a Fab/User layer. This clears most of the 80 J31/J701 hits, leaving only parts truly inside the socket body.
2. Re-run DRC; the remainder are real and get per-part nudges (candidates: C20-C27 and L811/L813 near J31, U17/U18/Q18/Q19 which are taller than the 4.2 mm socket allows under the card, so verify height).
3. U1 vs H1/H2: check the module keepout vs the hole annulus in the P3768 footprint; waive if the NVIDIA drawing allows it, otherwise move the holes or use a smaller courtyard.
4. Taller parts under the card (inductors, F1, D810, J11, J30) need a height check, not a waiver.

## Other DRC items
- 3 keepout hits near (42.4, 1.6): GND tracks and C55.2. Needs a nudge of C55 or a track reroute.
- Dangling SIOA_P track at (69.1, 29.5): delete the stub.

Open question for Cam: ok to change the courtyard definition in the two M.2 footprints (they are vcad/nxhat-owned), or prefer per-rule waivers in the KiCad DRC rules?

## Status
Courtyard change applied in `lib/nxhat.pretty/M2_M_Key_2230` and `M2_E_Key_2230`: courtyard is now the socket body (`-13..13 x -9..6.45`) plus the standoff (`-2.75..2.75 x 27.25..32.75`, 0.25 mm margin around the 5x5 mm pad so J701 clears U850); the card envelope stays on `F.Fab`.
Updated `J31`, `J701`, and `U850` (and synced `R807`/`R808` values) in `board/nogn_routed.kicad_pcb` and `board/nogn_hand.kicad_pcb`.
Exact multi-polygon courtyard check shows J31 (`38 -> 0`) and J701 (`42 -> 0`) overlaps cleared, leaving only U1 vs H1/H2 (2).
Note: `vcad` DRC (`courtyard_bounds`) collapses multi-shape courtyards into a single AABB and ignores `fp_line`s in current HEAD (`101 -> 30` in HEAD `drc_json`; `147 -> 147` in the older CLI binary).
Swapping U850 onto the already-routed board exposed 6 copper DRC errors under/at U850; all 6 are now fixed in `board/nogn_routed.kicad_pcb` and `board/nogn_hand.kicad_pcb` (dropped redundant blind GND via `(66.375, 47.5)` + stubs, rerouted `T1_INT` around the 3x3 thermal vias on `In5.Cu` via `y = 45.0`, nudged `RG_RXD3` and `RG_TXC_S` B.Cu pad exits). `vcad` DRC is back to 0 shorts, 0 clearance, 0 hole-to-hole, 0 unstitched pads, 18 unconnected nets (unchanged).
