# Mass budget: mini and full

**Mini 24.5 kg, full 57 kg.** Nothing has been weighed. The part-by-part lists are `mini.loon` and `full.loon`; run either one to print its totals.

| | Total | Likely range | Every line at its low / high | Planned with before |
|---|---:|---:|---:|---:|
| Mini | **24.5 kg** | 23.4 to 26.0 | 21.2 / 29.2 | 23 kg |
| Full | **57.4 kg** | 54.4 to 59.9 | 48.5 / 66.0 | 45 kg |

The likely range assumes the errors of the lines are independent. It doesn't cover a part nobody has thought of.

| Where the numbers come from | Mini | Full |
|---|---:|---:|
| Weighed | 0 | 0 |
| Maker's sheet (motors) | 6.1 kg | 18.1 kg |
| From our model | 4.3 kg | 10.6 kg |
| Estimates from lymb, skul, hart, nerv | 12.1 kg | 24.0 kg |
| Guess | 2.1 kg | 4.7 kg |

**Biggest items, full:** both arms 17.3 kg (30 %), eleven RS04 motors 15.6 kg (27 %), two battery packs 4.5 kg. **Mini:** both arms 9.2 kg (37 %), the thirteen motors in the legs and waist 6.1 kg (25 %).

Not settled: whether the arm weights include the J1 motor (assumed yes), whether the full body carries one pack or two (assumed two; one saves 2.3 kg), and the mini's chest, which grows when Cam picks a layout.

## What it changes
| Mini | At 23 kg | At 24.5 kg |
|---|---:|---:|
| Knee, one-leg 90 degree squat (motor peak 36 N.m) | 30 N.m | 32 N.m |
| Average slow walking | 406 W | 441 W |
| Walking time, new / aged pack | 24 / 19 min | about 22 / 17 min |
| Deepest one-leg catch at 1,300 W | 57 deg | 53 deg |
| Braking, all limbs, peak | 480 W | 480 W |
| Braking, one worst event | 154 J | 161 J (168 J at 26 kg) |

The mini's tightest joints are the hip yaw (RS02), then the knee. The 750 W still holds, because joint speed sets it, not weight. The 160 J should become 170 J.

| Full | At 45 kg | At 57.4 kg |
|---|---:|---:|
| Each ankle motor, continuous / peak | 12.6 / 31 N.m | **16.1 / 39 N.m** |
| Knee, one-leg 90 degree squat (motor peak 120 N.m) | 101 N.m | **128 N.m: not possible** |
| Deepest one-leg knee bend, standing still | 115 deg | 83 deg |
| Average slow walking | 850 W | 1,140 W |
| Braking, one worst event | 480 J | 570 J |

**Full, worst joint: the ankles.** Two RS06 at 1.5:1 give 16.5 / 54 N.m, so nothing is left over on the continuous side. At 1.25:1 they are 15 % short. The knee comes next.

All loads are +/-30 %, scaled from recordings of a lighter robot; see `body/power/POWER.md`.

## Why the README said 18 and 55.5 kg
Both came from `sizing/family.py`, for older designs with other motors. That sum counts motors, sheet metal, battery and the computer. It leaves out shells, screws, wiring, power boards and the frames of the arms and head.
- **Mini, 18 kg:** too low, mainly for those missing parts.
- **Full, 55.5 kg:** close to the new total by chance. It counted 37.8 kg of motors, mostly a 3.6 kg leg motor we no longer use.
- **The 45 kg used for planning** was an assumption that nobody had added up. It was too low.
