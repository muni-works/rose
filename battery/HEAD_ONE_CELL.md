# Head battery with one cell: parts plan

2026-12-22, hart, for the Coordinator, audit and nogn. **On paper. Nothing drawn, simulated, measured or ordered, no maker asked. No signature.** Why one cell, and the rule for people nearby: [`HEAD_LFP.md`](HEAD_LFP.md) 6h and 6i. **No cells in a head near people until the tests there have passed. Charging stays locked in hardware until audit signs it.**

## 1. What it has to give

From nogn, by hand: **26 W at the contact from 2 ms after the neck fails, 18 W after about 1 s.** That needs the computer in a 14 W mode while walking, which rose still has to confirm. For a planned swap 18 W from the start.

The cell: LithiumWerks APR18650M1B, 1.2 Ah, 3.96 Wh, under 16 mΩ at 1 kHz, 30 A steady, not under 2.0 V [1]. **Its own limits are far away. Age, cold and heat limit it.** Converter 90 %, 5 mΩ of wires and switches, cell half full:

| cell | assumed resistance | at 18 W | at 26 W | at 30 W |
|---|---|---|---|---|
| new, warm | 26 mΩ | 6.5 A, 3.1 V | 9.7 A, 3.0 V | 11.4 A, 3.0 V |
| **aged, warm** | 52 mΩ | 7.0 A, 2.9 V | **10.9 A, 2.7 V** | 13.3 A, 2.6 V |
| aged, cool | 78 mΩ | 7.6 A, 2.7 V | **13.4 A, 2.2 V, hardly any margin** | **no** |
| aged, cold | 156 mΩ | **no** | **no** | **no** |

- **How long, aged, from 40 °C:** 18 W for 3.5 minutes, then it reaches 53 °C. The 26 W for a second don't count in that. From 45 °C only about 2 minutes.
- **The resistances are guesses.** The sheet has no figure for an aged or a cold cell. The page before said "three times the aged value at 10 °C", but the sums there used three times the *new* one. **So the cold figures there were too good.**
- **So the cold decides at the start, not a table:** the board takes a known current for a second and works out the resistance. **Over 60 mΩ at the cell: no walking and no swap,** until it's warmer. That's 26 W with about 2.6 V left.

## 2. 25, 28 or 30 W?

**28 W for about 1 s, then about 23 W. No fixed 30 W.**

- 26 W plus nogn's peaks need more than 25. An aged warm cell gives 30 W just about, a cool one doesn't.
- **An output switch with a timer does it without a program** [2]: over its limit for longer than the timer, it switches off and stays off.

  | setting | typical | with all tolerances |
  |---|---|---|
  | limit, 2.1 A at 11 V | 23 W | 20.8 to 25.4 W |
  | time over it, 2.2 µF | 1.9 s | 1.1 to 3.2 s |

- **So 26 W for 1 s always works, and 18 W always works.** What's over 25.4 W for longer than 3.2 s is always cut.
- **In the hand the rule is 1 s, not 3.2.** So once the head has reported 18 W, our processor cuts at over 21 W for 0.3 s. That's a program, with the switch behind it. **audit, is that enough?**
- **A part burning under about 21 W isn't seen here at all.** For that there's the line with heat sensors on nogn's board.
- **Overload:** the converter then gives what it can, the voltage sags, nogn's board switches off under 7.15 V.

## 3. Parts

**Output 11.0 V,** so that nogn's board starts from the pack alone (10.8 to 11.2 V).

| | what | example | why it's needed |
|---|---|---|---|
| 1 | cell, welded tabs | [1] | |
| 2 | **fuse right at the cell,** about 25 A | not chosen | the only thing that works when everything behind it is shorted. By hand 100 A and more in a dead short |
| 3 | **main switch `QD`,** one N-FET, about 1 mΩ | not chosen | opens on overcurrent, empty cell, heat |
| 4 | **first guard:** voltage and current, drives `QD` and charge switch 1 | ABLIC S-82N1B family: 3.5 to 4.6 V ±15 mV, empty from 2.0 V, no charging near 0 V [3] | set to 3.75 V and 2.3 V, about 20 A |
| 5 | **second guard,** overcharge only, drives charge switch 2 | TI BQ29706: 3.85 V ±20 mV [4] | shares nothing with the first |
| 6 | **charge line of its own,** 1 A fuse, two small switches in series | | **the big current never flows through them, so they can be small** |
| 7 | **converter 2.3 to 3.6 V up to 11 V** | see below | |
| 8 | **output switch** | TI TPS259474L: 2.7 to 23 V, limit ±10 %, adjustable timer, stays off, never lets current back in [2] | overvoltage off at 12.5 V, limit, contact dead when it's off |
| 9 | processor, straight from the cell | as on the body boards | measures, tests, talks |
| 10 | two temperature sensors: cell, converter. The cell's also on a comparator of its own | | heat opens `QD` without a program |
| 11 | gas line, heat line, own beeper and light, run from the cell | as planned | work without nogn and nerv |

**The converter is the hard part.** TI's TPS61288 fits by voltage (from 2.0 V, up to 18 V), **but only 12 A of its 15 A limit are certain** [5]. An aged cell at 26 W needs 10.9 A on average and about 12.2 A at the peak, at 30 W 14.6. **So one isn't enough.** Either two side by side, if they can share the load (not in its sheet), or a controller with switches of its own. Not chosen.

