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
| wire, plugs (XT30 2+2) | 1 lot | | $80 | guess |

## Have made
| file in `arm/fab-mini/` | material | right | left | each | sum, guess |
|---|---|---:|---:|---:|---:|
| `1-chest-plate`, `-left` (same cut, countersinks on the other face) | 6061-T6, 4 mm | 1 | 1 | 91 g | $90 |
| `1-stop-block`, `-left` | 42CrMo4, hardened and tempered, 700 MPa yield or better | 1 | 1 | 59 g | $180 |
| `2-turret`, `-left` | 6061-T6, milled | 1 | 1 | 314 g | $440 |
| `3-right` and `3-left` | 6061-T6, milled | 1 + 1 | 1 + 1 | 122 g | $280 |
| `4-upper` | 6061-T6, milled | 1 | 1 | 205 g | $220 |
| `5-forearm` | 6061-T6, milled | 1 | 1 | 173 g | $220 |
| `7-spacer` | 5052, 1.6 mm | 3 | 3 | 2 g | $30 |
| `8-spacer-j4` | 5052, 1.6 mm | 1 | 1 | 4 g | $10 |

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
**About $3,300 for both arms,** $2,700 to 4,100 likely. $1,480 of it is motors. Without shipping, duty and grippers.

## Screws, for one arm
| where | screw | how many |
|---|---|---:|
| J1's motor to the plate | M3×10 flat head | 9 |
| stop block and plate to rose's front upright | M4×16 | 3 |
| plate to rose's rear upright | M4×14 | 2 |
| stop block to plate | hardened pin 4 × 7, flush at the back | 2 |
| J1's output to part 2 | M4×20, **cut to 19** | 6 |
| J2's outputs to part 2 | M4×16, **cut to 15** | 12 |
| J2 to part 3 | M3×10 flat head | 18 |
| J3 to part 3 | M3×10 flat head | 6 |
| J3's output to part 4 | M4×20, **cut to 18** | 6 |
| J4 to part 4 | M3×10 flat head | 4 |
| J4's output to part 5 | M3×12 | 6 |
| J7 to part 5 | M3×14 | 4 |
| shells | M3×8, one M3×16 with washer at J7 | 8 + 1 |

The cut lengths keep the screws 1.5 mm off the bottom of the motors' threads. Measure one motor before cutting.

## Checked (2026-12-23)
Every file was exported and compared with its drawing, metal parts twice with different checks. That only shows whether file and drawing match.
- **Not released: `2-turret` (both arms) and `shell-3-forearm-a`.** Their export is still being checked.
- **All others match.** The shells were only compared with the coarser check, 0.5 mm grid.
- After any change to a drawing: export and compare again.
