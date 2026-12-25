# How hard does the nodding head hit a finger?

**Parked until the hardware exists (coordinator, 2026-12-22).** Nobody has the nod motor, the clutch or the cut-off circuit yet. No more calculating until then: every result so far rests on a guessed 2 mm stopping distance.

**This test decides one thing: may the mini nod under power near adults?** Until it has passed, the nod axis stays locked near people. With a child in the room it stays locked even after a pass ([`LOON.md`](../../LOON.md), "Before a part can touch a person").

Written by audit. gryp owns the rig, clutch and motor, nerv the cut-off, skul the head's surfaces. audit reads the raw data and signs. **Not run.**

## Pass marks

All of them, in every single run. An average of runs doesn't count.

1. **Peak force on the fingertip, plus the measuring error, is at most 40 N.** That includes a stuck clutch together with a runaway program.
2. **The hardware cut-off trips in every fault run,** without help from any program, and stays off until a person enables nodding again.
3. **No false trip** in a full 2 hour session of normal nodding, once cold and once warm.
4. **The finger comes free:** after the stop, one hand can push the head off the tip.

**One miss is a fail.** The nod stays locked, something changes (softer surface, slower, faster cut-off, shear pin), and the whole test starts again.

## Needed first

- The real nod motor with its drive, on the real supply path: same capacitors, wires and cut-off board as in the robot. Stored energy after the cut-off is part of the hit.
- Two clutches: one adjustable and set to the highest slip torque the drawing allows, one blocked solid. The clutch isn't drawn yet.
- The head's real outer surfaces, new and aged, on a dummy with the inertia of the **heaviest** head we'd fit. The calculations used 0.0056 kg·m². Weigh and swing the real head to check that.
- The agreed limits (gryp, nerv, hart, nogn, 2026-12-22): nod at 60°/s, speed cut-off at 70°/s, never above 80. Motor supply 45 W at most, tolerance included, open within 0.3 ms, stays off.
- The coordinator's approval to power it.

## The measuring finger

**Its stiffness decides the result, so a soft tip would be cheating.**

- A finger-sized tip on a spring of 75 N/mm, on a force sensor. The 75 N/mm is the hand's value in ISO/TS 15066, quoted by [this paper](https://arxiv.org/pdf/2203.02706). **We haven't read the standard itself. Check the value and the pad on the tip there before building.**
- Sensor range at least 200 N, sampled at 10 kHz or faster, nothing filtered out below 1 kHz. The raw peak counts.
- On the same clock: motor current and supply voltage at 100 kHz or faster, head angle, and the cut-off's signal.
- **Check the finger before and after each day:** 2 kg and 4 kg resting on it, then 200 g dropped from 20 mm. The force added up from contact to peak has to match the weight's momentum, about 0.125 N·s, within 10 %. Count only up to the peak: the weight bounces, and the whole hit would give up to twice that. The larger error of these checks is the measuring error in pass mark 1.

## Runs

**E is expected to fail with the shape drawn so far** (gryp, by hand): about 58 N at 55 mm from the axis with a stuck clutch, 45 N with a healthy one. So the neck needs a new shape before this test is worth running.

**Where:** every spot on the head a finger can reach, at least the closest one to the nod axis (never under 27 mm, those are closed off), the farthest one, and the hardest surface. Both nod directions.

| | Clutch | What happens | Counts for |
|---|---|---|---|
| A | highest slip torque | normal nod at 60°/s meets the finger | mark 1 |
| B | highest slip torque | program demands full torque and speed | marks 1, 2, 4 |
| C | blocked solid | the same | marks 1, 2, 4 |
| E | both | **slow pressing:** finger already touching, torque raised slowly to just under the limit, held for 10 s | marks 1, 4 |
| D | highest slip torque | normal nodding for 2 hours, no finger | mark 3 |

- **B and C start from different places:** with the finger already touching, then 1°, 5° and 20° away, and from the far stop.
- **Supply at its lowest, normal and highest voltage.**
- **At -10 °C, at room temperature, and at the hottest the neck gets.** With new and with aged surfaces. Rig, motor and finger all go into the chamber, and the finger is checked at each temperature.
- First find the worst combination with 3 runs each. Then **10 runs at the worst one,** for A, B, C and E.
- Start with low torque and raise it step by step. **Stop at the first reading over 40 N:** that's already the answer.

