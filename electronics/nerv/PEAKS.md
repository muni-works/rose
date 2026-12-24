# Voltage peaks when a short is cut: the model on one page

2026-12-24. Simulated and calculated, nothing measured. **Nothing here is on the board yet.** The coordinator checks this page before anything is drawn.

## Result

**Three polymer capacitors from the battery input `VIN` to ground: Panasonic 100SXV27M, 27 uF, 100 V.** No more clamps, no diode, no resistor. With all three aged, every part stays at least 3 % under its limit in all cases below, except the port transistor's current (see "What stays open").

Two would do it as long as both work. Three, because nobody notices one that has come loose: two aged ones still hold, a single aged one doesn't (`Q11` to `Q14` 103 V).

| Dead short at the plug, motors on the three other ports, slow chips, volts | Limit | Three, aged | One of them open | Only one left |
|---|---|---|---|---|
| `U1` gate | 100 | 71 to 78 | 79 | 96 |
| Input `VIN` | 100 | 65 to 72 | 73 | 90 |
| Bus | 100 | 68 to 75 | 76 | 91 |
| `U2` `BST`, `PU`, `PD` | 112 | 82 to 89 | 90 | 105 |
| `Q11` to `Q14`, drain to source | 100 | 81 to 92 | 88 | **103** |
| `Q2`, `Q3`, drain to source (worst without motors) | 100 | 74 | 75 | 81 |

The ranges cover ceramics at half their capacitance and a pack with 0.1 uH and 15 mOhm. "One of them open" and "only one left" are with normal values.

## Circuit

Pack (50.4 V, R, L) -> `F1` -> `D1` clamp -> `Q1` with `U1` -> `VIN`: `C1`, `C58` to `C60`, `C12` behind `F4`, `D79`, **the three new capacitors** -> `RS1` 1 mOhm -> `Q2` and `Q3` side by side, `U2` -> bus: nine 2.2 uF, `D3`. From the bus: the shorted port (`RS11` 2 mOhm -> `Q11` -> `Q21` -> plug -> cable -> short) and three healthy ports with four motors each. The short starts, the port chip and the breaker each cut after their reaction time.

## Values

| Value | Used | Source |
|---|---|---|
| Pack voltage | 50.4 V | 12 cells, full |
| Pack and leads | 0.2 uH, 30 mOhm; also 0.1 uH with 15 mOhm, 1 uH | **assumed** |
| Reaction, port chip and breaker | 1.7 us slow, 0.9 us fast | TI TPS48111: 1.16 us typical, 1.6 at most, plus 0.1 for the filter. TI gives no minimum: **0.9 assumed** |
| 2.2 uF ceramics | 0.83 uF at 50 V, less above, minus 10 % | YAGEO's curve for CC1210KKX7R0BB225. Above 66 V extended by calculation |
| Clamps `D1`; `D79`, `D3` | conduct from 66.7 V (0.20 ohm); 70.5 V (0.23 ohm) | Littelfuse 8.0SMDJ, top of the table, 60 K warm |
| New capacitors, each | new 27 uF, 30 mOhm; aged 17.3 uF, 60 mOhm | Panasonic SXV: -20 % tolerance, another -20 % and twice the loss at the end of life |
| Their connection | 3 nH for all together | **assumed**, a rule for the layout |
| Track at the breaker | 2.4 nH | copper below, transistor packages 1 nH each **assumed** |
| Track to the port | 4.7 nH, shunt and transistors included | same |
| Cable into the short | 20 nH, 3 mOhm at the plug; plus 0.65 uH and 34 mOhm per metre | **assumed** / 8 x AWG 26 per pole |
| Cable to the motors | 0.1 uH (0.15 m of cable) | rose's drawing, short end of 135 mm |
| Capacitance in a motor | 330 uF, 20 mOhm; also 100 and 1000 | **assumed** |
| Computer's converter on `VIN` | not counted. With 100 uF the peaks change by 3 V at most | left out on purpose, it may be unplugged |
| `Q1` to `Q3`, `Q11`, `Q21` | own models fitted to the data sheets | Infineon, Nexperia |

