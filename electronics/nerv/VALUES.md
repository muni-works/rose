# nerv: values (locked 2026-12-17, Cam OK)

**Nets and their voltages: see `electronics/BUS_VOLTAGE.md`** (on main). nerv's `F1`, `F2` and port 5 hang on the pack side, everything behind `Q1` on the motor side.

## Inputs these come from
- **torc A24:** chain rated 10 A continuous / 20 A short peaks through the board. Switched-bus capacitance about 107 µF per torc.
- **XT30PW(2+2):** 15 A rated, 30 A for 1 min.
- **XT90PW(2+2):** 30 A rated, 60 A for 1 min.
- **hart 12S:** 36 V BMS cutoff, sags to 28–32 V on 50 A peaks; regen capped at 5 A (pro) / 10 A (max).

## Pack input
| Item | Value | Why |
|---|---|---|
| Fuse | **OPEN, see "F1" below.** Fitted today: Littelfuse `0456040.DR`, 40 A, 72 V, very fast, 600 A at 60 V DC | Last-resort backup only; the hot-swap limits first. Slow-blow is not needed: inrush is about 1 A |
| Hot-swap limit (`U2`, TPS48111) | **About 32 A after 0.69 s (0.44 s at the low end), 114 A (100-128 A) at once, *proposed*** | Mini: rose's worst stumble is 64 A for 0.3 s at 36 V. Keeping below the pack's own limits is firmware (`FIRMWARE.md`, "Pack limits") |
| Inrush | **Pre-charge through `Q4` and `R10` (100 Ω), one ~50 ms pulse per ~10 s (`U34`), then `Q2`/`Q3` turn on with almost no voltage across them** | At most about 0.5 A. `Q2`/`Q3` must never start the bus linearly: at 48 V the IPT015N10N5 is only good for about 1 A for 10 ms (datasheet SOA, 25 °C case), so the old "1 A for 50 ms in the FET" is outside its limits. Ports start one by one behind their own eFuses |
| UV | **28.9 V on / 27.2 V off** (R11 470k, R12 20.0k). Worst case 27.9-30.0 V on, 26.4-28.2 V off (1 % parts, SLUSEE5E limits) | Below hart's 30.4 V trip |
| Logic start | **29.5 V on / 27.5 V off** (R20 100k, R21 5.36k). Worst case 28.0-31.0 V on, 26.0-28.8 V off (1 % parts, LM5164 limits) | Holds the logic off until the bus is nearly charged |
| Voltage too high | **Arming blocked above 51.8 V (51.2-52.4 V). Head port off above 54.8 V (54.1-55.4 V)** (`U37`, `U38`) | Read on the pack side, so regen can't trigger it |
| TVS | **SMBJ58A** (64.4 V min breakdown) | Doesn't conduct in the brake band. Check the clamp (93.6 V) against every 48 V part's abs max: TPS48111 100 V, INA228 85 V (**fails, needs a series R / zener on its VBUS pin**), LM5155 / TPS23881 TBD |

## Input breaker: when are two transistors enough? (written 2026-12-22, before multisim's run, agreed with multisim)

The limits are fixed here first, so that the result can't move them. `Q2` and `Q3` are enough only if **every** line passes. Otherwise the panel's 5 V moves to its own board and `Q59` gets fitted (coordinator).

| Case | Conditions | Limit |
|---|---|---|
| **Stalled robot getting up** | 28 A for 5 s must not trip it (rose's limit). For heat: 40 A lasting, board at 85 °C (rose's design case). One transistor with the sheet's highest on-resistance, the other with its typical one | junction at 125 °C at most (sheet: 175) |
| **Worst short while running** | dead short behind the breaker, straight after the stalled case. Pack at 54.8 and 58.1 V. Trip 99.7 to 128 A plus 4.6 us, chip delay 1.0 to 1.6 us. Lead 0.3, 0.6, 1.0 and 2 uH, each with 30, 42 and 84 mohm. Gate thresholds 2.2 and 3.8 V, both ways round | each transistor **at 0.7 of its safe area at most,** taken at the junction temperature from the first line. Matched pairs as a separate line |
| **Voltage in that short** | as above | drain to source and `VIN_F` at 90 V at most (sheet: 100), no avalanche |
| **Short at the moment of closing** | bus already shorted when the breaker closes | 0.7 as above |
| **Cold** | board at -20 °C | 0.7 as above |
| **One clamp or gate part at its worst tolerance** | `D72` at its highest and lowest voltage | all lines still pass |

- **The 0.7 is the margin.** A result of 0.69 passes, 0.71 doesn't. No rounding, no "most cases".
- Everything about the transistor comes from its maker's sheet. What the sheet doesn't give is taken at the bad end and named in the result.
- A case the run can't cover is named and counts as failed until it is covered.
- Known before the run (multisim, IPT015N10N5, 85 °C): **0.84 at 0.3 uH/30 mohm with `D72` at 78 V. That fails.** So two of today's type aren't enough; it takes a type with more safe area or a lower opening current.

**Result (multisim 2026-12-22, `e8e02a8`, predicted): not passed, neither with two nor with three.** Of 24 combinations of lead and pack voltage, at the worst thresholds:

| `D72` | two | three |
|---|---|---|
| 58 V | 0 of 24 | 0 of 24 |
| 64 V | 2 of 24 | 2 of 24 |
| 70 V | 3 of 24 | 3 of 24 |

- **Why the third doesn't help:** the transistor with the lowest threshold carries nearly all the current while it opens. The sheet allows 2.2 to 3.8 V. Matched thresholds aren't something we may rely on (coordinator).
- **Decided (coordinator):** two transistors, `Q59` goes, room for at least twice today's input clamps. `D72`, `C166` and the transistor type stay open. If nothing passes, the circuit changes, not the limits above.

### What rests on the 5 nH runs (for audit, 2026-12-22)
**Every breaker run up to today, multisim's and nerv's own, had 5 nH in the path from the source through the freewheel diodes to ground.** audit has withdrawn every pass based on them. New runs: 10 nH has to pass, 20 is the check. Limits unchanged: 90 V drain to source, 125 °C, share 0.70, `SRC` with 3 V of room to -30.

**How it was sorted:** nerv's private copy of the model, 16 runs, 58.1 V, 14 clamps, `C1` 2 uF, trip 162 A, -10 and 125 °C, 0 and 64 A, at 5, 10 and 20 nH. `SRC` matches multisim's figures within 1 V. Not confirmed by multisim.

**1. Withdrawn, not passed**

| What | Old figure | |
|---|---|---|
| Drain to source, all cases | 82.1 to 89.8 V: intact, one string open, one clamp missing, both, two strings open, `C1` 2 uF | goes up with the inductance, 100 V when cold |
| `SRC` of `U2` | "-26.4 V", hot only | -37 V when cold, even at 5 nH |
| Share of the transistors, all cases | 0.58 to 0.69 | hot and intact 0.59 at 5 nH, 0.60 at 10, **0.69 at 20.** The old worst cases had 0.66 to 0.69 already |
| What followed from the share | trip window 132 to 162 A, at most 0.35 us of delay, choke down to 70 %, shorted strike diode 0.61 | the upper end of the window and the delay, not the lower end |
| Broken gate line | broke earlier (86.6 V, 0.58), at the same moment (exception "A"), strike at each pad (0.62), gate broken at the transistor with hart's trip | all four |
| Number of clamps and strings | 14 clamps, four strings, "10 still pass", clamps up to 24 mm away | may stay as the plan, isn't shown |
| `C1` | 2 uF, fitted twice | as above |
| Bench test 37 | at most 4.5 V at 90 A | the mark comes from these runs. The test also measures only the drop, **not the inductance** |
| Working layout | strings 0.1 to 12.6 mm from the choke | the places were chosen for the drop, not for the inductance |

**2. Not affected, by these runs:** the freewheel path does nothing until the breaker opens.
- When it trips and at what current: the same to 0.01 us and 1 A. So the lower end of the window, 107 A of normal use and `TRIP_ORDER.md` rows 1 to 11 stay. In row 12 only the tripping stays, not "both within their limits".
- Short in a limb **where the port really opens first** (0.5 uH of cable or more): the breaker stays closed, no current in the freewheel path. So the port chips' supply filter stays required. **"Motor bus gone" is open again** (audit), because of point 3 below. *A short right at a port's plug is a breaker case and belongs to 1.*
- Closing onto a dead short: the breaker never turns on.
- Heat, losses, `F1`, inrush at the ports, sharing of the bus clamps: no opening breaker in them.

**3. What audit wanted confirmed, and multisim's answer** (rose `ab1a61e8`, 228 runs, predicted, read by audit 2026-12-22). The figures in the list below are nerv's own first look, same model as above, `C1` 2 uF unless noted.

| | multisim |
|---|---|
| 1. Ordinary stop, 64 A, -10 °C, 10 nH | **passes only with a clamp at each gate pad:** `SRC` -24.0 V, 80.6 V. Without it -37 to -39 V and up to 96 V |
| 2. Highest `VIN` | **confirmed:** 84.0 / 84.0 / 84.3 V with 5 / 10 / 20 nH at the clamps; the freewheel path doesn't change it. **`C1` must keep 2 uF:** 13 clamps, 20 nH in both places, 86.7 V with 2 uF and 93.0 V with 1 uF |
| 3. Bus below ground | **the -1 V isn't met,** see "Below ground" |
| 4. hart's trip or `F1` opens, nerv's breaker on | `SRC` -14.4 / -14.7 V at 577 / 840 A, with or without the clamp |
| 5. Plug opens for 10 to 300 us at 55 A | `SRC` -24.1 / -24.3 V at 10 / 20 nH with the clamp, **-61 / -81 without** |

**Not run again by multisim:** that no freewheel current flows in a limb short (part 2). That one rests on nerv's own runs only.
1. **An ordinary stop under load** (button or latch, `U2` switches off through `R7`). **It isn't safe either.** Lowest `SRC`, each time for only about 0.02 us:

   | | 5 nH | 10 nH | 20 nH |
   |---|---|---|---|
   | 28 A, 125 / -10 °C | -8 / -8 V | -8 / -8 | -24 / **-32** |
   | 64 A, 125 / -10 °C | -11 / -12 V | -25 / **-36** | **-39 / -43** |

   The mark is -27 V. **Every fix has to pass this case at 64 A, -10 °C and 10 nH** (audit).
2. **Highest `VIN` and the clamps' energy.** There is a second assumed 5 nH, in series with every input clamp (audit). With 10 and 20 nH there, one clamp missing, 0 and 64 A: **84.1 and 84.3 V, 86.4 V with only 1 uF left at `C1`.** Energy unchanged (25 to 27 mJ hot, 35 to 37 cold). At 40 nH 85.3 and 89.1 V. So it should hold; until multisim confirms it, the 100 V parts on `VIN` count as open.
3. **How far the motor bus goes below zero** (condition for the supply filter and "motor bus gone").
   - **When the breaker opens: hardly.** At most -6 V, below -1 V for up to 5.3 us (short behind 50 nH; behind 5 nH -2 V and 0.5 us).
   - **Before that, from the short itself: -22 V after 0.6 us,** below -1 V for about 1.2 us (5 nH), -9 V and up to 6.6 us in all with 50 nH. The bus capacitors swing through the short. **The breaker can't change that.**
   - Probably too bad: `D3`'s forward direction isn't in this model. The port chips allow -1 V, all pins in "Below ground".
   - An ordinary stop never takes the bus below zero.
4. hart's trip or `F1` opens while nerv's breaker stays on (`TRIP_ORDER.md` rows 13 and 14).
5. The plug opens for a moment under load (rows 6 to 10): the current figures stay, `SRC` was never read.

### A new input breaker, *proposed* 2026-12-22 (nothing drawn)
**Voltage and share figures below are withdrawn, see the list above.**

multisim ran today's circuit with every delay and up to 16 clamps (`bedc22b`): **no version passes everything.** 47-100 pF at `C166` with 6 to 8 clamps passes a short while running, but only because `C1` makes it trip early; closing onto a short fails in all 24 cases; ripple trips it at every delay.

Estimates by nerv, `C1` left out, 58.1 V. multisim has to confirm them.

| | today | A: with a 1 uH choke | B: without choke |
|---|---|---|---|
| Closing onto a short | fails | blocked by a bus check in hardware; the choke slows the current as well | blocked by the bus check only |
| Short while running, worst peak | about 660 A, 66 mJ | about 225 A, 8-20 mJ | about 275 A, 11-22 mJ |
| Short in a limb behind 0.5 uH of cable or more | breaker often first | port first | breaker may be first |
| Short right at a port plug | breaker first | breaker first with a short battery lead | breaker first |
| Input clamps in all | 4 | 4 | 6 |
| Extra area | | about 500 mm2 | about 240 mm2 |