**No person's finger, ever, not even as a last check.** The rig stands behind a guard, and everyone stays out of the head's reach while the motor has power. A separate switch cuts the supply by hand.

## On the desk: nodding and turning next to adults

**Only for the head on its upright desk base** (audit's limits, 2026-12-22, `DECISIONS.md`). The pass marks above hold for both axes. **These figures replace the 60 and 70°/s above for the desk.** The robot keeps its own.

| | Nodding | Turning |
|---|---|---|
| Normal speed | about 25°/s, never over 40 | about 25°/s, never over 40 |
| Cut-off trips at | 30°/s at most | 30°/s at most |
| Highest speed in a fault with a working clutch, everything included | 50°/s | 75°/s |
| Slip clutch, scatter included | at most 0.50 Nm, at most 0.6 at the axis with the weight left over | at most 0.63 Nm |
| Inertia on paper | 0.0056 kg·m² | 0.0026 to 0.0041 kg·m², estimated |

**With a blocked clutch** the head gets faster than that even with a faster cut-off. There the 40 N decide, and the speed is only written down.

**Nodding: where.** As above, but nothing may close within 40 mm of the nod axis, instead of 27.

**Turning: where.** The finger stands against a fixed block, in both directions:
- at the outermost point of the head, 74 mm from the axis with the head level
- at the closest spot to the axis where a finger can catch, never under 45 mm. The steady push is strongest there
- at the hardest surface

**Blocked clutch, both axes: two separate cases instead of C.** Both have to stay at 40 N or less.

| | Clutch | What happens | Counts for |
|---|---|---|---|
| C1 | blocked solid | normal program, head hits the finger | marks 1, 4 |
| C2 | blocked solid | program hangs and demands full torque and speed | marks 1, 2, 4 |

**Turning: with the lightest and with the heaviest head** we'd fit. With a blocked clutch the light one is worse, because it gets faster: by hand about 54 N against 48.

**Turning: runs.** A, B, C1, C2, D and E, plus:

| | Clutch | What happens | Counts for |
|---|---|---|---|
| F | highest slip torque | program hangs at the speed where the cut-off trips, head hits the finger | marks 1, 2, 4 |
| G | highest slip torque | slow pressing as in E, with the power limit in the base bypassed | marks 1, 4 |
| H | highest slip torque | the same, with the power limit in the head bypassed | marks 1, 4 |

- **Never bypass both power limits at once.**
- **By hand, a blocked turning clutch fails run C2:** about 49 to 54 N, because the motor's capacitors still push for about 3 ms. A faster cut-off should bring that down.
- **If it's over 40 N, nobody gets near the head. The slip test at every start doesn't replace this mark.**

**Nodding: extra runs**
- **One balance spring taken out,** A and B again. By hand just under 40 N at 40 mm.
- **Power gone:** the supply is cut at both ends of the nod, all springs in and with one taken out, motor warm so its friction is lowest. The head has to stay put or land on the finger with at most 40 N.
- **Before all of this, without power:** rods of 4 and 25 mm through every gap between head and neck, over the whole nod.

**The turning clutch by itself, before it goes in:** new, worn, cold, warm, dry, and with a trace of grease on the lining. Over 0.63 Nm in any of these, it doesn't go in.

**Slip test at every start, both axes.** Check that it locks the axis with a clutch that's too weak, one that's too strong, a blocked one and a sensor stuck at zero. For nodding also with one spring taken out.

## Write down

Peak, stopping distance, time from fault to cut-off, and speed at contact, for every run, with the raw files. Also the parts' versions, temperature, voltage and limits.

The measured stopping distance and the ratio of peak to average replace the guessed ones. **Until then the average on paper has to stay under 20 N** (coordinator, 2026-12-22).

## What it doesn't answer

Children, a whole hand in the gaps at the chest, a robot that leans or lies, and nails or skin caught in narrow slots. Each needs its own answer.
