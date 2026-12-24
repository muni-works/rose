# Voltage peaks when a short is cut: the model on one page

2026-12-24. Simulated and calculated, nothing measured. The capacitors and the new `R96` are drawn on the board. Copper and shop files of `2252e0c2` checked by the coordinator on 2026-12-24. **Order only with Cam's yes.**

## Result

**Three polymer capacitors from the battery input `VIN` to ground: Panasonic 100SXV27M, 27 uF, 100 V (`C71` to `C73`).** No more clamps, no diode, no resistor. Two would do it as long as both work. Three, because nobody notices one that has come loose.

**Allowed pack: 0.2 to 1 uH, measured with its leads** (see "Pack and leads"). Highest voltages with a dead short at the plug, motors on the three other ports, aged capacitors, connections from the drawn copper:

| `Q11` to `Q14`, drain to source, limit 100 V | Ceramics as calculated | Weak ceramics (20 % less, **assumed**) |
|---|---|---|
| All three, both chips slow | 84 | 86 |
| All three, port slow and breaker fast | 93 | 96 |
| **One open, both slow: the normal case with a fault nobody sees** | **93** | **94** |
| One open, port slow and breaker fast | **100.1** | **102.4** |

| The other parts, same cases | Limit | Highest |
|---|---|---|
| `U1` gate | 100 | 95.4 |
| Input `VIN` | 100 | 89 |
| Bus | 100 | 91 |
| `U2` `BST`, `PU`, `PD` | 112 | 105 |
| `Q2`, `Q3`, drain to source (worst without motors, one open, weak ceramics) | 100 | 80 |

**Over the limit, not passed:**
- **One open and port slow and breaker fast: 100.1 to 102.4 V at `Q11` to `Q14`.** Accepted by the coordinator for the first boards (2026-12-24), with the replacement rule below.
- **Ceramics at half their value** (an extreme, not a part we expect): one open 103 V, 108 V with the fast breaker, all three with the fast breaker 102 V. Not designed for.
- **A pack below 0.2 uH** (0.1 uH, 15 mOhm): one open 97 to 99 V, with the fast breaker 104 to 107 V, and `U1`'s gate up to 101 V. That's why 0.2 uH is the lower end.
- Only one capacitor left: 103 V.

Which one is open changes the result by 0.9 V at most. The pack was run with 0.2 uH at 30 and at 15 mOhm, the table has the higher one. At 1 uH it's lower: 88 V, 97 V with the fast breaker (one open, weak ceramics).

## Circuit

Pack (50.4 V, R, L) -> `F1` -> `D1` clamp -> `Q1` with `U1` -> `VIN`: `C1`, `C58` to `C60`, `C12` behind `F4`, `D79`, **`C71` to `C73`** -> `RS1` 1 mOhm -> `Q2` and `Q3` side by side, `U2` -> bus: nine 2.2 uF, `D3`. From the bus: the shorted port (`RS11` 2 mOhm -> `Q11` -> `Q21` -> plug -> cable -> short) and three healthy ports with four motors each. The short starts, the port chip and the breaker each cut after their reaction time.

## Values

