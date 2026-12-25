# Chest frame from flat plate

**DO NOT MAKE.** Calculated, nothing weighed or tested. Drawing: [`chest_sheet.loon`](chest_sheet.loon). It replaces the uprights, deck and neck plate of [`chest_mech.loon`](chest_mech.loon) once the points at the end are closed. Room for battery, board and cables, brake heat and the arm rules: [`CHEST.md`](CHEST.md).

## Parts
| Part | Made from | Grams | How |
|---|---|---:|---|
| Front upright | 7075-T6 plate, 8 mm | 458 | waterjet or routed, not laser. Eight M4 threads for the shoulder plates in its slanted edges, four per side |
| Rear upright | 7075-T6 plate, 10 mm | 705 | the same |
| Deck | 7075-T6 plate, 8 mm | 148 | flat, all holes from above |
| Four angles | 6061-T6 angle, 22 x 22 x 4, 41 long | 17 each | sawn and drilled |
| Hub | 7075-T6 bar | 162 | turned, then drilled and its two noses milled |
| Inner clamping ring | 7075, 2 mm | 10 | turned |
| Neck bracket | 5052-H32 sheet, 6 mm, inside radius 10 | 166 | cut, two folds, no hardening afterwards. The eight holes in its flanges get drilled after folding. The shop has to confirm the radius and use its own bend value for the flat length |

Together about 1.7 kg.

On the certificate: 7075 at least 435 MPa yield, 6061 at least 240, 5052 at least 160.

## Strength
Fine grid, 1 mm blocks. Each value is the average of the 40 mm3 with the most stress. Goal 1.5. **Corrected on 24 Dec 2026:** the older figures were the lowest stress within those 40 mm3, not their average, so the margins looked better than they are.


| Part | Highest stress | Margin to yielding | Coarse grid, for comparison |
|---|---:|---:|---:|
| Front upright | 165 MPa | 2.6 | 2.5 |
| Rear upright | 201 MPa | 2.2 | 2.0 |
| Deck | 47 MPa | 9.3 | 8.6 |
| Angles | 98 MPa | 2.4 | 2.6 |
| Hub, new shape | 79 MPa | 5.5 | 5.4 |
| Neck bracket | 80 MPa | 2.0 | 2.1 |

- **Left out of this table:** the rims of the screw spots. The model holds the parts together there as if glued, which gives false peaks. With them the uprights show 258 and 280 MPa, margins of 1.7 and 1.55.
- **The worst screw instead, on its own model** (M4 in the edge of an upright, contact that can open, 3 kN preload, 1.5 kN pull, 0.75 kN sideways, 0.5 mm blocks): 126 MPa at the thread, margin **3.5**, or 3.2 in the sharpest 1 mm3. Without preload 3.8. The plate itself adds at most 27 MPa along the edge there.
- **Tightening included:** the 1.5 kN above is only the load. With lymb's worst total of 3.8 kN per M4 (3.6 from tightening with slippery threads, 0.2 load), by hand: thread in the upright 49 MPa over 10 mm, five times below its limit; if a third sits on the first turn, 233 against 251 there. Screw 8.8: about 1.35 to yielding while it's being tightened, 1.4 after. Metal round the hole, the model's 126 MPa scaled up: about 160, margin 2.7. **At least 10 mm of thread must be engaged.** lymb's screws (12.9, countersunk) go in 13.65: M4x20 behind, M4x25 for three of the four in front; the fourth, an M4x20, goes in 10.65. Holes 16 deep with at least 14 of full thread. The tightening torque isn't decided yet.
- **Shoulder plate screws, settled with the arm side:** M4x20, in front three of the four M4x25, class 12.9, 2.9 N.m in two steps (1.5, then 2.9). By calculation 2.3 to 3.5 kN per screw, up to about 5.1 if oil is left on. At 5.1 the thread in the upright sees about 66 MPa over 10 mm, still well below its limit of 251, by hand.
  - Degrease and dry the threads and the outer faces under the plate. Nothing between the faces, **no paint or coating there**: the joint counts on friction 0.2 between bare dry metal. Thread lock 243 only in the thread and under the head.
  - No pins. New screws after every hard fall that hit J1's stop, after 300 hard stops, or when a paint mark has moved. Clean the thread each time.
  - If a thread wears out: an M4 wire insert would fit, with about 1.4 mm of metal left beside it. Not calculated.
- **With the power board's final window** (2 mm blocks, compared with the old window on the same grid): front upright the same within 1 %, rear upright 3 % more stress.
- **Load:** 199 N.m at one shoulder in every direction, plus 545 N sideways. The hoist's load on the neck bracket is in [`HANDLE.md`](HANDLE.md).
- **Screws, class 8.8, worst case:** hub and angles M4, at most 0.96 kN pull and 0.96 kN sideways each. Neck bracket M5, 1.0 kN pull, 1.5 kN sideways and 6.0 N.m of bending, about 2.5 times below its limit. Shoulder plates M4, up to 1.5 kN pull each, 16 mm of thread in the edge.

