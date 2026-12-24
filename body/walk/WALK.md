# Does the mini walk?

**In simulation, yes, slowly, on a flat floor.** Bumps, hard shoves and 0.7 m/s still make it fall in part of the runs. Nothing here has been built or measured. The walking program is a hand-made one for this check, not the one the robot will use.

Run: `npm i`, then `node --experimental-strip-types cases.ts walk 5`. Groups: stand, walk, push, push2, floor, body, vary, waist. Falls: `fall.ts fold hard`. The gait is in `gait.json`.

**The setup:** 26.8 kg, 10 ms between commands, readings 10 ms old.
- **Hip and knee motors are held to 26 N.m,** not their 36. One fixed limit per motor, nothing has to react in time.
- **Legs can hit each other.** Gears have 0.25 degrees of play.
- **The robot doesn't know where it is.** It works out position and speed from its joint angles and motion sensor. Each run has its own errors: joints up to 0.3 degrees, tilt up to 0.7 degrees, centre of weight up to 8 mm, plus noise.
- **Shove:** at the chest within a tenth of a second. 8 N.s changes the robot's speed by 0.3 m/s. It comes at ten different points of the step.

## Does it stay up?
| Case | Runs that stayed up |
|---|---:|
| On the spot, 0.3 and 0.5 m/s asked for. Real speed 0.21 and 0.30 | 30 of 30 |
| 0.7 m/s asked for, real 0.37 | **5 of 10** |
| Sideways, in a curve | 20 of 20 |
| Backward | 7 of 10 |
| Weight, motor strength, friction, delay and noise varied together, 0.3 and 0.5 m/s | 30 of 30 |
| Same, over 10 mm bumps | **10 of 15** |
| 15 mm bumps | **4 of 8** |
| 5 degrees up / 5 degrees down | 8 of 8 / 6 of 8 |
| Slippery floor (0.4), readings 20 ms old, three times the noise, 3 kg more | 26 of 26 |
| Shove from behind, 8 / 10 N.s | 10 / 7 of 10 |
| Shove from the front, 8 / 10 N.s | 6 / 4 of 10 |
| Shove from the side, 4 / 8 / 10 N.s | 15 of 15 / **6 of 10** / **3 of 10** |
| Standing, squatting to 0.33 m and up again | 9 of 9 |

**Why side shoves are the weakest: the program.** Wider steps (120 to 170 mm) didn't help, and neither did 36 instead of 26 N.m at the hip. It falls mostly when it's pushed over the outer edge of the foot it stands on: 13 of 24 stayed up, against 20 of 24 toward the swinging foot. The way out there is a quick extra step. **Known limit: this program has no catch step.** Not being worked on now.

## Torque and heat, at 0.3 m/s asked for (real 0.21)
| Joint | Lasting N.m (rms) | Rated |
|---|---:|---:|
| Hip roll | 7.2 | 11 |
| Hip pitch | 5.9 | 11 |
| Hip yaw | 3.7 | 11 |
| **Knee** | **8.8** | 11 |
| Knee, 5 degrees uphill | **12.7** | 11 |

- **11 N.m is RobStride's figure for a turning motor** on a 130 x 160 mm plate; for one that stands still it's 8. **Uphill at 5 degrees: at most about 23 minutes at a time,** then let the knees cool. That's the maker's time for 13 N.m. The heat is worked out from that table, it isn't in the simulation.
- **Standing straighter helps most and costs nothing.** What was tried:

| Change | Knee, flat |
|---|---:|
| Before: hip 536 mm high | 10.9 |
| **Hip 550 mm high (now used, with small changes to the gait)** | **8.8** |
| Hip 558 mm high | 7.7, but falls more often |
| 2 kg / 4 kg less in the chest | 9.7 / 8.7 |
| Shorter or longer steps | no gain |
| Other split between thigh and shin | no gain, by hand: they're nearly equal already |

- **8.5 N.m at the waist is enough** for walking, curves and shoves. Getting up from sitting gave the same with 17, 8.5 and 4.

## Battery current
- **Until nerv's input transistor has been measured warm: at most 15 A on average over any 1 s for everything on the battery,** and never above 28 A in what the program commands (nerv and coordinator, 2026-12-23). With 1 A for the computer that leaves 14 A for all motors, arms included. Highest 1 s averages at 36 V, legs and waist only, 10 runs each that stayed up:

| | 1 s average | 2 s average |
|---|---:|---:|
| Walking, 0.3 m/s asked for, real 0.21 | 7.6 A | 7.3 A |
| Walking, 0.5 m/s asked for, real 0.30 | 9.4 | 8.3 |
| Bumps up to 10 mm | 10.8 | 8.4 |
| Backward, 0.2 m/s asked for | 13.3 | 11.4 |
| Shove of 6 N.s from the side | 9.8 | 8.4 |
| Shove of 8 N.s, worst: from the front | **14.2** | 10.8 |
| Getting up from sitting in 3 s / 5 s (arms included, 12 runs) | 11.3 / 9.9 | 9.6 / 9.6 |

  Runs that fell reached 17.9 A over 1 s. Then the limit cuts torque for a moment. In the support the strap catches that.
- **Condition for walking on battery: the whole robot is held to 28 A, worked out again every 5 ms,** on top of the torque limits (coordinator, 2026-12-23). nerv works out the current from the last joint readings before each command goes out, and scales all commands down if it would be too much. **Not every 10 ms:** its 48 A is too close to the 50 A limit.
- **That works at the real rate.** 90 runs each at 36 V, readings as old as the time between two commands, peaks of single milliseconds, falls included:

| | One leg, highest | Whole robot, highest | Hard runs that stayed up |
|---|---|---|---|
| No limit | 49 A | 81 A | 53 of 80 |
| Limit every 5 ms | 32 A | 41 A | 53 of 80 |
| Limit every 10 ms | 33 A | 48 A | 53 of 80 |

- **Needed: under 44 A per leg and 50 A in total,** so 5 ms has room and 10 ms has almost none. Plain walking was 10 of 10 every time.
- "No limit" leaves out the last 0.3 s before a fall. Without the limit, runs that later fell drew far more than the ones that stayed up (57 A).
- **Arms aren't in these numbers.** 120 W for computer and electronics is. The limit has to count the arms too. Not tested: a wrong efficiency or torque reading in nerv's sum.
- **Lasting:** 6 to 9 A for the whole robot at 44 V, 2.5 to 4.6 A per leg at 36 V. One leg is above 17 A for up to 19 ms walking, 64 ms backward, 123 ms after a shove.
- The model's motors don't get slower on an empty pack, so its peaks are more likely too high than too low.
- **Nothing flows back to the pack on average.**

## Falling
24 shoves of 16 N.s from eight sides; 22 or 23 of them end in a fall. Typical / worst load:

| Reaction | Head on floor | Neck | Shoulder | Chest on floor |
|---|---:|---:|---:|---:|
| Motors off | 480 / 3,650 N | 59 / 98 N.m | 122 / **487** N.m | 1.3 / 3.3 kN |
| Stay stiff | 600 / 3,930 N | 78 / 103 | 88 / 241 | 1.3 / 5.3 kN |
| Only damping | 570 / 4,690 N | 69 / 106 | 126 / 348 | 1.2 / 5.3 kN |
| **Fold: knees give way, elbows bent in front of the chest, soft** | **0 / 2,000 N** | 79 / 102 | 108 / **189** | 0 / 4.3 kN |
| Fold, onto a mat | 0 / 1,050 N | 40 / 49 | 68 / 125 | 0 / 2.4 kN |

- **Fold is the gentlest.** It starts at 25 degrees of tilt, or at 14 if it tips quickly. nerv's cut-off at 60 degrees comes much later.
- **It isn't enough on a hard floor:** 189 N.m is above the 180 the chest was calculated for, and the shoulder takes up to 4.5 kN. 
- **These loads depend on how hard floor and covers are, and that's a guess.** The comparison counts, not the numbers.
- **The neck and head aren't proven for a fall either, on a mat as well.** skul worked it out by hand: at 102 N.m the claws of the neck joint are at their limit, the neck motor's bearing has no published bending limit, and the head shell is made for 100 N, not 1,050 to 3,650. The simulated neck is stiffer than the real one and the head sits 15 to 30 mm too low, so these loads are rough.
- **Rule: no free walking without a rope, on a hard floor or a mat,** until this is solved or measured. The first real steps are on a rope: [`SUPPORT.md`](../SUPPORT.md), calculated for 28 kg. Falls out of walking into it: `rope.ts`.

## What is idealised
- The ankle is two direct joints; the real one is driven by two motors through rods.
- Motor heat, bending parts and joint friction beyond a simple figure aren't in it. The motor is a simple torque and speed curve.
- Which foot carries how much is known within 15 %. The robot has no sensor for that yet; it has to be worked out from the leg motors.
- On a slope the program knows the slope.
- Arms and head are held still while it walks, and are only simple shapes when it falls.