| Value | Used | Source |
|---|---|---|
| Pack voltage | 50.4 V | 12 cells, full |
| Pack and leads | 0.2 uH with 30 and 15 mOhm, 1 uH; also 0.1 uH with 15 mOhm | **assumed** |
| Reaction, port chip and breaker | 1.7 us slow, 0.9 us fast | TI TPS48111: 1.16 us typical, 1.6 at most, plus 0.1 for the filter. TI gives no minimum: **0.9 assumed** |
| 2.2 uF ceramics | 0.83 uF at 50 V, less above, minus 10 % | YAGEO's curve for CC1210KKX7R0BB225. Above 66 V extended by calculation. "Weak": another 20 % less for age and temperature, **assumed** |
| Clamps `D1`; `D79`, `D3` | conduct from 66.7 V (0.20 ohm); 70.5 V (0.23 ohm) | Littelfuse 8.0SMDJ, top of the table, 60 K warm |
| New capacitors, each | new 27 uF, 30 mOhm; aged 17.3 uF, 60 mOhm | Panasonic SXV: -20 % tolerance, another -20 % and twice the loss at the end of life |
| Their connection on the board | `C71` 0.9, `C72` 0.6, `C73` 1.2 nH | solved on the filled copper, vias included |
| Inductance inside the capacitor | 8 nH; also 4 nH | **assumed**, the sheet has none. With 4 nH the worst mix is 97 instead of 102 V |
| Each one's connection as run | 9.4 / 9.7 / 10.6 nH, 4 mOhm | the 8 nH plus 1.5 times the copper, and what `C72` and `C73` share on In5 |
| Track at the breaker | 2.4 nH | copper below, transistor packages 1 nH each **assumed** |
| Track to the port | 4.7 nH, shunt and transistors included | same |
| Cable into the short | 20 nH, 3 mOhm at the plug; plus 0.65 uH and 34 mOhm per metre | **assumed** / 8 x AWG 26 per pole |
| Cable to the motors | 0.1 uH (0.15 m of cable) | rose's drawing, short end of 135 mm |
| Capacitance in a motor | 330 uF, 20 mOhm; also 100 and 1000 | **assumed** |
| Computer's converter on `VIN` | not counted. With 100 uF the peaks change by 3 V at most | left out on purpose, it may be unplugged |
| `Q1` to `Q3`, `Q11`, `Q21` | own models fitted to the data sheets | Infineon, Nexperia |

**The two tracks, from the real copper.** Stack: JLCPCB's calculator, 8 layers, 1.6 mm, 1 oz inside and outside, shows **`JLC081611-3313`** first and calls the first one the recommended and cheapest: copper 0.035 / 0.092 prepreg / 0.030 / 0.130 core / 0.030 / 0.406 prepreg / 0.030 / 0.130 core / 0.030 / 0.406 prepreg / 0.030 / 0.130 core / 0.030 / 0.092 prepreg / 0.035, finished 1.64 mm. ([Calculator](https://jlcpcb.com/pcb-impedance-calculator), read 2026-12-24.) The current's path was solved on the filled copper of `8a2b02c5`: from `Q2`/`Q3` to the port shunts 1.2 to 1.3 squares of bus plane, 0.44 mm from the ground plane (0.55 nH per square, 0.7 nH). On the top side `RS1` to `Q2`/`Q3` 0.45, shunt to plug 0.75, `C58` to `RS1` 1.65 squares (0.16 nH per square). Shunts about 1.6 nH each. Half of all that changes the peaks by 2 V.

The stack is in the board file (`nerv.stack.json`). **Its inner copper is 0.030 mm, not 0.035.** Checked again with that: 28.6 W instead of 28.5, 34.2 instead of 33.4 mV. Accepted by the coordinator.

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
- These three were run before the copper was drawn, with 3 nH for all three connections together.
- **Port transistor shorted, short still there:** `U2` cuts. Everything is inside its limits: gate 71, `VIN` 65, bus 50, `Q2`/`Q3` 77 V and at most a fifth of their curve. Both port transistors shorted: the same.
- **Plugging in the pack**, 0.2 to 3 uH: 78 V at most. 640 A for some microseconds, `Q1` takes 1412 A pulsed. 3 A2s, `F1` melts at 191. The plug sparks more than before.

**Length of the cable up to the short** (one capacitor open, slow chips, motors on): share of the port transistor's curve at 125 C. 1.0 is the limit.

| 0 cm | 1 | 2 | 3.5 | 5 | 10 | 15 | 20 | 30 |
|---|---|---|---|---|---|---|---|---|
| 1.7 | 2.0 | **2.1** | 1.5 | 1.7 | 1.3 | 0.8 | 0.6 | 0.5 |

The real peak is at about 2 cm. The numbers scatter by about 0.3, and with other tracks (6 nH) 2.9 came out at 2 cm. At 30 cm there's a factor of 2 left. The rule no longer uses that distance (2026-12-24). (30 cm: run with 6 nH.)

