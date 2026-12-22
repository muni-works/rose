# Pack plug `J1`: pack voltage on the CAN lines

Joint proposal of hart and nerv, version 5 (2026-12-22). **This is the only valid text; messages before it don't count.**

**Status:** the Coordinator has accepted the direction (2026-12-22), and audit agrees with it on paper. hart's side is drawn in the Loon and the schematic, not placed or routed. nerv gets an isolated chip with the same resistors if there's room. nerv would like that, but knows only after the current commit whether it fits. **For the Coordinator: the shutdown when CAN is lost,** which hart and nerv agree on. Nothing is simulated or measured; all figures are from the makers' sheets or calculated by hand. `J1` stays "not safe" until audit has read both boards' drawings and multisim's result.

## The problem

- In nerv's XT90PW(2+2) both CAN contacts sit between plus and minus, before nerv's fuse `F1`. A bent pin or something conductive can join plus to a line.
- hart's stops don't help: a hard short can reach about 200 A before the fast trip, and a few hundred mA never trips anything.
- nerv's clamp `D6` conducts from 25.5 to 35.5 V. If only one line is bridged and its fuse opens, 4 to 210 mA still flow through hart's 120 Ω terminator into `D6` on the other line. That is up to about 5 W, and often too little to open a fuse. So a fuse in front of the clamp doesn't cover it.

## What the parts have to stand (audit)

- **Up to 58.1 V, lasting: the CAN chips survive.** A full pack is 50.4 V. 58.1 V is the brake voltage if nerv's `Q1` has shorted and hart's FETs are off.
- **Spikes above a chip's limit may kill it, but safely:** nothing burns, and no pack voltage reaches hart's logic, nerv's CAN controller or the 3.3 V. The peak isn't known. hart's TVS on plus starts at about 64 V and holds up to 93.6 V; inside nerv, spikes reach about 95 V for around 10 µs (nerv, calculated). Whether that shows at the plug, multisim has to say.

## nerv

| | Proposal |
|---|---|
| CAN chip | TCAN1042HGV-Q1 instead of the TCAN1044AV (`U31`): ±70 V per line and between the lines. Only the -Q1 sheet gives the second figure |
| Clamp `D6` | removed. Nothing to ground that conducts below 70 V |
| Dead chip | one small fuse in each line. nerv's ground is pack minus, so nothing else limits the current. Without `D6` a shorted chip draws 0.30 A (36 V) to 0.42 A (50.4 V) through a terminator, enough to open it |
| Fuse part | open. DC rating above the peak at the plug, breaking current by the maker's sheet, carries the bus current for good. Ask kore, who has searched for small 125 V DC fuses |
| Terminator `R36` | sized for about 1.2 W for good |
| Static | 8 kV contact while powered (IEC 61000-4-2), on the chip alone |

## hart

| | Proposal |
|---|---|
| Dead chip | **Two 15 kΩ in series (`R136`, `R137`) in the CAN ground wire, on the board between `J6` pin 4 and the isolated ground, with 10 nF, 500 V (`C91`) across the pair.** The Coordinator accepted 10 kΩ; it is 30 kΩ in two parts because of the 45 V limit below. Two, so that one shorted resistor doesn't bring the direct path back unnoticed (audit). At 58.1 V: 1.9 mA, 0.03 W in the chip, 0.11 W in both resistors together, for good |
| Why not a fuse there | a half-dead chip can draw just under its opening current forever: 6 W with 125 mA. The isolation's limit is 1.8 W at 25 °C and 0.95 W at 85 °C |
| Only way back | in the Loon, `CAN_GND` goes only to `U5`, its supply capacitors, `C35` and `J6` pin 4 (confirmed by audit in the Loon at `06314098`; not checked in the layout). The way through the terminator into nerv is covered by nerv's fuses |
| CAN chip | **`ISOW1044` stays if multisim confirms it:** ±58 V per line, ±45 V between them. Its input resistance (20 to 45 kΩ per line by TI, stated only for ±12 V) and the 30 kΩ form a divider, so part of the voltage stays on the chip for good. At 58.1 V: 15 to 25 V per line. With a terminator open, up to 35 V between the lines, or 44 V if one 15 kΩ has shorted too. With 2 × 4.7 kΩ it would be 48 V, over the limit |
| If multisim doesn't confirm it | `ISO1042`, ±70 V per line and between them, with its own isolated 5 V supply. No supply chosen; the last one was 10 mm tall. TI's isolation limit: 1.79 W at 69.9 °C/W or 1.25 W at 100 °C/W, both at 25 °C, by package |
| Clamp | none, and none gets added. The Loon's comment that there was one is fixed |
| Terminators `R51`, `R52` | 2512, 1 W, for 0.8 W each for good; were 0402. Their old spots are too small, so they need new ones at the re-route. Nothing sensitive beside them, because at 0.30 to 0.42 A they may burn open |
| `C35` | 100 V, was 50 V |
| Static | 8 kV contact (IEC 61000-4-2), on the chip alone. It puts about 120 V on the 10 nF |

