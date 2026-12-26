# Mass budget: mini and full

**The full size below is the older 1.70 m robot.** The new one is in [`../../full/SIZE.md`](../../full/SIZE.md).

**Bow and lugs are dropped (Cam, 2026-12-23). A handle for a hoist replaces them. The 27.6 kg still counts the lugs with their pins, 1.1 kg.** Without them about 26.5 kg, before the handle and the changes to the arms. The bow was never counted.

**Mini 27.6 kg. Full 60 kg.** Nothing has been weighed. The part-by-part lists are `mini.loon` and `../../full/mass/full.loon`; run either one to print its totals. The walking simulation uses 26.8 kg.

| | Total | Likely range | Every line at its low / high | Planned with before |
|---|---:|---:|---:|---:|
| Mini | **27.6 kg** | 26.9 to 28.8 | 25.0 / 31.2 | 23 kg |
| Full | **60.2 kg** | 57.4 to 62.8 | 51.4 / 69.5 | 45 kg |

The likely range assumes the errors of the lines are independent. It doesn't cover a part nobody has thought of.

**The mini got 3.1 kg heavier on 23 December,** because legs and chest are now complete drawn parts and the hip turns with an RS06:

| | Before | Now |
|---|---:|---:|
| Frame metal of pelvis, legs and chest | 3.2 kg and guesses | 5.7 kg |
| Eight RS06 instead of six, two RS02 fewer | | +0.5 kg |
| Fan, stops, neck ball and other guesses that aren't built | 0.6 kg | gone |

**It passed the 25 kg at which I was to speak up, and the 26 kg planned as the high case.** The simulation already counts with it. **The support is worked out for 28 kg.** The likely range now reaches 28.8, so weigh the robot before its first drop test. The sit runs used 24.5 kg +-8 %, so 27.6 is just over their upper end (26.5).

**1.1 kg of it comes with the support's bow:** two lugs with pins on the neck plate, which stay on as long as the support is used. The bow (1.1 kg) hangs on the strap and isn't counted.

| Where the numbers come from | Mini | Full |
|---|---:|---:|
| Weighed | 0 | 0 |
| Maker's sheet (motors, converter) | 7.6 kg | 20.9 kg |
| From our model | 9.3 kg | 10.6 kg |
| Estimates from lymb, skul, hart, nerv | 8.9 kg | 24.0 kg |
| Guess | 1.8 kg | 4.7 kg |

**Biggest items, full:** both arms 20.1 kg with their shoulder motors (33 %), eleven RS04 motors in the legs and waist 15.6 kg (26 %), two battery packs 4.5 kg. **Mini:** both arms 7.0 kg with their shoulder motors, the thirteen motors in the legs and waist 6.6 kg, the frame metal 5.7 kg.

Not settled: whether the full body carries one pack or two (assumed two; one saves 2.3 kg).

## Mini: not in the sum
- Coiled end stop at each shoulder, if it stays: 0.6 kg for both (lymb, estimate)
- Lifting eyes and what holds them, cable clips: open
- All covers still have the old shape. Without covers, head and arms the robot is about 9 kg lighter

## What it changes
**The mini's table is still for 23 and 24.5 kg.** The figures from the walking simulation at 26.8 kg are in [`WALK.md`](../walk/WALK.md) and count instead.

| Mini | At 23 kg | At 24.5 kg, the design weight |
|---|---:|---:|
| Knee, one-leg 90 degree squat (motor peak 36 N.m) | 30 N.m | 32 N.m |
| Average slow walking | 406 W | 441 W |
| Walking time, new / aged pack | 24 / 19 min | about 22 / 17 min |
| Deepest one-leg catch at 1,300 W | 57 deg | 53 deg |
| Braking, every joint at its speed limit | 590 W | 590 W |
| Braking, one worst event | 154 J | 161 J (168 J at 26 kg) |

The mini's tightest joint is the knee. Joint speed sets the braking power, not weight. `mini/power/POWER.md` has the figures nerv designs to.

| Full | At 45 kg | At 60.2 kg |
|---|---:|---:|
| Each ankle motor, continuous / peak | 12.6 / 31 N.m | **16.8 / 41 N.m** |
| Knee, one-leg 90 degree squat (motor peak 120 N.m) | 101 N.m | **134 N.m: not possible** |
| Average slow walking | 850 W | 1,200 W |
| Braking, one worst event | 480 J | 590 J |

**Full, worst joint: the ankles.** Two RS06 at 1.5:1 give 16.5 / 54 N.m, so they are 2 % short on the continuous side. The knee comes next.

All loads are +/-30 %, scaled from recordings of a lighter robot; see `mini/power/POWER.md`.

## Getting full down to 48-50 kg
On paper only. Full-body leg work is on hold while the mini learns to walk.

**Without lighter arms it stops at about 53 kg.** The rest has to come from the arms.

| Change | Saves | What it costs |
|---|---:|---|
| No forward and sideways lean at the waist: drop 2 RS04 and their rings | 3.1 kg | The body only turns at the waist. Leaning and picking things up is done with the hips. |
| One 432 Wh pack instead of two | 2.3 kg | About 22 minutes of slow walking at 49 kg, against 35 today with two packs at 60 kg. |
| Shells 2 mm thick instead of 3 mm | 1.5 kg | Softer panels, easier to crack in a fall. Needs a print test. |
| Hollow soles | 0.35 kg | Sole wears faster. |
| **All of these** | **7.2 kg** | **about 53 kg** |
| Each arm 1.5 to 2.5 kg lighter | 3.0 to 5.0 kg | Reaches 50 to 48 kg. Each arm past J1 would weigh 5.7 to 6.7 kg instead of 8.2: less reach, less lifting, or both. lymb puts it at 6.7 kg, 6.2 at the lowest, with smaller elbow motors and a 20 % lighter frame. Nothing lighter is designed, so keep using 8.2 kg for strength and torque. |

**The leg motors stay.** At 49 kg the hip yaw still needs about 23 N.m all the time and 61 at peak, more than an RS03 gives (20 / 60). An RS03 might do at hip pitch and save about 1.1 kg for the pair, but it would limit deep squats.

**What 49 kg would fix:** the knee can do a one-leg 90 degree squat again (109 of 120 N.m), and each ankle motor needs 13.7 N.m of the 16.5 it has. Walking falls from about 1,200 W to 940 W.

**Suggested order:** the waist lean first, since it saves the most and simplifies the spine. Then set the arm's weight limit before its redesign starts.

**One more mismatch:** the full torso draws an RS03 at the shoulder. lymb's arm needs about 19 N.m just to hold straight out, and the RS03 holds 13 on a small plate. This budget counts an RS04.

## Why the README said 18 and 55.5 kg
Both came from [`sizing/family.py`](https://github.com/muni-works/rook/blob/mini-look-locked-2026-12-25/sizing/family.py), for older designs with other motors. That sum counts motors, sheet metal, battery and the computer. It leaves out shells, screws, wiring, power boards and the frames of the arms and head.
- **Mini, 18 kg:** too low, mainly for those missing parts.
- **Full, 55.5 kg:** near the new total by chance. It counted 37.8 kg of motors, mostly a 3.6 kg leg motor we no longer use.
- **The 45 kg used for planning** was an assumption that nobody had added up. It was too low.
