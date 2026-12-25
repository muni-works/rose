# Head on the desk: what a limit on the motors' supply can guarantee

**Handed back on 2026-12-23: nogn only works on the carrier board now (Cam). New owner: open.** Last figures (`tools/desk_cutoff_model.rs usb`, clutch stuck, 500 µF, cut-off under 15.15 V, 75 N/mm, 1.5 ms): with **21 V** at the motors 41.8 N for the nod at 40 mm, 45.5 at 33 mm, 42.9 for turning at 55 and 74 mm. At 18.6 V 37.8, 41.1, 39.1 and 38.7. So 21 V is over 40 N everywhere.

**Working basis (coordinator, 2026-12-22). On 2026-12-23 the test of an EduLite on 20 V was dropped (Cam): RobStride's 15 to 60 V counts as given.** What the sheets don't say, the motor's capacitors, the electronics' draw at low voltage and what happens at the supply's limit, stays an assumption until there's an RS05. **The desk base belongs to skul since then,** with hart and the audit.

**hart, gryp and nogn agree on the split. The audit reads it next. [Turning gets a clutch as well](#answers-from-2026-12-22-evening) (audit).**

**Proposal, on paper, 2026-12-22. By hand and with [`tools/desk_neck_model.rs`](tools/desk_neck_model.rs), nothing measured. Nothing gets drawn before hart, gryp and nogn agree on one split and the audit has read it.** For the desk only. On the robot nobody is within reach of a powered neck.

**Goal (audit, `DECISIONS.md` on #261, `b565727e`):** 40°/s at most, held by hardware, on both axes. Turning may go to 60 if it pushes with 10 N at most. Steady push 15 N at most on paper, peak 40 N at most, measured. At the nod axis 0.6 Nm at most when the nearest closing spot is at 40 mm, 0.8 from 53 mm. Turning about 1 Nm. The push is gone within 0.5 s. Without power the head doesn't fall. All of it also with a hung program.

## Short answer

- **Turning: yes,** with a power limit, a low motor voltage and a speed cut-off.
- **Nodding: not with the supply alone.** Lifting the head with a warm motor takes the same power that gives about 0.6 to 0.75 Nm in a cold, stuck one. The head's own weight comes on top going down: about 1.0 Nm. **Something mechanical has to hold the nod's force, or the head gets balanced.**
- **At 48 V the peak isn't met with any limit,** because the motor's own capacitors push on by themselves.

## What a supply limit guarantees

- **Current: nothing.** A motor standing still turns a small supply current at 48 V into a large one in its winding.
- **Power: the highest torque standing still, with any program.** Torque needs winding current, and that always costs heat. So torque is at most √(power / 3.2 W per Nm²), for the coldest and best winding **[C]**.

| Power into one motor | 1 W | 1.5 W | 2 W | 3 W | 5 W | 45 W, today's limit |
|---|---|---|---|---|---|---|
| Torque at most, stuck, cold | 0.56 Nm | 0.68 | 0.79 | 0.97 | 1.25 | 3.8 |

- **It doesn't cover:**
  - speed: with little load a few watts are enough for far more than 40°/s
  - the energy in the motor's capacitors, below
  - the head's own weight, 0.32 Nm without a cell (hart)
  - the motor's electronics. What they draw comes out of the same power and **isn't known.** At these few watts that may be as much as the motor itself

## The motor's capacitors: why 48 V doesn't work

300 µF per motor assumed. A finger at 20 N per mm and a head of 0.01 kg·m² are hart's guesses. Touched at 40°/s, worst program:

| Limit | At | Steady | Peak, no capacitors | Peak at 20 V | Peak at 48 V |
|---|---|---|---|---|---|
| Turn, 1.5 W | 60 mm | 11 N | 23 N | 34 N | **62 N** |
| Turn, 3 W | 60 mm | **16 N** | 31 N | 40 N | **65 N** |
| Nod down, 1.5 W, with weight | 80 mm | 13 N | 26 N | 37 N | **62 N** |
| Nod down, 1.5 W, with weight | 55 mm | **18 N** | 34 N | **45 N** | **74 N** |

- **So about 20 V for the neck motors on the desk.** RobStride lists the RS05 from 15 to 60 V. Whether it really runs well at 20 V has to be tried.
- **Opening the supply isn't enough at too much speed either.** From 40°/s the capacitors alone could take the free head to about 190°/s at 20 V, 470 at 48. **Emptied within about 1 ms it stays at about 50 at 20 V, 70 at 48.** So the cut-off has to empty them too, and trip a good bit below 40.

## Why the nod doesn't fit

| Lifting, winding warm, 40°/s | Needs | Allows cold and stuck | Going down, with weight |
|---|---|---|---|
| head as it is, no friction ring | 1.3 W | 0.64 Nm, 0.75 with 0.5 W of doubt about the electronics | **1.0 to 1.1 Nm** |
| half its weight balanced by a spring | 0.6 W | 0.42 to 0.58 Nm | **0.58 to 0.74 Nm** |
| with a friction ring of 0.4 Nm | 4.4 W | 1.18 to 1.24 Nm | 1.5 Nm |

- **Balancing the head helps most:** less power, less push downwards, and less fall without power.
- **A friction ring makes it worse,** as hart says.
- Without balancing, 15 N hold from about 70 mm away from the axis.

## Proposed split

| | Who | Why there |
|---|---|---|
| **About 20 V for the neck motors, 6 W at most for both together,** to be set once the electronics' draw is known. At a fixed voltage a plain current limit is a power limit | desk base, hart | only the desk needs it, so nobody has to switch modes. The robot stays as it is |
| **A second, separate cut-out in the base:** over about 24 V or too much power for too long: off, stays off | desk base, hart | a shorted converter would otherwise put 48 V through |
| **Two separate limits in series for each axis,** each with its own measuring: turn about 2.5 W, nod about 1 W, plus the measured electronics. Still at the limit after 0.5 s: off, stays off | head, nogn | the pads are one pair. With only 6 W for both, one stuck motor gets all of it: 1.37 Nm |
| **Speed cut-off for each axis,** with its own sensor on the axis. Opens the supply and empties that motor's capacitors | circuit in the head, nogn. Sensors, gryp | base and supply can't see speed |
| **The nod's force: a mechanical limit, or balancing the head** | gryp | see above |

- **The head has to know the desk without a program:** `SEAT1` at the base's level **and** the motor supply under 24 V. If the two disagree: both motors off.
- **What changes here:** the nod lock clears its memory under 30 V today. On the desk that has to be a lower limit, still open.
- **Turning by hand and going down feed power back.** At 20 V the base's brake resistor needs new values (hart).

## The audit's four questions

**From RobStride's sheet, by gryp:** 2.72 Ω between two wires, the torque per ampere behind gryp's 7 W per (Nm)², 15 to 60 V. **Assumed:** winding at 10 °C and 10 % low, 10 % more torque per ampere than listed, no loss in gears and electronics, 300 µF, 0.01 kg·m², 20 N per mm.

1. **Most torque at a given power:** standing is the worst case for a motor that pushes, it only gets less when turning. **Except when somebody pushes the head back:** then the hand feeds power in.

| Power | Pushed back at 40°/s | Standing | 20°/s | 40°/s |
|---|---|---|---|---|
| 1 W | 0.68 Nm | 0.56 | 0.51 | 0.46 |
| 2.5 W | 1.00 Nm | 0.88 | 0.83 | 0.78 |
| 6 W | 1.48 Nm | 1.37 | 1.32 | 1.27 |

2. **Yes, a limit per axis is needed.** And it has to block backwards, so one motor can't use the other one's capacitors.
3. **The capacitors:** 0.06 J per motor at 20 V, 0.35 J at 48. At 20 V that holds 1 Nm for about 19 ms, 5.5 Nm for 0.6 ms. The peaks are in the table above. The limit doesn't act on them at all, only the speed cut-off empties them. Behind my limit I put 10 µF at most, that's 0.002 J.
4. **Low voltage:** at a fixed current the power falls with it, so less force. Too low: the motor lets go, so the head has to stay up without it. **Too high:** at 24 V 10 % more torque than at 20, above that the base's cut-out. **One limit shorted:** the second one in series still holds. **The base's 6 W alone wouldn't:** 49 N at 60 mm turning. The start test checks each limit alone.

**With the head fully balanced** 1 W at the nod gives 14 N steady and 39 N peak at 40 mm. Half balanced 45 N at 40 mm and 39 at 53. Not balanced it doesn't fit at either. All of it hangs on the assumptions above.

## Answers from 2026-12-22, evening

**Decided by the audit:** the head's weight counts in the push. One failed part may lift one limit if a second one holds by itself, they share no part, supply or signal, and every start tests each alone. **Never over 50°/s, everything included,** better a trip at 30, final only once the real head is weighed and swung. **48 V is out for the desk.** Turning: outermost point at 74 mm (skul), so 1.1 Nm at 40°/s at most, 0.7 at 60.

**gryp takes:** centring spring that carries the whole weight (at most about 0.1 Nm left over), slip clutch at the nod, 0.26 to 0.50 Nm, places for the sensors, end stops for turning. **hart:** what the base's supply has to do: 20 V, clamp at about 22, off over 24, 6 W, which also has to start both motors. **nogn:** two limits in series per axis, cut-off, the base's circuit. An upright head weighs in with only 0.18 Nm at 20° (hart), not 0.32.

**Turning, before the cut-off acts.** The tables above only count from the moment it acts. Until then a program that has gone wrong can put the motor's own capacitors into the head, far more than the power limit lets through. Worst program, 300 µF at 20 V, then emptied with 0.1 ms (hart: 0.3 Ω) **[C]**:

| Highest speed, head of 0.01 / 0.0056 kg·m² | cut off after 1 ms | 2 ms | 2.7 ms | 5 ms |
|---|---|---|---|---|
| nod, trip at 25°/s, clutch 0.5 Nm, 0.1 Nm of weight | 30 / 33 | 33 / 39 | **35 / 44** | 43 / 58 |
| the same, clutch stuck | 50 / 70 | 61 / 88 | 66 / 98 | 82 / 124 |
| turn, trip at 30°/s, no clutch | 55 / 74 | 65 / 92 | **71 / 102** | 87 / 129 |
| turn, trip at 30°/s, clutch 0.7 Nm | 35 / 39 | 39 / 46 | 42 / 51 | 51 / 68 |

- **The nod stays under 50** within the 3 ms, as long as the clutch slips. So every start has to show that it does.
- **Turning without a clutch doesn't, not even after 1 ms.**
- **Decided (audit): turning gets a clutch, 0.7 Nm at most, scatter included.** gryp plans 0.45 Nm, 0.32 to 0.63 with a guessed scatter. The power limit stays at 1.5 W, **0.62 Nm stuck at most,** as the second layer. The slip test at every start covers both axes. If the electronics draw so much that 0.62 can't be held (row 138): tell the audit first.

| Turning with gryp's inertia, trip at 30°/s, 2.7 ms, at 74 mm | 0.0026 kg·m² | 0.0041 |
|---|---|---|
| no clutch | 176°/s, 32 to 52 N | 125°/s, 30 to 48 N |
| clutch 0.62 Nm | 71°/s, 21 to 28 N | 56°/s, 21 to 27 N |
| clutch 0.7 Nm | **76°/s,** 23 to 30 N | 59°/s, 23 to 30 N |

  The two forces are for a finger of 20 and 75 N per mm. The audit allows 75°/s for a few ms and 30 N here (gryp), so 0.7 Nm is right at the edge, 0.62 fits.
- **Is 1.23 W (0.62 Nm cold) enough to turn?** Yes, just: 0.35 Nm at 40°/s take 0.94 W with a warm motor, and standing it still has 0.46 Nm. Electronics not included.

**One design (hart, `HEAD_LFP.md` 6b on #221). nogn's part: yes,** except turning without a clutch.

- **Speed sensor on the head instead of one on each axis:** agreed. When the head nods, the turning sensor leans with it and sees up to 9 % less at 25°, so that threshold is set lower by that. Turning the base quickly by hand also trips it, that's the safe side.
- **Threshold for the start test:** it's fixed by resistors. The test only adds a signal on top of the sensor's. So a fault there can only make it trip too early, never too late. It needs one such signal for each direction, and the test also has to show that it's gone again.
- **Base lifted or leaning, switches in the feet in series:** goes into the base's circuit. One that's stuck closed: hart proposes that a chip in the base reads each one, and all have to open when it's lifted. The audit decides.
- **Both cut-outs over 24 V, the base's and the head's, get tested separately at every start,** otherwise they only count as one (audit).

**gryp's nod, 0.34 Nm at the winding:** 0.8 W at 20°/s, 0.9 at 40, plus electronics. Cold and stuck that gives 0.49 to 0.53 Nm, up to 0.66 with 0.5 W of doubt about the electronics. The clutch then holds it at 0.50.

**The 20 V supply fails and lets 48 V through:** the base's separate cut-out opens over 24 V. My limits let through so little that a motor's 300 µF take several ms to get from 20 to 24 V. If the cut-out fails too, the head switches both motors off by itself: seat says desk, supply over 24 V. To be shown on the bench with the converter shorted.

**No torque without power, so the head must not fall:** gryp's spring does that. **Without the spring this split isn't allowed.**

## Clutch stuck and program wrong: is 1.5 ms possible, and enough? (audit, 2026-12-22)

By hand with [`tools/desk_cutoff_model.rs`](tools/desk_cutoff_model.rs), nothing measured. 300 µF at 20 V assumed, the motor with the most torque per watt, no loss in the gears. The worst program found among those tried, not proven to be the worst there is: it presses at just under the trip speed, then asks for everything.

**Possible: yes on paper,** if noticing and switching take 0.8 ms at most.

| Part | Time | Where from |
|---|---|---|
| filter behind the rate sensor, 1,000 Hz | 0.16 ms | calculated |
| delay inside the sensor | 0.1 to 0.3 ms | **guess, its sheet hasn't been read** |
| comparator and latch | 0.02 ms | guess |
| both switches open | 0.05 ms | guess |
| capacitors emptied through 0.3 Ω | 0.1 ms to a third, 0.2 to a tenth | calculated, leads and plug not included |
| current in the winding | 0.3 ms to a third, 0.9 to a twentieth | from RobStride's EL05 sheet: 0.813 mH, 2.72 Ω. The RS05 manual gives neither |

- **Noticed and switched after 0.4 to 0.8 ms acts like full torque for about 1 to 1.6 ms.** The last twentieth is gone after about 1.5 to 1.9 ms.
- **A sensor with 160 Hz (CRM100/200) is out:** 1 ms for its filter alone.
- With 0.8 ms the filter may go down to about 400 Hz, if knocks at the housing make it trip.

**Enough: for turning yes, for the nod at 40 mm no.** Highest speed, and force on a finger of 20 / 75 N per mm:

| Clutch stuck | 1.5 ms | 2 ms | 3 ms |
|---|---|---|---|
| turn 0.0026 kg·m², 74 mm | 141°/s, 22 / **34** N | 157, 22 / 38 | 183, 23 / **44** |
| turn 0.0041, 74 mm | 101, 22 / 34 | 111, 22 / 34 | 129, 22 / 39 |
| nod 0.0056, 40 mm | 99, 33 / **44** | 106, 33 / 44 | 117, 33 / 44 |
| nod 0.01, 40 mm | 72, 33 / **45** | 75, 33 / 45 | 82, 33 / 45 |
| nod 0.0056, crown, 100 mm | 98, 20 / 36 | 105, 20 / 39 | 116, 23 / 43 |
| nod 0.01, crown, 100 mm | 71, 21 / 35 | 75, 21 / 37 | 81, 21 / 40 |
| *turn 0.0026, clutch 0.63 Nm* | 51, 12 / 15 | 58, 12 / 15 | 72, 12 / 17 |
| *turn 0.0041, clutch 0.63 Nm* | 43, 13 / 17 | 48, 13 / 17 | 56, 13 / 17 |

- **At the nod no cut-off by speed helps.** The program can press slowly with the capacitors, always under the trip speed. That alone gives 42 N at 40 mm, 31 when turning.
- **What helps there is less energy in the motor's capacitors.** On 75 N per mm, 1.5 ms:

| Motor's capacitors | 300 µF | 250 | 200 | 150 | 100 |
|---|---|---|---|---|---|
| nod, 40 mm, 20 V | 44 to 45 N | 43 to 44 | 41 to 42 | **38 to 40** | 36 to 38 |
| nod, 40 mm, 16 V | 40 to 42 N | 39 to 40 | 37 to 39 | 36 to 37 | 33 to 35 |

- **So the first thing to know is the real capacitor.** That's part A of the bench procedure (row 138), without power. **300 µF is only a guess.** Row 139 measures the time.
- 16 V leaves only 1 V over RobStride's lower limit.
- The other ways: nothing that closes on a finger nearer than about 45 to 50 mm at the nod, a softer cover (at 20 N per mm it's 33 N), or a second clutch.

**Turning, checked again with any program (audit's question):** 16 pieces of torque in both directions, own lengths, any start and distance to the finger, searched at random and from a slow press. Finger of 75 N per mm, 300 µF.

| Turning, clutch stuck | gone after 1.5 ms | 2 ms | 3 ms | 1.5 ms, touched between trip and cut-off |
|---|---|---|---|---|
| 0.0026, 74 mm | **34 N** | 38 | 44 | 34 |
| 0.0041, 74 mm | **34 N** | 34 | 40 | 31 |
| 0.0026, 45 mm | **40 N** | 40 | 45 | 34 |
| 0.0041, 45 mm | **41 N** | 41 | 41 | 31 |

- Each figure is the higher one of this search and the simple programs above. For 45 mm at 2 and 3 ms only this search and the simple programs at 1.5 ms were run.
- **A hit just before the cut-off is in there,** with the motor still pushing. The audit's higher sum has the push going on for good, that would need the cut-off to fail.
- **At 45 mm the slow press alone gives 38 N,** so 40 isn't held there with 300 µF. With 250 µF it's 38 to 39, with 150 it's 33 to 34. The capacitor decides here too.
- A random search finds bad programs, it doesn't prove there's no worse one.
- **Corrected 2026-12-23:** the search gave an empty capacitor full torque for one step now and then. Its forces came out too high, never too low. Only one figure in this table changed, by 1 N.
- **With the capacitors at the clamp's 22 V instead of 20:** 37 N at 74 mm and 39 N at 55 mm. So at 55 mm only 1 N is left.

**Decided (audit), turning:** 34 N at 74 mm is enough on paper, the 6 N to 40 are room for a worse program. The hit test decides. **Until the capacitor is known, nothing that catches or closes on a finger within 55 mm of the turning axis,** 45 mm again at 150 µF or less.

**Decided (audit): no exception for the nod.** First the capacitor gets measured. About 100 µF or less: fits. More: first the shape, nothing that closes on a finger within 50 mm of the nod axis, with a lower voltage if the motor starts on 16 V. A second clutch last. A soft cover alone doesn't count. **Until then nothing more on paper.**

## Nod with a stuck clutch, once more with a larger capacitor (audit, 2026-12-23)

**The nod gets one clutch and 16 V (audit; gryp has no room for a second one).** Same model, `nod` and `knobs`. Capacitors at the clamp's voltage, not the supply's (hart): 18 V for 16, 22 V for 20. **So the 44 to 45 N further up were too low, it's 46 to 47.** Highest force on 75 N per mm, cut-off after 1.5 ms, simple programs and any program, the higher one, both inertias:

| Motor's capacitors | 20 V, 40 mm | 20 V, 46 mm | **16 V, 40 mm** | **16 V, 46 mm** |
|---|---|---|---|---|
| 100 µF | 37 to 39 N | 34 to 36 | 35 to 36 | 32 to 34 |
| 150 | 40 to 41 | 37 to 39 | 37 to 39 | 34 to 36 |
| 300 | 46 to 47 | 43 to 45 | **42 to 44** | **40 to 41** |
| 500 | 52 to 53 | 49 to 50 | **47 to 49** | **45 to 46** |
| 1,000 | 63 to 64 | 60 | **56 to 57** | **53 to 54** |

**16 V alone isn't enough from 300 µF on.** What helps, at 16 V, for 300 / 500 / 1,000 µF:

| Change | 40 mm | 46 mm |
|---|---|---|
| none | 44 / 49 / 57 N | 41 / 46 / 54 |
| 1.0 W instead of 1.5 | 42 / 47 / 56 | 39 / 44 / 53 |
| 0.5 W | 39 / 45 / 54 | 37 / 43 / 52 |
| cut-off at 15°/s instead of 25 | 38 / 42 / 50 | 35 / 39 / 47 |
| cut-off at 10°/s | 35 / 38 / 45 | 32 / 36 / 42 |
| **undervoltage cut-off at 15.3 V** | 38 / 43 / 51 | 36 / 40 / 49 |
| **undervoltage and 15°/s** | **34 / 38 / 46** | **33 / 37 / 44** |

- **Undervoltage cut-off, proposed:** whoever presses with the energy in the capacitors has to lower their voltage. If the hardware switches off for good at 15.3 V, only what's between 18 and 15.3 V is there for the slow press, 28 % of it. The rest only works during the last 1.5 ms. Not drawn.
- **1,000 µF doesn't get under 40 N with any of these.** No upper limit found in RobStride's papers. **Guess only:** the capacitors have to stand 60 V, and 1,000 µF for that need several cm³, in a motor 41 mm across that weighs 191 g. That makes 1,000 unlikely, it proves nothing about 300 or 500.
- **A lower voltage doesn't go any further,** the motor needs 15 V.
- **Condition for all of this: once the motor is off, the leftover weight (up to 0.1 Nm) doesn't move the head.** If it falls on after the cut-off, the finger gets 43 to 60 N, whatever the capacitors are. The motor's gear drags with about 0.13 Nm (0.14 A without load, RobStride). Whether that's there with a clutch that slips easily or a worn gear, and when the head is already moving, has to be measured.
- Nothing measured. The finger is a spring without loss, the gears lose nothing.

**Does 16 V dip under 15 when the motor starts?** Steady at least 15.7 V at the converter (hart). **As soon as my power limit acts, yes:** 300 µF give 3.3 mJ on the way from 16 to 15.3 V, so 1 W too much lasts about 3 ms. **So the motor's own current limit has to stay below my limit in normal use.** That's a program, so it only avoids false trips. The hardware has to be safe without it. Between 15.7 and 15.3 V there's little room for leads and tolerance, to be worked out with hart.

**Afterwards it stays off:** the nod lock only takes a person's buttons, and only while the motor's supply is under 10 V. Then the start test runs again. **But that's still at 30 V, the robot's value.** On the desk the same threshold has to be the 15.3 V. Not drawn. In the lock's model since 2026-12-23.

### Values decided on 2026-12-23 (audit, hart)

**Supply 16.2 V ±1 %, clamp 17.0 V ±2 % (17.35 at most), cut-out behind it 18.2 V (18.6 at most), undervoltage cut-off in the head 15.3 V ±1 %, speed cut-off of the nod 15°/s. Designed for 500 µF in each motor.** Pass: 38 N, with a failed clamp 40 N. Once an RS05 is here its capacitance gets measured without power, over 500 µF it goes back to the audit.

Clutch stuck, program hung, 500 µF, 75 N per mm, cut-off at its lowest (15.15 V), torque gone 1.5 ms after either trip. Higher one of both inertias and both searches, mode `desk`:

| | clamp works, 17.35 V | clamp failed, 18.6 V | |
|---|---|---|---|
| **nod, 40 mm, 15°/s,** 0.05 Nm of weight (the new limit) | **36.0 N** | **37.8** | passes |
| the same with 0.1 Nm | 37.5 | 39.3 | passes |
| turn, 74 mm, 30°/s | 37.7 | 39.8 | passes, 0.2 to 0.3 N left |
| **turn, 55 mm, 30°/s** | **38.6** | **40.7** | **fails** |
| **turn, 55 mm, 25°/s** | 37.3 | 39.1 | passes |
| turn, 74 mm, 25°/s | 36.5 | 38.7 | passes |
| turn, 55 mm, 20°/s | 35.7 | 37.6 | passes |

- **The 1.5 ms have no room left.** With 2 ms the nod gives 37 to 39 N and turning at 25°/s 40.5, so over. That goes for both trips, undervoltage too: noticing and switching 0.8 ms at most, a filter of about 0.5 ms at most. **A longer dip trips it.**
- **How far does the motor's supply fall meanwhile?** It starts at 15.15 V at worst. After 1 ms by hand, with 1 W too much: 15.02 V at 500 µF, 14.93 at 300. During a slow press at 38 N (about 7.5 W too much): 14.1 and 13.4 V. A hung program asking for everything empties the capacitors. **So it can go under 15 V for a moment, then it's off for good.** The audit accepts that.
- **±1 % for the threshold, temperature and ageing included:** by hand possible, without reserve: reference 0.5 % over temperature and life, two 0.1 % resistors with their drift 0.3 %, comparator 0.1 to 0.2 %. No part chosen.
- **The head reports the motor supply's voltage at its contacts** and keeps the last value when the undervoltage cut-off trips (hart). Worn contacts then show.
- **Start test:** measures the threshold and compares it with the place the head sits in, neck or desk. No match: not enabled (audit). In the rules and the model since 2026-12-23, see [U37_NOD_LOCK.md](U37_NOD_LOCK.md).

**Nod with a finger at 33 mm (audit: skul's new underside of the head presses there at 15° to the side),** same values, pass at 40 N:

| Leftover weight 0.05 Nm (0.1) | clamp works, 17.35 V | clamp failed, 18.6 V |
|---|---|---|
| **clutch stuck, 15°/s** | **39.3 N** (41.0) | **41.1** (42.9) |
| clutch stuck, 12°/s | 37.4 (39.1) | 40.2 (41.0) |
| **clutch stuck, 10°/s** | 36.8 (38.5) | **38.6** (40.3) |
| clutch works at 0.60 Nm, 15°/s | 27 (28) | 27 (28) |

- **At 15°/s only the case with the working clamp passes,** with 0.7 N left. **Decided (audit): 15°/s stays, about 10 planned.** The failed clamp doesn't count at 33 mm, because the clutch gets checked by hand before every session near people. Leftover weight at most 0.04 Nm with all four springs, drag at least 0.10 Nm, warm and moving.

**Broken front spring, clutch fine, motor off (audit's question):** the head sinks by itself. gryp's new springs of 2026-12-23 for 0.916 kg: one missing in front gives 0.102 Nm at 19° back, 0.065 level, 0.012 at 20° down. Drag constant, no other loss, starting at 15°/s, the finger where it hits hardest. 33 and 40 mm give the same within 1 N:

| Leftover weight | drag 0.08 Nm | drag 0.10 | drag 0.13 |
|---|---|---|---|
| 0.005 Nm (gryp, by hand) | 23 N | 9 | 7 |
| 0.02 | 36 | 19 | 7 |
| 0.04 (gryp, with tolerances) | **52** | **36** | 12 |
| 0.05 (the limit) | **59** | **44** | 19 |

**Decided (audit, 2026-12-23): turning cut-off 25°/s everywhere, planned speed about 20. The 1.5 ms are a limit, measured on the shaft of the first board. With any one spring unhooked at most 0.04 Nm may be left after the motor's drag, at every angle, warm, measured on every finished head.** The drag's own limit is dropped.

**Is 0.04 Nm enough? With gryp's springs yes, by itself no.** What counts is the energy over the whole way, not the peak:

| Torque left after the drag | Force at 40 and 33 mm |
|---|---|
| gryp's curve, 0.04 at its peak | **34 N** |
| gryp's curve, 0.045 at its peak | 38 N |
| 0.04 over 12° of the way, nothing elsewhere | 37 N |
| **0.04 over the whole 39°** | **65 N** |

- **So a second figure is needed (proposed): added up over the way it may be at most 8 mJ,** measured every 5°. gryp's curve has 7.2 mJ at 0.04. With a flat curve that's 0.012 Nm.

- **With the new springs 0.04 Nm of leftover and 0.10 Nm of drag stay under 40 N,** 0.05 and 0.10 don't. The drag has to be there warm and while moving.
- With gryp's older, stronger springs it was 59 N at 0.05 and 0.10.
- With all four springs whole the head stays where it is. A broken rear spring gives 7 N at these values.

## Angle sensor behind the clutch (hart, 2026-12-22, checked, not drawn)

**Decided (audit): TMAG5170 for the nod may be drawn, once its place is settled with gryp. For turning a sensor too, the kind after row 140, until then the turn motor stays unplugged. No limit in hardware may depend on the angle.**

**Candidate: TI TMAG5170** (SBASAF4, September 2021), 8 pins, 2.3 to 5.5 V, 3.4 mA, SPI. It measures the field in three directions and works out the angle. TI's example: 2.1° at worst over temperature, about 1° after adjusting. Magnet, play and stray fields come on top.

- **Nod: fits on paper.** Chip about 1.1 mm, board 0.8, gap 1.0: 2.9 of gryp's 3.5 mm, if the magnet sits flush in the axle's end. gryp's tolerances: 0.85 mm at worst with the board on the head's shell, that doesn't fit. **Board screwed to the nod's bearing holder: 0.55, fits into the 0.6 left.**
- **Gap:** a magnet of 6 × 2.5 mm gives about 180 to 110 mT at 0.45 to 1.55 mm **[C]**, inside the A2 version's 300 mT range. The angle comes from the ratio of two directions, so the gap itself hardly changes it. The chip measures 0.32 mm below its top (TI, figure 7-2), that comes on top.
- **Off-centre** ([`tools/nod_angle_model.rs`](tools/nod_angle_model.rs), over ±25°): 0.35 mm, gryp's worst case, costs 0.1 to 0.25°. 0.6 mm costs up to 0.7°. **So ±2° at the stop can stay.** The measuring point isn't in the middle of the chip: that point has to face the axle, not the chip's outline.
- **Magnet in a sleeve that isn't magnetic,** 1.5 mm behind it to the steel axle (gryp): costs about 10 % of the field, that's enough. No steel beside the magnet, that isn't in the model.
- **Plausible at the stop: ±2° nod, ±3° turn** (gryp, proposed). The chip's part at the nod is 2.1° at worst unadjusted, so it has to be adjusted to about 1°. Then 1° is left for magnet, play and rubber.
- **Turn: can't be said on paper.** The steel 1 to 2 mm beside the ring bends the field. The part that stays the same in every position can be taken out with a table. The part that comes from the motor's own magnets turning can't. Row 140. Otherwise a resistance track, or a printed code read by light. Steel doesn't disturb either.
- **A chip with a magnet field sensor can't tell the magnet from another field.** It has no protection against stray fields.
- **Pins:** three shared wires and one more for each chip, 5 of `U37`'s 15 spare ones. Six wires to each chip.

| Fault | Who notices |
|---|---|
| wire broken, chip dead, message damaged | checksum on every message, or no answer |
| value frozen | the chip's counter (3 bits) stands still |
| Hall element or converter wrong | the chip's own tests, if switched on |
| magnet lost or far away | the chip gives the field's strength too, the program has to compare it |
| **magnet turned or loose, other magnet nearby** | **only a comparison:** stop, rate sensor, motor |

**What gets past both checks (stop, and rate sensor while moving):**
1. **The magnet slips while the head stands still.** With power on it shows as a jump without movement, if the program looks for that. With power off only the next run to a stop finds it. **So after a start it's not "known" before the slip test.** The sensor only allows a slow, short way there.
2. **An error smaller than the tolerance,** about 2 to 3° with 0.7° of play in the stops. A guess.
3. **A field that's right at one stop and wrong in between.** Checking both stops finds more of these, not all.
4. **A slow creep under what the rate sensor sees.** Motor and angle then drift apart: clutch or magnet, that can't be told apart. Both count as "slipped".

**Seeing a slip against the motor's angle:** from about 3 to 5° on, a guess. Play in the gears isn't known.

## First to be measured, before anybody draws

On one motor, Cam's EL05 for a first look, the RS05 for the figures that count. [BENCH.md](BENCH.md) row 138.
