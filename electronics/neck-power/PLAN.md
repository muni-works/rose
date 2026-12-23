# Neck motor board: one page before anything is drawn

2026-12-23, hart. **On paper only: nothing drawn, simulated as a circuit, measured or ordered.** For audit to read, for skul to find the place. The rules are in `DECISIONS.md` (#271). It feeds the head's two neck motors (RS05) and stops them. The computer board is nogn's.

## The idea

**The motors get 16.2 V everywhere, on the desk and on the robot.** Then there is one set of limits and one threshold, and mistaking the robot for the desk can't make the head stronger. Everything behind the converter never sees 48 V.
*This differs from today's plan (48 V and a 30 V threshold on the robot), so audit, rose and the coordinator have to agree. Price: on the robot the head also only moves at about 10°/s nodding and 20°/s turning.*

```
 desk 20 V ──┐
             ├─ fuse, blocking ── converter ──┬─ power limit ── switch ──┬── NOD motor
 robot 48 V ─┘   diode            16.2 V      │                          └ short-circuit switch 0.3 Ω
                                              └─ power limit ── switch ──┬── TURN motor
   sees up to 58 V, 94 in a fault             (sees 17 V at most)        └ short-circuit switch 0.3 Ω

 two rate sensors ─ too fast ──────┐
 motor voltage ──── too high ──────┤ each one directly on BOTH stop lines:
 motor voltage ──── too low ───────┤   A = both switches open     B = both motors shorted
 latch switch ───── pressed ───────┘   each line keeps its own memory
 small chip: may only allow, and only while it keeps pulsing. It can't override a stop.
```

## 1. How does it know the speed? (audit's hardest point)

**From two rate sensors on this board, in the head, behind the clutches.** They measure what the head really does. No motor, angle or program is asked.

- **Candidate: Analog Devices ADXRS642,** analogue output, one per axis. Its sheet (Rev. A): 7 mV per °/s, up to 2,000 Hz, drift ±1°/s and ±2 % over temperature, both only typical figures, with built-in self-test.
- **Fixed thresholds by resistors, both directions:** nod 13.5°/s, turning 23.5. With ±1.3 and ±1.5°/s of error that stays under 15 and 25, and the planned 10 and 20 still pass. **Every board gets its zero and thresholds checked on a turntable.**
- When the head nods, the turning sensor leans with it and reads up to 9 % low. So **at full nod it can be 27°/s.** Way out: threshold 21 and planned turning about 18. gryp and audit.
- **Dead or stuck sensor:** its self-test moves the output by about 45°/s, more than the threshold. Every start does it in both directions, and the real circuit has to trip. Between two starts only the clutch and the force limits are left.
- **On the robot the sensors also see the body turn.** Fine in the support. When it walks, that trips too early, on the safe side. Later work.

## 2. Four protections

| | too much voltage | too little | too fast | latch pressed |
|---|---|---|---|---|
| **limit** | 17.0 V ±1 % | 15.3 V ±1 % | 15 and 25°/s | switch opens |
| **measured by** | comparator with its own reference, one per motor | the same chip, second half | two rate sensors, four comparators | one contact, closed = may run |
| **if that part fails** | converter still holds 16.2 V. Needs a second fault to matter | slow press from the motor's capacitors gets possible, only with a stuck clutch | the clutch still slips | force stays limited to 40 N (audit accepts one switch) |
| **broken wire or no supply** | stop | stop | stop | stop |
| **found by** | start test: raises its input to 17.2 V | start test: lowers its input to 15.1 V | start test: sensor's self-test, both ways | somebody presses it once a month |

- **Converter: ±2 % is enough here, not ±1.** The candidate has ±1.5 % of its own, so 15.9 to 16.5 V with its resistors. The two limits start at 15.45 and 16.83, and no plug sits between them any more. audit wrote ±1 %, so audit has to agree.
- **Comparator candidate: [TI TPS3700](https://www.ti.com/lit/ds/symlink/tps3700.pdf),** 397 to 403 mV, so ±0.75 %. With 0.1 % resistors both limits come out at about ±1 %, **no reserve.** Too high and too low share one chip. I think that's allowed, because the converter is the second barrier for "too high". **audit decides.**
- **Shares nothing with the converter:** it's fed from the computer board's 5 V, with its own reference. If the 5 V goes, both lines stop by themselves.
- **The two ways of stopping:** switch A failed shut: B still wins, because the converter gives 1.75 A at most, half a volt across 0.3 Ω. **B failed: A alone isn't fast enough,** the motor's capacitors go on pushing. Then only the clutch is left, so every start tests both, on each motor alone.
- **One power limit per motor,** 1.5 W plus what the motor's electronics draw. nogn had two in a row. Here the clutch is the second one. **audit decides.**

## 3. Force, and the 1.5 ms

nogn's model, run by me at **17.2 V**: clutch stuck, program hung, 500 µF, off under 15.15 V, 0.04 Nm of leftover weight, finger of 75 N per mm, higher one of both inertias and of the simple and searched programs:

| nod 40 mm | **nod 33 mm** | **nod 31 mm** | turn 55 mm | turn 74 mm |
|---|---|---|---|---|
| 35.7 N | **38.9 N** | **39.4 N** | 37.0 N | 36.3 N |

**All under 40, with 0.6 N left at 31 mm.** With 0.05 Nm of leftover weight 39.6. It isn't proven that there's no worse program.

**Time from the limit to no torque, by hand:** noticing 0.4 to 0.8 ms (filter 0.16, sensor's own delay unknown), capacitors shorted 0.1 to 0.2, winding 0.3 to 0.9. **So 1.5 ms is just possible, without reserve.** Measured on the shaft of the first board.

## 4. Turning the head by hand

- **Slowly:** at most 0.27 W comes back (0.63 Nm at 25°/s). If the motors' electronics always draw more, nothing rises. **Not known.** So there's room for a small burner: above 16.7 V it switches in a resistor for about 1 W. It's no protection. If it fails, the head only stops more often.
- **Faster than 15 or 25°/s:** the speed limit stops the motors, and they start again by themselves after 20 s.
- Nothing can flow back into the charger or the robot: the blocking diode sits in front of the converter.

## 5. Start, stop, robot

- **Start, also after the latch or a power cut:** all four limits and both ways of stopping tested without movement, 10 s signal, gentle slip test, earliest movement after 20 s. The head's computer gives the signal and moves, this board's chip watches and refuses if something is missing.
- **The slip test runs with all limits active.** **Problem:** 1.5 W give a cold motor about 0.68 Nm, a hot one only about 0.43. Clutches may hold up to 0.50 (nod) and 0.63 (turning). **So a strong clutch may not slip with a hot motor, and the head would stop for nothing.** Needs a tighter clutch from gryp or a measured motor.
- **Desk or robot:** read once at the start, 18 to 22 V or 36 V and more, otherwise off. It only decides about rules: on the robot the nod stays locked until a person allows it for one session.
- **What sees the robot's voltage:** fuse, blocking diode, the converter (candidate [TI LM5164](https://www.ti.com/lit/ds/symlink/lm5164.pdf), up to 100 V, 1 A), its input capacitors and one divider. Nothing else.

## 6. Size, heat, cables (for skul)

| | |
|---|---|
| **Parts** | about 110, of these about 20 chips and transistors |
| **Board** | **45 × 25 mm with the corner cut, both sides, about 10 thick.** By area about half full. 40 × 25 only if the turning sensor goes elsewhere |
| **Catch** | each sensor measures round the axis that stands on its board. Upright between the cameras that fits for nodding. **The turning sensor needs its own small board, lying flat, about 14 × 10 mm,** at the top edge or near by, fixed to the head's frame |
| **Heat** | about 0.6 W in normal use, 1 W at most. Hottest spot the converter, about 0.5 W |
| **Cameras** | coil shielded and on the edge away from them. 1 mm is close, so the cameras' picture gets checked with the converter running |

| cable | wires |
|---|---|
| supply from the neck contacts | 2 |
| nod motor, turn motor | 2 each, short |
| computer board: 5 V, ground, data both ways, "alive" | 5 |
| latch switch | 2 |
| angle sensor nod, later turning | 6 each |

The motors' data lines don't pass through here.

## Open, in this order

1. audit: 16.2 V on the robot too? One power limit per motor? Converter ±2 %? Too high and too low in one chip?
2. **An RS05 on the bench, without power first:** capacitance, then what its electronics draw at 16 V, and whether it runs smoothly there. Everything above hangs on the assumed 500 µF.
3. Rate sensor: delay inside, price and stock not looked up. A second maker isn't found.
4. gryp: how evenly the clutches can be made. skul: place for both boards.

**Drawing starts only after audit's yes.**
