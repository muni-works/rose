# Neck motor board: one page before anything is drawn

> **RETIRED on 2026-12-23. Cam has deleted this board. Nothing here gets drawn, built or bought.** Kept for its figures only. What can take over its jobs without a new board: "Without this board" right below.

## Without this board (hart, by hand, 2026-12-23, for gryp, skul, nogn and audit)

Shortest lever 31 mm for nodding, 55 for turning. Finger 75 N per mm, leftover weight 0.04 Nm. Nothing measured, clutch figures from gryp. The gear's and the motor's own drag aren't in it.

**What a finger feels, nodding:**

| what fails | force |
|---|---|
| nothing: clutch 0.36 Nm, 10°/s | about **27 N** |
| program asks for everything, clutch at 0.36 slips, speed held at 25°/s | about **31 N** |
| the same, but the clutch has worn or stuck up to 0.50 | about **39 N** |
| the same with 0.36, **and nothing limits the speed:** free swing over 30° first | **up to about 190 N,** a short hit |
| **clutch stuck, but the motor's own current limit holds at 0.36 Nm,** 25°/s | about 31 N |
| **clutch stuck and the motor pushes with all it has (5.5 Nm)** | **about 180 N standing, up to 350 for a moment** |

**So the clutch alone isn't enough. It limits the force, but not the swing. The speed needs its own limit.**

| job of the board | who can do it instead | what's left |
|---|---|---|
| **lower voltage** | **nobody needs to.** The motor takes 15 to 60 V by its sheet, so 20 V on the desk and 48 V on the robot go straight in. It only helped with a stuck clutch | with a stuck clutch the motor has its full force |
| **power limit** | **mechanics: clutch set by measuring, 0.30 to 0.36 Nm.** Second: the motor's own current limit, set and read back at every start | the motor's limit is a setting. A hung program can't undo it by just hanging, one that writes nonsense can |
| **speed cut-off** | **mechanics: a rotary damper between head and neck,** on the head's side of the clutch. **About 0.4 Nm at 25°/s** (0.9 Nm per rad/s; the first version said 0.9 Nm, wrong, found by skul) holds the speed there with the clutch slipping. At 10°/s it costs about 0.16 Nm. Second: the motor's own speed limit | no such damper found yet, size and wear unknown. Without it the 190 N hit hangs on the motor's setting alone |
| **stuck clutch** | **mechanics: a second slip clutch in series,** or the slip test at every start by the program, with the angle sensor on the head's side | two clutches: both have to stick. Test only: up to a whole day unnoticed |
| **latch switch** | on the robot nerv already cuts port 6 through `SEAT1`. On the desk a switch and one transistor in the motors' supply on nogn's main board, about 5 parts | one transistor stuck on isn't noticed without a test |

**What I'd do, in this order:**
1. Clutch 0.30 to 0.36 Nm, each one measured.
2. The motor's own current and speed limits, read back at every start.
3. Look for a damper. If it fits, the head is gentle without any electronics.
4. Second clutch only if audit wants the stuck clutch covered while it runs. One clutch with the start test leaves the 180 to 350 N for that case.
5. Softer edges help the hit, not the standing force. At 20 instead of 75 N per mm the swing's 190 N become about 105.

**First robot:** adults only, nobody within 1.5 m, so all of this decides nothing there. It counts for the desk head. **Turning isn't calculated here.** The longer lever helps, the wider swing doesn't.

