# Head on the desk: what a limit on the motors' supply can guarantee

**Proposal, on paper, 2026-12-22. By hand and with [`tools/desk_neck_model.rs`](tools/desk_neck_model.rs), nothing measured. Nothing gets drawn before hart, gryp and nogn agree on one split and the audit has read it.** For the desk only. On the robot nobody is within reach of a powered neck.

**Goal (audit, by the coordinator, corrected 2026-12-22):** 40°/s at most, held by hardware, on both axes. Turning may go to 60 if it pushes with 10 N at most. Steady push 15 N at most on paper, peak 40 N at most, measured. The nod has about 0.6 to 0.8 Nm to work with. All of it also with a hung program.

## Short answer

- **Turning: yes,** with a power limit, a low motor voltage and a speed cut-off.
- **Nodding: not with the supply alone.** Lifting the head with a warm motor takes the same power that gives about 0.6 to 0.7 Nm in a cold, stuck one. The head's own weight comes on top going down: about 1.0 Nm. **Something mechanical has to hold the nod's force, or the head gets balanced.**
- **At 48 V the peak isn't met with any limit,** because the motor's own capacitors push on by themselves.

## What a supply limit guarantees

- **Current: nothing.** A motor standing still turns a small supply current at 48 V into a large one in its winding.
- **Power: the highest torque standing still, with any program.** Torque needs winding current, and that always costs heat. So torque is at most √(power / 3.9 W per Nm²), for the coldest and best winding **[C]**.

| Power into one motor | 1 W | 1.5 W | 2 W | 3 W | 5 W | 45 W, today's limit |
|---|---|---|---|---|---|---|
| Torque at most, stuck, cold | 0.51 Nm | 0.62 | 0.72 | 0.88 | 1.14 | 3.4 |

- **It doesn't cover:**
  - speed: with little load a few watts are enough for far more than 40°/s
  - the energy in the motor's capacitors, below
  - the head's own weight, 0.32 Nm without a cell (hart)
  - the motor's electronics. What they draw comes out of the same power and **isn't known.** At these few watts that may be as much as the motor itself
- **The torque per ampere may be higher than listed.** Has to be measured.

## The motor's capacitors: why 48 V doesn't work

300 µF per motor assumed. A finger at 20 N per mm and a head of 0.01 kg·m² are hart's guesses. Touched at 40°/s, worst program:

| Limit | At | Steady | Peak, no capacitors | Peak at 20 V | Peak at 48 V |
|---|---|---|---|---|---|
| Turn, 1.5 W | 60 mm | 10 N | 22 N | 32 N | **58 N** |
| Turn, 3 W | 60 mm | 15 N | 29 N | 37 N | **61 N** |
| Nod down, 1.5 W, with weight | 80 mm | 12 N | 25 N | 35 N | **58 N** |
| Nod down, 1.5 W, with weight | 55 mm | **17 N** | 33 N | **43 N** | **70 N** |

- **So about 20 V for the neck motors on the desk.** RobStride lists the RS05 from 15 to 60 V. Whether it really runs well at 20 V has to be tried.
- **Opening the supply isn't enough at too much speed either.** From 40°/s the capacitors alone could take the free head to about 190°/s at 20 V, 470 at 48. **Emptied within about 1 ms it stays at about 50 at 20 V, 70 at 48.** So the cut-off has to empty them too, and trip a good bit below 40.

## Why the nod doesn't fit

| Lifting, winding warm, 40°/s | Needs | Allows cold and stuck | Going down, with weight |
|---|---|---|---|
| head as it is, no friction ring | 1.3 W | 0.58 Nm, 0.68 with 0.5 W of doubt about the electronics | **0.9 to 1.0 Nm** |
| half its weight balanced by a spring | 0.6 W | 0.38 to 0.53 Nm | **0.54 to 0.69 Nm** |
| with a friction ring of 0.4 Nm | 4.4 W | 1.07 to 1.13 Nm | 1.4 Nm |

- **Balancing the head helps most:** less power, less push downwards, and less fall without power.
- **A friction ring makes it worse,** as hart says.
- Without balancing, 15 N hold from about 67 mm away from the axis.

## Proposed split

| | Who | Why there |
|---|---|---|
| **About 20 V for the neck motors, 6 W at most for both together,** to be set once the electronics' draw is known. At a fixed voltage a plain current limit is a power limit | desk base, hart | only the desk needs it, so nobody has to switch modes. The robot stays as it is |
| **A second, separate cut-out in the base:** over about 24 V or too much power for too long: off, stays off | desk base, hart | a shorted converter would otherwise put 48 V through |
| **A limit for each axis:** turn about 1.5 to 3 W, nod about 1.5 W, plus the measured electronics | head, nogn | the pads are one pair. With only 6 W for both, one stuck motor gets all of it: 1.25 Nm |
| **Speed cut-off for each axis,** with its own sensor on the axis. Opens the supply and empties that motor's capacitors | circuit in the head, nogn. Sensors, gryp | base and supply can't see speed |
| **The nod's force: a mechanical limit, or balancing the head** | gryp | see above |

- **The head has to know the desk without a program:** `SEAT1` at the base's level **and** the motor supply under 24 V. If the two disagree: both motors off.
- **What changes here:** the nod lock clears its memory under 30 V today. On the desk that has to be a lower limit, still open.
- **Turning by hand and going down feed power back.** At 20 V the base's brake resistor needs new values (hart).

## First to be measured, before anybody draws

On one motor, Cam's EL05 for a first look, the RS05 for the figures that count. [BENCH.md](BENCH.md) row 138.
