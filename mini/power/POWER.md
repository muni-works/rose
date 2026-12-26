# Motor power: mini and full

Current per limb, pack current and braking energy, for sizing nerv, the pack leads and the brake.

**Nothing here is measured on rose.** Three kinds of number:
- **scaled**: joint torque and speed recorded on a Booster K1 walking at 0.3 m/s or slower, scaled by weight and height
- **calculated**: statics for an assumed motion
- **guessed**: the motion itself is a guess

Treat all of it as +/-30 %. Assumed weight and height: mini 24.5 kg / 1.06 m, full 45 kg / 1.7 m.

**The full body's numbers are too low.** Its parts add up to 60 kg, not 45, and its tables are not redone yet; [`../mass/MASS.md`](../mass/MASS.md) shows how much the main ones change. The mini tables use 24.5 kg; its parts now add up to 26.4. **Where the walking simulation has a figure, that one counts:** [`../walk/WALK.md`](../walk/WALK.md).

## A long walk sits at the limit of the mini's leg motors
**Read this before planning any walking time.** Taken from 14 recordings of a real K1 (5 to 40 s each, walking slowly) and scaled to the mini, 24.5 kg and 1.06 m. **+-30 %, a guess. Our own robot walks in simulation since 23 December, with 8.8 N.m at the knee: [`../walk/WALK.md`](../walk/WALK.md).** Script `walk-rms.mjs`.

| Worse leg, N.m rms while walking | 11 recordings, 0 to 0.2 m/s | 3 earlier ones | Highest | Maker: stalled for good | Maker: turning, rated |
|---|---:|---:|---:|---:|---:|
| **Hip roll, RS06** | **10.5 to 12.3** | 7.4 to 9.8 | **12.3** | 8 | 11 |
| **Knee, RS06** | **10 to 11** | 5 to 6 | **11.1** | 8 | 11 |
| Hip pitch, RS06 | 5 | 2.4 to 4.2 | 5.3 | 8 | 11 |
| Hip yaw, RS02 | 6.5 to 7.4 | 2.2 to 3 | 7.4 | 6 | not looked up |
| One ankle motor, RS00 | 4 to 5 | 3.4 to 3.9 | 5.2 | 3.6, scaled | 5, scaled |

- **Hip roll may be the worse case than the knee.** It carries the robot sideways on every step.
- **The way of walking decides more than the motor:** 5 to 6 or 10 to 11 N.m at the knee, on the same kind of robot.
- A knee that turns back and forth is neither stalled nor turning steadily, so its real limit lies between the two columns.
- **Decided (coordinator):** walking is limited by motor temperature, so that one sit is always left. No part changes before a warm RS06 has been measured, see [`../BENCH.md`](../BENCH.md). A walk with straighter knees and less load on the hips is tried in parallel.

## One nerv design does not cover both bodies
The current nerv is for the **mini**. The full body needs its own power layout, not designed yet. Its inputs:

| Full body needs | Peak, 0.3 s | 1 s | 10 s average |
|---|---:|---:|---:|
| Each hip port, 2 of them (hip roll, pitch, yaw) | 45 A | 17 A | 10 A |
| Each lower-leg port, 2 of them (knee, both ankles) | 45 A | 17 A | 10 A |
| Each arm port, 2 of them, with a torque limit | 25 A | 12 A | 5 A |
| Waist port (3 x RS04) | 36 A | 17 A | 5 A |
| Neck | nerv's present port | | |

| Full pack | 50 V | 36 V | Basis |
|---|---:|---:|---|
| Slow walking, average | 17.0 A | 23.7 A | scaled |
| Slow walking, rms | 18.6 A | 25.9 A | scaled |
| Stairs, average | 18.7 A | 25.9 A | calculated |
| Getting up from a fall, worst 1 s | 40 A | 56 A | calculated, load guessed |
| Stumble on one leg, 0.3 s | 78 A | 109 A | guessed; more if the arms also move fast |