2026-12-23, hart. **On paper only: nothing drawn, simulated as a circuit, measured or ordered.** audit has read the first version (`8aae950d`): **the circuit may be drawn, no layout yet.** What changed since then is marked *(new)* and not read yet. The rules are in `DECISIONS.md` (#271). It feeds the head's two neck motors (RS05) and stops them. The computer board is nogn's.

## The idea

**The motors get 16.2 V everywhere, on the desk and on the robot.** Then there is one set of limits and one threshold, and mistaking the robot for the desk can't make the head stronger.
**Agreed for the first robot by audit, the coordinator and gryp** (2026-12-23); rose and nerv are told. Price: there too the head only moves at about 10°/s nodding and 18°/s turning.

```
 desk 20 V ──┐
             ├─ fuse, blocking ── converter ──┬─ power limit ── switch ──┬── NOD motor
 robot 48 V ─┘   diode            16.2 V      │                          └ short-circuit switch 0.3 Ω
                                              └─ power limit ── switch ──┬── TURN motor
   sees up to 58 V, 94 in a fault    clamp and fuse if the converter     └ short-circuit switch 0.3 Ω
                                     shorts; all built for 100 V

 two rate sensors ─ too fast ──────┐
 motor voltage ──── too high ──────┤ each one directly on BOTH stop lines:
 motor voltage ──── too low ───────┤   A = both switches open     B = both motors shorted
 latch switch ───── pressed ───────┘   each line keeps its own memory
 small chip: may only allow, and only while it keeps pulsing. It can't override a stop.
```

## 1. How does it know the speed? (audit's hardest point)

**From two rate sensors on this board, in the head, behind the clutches.** They measure what the head really does. No motor, angle or program is asked.

- **Candidate: Analog Devices ADXRS642,** analogue output, one per axis. Its sheet (Rev. A): 7 mV per °/s, up to 2,000 Hz, drift ±1°/s and ±2 % over temperature, both only typical figures, with built-in self-test.
- **Fixed thresholds by resistors, both directions:** nod 13.5°/s, turning 21. With ±1.3 and ±1.5°/s of error that stays under 15 and 25, and the planned 10 and 18 still pass (audit and gryp agree). **Every board gets its zero and thresholds checked on a turntable.**
- When the head nods, the turning sensor leans with it and reads up to 9 % low. So at full nod the head may really turn at up to about 24.7°/s before it trips, still under 25.
- **Dead or stuck sensor:** its self-test moves the output by about 45°/s, more than the threshold. Every start does it in both directions, and the real circuit has to trip. **Between two starts the program compares: motor turns, sensor says nothing = stop** (audit). It costs no part.
- **On the robot the sensors also see the body turn.** Fine in the support. When it walks, that trips too early, on the safe side. Later work.

## 2. Four protections

| | too much voltage | too little | too fast | latch pressed |
|---|---|---|---|---|
| **limit** | 17.0 V ±1 % | 15.3 V ±1 % | 15 and 25°/s | switch opens |
| **measured by** | comparator with its own reference, one per motor | the same chip, second half | two rate sensors, four comparators | one contact, closed = may run |
| **if that part fails** | converter still holds 16.2 V. Needs a second fault to matter | slow press from the motor's capacitors gets possible, only with a stuck clutch | the clutch still slips | force stays limited to 40 N (audit accepts one switch) |
| **broken wire or no supply** | stop | stop | stop | stop |
| **found by** | start test: raises its input to 17.2 V | start test: lowers its input to 15.1 V | start test: sensor's self-test, both ways | somebody presses it once a month |

- **Converter: ±2 % is enough here, not ±1.** The candidate has ±1.5 % of its own, so 15.9 to 16.5 V with its resistors. The two limits start at 15.45 and 16.83, and no plug sits between them any more. audit agrees.
- **Comparator candidate: [TI TPS3700](https://www.ti.com/lit/ds/symlink/tps3700.pdf),** 397 to 403 mV, so ±0.75 %. With 0.1 % resistors both limits come out at about ±1 %, **no reserve.** Too high and too low share one chip, one chip per motor, both halves tested at every start (audit agrees).
- **Shares nothing with the converter:** it's fed from the computer board's 5 V, with its own reference. If the 5 V goes, both lines stop by themselves.
- **The two ways of stopping:** switch A failed shut: B still wins, because the converter gives 1.75 A at most, half a volt across 0.3 Ω. **B failed: A alone isn't fast enough,** the motor's capacitors go on pushing. Then only the clutch is left, so every start tests both, on each motor alone.
- **One power limit per motor,** 1.5 W plus what the motor's electronics draw. nogn had two in a row. Here the clutch is the second one. audit agrees, **if every start tests each limiter by itself.**
- **Restarting by itself has an end (audit):** after three stops by voltage or speed within 10 minutes it stays off until the plug is pulled.

### If the converter itself shorts *(new)*

Then its input voltage appears behind it: 20 V on the desk, up to 58 V on the robot. **Three steps, each one enough for its part:**

1. **Clamp and fuse:** a clamp diode right behind the converter that starts at about 20 to 22 V. On the robot it draws so much that the fuse in front blows. If the clamp dies it usually dies shorted, and the fuse blows too. On the desk 20 V don't blow anything, there steps 2 and 3 do it alone.
2. **The power limit in front of each motor holds.** It works on current, and has to react within about 10 µs.
3. **"Too high" trips at 17.17 V** at the motor and stops both ways. It's fed from the computer's 5 V, so it lives on.

Everything behind the converter is built for 100 V anyway, in case the clamp fails open.

| into one motor's capacitors, 500 µF | |
|---|---|
| before the limit reacts, target | 50 µC at most, **0.1 V** |
| from then on, 3 W at most (1.5 and up to 1.5 for its electronics, guessed) | 0.35 V per ms |
| until switch A is open, 0.8 ms | 0.3 V |
| **highest voltage at the motor** | **about 17.6 V** |
| energy more than at 17.2 V | about 3.5 mJ |
| **force, worst place (31 mm)** | **between 39.4 and 40.8 N.** The 40.8 assume that the program may press for as long as it likes at 17.6 V. In truth everything is off 1.5 ms after 17.17 |

**So this one fault may touch the 40 N, if the clutch is stuck and the program goes wrong at the same moment.** Those are three faults. audit decides whether that's enough.

## 3. Force, and the 1.5 ms

nogn's model, run by me at **17.2 V**: clutch stuck, program hung, 500 µF, off under 15.15 V, 0.04 Nm of leftover weight, finger of 75 N per mm, higher one of both inertias and of the simple and searched programs:

| nod 40 mm | **nod 33 mm** | **nod 31 mm** | turn 55 mm | turn 74 mm |
|---|---|---|---|---|
| 35.7 N | **38.9 N** | **39.4 N** | 37.0 N | 36.3 N |

**All under 40, with 0.6 N left at 31 mm.** With 0.05 Nm of leftover weight 39.6. It isn't proven that there's no worse program.

**What carries the 39.4 N *(new)*,** one thing changed at a time, simple programs, 31 mm. No more refining before the measurement (audit):

| assumption | as planned | if it's worse | then |
|---|---|---|---|
| **motor's capacitors, never measured** | 500 µF | 600 / 750 / 1,000 | **41.8 / 43.5 / 47.2 N** |
| | | less: 300 / 150 | 35.5 / 31.8 |
| time until there's no torque | 1.5 ms | 2.0 | 40.8 |
| leftover weight of the head | 0.04 Nm | 0.1 | 41.4 |
| push limit | 1.5 W | less: 1.0 | 37.5 |
| voltage at the start | 17.2 V | 17.4 | 39.7 |
| finger | 75 N per mm | softer is gentler | – |

**If the capacitors are larger, in this order:**

| | 500 µF | 600 | 750 | 1,000 |
|---|---|---|---|---|
| nod as planned | 39.4 | **41.8** | **43.5** | **47.2** |
| **1st: push limit 1.0 W** (a resistor; it has to be able to hold the head) | 37.5 | 38.9 | **41.7** | **45.4** |
| **2nd: also nod cut-off at 10°/s,** so planned about 6 | 35.1 | 36.4 | 39.0 | **42.6** |
| turning, 55 mm, as planned | 37.0 | 39.4 | **43.0** | **48.8** |
| turning with both | 35.1 | 38.0 | **41.8** | **47.6** |

**So up to about 600 µF settings are enough. From about 650 turning goes over 40 and settings hardly help,** then the lever has to grow (skul's shell) or the head doesn't turn near people. Turning was calculated with 1.23 W, and with 1.0 W in the "both" row.

**Time from the limit to no torque, by hand:** noticing 0.4 to 0.8 ms (filter 0.16, sensor's own delay unknown), capacitors shorted 0.1 to 0.2, winding 0.3 to 0.9. **So 1.5 ms is just possible, without reserve.** Measured on the shaft of the first board.

## 4. Turning the head by hand

- **Slowly:** at most 0.27 W comes back (0.63 Nm at 25°/s). If the motors' electronics always draw more, nothing rises. **Not known.** If it does rise, "too high" stops the motor. No burner: it would overlap with the cut-out (audit). It only comes back if the bench shows that it's needed.
- **Faster than 15 or 25°/s:** the speed limit stops the motors, and they start again by themselves after 20 s.
- Nothing can flow back into the charger or the robot: the blocking diode sits in front of the converter.

## 5. Start, stop, robot

- **Start, also after the latch or a power cut:** all four limits and both ways of stopping tested without movement, 10 s signal, gentle slip test, earliest movement after 20 s. The head's computer gives the signal and moves, this board's chip watches and refuses if something is missing.
- **The slip test runs with all limits active.** 1.5 W give a cold motor about 0.68 Nm, a hot one only about 0.43. **So it only runs with the motor at 40 °C or less, otherwise it waits** (audit: about 0.65 Nm left then). The power isn't raised for it. A clutch that still doesn't slip is a stop. gryp also proposes to set each clutch by measuring, nod 0.30 to 0.36 Nm, turning 0.36 to 0.42; then even a hot motor just gets there.
- **Desk or robot:** read once at the start, 18 to 22 V or 36 V and more, otherwise off. It only decides about rules: on the robot the nod stays locked until a person allows it for one session.
- **What sees the robot's voltage:** fuse, blocking diode, the converter (candidate [TI LM5164](https://www.ti.com/lit/ds/symlink/lm5164.pdf), up to 100 V, 1 A), its input capacitors and one divider. Behind the converter only in the fault above.

## 6. Size, heat, cables (for skul)

| | |
|---|---|
| **Parts** | about 110, of these about 20 chips and transistors |
| **Board** | **45 × 25 mm, both sides, about 10 thick,** by skul's correction with the front upper corner cut 10 × 10 mm and a notch 2.5 mm deep in the rear edge from z 124 to 133. That takes about 70 of 1,125 mm²; by area still a bit over half full |
| **Catch** | each sensor measures round the axis that stands on its board. Upright between the cameras that fits for nodding. **The turning sensor needs its own small board, lying flat, about 14 × 10 mm,** above the camera beside it (skul: x 17 to 31, z 126 to 132), on a rigid holder on the head's frame |
| **Heat** | about 0.6 W in normal use, 1 W at most. Hottest spot the converter, about 0.5 W |
| **Cameras** | converter at the lower edge, towards the back, right above the fan, coil shielded. The cameras stand on both sides there, so the picture gets checked with the converter running |
| **Fan** | its shaking could show in the rate sensors: **zero and noise get measured with the fan running** |

| cable | wires |
|---|---|
| supply from the neck contacts | 2 |
| nod motor, turn motor | 2 each, short |
| computer board: 5 V, ground, data both ways, "alive" | 5 |
| latch switch: 5 V, about 5 mA *(new)* | 2 |
| angle sensor nod, later turning | 6 each |

The motors' data lines don't pass through here.

**What the board draws, both motors stuck at their limit *(new)*, by hand:** each motor at most 3 W (1.5 of push, up to 1.5 guessed for its electronics), 85 % converter, 0.5 W for the board.

| supply | normal | most |
|---|---|---|
| desk, 18.2 V at the contacts | about 0.3 A | **0.42 A** |
| robot, 48 V / 36 V | about 0.12 / 0.16 A | 0.16 / 0.21 A |

Filling the motors' capacitors goes through the same limits, one motor after the other, so starting never draws more. After a shorted converter it's the fuse's current for a moment. **Wires:** motors at most 0.2 A each, so the thinnest wire that lasts mechanically is enough.

## Open, in this order

1. audit: is the shorted converter covered well enough? nerv: which contact feeds the board on the robot?
2. **An RS05 on the bench, without power first:** capacitance, then what its electronics draw at 16 V, and whether it runs smoothly there. Everything above hangs on the assumed 500 µF.
3. Rate sensor: delay inside, price and stock not looked up. A second maker isn't found.
4. gryp: how evenly the clutches can be made. skul: place for both boards.

**The circuit may be drawn now (audit). No layout before the RS05 is measured and audit has read the circuit.**

## The measurement everything waits for: one RS05, no power

**Measured:** the capacitance between the motor's plus and minus. **Pass: 500 µF or less, measuring error included.** 500 to 600: push limit 1.0 W, calculated again. More: stop, back to skul and audit.

**Needed:** the motor, a cable with its plug (XT30 2+2, female), a multimeter, two AA cells in a holder, a 10 kΩ resistor of 1 %, a phone that films.

1. Motor alone for 5 minutes, nobody turns it. Under 0.1 V between plus and minus. **Plus and minus by the manual and by the marking on the motor. If they differ or one is missing: stop.** Leave the two small data contacts alone.
2. If the meter measures capacitance up to 2,000 µF: note the value, three times.
3. Two cells (about 3 V), the 10 kΩ in the plus wire, meter across the motor. Film while connecting. Note where the voltage settles and the time until 63 % of it. **Seconds × 100 = µF** (500 µF: 5 s). Empty it through the 10 kΩ to under 0.1 V, three times in all.
4. **If it settles clearly under the cells' voltage, something in the motor draws current, and the time isn't right.** Note both voltages, then the sum gets corrected.
5. Write down motor's serial number, room temperature, all values.

**What it doesn't show:** ceramic capacitors have less at 16 V than at 3, so the value is on the safe side for those. Electrolytic ones can be 20 % apart from motor to motor; **so 500 has to hold for the second motor as well.**

The steps at 16 V get their own page. It needs audit's and Cam's yes first.
