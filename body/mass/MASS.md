# Mass budget: mini and full

**Mini 23.6 kg, or 24.6 kg with RS03 shoulders. Full 60 kg.** Nothing has been weighed. *(23 December: brake board gone, one resistor instead of three, about 0.1 kg less. The totals here were not run again.)* The part-by-part lists are `mini.loon` and `full.loon`; run either one to print its totals.

| | Total | Likely range | Every line at its low / high | Planned with before |
|---|---:|---:|---:|---:|
| Mini, RS02 shoulders | **23.6 kg** | 22.8 to 25.3 | 20.5 / 29.5 | 23 kg |
| Mini, RS03 shoulders | **24.6 kg** | 23.8 to 26.3 | 21.5 / 30.5 | 23 kg |
| Full | **60.2 kg** | 57.4 to 62.8 | 51.4 / 69.5 | 45 kg |

The likely range assumes the errors of the lines are independent. It doesn't cover a part nobody has thought of.

**The redrawn pelvis added 0.7 kg** (1,138 g instead of 449). The legs' real motor mounts are still a 300 g guess and may grow the same way.

Another 0.6 kg came from lines nobody had counted: deeper chest, fan, neck ball and plate, longer feet, end stops. All guesses. Friction rings at the hips and ankles would add about 0.15 kg.

**24.5 kg, with 26 as the high case, only still holds with RS02 shoulders. With RS03 it would have to be about 25.5 and 27.** The plan stays 24.5 / 26, and Cam has chosen RS02 for the mini. **23.6 kg contains guesses, so speak up before the sum passes 25** (was 24; see "Mini: what still comes on top"). The tightest joint is the hip yaw: with option C it needs 7.7 N.m on average at 26 kg and about 8.0 at 27, against 8 when stalled. So 27 kg leaves it nothing.

The tables below are still for 24.5 kg. The earlier 24.5 used the weight of the mini's old arm. An RS03 at each shoulder instead of an RS02 adds 1.0 kg.

The grippers are counted empty.

| Where the numbers come from | Mini | Full |
|---|---:|---:|
| Weighed | 0 | 0 |
| Maker's sheet (motors) | 6.9 kg | 20.9 kg |
| From our model | 5.0 kg | 10.6 kg |
| Estimates from lymb, skul, hart, nerv | 9.1 kg | 24.0 kg |
| Guess | 2.7 kg | 4.7 kg |

**Biggest items, full:** both arms 20.1 kg with their shoulder motors (33 %), eleven RS04 motors in the legs and waist 15.6 kg (26 %), two battery packs 4.5 kg. **Mini:** both arms 7.0 kg with their shoulder motors (31 %), the thirteen motors in the legs and waist 6.1 kg (27 %).

Not settled: whether the full body carries one pack or two (assumed two; one saves 2.3 kg), and the mini's chest, which grows when Cam picks a layout.

## Mini: what still comes on top
**Working number: 24.5 kg** (coordinator, 2026-12-22). Speak up before the sum passes 25. Nothing has been weighed.

| Item | Weight |
|---|---|
| Parts list with RS02 shoulders | 23.6 kg |
| Coiled end stop at each shoulder (lymb, estimate) | +0.6 kg for both |
| **Sum so far** | **24.2 kg** |
| Deeper chest cover, about 30 mm in all, front and back together | open |
| Waist: own bearing, stronger deck and bracket (`../chest-plan/PLAN.md`), if Cam wants it | +0.3 kg, by hand |
| J1's plates, 4 mm instead of 3.2 | open, small |
| Two blowers, their holder and flaps | open, about 0.1 kg (guess) |
| Charge socket and its wires | open |
| Lifting eyes and what holds them | open |
| Holder for the pack's plug, wires across the waist | open, small |

The sit runs use 24.5 kg +-8 %, so 22.5 to 26.5 kg. The support is worked out for 26 kg.

## What it changes
| Mini | At 23 kg | At 24.5 kg, the design weight |
|---|---:|---:|
| Knee, one-leg 90 degree squat (motor peak 36 N.m) | 30 N.m | 32 N.m |
| Average slow walking | 406 W | 441 W |
| Walking time, new / aged pack | 24 / 19 min | about 22 / 17 min |
| Deepest one-leg catch at 1,300 W | 57 deg | 53 deg |
| Braking, every joint at its speed limit | 590 W | 590 W |
| Braking, one worst event | 154 J | 161 J (168 J at 26 kg) |

The mini's tightest joints are the hip yaw (RS02), then the knee. Joint speed sets the braking power, not weight. `body/power/POWER.md` has the figures nerv designs to.

| Full | At 45 kg | At 60.2 kg |
|---|---:|---:|
| Each ankle motor, continuous / peak | 12.6 / 31 N.m | **16.8 / 41 N.m** |
| Knee, one-leg 90 degree squat (motor peak 120 N.m) | 101 N.m | **134 N.m: not possible** |
| Average slow walking | 850 W | 1,200 W |
| Braking, one worst event | 480 J | 590 J |

**Full, worst joint: the ankles.** Two RS06 at 1.5:1 give 16.5 / 54 N.m, so they are 2 % short on the continuous side. The knee comes next.

All loads are +/-30 %, scaled from recordings of a lighter robot; see `body/power/POWER.md`.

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
Both came from `sizing/family.py`, for older designs with other motors. That sum counts motors, sheet metal, battery and the computer. It leaves out shells, screws, wiring, power boards and the frames of the arms and head.
- **Mini, 18 kg:** too low, mainly for those missing parts.
- **Full, 55.5 kg:** near the new total by chance. It counted 37.8 kg of motors, mostly a 3.6 kg leg motor we no longer use.
- **The 45 kg used for planning** was an assumption that nobody had added up. It was too low.