## Brake with the capacitors

| 600 W pushed back, pack gone, three aged | Board | Motor |
|---|---|---|
| Before, `R96` 20.8k, at the top of its range (run with two aged) | 56.7 V | **57.3 V**, over our 57 |
| **`R96` 21.0k**, at the top of its range | 56.2 V | **56.7 V** |
| `R96` 21.0k, breaker still closed | 53.8 V | 54.2 V |

The capacitors only help while the breaker is closed. Once it's open they sit behind it, so the divider has to change.

- **`R96` is 21.0k now** (Viking AR03BTCX2102, 0.1 %, 25 ppm, 0603, 50 V; it sees 8.7 V at most). Its sheet allows 0.2 % drift in 1000 h under load, 0.3 % in damp heat and 0.1 % from soldering. The aged window counts on 0.5 % in all, so it stays: on 52.4 to 53.2 V new, 52.1 to 53.5 V aged, off 51.6 to 53.1 V. That's 0.46 V lower.
- **Distance to a full pack (50.4 V): 1.7 V before it switches on, 1.2 V to the lowest point where it switches off.** Slowing down with 600 W on a full pack is 12 A and lifts the bus by 0.5 V, or 1.2 V with an old cold pack of 100 mOhm. The brake stays off.
- 21.3k, the next value, would give 55.9 V at the motor, but only 0.6 V down to the full pack.
- Pass on the bench: 52.1 to 53.5 V. A new board outside 52.4 to 53.2 V goes to the coordinator first.

**What the program does when the bus stays high** (program rules, provisional, none of it is written yet):

| Bus above 51.5 V | Then |
|---|---|
| for 0.1 s | the motors push less back into the bus |
| for 1 s | normal Stop. The arms come down slowly |
| 20 s in total within 5 minutes | the breaker opens. **On the hoist the robot hangs, walking freely it would fall** |

- **"Less" means the power fed back, not the torque.** Per motor: torque x speed x about 0.9, less the loss in the winding (rose: 0.377 x torque² for the RS06, 0.721 RS02, 1.335 RS00). Zero or below: leave that motor alone. A standing leg and a leg folding under load feed nothing back at our speeds (rose, calculated), so they keep their torque. Arms and waist first, legs last, and bring the limit back slowly.
- **A bus that stays high probably has another cause:** a fast arm, somebody moving the robot by hand, a charger, a pack that has switched itself off. Less braking doesn't help against the last two, the Stop does.
- **Program hangs:** the watchdog takes all ports off after 2.5 ms, the motors stop by themselves 20 ms after the last command.
- **Charging blocked with the breaker closed** is the same row as "pack gone, breaker closed".

**How much energy is there really?** The whole robot dropping 0.3 m is under 80 J, about 0.13 s at 600 W. Seconds at 600 W are a fault, not walking. `F3` (7 A) at 600 W carries about 16 A and opens well before the 20 s are over.

**A blown `F3`, a loose resistor or a broken wire: the program sees it at rest.** `BRK_OK` then reads 0 instead of 2.7 V.

- **Self-test after the breaker has closed and before any port goes on:** `BRK_OK` high and `BRK_VS` at 10 to 16 V. Otherwise the motors stay off.
- **Bus above 54 V for 10 ms: the brake isn't holding,** whatever `BRK_OK` says. Less power fed back at once, and a normal Stop.
- **What the self-test can't see: a dead comparator (`U22`) or a `Q8` that never switches on.** The program can't switch the brake itself. Accepted by the coordinator for the first boards **on the hoist only**, because it takes a second fault to matter. In return the bench test gets repeated, see [STATUS.md](STATUS.md). **Open point before a robot walks on a battery.**

## The new capacitor

