# rook full: arm metal

**Do not make. Not released.** Calculated only, nothing has been built or measured on a real motor.

![metal of the whole arm](arm.jpg)

Parts list with rough prices: [PARTS.md](PARTS.md). Loon is the source. Run with `VCAD_LOON_PATH` set to the repo root. `arm.loon` shows the whole arm with plain motors, `upper_arm.loon` the shoulder and upper arm alone. Covers aren't drawn yet.

| Part | File | Per arm | Made from | Weight, all |
| --- | --- | --- | --- | --- |
| Shoulder bracket | `shoulder_bracket.loon` | 1 | 5083 sheet 6 mm, 2 folds | 221 g |
| Side plate | `side_plate.loon` | 2 | 7075 sheet 4 mm, flat | 86 g |
| Elbow plates: leg, back | `elbow_leg.loon` | 1 each | 7075 sheet 6 and 4 mm, flat | 202 g |
| Upper end block | `small_parts.loon` | 1 | 7075, 8 mm, holes in the edge | 27 g |
| Lower end block | `small_parts.loon` | 1 | 7075, 24 mm, holes in the edge | 90 g |
| Motor ring | `small_parts.loon` | 1 | 7075, 8 mm, holes in the edge | 85 g |
| Spacers, 5 kinds | `small_parts.loon` | 6 | 7075 sheet, 3, 5 and 6 mm | 85 g |
| Bearing pin | `small_parts.loon` | 1 | 7075, turned | 24 g |
| Forearm angles a1 to a4 | `forearm.loon` | 1 each | 7075, milled | 205 g |

1.03 kg per arm without screws. The goal was at most 1.8 kg. Left and right use the same parts. Only the two elbow plates differ: same cut, countersunk from the other side.

**Why only one folded part.** Aluminum that folds well is soft. Folded side plates and a folded elbow part were drawn first and failed in the calculation (0.3, the goal is 1.5), because the folds sat right beside the motors. Flat 7075 plates screwed to the edges of solid blocks hold.

**Why five parts aren't sheet.** The pin is the round journal the arm turns on. The four angles each carry their load on one side only and start 1 mm beside a round motor, so there is no room for a fold radius or a screwed corner.

## Strength

Peak stress in the exported part against yield: 125 MPa for 5083, 480 for 7075. Goal 1.5, missed at one spot of the elbow box and only at full motor torque. Blocks touching a clamped face are left out, they show the clamp and not the part. Grid in brackets.

| Part | Load | Safety |
| --- | --- | --- |
| Shoulder bracket (1.5 mm) | second shoulder motor's full 60 N·m and the arm's weight | 2.5 |
| | 60 N·m round the first axis | 5.2 |
| | arm forward and level, 3 kg in the hand | 7.4 |
| Side plate (1 mm) | sideways, 51 N·m at the motor ring | 1.5 |
| | twist, 36 N·m | 3.6 |
| | forward, 51 N·m | 8.8 |
| Elbow box (1.25 mm) (1) | arm level to the side, 3 kg | 2.0 |
| | the same with the push reversed | 3.4 |
| | elbow motor's full 36 N·m | 5.2 |
| | 3 kg sideways at the hand, forearm turned 90 degrees | 2.3 |
| | upper-arm motor's full 36 N·m, twisting | **1.36, below the goal** |
| a1, elbow to forearm motor (0.9 mm) | lowest of 5: full motor torques and 3 kg from every side, two of them repeated after its hub went from 5 to 4 mm | 3.4 |
| a2, forearm motor to wrist (0.75 mm) | lowest of 3, 14 N·m each | 2.9 |
| a3, between the wrist motors (0.75 mm) | bending, twisting, sideways | 1.5, 1.5, 1.7 |
| | sideways (0.9 mm, before a small bevel was added) | 1.9 |
| a4, wrist to hand lock (0.75 mm) | lowest of 3, 14 N·m each | 1.7 |

The elbow motor hangs on one plate only, so a sideways load at the hand with the forearm turned 90 degrees twists that plate. It is in the table.

**(1) Plates held at their screws only,** not glued to the blocks: each screw presses plate and block together in a circle of 5.2 mm radius (M4) or 6 mm (M5). The first version had 1.0 and 0.8 at the front corner of a lower block that was only 8 mm tall. Now that block is 24 mm tall with four M5 per side, and the outer plate is 6 mm instead of 5. What is left: at the upper-arm motor's full torque two points beside the front screw reach 1.36. Everything else is at 1.7 or more there.

## Screws and threads

By hand, 12.9 screws, friction 0.15 between dry clean faces, thread strength of the softer side. Taken as given: motor outputs steel, motor housings 6061. The maker doesn't say, so measure or ask before anything is built.

| Joint | Threads | Holds the turning load |
| --- | --- | --- |
| Motor outputs, M4 or M3 plus 3 pins | 2.0 or more | friction 1.4 or more, pins alone 5.6 or more |
| Motor faces, 8 screws | 1.6 or more | friction 4.5 or more |
| Backs of the small motors, 4x M3, 3.5 mm deep | 1.5, tighten to at most 1.5 N·m | friction 2.3 |
| Pin flange | 1.7 | friction 4.6 |
| Hand lock, 6x M3 in a4 | 2.5 | friction 3.0 |
| Side plate to ring, 2x M5 | above 1.5 | arm level with 3 kg: friction 1.07. Full motor torque: slips, then the screws carry it, 3.6 |
| Elbow plates to the upper block, 2x M4 each | 3.8 | full twist: friction 0.75, slips, then the screws carry it, 4.6 |
| Elbow plates to the lower block, 4x M5 each | above 1.5 | full twist: friction 2.5 |

The bracket is soft, so its six M4 sit on hard washers 9 mm wide, and the screws in its front face get 3 N·m.

## Fit

Measured between the exported parts and plain motor shapes, points 1 mm apart, metal only. Standing still, nothing overlaps.

| Joint | Free range | Closest there |
| --- | --- | --- |
| Shoulder, sideways | 24 inward to 175 up | 1.0 mm |
| Upper arm turn | 150 each way | 1.5 mm |
| Elbow | 20 back to 130 bent | 1.1 mm |
| Wrist, first | 90 each way, touches at about 100 | 1.1 mm |
| Wrist, second | 80 each way, touches at about 90 | 1.1 mm |

The arm rests 7 degrees out. Against the body shapes of 2026-12-26 the straight arm swings 10 to 16 degrees inward, and the palm reaches about 17 cm past the middle with the elbow bent. Not checked again with the newest head and neck.

## Open

- **Elbow covers:** the shape is approved: a soft hollow in the front of the upper arm, so the elbow bends the full 120 degrees with 2 mm or more between the covers. It is in `../look`. The covers themselves aren't drawn yet.
- **Wires:** see [WIRES.md](WIRES.md). By the numbers they fit through every joint. Drawn from the shoulder to the elbow (`wires.loon`), nothing tried with real wire.
- **Wrist cover:** the approved forearm is closed down to the hand, so the wrist can't bend yet. Where the cover is cut isn't decided.
- The motor sizes come from the maker's drawings. Measure a real one first.