**The two tracks, from the real copper.** Stack: JLCPCB's calculator, 8 layers, 1.6 mm, 1 oz inside and outside, shows **`JLC081611-3313`** first and calls the first one the recommended and cheapest: copper 0.035 / 0.092 prepreg / 0.030 / 0.130 core / 0.030 / 0.406 prepreg / 0.030 / 0.130 core / 0.030 / 0.406 prepreg / 0.030 / 0.130 core / 0.030 / 0.092 prepreg / 0.035, finished 1.64 mm. ([Calculator](https://jlcpcb.com/pcb-impedance-calculator), read 2026-12-24.) The current's path was solved on the filled copper of `8a2b02c5`: from `Q2`/`Q3` to the port shunts 1.2 to 1.3 squares of bus plane, 0.44 mm from the ground plane (0.55 nH per square, 0.7 nH). On the top side `RS1` to `Q2`/`Q3` 0.45, shunt to plug 0.75, `C58` to `RS1` 1.65 squares (0.16 nH per square). Shunts about 1.6 nH each. Half of all that changes the peaks by 2 V.

**This stack's inner copper is 0.030 mm, not 0.035.** The inner layers' heating and voltage drop get checked again with it before the copper is committed.

## By hand, one case

Dead short at the plug, no motors, one of three capacitors open (34.6 uF, 30 mOhm), pack 0.2 uH.

1. Loop of the short: 30 nH, 41 mOhm, time constant 0.73 us, at most 1230 A. After 1.8 us: **1130 A** (simulated: 1230 at the peak).
2. That took 1.39 mC out of 39 uF: 36 V. The voltage missing at the pack's inductance adds up to 67 uVs until the cut and about 16 more while the current falls. Less the pack's resistance: **380 A** in the leads (simulated: 430).
3. After the cut the capacitors are at about 16 V, 35 V under the pack, with 380 A still coming. 0.2 uH and 39 uF with 60 mOhm swing at 0.33 rad/us, falling with 0.15 per us. Peak after 7.2 us: 11.5 V above the pack.
4. **62 V by hand, 65 V simulated.** No clamp conducts below 66 V, so this tests the circuit and not the clamps. It doesn't test the motors' part, which is only simulated.

## Cases run

- **Clamps with the diode version** (diode, 22 uF real part, 1 kOhm across the diode back to the bus, so it burns nothing at rest and about 1.1 W for some 20 ms after a peak). None, one or two extra input clamps: gate 107, 103, 95 V, `Q11` 108, 107, 105 V. **All three fail.** On the bus it would also slow the pre-charge.
- **Extra clamps with the new capacitors at the input:** none needed. One more changes the gate by 0.3 V, leaving out `D79` by 0.1 V. `D79` stays because of a cut short on the computer's cable, which was its reason and wasn't run again.
- **Motors 100 and 1000 uF:** gate 79 and 81 V.
- **Chips:** port slow and breaker fast is the worst mix: three aged: gate 85 V, `Q11` 91 V. One open: 90 V, 95 V.
- **Over the 3 %:** one open **and** port slow and breaker fast **and** a pack with 0.1 uH: `Q11` 102 V. Four things at once, in a short that has its transistor replaced anyway.
- **Port transistor shorted, short still there:** `U2` cuts. Everything is inside its limits: gate 71, `VIN` 65, bus 50, `Q2`/`Q3` 77 V and at most a fifth of their curve. Both port transistors shorted: the same.
- **Plugging in the pack**, 0.2 to 3 uH: 78 V at most. 640 A for some microseconds, `Q1` takes 1412 A pulsed. 3 A2s, `F1` melts at 191. The plug sparks more than before.

**Length of the cable up to the short** (one capacitor open, slow chips, motors on): share of the port transistor's curve at 125 C. 1.0 is the limit.

| 0 cm | 1 | 2 | 3.5 | 5 | 10 | 15 | 20 | 30 |
|---|---|---|---|---|---|---|---|---|
| 1.7 | 2.0 | **2.1** | 1.5 | 1.7 | 1.3 | 0.8 | 0.6 | 0.5 |

