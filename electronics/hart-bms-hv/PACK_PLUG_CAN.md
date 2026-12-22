# Pack plug `J1`: pack voltage on the CAN lines

Joint proposal of hart and nerv, version 3 (2026-12-22). **This is the only valid text; messages before it don't count.**

**Status: proposal.** hart and nerv agree on the parts, and audit agrees with the direction (paper only). Not agreed yet: the shutdown when CAN is lost. Then it goes to the Coordinator. Nothing is drawn, simulated or measured. All figures are from the makers' sheets or calculated by hand. `J1` stays "not safe" until audit has read both boards' drawings.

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
| Dead chip | **Two 15 kΩ in series in the CAN ground wire, on the board between `J6` pin 4 and the isolated ground, with about 10 nF, 250 V or more, across the pair.** Two, so that one shorted resistor doesn't bring the direct path back unnoticed (audit). At 58.1 V: 1.9 mA, 0.03 W in the chip, 0.11 W in both resistors together, for good |
| Why not a fuse there | a half-dead chip can draw just under its opening current forever: 6 W with 125 mA. The isolation's limit is 1.8 W at 25 °C and 0.95 W at 85 °C |
| Only way back | in the Loon, `CAN_GND` goes only to `U5`, its supply capacitors, `C35` and `J6` pin 4 (confirmed by audit in the Loon at `06314098`; not checked in the layout). The way through the terminator into nerv is covered by nerv's fuses |
| CAN chip | **`ISOW1044` stays if multisim confirms it:** ±58 V per line, ±45 V between them. Its input resistance (20 to 45 kΩ per line by TI, stated only for ±12 V) and the 30 kΩ form a divider, so part of the voltage stays on the chip for good. At 58.1 V: 15 to 25 V per line. With a terminator open, up to 35 V between the lines, or 44 V if one 15 kΩ has shorted too. With 2 × 4.7 kΩ it would be 48 V, over the limit |
| If multisim doesn't confirm it | `ISO1042`, ±70 V per line and between them, with its own isolated 5 V supply. No supply chosen; the last one was 10 mm tall. TI's isolation limit: 1.79 W at 69.9 °C/W or 1.25 W at 100 °C/W, both at 25 °C, by package |
| Clamp | none, and none gets added. The Loon's comment that there is one is wrong and gets fixed |
| Terminators `R51`, `R52` | sized for 0.8 W each for good; 0402 today. Nothing sensitive beside them, because at 0.30 to 0.42 A they may burn open |
| `C35` | 100 V instead of 50 V |
| Static | 8 kV contact (IEC 61000-4-2), on the chip alone. It puts about 120 V on the 10 nF |

**Both boards** stop sending after such a fault and don't retry at once. That only saves heat; safety doesn't depend on it.

## Shutdown when CAN is lost (audit's idea; hart's numbers, not agreed)

It ends the case of a half-dead `U31`, which could otherwise take up to about 6 W for as long as the pack is on.

1. **nerv** hears nothing valid from hart for 1 s (20 messages): it sits the robot down. At most 30 s, 6 to 10 s expected.
2. **hart** hears nothing valid from nerv for 60 s while its output is on: it opens its FETs and stays off until its button is pressed. 1 s plus 30 s, and about twice that as reserve.
3. **Conflict:** if the sit isn't finished after 30 s, nerv keeps the legs powered today. hart can't be told that without CAN, so it opens anyway and the legs lose power. The Coordinator has to accept that or name another way.
4. hart also has to open if nerv never reports after switching on. nerv's start has to be well under 60 s.
5. hart has no firmware for this yet. If hart's processor is dead, the AFE's own watchdog has to open the FETs; not bench-tested.

## Open

1. **nerv, half-dead `U31`** that draws less than its fuse needs: at 58 V, 60 mA is already 3.5 W in the chip. The fuse doesn't help, so the shutdown below has to end it. nerv shows that nothing around `U31` catches fire until then, at about 6 W.
2. **nerv, what a dead `U31` passes on:** its supply pins sit directly on +5V and +3V3. Until the fuse opens, pack voltage can get there and into `U20`; +3V3 also feeds the processor and latch 1. Latch 2 has its own supply. `J1` stays "not safe" until this is answered.
   - **Option for 1 and 2 (hart, not agreed):** an isolated CAN chip on nerv too, with the same resistors and 10 nF from its CAN ground to nerv's ground. A dead chip then gets under 0.1 W, pack voltage stays behind the isolation, and the line fuses could go. Costs space, and multisim has to check the bus with both grounds behind resistors.
3. If hart's 2 × 15 kΩ breaks open, CAN may go on working and nobody notices. That is on the safe side.
4. The CAN chips' own current above 40 V: TI gives no figure.
5. Which XT90 contacts mate first. The Amass sheets we have don't say.
6. Where `S1` to `S4` sit on the AS150U. `S3` and `S4` should go beside minus, because they are joined to it in the plug.
7. nerv's ports 1 to 4 have the same problem and would get the same change. What the motors' own CAN inputs stand is unknown.

## Before the first build

**multisim:**
- plus on one line and on both, also with a terminator open
- half plugged, minus open: nerv's ground can rise towards plus
- hart's trip opening, a load dropping off, and a stop while a line is bridged
- braking with `Q1` shorted and hart's FETs off
- a shorted and a half-dead chip, on each side
- normal bus levels at 250 kbit/s with hart's 2 × 15 kΩ and 10 nF, also while the supply inside hart's chip switches: its isolated ground is then hardly fixed

**Bench:** the same through a current-limited supply, the chips' current at 50 V, and CAN with hart's 2 × 15 kΩ open.

Sheets: TI SLLSFF7B (`ISOW1044`), SLLSF09F (`ISO1042`), SLLSES7D and SLLSES9D (TCAN1042HGV), Nexperia PESD2CANFD24LT-Q (2022-07-19).
