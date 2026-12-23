# Does the mini walk?

**In simulation, yes, slowly.** Nothing here has been built or measured. The walking program is a hand-made one for this check, not the one the robot will use.

Run: `npm i`, then `node --experimental-strip-types cases.ts walk 5`. Groups: stand, walk, push, push2, floor, body, vary, waist. The gait is in `gait.json`.

**The setup:** 26.8 kg, RS06 at hip and knee, 10 ms between commands, readings 10 ms old with noise, all motors together held to 28 A from the pack (counted at 44 V). Push: a shove at the chest within a tenth of a second, 8 N.s changes the whole robot's speed by 0.3 m/s. It comes at ten different points of the step.

## Does it stay up?
| Case | Runs that stayed up |
|---|---:|
| On the spot, 0.3 / 0.5 / 0.7 m/s asked for. Real speed 0.20 / 0.29 / 0.36 | 20 of 20 |
| Backward, sideways, in a curve | 15 of 15 |
| Weight, motor strength, friction, delay and noise varied together, 0.3 and 0.5 m/s | 40 of 40 |
| Same, plus 10 mm bumps | 19 of 20 |
| 15 mm bumps | **2 of 5** |
| 5 degrees up or down, slippery floor (0.4) | 15 of 15 |
| Readings 20 ms old, three times the noise, 3 kg more | 15 of 15 |
| Shove from behind, 8 and 10 N.s | 20 of 20 |
| Shove from the front, 8 and 10 N.s | 19 of 20 |
| Shove from the side, 6 N.s | 9 of 10 |
| Shove from the side, 8 N.s / 10 N.s | **7 of 10 / 3 of 10** |
| Standing, squatting to 0.33 m and up again | 9 of 9 |

## Torque, walking at 0.3 m/s
| Joint | Peak N.m | Limit in the model | Lasting N.m (rms) | Rated |
|---|---:|---:|---:|---:|
| Hip roll | 19 | 36 | 7.1 | 11 |
| Hip pitch | 36 | 36 | 6.0 | 11 |
| Hip yaw | 13 | 36 | 3.9 | 11 |
| **Knee** | 36 | 36 | **9.7** | 11 |
| Ankle pitch / roll, at the joint | 25 / 8 | - | 2.8 / 2.0 | - |
| Waist | 8 | 17 | 0.9 | - |

- **The knee is the warm one.** 11 N.m is RobStride's figure for a turning motor on a 130 x 160 mm plate. Uphill at 5 degrees it needs 13.8. The maker's table gives 13 N.m about 23 minutes and 15 N.m under 5.
- **Standing with bent knees takes 8.3,** and for a motor that stands still the maker rates only 8. Standing should be straighter.
- **Knee and hip pitch touch their limit** for a moment at foot strike. No reserve there.
- **8.5 N.m at the waist is enough** for walking, curves and shoves; 5 gave the same. Getting up from sitting gave the same with 17, 8.5 and 4.

## Battery current
- **Mean 7 to 10 A, peaks held at 28 A.** Without the 28 A limit the highest was 32 A in the varied runs, and it walked no better.
- **One leg, at 36 V:** 2.2 to 4.8 A mean, 31 A highest. Above 17 A for up to 14 ms on flat floor, 53 ms downhill, 111 ms after a shove.
- **Nothing flows back to the pack on average.** The motors together always use more than they return.

## What is idealised
- The 28 A limit acts every millisecond. The real one has to be split into torque limits inside the motors.
- Motor heat, backlash, bending parts and joint friction beyond a simple figure aren't in it. The motor is a simple torque and speed curve.
- The ankle is two direct joints; the real one is driven by two motors through rods.
- The legs can't hit each other in the model.
- Position and tilt come from the simulator with a little noise added. The real robot has to estimate them.
- Arms and head are held still.
- **Falls aren't covered.** The run ends at 50 degrees of tilt. The robot does nothing to protect itself.
