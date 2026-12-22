# Head on the desk: what a limit on the motors' supply can guarantee

**Working basis (coordinator, 2026-12-22). The paper work on the split stops here, [BENCH.md](BENCH.md) row 138 decides.**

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

## First to be measured, before anybody draws

On one motor, Cam's EL05 for a first look, the RS05 for the figures that count. [BENCH.md](BENCH.md) row 138.