## Screws
- Angles: M4 through, nut on the inside. Two into each upright, two into the deck.
- Hub: eight M4 from above through the deck, 7 mm of thread in the hub. Hub to the waist motor: [`PELVIS.md`](PELVIS.md#waist-joint).
- Neck bracket: M5 through each upright, four in front and four behind, low round heads outside, nuts inside. The four behind also hold the [handle](HANDLE.md) and are 30 long.
- Shoulder plates: M4 into the uprights' edges. Tighten these before the cover goes on.

## Chest cover
**DO NOT PRINT, export being checked.** Drawing: [`chest_cover.loon`](chest_cover.loon). ASA, wall 2.0 (measured 1.8 to 2.8). The outside is the approved one, only the crease at z 92 is rounded, at most 0.33 mm flatter.

| Piece | Grams |
|---|---:|
| Front half | 166 |
| Rear half | 153 |
| Battery hatch, on the robot's left | 27 |
| Strip behind the handle | 5 |

- **Seam** at x 0. Five tongues on the front half snap into the rear half: three on the right side, one on top of each shoulder.
- **Screws:** four M3x10 from below into the lower edges of the uprights, at x 49 and -46, y 52 on both sides. Two M2.5x6 flat heads hold the hatch in front, in M2.5 brass inserts. Two hooks hold it behind.
- **Openings:** shoulders r 47.8 around the arm's own axis, 1.8 to the shoulder cover turning in it, at every angle. Hatch 90 x 131. Neck r 38.5.
- **Room:** at least 1.8 to the shoulder plates and 0.4 to the handle, which doesn't move against the cover.
- **Order:** arms, handle, then the strip on the rear upright's top edge. Rear half from behind over the handle, front half from the front, four screws, hatch.
- The four new threads sit below the uprights' lowest screw row. The uprights' strength wasn't calculated again with them.

## Neck bracket: folding
- **Drilled after folding, on the folded part:** the eight 5.5 holes in the flanges. In the drawing, `[neck-bracket true]` is the real part and `[neck-bracket false]` leaves these holes out, only for the flat pattern. `[neck-hole-list]` prints the list for the shop from the same numbers, so the list and the part can't differ.
- **Ask the shop:** is an inside radius of 10 fine for 6 mm 5052-H32, and does the curved slot stay in shape? It ends 4.5 mm from the front bend, and the six neck screw holes 12 to 25 mm from the bends. What does not stay in shape gets cut after folding too.
- Flat size 88 x 122.7 mm, folded back up by the export within 0.01 mm of the part. The length is a guess until the shop's own bend value is in; nothing gets cut before.

## Waist bearing, 70 x 86 x 8 crossed roller
- The inner ring sits on the hub: 70 f6 (69.951 to 69.970). The outer ring sits in the pelvis cage: bore 86 H7, seat face at z 65.6. Until 24 Dec 2026 it was drawn the other way round, and hub and cage overlapped. Both clamping rings are drawn, see [`PELVIS.md`](PELVIS.md#waist-joint).
- **Clamping doesn't squeeze the rollers:** each clamping ring lies solid on its own metal and leaves a set gap to the bearing ring. It holds the ring without setting its preload.
- **The fit waits for the real bearing's data sheet.** No order before that.

## What changed for the parts inside
- **Module for the head, 48 to 16.8 V** (the 12 to 95 V board skul picked): **keep 112 wide x 105 high x 38 deep free** behind the front upright, z 113 to 218, plugs and wires included. Its holder uses the four M3 holes at y 45, z 122 and 172, and gets drawn when a real board has been measured. The angles need the space below, nerv's capacitors the space above.
- **Seal for the wire slot:** `print-slot-seal`, soft TPU, about 3 g. Pushed in from below when the wires are through and skul's part is on, ends 0.3 mm under the bracket's top. Six holes for 22 gauge, two for the USB pair, each slit to the outside. Then neutral silicone on slits and wires, from below.
- Fuse bracket and the clamp for the board's USB cable: 6 mm lower.
- Brake resistors: 10 mm lower, at z 142 to 218 and 222 to 298.
- **Shoulder motors' plugs:** the upper windows reach down to z 266 beside the motors. At 272 the plug would have sat on the plate.
- **Power board: on 3 mm spacers, 6 mm across at most.** In front of it a part may be 15 mm tall at most. The tabs in the window's corners are only as big as its screws need.
- **Keep free behind the power board: no wire and no strap at x 36 to 56, y -27 to 30, z 220 to 252.** Three capacitors stand there, drawn and checked on nerv's board: C71 at 61.55 / 17.5, C72 at 32.5 / 22, C73 at 32 / 11 (mm from the board's left / top edge, middle of the part). 12.6 mm tall, 13.0 with tolerance. The nearest metal is the fuse bracket, 2.8 mm above C73, about 1.3 in the worst case. C73 may not sit higher than 11 mm below the board's top edge (its middle).
- All cut edges of the upper windows get rounded about 2 mm by hand, the shoulder wires run past them. It isn't in the drawing, so it goes into the order as a note.

**Exported files (STL) of all parts match the drawing**, checked 24 December 2026. A file for a shop needs its own check.

## Open
- **The neck bracket has no recess, and needs none:** the pad under the neck's part is dropped (agreed with skul, 2026-12-24). Both flat, never mixed with an older neck part that still has the pad.
- Fatigue, for everything here. Not calculated.
- Handle for the hoist: drawn, [`HANDLE.md`](HANDLE.md). **Nothing hangs from this frame until it has been made and tested with weights.**
- A real battery, module and board to check the room. **Measure the plugs on the board's front, wires plugged in, before the cover is drawn:** 15 mm of room, not confirmed for the battery plug (about 9 to 10 expected) and the Molex plugs (no drawing).
