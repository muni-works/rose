# Neck look: four options for Cam (STUDY)

**Today's neck can't be built: the tilt motor is wider than the collar.** Three layouts work on paper. Nothing here is for fabrication, and no bracket is drawn yet. This is the pro neck only.

![Front view on top, side view below](neck_options.png)

| | 0 today | 1 open gap | 2 bellows | 3 wide collar |
|---|---|---|---|---|
| Tilt motor | RS00 in the collar | RS00 crosswise in the head | same as 1 | RS00 in the collar |
| Turn motor | RS00 in the head | EL05 in the collar | same as 1 | RS00 in the head |
| Collar | 76 mm across, 61 tall | today's shape, 29 mm shorter | 34 mm shorter, cover above | **84 mm across, 92 at the top**, 20 mm shorter |
| Torso opening | as today | as today | as today | has to grow to 84 mm |
| Clashes, tilt -20 to 45°, yaw ±57° | **in every pose** | none in 56 poses | none in 56 poses | none in 56 poses |
| Gap under the head, upright | 11 mm | 40 mm | covered | about 31 mm |
| **Closes on a finger when the head tilts down?** | not checked | **yes**, front closes to about 5.5 mm at 45° | no opening, but the front folds squeeze from about 43 mm to a few mm | **yes**, front closes to about 6 mm |
| Tilt torque to hold 45° down (2.1 kg head) | - | 0.6 N·m | 0.6 plus the bellows' own stiffness | 1.5 N·m |
| Same, body also leaning 45° forward | - | 1.2 N·m | 1.2 plus bellows | 2.4 N·m |
| RS00 can hold | 3.6 N·m | 3.6 | 3.6 | 3.6 |
| **skul says** | - | **yes**, with the collar lowered as drawn here | **yes to the space, not yet to the bellows** | **yes in principle**, as the fallback. Not swept by skul; rose has to agree to the opening |

**My pick: option 2.** It has no open pinch gap and needs the least torque. The bellows is only a shape so far. It has to sit on a ring that turns with the head, because the collar is fixed, and at 45° down it goes from about 21 mm at the front to 79 mm at the back (skul). Material, stiffness and wear aren't worked out.

## Fingers
The chin is about 61 mm from the tilt axis in options 1 and 2.
- The motor's full 14 N·m would press with about 230 N there.
- Limited to 4 N·m in firmware it is about 65 N. **A firmware limit alone isn't a safety function.**
- I haven't confirmed a pain limit for fingers. The one I remember, 140 N, is from ISO/TS 15066 and needs checking against the standard. It is for adult workers, not children.

## Turn motor (EL05, options 1 and 2)
It holds 1.1 N·m forever, 1.8 for 175 s and 3 for 13 s when stalled (RobStride manual).

| 2.1 kg head at 45° down | torque needed |
|---|---|
| body upright | almost none |
| body leaning 45° sideways | about 0.45 N·m |
| robot lying on its side | about 0.6 N·m |

- **Head weight and knocks must not go through the motor.** Its output threads are 3 mm deep and RobStride gives no bearing rating.
- **Plan:** a separate pair of thin bearings in a housing on the chuk plate carries a tube around the motor. The motor only turns the tube. A 6710 bearing (50 x 62 x 6) is listed by resellers at about 2.7 kN. I found no maker's datasheet.
- **Not drawn yet.** The bearings have to share the collar with the motor and the yaw cable, so this could still change the collar's size.

## What breaks first (idea, not drawn)
- **Shear pins at the post joint, about 15 N·m.** The chuk claws yield at about 33.
- **A tether** keeps the head from dropping. It holds before any cable goes tight.
- **48 V goes off first:** both SEAT lines run through a small contact at that joint. When it opens, nerv cuts the power within 5 ms, before the slack (30 mm or more) is used up.

## When STOP cuts the neck motors
Nothing holds the head up. It sinks to an end stop, and a finger could be in the gap. This needs a decision: accept it, or add a spring or friction to hold the head.

## What was checked
- 56 poses each, 1 mm grid: real motor bodies, `skul3_full_rose` head and collar, torso pocket, nogn, today's battery cells.
- 24 poses each for options 1 and 2 with a closed 72 x 66 x 26 mm battery pack above the motor.
- 8 poses each against skul's current pro shell (5dc71b9d): outer wall and opening only, without its bosses and mouth cup.
- skul swept its whole pro shell in tilt against the round collar: with the top at z 10 it cleared by only 0.5 mm at 45° down, so option 1's collar now stops at z 5, which leaves about 5.5 mm. The 56 poses for option 1 were run at z 10; lowering the collar only removes material, and I repeated 3 poses at 45°.
- **Proposed limits: tilt -20 to 45°, yaw ±57°.** Not final: brackets and stops aren't drawn.

**Not checked:** brackets, screws, motor plugs, the yaw cable, rose's chest shape, steps between poses.

**The mini needs a different neck.** Its battery sits where the tilt motor would go.

## Loads on the chuk (estimates)
The head has never been weighed. skul estimates 1.7 kg for the pro and asks for 2.1 to be used. The figures below still use 1.7 kg, 144 mm above the chuk face. With 2.1 kg at the same height, the sideways figure drops from 14 to about 11 g. Robot: 22 to 32 kg.

| case | load at the chuk | result |
|---|---|---|
| Lifting the robot by the head, 32 kg, doubled for a jerk | 630 N pull | **claws OK**: about 70 MPa, 6061 yields at 276 |
| Knock or whiplash | 2.4 N·m per g | claws yield at about 33 N·m, or **14 g sideways** |
| Robot topples and lands on its head, 6.3 m/s, 20 mm to stop | 1.7 kN from the head alone, about 10 kN with 10 kg of robot behind it | **not survivable**, so something has to break first |

The claws were checked in simple bending only. Leaf springs, motor screws and brackets aren't checked.

## Rerun
Set `VCAD` and `CLASH`, then `node neck_options.mjs sweep 1` (0 to 3) and `node neck_options.mjs picture`. A full sweep takes about 2.5 min.