- **Bus check:** the main transistors may close only above 90 % of the pack voltage on the bus. Hardware, tested at every start.
- **Fast trip** (corrected 2026-12-22; the first sketch needed a gate voltage that isn't there): comparator across `RS1` with its own supply 5 V below `VIN_S`, held by 1 uF. It turns on a PNP, that turns on a 100 V transistor which pulls `HS_G` to ground through 10 ohm for about 10 us. 0.3 us filter plus 0.35 us (0.6 as the bad case). 160 A (140-180), or 171 A (150-193) if the transistors allow it: 57 A pulses on 64 A peak at about 135 A.
- **Hold:** a second transistor keeps the gates off whenever the breaker has more than about 8 V across it. No logic supply needed.
- **Latch:** the fast trip pulls `STOP_BOTH` low, so both STOP latches stop. They power up stopped.
- **Freewheel diode:** FSV20100V from the breaker's output to ground.
- **B can't use this fast trip:** without the choke `VIN_S` collapses in a dead short. B would need another trigger.
- **A fits only without klik,** and `C7` (10.2 mm high) then needs a front place or a flatter part.
- **Result (multisim 2026-12-22, `266d208`, simulated): A as described above fails, and so does B.** Limits 90 V and 0.70 of the safe area.
  - A: up to 95.5 V, share up to 1.28, for a short while running, right after closing and in a limb. Closing onto a dead short at 125 °C: 1.02, because 10 ohm of hold is too weak. Motor ripple doesn't trip it at 150 A or more.
  - B, with an ideal trigger: 99.6 V, share 1.34, all 144 cases fail (table not committed yet).
- **Changed A, allowed by the coordinator for simulation only, nothing drawn, result open:** Vishay choke, 10 clamps (12 as a second row), no `D72`, trip 150-193 A, hold 5 ohm or less in all, freewheel in two strings of two FSV20100V. If it fails, back to the coordinator, no fourth version.
  - So far only a short while running was run with 10 clamps: 87.0-88.4 V with the Vishay choke, share at most 0.56. **Not a pass.**
  - **Start onto a dead short:** gates commanded on and still more than about 8 V across the breaker for 1 to 3 ms pulls `STOP_BOTH` low. No firmware in it.
  - Drop of the freewheel diodes at 225 A: not known, no curve that far.
  - **First look (multisim, not complete, tables not committed yet):** short while running, everything intact, 10 clamps: 168 runs within the limits, worst 88.5 V and 0.46. **Two single tries fail:** fast trip dead 95.7 V / 0.76, hold dead 0.85. **Fitting both twice: the coordinator allowed the simulation 2026-12-22.** Each copy with its own sense tracks, reference, supply, comparator, driver, transistor and latch; if it fails, back to the coordinator, no further parts.
  - **Still shared by both copies** (with audit): `RS1` and its sense pads (**open = both trips blind, no solution yet**), `HS_G`, `R8`/`R9` (*proposed*: two in parallel each), gate clamp, `Q2`/`Q3`, `VIN_S`, the source node, ground, `U2`.
  - **After audit's reading (2026-12-22, by hand, not simulated, not signed):**
    - `R6` 100 ohm, two in series (today 10, first plan 47): until the latch has switched `U2` off, it pushes against the holds. One hold then leaves about 0.6 V at the gate instead of 1.1 V with 47 and 3.3 V with 10.
    - `R8`, `R9`: 2 x 4.7 ohm in parallel each. An open gate joint at one transistor stays hidden.
    - **Copy 2 measures at the shunt's large current pads,** copy 1 at the sense pads, so a torn sense pad blinds only one. Copy 2 also measures solder and copper, so its band has to be shown to fit.
    - Strike transistor for 150 V or more (the gate can reach 107 V). Between it and its driver a resistor and a clamp; 47k or a 100 V diode in every line to the logic.
    - A strike stuck on during precharge puts about 19 W into `R10`, but only for one pulse of about 50 ms every 10 s: `U34` limits it in hardware already (about 0.1 W on average). `U34` failed with its output high on top of it: firmware opens `HS_EN` through `BUS_CUT` after 70 ms. audit accepts that as two faults, if each is found on its own before every start: `U34` because the bus must stay at 0 V without the command, the strike because the bus must come up after each copy's test.
    - **`R6` with 100 ohm also slows `U2`'s own short-circuit trip.** multisim has to show it (audit).
    - **`+3V3` too high** (audit's question, by reading the circuit and the makers' limits, not measured):
      - `U6` shorted through: `+3V3` follows `+5V`, up to 5.48 V, about 5.7 V for microseconds. `U34` (7 V) and the LVC parts (6.5 V) stay within their limits. **`U4` doesn't:** SN74AUP1G74 allows 4.6 V. **It may die there, it stays** (audit): `U60` stops latch 2, and the LVC type can't take `STOP_CLR`'s slow rise, leaks more and would make both latches the same part. The processor (4.0 V) is dead then too.
      - A dead chip with pack voltage on it: up to 58 V. `U4` and `U34` are both lost then, in any state.
      - **So copy 2 must take nothing from `+3V3`:** latch 2 runs from `+3V3L`, comparator and hold from their own supply. The watch `U60` stops latch 2 above 3.58 to 3.82 V within about 1 ms and holds it, which opens `HS_EN`. So the breaker can't close again and again. For the first millisecond copy 2's strike holds alone. Its comparator clears latch 2 directly, not through `STOP_BOTH`. A dead `U60` stays hidden, so the `TP3` test goes on the regular list (audit).
      - Every line from `+3V3` parts into copy 2 needs 47k or a 100 V diode, and a hold must be on when its own supply is missing.
    - While running, firmware compares `U3` with the sum of the ports all the time.
  - **Start test per copy:** the test shifts the **measuring input** through the filter resistor, not the reference, otherwise a copy with a shorted filter capacitor or a torn sense track passes (audit). Weak pull-downs on both inputs. Test lines may only trip, never block. Time until the gate falls: under 2 us = the copy works, 9-17 us = only the latch did it. Needs a new signal "gate is on". With the hold on and precharge off the bus has to fall. A dead copy is named and blocks arming.
  - multisim assumes 5 nH in series with each of 10 clamps, package and copper together. How much more passes is still open; it decides how far away they may sit.
  - **Fast trip to gates off through `U2`:** about 9 us with 20 pF at the EN pin, 12 with 50, 17 with 100 (by hand). The strike must therefore last about 30 us, not 10.
  - **`STOP_BOTH` must be pulled by a transistor, not through a diode:** strike diode plus `D88` or `D93` in series leave about 0.7 to 1.0 V at the latch when cold, 0.9 V is the limit. Same for the new start timer.
  - **RESULT (multisim 2026-12-22, `d4baadaf`, simulated): changed A fails, and so does the doubled version, both at 125 °C.** Changed A: share up to 0.91 with everything intact, 1.12 with the fast trip dead, up to 2.95 with the hold dead. Doubled: 0.90 and 90.5 V intact, 1.79 with one hold dead. One freewheel string open at 6 V: 0.93.
  - **NEXT VERSION, *proposed* 2026-12-22** (coordinator: 125 °C, 0.70 and 90 V stay). **Screened by nerv in a private copy of multisim's model, not confirmed by multisim, not read by audit, not drawn.** Changes against the doubled version:
    1. **Trip 147 A, window 138 to 156 A** (was 150-193). Shunt 1 % and 0.75 % for heat, reference 1 %, divider 0.3 %, comparator 4 mV (TI's TLV3201 sheet, -40 to 125 °C) and half its hysteresis, at 1 mohm. **From the filter to the start of the gate's fall at most 0.35 us:** comparator 0.055, the rest is the PNP and the strike transistor, *parts still to be chosen for it*. At 0.6 us the share is 0.70, no room left.
    2. **Each copy has its own 1 mohm shunt, one behind the other.** Copy 2 measured at the big pads before, 0 to 10 % too high, which doesn't fit into this window. Costs about 1 W more at 32 A. One torn sense pad still blinds only one copy.
    3. **A fast 200 V diode in each strike path.** Without it the strike pulls the gate up as soon as the source goes below ground. With it a dead hold makes no difference any more.
    0. **multisim's short screen passes, 192 runs** (`42fd773` on rose#95, 162 A, 14 clamps, four strings): worst drain to source **88.4 V** (one string open or one clamp missing), share 0.62, `VIN` 85.3 V. Cold at most 82.1 V. String open and clamp missing: 89.1 V.
       - **Limit for the diodes:** one string at 75 A under 6.5 V, under 5.5 V with a clamp missing too. Test 37 stays at 4.5 V.
       - **Without `C1`: 100 V, fails.** So `C1` is fitted **twice**, both close to the transistors, types with flexible ends (coordinator).
       - **2 uF at `C1` is better than 1** (multisim `db718b1`): 87.4 V, share 0.58.
       - **Far clamps count** (multisim, distances of the working layout): all 14 share within 1 A, 0.2 V for the distance. 10 clamps still pass, 8 fail. Needs ground copper right under the tracks. **Strings don't share evenly:** up to 88 A in one with the nearest open, so **test 37 goes to 90 A.**
       - **Gate broken at the transistor itself:** hart's trip ends the short after 12 to 23 us, the transistor survives.
       - **Break in the shared gate line: fails when hot.** The transistor stays half on and is past 300 °C after 0.15 to 0.5 ms.
       - **Fix, *proposed*: each gate is held at its own pad** (coordinator). Per transistor: a PNP (BC857C) from gate pad to source, its base on the shared line, 1 M from base to source, a diode from line to gate, and the 15 V Zener. If the line breaks, the 1 M turns the PNP on and it empties the gate.
         - **By hand about 50 us, warm faster,** against 150 us in the worst case. multisim has to confirm it.
         - **A resistor alone can't do it:** the gate supply gives 80 uA at the lowest. Emptying 16 nF in time would take about 2k, so 6 mA.
         - The 1 M moves, so the load on the gate supply stays at about 24 uA. Normal switch-off gets no slower, the PNP helps.
         - Hidden: an open PNP. It doesn't cover a joint broken at the pad itself, hart's trip does.
         - **multisim, 2026-12-22, predicted** (14 clamps, `C1` 2 uF, line breaks at the moment of the short): off after 17 to 28 us at 125 °C, 15 to 23 at -10. At most 42 K of rise and 79.3 V, so 300 °C and 90 V hold. **The 0.70 doesn't hold hot: 0.93 to 1.4 at a gain of 250, 0.76 to 1.12 at 420;** cold at most 0.26. That count multiplies the highest current by the highest voltage; the time-window count gives 0.63 to 1.17 and 0.50 to 0.88. **By our mark not a pass, and open again (coordinator 2026-12-22) until the PNP's `SRC` problem below is solved and audit has read it.** After that acceptable by judgement, only as long as the readback below is built: reasons and conditions in `FIRMWARE.md`, "Accepted by judgement". Normal switch-off unchanged. The holding diode costs 0.2 V, 11.8 V stay on the gate. PNP open: as without it, past 175 °C.
         - **A line that broke earlier:** that transistor is off within about 0.1 ms and the other carries everything alone. Hidden today, not simulated. ***Proposed* readback, values by audit:** per gate pad **two 11 M in series** and 1 M to ground, a capacitor at the tap, to a free channel of `U94`. Never one resistor alone: shorted, it would take 130 uA where the gate supply gives 80 at the lowest, both transistors half on, and put 60 V on `U94`.
           - **A third divider of the same kind for the source.** The gates are compared with each other and with the source, no fixed threshold: the bus moves by more than the 12 V in question. At 48 V about 2.6 V healthy, 2.1 broken.
           - **Load: 2.6 uA per gate, about 29 uA in all** of the 40 allowed. The strike transistors' hot leakage comes on top and isn't measured, **so the 40 aren't shown to hold.**
           - **A buffer per tap with a very small input current:** 100 nA at 1 M is already 0.1 V of the 0.5 V gap, and TI's ADS7128 sheet gives no input leakage at all (`U94`'s type isn't fixed). Coating and a clean gap round the tap.
           - Read all the time the breaker is on; one gate missing = finish the step, sit, no new start. Stored in flash, only a person clears it.
         - **Line broke earlier, simulated** (multisim 2026-12-22, `e93babae`, predicted): passes. At most 86.6 V, share 0.58, 2 °C of rise, off after 2.1 to 10.2 us. By hand the one transistor heats up by about 10 °C at 11 A and 65 to 105 °C at a lasting 32 A before that.
         - **OPEN, with and without the PNP: after a trip the breaker's source swings too far below ground** (multisim 2026-12-22, predicted; replaces the -26.4 V, which was only the hot case). `SRC` of `U2` allows -30 V. Normal trip, 58.1 V, `C1` 2 uF, 14 clamps, by the common inductance of the freewheel path:

           | | 2 nH | 5 nH | 10 nH | 20 nH |
           |---|---|---|---|---|
           | without PNP, 125 °C | -12 V | -26 | -46 | -60 |
           | without PNP, -10 °C | -17 | **-37** | -59 | -60 |
           | with PNP, 125 °C | -14 | -30 | -53 | -60 |
           | with PNP, -10 °C | -18 | **-39** | -59 | -61 |

           - **It also breaks our own 90 V limit:** 100 V and avalanche at -10 °C with 10 nH, and at 20 nH at any temperature. At 125 °C and 10 nH 87.7 V without and 94.1 V with the PNP. **All breaker passes above assumed 5 nH and don't hold beyond that.**
           - Without a fix the whole path, source through the diodes to ground and back, may have about 4 nH. **The layout can't promise that** with strings of two diodes. So the circuit has to change, not the limit.
           - A slower PNP (100 or 200 ohm) or a slower strike (47 or 100 ohm) doesn't solve it.
           - **A fix passes in simulation: a clamp at each gate pad** (multisim 2026-12-22, rose `ab1a61e8`, predicted). From ground to each gate pad a 15 V TVS in series with a 200 V diode. It conducts when the pad is about 17 to 20 V below ground and turns the transistor on a little, so the source can't go lower. **Audit 2026-12-22: this is the fix, and the circuit may be drawn. No routing.** Over all 136 rows with the clamp: `SRC` at worst -25.1 V, at most 88.2 V, share at most 0.62, apart from the line breaking during the short. **Drawn 2026-12-22,** `nerv.loon`. Worst values at the clamp's upper tolerance, limits -27 V, 90 V, 0.70:

             | with the clamp | `SRC` 10 / 20 nH | drain to source | share |
             |---|---|---|---|
             | Short, then trip | -24.3 / -24.4 V | 86.6 / 87.4 V | 0.58 |
             | Ordinary stop, 64 A, -10 °C | -24.0 / -24.4 | 80.6 / 81.7 | 0.15 |
             | One transistor already off, then a short | -24.3 / -24.4 | 86.6 / 87.3 | 0.58 / 0.59 |
             | One of the two clamps open, then a short | -24.8 / -25.1 | 86.6 / 87.3 | |

             - Passes with and without the PNP.
             - **The gate line breaks at the very moment of the short: accepted by audit, no extra circuit.** Share 1.43 / 1.54, 79.6 V, 45 °C of rise; the clamp neither causes nor cures it. It takes two separate events within a few microseconds, and the PNP still turns the transistor off. **Rests on:** the PNP with its 1 M at each pad, `R8`/`R9` two in parallel each, and after every trip the breaker has to show that it can open before anything is armed.
             - **At each of the two gate pads:** 15 V TVS and diode of at least 200 V from ground, PNP with 1 M, the pad's own Zener. No Schottky.
             - **Before routing, multisim runs two more:** a shorted TVS, and a line broken well before the short with the clamp fitted. A shorted TVS stays hidden, and the pad then can't go below about -0.7 V, so the transistor may carry the choke's current much longer. If that fails, the clamp is arranged differently.
             - **Layout:** at most 5 ohm in all, parts included. Freewheel path designed for 10 nH, 20 is the check. `C1` keeps at least 2 uF at 58 V, cold and aged.
             - **Bench first:** `SRC` and both gate pads on the scope, ordinary stop, from a small current up, at room temperature and at -10 °C.
             - **A ceramic from source to ground fails:** 93.1 V at 10 nH, 100.2 V at 20.
             - **What the parts need:** at most about 5 ohm in all (10 ohm more gives -28.7 V, not within -27). 0.8 A for some tens of ns, 1.2 A if the other clamp is open. The diode blocks about 80 V normally, 105 V at the peak, and has to turn on fast. **Its turn-on time and the tracks aren't in the model,** so: right at the gate pads.
             - **The diode's leakage loads `U2`'s gate supply all the time. Audit's condition, under 40 uA together at 125 °C and full voltage, isn't shown yet** (nerv, from data sheets):
               - The two 1 M and the readback taps already take about 29 uA. So **11 uA are left** for both clamp diodes, the strike transistors and everything else.
               - **BAV21WS is out:** its typical curve gives about 8 uA each at 125 °C and 80 V (Diodes DS30119, fig. 3, read by eye). The guaranteed limit is 15 uA already at 100 °C.
               - BAS21: only 100 uA at 150 °C is guaranteed (onsemi). Out too.
               - **Candidate: MMBD1501A** (onsemi, 200 V, listed as active): 5 uA at 180 V and 150 °C, **seen only in a search extract, the sheet itself isn't here yet.** Two take 10 uA, so 39 of the 40.
               - **Audit's rule (2026-12-22): design for 40 uA, at most 50 measured,** as the sum of the highest readings at 125 °C and full voltage, at least 5 parts of each type. TI guarantees 80. The readback taps stay.
               - **It doesn't close on paper.** 1 uA is left for the strike transistors, whose sheet gives 1 uA at 25 °C and nothing hot. **Two more were missing from this sum:** the PNPs at the pads (BC857: up to 4 uA each at 150 °C and 30 V) and the two hold transistors.
               - ***Proposed* circuit change (coordinator: no relying on a few measured parts):** a small floating supply of 12 to 14 V above `HS_SRC` feeds `HS_BST` through a low-leakage diode. TI describes exactly that (SLUSEE5E 8.3.1, figure 8-5, 8.1 to 15 V). At least 1 mA, so more than ten times today's 80 uA. The fast trips, holds and clamps don't change, so the simulated cases stay. If it fails, the chip's own supply is still there. **Has to be shown:** never above 15 V, its capacitance to ground at 290 V/us, and a start test that finds it dead. A strike transistor with a guaranteed hot leakage would then close the sum for good. *Part not chosen, not drawn, waits for audit.*
             - Resistance, by hand from two sheet points: about 2.5 ohm for BAV21WS up to 0.2 A, and 0.4 ohm for SMAJ15A (Vishay: 18.5 V at 1 mA, 24.4 V at 16.4 A). About 3 of the 5 ohm. Nothing given for 0.8 A.
             - Failed parts, by reading: TVS shorted does nothing in normal running, but see the run above. Diode shorted: the gate can't rise, the breaker stays off.
         - The shared line reaches the two transistors by two separate tracks.
       - Not run: strings with different forward voltage, plug-in cases, two transistors breaking differently.
    4. **`C1` stays.** It feeds the short through the shunt, so the trip comes earlier: 0.49 instead of 0.63 with 64 A flowing. Without it one case reaches avalanche. It also takes the fast edges at the clamps. It costs at a short from no load: 0.63.
    5. **100k from gate to source at each transistor, on the transistor's side of `R8`/`R9`.** If a gate connection breaks while on, that transistor otherwise stays on and burns in a short (share far over 1). With 100k it goes off within some milliseconds. **Not covered:** the transistor's own gate solder joint opening, and a short in those milliseconds.
    - Unchanged: 10 clamps, `R6` 100 ohm for switching on, `R7` 10 ohm for off (as drawn), 2.35 ohm per gate, hold 5 ohm, strike 10 ohm for 30 us, two freewheel strings.
    - **Screen at the upper trip, 156 A, 125 °C, 58.1 V:** worst share **0.66**, worst voltage **86.5 V** (with the four far clamps). Covered: intact, one trip dead, one hold dead (`U2` after 9 to 25 us), one string open (11.5 V), closing onto a short, `C1` 0.5 to 2.2 uF, 4 clamps with up to 40 nH more. One clamp missing, one transistor open, five leads, a short right after closing, cold and 54.8 V: run at 155 A, worst 0.63 and 86.9 V.
    - **False trips:** highest filtered current in normal use **107 A** (64 A stumble with 57 A pulses at 20 kHz or more), 96 A after braking, 95 A at a load step. So 138 A leaves **29 %**. A limb short opens its port first in all eight cases at 136 A. **Assumption that carries this:** no large pulses below 20 kHz. At 5 to 10 kHz with 100 uF of motor capacitors on the bus the peak would reach 124 to 140 A and it could trip.
    - **Transistor's real temperature** (by hand, 40 K/W from the sheet, 62 % of the current in one, resistance x1.8 when hot): +15 K at 19 A, +33 K at 28 A, +43 K at 32 A, where `U2` trips. With 60 °C air at the board about 103 °C. The choke, both shunts and `Q1` beside it add heat that isn't in this sum. **To be measured.**
  - **CHANGES TO THE NEXT VERSION, evening of 2026-12-22, *proposed*** (coordinator's five points; again only nerv's private copy of the model, 125 °C, 156 A, 58.1 V):
    - **Broken gate connection: covered, also in the first ms.** Each strike now reaches each gate **at the transistor's own pad, on its side of `R8`/`R9`,** through its own 200 V diode and 20 ohm. That makes four diodes and four resistors for both copies, instead of one diode per copy. The common 10 ohm goes. Each pad also gets its own 15 V Zener and 1 M to the source (100k at first, see audit below); the common Zener goes.
      - One gate cut off with 12, 6, 4 or 3 V left on it, then a short: share **0.62** at most, with one trip dead as well 0.62. With the old strike the same cases gave 8 to 20. The 100k alone was not enough: it needs some ms.
      - All other cases rerun with it: worst share **0.65** (one string open), worst voltage **86.9 V** (9 clamps, 64 A). Without `C1`, one string open: 0.62 but 0.1 mJ avalanche, so `C1` stays.
      - 20 ohm each keeps the strike transistor at about 7 A in all; its sheet allows 10 A pulsed. 10 to 30 ohm make no difference to the result.
    - **Open single fault: the transistor's own gate joint, or its gate inside the package.** Nothing on the board reaches that gate. A short then burns this transistor, and both trips are useless. **What limits the damage is not shown:** peak current about 1,200 to 1,450 A in the model, `F1` is rated to break 600 A, and hart's short-circuit trip has no measured time yet. Distance to plastic and cells: open, with rose and hart.
      - **Start test for both kinds, *on paper*:** with the bus precharged, measure the time from "on" to the planned "gate is on" signal. With one gate missing only half the gate charge is there, so about half the time (roughly 1.3 instead of 2.7 us). Compare with the value stored for this board when it was first tested; more than 25 % off: no arming. Not simulated; the breaker chip's own spread has to be small enough. It doesn't find a joint that opens later while running.
      - A missing gate also doubles the other transistor's current: about 2.8 W at 32 A.
    - **Parts for the 0.35 us, worst sheet values: about 0.26 us at 28 V, 0.20 at 58 V.** Comparator TLV3201 55 ns (maximum, -40 to 125 °C). PNP onsemi MMBT5401L, 330 ohm at the base, 680 ohm at the collector: 44 to 62 ns, **by hand** from its lowest fT (100 MHz) and highest output capacitance (6 pF); its sheet has only typical switching curves. Strike transistor onsemi FDC86244 (150 V): 60 to 144 ns to charge 4.4 nC, plus 20 ns of its own. 15 pF of probe and 25 pF of copper are in it. **About 90 ns are left.** At 0.45 us the share is 0.65, at 0.6 it is 0.69. Filter 10 % slow: 0.62.
      - The gate can reach 107 V in the first sketch's sum, the strike transistor allows 150.
      - Diode: 200 V, fast, about 4 A pulses, low charge. ES1D is the candidate, **sheet unread.** Reference of 1 % over temperature: not chosen.
    - **Switching frequency of the motors: not published.** The maker's manuals for RS00, RS02, RS05, RS06 and EL05 (13 July 2026) give neither the frequency nor the input capacitance. So the 20 kHz stays an assumption. Around 10 kHz with about 100 uF the choke and the capacitors resonate: up to 140 A.
      - **Measurement, first motor on the bench, before the first run in the support:** (1) capacitance at the unpowered motor's input, each type. (2) Current in the motor's plus wire with a DC-coupled probe of at least 1 MHz, at 36, 44 and 50 V: standing under load, slow, fast, stalled at the highest allowed torque for at most 1 s, and braking. Write down the frequency, pulse height and highest peak. (3) Then the current through nerv's shunt behind the 0.3 us filter, with two motors at once, because their pulses can add up. **Pass: highest filtered peak, scaled to 64 A average, at most 107 A.** Anything above goes back into the simulation before a robot walks.
    - **Heat, worst case. 28 to 32 A for a long time is NOT below 125 °C.** By hand, resistance at the sheet's highest and x1.8 hot, 40 K/W per transistor standing alone:

      | Lasting current | `Q2` | `Q1` | both shunts | choke | together | own rise `Q2` / `Q1` |
      |---|---|---|---|---|---|---|
      | 11 A (walking) | 0.13 W | 0.33 W | 0.24 W | 0.19 W | 0.9 W | 5 / 13 K |
      | 22 A | 0.50 | 1.31 | 0.98 | 0.77 | 3.7 | 20 / 52 |
      | 28 A | 0.81 | 2.12 | 1.58 | 1.25 | 6.1 | 33 / 85 |
      | 32 A | 1.06 | 2.76 | 2.07 | 1.64 | 7.9 | 43 / 111 |

      "Together" includes `Q3`. The whole board makes about 21 W at 30 A; with about 140 cm2 of surface and 12 W/m2K that alone is **over 100 K above the air.** The earlier 103 °C left all of this out.
      - **Walking at 11 A** (5 W on the board): roughly +45 K at `Q2`. With 45 °C air about 90 °C, with 64 °C (upper end for the air leaving the chest, body/power/MINI-COOLING.md) about 110, **with 87 °C (blowers dead and walking on) over 130.**
      - **28 A for 5 s,** the pack's own limit, adds roughly 15 K on top.
      - So the 125 °C start temperature holds only while long high currents and dead blowers are stopped in time. Today only firmware would do that. ***Proposed*: a temperature sensor beside `Q2`/`Q3`:** firmware warns and sits at 90 °C, a comparator without firmware stops the latches at about 110 °C. *Not decided.* `TH1` sits beside `Q1` and only firmware reads it.
    - **Plugging in and reconnecting, first look:** the plug's surge runs into `C1`, in front of the shunt, so it can't trip. Breaker closing at 50.4 V with the bus at 90 %: 16 A without motors, 40 A with 100 uF, 80 A with 1000 uF. **At 80 % and 1000 uF: 168 A, that would trip.** So a brief break at the pack's plug under load may end in a stop. Cases for multisim are with multisim.
  - **AFTER AUDIT'S READING OF `7a547589`, *proposed, not signed*** (this replaces the numbers above where they differ):
    - **100k at the gates is out: 1 M at each transistor.** The breaker chip's gate supply gives only 80 uA at least (TI SLUSEE5E), two 100k take 240. Two of 1 M take 24. All loads on `HS_G` and `HS_BST` together must stay under about 40 uA hot; hot leakage of the strike transistors, diodes and Zeners isn't known yet. A gate cut off then empties in about 20 ms instead of 2, by audit's sum. **That no longer matters for a short, because the strike reaches the pad itself.** The transistor's own gate joint stays uncovered.
    - **Trip window: 131 to 163 A, nominal 147** (was 138 to 156). Voltage at the comparator: 4 mV offset, 2.5 common mode, 0.3 supply, 1 hysteresis (the sheet has only a typical value). Shunt: 1 %, plus **2.5 % for 100 K of temperature** (older revisions of Vishay's sheet give 250 ppm/K for this value; the 0.75 % before was too small), plus 1 % assumed for ageing and soldering. Reference 1 % over temperature and current, divider 0.3 %. All added at their worst. A shunt with 75 ppm/K or less would win back about 2.5 A each way.
    - **At 163 A, 22 cases:** worst share **0.67** with one fault (one string open), 0.69 with two (string open and one trip dead), worst voltage **87.6 V** (9 clamps). At 0.45 us: 0.67.
    - **Margin to normal current: 131 / 107 = 22 %,** not 29. It stands on the 20 kHz assumption, which is not a result.
    - **Limb shorts at 135 A:** the port opens first in all 8 cases, the breaker's filtered current stays under 70 A. Same with shunt inductance up to 2 nH.
    - **Shunt inductance was missing in the model.** Vishay gives 0.5 to 5 nH for the whole series. In a dead short it makes the trip earlier: share 0.48 at 0.5 nH, 0.40 at 1 nH, 0.11 at 5 nH. In normal use it adds at most 4 A at 2 nH (57 A pulses at 20 kHz; load step 1 A). **So the filter stays at 0.3 us and isn't matched to it:** 1 us on a shunt with less than 0.5 nH gives 0.77, a fail. 5 nH in normal use wasn't run.
    - **Half the choke's inductance: 0.78, over the limit** (0.85 at 0.45 us), only in a short from no load. The choke's 20 % tolerance is covered. **Shorted turns plus a short: named as a hidden double fault.** The start test doesn't measure the choke.
    - **Strike diode shorted, alone: 0.61. With one hold dead as well: 0.91, over the limit** (run with the older common strike and no diode at all, so rather too bad). **Hidden double fault** unless a start test finds the diode. Diode open: that path has no strike, the start test per copy has to look at each gate on its own.
    - **Comparator inputs:** at 243 A the shunt has 0.24 V, more than the 0.2 V the inputs may go above their supply. So each comparator gets its plus supply from the **pack side of its own shunt,** through 10 ohm and with its own 1 uF. The inputs then always sit below it, and the two supplies aren't shared. *To be drawn and simulated.* The delay at small overdrive (just above the threshold) isn't in the 0.35 us; such a current rises slowly and is no dead short.
    - **Still shared by both copies:** `Q2`/`Q3`, the source node, ground, the choke, the freewheel strings, heat from both shunts, the comparator type. `HS_G` no longer for the strike, still for the holds. Copy 2 clears latch 2 directly. `U2` and `U3` both measure on copy 1's shunt, `RS1`.
    - **Rule for every motor controller on this bus** (audit, *proposed*): lowest switching frequency 20 kHz, written into its specification and measured on the first one. RobStride doesn't publish theirs.
  - **COORDINATOR'S CONDITIONS, late 2026-12-22, *proposed, by hand unless it says simulated*.** Not drawn.
    - **Heat stop without firmware: allowed as the last resort.** Two sensors, one on each of `Q2`'s and `Q3`'s drain copper right at the transistor.
      - **Now in force: `FIRMWARE.md`, warning at 70, sit at 80, hardware stop at 95 °C.** This sum was made for 75, 85 and 100 (110 was too high). At most 125 at the junction: 100 + 3 sensor and comparator + 2 threshold spread + 8 from sensor to junction at a lasting 28 A (a quarter of the own rise, *assumed*) + 5 for lag in a fast rise = **118 °C.** Distance and lag have to be measured.
      - **Does the sit finish first?** The zone round the breaker holds about 9 J/K, the whole board about 35 (estimated from its size). A sit at 19 A for 10 s: +3 K there. A minute at 11 A first, then the sit: up to +12 K. The gap is 15 K, so yes, **but with little left.**
      - **Dead sensor:** open or shorted reads outside its range. Before a start: no start. While running: warn and sit, no drop. Both must agree within 10 K at every start. A sensor that sticks at a believable value is only found by that comparison.
    - **Losses, resistances at the sheet's highest and hot:**

      | Part | 11 A | 22 A | 28 A | What helps |
      |---|---|---|---|---|
      | `Q1` | 0.33 W | 1.31 W | 2.12 W | **a second one in parallel: 1.12 W at 28 A.** Biggest single gain |
      | `Q2` + `Q3` | 0.17 | 0.69 | 1.12 | leave: other types change the short-circuit result |
      | two shunts | 0.24 | 0.98 | 1.58 | leave: half the value doubles the comparator's error in amps |
      | choke | 0.19 | 0.77 | 1.25 | place it away from `Q2`/`Q3` |
      | `F1` today | 0.19 | 0.77 | 1.25 | the new fuse (Bel): about 0.55 W at 28 A |
      | **together** | **1.1** | **4.5** | **7.3** | **with both changes 5.7 to 5.9 W at 28 A, 0.9 at 11 A** |

      **At 11 A these parts make only about 1.1 of the board's 5 W.** The other 4 W come from the supplies, the logic, the ports and copper; they aren't listed part by part yet. So better breaker parts help at high current and hardly at all when walking. **Walking needs a way out for the heat.**
    - **Way out: a soft pad from the board's hot area to the metal frame** (rose). 40 x 25 mm, 1.5 mm thick, 3 W/mK: 0.5 K/W, plus about 3 K/W through the board. At 11 A the hot area then sits about 5 K above the rail, at 28 A about 20 K. The pad has to insulate 58 V, also when pressed or cut. **The rail itself reaches 46 to 59 °C, and more when the arms stay out too long.**
    - **Target of the coordinator: at most 60 °C at 11 A,** 25 K below the sit limit. Air from rose (+-50 % on the rise): 42 °C expected and 55 at most with 3 CFM in a 35 °C room, 64 with 2 CFM.
      - **Without the pad: missed.** 42 + 45 = 87 °C even in the expected case.
      - **With it: about 55 to 65 °C, so not shown.** Only a heated box on the bench decides it, before the breaker is chosen.
    - **One or both blowers dead:** kore's and rose's sit starts within a minute, both dead within about 15 s. The air is then at about 70 °C (rose's judgement). In a minute the board gains at most about 10 K, so with the pad the sit comes first. **Without the pad it doesn't: 85 °C is reached before.** Walking on at 95 °C air isn't allowed.
    - **Limits for long current, *proposed*, firmware:** 20 A rms over 60 s, 15 A rms over 10 min, next to hart's. hart's own 25 A rms over 60 s would add about 30 K round the breaker.
    - **Place and air (rose, box check, by hand, +-50 %, `body/chest-plan/NARROW.md`): plan with 80 x 110 mm,** lower edge as now, the new height goes upward. The skin in front of the upper plugs is still open. With a fixed air guide right after the neck motor the air after the board is about 42 °C at 3 CFM and 45 at 2, in a 35 °C room, at 1.6 and 1.1 m/s in an 80 x 11 mm gap. Flow not measured, guide not drawn.
      - **The raised spot on the plate (40 x 25 x about 8 mm) helps less than hoped:** the plate is at 45 to 55 °C while walking and towards 60 with the arms out. At 60 it takes away nothing at the target of 55. So the air has to do it alone in the worst case, and air alone gives **about 75 °C at `Q2`** (42 °C air, 80 x 110 mm board, 1.1 to 1.6 m/s in front, still air behind: 23 to 25 K for 5 W, plus about 8 K locally). The 87 above was for the smaller board in nearly still air. **So the target of 55 isn't met in the worst case, and the 70 °C warning could come during a normal walk in a 35 °C room.** With the plate at 50 °C it lands somewhere between. Where the rest of the heat comes from:

      | Walking at 11 A, hot, makers' highest values, by hand | W | Could save |
      |---|---|---|
      | Logic on 5 V without the panel, 0.55 A | 2.75 | little: processor 0.85, six CAN drivers 1.05, Ethernet 0.35 |
      | 5 V converter, 80 % assumed | 0.7 | about 0.35 with one of 90 % |
      | Breaker with the new fuse | 1.0 | 0.16 with a second `Q1` |
      | Two leg ports at 4 A each (split assumed) | 0.7 | about 0.35 with transistors of half the resistance |
      | Copper | 0.4 | |
      | Head port at 1.2 A | 0.2 | 0.06 |
      | Waist, neck, chips on 48 V | 0.3 | |
      | **Together** | **about 6.1** | **about 0.9** |

      **So it's rather 6 W than 5, and half of it is logic.** That's with highest values; typical is less. At 42 °C air and 1.1 m/s in front, still air behind, `Q2` then comes to about 81 °C, **above the sit limit.** With 1 W saved: 76. **With air on both sides as well: about 68. Air behind the board helps most,** more than all better parts together. (The 68 needs 1.1 m/s on each side, more than 3 CFM give. The same 3 CFM split over both sides, 0.8 m/s each, still gain about 4 K over 1.6 m/s in front only: 29 against 25 W/m2K. That's within the error of the sum, so the box has to test both.) Only then does the plate decide about the last 10 K. Keep the logic downstream of the breaker in the air, so its heat doesn't reach it first. The heated box decides: 5 W with 1.1 W of it at the breaker, air 45 °C at 1.1 m/s, plate at 60 °C, then 28 A for 5 s on top.
    - **`F1`: Bel 0ACH-9600, 60 A, breaks 1,000 A at 72 and 80 V DC** (Bel's sheet, April 2023; 80 V only by Bel's own test). 12.3 x 4.5 x 4.5 mm, 0.60 mohm cold, so about 0.55 W at 28 A. Melts at about 900 A2s (typical, measured at 600 A), far below hart's planned main fuse (24,000 A2s), so this one goes first; its full clearing value isn't given. Holds 60 A for 4 hours at 25 °C, opens within 10 s at 210 A. Eaton's 2822HC is out for now: its sheet can't be opened.
      - **Condition: Bel tested with a time constant of at most 50 us.** So lead and plug together at most 2.5 uH with 60 mohm or more. Hold plus and minus close together.
      - **Current: 775 A planned, 840 A at most,** with hart's rule of no pack under 60 mohm, one pack only (agreed by the coordinator). The 1,200 to 1,450 A in the model came from 30 mohm; with 83 mohm it's 577 A (simulated).
    - **Brief break at the pack's plug: must not stop the robot** (coordinator). hart's pack can trip from 130 A when a surge lasts 0.1 ms, so that is the limit, not nerv's 131 to 163. **Highest shunt current, simulated** (50.4 V, 70 mohm, 1 uH, single break):

      | Motor capacitors | Load | 10 us | 20 | 40 | 80 | 160 | 320 us |
      |---|---|---|---|---|---|---|---|
      | none | 28 A | 61 | 93 | 168 | 215 | 214 | 213 |
      | none | 55 A | 195 | 231 | 253 | 259 | 257 | 257 |
      | 300 uF | 28 A | 32 | 34 | 43 | 66 | 123 | 310 |
      | 300 uF | 55 A | 65 | 72 | 92 | 152 | 347 | 437 |
      | 1000 uF | 28 A | 24 | 25 | 27 | 33 | 50 | 91 |
      | 1000 uF | 55 A | 48 | 50 | 55 | 67 | 107 | 219 |

      More capacitance on the bus makes the surge **smaller**, because the voltage falls less. *Proposed:* **no break longer than 10 us at the plug, latch and screws, tested under current; at least 300 uF on the bus in every state in which the robot stands,** measured on the real motors, otherwise added on nerv. That leaves a factor of about 4 in time. Several breaks right after each other count together. More capacitance also loads precharge and the port transistors in a limb short: not checked.
    - **Hidden double faults, what the start test finds:**
      - **Shorted strike diode: yes, on paper.** After the gates go off and the bus falls, the strike transistor's drain keeps its voltage for a moment if both diodes are good, and falls with the gate if one is shorted. Needs one more measuring line per copy.
      - **Dead hold: yes,** by the start test per copy.
      - **Shorted turns in the choke: no.** Down to 70 % of its nominal inductance everything passes (0.67, simulated), at 60 % only with 0.27 us of delay (0.68, otherwise 0.72), at 50 % not. With the real pack resistance 50 % gives 0.70, exactly the limit. *Proposed:* measure the inductance of every choke at 1 kHz once before it's fitted and once on the board, and two chokes of half the value in series, so one bad one takes away less.
    - **`U2`'s own instant trip has to go up:** today's 6.81k gives 100 to 128 A, inside the 107 A of normal use. The simulations use 202 A for it. About 12.1k by proportion, *to be worked out with TI's formula.* It's then only a backup behind the two fast trips.
    - **DRAIN TO SOURCE WAS NEVER CHECKED before** (found by multisim): nerv's runs only read `VIN`. The source sits below ground while the choke freewheels. **So every "voltage inside the limit" above counts for `VIN` only.** Rerun at 162 A, 125 °C, 58.1 V, four leads, 0 and 64 A, 6 or 3 V of freewheel drop:

      | Clamps | 3 V, intact | 3 V, one clamp missing | 6 V, intact | 6 V, one missing |
      |---|---|---|---|---|
      | 10 | 88.6 V | **90.1, fails** | **91.1, fails** | **92.6, fails** |
      | 12 | 86.2 | 87.3 | 88.8 | 89.8 |
      | 14 | 84.5 | 85.3 | 87.0 | 87.8 |

      Share at most 0.64. **So 12 clamps are the least, and the freewheel path should drop about 3 V.** One string open with 12 clamps wasn't rerun here; multisim had 90.2 V for the version before. With the real pack (90 mohm) 10 clamps give 86.3 V.
    - **CLAMPS AND FREEWHEEL, after audit and the coordinator (2026-12-22, simulated by nerv only, *proposed*). This replaces the table above:** its clamps were at their highest breakdown and twice the sheet's resistance, but only at 85 °C. Rerun with clamps **and** transistors at 125 °C and at -10 °C, 58.1 V, trip 162 A, 0 and 64 A. Worst drain to source, always hot, 0.3 uH, 64 A:

      | 14 clamps | 30 mohm | 60 mohm (hart's lowest) | share |
      |---|---|---|---|
      | 6 V freewheel | 89.6 V | 88.8 | 0.63 |
      | **two strings, one open (11.5 V)** | **94.1, fails** | **93.3, fails** | 0.66 |
      | three strings, one open (about 6.3 V) | 89.8 | 89.0 | 0.63 |
      | **four strings, all good (about 3.6 V)** | 87.6 | 86.7 | 0.61 |
      | **four strings, one open (about 4.5 V)** | **88.3** | **87.5** | 0.61 |
      | **four strings, one clamp missing** | **88.4** | **87.5** | 0.61 |

      - **More clamps don't help with an open string:** 18 give 91.2 V, 22 still 90.0 at 60 mohm. The freewheel path decides.
      - **Proposal: 14 clamps and four strings of two FSV20100V** instead of two. **Agreed by the coordinator as the plan** once multisim confirms it with one string open, hot and cold. Room for the four more diodes: same placement study as brake's capacitors.
      - **Weak point:** the drop per string at 56 to 225 A is a straight line through 11.5 V at 225 A. The maker has no curve that far. Measure it with a pulse, hot and cold, before drawing (`FIRMWARE.md`, bench test 37).
      - Lead up to 2.5 uH was run at 60 mohm (worst stays at 0.3 uH). **Two faults at once** (125 °C, 30 / 60 mohm): one string open and one clamp missing 89.1 / 88.2 V, two strings open 89.8 / 89.0 V, share at most 0.63. Inside the limit, but with under 1 V to spare. One diode of a string shorted leaves the other in series: fine. **Each string gets its own path to both ends,** so one bad joint takes only one (audit). multisim has to confirm all of it.
    - **Schottky from base to emitter of each strike PNP** (audit): without it the 100 nF pushes the base 2.5 to 4.2 V above the emitter when the comparator goes back; the part allows 5. It also recharges the capacitor for the next strike.
    - **Fuse conditions:** one pack only, 60 mohm or more (1 kHz reading), at most **840 A**, at most **2.5 uH for the whole loop: 1 uH in the pack up to its plug, 1.5 for the rest** (hart). Not measured.
    - **Heat, coordinator:** air in front **and** behind the board is the plan. The raised spot only if the box shows that it helps with the plate at 45 to 60 °C. The better 5 V converter and leg-port transistors come in if they cost no safety and little room. The box runs both air versions at 6 W and more. The 55 °C target stays until then.
  - **IS THE NECK PLUG DEAD? Read from the circuit for kore's label, 2026-12-22, nothing measured.** With the pack plugged in and the head on: **never count on it.**
    - Stop pressed: port 5 stays **live,** on purpose. Power button held 3 s: **live,** nerv has no hardware off for port 5. Pack off by its own switch: dead after emptying. The same with the pack's discharge transistor shorted: **live.**
    - **One fault that keeps it live after the program says off:** `P5_EN` stuck high (processor, `U35`, a leaky diode on a hot board). It drives **both** `Q15` and `Q38`. One of the two shorted alone doesn't, but isn't noticed today.
    - **Head off:** both seat wires open, `U33` and `U43` switch port 5 off without the program. `D41` open defeats that.
    - **After unplugging the pack:** once off, 22.7k and 2.2 uF: 5 V after about 0.12 s, 0.15 with tolerances. The logic dies first and takes `P5_EN` with it, within some seconds at most (estimated; the bus capacitors can feed the logic down to 27 V).
    - **From the brake board:** `D50` blocks, port 5 has no diode to `BRK_BUS`. Only with `D50` shorted, through 2.35k. From the motor bus: `Q1` blocks, only with `Q1` shorted.
    - **10 minutes for the rest of nerv:** a limb port empties through 47k beside 210k, so 10 minutes reach 5 V up to about 6.5 mF of motor capacitors, with the 47k open up to about 1.2 mF. The motors' capacitance isn't measured. The bus itself: 20k and less, about 2 minutes for 2 mF. The second board isn't drawn; it needs a bleed resistor, kore proposes two of 220k side by side, and a TPS2553-1 for `U56`, which stays off after a short until its supply is switched off and on.
  - **20 uF real at P1-P4** (brake `e1bf07de`, coordinator; **drawn 2026-12-23 as `C1231` to `C1234`**, on the transistor's side of the coil, not simulated): about 47 uF, 100 V aluminium each, so the 57 V doesn't depend on the motors' capacitance. The same type as `C7` is 10 x 10 x 10.2 mm, under the 11 mm.
    - **Aluminium only.** At a short at the plug it empties through the coil. With some tenths of an ohm of its own that's about 100 to 200 A for some 10 us, by hand; its real resistance isn't in nerv's notes yet. A ceramic or polymer one would ring at about 500 A. **For multisim:** current in plug, coil and Schottky with it.
    - **The port test gets slower:** 27 mA have to fill four of them at once, up to 233 uF without motors: 10 V after about 90 ms. With 100 uF of motors at each of six ports about 310 ms, **over the 200 ms `PT_ON` may stay high.** So up to four pushes (audit agreed), see FIRMWARE.md, port test.
    - **Their charging current in the limb transistor's share** (audit; by hand, `PSMN2R3-100SSE`, 85 C): largest 56 uF plus 100 uF of motors. As drawn (100k) about 0.5 A falling over some 20 ms, under 0.1 of the curve. With 4.7k and a port charged to within 2 V: about 6 A for under 0.1 ms, next to nothing. **It doesn't add to the short:** in one, the capacitor empties into the short and not through the transistor.
    - **Decided (coordinator, through brake): one each at the four limb ports P1-P4, none at P6 and P7.** So a leg in the wrong port can't take the bus over 57 V. One failed open: 56.5 V, calculated, accepted.
    - **If four don't fit:** two at the leg ports only if a leg plug physically can't go into an arm port, so another plug type. A label or a check by program isn't enough.
    - **Room: about 470 mm² for four.** Only the placement on 80 x 110 mm shows whether it fits.
    - **Inrush as drawn is too fast** (by hand, TI SLUSEE5E equation 3: 0.63 x 12 V / (R x 22 nF); old table value of 0.5 A in 11 ms was wrong). New capacitor at its largest (56 uF) plus the motors, 50.4 V:

      | Motors on the port | 10k, as drawn: 1.5 ms | 47k: 6.9 ms | **100k: 15 ms** |
      |---|---|---|---|
      | none | 1.9 A, 97 W at first | 0.4 A, 21 W | **0.2 A, 10 W** |
      | 100 uF | 5.4 A, 270 W | 1.1 A, 57 W | **0.5 A, 27 W** |
      | 300 uF | 12 A, 617 W | 2.6 A, 131 W | **1.2 A, 62 W** |

      - **Port 6 with 10k** comes close to its own trip (6.1 A at the lowest) at 100 uF of motors and trips above about 120. So 10k is out for port 6 even without a new capacitor, and likely for the limbs.
      - **Proposed: `R?04` from 10k to 100k at P1-P4, P6 and P7,** TI's own starting value. Switching off isn't touched, it goes through PD.
      - **Ports 6 and 7: 100k does NOT pass** (Infineon BSZ146N10LS5 rev. 2.3, diagram 3, read by eye). At 50 V it allows about 0.7 A for 1 ms, 0.27 A for 10 ms and 0.15 A lasting, **at 25 °C**. At 85 °C about half. 100 uF of motors need 0.5 A over 15 ms. As drawn (10k) it's 5 A over 1.5 ms, far outside.
        - A slower ramp alone doesn't save it: 100 uF would need about 70 ms, 300 uF over 200 ms.
        - ***Proposed:* a transistor made for slow switching-on (hot-swap type) as the first one of each motor port.** Which one: after the motors' capacitance is measured. **Until then no port 6 or 7 with real motors on the bench.**
      - **Decided (coordinator): hot-swap types, chosen after the motors' capacitance is measured. **It's measured at 3 V at most** (lymb, coordinator), so it's an upper value: right for switching on, **too good wherever the capacitance would help,** there count zero. No real motors on ports 1-4, 6 and 7 until then, bench included.**
      - **Ports 1-4: open,** Nexperia's sheet for PSMN5R5-100YSF is still missing. With 1.2 A at 300 uF I expect the same answer.
      - **Side effect:** into a resistive fault the transistor heats about ten times as long. The port test before each switch-on has to find such a fault first (25 mA, it sees anything under about 200 ohm).
    - **Emptying below 5 V:** about 5 s per port (47k beside 210k; port 7 has only the 47k, 6 s). Port test and start wait must allow for it.
    - **Sensor see-through, after audit:** if the sensor sees only half of the transistor's own rise, 100 °C is too high (126 inside). **Then hardware 95, sit 80, warning 70 °C, and the target at 11 A is 55.** That holds until the distance is measured. From 80 to 95 °C: about 17 s at a lasting 32 A (`U2` cuts after 0.7 s anyway), 1.5 to 2 minutes at 11 A with dead blowers. Two estimates of heat capacity are behind that.
    - **Strike parts, after audit:** base of the PNP through 100 nF, so a comparator that sticks on ends the strike by itself; a PNP that shorts puts 4 to 5 W into the 680 ohm, which becomes a fusible type. 15 V Zener at the strike transistor's gate. 1 uF from the comparator's plus to its own minus. PNP emitter straight on the pack side of the shunt. **Hot leakage of FDC86244 isn't in its sheet: measure several at 125 °C before drawing,** under 40 uA for all loads on the gate supply.
    - **Reference, corrected while drawing (2026-12-22): TI LM4050-N, A grade, 2.5 V, not the REF35.** The threshold hangs below the shunt's pack side, and the REF35 can only make a voltage above its own ground. LM4050: 0.1 % and 50 ppm/K, so 0.6 % at 125 °C instead of 0.25 (TI's sheet). Nominal trip lowered from 147 to 145.7 A, so the top stays at 162 A. **Window about 130 to 162 A,** by hand. The LM4040 stays out for this, it only makes the 5 V supply.
    - **Hold, as drawn, by hand:** 6.8 V Zener plus the transistor's threshold gives about 7 to 9 V; 470 pF bring it on in about 0.1 us. 1 M in the DC path puts about 40 uA on the bus while the breaker is off, under 1 V.
    - **Strike diode: onsemi ES1D** (200 V, 30 A surge for 8.3 ms, 7 pF, 15 ns recovery; sheet rev. 5). Fits.
  - **Extra area, estimate:** about 500 mm2 with 10 clamps, 650 with 12. The board is full. Whether it can grow is with rose.
- **Gate cell as drawn in `8c9cc28c`, multisim 2026-12-23** (rose `95bd54b2`, 104 runs, predicted; its trip and latch times are still typed in): **passes** whole (share 0.58, `SRC` -24.1 V, 87.3 V), with one trace or one 200 ohm open, with one transistor missing (0.59, `SRC` -26.1 of -27 V), with the collector resistor open. **Fails** with the PNP's base loose or the PNP missing: an ordinary stop doesn't open the breaker at all, and in a dead short the share reaches 3.1.
  - 5a finds that before every arming, the full-gate check after every switch-off. **In between, no stop opens the breaker.**
  - **Second PNP at each pad, drawn 2026-12-23** (audit): own base pair, own collector resistor. nerv's idea of firing the strikes at every stop is withdrawn: a strike only pulls the pad to ground, and with the source below ground the gate is on again. *Not simulated as drawn.* Hot leakage of the PNPs on `U2`'s gate supply doubles.
- **Fast trip and latch, multisim 2026-12-23** (rose `5f72dfc9`, predicted): **after a real short the stop latch might never have set.** The strike ends after 2.4 to 3.3 us, and a weak `BSS123W` can't empty `C185` (470 nF) in that time. multisim's assumption is realistic: Diodes' sheet allows 2.0 V threshold and 80 mS. The start test hides it, its strike lasts 60 us.
  - **Changed as audit asked: the trip acts behind the slow parts.** 2.2k between `U51` and latch 2's clear input (`L2_CLR`), copy 2 and copy 1's own second transistor (`Q92`) pull there. Copy 1 pulls `STOP_CLR` directly, where `C11` sits behind 470 ohm. Gate resistor 10k instead of 47k, trace short and right beside the transistor, away from the pads and gates (290 V/us): under 1 us with the weakest `BSS123W`, by hand. `C185` stays 470n. (An earlier fix with a self-holding gate is out.)
    - A shorted trip transistor is a stop. An open one shows at the start test, except that copy 1's two hide behind each other only if both latches aren't read separately: **firmware reads both latches.**
    - The clock of the fast gate bits waits 2 to 3 us longer (`C1038`), because `STOP_KILL` now falls after about 1 us.
  - **Shunt inductance and false trips:** Vishay gives 0.5 to 5 nH for the series. Fastest rise at the breaker with a short at one limb, coil and four capacitors per feed: about 10 A/us (scratch copy of multisim's port model). The trip then sees 43 A at 2 nH and 59 at 5 nH, **with 64 A flowing before about 107 and 123, the lowest trip is 131.** So no false trip by these numbers, but at 5 nH only 8 A of room. **Audit's rule: at most 3 nH with the sense traces, measured on the finished board before the first powered run. Above that back to audit.**
- **multisim must also show for A:** the choke's real saturation curve at 225 A; ringing against the bus capacitors at plug-in, at a load step and with motors that draw constant power; the ripple case with tolerances and temperature, or a lowest trip of about 150 A; the latch at power-up and with a fading supply (hart's fast trip lost its supply before its latch had set, and closed onto the short again); the freewheel diode open and shorted.
- **Choke:** Vishay IHLP6767GZER1R0M01 (sheet 34000), second source Bourns SRP1770TA-1R0M with practically the same pads. Read off the makers' graphs, which end at 75-80 A; the rest is extrapolated:

  | | 0 A | 50 A | 75 A | 150 A | 225 A | worst peak by nerv's estimate |
  |---|---|---|---|---|---|---|
  | Vishay | 1.10 uH | 0.99 | 0.88 | 0.57 | 0.36 | 230-270 A |
  | Bourns | 1.00 uH | 0.87 | 0.66 | 0.21 | 0.07 | 280-310 A |

### Brief contact breaks at the neck plug (estimate by nerv, not simulated, not measured)
- **CORRECTED 2026-12-22: a short seat break may latch neither port.** `D49` ties `C179` (10 uF) to `SEAT_OK` without a resistor and `U33` is only sure to sink 5 mA, so `SEAT_OK` stays up for about 0.5 ms more (typical), **4.5 ms at worst**. The filter alone is 44 us (`SEAT1`) and 53 us (`SEAT2`); the earlier "off for good after 45 us" was wrong.
- **The processor's pin 42 sits directly on `SEAT_OK`:** set wrongly as a high output it can defeat the seat check.
- **Fix, *on paper; audit read it, not signed*:**
  - `D49` to `U44`'s clear pin instead of `C179`; `U53` drives that pin through 2 x 2.2k, `R205` moves to it. Any break `U33` sees then latches port 6.
  - One BAT46WJ each from `SEAT_OK` to `P5_EN` and `P6_EN` as a second path.
  - Processor pin 42: BAT46WJ from `SEAT_OK` (cathode at the pin) with 47k beside it for reading. The pin can only pull low. **`R100` stays 10k:** at 85 °C the two direct diodes could leak about 66 uA at worst (scaled from Diodes' BAT46W, DS30044; Nexperia's BAT46WJ sheet is missing, check before ordering). 22k would leave `SEAT_OK` at 1.85 V, 10k leaves 2.6 V, 2.0 are needed. (4.7k alone doesn't work: `SEAT_OK` stays at 1.8 V, audit.)
  - **Start test, both ports:** hold `SEAT_OK` low, raise `P5_ENM`, then `P6_ENM`: each port must stay off, also after letting go. Otherwise no arming. It also finds an open `D41`, `D68` or `D49`.
  - **4.7k from `P5_ENM` and from `P6_ENM` to ground** (audit). With a hung processor `U35`'s outputs go open and only 22k hold EN down. Hot, worst diodes (33 uA each, assumed): EN 1.45 V at port 5, up to 2.2 V at port 6, off is only sure under 1.1 V, so the port would stay on. With 4.7k: 0.58 and 0.87 V. Room for about 125 uA per port in all. An open 4.7k stays hidden.
  - **`D41` must become a BAT46WJ:** today's BAT54WS leaks more, no hot maximum known. Today's circuit may already have this fault.
  - Ports 1-4 and 7: 0.60 V at most, because `STOP_KILL` only has 100k. No change.
  - A shorted direct diode at port 5: neither port arms (audit). While running nothing switches off and an open seat still works; the next start shows it.
  - Stays hidden: an open direct diode, one shorted 2.2k, a shorted diode at the processor pin (harmful only with wrong firmware on top).
  - **Intended:** a seat break alone no longer restarts port 6's 150 ms wait. A head stop still does (`Q47` empties `C179`).
- **Gate PNP `Q70`/`Q80`, two sheets read** (2026-12-22; BC857C is too weak, audit). Neither gives a hot leakage or a base current limit.

  | | Voltage | Collector | Peak | Gain | Leakage at 25 °C | Package |
  |---|---|---|---|---|---|---|
  | **ROHM 2SAR552P5, proposed** | 30 V | 3 A | 6 A, 10 ms | 200 at 0.5 A | 1.0 uA at 30 V | SOT-89 |
  | ST 2STR2160 (DS5868 rev. 4) | 60 V | 1 A | 2 A, under 5 ms | 45 at 1 A | 0.1 uA at 60 V | SOT-23 |

  ROHM's safe-area curve allows about 2 A at 12 V for 1 ms, read off the figure. ST's part has no room above the 2 A wanted. **Audit: may be simulated, not signed. Base current under 150 mA** (the highest the sheet uses). `HS_G` pulls straight on the base, so without a resistor it would be up to 0.6 A. *Proposed, not drawn:* 100 ohm in series with each base, 142 mA at 15 V. Low end of the gain curve, cold, at the peak. At 125 °C a fifth of the pulse heat is left. **Hot leakage has to be measured** at 125 °C and 15 V, at least 5 parts. With the floating supply of 1 mA it hardly matters, but it counts into the 50 uA for the fallback.
- **Breaker with the new PNP, multisim's prediction** (rose `a9193547`, multisim's own model, not nerv's netlist; 2026-12-22). Nothing drawn yet.
  - **Without resistors no:** the PNP beats the gate clamp, `HS_SRC` goes to -48 to -60 V.
  - **100 ohm base and 10 ohm collector, both gate lines whole: passes.** `HS_SRC` -24.1 V (limit -27), share 0.58, 87.5 V, emitter 1.1 A, base 0.08 A. *Not modelled:* the PNP's saturation and storage time.
  - **One gate clamp's TVS shorted: passes** (with the BC857C), share up to 0.59. Closes OPEN 1 once audit agrees; to be repeated with the final PNP.
  - **Gate line broken well before a short: FAILS** with today's 1 M, share up to 2.0 hot. A smaller resistor from base to source helps: share 0.62 at 100k, 0.54 at 47k, 0.57 at 22k (multisim's message; the file has 47k only).
  - **47k is out** (audit 2026-12-22): `HS_SRC` still reaches -27.8 V hot and -28.0 cold in that case (limit -27, U2 takes -30). And two of them take 0.51 mA, while U2 guarantees 80 uA, so a failed floating supply would open the breaker within about 10 to 15 ms and drop all motors. **1 M, the 50 uA rule and the floating supply as an improvement all stay.**
  - **A line broken long before a short is no longer survived but prevented and noticed** (audit wants both). **Both drawn 2026-12-23, circuit only, not simulated, not placed:**
    1. **Each line doubled.** Trace A is net `Qn_GL` with its 4.7 ohm at the driver (`R930`, `R940`), trace B is net `HS_G` with its 4.7 ohm in the cell (`R931`, `R941`). They meet in the cell, where the PNP's base, the 1 M and the pad diode now hang too. No extra parts, and two different nets, so no router can merge them. One broken trace: 4.7 ohm instead of 2.35.
    2. **Readback:** three followers (`U95`, OPA4376) and a second ADS7128 (`U94`, address 0x11). Whole gate about 0.52 V above the source, empty about 0. Resistor errors up to about 0.12 V at 70 V, so the limit is 0.26 V. Filter 10 ms, five readings: about 50 to 75 ms by hand. `U95`'s input current hot is only a typical curve in TI's sheet; 10 nA would be 10 mV. Five inputs of `U94` are free for `HV_REF`, charger inputs, `P5_IN` and heat sensors.
       - **Error with buffers and heat** (asked by audit, by hand): 1 % resistors 0.116 V at a pad of 70 V. Temperature drift of the resistors, 1 M against 11 M: up to about 0.1 V if they drift 300 ppm/K apart over 60 K (types not chosen). Buffers: offset under 0.3 mV, input current about 1 mV per nA, **TI gives no hot maximum,** so up to 10 mV taken for 10 nA. Together up to about 0.23 V of the 0.26: **too tight as fixed numbers.** With the zero taken at every start (FIRMWARE.md) only what changes after that counts, about 0.1 V.
       - **Fast bit per gate, drawn 2026-12-23** (`C1040` to `U98`, by hand, not simulated): two 22 pF in series from each pad against 100 pF, comparator, dual flip-flop. Adds no DC load. Details in `nerv.loon` and FIRMWARE.md 5b. **`U94` is now full but for one input:** `HV_REF`, charger inputs, `P5_IN` and heat sensors need another chip.
       - Whether the I2C bus carries a reading every 5 ms beside everything else hasn't been worked out.
  - **New PNP drawn:** `Q70`, `Q80` 2SAR552P5, base two 200 ohm in parallel (`R936`/`R937`, `R946`/`R947`), collector 10 ohm (`R938`, `R948`). Not signed: hot leakage still to be measured at 125 °C and 15 V, at least 5 parts.
    - **By reading: a loose PNP base leaves that gate full,** because the pad diode blocks the way back. Its transistor then stays on at a normal switch-off. The readback has to see it. The 2 holds act through the same PNP and don't help; only the strikes go straight to the pad.
- **Three figures, don't mix them** (2026-12-22): as drawn today up to about 4.5 to 5 ms for both ports; with the fix and today's fast filter 0.12 to 0.16 ms; with the slower seat check on top about 3.3 ms, a maximum audit has withdrawn until the fix is drawn. **All three mean current gone, not voltage gone:** `R101`/`R102` take about 100 ms to bring port 5 under 10 V, and port 6 keeps whatever the neck motors' capacitors hold (not measured).
- **Seat open to current gone, with the fix, worst parts by hand:** filter 72 us (10 nF C0G; X7R 87), `U33` 5, 470k at EN 26 with 50 pF (not in TI's sheet, measure), chip 6, gate 1, cable 10. **About 0.12 ms, up to 0.16.**
- **Only the 48 V pins open** (there are two in parallel): the head's 16 uF empties and is refilled when the contact closes. Port 5 trips when it has dropped by about 2 to 2.5 V: after about 0.05 to 0.1 ms at 48 to 20 W. It latches off. From about 1 ms on the 16 uF is empty and the peak could reach about 140 A.
- **Missing in this estimate** (nogn): `L11` (15 uH, 4.7 ohm beside it) and `U32`, which cuts at 3.6-5.9 A. nogn expects `U32` to open first and port 5 to stay closed. multisim has to show it.
- **Slower seat check** (coordinator agreed 2026-12-22 on conditions; **audit: times confirmed, circuit not signed until these parts are in; not drawn**):
  - `C94` 470 nF, `C95` 390 nF, X7R 5 %, at least 25 V. **A break of up to 1.0 ms passes, off after at most 3.3 ms** (gryp, audit). **audit has withdrawn that maximum; to be worked out again once the fix is drawn.** It doesn't hold while `D49` empties `C179` through `SEAT_OK`: add up to about 4.5 ms. With 250 mV of ground lift 0.44 ms.
  - 10k from each capacitor to `U33`'s inputs and a separate 10k to each processor pin: TI doesn't allow the inputs above the chip's own supply. PA4 and PC0 not checked, ST's sheet is missing.
  - `R93`, `R94` each two 11k in series, 0805 0.5 W: one shorted would let 48 V into the 3.3 V unnoticed.
  - The earlier diodes with 1k from `P6_EN` and `P6_CLR` to `P5_ARM` are dropped, see the fix above. `D41` BAT54WS -> BAT46WJ. Firmware: `P6_ENM` low on any `SEAT_OK` low.
  - 48 V on a seat wire: at most 0.14 ms, **only with the fix above** (today `C179` delays this as well).
  - Breaks add up, recovery takes about 11 ms.
  - **Time available if the plates tip apart: 0.36 ms at 1 m/s in all** with SEAT 0.3 mm late (gryp's new pads, calculated; with power 0.3 mm early as well a pole can open first in some directions; 1 m/s is only a round number, gryp expects 0.6-1.1 m/s for the design knock, more in a fall). Filter, latch, chip, gate and the current's fall must all fit in it. With the fix that is enough up to roughly 2-3 m/s, only while no two pins differ by more than 0.3 mm in height (audit).
  - **Port 6 goes through the same lock and takes about 5 ms today,** because `D49` first empties `C179`. See the fix above.
  - `T1` pad under `SEAT2` while turning (about 28-35 degrees): no DC on the pair, `SEAT2` reads about 3.0 V = open. Not mistaken for gas.
  - **Alternative from audit, not decided, now favoured:** port 5 off at once after about 0.05 ms (filter only, the rest isn't added up), latched only after 1 to 3.3 ms. Needs a detector for 48 V ahead of the clamps and a limit on repeats. nogn's contact test decides.
  - **Tear inside the coil or ball:** `SEAT` and 48 V run in the same strip. An arc in series with the load is never seen by the current limits. Open (gryp, audit).
  - **Head coming off** (gryp, calculated, mini not drawn): turning the lock opens the seat contacts at least 4.8 ms before the 48 V ones. A broken bolt leaves the lock closed; then the wires need about 20 mm of slack and the seat wire has to tear first (neither drawn). **If the plates themselves part, the 48 V may open first,** tipping or straight: arc likely. gryp plans one seat contact beside the 48 V pins and one opposite. By gryp's calculation it fits (not drawn) and the seat contacts then open first whichever way the plates tip, but only about 0.8 ms ahead at 1 m/s, 0.4 ms with tolerances. That's less than nerv's 3 ms: the arc gets shorter, it doesn't go away. gryp recalculates the 4.8 ms for turning with the new pads; it has to stay above 3 ms. **At least 45 mm** from any possible arc at the neck joint to the nearest gas opening or cell (gryp, skul; on rough shapes, 64 mm or more today). **Conditions, none built or tested:** the cell tunnel is tight (hart: 0.2 bar, cable holes included); gas leaves sideways and backwards only; the head's own 48 V wires are held firmly at its base; the seat wire opens before a 48 V wire tears in the ball or at the coil; skul checks again on the final head. A head that tips while tearing off, and flying hot metal, aren't covered.
- Open: how long real contacts open on the robot (nogn's neck test).

### Distances for the 48 V side (coordinator 2026-12-22, IPC-2221C table 6-1, 51-100 V)
Not yet in the board or its rules.

| Where | At least |
|---|---|
| outer layers under solder mask | 0.3 mm |
| bare pads and leads against each other | 0.5 mm |
| bare copper on outer layers | 0.64 mm |
| inner layers | 0.1 mm, 0.2 where there's room |

It counts for every net that can reach 51 V or more in a fault. Nets that reach 31-50 V: 0.4 mm between bare pads. A chip whose pads are closer needs a signed reason of its own.
- **In the works:** more clamps, shorter trip delay (multisim). What would trip it by mistake: nobody has measured the motors' current ripple. Closing `Q2`/`Q3` with 2 V left can draw up to 67 A for a moment (2 V / 30 mohm, by hand).

## Battery lead and the breaker's voltage spike (mini, 2026-12-22, *proposed*)
- **Pack, pack lead, panel plug and the lead to `J1`: 1.0 uH at most in total.** With 0.3 uH assumed for the pack and its plugs (hart to confirm), that leaves about **500 mm of lead in all**, plus and minus side by side or twisted (0.06-0.12 uH per 100 mm, calculated). Target at most 80 V at `VIN_F` when `Q2`/`Q3` open a dead short.
- `D1` + `D79` (5.0SMDJ54CA) take part of the energy and `D72` (SMF58A) turns `Q2`/`Q3` partly on above that. By hand estimate one FET alone reaches 0.33-0.75 of its safe area from 85 °C; up to 0.90 if the clamps are twice as resistive as assumed. **multisim has to confirm it.**
- The TPS48111's 60 V/us limit is met on VS (`R177`/`C183`) but not on CS+, CS- and ISCP. Question for TI is open.

## Below ground (2026-12-22, from data sheets, *not simulated on nerv*)
- **Input:** a pack that switches off a short can pull `VIN_F` to about -2.6 V for 0.1 ms (hart). Only `U1`'s IN pin is exposed (limit -0.3 V); `D81` lets its ground follow. The rest sits behind diodes, `Q1` or 187k.
- **Limb and neck outputs:** `D61`-`D66` carry the current and hold about -3.5 V. The TPS48111's SRC pin allows -30 V, and its sense pins sit on the bus side of the FETs.
- **Open:** a dead short on `VBUS48` itself. **It pulls the bus to about -22 V for a moment, before any breaker reacts** (nerv's own model, without `D3`'s forward direction; see "What rests on the 5 nH runs"). **multisim with `D3` and six port clamps conducting (rose `ab1a61e8`, predicted): the -1 V isn't met for any hard short near the board, and the clamps can't change that.**

  | Short through | bus `VBUS48` | a port's `CS-` | below -1 V |
  |---|---|---|---|
  | hard, right at the board | down to -14.2 V (-12 to -18), 290 V/us | down to -24.2 V (-18 to -27), 150 V/us | 1.5 us |
  | 0.1 uH | -6.0 V | -7.4 V | 7 us |
  | 1 uH | stays above ground | stays above ground | |
  | 30 mohm | +2.6 V | -1.2 V | |

  - It isn't lower after the breaker has opened.
  - **Next is a measurement, not more paper:** scope at one port's `CS-` during a short, together with the port measurement already on the bench list. Pass mark: never below -1 V, at most 60 V/us.
  - **Audit 2026-12-22:** after a hard short on the bus the port chips may be damaged, if no port is used again until each has shown that it switches off and trips. **A short at one leg is different:** that port's chip has to live long enough to switch off, or the breaker trips and the robot falls. There `CS-` goes to -19 V.
  - **May `CS-` get a resistor like `CS+`? Yes, but it isn't a cure alone** (TI SLUSEE5E, 9.4 and equations 28 to 31; by hand, *no circuit* until multisim has run `SRC` at the ports). TI means a ferrite bead there and asks for a low resistance. Every ohm counts because `CS-` draws 160 to 200 uA. **With 100 ohm, 18.3 mV (16 to 20):**

    | Port (shunt) | trips earlier, if nothing else changes |
    |---|---|
    | 1-4 (2 mohm) | by 9 A: 44 A becomes about 35 A |
    | 7 (10 mohm) | by 1.8 A of 15 |
    | 5 and 6 (25 mohm) | by 0.7 A of 8 and 7 |

    - **Short-circuit trip: can be set back** with about 1.17k more at `ISCP`, the same at every port. Extra spread at the limbs up to about 2.3 A each way.
    - **Slow trip at the limbs:** about 23.7k instead of 37.4k at `IWRN`. Extra spread about 1 A each way, at 16 A.
    - **Current reading:** about 9 A too high at the limbs even with no current. Can be subtracted, about 1 A stays uncertain.
    - **What it brings:** at -19 V about 0.18 A through the pin instead of no limit at all, at -24 V 0.23 A. TI allows 100 mA between `CS+` and `CS-` for 1 ms and says nothing about current to ground. **The -1 V stays violated.** For that a clamp from ground to the pin is needed as well, which works only because of the resistor. Its hot leakage shifts the trip again, 10 uA is 0.5 A at the limbs.
    - `ISCP` has its 5.23k already, but a leaking clamp there would shift the trip far more: 1 uA is about 2.8 A.
    - None of it slows the edge: 60 V/us are allowed.

**Every pin of the port chips on the bus or on a port's output** (for comparing with multisim's figure; TI TPS4811-Q1, SLUSEE5E, 6.1; from `nerv.loon`, nothing simulated here). Ports 1-4 `U11`-`U14`, 6 `U16`, 7 `U49`, all on `VBUS48`.

| Pin | Hangs on | Through | Lowest allowed |
|---|---|---|---|
| 20 `VS` | bus | directly; next board 100 ohm and 1 uF | **-1 V to ground,** -60 V to `SRC` |
| 17 `CS-` | bus, behind the shunt | **the shunt only** (2 mohm at ports 1-4) | **-1 V to ground,** -60 V to `SRC` |
| 18 `CS+` | bus | 100 ohm | **-1 V to ground,** -60 V to `SRC`, at most 0.3 V away from `CS-` |
| 19 `ISCP` | bus | 5.23k (ports 1-4), 10.7k (port 6), 9.09k (port 7) | **-1 V to ground** |
| 13 `SRC` | between the two transistors: follows bus and output while on, the output's dips through a body diode while off | directly | -30 V to ground |
| 14 `PD`, 15 `PU` | the gates, so `SRC` | 10 ohm, 10k | -30 V to ground, -0.3 V to `SRC` |
| 12 `BST` | `SRC` | 1 uF | -30 V to ground, -0.3 V to `SRC` |

- **For how long: the sheet gives no time for any of these voltages.** So they hold for every moment, however short. The only time in the table is a current: 100 mA from `CS+` to `CS-` for 1 ms.
- **Speed:** `VS`, `CS+`, `CS-`, `ISCP` at most 60 V/us, no time given either.
- **`CS-` is the weakest one:** no resistor limits its current. If the bus sits at -22 V, about 0.2 A flows through 100 ohm at `CS+` and about 4 mA through 5.23k at `ISCP`, by hand, if the pins hold at about -1 V. TI gives no allowed current for that.
- **`D3` alone can't meet the -1 V,** even as an ideal copy of its sheet: up to 3.5 V forward at 35 A (Diodes DS19002), and a dead short brings far more current. multisim's figure confirms it: -14.2 V.
- **Port 5** (`U15`) has the same pins with 100 ohm and 12.4k, but on `P5_IN`, ahead of the breaker, not on the bus. Its output has `D65`. A short on the motor bus reaches it only through `VIN_F`: `SRC` as above.
- Pins 1 to 10 hang on logic or ground, on neither the bus nor an output.

## Named exception: RS1 to U2 and U3 (coordinator 2026-12-22)
Up to 10 mm for this one shunt only (9.2 mm and 7.2 mm today), because the breaker FETs, `J5` and the input copper take the space next to it. Conditions: a tight pair from the inner edges of the shunt's pads, no other current in those tracks, not beside a switching node, filter at the chip, and multisim shows no false trip in normal walking and the 5.4 us trip still holds.

## Rev A3: input shunt RS1 = 1 mΩ (Cam OK 2026-12-22)
**Measuring resistors, corrected 2026-12-23 (found by brake; Vishay 30108, 11-Dec-2023, pages 1 to 3):**
- **Footprint was wrong for everything under 5 mohm.** `RS1`, `RS20` (1 mohm) and `RS11` to `RS14` (2 mohm) have terminals 2.21 mm long, not 1.19. Now KiCad's `..._T2.21mm`: big pads 3.30 instead of 2.29 mm long, small pads unchanged. `RS15`, `RS16` (25 mohm) and `RS17` (10 mohm) were right. **Old boards have the old pads.** Room around the longer pads is only checked with the next placement.
- **Drift:** 250 ppm/K at 1 and 2 mohm, as already used in the trip windows.
- **Ageing: the sheet's test limits are 1 % plus 0.5 mohm.** On paper 51 % at 1 mohm, 26 % at 2 mohm, 6 % at 10, 3 % at 25. The trip windows only assume 1 %. Vishay writes that typical parts do better, but promises no more. If `RS20` aged by all of that, the fast trip would come at about 100 A or 300 A instead of 147. **Audit 2026-12-23, enough for the first robot:**
  - `RS1` against the sum of the ports at every start with at least 10 A flowing (brake's test pulses, for example), while running only above 10 A.
  - Every shunt against an outside meter: before the first run, after the first 10 hours with motors, then every 100 hours. Two currents each, so the zero drops out.
  - **More than 5 % off: no start, replace it, tell audit.** Before free walking: a type whose maker promises its ageing (brake searches for both boards), or a check of `RS20` at every start.
- **Types that promise their ageing** (found by brake, makers' sheets, `BRAKE.md` `7ac6cf2f`, #222; nerv hasn't read the sheets, price and stock open):
  - **Drawn: Isabellenhuette BVR** ([sheet](https://www.isabellenhuette.com/hubfs/Files/Data-sheets/BVR.pdf), issue 12 September 2024), audit's yes 2026-12-23. `RS1`, `RS20`: **BVR-M-R001** (Manganin, 7 W at 70 C, 14 K/W inside). Limbs: **BVR-I-R002** (Isaohm, 6 W, 14 K/W). Real 4 terminals, under 3 nH, 50 ppm/K, less than 0.5 % after 2000 h at rated power up to 140 C inside.
    - **Pulses** (brake, read off page 5 by eye): 64 A for 0.3 s is 1.2 J, the curves allow about 4 to 5 J. 600 A for under 1 us is below 0.4 mJ; the curve starts at 0.1 ms with over 2 J. The sheet says nothing about shorter pulses.
    - Breaker's window with it, by hand (1 % + 0.5 % ageing + 0.5 % for 100 K): **about 134 to 160 A,** inside what multisim has simulated. The table below is for the old WSK2512.
    - 10.1 x 6.6 mm, KiCad `R_Shunt_Isabellenhuette_BVR4026`. All six together about 320 mm2 more. **If the limbs don't fit:** WSK2512 with audit's measuring rule, first robot only (audit).
    - **Footprint and wiring compared by audit 2026-12-23,** `FOOTPRINTS.md`. Turned by 180 degrees it still fits: silkscreen mark and a look at all six before the first power. **Open:** height (4 mm assumed), price, stock. **The 3 nH get measured on the finished board.** Higher: the trip is looked at again with the real figure (audit).
  - Bourns CSS2H-2512 (1 and 2 mohm): 2512 size, at most 1 % after 2000 h plus 0.5 % from soldering, 75 ppm/K. **Only two terminals,** so the layout decides how exact it is. Bourns advises against it where a failure may injure someone, unless approved in writing: Cam decides about that before any order.
  - 10 and 25 mohm: WSK2512 stays.
- **Trip points with 5 % of ageing plus 1 %, by hand, for today's WSK2512:**

  | | before | with 5 % + 1 % | |
  |---|---|---|---|
  | breaker, fast trip | 131-163 A | **about 125-169 A** | 17 % above the 107 A of normal use. 169 A isn't simulated, multisim has stopped at 163 |
  | limbs, instant | 37.3-52.8 A | 34.7-57, under rose's 35 A | **changed to 48 A: 37.7-61.5.** After 0.75 A of hot leakage about 5 % above rose |
  | port 5, instant | 6.8-9.1 A | 6.4-9.7, under nogn's 6.6 A | **changed to 8.8 A: 7.1-10.8** |
  | port 6, instant | 6.0-8.1 A | 5.6-8.6 | stays, needs 3.8 |
  | port 7, instant | 12.8-17.3 A | 12.0-18.5 | stays |
  | port 5, slow | 3.7 A typical | about 3.1-4.3 | **stays** (audit 2026-12-23). nogn's 3.28 A was out of date: their board limits itself to 2.2-2.8 A |

- **Port 5 keeps `RS15` (WSK2512) and 3.7 A** (audit 2026-12-23), with the same measuring rule as the other WSK. gryp's contacts see at most 4.3 A for good. **The ways below come back only if nogn raises the limit** (USB-C charger in the head: 2.7 to 3.4 A). Audit's conditions for the VMK then: exactly `VMK-R025-0.5-PMA`, at least 3.32 A measured on every board with the measuring error taken off (3.36 A calculated), pads l 3.7, w 1.9, a 0.95 mm, compared by audit. Its terminals are tin-lead, so not lead-free.
- **A short at one limb can trip a healthy limb's port too** (multisim 2026-12-23, predicted, neighbour at 30 A; at any load, even at 0.1 A it's 124 mV). The bus dips and comes back, and the neighbour really draws 47 to 64 A for a moment: **156 to 204 mV against my lowest trip of 75.** No filter helps, the current is real.
  - **Accepted by audit for the first robot, only in the support:** see `FIRMWARE.md`, "Instant trip at a limb port".
  - **Before walking without the support it needs a real fix:** a short at one leg must not drop the whole robot.
  - Open: whether the neighbour's transistor survives switching that off, mark 0.5 (multisim).
- **Switched on into a short** (multisim 2026-12-23, by hand from the sheets, +-20 %): `CSD19532Q5B` at the limbs is 6.5 to 10 times over, so it's out. `RS7P200BM` at port 6: share 0.26, up to 0.35 with the lowest gain. ROHM's curve is a typical one less 10 %, so 0.5 is the mark for it.
- **Breaker with 20 ohm instead of 10 at the PNPs' collectors** (multisim 2026-12-23, predicted, 169 A, all rows pass): `SRC` lowest -24.2 V whole, -23.8 with one PNP missing, **-26.2 with one of `Q2`/`Q3` missing and the other's threshold high.** With 10 ohm that last case failed at -27.3. *Not drawn: audit has to approve it first, and the limits of the missing-PNP test then get recalculated.*
- **A short that goes away before the latch has set, and the shortest start test pulse** (same runs): 15 of 16 and 6 of 6 pass, one still running. Both latches are set 0.28 to 0.34 us after the strike begins.
- **Supply dip at the breaker, answer agreed with audit on paper (2026-12-23), drawn after the PNP runs:** one comparator with one filter switches `U2` off **and** sets latch 2 with the same edge, only while `HS_INP` is high. 28.9 V on, 27.2 V off, own hysteresis.
  - **Longest dip under 27.2 V** (multisim 2026-12-23, predicted, -10 °C, bus at 39.7 V): none when the port is shorted at its plug, pack up to 150 mohm. **Shorted on the board in front of the coil: 2.1 us at 105 mohm,** so the filter needs at least 4.5 us. At 300 mohm with 64 A flowing already 13 us, on the board 28 us: a filter doesn't solve that, less load on a very cold, nearly empty pack does. The pack's 65 to 105 mohm are multisim's estimate, hart has to confirm them.
  - **Filter at least twice the longest dip** (audit). `U2` has to keep its gate voltage up during that time.
  - **At every start, in this order:** `BUS_CUT` with `HS_INP` low must set nothing. `BUS_CUT` with `HS_INP` high, ports off, must set latch 2. Then a complete new start.
  - Failure list for the comparator: each pin open, output stuck high and low, supply gone.
- **Lowest voltage at `J1`** (hart 2026-12-23, by hand): 32 V within the pack's limits, floor 31.9. **64 A for a few ms near empty can fall to 25 V,** outside the limits. So the threshold stays and the current gets limited beforehand.
- **Port 5, slow trip: the ways that were looked at** (*by hand, nothing drawn*; hot, aged, both directions). TI only gives the threshold's accuracy up to 30 mV, here it's about 115 mV, so its error is carried on by estimate (+3 / -5 % and 2 mV).

  | | Typical | Lowest | Highest |
  |---|---|---|---|
  | today, WSK2512, 10.7k | 3.7 A | 3.1 | 4.3 |
  | WSK2512, 10.2k | 3.9 A | 3.3 | **4.6** |
  | **shunt with promised ageing (1 % + 0.5 % + 0.75 %), about 10.5k** | 3.8 A | 3.3 | **4.2** |

  The third is nerv's suggestion. **Candidate: Isabellenhuette VMK-R025** (found by brake; [sheet](https://www.isabellenhuette.com/hubfs/Files/Data-sheets/25004-VMK.pdf) of 18 March 2026, read by nerv): 1206, 0.75 W at 70 C, 1 %, 50 ppm/K, under 0.5 % after 1000 h. **Two terminals only,** so the solder joints are in the reading and the sense tracks start at the pads' inner edges. With that about 4.3 A at the top instead of 4.2. gryp's contacts and wires have to take the highest value for good.

The 0.5 mΩ `WSK25120L500FEA` has no JLC stock, so RS1 is now Vishay **`WSK25121L000FEA`** (1 mΩ ±1 %, 2512 4-terminal, LCSC C4248455). The hot-swap and INA228 values were re-derived for it.

| Item | Value | Working |
|---|---|---|
| TPS48111 IWRN (R4) | **37.4k** → 31.8 A | 11.9 × 100 / (0.001 × 32 A) = 37.2k (was 75k) |
| TPS48111 ISCP (R3) | **6.81k** → 114 A, *proposed, multisim still has to run it with the FET's safe area* | SLUSEE5E Eq. 11 (was 4.64k, 80 A): a limb short with 55 A already flowing must not open the input. I(ISCP) spans 13.7–17.6 µA, so the trip spreads about ±12 % |
| TPS48111 IMON (R5) | **2.49k** | Keeps 0.9 × RIMON / RSET × RSNS = 22.4 mV/A (was 4.99k, 22.5 mV/A) |
| INA228 ADCRANGE | **0** (±163.84 mV) | ADCRANGE = 1 is ±40.96 mV = ±41 A, which clips hart's 50 A peaks |
| INA228 CURRENT_LSB | **160 µA** | ≥ 80 A / 2¹⁹ = 153 µA, rounded up. CURRENT reads to ±83.9 A |
| INA228 SHUNT_CAL | **2097 (0x0831)** | 13107.2 × 10⁶ × 160 µA × 1 mΩ |

**Shunt dissipation (WSK2512, 1 W at 70 °C ambient, linear derating to 0 W at 170 °C):**
- **30 A continuous: 0.9 W.** In rating only up to about **80 °C** local ambient (1 W × (170 − T) / 100 ≥ 0.9 W). That's marginal, not comfortable. Keep the copper heavy around RS1, and the firmware breaker at 30 A.
- **50 A for 0.5 s: 2.5 W, 1.25 J.** **Not verified.** The WSK2512 datasheet (30108) gives no pulse curve for this value and points to Vishay's Joule Wizard. Run the Joule Wizard for 1.25 J / 0.5 s single pulse, or measure ΔR after a bench pulse, before relying on the 50 A peak.
- The 0.5 mΩ part dissipated half of this (0.45 W at 30 A). Doubling RSNS also doubles the sense-path drop (30 mV at 30 A) and the INA228 signal, which helps resolution.

## Ports (TPS48111 + back-to-back FETs + shunt)
**FAIL AS DRAWN when a port opens into a close short (multisim 2026-12-22, rose `ff25c489`, predicted). No motor on any port until it's solved (audit).** 58.1 V, -10 and 125 °C, limb port, 5 / 10 / 20 nH at the port's clamp:

| Short behind | `SRC` lowest, limit -30 V |
|---|---|
| 0.05 uH | -49.9 / -59.5 / -69.1 V |
| 0.2 uH | -32.3 / -39.8 / -52.6 |
| 0.3 uH | -25.3 / -30.8 / -40.9 |
| 0.5 uH | -18.2 / -21.9 / -28.6 |
| none, opening at 16 and 44 A | +0.6 V, fine |

- The first transistor reaches 102 to 109 V below about 0.1 uH, `CS-` -19 V (allowed -1). Ports 6 and 7 about the same.
- **With a gate clamp as at the breaker:** `SRC` -26.0 V at the limbs, -27.2 at port 6, -27.6 at port 7; at most 87 V; `CS-` still -15.6 V. The first transistor takes up to 10 mJ, not judged against its safe area.
- **Audit's first choice: a fixed coil per port, behind the port clamp, towards the plug.** At least 0.5 uH left at 200 A. *Nothing drawn* until multisim has run 0.5, 0.7 and 1.0 uH.
  - **Which coil, first look by hand** (Wheeler's formula for a round air coil, copper hot at 1.35 x its cold resistance, plain DC, nothing measured). No core, so it can't saturate. A catalogue part for this current hasn't been found: Coilcraft's 2929SQ at 0.5 uH is listed by a distributor at 4.3 A only.

    | Coil, 12 mm mean diameter | uH | Size about | mohm hot | at 10 A | at 16 A (limb's slow trip) |
    |---|---|---|---|---|---|
    | 1.6 mm wire, 9 turns | 0.55 | 15 x 14 x 14 mm | 3.9 | 0.39 W | 1.0 W |
    | 1.6 mm wire, 10 turns | 0.63 | 17 x 14 x 14 mm | 4.4 | 0.44 W | 1.1 W |
    | 2.0 mm wire, 10 turns | 0.54 | 21 x 14 x 14 mm | 2.8 | 0.28 W | 0.7 W |

    - **Price:** the four limb coils take about 850 to 1200 mm2 of the board's 9900 and 1.1 to 1.8 W with 10 A in each. That heat isn't in any budget yet. About 11 g for one 2 mm coil: it needs glue or a clip against shaking.
    - **It has a stray field.** Current is measured with shunts here, not with magnetic sensors, but 200 A next to a sense pair can still couple in. Neighbours at right angles, no sense pair underneath. Distance not worked out.
    - **14 mm is too tall (checked by hand 2026-12-22).** Hard limit in front 11 mm, behind 6. So none of the three above fits.
    - **What fits in height: a longer, flatter tube, 10 mm high.** 1.4 mm wire, 15 turns, about 22 x 10 x 10 mm: 0.56 uH free, **0.54 with solid copper right under it** (computed ring by ring). About 6 mohm hot, 0.6 W at 10 A, 1.6 W at 16 A. 13 turns give only 0.46 to 0.48. 1.2 mm wire, 13 turns, 17 mm long: 0.54 to 0.57 uH, but about 7 mohm. Front side only, 1 mm of height left before solder and tolerances.
    - **A flat spiral doesn't work:** 3.4 mm high and 20 mm across, but copper under it takes half (0.52 becomes 0.25 uH). It would need a hole of that size in every copper layer.
    - **Area for four tubes, 22 x 10 each plus 1 mm around: about 1150 mm2.** By courtyards the board is at about 13,100 of 18,700 usable mm2, both sides (70 %, breaker included, 20 parts without a footprint not). With the coils 76 %, with the third brake channel's field 79 to 82 %. The old board at 84 % was tight. **So by area it fits. Whether four long pieces find a place near their plugs, on the front only, isn't shown:** needs a new trial with boxes.
    - **Air:** each coil fills 10 x 10 mm of the front gap if it lies along the air, 10 x 22 across it. At the lower plugs only 37 % of the gap is open today. So along the air, behind a plug, never two side by side at the plugs' height.
    - A powder-core coil would be smaller but has to show 0.5 uH at 200 A in its own sheet. Coilcraft's XAL1010 (10 mm high) isn't enough: its curves stop at 60 to 100 A, the 0.45 uH type is already at 0.27 at 90 A.
  - **Behind the port today, all on one net:** 2.2 uF, the 58 V clamp, 47k, the diode to the brake bus, two dividers (brake board, `U65`), the port test's diode, then the plug.
  - **Proposed order:** FET, clamp, coil, plug. Diode to the brake bus, dividers and port test stay on the FET's side, under the clamp. **The 2.2 uF goes on the FET's side** (audit), unless multisim shows otherwise. **Each coil gets its own hold, not just solder joints** (audit).
  - **When the port opens,** the coil's current (about 200 A, 10 mJ at 0.5 uH) runs on through the clamp in forward direction. `SMBJ58A`: the sheet allows 100 A for 8.3 ms once (Vishay). 200 A for roughly 30 us is far less heat (under 2 A2s against about 40) but twice the current, and the sheet has no figure for that. **Not shown.** Way out: a Schottky or a second clamp beside it (audit).
  - **Another port transistor, in case the sheet for PSMN5R5-100YSF doesn't come: TI CSD19532Q5B** (SLPS414B, read). 100 V, 4.9 mohm at most at 10 V, 400 A pulsed for up to 100 us, 0.8 K/W, threshold 2.2 to 3.2 V, gate +-20 V. So about as good in heat. **Against it:** junction 150 °C at most, other pads (5 x 6 SON, new footprint). At 72 V its curve allows about 30 A for 10 us, cold case. The predicted 194 A last far shorter, below the curve's range, so **multisim has to judge it.** Without a coil, 740 A is over its limit.
  - **Ports 5, 6, 7:** BSZ146N10LS5 allows 176 A pulsed (Infineon rev. 2.3). If the short there also reaches about 194 A with a coil, it's over. **Audit: over is over, the peak has to stay under with the worst values.** Ways: more inductance, or another FET. Same 3 x 3 mm size: TI CSD19537Q3 (sheet read), 219 A for 100 us, 14.5 mohm, threshold 2.6 to 3.6 V, 1.5 K/W, 150 °C; **too close:** *audit's new rule: the worst peak is at most 80 % of the pulse rating.* 194 A needs at least 243 A. So CSD19532Q5B (400 A), or enough inductance: at most 175 A with CSD19537Q3, 141 A with BSZ146N10LS5.
- **Can +3V3 really reach 5 V? Yes, by two single faults** (asked by audit 2026-12-22, from the circuit, nothing measured):
  1. `U6`'s upper switch shorts: `+3V3` follows `+5V` through `L2`, 5.1 V in normal use, 5.48 V with `U5` at its highest.
  2. **`R26` open, one resistor or one solder joint:** the feedback reads 0 V, `U6` goes to 100 % on time (TI's sheet has that mode) and does the same. More likely than the first, and not in the list before.
  - **Nothing on the board holds the rail down.** `U60` sees more than about 3.7 V and stops latch 2, so all motor ports go off: the robot drops into the support, within about 1 ms (on paper). It protects people, not the chips.
  - **Every part on `+3V3` sees it.** Over their limit by the check: `U4`, `U21`, `U26`, `U42`, `U43`, `U44`. The processor `U7` takes 4.0 V, so count it as lost too, and anything it stores at that moment.
  - **audit 2026-12-22: for a shorted `U6` no change on this board,** `U60` is enough. The same for `R26` open. **The switch in front of `U6` is required before a robot walks without the overhead support;** drawn once the breaker is settled, if there's room (audit).
  - *Way out, not drawn, covers both faults:* a switch in front of `U6` that opens when `+3V3` goes over about 3.7 V, as `U58` does for the 5 V. **Not two resistors in parallel for `R26`** (nerv's mistake, found by audit): with two of 200k and one open, `U6` aims for 6.0 V and still switches fully on.
  - **Fast trip's comparator inputs over their own supply** (audit 2026-12-22). TI allows 0.5 V, or more with under 10 mA. At rest the filtered input is at most about 0.1 V above. **When the breaker opens, the shunt's inductance pushes it up:** with 5 nH (the series' worst case) and 64 A in 0.25 us about 1.3 V at the shunt, 0.7 V at the input. With 600 A in 0.3 us 10 V at the shunt, so close to 10 mA through the 1k. **Not shown to be safe.** **Drawn (`R979`, `R999`):** 1k more between filter and input pin, then just under 5 mA by hand, some 5 ns more delay. multisim reports that current both ways, also at 10 nH, limit 10 mA, and the small 5 V supply staying under 7 V. The threshold input stays below its supply; only with the 10 ohm open can up to 6.6 mA flow.
  - **multisim's port runs with a coil** (rose `c148a64e`, 2026-12-23, predicted, its own model; 58.1 V, -10 and 125 °C; uH = what's really left). *Coil and Schottky not drawn, audit reads the runs first.*

    | Limb, CSD19532Q5B, 10 / 20 nH in the clamp's path | `SRC` | FET | Peak |
    |---|---|---|---|
    | 0.40 uH | -25 / -31 V | 96 V | 224 A |
    | 0.56 uH | -20 / -25 V | 90 V | 180 A |
    | 0.80 uH | -16 / -20 V | 85 V | 141 A |
    | 0.40 uH **with a Schottky beside the clamp,** 20 nH (-10 °C, closest short only) | -18.4 V | 81 V | |
    | 0.56 uH with it | -14.8 V | 76 V | |

    - **Our coil (0.54 to 0.56 uH by hand, tolerance not taken off) isn't enough alone,** 0.56 would have to be left at the worst. **With the Schottky 0.40 passes.** PSMN5R5-100YSF reaches 92 V at 0.56.
    - **The 2.2 uF only on the FET's side:** on the plug's side `SRC` goes to -49 to -56 V. **No gate clamp at the ports:** it costs FET voltage (97 to 99 V).
    - **80 % rule, ports 5 to 7:** BSZ146N10LS5 (141 A) needs 0.56 uH, port 7 about 0.6, and hot it stays partly on for about 7 us with 3.4 mJ. **CSD19537Q3 (175 A): 0.40 for 5 and 6, about 0.45 for 7.** CSD19532Q5B (320 A) fits everywhere.
    - **Port clamp forward:** 232 to 309 A at the limbs, far over its 100 A. With the Schottky still 114 to 140 A for 1.5 us. The Schottky's own current isn't printed.
    - ***nerv's proposal:*** the coil as planned **plus a Schottky at every port,** CSD19532Q5B at the limbs, CSD19537Q3 at 5 to 7. *Needed first:* the Schottky's type with a pulse rating, its current, its runs hot and with a longer cable, the clamp's 114 to 140 A.
    - **Still fails in every variant, the coil doesn't fix it:** `CS-` moves at 108 to 169 V/us at the limbs (60 allowed), 70 to 81 at ports 5 and 7 even with 1.2 uH. `CS+` to `CS-` up to 0.45 V at the limbs, 4.5 at 5 and 6, 2.0 at 7 (0.3 allowed). A dead short on the motor bus takes the other ports' `CS-` to -13 to -20 V for 1 to 3 us. **No motor on any port until that's solved** (audit). The measurement at `CS-` above stays the next step.
  - **Drawn 2026-12-23 at all seven ports, circuit only** (audit's go). By hand and with a scratch copy of multisim's port model, **not run by multisim, nothing measured. No routing and no motor on any port before that.**
    - **Coil: at least 0.6 uH left** after tolerance, heat and peak current (audit). **So the 0.54 uH tube above is out.** Type open. FET, clamp, Schottky, 2.2 uF, brake diode and dividers in front of it (`_OUT`), only the plug behind it (`_PLG`).
    - CSD19532Q5B at 1 to 4, CSD19537Q3 at 5 to 7, symbols and pads from KiCad 10. Schottky drawn as FSV20100V, pulse rating not checked.
    - **Speed at `CS-`: a filter alone isn't the answer, more capacitance at the feed is.** The jump is the FET's current going into the one 2.2 uF there when the port opens. Limb, 0.6 uH, 58.1 V, -10 C, 0.5 nH in the capacitors, 60 V/us allowed:

      | 2.2 uF at each feed | no filter | 0.1 us | 0.33 us |
      |---|---|---|---|
      | 1 (before) | 175 | 86 | about 50 |
      | 2 | 175 | 56 | 40 |
      | **4 (drawn)** | 179 | 29 | **24** |

    - **Why not only the filter:** `CS-` and the `ISCP` tap have to be equally slow. 2.2 % apart (0.1 % resistors, 1 % capacitors) and 0.33 us gave up to 79 mV at the neighbour with two capacitors per feed, 44 with four. A limb trips from 75 mV. So a short at one leg could have switched off the others. **44 mV is not proven to be enough:** the chip's own reaction time to such a short bump isn't in the sheet.
    - **What the filter costs:** the trip comes about 0.33 us later. Highest peak with 0.6 uH: limb 204 A (320 allowed by the 80 % rule), ports 5 and 6 153 A, **port 7 166 A (175 allowed), the tightest.** `SRC` -17 V.
    - **Short right on the motor bus** (5 nH): with the clamps first drawn (Schottky to ground) the sense pins stayed above about -0.75 V, by a simple diode model. Not run again with today's clamps. They fall at **about 60 V/us, right at the limit, no margin.** So port chips still count as damaged after a bus short until each has shown it switches off and trips (audit).
    - **`CS+` to `CS-` over 0.3 V:** covered by TI's 100 mA for 1 ms as long as 100 ohm stay in `CS+` (audit): at most 45 mA at 4.5 V. The filter capacitors sit behind the 100 ohm and add some mA, by hand.
    - **Set-points with 100 ohm in `CS-`** (160 to 200 uA, looks like 16 to 20 mV of shunt voltage):

      | Port | instant trip | slow trip | `RISCP` / `RIWRN` |
      |---|---|---|---|
      | 1-4 | 48 A (37.7-61.5) | 16 A | 6.81k / 23.7k |
      | 5 | 8.8 A (7.1-10.8) | 3.7 A | 14.7k / 10.7k |
      | 6 | 7.0 A (6.0-8.1) | 4.8 A | 11.8k / 8.66k |
      | 7 | 15 A (12.8-17.3) | 7.5 A | 10.2k / 12.7k |

      rose's worst peak of 35 A leaves only 2.3 A at the limbs. The clamps' hot leakage takes more: 10 uA are 0.5 A, see below.
    - **Current reading:** new zero of 9 A at the limbs, 0.7 at 5. `RIMON` at 1-4 3.92k instead of 4.99k so the range still fits: **70.6 mV/A plus 0.65 V.** Port 5 0.45 V/A plus 0.33 V. Firmware has to take the zero off.
    - **A shorted part at a sense pin** (audit: not accepted as first drawn). What one 58 V short to ground would have done, by the sheet's block diagram, not tested:

      | Node at ground | What happens | Port surely off? |
      |---|---|---|
      | `CS-` | looks like a huge current, so it trips, and stays so once the 100 ohm has burned open. Up to 0.6 A through the pins, over TI's 0.1 A | likely, but not if the chip dies first |
      | `CS+` | measured current reads zero, the slow trip is gone, 0.6 A through the pins | **no** |
      | `ISCP` tap | the instant trip is gone, nothing shows it | **no** |

      **So it's drawn differently now: no single shorted part puts 58 V across a 100 ohm.** Two 6.8 nF in series per filter. **Two** clamp diodes in series into 1 uF that stands at 3.3 V through 1 MOhm, not into ground.
      - **Why two** (audit asked how much flows): with a single diode, a shorted one first charges the 1 uF. The other sense line feeds through the chip as well: about 0.54 A through the pins, falling with 50 us, over TI's 0.1 A for about 85 us. 330 nF would only shorten it. With two in series nothing flows. By hand, the pin still stays above about +0.4 V in a short at the plug.
      - *Stays hidden, accepted by audit for the first robot in its support:* one 6.8 nF shorted (that filter twice as slow), one clamp diode open or shorted. **Once per board, before its first powered test: measure each filter's capacitance,** 3.4 nF is right, 6.8 is a shorted part.
      - 1 uF shorted: two diodes to ground, the pin can reach about -1.7 V in a port short, over TI's -1 V, at about 30 mA. Hidden too, **not judged by audit yet.**
    - **Hot leakage: BAT46WJ is out.** About 33 uA at 85 C (scaled from Diodes' BAT46W, Nexperia's own hot figure is missing), 1.7 A at a limb, of 2.3 A in all. **Now BAV21WS:** at most 15 uA at 100 C and full voltage (sheets quoted in distributors' copies), so at most 0.75 A if only `CS-` leaks. The higher forward voltage doesn't matter with 3.3 V behind it: the pin stays at about +1.5 V, by hand.
      - Same at `U2`: its Schottky at `ISCP` (`D97`) would have moved the backup trip by about 400 A when warm. Removed. `D95`, `D96` are BAV21WS now, **each with a second one in series** (`D1171`, `D1172`): a single shorted one would have put the pack across 10 ohm in the `CS-` line.
    - **PORT SWITCHES ON INTO A SHORT: DOES NOT PASS** (audit's question; TI SLPS414B fig. 10 and SLPS549B fig. 5-10, read by eye at 58 V, half of it at 85 C; by hand):

      | Port | trip | time until then, 100k | as heat like | sheet allows, hot | |
      |---|---|---|---|---|---|
      | 1-4, CSD19532Q5B | 45 A | 0.21 ms, 0.19 J | 45 A for 70 us | about 7 A | **far over** |
      | 1-4 with the old 10k | 45 A | 21 us | 45 A for 9 us | about 24 A | over as well |
      | 7, CSD19537Q3 | 15 A | about 0.13 ms | 15 A for 45 us | about 10 A | over |
      | 6, CSD19537Q3 | 7 A | about 0.1 ms | 7 A for 30 us | about 13 A | passes |

      - **10k isn't the way back:** then the brake board's capacitors trip the port, and the port's own capacitors heat it too long.
      - The port test before each switch-on finds a short that's already there. It doesn't cover one that appears within those 15 ms.
      - **Way out, already decided in principle by the coordinator:** a hot-swap type as `FET A`, the only one that takes this heat. Type open. No motor before that. **"45 A for 70 us" is only true for today's transistor:** hot-swap types need more gate voltage for the same current, so they stay in between for longer. Each candidate has to be calculated with its own curves.
      - ***Candidates,* not drawn.** ROHM sheets, read by eye, 58 V, case at 85 C, by hand. Gate: 22 nF plus the largest input capacitance of `FET A` plus 4 nF for `FET B`. Share of the sheet's curve when switching on into a short, at the highest trip:

        | Port, type | `PU` | typical, hot | **slowest gate curve** |
        |---|---|---|---|
        | 1-4 (53 A), `RY7P250BM`, 8 x 8 mm | 39k | 0.71 | 1.29 |
        | same | 27k | 0.58 | **1.05, over** |
        | same | 15k | 0.42 | 0.75, over |
        | 7 (17.3 A), `RS7P200BM`, 5 x 6 mm | 100k | 0.70 | 1.00, over |
        | same | 33k | 0.39 | 0.57, over |
        | 6 (8.1 A), `RS7P200BM` | 100k | 0.28 | **0.39, passes** |
        | 5 (9.1 A), `RS7P200BM` | 10k | 0.07 | **0.12, passes** |

        - **Audit's limit: 0.5 for these two.** ROHM's curve lies 10 % below the *typical* point of failure and guarantees nothing. 0.70 only if the maker tests every part near this point, or after a bench test: at least 5 parts, hot, 1.3 times the current, ten times each.
        - "Slowest gate curve": threshold at its 4.0 V maximum, curve at 125 C, and stretched 1.85 times (limb) or 1.5 times. **The stretch is nerv's assumption** from the sheet's smallest transconductance, not a maker's curve.
        - **So no limb type yet.** `RY7P250BM` would need less than 15k, and below about 27k the brake bus gets close to the trip (audit). Next: types whose maker tests every part. Nexperia `PSMN2R3-100SSE`, Infineon `IPT017N10NM5LF2` and `IPB017N10N5LF` are sold for hot-swap, *sheets not read.*
        - `RS7P200BM` fits ports 5 and 6. Port 7 needs a stronger one or under 33k.
        - **Nexperia `PSMN2R3-100SSE`** (100 V, 2.28 mohm, LFPAK88; sheet of 6 February 2023, sent by Cam). Has its own curve for 125 C: at 58 V about 380 A for 10 us, 86 for 100 us, 24 for 1 ms, read by eye. **The sheet doesn't say that this curve is tested on every part,** only the avalanche energy. The curve stands under "Limiting values". Audit decides which share counts. Case at 85 C, interpolated between 25 and 125, largest input capacitance and threshold:

          | Port, highest trip | `PU` | curve as in the sheet | slope 1.5 times flatter (nerv's assumption) |
          |---|---|---|---|
          | **7,** 17.3 A | 100k | 0.32 | **0.41, passes at 0.5** |
          | 1-4, 61.5 A | 100k | 1.67 | 2.24 |
          | | 27k | 0.82 | **1.15, over** |
          | | 10k | 0.46 | 0.66 |
          | | 4.7k | 0.31 | **0.43, passes at 0.5** |

          - **So the limbs need a fast gate, and that needs a charged port first** (next point). With 4.7k and an empty port the brake bus alone would draw about 70 A and trip.
          - Pulse rating 1020 A for 10 us, 80 % is 816; expected peak about 215 A. Switching off about 0.1 us slower through the larger gate, by estimate about 10 A more. For multisim.
          - Room: land 9.2 x 9.4 mm. About 246 mm2 more in all by the courtyards, see `LAYOUT_NOTES.md`. KiCad 10 has `LFPAK88`, not compared with the sheet yet.
          - **Not for the input breaker:** every simulated case there rests on `IPT015N10N5`, which passes. No reason to change.
        - **CHARGE FIRST, THEN SWITCH ON: drawn 2026-12-23, ports 1 to 4** (`U101`, `Q100`, `U102`, `U103`, per port `D140n`, `Q11n`, `U11n`). *By hand, not simulated. **Constant power of about 60 W instead of 1 A: audit's yes on paper (2026-12-23), multisim still has to pass it,** at most 0.5 of `Q100`'s typical curve.*
          - **Why not 1 A:** the chip that limits, times and latches in hardware (TI LM5069) always limits power too, that can't be switched off. Into a short at 48 V: 0.95 / 1.25 / 1.55 A, 3.1 A at most as the port rises. Weakest case at 8 V on the port and 58 V: 0.92 A, six motors need 0.65.
          - **Heat in `Q100`:** at most 74 W for 46 ms, 3.4 J (up to 78 W at 58 V, share 0.27: audit). At 58 V that's 1.3 A against about 5 A on the 100 ms line at 125 C (read by eye): **share about 0.25, mark 0.5.**
          - **Three time limits:** program 50 ms, `U102` 30 to 46 ms per edge and about 1 s of rest, `U101` 28 to 90 ms (audit, with 10 % on `C1302`). At the low end `U101` ends the pulse first.
          - **The motors' capacitance decides whether it works** (audit). The weakest pulse, 46 W for 30 ms, is 1.4 J: about 1,000 uF at 50.4 V, less what the motors draw. Counted on here: 156 uF per port. hart assumed 500 uF for one motor type; six of those would be 3,000 uF and the port stays off. **Measure every fitted type before layout, then set the pulse.** multisim: the gate alone takes about 8 ms before current flows, so 30 ms may be too short even for 156.
          - **A light fault passes:** around 50 ohm at 58 V the port may reach the mark (multisim is looking for the value). That's up to about 60 W into a fault, only found by the current check afterwards. **STOP ends it in hardware** through `D1302` and through every port chip's EN.
          - **Two switches in series from bus to port:** `Q100` and `Q11n`. One stuck is found by the start test (`FIRMWARE.md`).
          - **Mark: 94.5 % of the bus,** 2.0 V below it at 36 V and 3.2 at 58. Diodes and `FET B` take 1.4 V at 0.2 A, 1.8 at 1 A. **So the port has to take under about 1 A at the mark, tight at 36 V.**
          - **The memory needs an edge.** Comparator stuck high: no edge, the port stays off. A trip stays in the port chip until EN goes low.
          - **Ports 5 to 7 don't have it:** they pass switching on into a short when empty, with their slower gates.

          | One fault | What happens | Found |
          |---|---|---|
          | `Q100` shorted | once a port's EN is high its charging path has no limit, and it goes past the port's own shunt. Into a short only the breaker is left (125 to 169 A) | EN without `PCH_ON` |
          | `Q11n` shorted | this port is charged along with the next one | charging without EN |
          | `D140n` shorted | this port, when on, feeds `PC_BUS` and through it the next empty port past its shunt | next port's EN high, 60 ms before `PCH_ON`: it must still read 0 |
          | Comparator or memory stuck at "charged" | port switches on while empty, transistor sees the full step | EN without `PCH_ON` |
          | ... stuck at "not charged" | port stays off | at once |
          | `U102` stuck on | `U101`'s own timer ends it | EN without `PCH_ON`: the port comes up (audit) |
          | `D1302` open | STOP still takes EN away, so `Q11n` opens | **not noticed** |

          The first look, kept for its reasons (audit 2026-12-23: today's port test is the program's half of it, the missing half is hardware that keeps a port off when the test hasn't passed): a source lifts the ports **one at a time**, and a comparator per port lets the enable through only when the port is within about 2 V of the bus. In hardware, so a hung program can't skip it.
          - **A port that's shorted never comes up, so its transistor never switches on.** Left over: a short in the 0.1 to 0.2 ms of switching on. With 4.7k that also stays under 0.5.
          - **100 mA, nerv's first figure, is too little.** The manuals give up to 18 mA per motor at 48 V (EL05, RS00, RS02; RS06 a guess, nothing measured). If a motor takes constant power (coordinator's warning), that's 0.86 W each: six motors on a port need 0.65 A at 8 V. By hand, 156 uF per port, 36 to 58 V of pack:

            | Source | 3 motors | 6 motors |
            |---|---|---|
            | 100 ohm | stuck at 36 V | stuck |
            | 47 ohm | up in under 20 ms | stuck at 36 V |
            | **constant 1 A** | up, about 10 ms | **up, about 11 ms,** first port about 30 ms with the brake bus (0.65 A needed at the worst point) |

          - ***Proposed:* a constant 1 A, at most 50 ms, one port at a time.** Into a short that's 58 W for 50 ms, 2.9 J. A resistor would leave a gap of several volts, constant current doesn't.
          - **A short or motors just waking up?** The question is only whether the port gets within 2 V of the bus in 50 ms. A short of up to about 50 ohm at a full pack (34 at 36 V) doesn't. A weaker fault does, and then the transistor sees at most about 1 A from it when it switches on.
          - **Order** (brake): brake's self-tests done, then the check that its bus is within 9 V of the pack, **only then** the charging. 1 A would hide a stuck `Q3`, which only draws a few mA.
          - **It fills the brake bus too,** through the port's diode: 9 V in about 17 ms. Then the first port finds no gap.
          - **Needed before drawing:** audit's yes to the principle, and the standby current, measured. Procedure: [`STANDBY_CURRENT_TEST.md`](STANDBY_CURRENT_TEST.md), a draft.
          - Also open: a trip pulls the port down and so clears its own enable. The trip must stay stored.
        - **Has to survive ten shorts** (audit). Firmware: a tripped port stays off until a person acts, at least 30 s between tries, after three failed ones only after a restart. Bench: ten times, leakage and threshold unchanged afterwards.
        - The motors' capacitance decides the inrush, not the short. It has to be in before the first motor is plugged in (audit).
      - **Gap to the brake bus:** 8 A at 9 V falling to 0 within 3 ms. Sheet for 10 ms at 9 V about 11 A hot, so it passes by hand. At 14 V about 7 A allowed: doesn't pass, the 9 V limit is needed.
    - **Room:** 21 more 1210, 35 diodes, 21 small capacitors and the coils, about 6 to 7 cm2 over both sides without the coils, rough estimate. A new trial placement comes after multisim.
  - **`U2` has the same speed problem, but only once the breaker opens** (scratch copy of multisim's breaker model, predicted). `VIN` with 2 uF left in `C1`: 69 V/us from 0 A, **102 with 64 A flowing.** It never went below +10 V. With 4 uF left 54, with 6 uF 34. *Proposed, not drawn, the breaker is with multisim:* two more 10 uF at `C1`. It also takes 2 to 4 V off, but lifts the peak in a short from 204 to 240 A, so multisim has to run it. A filter would need about 0.7 us and 100 ohm in `CS-`, and at 1 mohm that shifts the slow trip by 18 A.
  - **Ports switching onto the brake bus** (question from brake and audit). It stands about 6 V below the pack, and nerv neither measured nor limited that. **As drawn until now the first limb port would trip:** 10k and 22 nF raise the output by about 34 V/ms, 1,880 uF then draw about 65 A (up to 78 with +20 %), the trip is at 45. **Now 100k: 3.4 V/ms, about 6.4 to 7.8 A whatever the gap,** for about 2 ms at 6 V, 4 ms at 14. *By hand; the transistor's safe area for it isn't checked.*
  - **Copper between FET and coil isn't protected by the coil.** Proposed: coil's pad right at the clamp and `FET B`, on the outer layer only, ground cut out below it, nothing of another net within the 48 V distance, coated.

**Provisional (multisim 2026-12-22): every earlier pass of the port switch-off, the 22 nF and 470 ohm included,** assumed no inductance at the port's clamp and never looked at `SRC` (-30 V). multisim runs it again at 5, 10 and 20 nH. No layout on it. Not affected: the 100 ohm and 1 uF at `VS`, the bus clamps sharing 1.9 kW.

**Does a tripped port come back by itself? As drawn, no** (checked 2026-12-22 against TI SLUSEE5E, 8.3.3.1 to 8.3.3.3). All seven ports have 100k across the timer capacitor (`R309`, `R409`, `R509`, `R609`, `R709`, `R809`, `R909`), which is TI's latch-off. TI says the same works after a short.
- **But one open 100k brings the retry back, and nobody notices.** 22.7e6 x C: **ports 5 and 6 after about 340 s**, port 7 after 750 s, limb ports after 2,270 s.
- ***Proposed*, 7 small resistors, about 1 mm2 each plus space: a second 100k beside each.** Either one alone still latches (at most 0.33 V on the timer, 1.1 V or more needed). The trip time grows by about 10 % (limb ports 1.58 -> 1.73 s typical).
- **A port short can make the chip forget its trip** (multisim 2026-12-22, rose `e93babae`, predicted, limb ports only). The short pulls the chip's supply below 3.1 V for up to 1.1 us: always with 0.02 to 0.05 uH in the loop, 46 of 54 runs at 0.1 uH, none from 0.3 uH. The sheet doesn't say how short a dip is enough. If it forgets, it switches on into the short again after about 0.33 ms.
  - **Required by audit 2026-12-22, but not the whole answer:** it only protects the supply pin. `CS+`, `CS-` and `ISCP` stay exposed when the bus goes below zero, see "Below ground". multisim's figure for the bus is there: **the -1 V isn't met.** Still to run: the filter with half the capacitance left, and ports 5 to 7.
  - **Fix, next board, *not drawn*: 100 ohm from the feed to `VS` and 1 uF, 100 V, from `VS` to ground, at all seven port chips.** That's TI's own filter (SLUSEE5E table 9-3), missing today. The supply then stays above 34 V with 0.8 uF, above 22.9 V with 0.08.
  - **The capacitor must keep at least 0.5 uF at 58 V.** Many small 1 uF 100 V types won't. *Proposed:* 2.2 uF 100 V in 1210, its loss read from the maker's curve before it's picked. The resistor takes about 4 mJ when 58 V arrive at once, so a pulse-proof type.
  - **Open:** after the port opens, the feed may ring below ground faster than the chip allows (-1 V, 60 V/us at `VS`, `CS+`, `CS-`, `ISCP`). The filter only protects `VS`. Needs a scope at the port, or a clamp.
- **What releases the latch:** enable or `INP` low, or the chip's supply gone. So a stop, a restart or a mistake in the program can release it. Then the port stays off only because its enable is low. Ports 5 and 6 need a fresh edge in hardware (`U43`, `U44`), ports 1-4 and 7 don't.
- **Can the program bring a tripped port 1-4 or 7 back without a person? As drawn, yes.** A watchdog restart stops latch 1 (`D75`) and a dip of the 3.3 V stops both (`U52`), so those need the start button. **But the program itself, or a restart it makes on its own, leaves the latches armed.** It can take the enable low and high again. So the condition isn't met without extra parts.
- **Decided (coordinator): hold it in hardware.** Two ways, both fit the working layout with every part placed:

  | | Parts | Area | |
  |---|---|---|---|
  | **A: one shared "a port has tripped" cell** (chosen) | about 12 | about 70 mm2 | the smaller one |
  | B: one cell per port, set by the arming edge | 30 | about 190 mm2 | the program can still switch single ports off |

  - **How A works:** the fault lines of ports 1-4, 6 and 7 set the cell. While it's set, `U35` is frozen, so no enable can change and the port chip keeps its own latch. If `U35`'s outputs go open (hang or restart), both STOP latches stop anyway (`FIRMWARE.md`, "Can a port come up without a person arming it?"). It clears only once the latches have stopped. So the way back is the start button.
  - **Price of A:** after a trip the program can't switch single ports or `HS_INP` off any more. It still has the full stop, and ports 5 and 6 through `SEAT_OK`. The fault output already falls shortly before a trip, so a near trip also ends in a sit.
  - **Port 5 must not set the cell,** its three tries stay. Its fault line needs a diode away from the others.
  - **Open:** how to test the cell at every start. The program must refuse to arm with an enable left high. Not simulated, not drawn, audit hasn't read it.
- **Measuring every port:** `U65` reads all seven on the next board. Boards up to now only read port 5.
- **Emptying a port with 1 mF on it:** since 2026-12-23 22k beside 210k, 57.6 V to 5 V in about 49 s, below 10 V in about 35 s. Port 7 has only 22k: 54 and 39 s. The older times below and above count 47k.
Ports 1-4 (limbs) are identical. **Port 5 is the neck, and only port 5 can be:** a 30 A trip doesn't protect the neck's contacts or 20 AWG wire. Same circuit and land pattern, different values.

| Port | Continuous | Peak (blanked) | Hard trip | Inrush |
|---|---|---|---|---|
| 1-4 | **10 A** average, 17 A for 0.6 s | 35 A for 0.3 s; above 16 A (14.9-16.5 A) it opens after 1.6 s (0.85 s at the low end), *proposed 2026-12-22* | 48 A (38-62 A) instant | 100k since 2026-12-23: 110 µF at 0.4 A in 15 ms, see "20 uF real" |
| 5 (neck) | **3 A** | 3.7 A typ for ≥ 0.14 s | 8 A instant | nogn's own eFuse |

- The limb numbers match torc's chain rating.
- **Neck port, 3 A (2026-12-22):** `J15` is one 12-way latched Molex Nano-Fit (1053141112). **Not hot-pluggable: never connect or disconnect it with 48 V on.** Its hot current rating at 12 circuits isn't confirmed yet, and that blocks the order.
  - `RS15` 25 mΩ, `R702` (RIWRN) 10.7k: 3.7 A typical. `R701` (RISCP) 14.7k: 8.8 A, 7.1-10.8 A. `R703` (RIMON) 2.0k: 0.45 V/A plus 0.33 V (all changed 2026-12-23 for the 100 ohm in `CS-`). Timer 15 µF, at least 0.14 s.
  - **Off by default, on only with the head seated.** Two contacts, SEAT1 4.7k and SEAT2 10k to the head's GND. `U33` holds the port off in hardware unless SEAT1 is 0.95-1.35 V and SEAT2 is 1.50-1.90 V. The MCU must ask as well, so a dead or blank MCU also means off. 48 V on a seat wire reads "wrong" and switches both ports off in hardware. **To change in the next circuit version:** `R93` and `R94` (22k) from 0603 to 0805 0.5 W; at 58 V they take 0.14 W. The pull-ups `R91`/`R92` take 0.30 W of their 0.5 W.
  - **Trying again after a trip** (*proposed* 2026-12-22, firmware only, no new parts): see `FIRMWARE.md`, "Port 5 tripped". Switching `P5_EN` off and on resets `U15` (TI SLUSEE5E 8.3.3.2). The gate rises at about 40 V/ms (0.9 mA into 22 nF): about 0.7 A into the head's 16 uF, below the 3.46 A trip. *Estimated.*
  - **Heat per try,** estimated: dead short about 3 mJ in `Q15` (8-13 A for a few microseconds at 58 V), at most 10 mJ. A resistive fault around 6 ohm: about 80 mJ in the 1.2 ms ramp, 100 W at the peak. **Check both against the transistor's SOA curve, then multisim.** The slow timer trip (0.14-0.3 s at up to 9 A) can put 140 J into the fault itself, so no retry after that one.
  - Room for 250 mV of ground lift in the head: 1.23 V and 1.78 V.
  - `R101`/`R102` bleed the output below 10 V in about 100 ms and let the MCU check that it is really off before each enable.
- Shunt: 2 mΩ on ports 1-4 (0.2 W at 10 A), 25 mΩ on port 5 (0.23 W at 3 A).
- **Heat at the new limb trip (estimated):** a 50 A overload for 0.7 s warms each port FET by about 60 K. 35 A for 0.3 s puts under 1 % of the heat into the XT30 contacts that Amass allows at 30 A for a minute. Both are on the bench list.
- Sum: 4×10 + 3 = 43 A worst case, above the 30 A input limit. The firmware must budget, and the input breaker is the backstop.

## F1: 0456040.DR is not good enough (open)
- **Speed is fine.** The datasheet curve opens in 0.5 s at about 110 A and takes about 1000 s at 50 A, so 50 A for 0.5 s can repeat.
- **30 A continuous has no margin.** 40 A × 0.75 = 30 A at 25 °C, and about 28 A at 60 °C.
- **Interrupt rating is too low for `max`.** hart's estimates at 50.4 V, before nerv's cable: `pro` 320-610 A, one `max` 630-1,200 A, two `max` packs 1,270-2,400 A. The fuse is rated 600 A at 60 V DC. hart's short-circuit trip has no setting or measured time yet, and with a shorted FET hart's own BF1 is slower than F1, so F1 has to break the full current.
- A replacement needs ≥ 50 A, ≥ 60 V DC, and an interrupt rating above 1,200 A for one `max` or 2,400 A for two.

## FET heat above 30 A
- **Q2/Q3:** with the worst mismatch, 62 % of the current goes through one FET. At 40 A that is about 25 A and 1.6 W, roughly 125 °C at 60 °C ambient (limit 175 °C). Calculated with 40 K/W, not measured.
- **Q1 carries the whole input current alone** and would overheat at a steady 40 A. It is protected because the input breaker opens after about 0.69 s above about 32 A. Don't raise that trip without changing Q1.

## Regen: a separate brake board (not designed yet; kore draws it, nerv checks the circuit)
**Until that board exists, nothing catches regen.** The input diode keeps it out of the pack. All values here are for the mini, calculated.

- **nerv's part, in `nerv.loon`:** each limb and the neck motors feed the brake bus through their own 100 V diode (`D51`-`D54`, `D56`), ahead of the port switch. A cut port still has the brake.
- **Levels:** see kore's plan below. torc: 56.4 / 57.5 / 58.1 V, valid only while the brake works, and still a draft (ecto/torc PR #6). Its code today reduces braking from 52 V and faults at 56 V, so it can't run with this brake yet.
- **Two channels, 2.35 ohm +/-10 % each** (kore 2026-12-22, two TT WDBR1/2-4R7 in parallel per channel; was 2.7, before that 3.3). rose's `POWER.md` asks for 1,000 W with one channel failed: about 51 V at 2.59 ohm. Up to 25.5 A per channel, from the brake board's own capacitors.
- **kore's plan:** two transistors in series per channel, each with its own comparator, measuring `BRK_BUS`. On 52.8-53.8 V, off 52.1-53.2 V, so about 54.5-55 V at nerv's ports. About 2.5 mA of its own.
- **Signals (agreed, nothing built):** `BRK_OK` 10 kHz while at least one channel works. `BRK_STAT` 250 Hz, duty cycle: 20 % testing, 35 % good, 50 % A failed, 65 % B failed, 72 % one contact of the brake plug open, 80 % both failed, 90 % resistor hot; anything else = no answer. Anything but 35 %: no arming. `BRK_TEST`: a rising edge starts one test, at most every 2 s, never with the motors enabled.
- **Limb ports' overload time, next version** (coordinator, rose, hart 2026-12-22; calculated, *not drawn*): timer capacitor 100 uF ceramic -> **47 + 4.7 uF tantalum, 5 %: 0.62 to 1.10 s** (today 0.85 to about 2.4-2.65 s). rose needs at least 0.6 s, because the 0.3 s of a stumble are a guess. A single limb above 16.5 A then opens before the pack up to about 39 A in all (26 A before). **Open before free walking:** more than that, and several limbs together below 15 A each. A jammed arm (8.5 A) never trips a port.
- **Brake bus (up to 94 V, no guaranteed ceiling) on the panel's plug `J5`** (audit's question through kore, 2026-12-23; *read from the circuit and calculated by hand, nothing simulated, proposal not drawn*):
  - **Today's board: not shown to be safe.** `U57` or the processor dies and `+3V3` goes up to the bus. `U4` (latch 1) is lost.
    - *Latch 2 stops:* `U60` trips about 0.1 ms after a jump to 94 V, and its input only passes its 7 V limit after about 1 ms (`C226`). `STOP2_CLR` needs about 0.1 ms to fall.
    - ***That it stays stopped is not shown.*** At 94 V `U60`'s input ends at 10.2 V. If `U60` dies, nothing holds the latch any more: `ARM2_D` is high, and an arc on `BTN_PWR` that lets go for about 0.1 s looks like a press.
    - `R311` and `R252` get up to 0.36 W, too much for 0603. `R311` burning open stops latch 2. `D78`, `D88`, `D93` see about 91 to 94 V, rated 100.
  - **A short from the brake bus to ground through the panel's wires doesn't trip the ports for certain.** All four limb ports feed the bus, so up to 4 x 61 A can flow without an instant trip. An arc of a few ampere trips nothing at all. The plug's thin wires burn first, then the panel sits at bus voltage.
  - ***For the next board:* keep it out at the plug,** parts for 200 V or more. **Audit 2026-12-23: right, to be drawn that way. `START` separate from the button wire comes first,** then nothing on the panel's cable can arm anything. Every new part gets its line in the failure table: open, shorted, what still protects. **Until it's drawn and checked, no panel cable runs over the brake board with power on.** kore's two barriers stay in addition.
    - `SDA`, `SCL`: a transistor in each, gate at `+3V3`, between plug and `U57`. `U57`'s side has its own pull-up. **The plug's side has none on nerv:** kore pulls both up on the panel, 10k to the panel's own 3.3 V. So those wires have no path into `+3V3` at all. They must also hold off 5 V from the panel, which a gate at 3.3 V does.
    - `BTN_PWR`: 47k and a clamp ahead of the pin. **`R65` (10k to `+3V3`) sits on the wire's side today** and would pass 9 mA into `+3V3`: diode in series there too. Needs `START` first, the button filter hangs on this wire today.
    - Wire 6 (gas): transistor for 200 V, 47k at its gate, 47k ahead of any pin that reads it.
    - **48 V tap for the panel, as kore needs it** (2026-12-23, *not drawn*): 0.21 A at most (kore's limiter opens for good at 0.165 to 0.206 A). `F4` becomes Schurter UMT 250 `3403.0160.24`, 0.25 A, 125 V DC; the Bel's 63 V are too low for the 95 V surge. Diode against a reversed pack and `R339` 4.7 ohm, 5 W, flameproof, all on `VIN_F` ahead of the plug. Plug: Molex Nano-Fit 105313-xx02, 1 = 48 V, 2 = ground, type and drawing open. No other 2-way Nano-Fit on this board.
    - **Wire 1 (5 V) goes:** the panel makes its own 5 V from nerv's 48 V tap behind `F4` (kore). Pins 1 and 7 stay open and the cable has no wire there. **`U56`, `U63`, `U64` and their parts leave the next board,** nothing else hangs on `+5VP`. About 350 mm2 less. `F4` and the tap stay, their rating and plug are open. *Not drawn.*
    - `J7` (not fitted) shares these nets, so it sits behind the parts.

- **Start button on the stop box** (coordinator 2026-12-22, *on paper, not drawn, for audit to read*):
  - **The arming edge moves from `BTN_PWR` to a new net `START`.** `R198` leaves `BTN_PWR` and goes from `START` to the button filter (`C187`, `R252`, `C222` stay). `BTN_PWR` then only reaches the processor and the panel: it can't clock a latch.
  - `START` is active high: 10k to ground on nerv (**two of 20k in parallel:** one single resistor open and leakage alone would make an edge, audit), the button joins it to `STOP2_RET`. `U50` and `U55` become SN74LVC1G17 (no inversion), so the start of a press is still the rising edge.
  - **Levels:** 3.21 to 3.61 V pressed, at most 0 V released before leakage. 2 x 5 uA from `U50` and `U55` through 32k or 54k add up to 0.5 V. SN74LVC1G17 fits (audit, by TI's sheet): pressed about 2.5 V at `U55` against at most 2.1, released 0.5 V against at least 0.89, about 0.4 V of room each. **Open:** the 5.6 V Zeners' leakage when hot, it eats that room.
  - **48 V on the wire:** the protection board's clamp, then 22k, then two 5.6 V Zeners at `BTN_F` as `D115` at `BTN_F2`.
  - **Readback:** a divider to a free channel of `U94`. It tells a press (3.2 V), both pressed (4.4 V) and the shorts apart. No processor pin touches `START`.
  - `J4` becomes 5 pins: STOP2_RET, STOP_NC, STOP2_NC, GND, START.
  - **Gained:** with `+3V3` dead alone the old button line fell and made an arming edge. `START` hangs on nothing of `+3V3`.
  - **`START` shorted to `STOP2_NC`:** when stop is released latch 2 arms by itself, because it is free after 5 to 8 ms and the edge comes later. Latch 1 is still held for 1 to 3 s and misses it, so no motor gets power. Firmware sees `START` high, stops latch 2 again, reads it back and ends the start. Accepted by audit.
- **`BRK_CUT` on `J18` pin 5** (kore, *not drawn*): low = both stop latches. Pull-up here; takes `BRK_S6`'s place. Pulled by the brake board without a program when a resistor stays live for too long. Tested before every start.
- **`SEAT2`: worn strip in the neck** (gryp, nogn; *not drawn*): head's 10k -> 11k, gryp's board adds 100k while all doubled strips are good. 1.65 V good, 1.73 V worn, limit in the middle, read standing still with `SEAT1`'s ground lift subtracted. `R92` becomes 0.1 %. Before port 6 is on it must read "worn", otherwise no arming.
- **Next version:** `C144` 10 -> 47 nF, because kore's square wave is only 2.85 V high. 55.6 V at the ports with peaks near 57 V is accepted; motors take 60 V.
- **Next layout:** `J18` pins 6, 10 and 11 each with a short, wide path to the ground plane, in case `J17`'s ground contact opens.
- **Decides alone, from the voltage,** supplied from the brake bus only: no processor, no firmware, no pack needed once it is charged. From 53.84 V to full current in **20 us or less** with 1 mF on the board. At 1,000 W the bus then rises about 0.4 V more.
- **Energy:** 170 J in one event into a single channel, 1 W on average for a squat every 2 s (rose). Resistor type not chosen.
- **Brake board's outline and keep-outs** (rose 2026-12-22, on paper): 80 x 68 mm. The middle stays open for gryp's neck wires (x -2 to 18, y -10 to 54, rose's coordinates). The front plate has a flange right under the board's front 18 mm, **x 24 to 42, 1 mm of air**, insulated on both sides. Above it, on the underside: no parts, no solder pins, no bare copper at all, and no 58 V copper or 58 V vias even under the mask. The flange can't be notched (rose: it carries the side push), so the plugs' pins have to stand at x below 24, with only their bodies over the strip.
- **What the motors take** (RobStride manuals): RS00 and RS02 24-60 V, RS06, RS05 and EL05 15-60 V. Overvoltage fault at 60 V, undervoltage fault at 12 V. What a motor does with its bridge at that moment isn't stated; assume the joint goes limp. No setting for returned power is known. Lowest limit on the bus: **60 V, the motors.**

### Sitting down without a working brake (calculated 2026-12-22, nothing measured)
A motor at speed w can return at most w²/4k, whatever it carries (k = winding loss per torque², from rose's `regen.ts`). For all 19 body motors together, cold windings:

| Joint speed, all at once | Most they can return |
|---|---|
| 1 rad/s | 11 W |
| 1.5 rad/s | 25 W |
| 2.5 rad/s | 71 W, both arms alone 19 W |
| 7.6 rad/s (speed limit) | about 650 W |

- **Taken up at the same time:** idle motors about 20 W (rose's guess; brake and audit don't count them) and nerv's own load on `VIN`. **The head takes nothing** (brake 2026-12-22): port 5 hangs on `VIN_F`, ahead of `Q1`, which blocks. **nerv's own load: about 5 W at most. Lowest, by estimate: 1.5 W** with the panel's fans off, about 2.5 W with both at full speed. Plan with 1.5 until it's measured.
- **Normal sit** (rose, 30 simulated sits, 2026-12-22, winding and gear losses taken off, losses assumed): the braking motors return at most **4.2 W over 10 ms, 1 W over 0.1 s, 0.4 J per sit** (75 W and 44 J before losses). Summed over all motors, and for each leg and arm alone, never below zero by more than 0.01 W. Joints reach 3.0 rad/s (ankle pitch), knee 2.5, hip pitch 1.9, J2 2.7.
- **Everything else counts with the ceiling above, up to 46 W at those speeds:** a push, a blocked arm, somebody moving the robot, a switched-off limb that falls or is damped. With only 20 W of load that lifts 1 mF from 50.4 to 60 V in about 20 ms.
- **Bench:** one motor lowering a known load, returned current measured.
- **Sitting down without the brake board only in the overhead support** (coordinator), because of those cases.
- **A fall or a fast stop does need it:** 50.4 to 60 V is only 0.53 J on 1 mF, less than 1 ms at 750 W.
- **Pack gone in the middle of a sit:** the voltage falls instead of rising. The sit draws power, 1 mF holds about 0.8 J, a few milliseconds. The motors go off and the robot drops. No brake helps there, only the support. A motor that is off returns nothing below its no-load speed.

- **Precharge:** `D50` with 2 x 4.7k from the pack side. A shorted brake bus takes about 0.54 W in each 2 W resistor, for as long as it lasts.
- **Clamps:** `D61`-`D66` on every port output. When a port opens into a short, its output swings to about -60 V without one, and the TPS48111's SRC pin takes -30 V (multisim). Final values come from multisim.

For the full body (own design later): 1.2 ohm per channel holds 2,144 W, both 4,287 W, against 3,000 W design and 3,700 W in a fall.

## PoE PSE
- **Budget:** boost to 54 V at ~95 W out (90 W PSE + margin), ~2 A. At 36 V in, that's ~2.8 A from the pack.
- **RJ45:** a 100 W 4-pair PoE MagJack. Candidates:
  - **Bel 0826-1X1T-HS-F** (1GBASE-T, 100 W)
  - **TE 2489084-1** (100 W)

  Both still need their datasheets checked for 802.3bt Type 4 and for a 100BASE-TX + 4-pair power mapping. Pick at layout.

## ELRS
- **RadioMaster RP1-class nano RX** (ESP8285 + SX1280, U.FL), soldered to castellated pads on the back on a UART.
  - Cheapest and proven, and firmware-updatable over WiFi.
  - The catch is it's a module, not a CircuitHub stock part, so it's hand-fitted or consigned like the XT30.
- The fallback is on-board SX1281 + ESP32-C3 (an ELRS "generic" target), but that's an RF layout job. Not for v1.

## Still Cam's call
- Whether 30 A continuous input is enough for 5 chains in normal use.

## Blower, sensors and 5 V (2026-12-23, by hand, nothing measured)
- **The blower's 5 V, one part broken** (audit asks: never above 5.5 V for long). `U56` hangs on `+5V_BK`, behind `U58`. **`U58` cuts at 5.30 to 5.49 V** (1.183 to 1.223 V, 34.8k and 10.0k at 0.1 %), measured in front of itself, so what can stay behind it is at most **5.49 V,** 10 mV below the limit.
  - `U5` shorted, or `R24` open: `U58` cuts. For microseconds the voltage may go higher, see the 5 V section; the blower's 22 uF sits behind `U56`'s limit.
  - `R293` open: `U58` off. `R292` open or `U58` shorted: never cuts, but the 5 V are healthy then. Not noticed by itself, so `U58`'s bench test at `TP1` stays at every service.
  - USB's 5 V doesn't reach the blower: `U28` only feeds `+5V`.
- **Load:** 0.76 A with the blower running (kore), at least 1.04 A available. The blower's 0.30 A at most costs 15 mV in `R316`.
- **Sensors, how much too low they can read** (10k 0.1 % pull-up, `U105`: 2 steps of offset, 0.065 % gain, about 1 step each for linearity and rounding, all added up, 0.16 % of full scale at most):

  | | 48 °C | 70 °C |
  |---|---|---|
  | Sensor, 1 % in resistance and curve (kore) | 0.56 | 0.85 |
  | Pull-up | 0.03 | 0.03 |
  | `U105` | 0.23 | 0.35 |
  | **Together** | **0.82** | **1.23** |

  So kore's 0.9 and 1.3 stay as they are. Leakage through the 10k filter resistor isn't in it (type of `U105`'s input current unread).
