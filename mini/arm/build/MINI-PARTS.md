# Lymb mini: parts for a left and a right arm, with prices

**DO NOT MAKE, DO NOT ORDER.** Rose's chest isn't final yet, and nothing gets ordered without Cam's OK. The hand and its arm half are skul's and aren't in this list.
Prices: **list** = seen on a shop's page earlier in 2026, may have changed. **guess** = my own figure, no quote, could be off by half.

This is the arm for 383 mm wide shoulders (2026-12-24). Strength, limits and what is still open: [SHEET.md](../study/layout/SHEET.md).

## Buy
| what | for both arms | each | sum | |
|---|---:|---:|---:|---|
| RS02 (J1, J2) | 4 | $175 | $700 | list, OpenELAB. $190 at Amazon |
| RS00 (J3, J4) | 4 | $152 | $304 | two are here, two to buy |
| EL05 (J7) | 2 | $82 | $82 | one is here. "EduLite 05" is the same motor: RobStride's EL05 manual has that name on its cover |
| bush 20/23, 10 long, cut to 7 (J2's far side) | 2 | $5 | $10 | guess |
| screws and pins, [below](#screws-pins-and-ties) | 1 lot | | $60 | guess |
| wire, plugs, ties, [below](#wire-and-plugs) | 1 lot | | $80 | guess. Laid out, not released |
| feeler gauge, 0.3 mm | 1 | | $10 | guess |
| Loctite 243 and degreaser | 1 | | $20 | guess |

## Have made
Files are in `arm/`, the left arm's shapes in `lymb_mini_left.loon`. **Right and left aren't interchangeable, mark them.** Prices at one piece each.

| part | file | material | per arm | weight | each, guess |
|---|---|---|---:|---:|---:|
| shoulder plate | `lymb_mini_shoulder.loon` | 7075-T651, 6.35 mm | 1 | 149 g | $40 |
| J1's stop block | `lymb_mini_shoulder.loon` | 42CrMo4, hardened and tempered, 700 MPa yield or better | 1 | 70 g | $180 |
| 2 | `lymb_mini_part2.loon` | 7075-T651 | 1 | 248 g | $520 |
| 3: front plate, rear plate, cup | `lymb_mini_part3.loon` | 7075-T651 | 1 + 1 + 1 | 72 + 100 + 44 g | $490 together |
| 4 | `lymb_mini_part4.loon` | 7075-T651 | 1 | 116 g | $250 |
| 5 | `lymb_mini_part5.loon` | 7075-T651 | 1 | 106 g | $250 |
| J4's stop ring, **do not make yet** | `lymb_mini_part5.loon` | 7075-T651 | 1, and 1 spare | 11 g | $80 |
| elbow pieces, same on both arms | `lymb_mini_part5.loon` | 3003-O, 4 mm sheet, **not 5** | 2, and 2 spare | 1.2 g | $15 a pair |
| J2's arcs, same on both arms | `lymb_mini_j2_arcs.loon` | 3003-O, 1/8 inch sheet (3.175) | 2, and 4 spare | 1.3 g | $8 |
| lid of J2's stop | `lymb_mini_j2_arcs.loon` | 7075-T651 | 1 | 4 g | $60 |
| J7's spacer, same on both arms | `lymb_mini_j7.loon` | 7075-T651, turned and slotted | 1 | 37 g | $60 |
| J2's bearing pin, same on both arms | `lymb_mini_j2_pin.loon` | 42CrMo4, hardened and tempered, 700 MPa yield or better, turned | 1 | 22 g | $40 |

Order text for the two soft sheets: [SHEET.md](../study/layout/SHEET.md#order-text-for-the-two-soft-sheets).

**Every 7075 plate and block needs its certificate:** T651, and at least 435 MPa yield and 510 breaking in the thickness that's bought. Thicker blocks are guaranteed less, so check part 2's block before ordering ([Gould Alloys' minimums](https://gouldalloys.com/resources/data-sheets/view/Aluminium-Alloy-QQ-A-25012-T651-Plate_221)).

## Print
Ordinary printer, PETG or ASA, 0.4 nozzle. Not in the sum.

| part | file | per arm | |
|---|---|---:|---|
| clip for the hand's wire on J7's front, same on both arms | `lymb_mini_j7.loon` | 1 | solid |
| saddle for the wire on the rim of part 5's disc, **left and right differ** | `lymb_mini_j7.loon` | 1 | 1.2 g, solid, standing on its flat end |
| shoulder cover, front and rear half | `lymb_mini_cover_shoulder.loon` | 2 | 29 + 30 g, standing on the seam, support inside under the round cap. Snap together, no screws. Go on before the upper arm cover |
| upper arm cover: outer shell and lid | `lymb_mini_cover_upper.loon` | 2 | 40 + 34 g, standing on the elbow end. Support only under the round top. Two screws at the back, two snaps |
| elbow cover: outer shell, lid and a small cap under J4's round end | `lymb_mini_cover_elbow.loon` | 3 | 32 + 10 + 5 g. One screw at the back, three snaps |
| forearm cover: outer shell and lid | `lymb_mini_cover_forearm.loon` | 2 | 48 + 32 g, standing on the wrist end, 175 tall. Support only under the round end. One screw at the back, three snaps |

**Covers: do not print yet,** the seams may still change. The left ones are mirror images, in `lymb_mini_left.loon`. The outside is the chosen look, `arm/lymb_mini.loon`.

## Sum
| both arms | |
|---|---:|
| motors | $1,086 |
| milled parts, plate, soft pieces | $3,560 |
| stop blocks and bearing pins | $440 |
| spares (four J2 arcs, a pair of elbow pieces, a ring per arm) | $250 |
| bush, screws, wire, gauge, threadlocker | $180 |
| **together** | **about $5,500** |

The milled parts are guesses, so $3,300 to 7,500 is possible. Without covers, hands, shipping and duty.

## Screws, pins and ties
<a id="screws-for-one-arm"></a>

All class 12.9 except the covers' screws. Quantities without spares, unless written there. **Too long is as bad as too short:** most of these holes are blind, or have a motor behind them. Measure each thread in a real motor first, before any screw is bought.

| where | screw | per arm | both arms |
|---|---|---:|---:|
| J1's motor to the shoulder plate | M3x12 countersunk | 9 | 18 |
| plate to rose's uprights | M4x20 countersunk, 12.9, flush, 2.9 N·m with Loctite 243, never used twice | 5 + 10 spare | 10 + 20 |
| stop block and plate to rose's uprights | **M4x25** countersunk, the same rules | 3 + 6 spare | 6 + 12 |
| stop block to plate | **M4x12** countersunk, the same rules | 1 + 2 spare | 2 + 4 |
| stop block to plate | 4 x 10 pin, **hardened,** ISO 8734, 58 HRC, not stainless | 2 | 4 |
| part 2 to J1's output | M4x20 cap head | 6 | 12 |
| part 2 to J1's output | 4 mm pin | 3 | 6 |
| part 2 to J2's output | M4x12 low head | 6 | 12 |
| J2's bearing pin to part 3's rear plate | its own M16x1, 10 mm hex key | 1 | 2 |
| J2's motor to part 3's front plate | M3x12 countersunk | 7 | 14 |
| J3's motor to the cup | M3x10 countersunk | 6 | 12 |
| plates to the cup's ring | M3x12 countersunk | 4 | 8 |
| plates to the cup's posts | M3x8 countersunk | 4 | 8 |
| plates to the cup | 3 m6 x 8 pin | 4 | 8 |
| lid of J2's stop | M3x8 countersunk | 4 | 8 |
| part 4 to J3's output | M3x18 low head | 6 | 12 |
| J4's motor to part 4 | M3x8 cap head | 4 | 8 |
| stop ring to J4 | M3x6 countersunk | 5 | 10 |
| stop ring to J4 | 3 mm pin | 2 | 4 |
| part 5 to J4's output | M3x12 low head | 6 | 12 |
| J7's motor to part 5 | M3x16 cap head | 4 | 8 |
| the hand and the spacer to J7's output | M4 cap head, **M4x45 cut to 41.4 +0/-0.2** | 6 | 12 |
| spacer to the hand | 4 x 8 pin, hardened, ISO 8734 | 3 | 6 |
| wire clip to J7's front | M3x6 countersunk | 2 | 4 |
| cover lids | M2.5x10 screws for plastic, pan head, head at most 5 across | 4 | 8, buy 25 |
| wires: saddle, clip, spacer, chest to J4 | cable tie, 2.5 wide | about 13 | 26, buy 100 |

**Hole depths,** from RobStride's 3D files, none measured on a motor:
- **RS02's M4 output holes are 6 mm deep** in the 3D file, the manual (p. 7) says at least 7.
- **J3's output, M3:** 5 mm of thread, 6 mm of hole.
- **J4 (RS00):** 4 mm at the back, 5 at the output, 5.5 in front.
- **J7's thread only starts 1.9 mm behind its back face,** the hole is 8 mm deep.
- **J7's output, M4:** 3.0 mm of thread, the hand's screws use 2.8. Measure the real depth on an EL05 before the screws are cut and before metal is ordered.

After any change to a drawing: export and compare again. What has to pass before a part is made: [measuring rule](../study/layout/SHEET.md#for-the-shop). Seven parts still need an exact STEP before anyone can order them, see the table below.

## Wire and plugs
Lengths are from the drawing plus room to work, the piece in the chest is a guess until rose's board is placed. For both arms, buy about half more for the mock-up.

| what | per arm | both arms |
|---|---|---:|
| 16 AWG silicone, 2.18 thick, red and black: chest to J4 | 2 x 1.6 m, and four 0.1 m branches to J2 and J3 | 7.2 m |
| 26 AWG silicone, 0.99 thick, two colors: the same way, CAN | 2 x 1.6 m, and four 0.1 m branches | 7.2 m |
| 20 AWG ETFE, 1.27 thick, 200 C (M22759/44-20): J4 to J7 to the hand | 2 x 0.30 m and 2 x 0.54 m | 3.4 m |
| 22 AWG ETFE, 1.09 thick (M22759/44-22 or /32-22): the same way, CAN | 2 x 0.30 m and 2 x 0.54 m | 3.4 m |
| plug XT30(2+2)-F: J2, J3, J4, J7 | 4 | 8 |
| J1's own plug and the plug at the board | on the chest's side | rose |
| crimp barrels: J2 and J3, power and CAN | 8, size not picked | 16 |
| 120 ohm resistor near J7, only if no motor has one inside | 1 | 2 |
| polyimide tape, heat-shrink with glue | | 1 roll, 1 set |

The way and every length: [SHEET.md](../study/layout/SHEET.md#wire-from-j4-to-the-hand). J4 and everything after it gets no power from the port until that's decided in writing.

## Is everything there?
Checked 2026-12-24. All 46 different pieces for both arms were exported fresh and compared with their drawings. Every file is closed. Part 5, forearm cover and saddle again on 2026-12-25 with the shorter forearm, 47 pieces now: the saddle has a left and a right one. "Off" is the deepest wrong spot of right and left together, in mm. An exact STEP is what a milling shop needs, and no STEP has been measured yet.

| part | drawn, right and left | off | exact STEP | in this list | still missing |
|---|---|---:|---|---|---|
| shoulder plate | yes | 0.002 | yes | yes | |
| J1's stop block | yes | 0.001 | no | yes | STEP |
| 2 | yes | 0.011 | no | yes | STEP |
| 3, front plate | yes | 0.001 | no | yes | STEP |
| 3, rear plate | yes | 0.001 | no, none at all | yes | STEP |
| 3, cup | yes | 0.003 | yes | yes | |
| 4 | yes | 0.001 | no | yes | STEP |
| 5 | yes | 0.012 | no | yes | STEP |
| J4's stop ring | yes | 0.083 | no | yes | STEP. Its channel may only be 0.05 off, so this file isn't good enough |
| elbow pieces, J2's arcs | yes, same on both arms | 0.001 | yes | yes | |
| lid of J2's stop | yes | 0.003 | yes | yes | |
| J2's bearing pin | yes, same on both arms | 0.001 | yes | yes | |
| J7's spacer | yes, same on both arms | 0.001 | yes | yes | |
| clip and saddle, printed | yes, clip same on both arms | 0.011 | not needed | yes | |
| covers, 9 pieces per arm, 260 g | yes | 0.027 | not needed | yes | |
| motors, bush, screws, pins | | | | yes, screws match the drawings | 4 RS02, 2 RS00 and 1 EL05 to buy |
| wires and plugs | the way is drawn | | | yes | crimp size, and the mock-up with real wire |
| assembly order | [MINI-ASSEMBLY.md](MINI-ASSEMBLY.md) | | | | most torques, they need real motors |
| hand and its arm half | skul's | | | no | their list |