- The battery connector must carry more than the XT90(2+2)'s 30 A. Faster walking has no data and probably needs more.
- Ankle motors will change (below), so the lower-leg port must be checked again.
- Limb wire is 16 AWG, the thickest that Amass lists for the board half of the XT30(2+2). Longest runs, estimated: leg 2.0 m, arm 1.8 m.

## Mini
| Leg port at 44 V | Peak | 1 s | 10 s |
|---|---:|---:|---:|
| Walking (scaled) | 32 A | 7.9 A | 4.6 A |
| Stairs (calculated) | 15 A | 7.0 A | 3.7 A |
| Stumble (guessed) | 33 A for 0.3 s | 14 A | 1.4 A |

| Mini pack | 50 V | 36 V |
|---|---:|---:|
| Slow walking, average | 8.8 A | 12.3 A |
| Slow walking, rms | 10.1 A | 14.0 A |
| Worst: one leg catching a stumble, the other stepping, both arms fast, 0.3 s | 46 A | 64 A |
| Same, over 0.5 s | 35 A | 48 A |

**The robot must keep its total pull under 55 A,** cutting motor power as the pack voltage falls. The planned 12S1P pack may open above about 59 A, and 55 A is only 1,980 W at 36 V against the 2,290 W above.

**Longest time one leg port stays above a current** (`port-times.ts`, `load.ts`):

| | Pack | > 14 A | > 16 A | > 18 A |
|---|---:|---:|---:|---:|
| Slow walking, 14 recordings, 161 s (scaled) | 44 V | 0.14 s | 0.10 s | 0.08 s |
| Slow walking (scaled) | 36 V | 0.16 s | 0.14 s | 0.10 s |
| Stumble (guessed) | both | 0.3 s | 0.3 s | 0.3 s |
| Getting up at 1.5x load in 3 s (calculated) | 36 V | 0.61 s | 0 | 0 |

nerv plans a trip at 14.9 to 16.5 A after about 1.6 s, 0.85 s at the earliest. It has to reset as soon as the current drops, because walking passes 14 A many times. The recordings have one value every 20 ms, so shorter spikes are missing.

**Getting up can trip it if the real currents are 30 % higher than this:** at 1.5x load over 3 s, a leg stays above 14.9 A for 1.25 s at 36 V and 1.04 s at 40 V. Over 1.5 s it's 0.69 s.

**Highest current one leg port needs** (same formulas as `load.ts`; the pull is a fixed power, so a low pack means more current):

| | Power | 44 V | 40 V | 36 V |
|---|---:|---:|---:|---:|
| Walking, highest single value (scaled) | 1,400 W | 32 A | 35 A | 39 A |
| Stumble, knee and hip pitch at 36 N.m and 4 rad/s (guessed) | 1,440 W | 33 A | 36 A | 40 A |
| Same, with both ankle motors at 7 N.m | 1,570 W | 36 A | 39 A | 44 A |

**So the software keeps each leg at 32 A or less at the measured pack voltage.** In that stumble with ankles, this leaves knee and hip pitch 34 N.m each at 44 V, 32 at 40 V, 30 at 36 V and 28 at 33 V. Real currents can go past that for a moment: calculations can be off and the limit acts with a delay. nerv's port opens at once from 38.6 A at the earliest today (calculated), about 20 % higher. With new FETs that becomes 40.3 A, and the 32 A can be set again.

**nerv's input breaker (above about 32 A, 0.44 s at the earliest) against getting up,** both legs, 1.5x load, 120 W for the rest, calculated. Longest time above 32 A:

| | 44 V | 40 V | 36 V |
|---|---:|---:|---:|
| As calculated, 1.5 s or slower | 0 | 0 | 0 (peak 32 A) |
| If the legs really draw 30 % more, in 1.5 s | 0.48 s | 0.63 s | 0.72 s |
| Same, in 3 s | 0.75 s | 1.11 s | 1.32 s |

So with 30 % more it can trip. A stumble stays above 32 A for 0.3 s, with a guessed load.