**Both boards** stop sending after such a fault and don't retry at once. That only saves heat; safety doesn't depend on it.

## Shutdown when CAN is lost (audit's idea; hart and nerv agree, Coordinator decides)

It ends the case of a half-dead `U31`, which could otherwise take up to about 6 W for as long as the pack is on.

1. **nerv** hears nothing valid from hart for 1 s (20 messages): it sits the robot down. A shorter gap is only logged. The sit is taken as 30 s at most until rose has a figure. Then nerv switches its ports off.
2. **hart** opens its FETs by itself 60 s after the last valid message from nerv.
3. **Valid** means the counter in the message moves on. A hung processor whose CAN chip repeats the old message doesn't count, so the 60 s also run out then.
4. **After switching on,** the 60 s run from the button press. nerv has to report within that time, also after a firmware update. Longer updates go on a bench supply.
5. **Charging:** hart charges through the same plug, and a charger sends no messages from nerv. The 60 s don't run while charge current flows.
6. **It isn't a protective stop:** it doesn't count as a short, doesn't lock charging, and the button switches the pack on again. Switching nerv off on purpose therefore just switches the pack off 60 s later. The head's battery swap isn't affected as long as nerv keeps running.

**Two things for the Coordinator:**
- **It changes an existing rule.** `battery/BMS.md` §6 says the pack keeps its output on when the robot goes silent, so it never strands a moving robot. That would become "for 60 s".
- **If the sit isn't finished after 30 s,** nerv keeps the legs powered today. hart can't be told that without CAN, so it opens at 60 s and the legs lose power.

**Not covered:** if nerv's processor hangs, nobody starts the sit; hart only cuts the power 60 s later. hart has no firmware for any of this yet. If hart's own processor is dead, the AFE's watchdog has to open the FETs; not bench-tested.

## Does the bus still work? On paper, yes (audit)

Calculated by hand, for both boards. multisim and the bench decide.

- **Ground offset:** 0.2 to 2 V from the drop in the pack leads (30 to 200 A, 5 to 10 mΩ assumed). The chips receive from −12 to +12 V, and the isolated side floats along with the bus.
- **Switching noise:** about 3.5 pF across `ISOW1044`'s isolation (TI). A 58 V step moves the CAN ground by about 20 mV on the 10 nF. With a separate supply and 50 pF (assumed) it is about 0.3 V.
- **Static:** through the chip into the 10 nF and on to pack minus. About 120 V at 8 kV contact, 225 V at 15 kV through air, 320 to 340 V if the capacitor has lost a third of its value. So 500 V, not 250. The resistors have to stand the same for a moment. The path from the capacitor's plug end to pack minus has to be short and wide.
- **Supply current of `ISOW1044`** (TI, from 5 V, 60 Ω bus): 124 mA typical and 211 mA at most while dominant, 76 and 123 mA at 1 Mbit/s and 50 % duty, 26 and 46 mA recessive. TI gives no figure for the start.

## Open

1. **nerv, half-dead `U31`** that draws less than its fuse needs: at 58 V, 60 mA is already 3.5 W in the chip. The fuse doesn't help, so the shutdown below has to end it. nerv shows that nothing around `U31` catches fire until then, at about 6 W.
2. **nerv, what a dead `U31` passes on:** its supply pins sit directly on +5V and +3V3. Until the fuse opens, pack voltage can get there and into `U20`; +3V3 also feeds the processor and latch 1. Latch 2 has its own supply. `J1` stays "not safe" until this is answered.
   - **Answer to 1 and 2, if there's room (Coordinator and audit recommend it):** an isolated CAN chip on nerv too, with the same resistors and 10 nF from its CAN ground to nerv's ground. A dead chip then gets under 0.1 W, pack voltage stays behind the isolation, and the line fuses could go. Costs space, and multisim has to check the bus with both grounds behind resistors.
