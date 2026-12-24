# Lymb mini: parts for a left and a right arm, with prices

**DO NOT MAKE, DO NOT ORDER.** Rose's chest and the tool end (skul) aren't final yet, and nothing gets ordered without Cam's OK.
Prices: **list** = seen on a shop's page earlier in 2026, may have changed. **guess** = my own figure, no quote, could be off by half.

This is the arm for 383 mm wide shoulders (2026-12-24). Strength, limits and what is still open: [SHEET.md](../study/layout/SHEET.md).

## Buy
| what | for both arms | each | sum | |
|---|---:|---:|---:|---|
| RS02 (J1, J2) | 4 | $175 | $700 | list, OpenELAB. $190 at Amazon |
| RS00 (J3, J4) | 4 | $152 | $304 | two are here, two to buy |
| EL05 (J7) | 2 | $82 | $82 | one is here. "EduLite 05" is the same motor: RobStride's EL05 manual has that name on its cover |
| bush 20/23, 10 long, cut to 7 (J2's far side) | 2 | $5 | $10 | guess |
| screws and pins, below | 1 lot | | $40 | guess |
| wire and plugs | 1 lot | | $80 | guess. Laid out, not released: [SHEET.md](../study/layout/SHEET.md#cable-from-the-chest-to-the-hand) |
| feeler gauge, 0.3 mm | 1 | | $10 | guess |

## Have made
Files are in `arm/`, the left arm's shapes in `lymb_mini_left.loon`. **Right and left aren't interchangeable, mark them.** Prices at one piece each.

| part | file | material | per arm | weight | each, guess |
|---|---|---|---:|---:|---:|
| shoulder plate | `lymb_mini_shoulder.loon` | 7075-T651, 6.35 mm | 1 | 149 g | $40 |
| J1's stop block | `lymb_mini_shoulder.loon` | 42CrMo4, hardened and tempered, 700 MPa yield or better | 1 | 70 g | $180 |
| 2, **do not make yet,** needs the new part 3 | `lymb_mini_part2.loon` | 7075-T651 | 1 | 248 g | $520 |
| 3: front plate, rear plate, cup | `lymb_mini_part3.loon` | 7075-T651 | 1 + 1 + 1 | 73 + 104 + 44 g | $490 together |
| 4 | `lymb_mini_part4.loon` | 7075-T651 | 1 | 116 g | $250 |
| 5 | `lymb_mini_part5.loon` | 7075-T651 | 1 | 139 g | $250 |
| J4's stop ring, **do not make yet** | `lymb_mini_part5.loon` | 7075-T651 | 1, and 1 spare | 11 g | $80 |
| elbow pieces, same on both arms | `lymb_mini_part5.loon` | 3003-O, 4 mm sheet, **not 5** | 2, and 2 spare | 1.2 g | $15 a pair |
| J2's tab, same on both arms | `lymb_mini_j2_tab.loon` | 5083-O, 7 mm sheet | 1, and 2 spare | 14 g | $5 |
| J2's bearing pin, same on both arms | `lymb_mini_j2_pin.loon` | 42CrMo4, hardened and tempered, 700 MPa yield or better, turned | 1 | 22 g | $40 |

A new tab is also the gauge for the old one. Order text for the two soft sheets: [SHEET.md](../study/layout/SHEET.md#order-text-for-the-two-soft-sheets).

**Every 7075 plate and block needs its certificate:** T651, and at least 435 MPa yield and 510 breaking in the thickness that's bought. Thicker blocks are guaranteed less, so check part 2's block before ordering ([Gould Alloys' minimums](https://gouldalloys.com/resources/data-sheets/view/Aluminium-Alloy-QQ-A-25012-T651-Plate_221)).

## Print
**No print files yet.** The smooth closed covers are the chosen look, `arm/lymb_mini.loon`. Not in the sum.

## Sum
| both arms | |
|---|---:|
| motors | $1,086 |
| milled parts, plate, soft pieces | $3,300 |
| stop blocks and bearing pins | $440 |
| spares (two tabs, a pair of elbow pieces, a ring per arm) | $210 |
| bush, screws, wire, gauge | $140 |
| **together** | **about $5,200** |

The milled parts are guesses, so $3,200 to 7,300 is possible. Without covers, hands, shipping and duty.

## Screws, for one arm
All class 12.9. **Too long is as bad as too short:** most of these holes are blind, or have a motor behind them. Measure each thread in a real motor first, before any screw is bought.

| where | screw | how many |
|---|---|---:|
| J1's motor to the shoulder plate | M3x12 countersunk | 9 |
| plate to rose's uprights | M4x20 countersunk, 12.9, flush, 2.9 N·m with Loctite 243, never used twice | 5, and 10 spare |
| stop block and plate to rose's uprights | **M4x25** countersunk, the same rules | 3, and 6 spare |
| stop block to plate | **M4x12** countersunk, the same rules | 1, and 2 spare |
| stop block to plate | 4 x 10 pin, **hardened,** ISO 8734, 58 HRC, not stainless | 2 |
| part 2 to J1's output | M4x20 cap head | 6 |
| part 2 to J1's output | 4 mm pin | 3 |
| part 2 to J2's output | M4x12 low head | 6 |
| J2's bearing pin to part 3's rear plate | its own M16x1, 10 mm hex key | 1 |
| J2's motor to part 3's front plate | M3x12 countersunk | 7 |
| J3's motor to the cup | M3x10 countersunk | 6 |
| plates to the cup's ring | M3x12 countersunk | 4 |
| plates to the cup's posts | M3x8 countersunk | 4 |
| plates to the cup | 3 m6 x 8 pin | 4 |
| J2's tab | M4x10 countersunk | 2 |
| J2's tab | 4 m6 x 10 pin | 2 |
| part 4 to J3's output | M3x18 low head | 6 |
| J4's motor to part 4 | M3x8 cap head | 4 |
| stop ring to J4 | M3x6 countersunk | 5 |
| stop ring to J4 | 3 mm pin | 2 |
| part 5 to J4's output | M3x12 low head | 6 |
| J7's motor to part 5 | M3x16 cap head | 4 |

**Hole depths,** from RobStride's 3D files, none measured on a motor:
- **RS02's M4 output holes are 6 mm deep** in the 3D file, the manual (p. 7) says at least 7.
- **J3's output, M3:** 5 mm of thread, 6 mm of hole.
- **J4 (RS00):** 4 mm at the back, 5 at the output, 5.5 in front.
- **J7's thread only starts 1.9 mm behind its back face,** the hole is 8 mm deep.
- **The hand's M4x6 in the EL05** reach 2.4 of 3 mm. Accepted (coordinator, 2026-12-23) only if the real hole depth is measured on an EL05 before metal is ordered.

After any change to a drawing: export and compare again. What has to pass before a part is made: [measuring rule](../study/layout/SHEET.md#for-the-shop). Parts 2, 4 and 5, the stop block and J4's stop ring still need an exact STEP before anyone can order them.
