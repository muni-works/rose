# Mini leg metal: hip-pitch motor to foot

**Do not make.** First measure one real motor of each type, review this drawing, and measure every exported file against it. Nothing here has been built or tested; the strength figures are calculated.

Drawing: `leg_mech.loon`. Run it with `VCAD_LOON_PATH=<repo root>:<repo root>/body/loon/mini`. The hip arms and everything above them: [`PELVIS.md`](PELVIS.md).

| Part, per leg | Made from | Weight |
|---|---|---:|
| Upper thigh `cnc-thigh-upper` | milled 7075-T6 | 223 g |
| Lower thigh `cnc-thigh-lower` | milled 7075-T6 | 400 g |
| Shin `cnc-shin` | milled 7075-T6 | 435 g |
| Two cranks `cnc-crank-1`, `-2` | 5 mm 7075-T6 | 30 g |
| Ankle cross `ankle-cross` | milled 7075-T6 | 51 g |
| Two foot lugs `foot-lug` | milled 6061-T6 | 79 g |
| Foot plate `foot-plate` | 6 mm 6061-T6 | 121 g |
| Two rod sleeves, one long and two short pins | steel | about 65 g |
| **Metal, one leg** | | **about 1,400 g** |

Motors per leg: RS06 at hip pitch, hip yaw and knee, two RS00 at the ankle. Hip roll is a third RS06 pair in the pelvis, so the robot has eight RS06.

## How it works
- **Upper thigh:** hangs on the hip-pitch output beside the leg, goes under that motor and holds the hip-yaw output from above.
- **Lower thigh:** a ring holds the hip-yaw motor by its front, two posts go down past it to the knee motor's ring. That motor turns with the lower thigh.
- **Shin:** bolts to the knee output and carries both ankle motors on one plate. Two cheeks at its end hold the ankle's pitch pin.
- **Ankle:** a cross with a pin each way. Two cranks (28 and 32 mm) push the rear lug of the foot through two rods. Both the same way is pitch, against each other is roll.

## Range
| Joint | Range | Stopped by |
|---|---|---|
| Hip pitch | 95 forward, 50 back | metal: upper thigh on the hip arm |
| Hip yaw | 45 each way | **software only** |
| Knee | 0 to 124 | metal: shin plate on two blocks of the knee ring |
| Ankle pitch | 45 toes up, 35 toes down | metal: lugs under the shin's bridge |
| Ankle roll | 20 each way | **software only** |

**Pitch and roll of the ankle can't both be at their end.** With the toes up 45 degrees the rods touch at 6 degrees of roll, at 30 up they collide at 20 degrees of roll, and at 25 down one rod comes near the lower ankle motor at 20 degrees outward. The software has to limit both together.

## Strength
Load: 36 N.m on all three axes at once plus 510 N, the same as for the hip arm. Margin is yield strength divided by stress.

| Part | Margin |
|---|---:|
| Upper thigh | 2.4 |
| Lower thigh | **1.56** |
| Shin | 2.1 |

- **Calculated with** 1.5 mm blocks, the most stressed 30 mm3 left out, motors rigid and held at their screws.
- **By hand:** ankle pins 120 MPa, crank 42, toe end of the foot plate 98, the M5 screws at the rod ends 200 to 230.
- **Not checked:** fatigue, a hard fall, and the single blocks in sharp inside corners. Round those before a part is made.

## Bought parts and screws, one leg
| Where | What |
|---|---|
| Hip-yaw and knee motor to the lower thigh | 16x M3 flat head, 8 each. Two at the knee go in through holes in the stops |
| Upper thigh to hip-pitch output, to hip-yaw output, shin to knee output | 6x M4x16 cap head and 3x 4 mm pins each |
| Ankle motor 1 to the shin | 4x M3 cap head by its front |
| Ankle motor 2 to the shin | M3 cap heads by its back |
| Cranks to the ankle motors | M3 cap heads and 3 mm pins |
| Rods | 4x M5 rod end, steel, ball must tilt at least 22 degrees each way, 33 mm from thread end to ball. **Not chosen** |
| Rod ends to cranks and rear lug | 4x M5 with cones on both sides of the ball |
| Ankle pins | 8 mm hardened: one 45 mm, two 24 mm, held by three M3 set screws in the cross |
| Ankle bearings | flanged 8 to 10 mm plain bushings, two in the shin's cheeks, two in the lugs. **Not chosen** |
| Lugs to the foot plate | 8x M4 flat head from below |
| Sole | 5 mm rubber, glued |

Thread depths are the motor maker's, not measured. Check every screw length on a real motor first.

## Order of assembly
1. Hip-yaw motor into the lower thigh's ring, screws from below.
2. Knee motor into its ring, screws from the inner side.
3. Upper thigh onto the hip-yaw output, M4 from above.
4. Both ankle motors onto the shin, then the cranks. Crank 1 goes in through the hole in the shin.
5. Shin onto the knee output, M4 from the inner side.
6. Ankle: cross between the cheeks, long pin, then the lugs with their short pins, then the set screws.
7. Lugs onto the foot plate, then both rods. Set their length with the foot level.
8. Upper thigh onto the hip-pitch output, M4 from the inner side.

The order comes from the drawing; nobody has tried it with a tool.

## Still open
- Rod ends and bushings have to be chosen, then the cones drawn.
- **The covers don't fit any more.** The calf gets about 5 mm wider on each side; thigh and rear of the ankle change too. Not needed for the first steps.
- No holes for covers and cable clips yet.