**So the robot only gets up calmly for now.** With 1.2x load, 30 % more for the legs, 54 W for head and nerv without charging, 20 W for idle motors (up to 18 mA each by the manual would make it about 27 W) and 60 W for arms and waist, rising in 2 s:

| | Whole robot | One leg at 35 V | All motors at 35 V |
|---|---:|---:|---:|
| **Calm, 1.2x load** | **1,000 W** | 12.2 A | 26.7 A |
| Rough, 1.5x load | 1,470 W | 19.0 A | 40.3 A |

nerv allows 14.5 A per leg and 29 A for all motors. In a calm rise one leg may carry up to 55 % of that load. **Simulated since then ([`../sit/SIT.md`](../sit/SIT.md)): one leg carries up to 77 % of the weight for a moment, but a 3 s rise needs less than this sum,** at most 10.6 A for one leg, 18.3 A in all and 522 W over the worst second. Rising more slowly does lower the peak: 27 A in 2 s, 18 in 3 s, 16.5 in 5 s. The limits stay as they are until it's measured. The rules are in [`../WALKING-SOFTWARE.md`](../WALKING-SOFTWARE.md).

**Never get up on one leg:** it needs 41 N.m at the knee, and the motor's peak is 36.

Limiting the leg to 25 A at 44 V would leave knee and hip pitch 31 of 36 N.m in a stumble. Longest wire runs, estimated: leg 1.2 m, arm 1.0 m.

## Mini: walking time and minimum charge
**About 22 minutes of slow walking on a new pack, about 17 on an aged one** (80 % of its capacity left). This stops at the minimum charge below, not at empty. It assumes 80 % of the 216 Wh is usable by then, which is a guess until the cells are measured. `reserve.ts` gives 23 and 18; hart's own figures ran about a minute lower, so the lower ones are quoted.

| Average pack power, walking at 0.2 m/s | W |
|---|---:|
| Heat in the leg motors from holding torque (hip roll 77, knees 77, hip yaw 66, ankles 60, hip pitch 19) | 299 |
| Leg motion, gears and drivers | 22 |
| Computers, sensors, idle motors (guess) | 60 |
| Arms and waist holding still (guess) | 60 |
| **Total** | **441** |

Standing still takes about 370 W, so standing is not a rest. Sitting with the leg motors off is.

| One change | Total | New / aged, minutes (`reserve.ts`) |
|---|---:|---:|
| Today | 441 W | 23 / 18 |
| **Leg torques 20 % lower, by posture and gait** | 333 W | **30 / 24** |
| RS03 at knees and hip roll, +1.0 kg | 360 W | 28 / 22 |
| Computers at 30 W | 411 W | 24 / 20 |
| RS06 at hip yaw, or RS02 at the ankles | 421 W | 24 / 19 |

Agreed with hart: the robot decides by the power the pack can give for 1 s, plus a charge floor.

| Pack | Robot |
|---|---|
| 1,300 W for 0.3 s and 1,000 W for 1 s or more, and 10 % charge or more | walks |
| below either one | stops and sits down |
| below 750 W | must already be sitting, leg motors off |
| no message from the pack | counts as 0 W: sit |

On an aged pack at 10 C or more, 750 W is about 38 V at rest, by an older figure without the lead's loss. The voltages for walking are in [`../WALKING-SOFTWARE.md`](../WALKING-SOFTWARE.md). **Between 0 and 10 C even a full pack gives only about 790 W (guessed resistance), so the mini doesn't walk on a cold pack.** Keep it at 10 C or more.

## Mini: catching a stumble on a weak pack
When power runs short, it is taken from the arms first (they drop to holding), then the waist, then the lighter leg, and the loaded leg last. Lower the limits, don't cut a port, and never cut the head or computers.

| Pack gives | Knee and hip pitch, each, at 4 rad/s | Deepest one-leg knee bend it can catch |
|---:|---:|---:|
| 2,000 W | 36 N.m (motor peak) | 63 deg |
| 1,300 W | 31 N.m | 53 deg |
| 1,000 W | 25 N.m | 43 deg |
| 750 W | 20 N.m | 34 deg |
| 500 W | 13 N.m | 23 deg |