3. If hart's 2 × 15 kΩ breaks open, CAN may go on working and nobody notices. That is on the safe side.
4. The CAN chips' own current above 40 V: TI gives no figure.
5. Which XT90 contacts mate first. The Amass sheets we have don't say.
6. AS150U: the pack half's sheet (page 2) shows the four signal contacts 2 × 2 between the poles, 3.6 mm apart. As far as the small numbers can be read, 3 and 4 are beside one pole and 1 and 2 beside the other. Which pole is plus has to be checked on a real part. `S3` and `S4` have to be the two beside minus, because they are joined to it in the plug; if they turn out beside plus, they swap with `S1` and `S2`.
7. nerv's ports 1 to 4 have the same problem and would get the same change. What the motors' own CAN inputs stand is unknown.

## Before the first build

### multisim: both boards in one model

hart as drawn: `U5`, `R51`, `R52`, `C35`, `R136`, `R137`, `C91`. nerv in both versions: isolated chip with the same resistors, and TCAN1042HGV-Q1 with a fuse per line. Lead: 24 AWG for the signals, 10 AWG for power, short and long. Resistances ±1 %, input resistance 20 to 45 kΩ per line at hart and TI's range for nerv's chip, cold and hot.

**Limits:** hart ±58 V per line and ±45 V between them, against its own isolated ground. nerv ±70 V for both with the TCAN1042HGV-Q1; TI's figures for the isolated chip if it's that. Chip current above 40 V is unknown: run it at 0, at the sheet's limit and at twice that.

| | Case | Shows |
|---|---|---|
| **A. Lasting voltage** | 36, 50.4 and 58.1 V on `CAN_H`, on `CAN_L`, on both | volts per line and between the lines at each chip, power in every resistor and chip |
| A2 | the same with one terminator open, on each board | hart up to 35 V between the lines by hand |
| A3 | the same with `R136` or `R137` shorted | 44 V by hand, 1 V under the limit |
| A4 | half plugged: plus and CAN joined, minus open, nerv's load on | nerv's ground rises towards plus |
| A5 | one chip shorted (line to ground, line to line), and half dead: the resistance that gives the most heat, on each board | power, fuse current, voltage on nerv's +5V, +3V3 and `U20` |
| **B. Spikes** | the bridge closes and opens at full voltage | first microseconds, before `C91` has charged |
| B2 | hart's trip opens at about 200 A with a line bridged | peak on plus at the plug and on the chips |
| B3 | a load drops off, and nerv's own spikes (about 95 V for 10 µs) | whether they reach the plug |
| B4 | braking with nerv's `Q1` shorted and hart's FETs off, also a stop while a line is bridged | lasting 58.1 V plus spikes |
| **C. Normal bus** | 250 kbit/s, both directions, with the ground behind the resistors on one board and on both | dominant at least 0.9 V, recessive at most 0.5 V, at both ends; bit timing |
| C2 | 2 V of slow offset between pack minus and nerv's ground, plus fast steps from the motors' and the brake's switching, with the steepest edge multisim has from its own runs | margin to the ±12 V common-mode range, bus levels |
| C3 | the isolated supply switching, with each chip's real isolation capacitance; `C91` ±20 % and at two thirds | noise between the lines |
| C4 | `R136` or `R137` open | does the bus go on, unnoticed? |
| **D. Static** | 8 kV contact and 15 kV air (IEC 61000-4-2) on each line and on the CAN ground wire, with both boards and with only one plugged in | volts across `C91` (about 120 V by hand), the resistors and the isolation |

**Pass:** in A and B4 every chip stays inside its limits up to 58.1 V. In B spikes may kill a chip, but nothing burns and no pack voltage gets past the isolation or into nerv's logic. C has to work with margin.

### Bench

- The cases above through a current-limited supply, the chips' current at 50 V, and CAN with hart's 2 × 15 kΩ open.
- Count CAN errors while walking and braking, with the resistors fitted and bridged for comparison. Measure the voltage between the two CAN grounds.
- Static on the plug's contacts, powered and unpowered. Then check the 10 nF, the resistors and the bus.
- Pull CAN while the output is on: nerv sits after 1 s, hart opens after 60 s. The same with nerv's processor stopped, and while charging.

Sheets: TI SLLSFF7B (`ISOW1044`), SLLSF09F (`ISO1042`), SLLSES7D and SLLSES9D (TCAN1042HGV), Nexperia PESD2CANFD24LT-Q (2022-07-19).
