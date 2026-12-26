# rook full: arm metal

**Do not make. Not released.** Calculated only, nothing has been built or measured on a real motor. Shoulder and upper arm are drawn, the forearm isn't.

![shoulder and upper arm](upper_arm.jpg)

Loon is the source. Run with `VCAD_LOON_PATH` set to the repo root. Look at everything together with `upper_arm.loon`.

| Part | File | Per arm | Made from | Weight, all |
| --- | --- | --- | --- | --- |
| Shoulder bracket | `shoulder_bracket.loon` | 1 | 5083 sheet 6 mm, 2 folds | 221 g |
| Side plate | `side_plate.loon` | 2 | 7075 sheet 4 mm, flat | 86 g |
| Elbow plates: leg, back | `elbow_leg.loon` | 1 each | 7075 sheet 4 mm, flat | 143 g |
| End block | `small_parts.loon` | 2 | 7075, 8 mm, holes in the edge | 86 g |
| Motor ring | `small_parts.loon` | 1 | 7075, 8 mm, holes in the edge | 86 g |
| Spacers, 4 kinds | `small_parts.loon` | 6 | 7075 sheet, 3, 5 and 6 mm | 83 g |
| Bearing pin | `small_parts.loon` | 1 | 7075, turned: the round journal can't be made from sheet | 24 g |

0.73 kg per arm without screws. Goal for the whole arm: at most 1.8 kg. Every part is the same left and right.

**Why only one folded part.** Aluminum that folds well is soft. Folded side plates and a folded elbow part were drawn first and tore in the calculation (0.3 of the goal's 1.5), because the folds sat right beside the motors. Flat plates in 7075, screwed to the edges of 8 mm blocks, hold.

## Strength

Peak stress in the exported part against yield: 125 MPa for 5083, 480 for 7075. Blocks of 1 to 1.5 mm, one grid each. Goal 1.5. Blocks touching a clamped face are left out, they show the clamp and not the part. **Not covered: screws, threads, bush and pins as separate parts, and wear.** Plates count as bonded to their blocks.

| Part | Load | Safety |
| --- | --- | --- |
| Shoulder bracket | second shoulder motor's full 60 N·m and the arm's weight | 2.5 |
| | 60 N·m round the first axis | 5.2 |
| | arm forward and level, 3 kg in the hand | 7.4 |
| Side plate | sideways, 51 N·m at the motor ring | 2.6 |
| | twist, 36 N·m | 5.6 |
| | forward, 51 N·m | 19 |
| Elbow box | arm level to the side, 3 kg | 2.7 |
| | the same with the push reversed | 4.4 |
| | elbow motor's full 36 N·m | 7.0 |
| | upper-arm motor's full 36 N·m, twisting | 1.8 |

## Fit

Measured between the exported parts and plain motor shapes, points 1 mm apart.

- Standing still, nothing overlaps. Turning parts keep 1 mm or more.
- Second shoulder joint: free from 24 degrees inward to 175 up, metal only.
- The bracket was drawn for 77.3 mm from the first motor's face to the shoulder's middle.
- With the arm 5 degrees out, against the body shapes of 2026-12-26: straight arm 10 to 16 degrees inward past straight down, palm about 17 cm past the middle with the elbow bent.

## Open

- **Wires past the first shoulder joint:** a loop between the chest plate and the seam. Only sketched in numbers.
- **Elbow covers:** with the outside shapes as drawn, forearm and upper arm touch at about 50 degrees of bend. The metal is planned for 120. The front of the upper arm needs a hollow above the elbow.
- The motor sizes come from the maker's drawings. Measure a real one first.