Calculated for 1.5x body weight on one leg, with 220 W kept for everything else. A stumble that bends the knee further than this ends in a fall. At 500 W it can stand on a nearly straight leg, but it can't catch a real stumble.

## Braking energy
| | Mini | Full |
|---|---:|---:|
| Every joint braking at once, at the speed limit below | 590 W (650 W cold) | 2,900 W (3,200 W cold) |
| Fall past the speed limit, onto both arms with the legs braking | 780 W (860 W cold) | 3,700 W |
| **Load to design for** | **750 W** | 3,000 W |
| **Brake must absorb, with any one channel failed** | **1,000 W** | not set |
| Energy in one worst event, upper limit | 170 J | 480 J |
| Average, a squat every 2 s | 1 W | 12 W |
| Downhill 10 degrees at 1 m/s, upper limit | 42 W | 77 W |

Powers are electrical, at the 48 V bus, for all joints together. Only winding loss is taken off, so the real ones should be lower. If every mini joint braked at 13 rad/s at the same instant it would be about 1,700 W. That is not a design case, but it is why the bus also needs overvoltage protection.

**Joint speed limit: 7.6 rad/s mini, 6 rad/s full.** The brake is sized on it, because braking power grows with speed squared. It is `JOINT_SPEED_MAX` in each body's `params.loon`.
- **Enforce it in the drive.** Limiting commands isn't enough: a fall can push joints to about 13 (mini) or 10 rad/s (full), estimated.
- **Past the limit,** the motor keeps feeding the bus. The drive has to limit the power it sends back.
- **A motor that is off** returns nothing below its no-load speed (RS04 20.9 rad/s, RS02 42.9, RS06 50.3, RS00 33).

## Full ankles: two RS02 are not enough
Each ankle motor, 1:1 linkage, walking slowly (scaled):

| | Needed | RS02 1:1 | RS02 2:1 | RS06 1:1 | RS06 1.5:1 | RS03 1:1 |
|---|---:|---:|---:|---:|---:|---:|
| Continuous (rms), N.m | 12.6 | 6 | 12 | 11 | 16.5 | 20 |
| Peak (99 % of samples), N.m | 31 | 17 | 34 | 36 | 54 | 60 |
| Speed, 99 % / highest, rad/s | 5 / 16 | 43 | 21 | 50 | 34 | 21 |

- The drawn linkage makes it worse: 28 mm cranks push rods only 22 and 24 mm from the ankle axis, so pitch gets about 0.82 of the motor torque.
- **Best candidate: RS06 at 1.5:1.** It is 88 mm across against 78.5, and about 0.24 kg heavier each, so the calf probably changes shape.
- Samples needing more than 17 N.m per motor: 10 %. The mini's RS00 pair is fine (4.3 N.m rms, 10.5 at 99 %).

## What would shrink the +/-30 % most
1. **RS04 and RS06 on a bench:** supply power at a few known torques, holding and moving, cold and warm. It replaces the winding resistance and the 85 % gear and driver guess.
2. **K1 battery current recorded with its joint torques,** at normal walking speed and 500 Hz or more. It checks the whole method and covers faster walking and short spikes.

## Scripts
`load.ts` (ports and pack), `regen.ts` (braking), `ankle.ts` (ankles, mini worst case), `split.ts` (where the walking power goes), `port-times.ts` (how long a leg port stays above a current), `reserve.ts` (walking time, stumble on a weak pack). Each takes the recordings as arguments; they are not in this repo:
`node --experimental-strip-types load.ts TRACE.booster.tsv...`
Motor constants: Kt, rated and peak torque from the RobStride manuals; winding resistance from `arm/thermal_v10.py` and [`frog/sim/src/sizing.rs`](https://github.com/muni-works/rook/blob/mini-look-locked-2026-12-25/frog/sim/src/sizing.rs). Every motor is capped at its peak torque in `load.ts`.