The real peak is at about 2 cm. The numbers scatter by about 0.3, and with other tracks (6 nH) 2.9 came out at 2 cm. The 30 cm in the rule leave a factor of 2. (30 cm: run with 6 nH.)

## Brake with the capacitors

| 600 W pushed back, pack gone, three aged | Board | Motor |
|---|---|---|
| Today, `R96` 20.8k, at the top of its range (run with two aged) | 56.7 V | **57.3 V**, over our 57 |
| **`R96` 21.0k**, at the top of its range | 56.2 V | **56.7 V** |
| `R96` 21.0k, breaker still closed | 53.8 V | 54.2 V |

The capacitors only help while the breaker is closed. Once it's open they sit behind it, so the divider has to change.

- **`R96` 20.8k -> 21.0k** (0.1 %): on 52.4 to 53.2 V new, 52.1 to 53.5 V aged, off 51.6 to 53.1 V. That's 0.46 V lower.
- **Distance to a full pack (50.4 V): 1.7 V before it switches on, 1.2 V to the lowest point where it switches off.** Slowing down with 600 W on a full pack is 12 A and lifts the bus by 0.5 V, or 1.2 V with an old cold pack of 100 mOhm. The brake stays off.
- 21.3k, the next value, would give 55.9 V at the motor, but only 0.6 V down to the full pack.
- Pass on the bench: 52.1 to 53.5 V, new board 52.4 to 53.2 V.

## The new capacitor

- 10.3 x 11 mm, 13.1 mm with its solder pads, 12.6 mm tall. **Place, corrected on 2026-12-24:** the spot named here before (back, 45 to 75 mm from the left, 24 to 35 from the top) is taken by 27 small parts, the first search missed them. Free without moving anything, all on the back, centres from the left / top: **61 / 17.5, 32.5 / 22 and 32 / 11**. Pads checked against parts, vias and tracks. The way for the copper is only looked at, not drawn. Not approved yet.
- Solid polymer, nothing in it that dries out. -55 to 125 C, 1000 h at 125 C. The sheet has no figure for 60 C under voltage, only 1000 h at 60 C in damp air without voltage.
- Ripple: 3 A each at 100 kHz and above, 2.1 A from 10 to 100 kHz. In normal running the current isn't known. With the pack gone and the breaker closed the brake pushes 8 to 11 A through all three, too much for lasting use. Proposed: the program opens the breaker after one second of braking without a pack.
- Resistance when cold: the sheet doesn't give it. Run with twice the aged resistance (120 mOhm each): gate 86 V, `Q11` 94 V. With port slow and breaker fast on top 95 V and 99.6 V, under the limit but less than 3 %. **To be decided: ask the maker for the figure, or accept it for robots kept indoors.**
- **One shorts:** the pack feeds it through `F1`, like a shorted ceramic today. **A partly shorted one below 40 A gets hot and no fuse opens.** That's the same as with `D1` and the ceramics.
- They stay charged after the pack is unplugged: about 0.1 J at 50 V.

## Pack and leads

With the capacitors the inductance isn't critical any more: 0.1 uH, 0.2 uH and 1 uH all hold in a dead short, and 3 uH when plugging in. **Proposed requirement: 1 uH at most, no minimum,** instead of 0.2 uH.

- In practice: both leads together, taped or twisted, at most 40 cm. That's about 0.2 uH (0.45 uH per metre, calculated for two 10 AWG wires side by side). The rest is for the pack.
- Measured at the pack's plug at 100 kHz, with a capacitor in series that keeps the pack's voltage off the meter. That's work on a charged pack: written steps first.
- **A pack without this measurement isn't connected.**

## After every instant trip of a port (first boards)

1. The port stays locked. No automatic retry.
2. Find the short and clear it. Measure both port transistors with the meter.
3. **Replace both if the short was within 30 cm of the plug, or if the place isn't clear.**

A port transistor that takes a dead short stays on the list for the next version.

## What stays open

- The port transistor goes over its curve in a dead short up to about 10 cm from the plug. Covered by the rule above, not solved.
- The motors' capacitance, the pack's values and everything else marked "assumed".
- The models of the transistors are fitted to data sheets, not measured.