- 10.3 x 11 mm, 13.1 mm with its solder pads, 12.6 mm tall, on the back. Centres from the left / top: `C71` **61.55 / 17.5**, `C72` **32.5 / 22**, `C73` **32 / 11**. rose has checked the room above all three, up to 13.0 mm (2026-12-24). **`C73` no higher than 11.0 from the top edge.**
- `C71` reaches `VIN` on the front through 6 vias. `C72` and `C73` go through a `VIN` area on In5. The breaker's sensing lines `HS_INPM` and `HS_INP_G` stay at least 5.1 and 2.1 mm away from the new copper on every layer they share, with ground between.
- **Falls:** held for 100 g (**assumed**): 1.7 N on each, 6 mm above the board. rose's simulated falls: at most 82 g over 2 ms in a free fall, 28 g on the hoist with 100 mm of slack. Shorter knocks aren't in that. **So: glue on two sides, by hand after assembly** (assembly notes in STATUS.md).
- Solid polymer, nothing in it that dries out. -55 to 125 C, 1000 h at 125 C. The sheet has no figure for 60 C under voltage, only 1000 h at 60 C in damp air without voltage.
- Ripple: 3 A each at 100 kHz and above, 2.1 A from 10 to 100 kHz. In normal running the current isn't known. With the pack gone and the breaker closed the brake pushes 8 to 11 A through all three, too much for lasting use and not something the maker allows. Calculated with assumed weight and cooling, air at 60 C, one open: 21 K after 20 s, 105 C after 44 s. The program rules above end it before that.
- Resistance when cold: the sheet doesn't give it. Run with twice the aged resistance (120 mOhm each): gate 86 V, `Q11` 94 V. With port slow and breaker fast on top 95 V and 99.6 V. **Accepted for the first boards, indoors only** (coordinator, 2026-12-24).
- **One shorts:** the pack feeds it through `F1`, like a shorted ceramic today. **A partly shorted one below 40 A gets hot and no fuse opens.** That's the same as with `D1` and the ceramics.
- They stay charged after the pack is unplugged: about 0.1 J at 50 V.

## Pack and leads

**Allowed: 0.2 to 1 uH, measured at the pack's plug with its leads** (coordinator, 2026-12-24).

- **On the meter:** at least 0.2 uH **plus** the measuring error, at most 1 uH **minus** it. The error is the meter's own at 100 kHz plus what is left after zeroing the test leads and the series capacitor. Example: 0.03 uH of error means 0.23 to 0.97 uH on the display.
- Measured at 100 kHz, with a capacitor in series that keeps the pack's voltage off the meter. That's work on a charged pack: written steps first.
- In practice: both leads together, taped or twisted, about 0.45 uH per metre (calculated for two 10 AWG wires side by side). **Below 0.2: longer leads,** 20 cm add about 0.1 uH. Above 1: shorter leads. Then measure again.
- **A pack without this measurement isn't connected.**
- **The bench supply falls under the same range.** Its output capacitors feed a short just like a pack, its current limit is far too slow for that. By calculation 0.6 to 1.5 m of paired leads give 0.3 to 0.7 uH without the supply's own part. Measured the same way at the plug, supply switched off and discharged.

## After every instant trip of a port (first boards)

1. The port stays locked. No automatic retry.
2. Find the short and clear it. Measure both port transistors with the meter.
3. **After any dead short at a port, at any distance: replace all four port chips and the breaker chip (`U11` to `U14`, `U2`) and the shorted port's two transistors, even if they measure good** (coordinator, 2026-12-24, first boards). The earlier exception for shorts farther than 30 cm is gone. A trip whose cause isn't known counts as a dead short.
   - A planned test is exempt only under the conditions in [STATUS.md](STATUS.md), "A planned test is exempt only if all of this holds". If it goes differently than planned, it counts as a dead short.
4. Before the battery goes back on: check every port's and the breaker's trip on the bench supply, see "Damaged but not failed" in [STATUS.md](STATUS.md).

A port transistor that takes a dead short stays on the list for the next version.

## What stays open

- The port transistor goes over its curve in a dead short up to about 10 cm from the plug. Covered by the rule above, not solved.
- The motors' capacitance, the pack's values, the 8 nH inside the capacitor, the weak ceramics and everything else marked "assumed".
- The brake's hidden faults, before a robot walks on a battery.
- The models of the transistors are fitted to data sheets, not measured.