**Gone, compared with three cells:** the big measuring chip, its backup chip, the fuse that's blown on purpose, one of the two big switches, balancing. nogn's charger for 10.65 V must never reach this cell: other plug or other key, so it can't be mixed up.

## 4. One fault, and one that nobody noticed

| danger | first | second | how a dead one is found |
|---|---|---|---|
| **overcharge** | charger's own 3.55 V | guard 1 with switch 1 at 3.75 V, guard 2 with switch 2 at 3.85 V | each switch opened alone at every start of charging: the current has to stop. **The guards' own thresholds can't be tested that way: at service** |
| **too much voltage at nogn's contact** (converter runs away, up to 19.5 V) | output switch at 12.5 V, within about 1 µs | nogn's clamp from about 17 V, only for a short time | the switch's input is pulled up by the processor at every start, the output has to go dead |
| **short on our board** | `QD` by guard 1 | fuse | `QD` opened at every start: the converter's input has to fall. The fuse can't be tested |
| **half short, 12 to 20 A** | heat sensor at the converter opens `QD` | the cell's own heat sensor, on its own comparator | both sensors compared with each other when cold |
| **short or overload at nogn's** | output switch | the converter's own limit, then `QD` | as above |
| **empty cell** | processor at 1 Wh left | guard 1 at 2.3 V | reading compared with the processor's |
| **charging an empty or cold cell** | processor | guard 1 blocks near 0 V. **Cold: only the processor. Open** | |
| **current back from the neck into the cell** | output switch | converter blocks from 11 V down | at start, on the neck |
| **program hangs** | watchdog | switch, guards and comparator don't need it | at start |

- **Tests instead of double parts:** they cover a part that died before the last start, not one that dies after it. A head that runs for days has to be tested daily.
- **While it walks nothing is tested that could interrupt it.**
- **A cell that fails inside by itself: nothing here helps.** That's what the opening, the chamber and the tests in 6i are for.

## 5. With nogn's board

- **Taking over:** our 11 V are always there while the robot walks, and the output switch lets nothing back. So there's no switching in the moment the neck fails.
- **nogn's 10 to 15 mF sit at our contact.** At first power-up the output switch raises the voltage slowly: at 1 A about 0.17 s. Faster isn't needed.
- **They keep about 11 V on the contact after we switch off.** So "contact dead" needs a discharge resistor or a switch on nogn's side. 15 mF hold about 0.9 J.
- Idle, converter and switch take some milliwatts from the cell. Until charging is allowed, it's charged outside the head.

## 6. Open

1. audit: point 2 (0.3 s by program, 3.2 s by hardware) and the table in 4.
2. Converter: two in parallel or a controller. Then heat: at 26 W about 3 W are lost, at 18 W 2 W, in a closed box.
3. nogn: 11.0 V, dead contact with 15 mF, another plug for the charger.
4. rose: is 14 W enough for walking?
5. Resistance of an aged and a cold cell: measured on real ones, no order yet.
6. Cold charging: a second stop without a program.
7. **Then** Loon, multisim and a layout.

## 7. The cell's certificates, for Cam's list

**I haven't opened any of them.** The numbers are from search summaries and a file name. The sheet itself names UL 1642 and IEC 62133-2 [1].

| | number | where a person looks it up |
|---|---|---|
| **UL 1642** | certificate 20181128-MH61931, so UL file **MH61931**. Lithium Werks (China) Manufacturing Co., Ltd., 2018. A "recognized component", so not a finished product | UL Product iQ, free account: <https://productiq.ulprospector.com>, search MH61931. The maker's copy: <https://lithiumwerks.com/wp-content/uploads/2023/10/UL-1642-18650.pdf> |
| **IEC 62133-2** | Intertek report **220725016GZU-001** (the summary says GZC, the file name GZU). **Not confirmed that it's for this cell** | the maker's copy: <https://lithiumwerks.com/wp-content/uploads/2023/10/220725016GZU_iec62133_2b_2021-08-31-Z2_Security.pdf>. The CB certificate's number should be in it, then: <https://certificates.iecee.org> |
| EU declaration | names APR18650M1B, part 300741-001, IEC 62133-2:2017 with A1:2021 | <https://lithiumwerks.com/wp-content/uploads/2024/08/EU-declaration-of-conformity-APR18650m1b-080924.pdf> |
| UN 38.3 | not found | the maker's page: <https://lithiumwerks.com/environmental-responsibility/certifications/> |

**To check:** is it exactly APR18650M1B? Is the part number the one we'd buy (another sheet says 300749-006)? Is the UL file still active? Up to which charging voltage and temperature does the report hold?

## Sources

[1] <https://www.batteryspace.com/prod-specs/6612-APR18650M1B.pdf>
[2] TI TPS25947: <https://www.ti.com/lit/ds/symlink/tps25947.pdf>
[3] ABLIC S-82N1B: <https://www.ablic.com/en/doc/datasheet/battery_protection/S82N1B_E.pdf>. Whether a version with our settings can be bought isn't checked.
[4] TI BQ2970 family: <https://www.ti.com/lit/ds/symlink/bq2970.pdf>
[5] TI TPS61288: <https://www.ti.com/lit/ds/symlink/tps61288.pdf>. Ripple by hand for 1.5 µH and 500 kHz.
