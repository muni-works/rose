# Lymb mini: parts for a left and a right arm, with prices

**DO NOT MAKE, DO NOT ORDER.** Rose's chest and the tool end (skul) aren't final yet, and nothing gets ordered without Cam's OK.
Prices: **list** = seen on a shop's page earlier in 2026, may have changed. **guess** = my own figure, no quote, could be off by half.

## Buy
| what | right + left | each | sum | |
|---|---:|---:|---:|---|
| RS02 (J1, 2 × J2, J3) | 8 | $175 | $1,400 | list, OpenELAB. $190 at Amazon |
| RS00 (J4) | 2 | $152 | $0 | two are here |
| EL05 (J7) | 2 | $82 | $82 | one is here. "EduLite 05" is the same motor: RobStride's EL05 manual has that name on its cover |
| screws and pins, below | 1 lot | | $40 | guess |
| wire (plus and minus Cooner AS999-16, bonding AS999-18, thin CAN pair), plugs (XT30 2+2) | 1 lot | | $80 | guess |

## Have made
**Out of date since 2026-12-23: `1-chest-plate`, `2-turret`, `3-right`, `3-left`, `4-upper` and `5-forearm`, for both arms,** and every STL or STEP made from them, also the ones that passed the check. In parts 1 and 2 the way for J1's cable changes ([why](../study/arm-range/README.md#cables-through-the-shoulder)), parts 3 to 5 get new shapes for the smooth shell. They get redrawn, exported and measured again after Cam has picked the shoulder's look. `1-stop-block` doesn't change.

| file in `arm/fab-mini/` | material | right | left | each | sum, guess |
|---|---|---:|---:|---:|---:|
| **OUT OF DATE** `1-chest-plate`, `-left` (same cut, countersinks on the other face) | 6061-T6, 4 mm | 1 | 1 | 91 g | $90 |
| `1-stop-block`, `-left` | 42CrMo4, hardened and tempered, 700 MPa yield or better | 1 | 1 | 59 g | $180 |
| **OUT OF DATE** `2-turret`, `-left` | 7075-T651, milled | 1 | 1 | 314 g | $520 |
| **OUT OF DATE** `3-right` and `3-left` | 7075-T651, milled | 1 + 1 | 1 + 1 | 122 g | $320 |
| **OUT OF DATE** `4-upper` | 7075-T651, milled | 1 | 1 | 205 g | $250 |
| **OUT OF DATE** `5-forearm` | 7075-T651, milled | 1 | 1 | 173 g | $250 |
| `7-spacer` | 5052, 1.6 mm | 3 | 3 | 2 g | $30 |
| `8-spacer-j4` | 5052, 1.6 mm | 1 | 1 | 4 g | $10 |

**Parts 2 to 5 are 7075-T651 (coordinator, 2026-12-23), and the plate's certificate has to come with them.** It must show T651 and at least this yield strength:
- **parts 3, 4 and 5: 435 MPa.** They fit in plate up to 50.8 mm, where the usual guaranteed minimum is 462.
- **part 2: 400 MPa.** It stands 82 mm tall in the block, and plate from 76.2 to 88.9 mm is only guaranteed to 400.

Minimums from [Gould Alloys' sheet](https://gouldalloys.com/resources/data-sheets/view/Aluminium-Alloy-QQ-A-25012-T651-Plate_221), read 2026-12-23. **The files don't have the new shapes of parts 2 to 5 yet** (J2's screw heads sunk 4 mm, parts 3 and 5 reshaped for the smooth shell, part 4 with 9 mm instead of 12), so the weights are the old ones.

## Print (PA12, 2 mm wall)

**Not the chosen look, do not print (2026-12-23).** The smooth closed shells in `arm/lymb_mini.loon` are the target. These four stay only for reference.
| file | right | left | each |
|---|---:|---:|---:|
| `shell-1-upper` | 1 | 1 | 35 g |
| `shell-2-elbow`, `-left` | 1 | 1 | 17 g |
| `shell-3-forearm-a`, `-left` | 1 | 1 | 42 g |
| `shell-4-forearm-b`, `-left` | 1 | 1 | 25 g |

About $200 from a print shop (guess), about $10 of material on our own printer.

## Sum
**About $3,500 for both arms,** $2,800 to 4,400 likely (7075 adds about $180, a guess). $1,480 of it is motors. Without shipping, duty and grippers.

## Screws, for one arm
| where | screw | how many |
|---|---|---:|
| J1's motor to the plate | M3×10 flat head | 9 |
| stop block and plate to rose's front upright | M4×16 | 3 |
| plate to rose's rear upright | M4×14 | 2 |
| stop block to plate | hardened pin 4 × 7, flush at the back | 2 |
| J1's output to part 2 | M4×20, **cut to 18** | 6 |
| J2's outputs to part 2 | M4×16, **cut to 14** | 12 |
| J2 to part 3 | M3×10 flat head | 18 |
| J3 to part 3 | M3×10 flat head | 6 |
| J3's output to part 4 | M4×20, **cut to 17** | 6 |
| J4 to part 4 | M3×10 flat head | 4 |
| J4's output to part 5 | M3×12 | 6 |
| J7 to part 5 | M3×16 | 4 |
| shells | M3×8, one M3×16 with washer at J7 | 8 + 1 |

**Screw depths, checked against RobStride's 3D files (2026-12-23).** The rule: hole depth minus 1.5 mm at an output, minus 1.0 at a front or back.
- **RS02's M4 output holes are 6 mm deep** in the 3D file; the manual (p. 7) says at least 7. The cut lengths reach 4.4 to 4.5 mm in and are right for 6. **To measure on the first RS02 that arrives, before any screw is cut:** the depth of these six holes, from the turning disc's face.
- **J7's thread only starts 1.9 mm behind its back face:** an M3×14 would hold on 3 mm of thread, the M3×16 holds on 5.
- **J4's screws are 0.6 mm too long for the rule** at both ends (3.65 of 4 mm at the back, 4.05 of 5 at the output). When parts 4 and 5 are redrawn, the metal under the heads goes from 6.35 to 7.0 mm; the screws stay as listed.
- **The coupling's M4×6 in the EL05** reach 2.4 of 3 mm, closer than the rule allows. Accepted (coordinator, 2026-12-23) only if the real hole depth is measured on an EL05 before metal is ordered.

## Checked (2026-12-23)
Every file was exported and compared with its drawing, metal parts twice with different checks. That only shows whether file and drawing match.
- **`2-turret`, both arms, redrawn without changing the shape:** its exported files now match the drawing (2026-12-23, within 0.05 mm). Has to be measured again after J2's screw heads are sunk.
- **All others match.** The shells were only compared with the coarser check, 0.5 mm grid.
- After any change to a drawing: export and compare again.
