# Pack plug `J1`: pack voltage on the CAN lines

Joint proposal of hart and nerv, version 9 (2026-12-22). **This is the only valid text; messages before it don't count.**

**Status:** the Coordinator has accepted the direction (2026-12-22), and audit agrees with it on paper. hart's side is drawn in the Loon and the schematic and placed, not routed. nerv gets an isolated chip with the same resistors if there's room. nerv would like that, but knows only after the current commit whether it fits. multisim has run the lasting voltages (case A) in a simple DC model; the rest is from the makers' sheets or calculated by hand, and nothing is measured. **hart's chip is the `ISO1042` now, because the `ISOW1044` didn't pass.** `J1` stays "not safe" until audit has read both boards' drawings and multisim's result.

## The problem

- In nerv's XT90PW(2+2) both CAN contacts sit between plus and minus, before nerv's fuse `F1`. A bent pin or something conductive can join plus to a line.
- hart's stops don't help: a hard short can reach about 200 A before the fast trip, and a few hundred mA never trips anything.
- nerv's clamp `D6` conducts from 25.5 to 35.5 V. If only one line is bridged and its fuse opens, 4 to 210 mA still flow through hart's 120 Ω terminator into `D6` on the other line. That is up to about 5 W, and often too little to open a fuse. So a fuse in front of the clamp doesn't cover it.

## At this plug: the pack has to measure 60 mΩ or more

**The whole short-circuit loop, cells included, must be 60 mΩ or more.** At 50 mΩ and 0.2 µH the pack's `Q5` is at 0.69 of 0.70 (multisim, rose#95 `f35ba09`), so there's no room. *That figure and the pass at 60 mΩ are open again (audit): the model lacked most of the loop.* **It's meant to carry the voltage limit too, provisional (audit, 2026-12-22): at least 60 mΩ warm, and at least 70 mΩ at the coldest temperature the pack may be used at.** **Neither is proven for 90 V: every voltage pass so far is withdrawn,** because most of the loop through `D25` was missing in the model (multisim, 2026-12-22). New runs are coming. The 90 V limit isn't proven any more: 60 mΩ holds it in the cold only with about 5 nH in `D25`'s path, and with 10 or 20 nH `Q5`/`Q6` reach 90.1 to 92.4 V (multisim, predicted, rose#95 `ab1a61e8`). **Until the cold value is measured and multisim's runs pass: no powered test on nerv with cells below 20 °C.** **Every pack is measured here, at the plug, before it goes on a robot:** 1 kHz, warm and full. No value written down, no robot. Better cells, a second pack in parallel or a shorter, thicker lead inside the pack lower it. How: `PROTECTION_REVIEW.md`, "a pack under 60 mΩ".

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
| Dead chip | **Two 15 kΩ in series (`R136`, `R137`) in the CAN ground wire, on the board between `J6` pin 4 and the isolated ground, with 10 nF, 500 V (`C91`) across the pair.** Accepted by the Coordinator on paper, if audit agrees with the calculation (audit: the resistors and `C91` stay, 2026-12-22) and multisim confirms that CAN still works with the ground offset at full leg current. The other condition, 45 V between the lines, was for the `ISOW1044`. Two, so that one shorted resistor doesn't bring the direct path back unnoticed (audit). At 58.1 V: 1.9 mA, 0.03 W in the chip, 0.11 W in both resistors together, for good |
| Why not a fuse there | a half-dead chip can draw just under its opening current forever: 6 W with 125 mA. The `ISO1042`'s limit is 1.25 W at 25 °C |
| Only way back | in the Loon, `CAN_GND` goes only to `U5`, `U6`, their supply capacitors, `C35` and `J6` pin 4 (confirmed by audit in the Loon at `207af9bf`, before `U6` came in; not checked in the layout). The way through the terminator into nerv is covered by nerv's fuses |
| CAN chip | **`ISO1042` (`U5`): ±70 V per line and between them.** It replaces the `ISOW1044` (±58 and ±45 V), which multisim couldn't confirm |
| Its supply | `UCC12050` (`U6`), TI, 2.65 mm tall at most: 4.7 to 5.3 V at 55 mA, read off TI's curve about 90 mA at 85 °C and 80 at 125 °C from 5.0 V, but only about 65 mA at 85 °C from 4.5 V. So +5V must not sag. The `ISO1042` needs 4.5 to 5.5 V and at most 73 mA while sending. 5 kVrms isolation for the chip alone, about 3.5 pF across it. **The board isn't isolated for 5 kV:** it keeps 1.4 mm between the bus side and the pack side, enough for the pack's voltage (audit: about 0.6 mm needed for bare outer copper up to 100 V). KiCad checks the 1.4 mm by a rule made from the Loon |
| Clamp | none, and none gets added. The Loon's comment that there was one is fixed |
| Terminators `R51`, `R52` | 2512, 1 W, for 0.8 W each for good; were 0402. Nothing sensitive beside them, because at 0.30 to 0.42 A they may burn open |
| `C35` | 100 V, was 50 V |
| Static | 8 kV contact (IEC 61000-4-2), on the chip alone. It puts about 120 V on the 10 nF |

**Both boards** stop sending after such a fault and don't retry at once. That only saves heat; safety doesn't depend on it.

### multisim, case A: lasting voltage (rose `4b0b942`, DC model, 36 to 58.1 V)

- **`ISOW1044` is out.** With both terminators open and nerv's TCAN1042HGV it gets the full 58.1 V between the lines, 45 allowed. With only hart's terminator open and nerv unplugged the limit is passed once the chip's inputs draw less than TI's figures, which hold only for ±12 V and a powered chip: from about 100 kΩ, or just over 45 kΩ with one 15 kΩ shorted. **An unpowered chip is about 1 MΩ** (TI: 5 µA at 5 V), so it gets nearly the full voltage with nothing else broken.
- **`ISO1042` passes everywhere:** 60.6 V at most of 70, whatever its inputs draw.
- **nerv's TCAN1042HGV with one line shorted to ground** puts pack voltage across hart's terminators: 5 to 14 W in each of `R51` and `R52` until nerv's fuse opens. They may burn open, which is safe for the `ISO1042`. An isolated chip on nerv avoids it.
- **hart's own chip dead:** 0.01 W in it, 0.11 W in both 15 kΩ together, or 0.23 W in one if the other is shorted.

## When CAN goes silent (Coordinator, 2026-12-22)

- **nerv** hears nothing valid from hart for 1 s (20 messages): controlled sit, then no re-arming until a person has looked at it. If the sit isn't finished, the legs stay powered. A shorter gap is only logged. Applies only from the first valid message after switching on; before that nerv simply doesn't arm.
- **hart keeps its output on,** as `battery/BMS.md` §6 says. A broken CAN wire must not drop a standing robot. hart's own protections (overcurrent, cell voltage, temperature) don't change. HV has no firmware yet; its first version has to pass a test for this: CAN silent, output stays on.
- **So nothing ends a half-dead `U31`** (up to about 6 W) as long as the pack is on. nerv's isolated chip has to solve that. If it doesn't fit, the Coordinator decides again.

**Audit's check of `9ca51d1f` (2026-12-22):** `U5` and `U6` are right (pins, nets, lands), and `CAN_GND` goes nowhere else. On paper the plug sees at most 58.0 V against 70 V allowed on both boards, for lasting voltage; multisim repeats it with the peaks. The supply is accepted on paper: about 45 mA on average on a full bus, 55 mA promised by TI, with `+5V` above 4.5 V at `U6`. **`U6` draws about 50 mA with no load** (TI, typical), about 0.25 W for as long as `Q17` is on: it has to be in the pack's idle consumption.

## Does the bus still work? On paper, yes (audit)

Calculated by hand, for both boards. multisim and the bench decide.

- **Ground offset:** 0.2 to 2 V from the drop in the pack leads (30 to 200 A, 5 to 10 mΩ assumed). The chips receive from −12 to +12 V, and the isolated side floats along with the bus.
- **Switching noise:** about 3.5 pF across `U6`'s isolation (TI) plus 1 pF across `U5`'s (TI). A 58 V step moves the CAN ground by about 25 mV on the 10 nF.
- **Static:** through the chip into the 10 nF and on to pack minus. About 120 V at 8 kV contact, 225 V at 15 kV through air, 320 to 340 V if the capacitor has lost a third of its value. So 500 V, not 250. The resistors have to stand the same for a moment. The path from the capacitor's plug end to pack minus has to be short and wide.
- **Supply current** (TI): the `ISO1042` draws 43 mA typical and 73 mA at most while dominant, 3 to 4 mA recessive. Through `U6` at 60 % efficiency that is about 125 mA from +5 V at the peak. With its output shorted `U6` takes 245 mA.
- **Bus load:** about 78 messages a second as planned, about 4 % of 250 kbit/s (nerv's rate and the 1 s power message are assumed at 20 each). A chip draws the dominant current only for its own bits, so about 50 mA on average.

## Open

1. **nerv, half-dead `U31`** that draws less than its fuse needs: at 58 V, 60 mA is already 3.5 W in the chip. Neither the fuse nor firmware helps, and the pack stays on.
2. **nerv, what a dead `U31` passes on:** its supply pins sit directly on +5V and +3V3. Until the fuse opens, pack voltage can get there and into `U20`; +3V3 also feeds the processor and latch 1. Latch 2 has its own supply. `J1` stays "not safe" until this is answered.
   - **Answer to 1 and 2, if there's room (Coordinator and audit recommend it):** an isolated CAN chip on nerv too, with the same resistors and 10 nF from its CAN ground to nerv's ground. A dead chip then gets under 0.1 W, pack voltage stays behind the isolation, and the line fuses could go. Costs space, and multisim has to check the bus with both grounds behind resistors.
3. If hart's 2 × 15 kΩ breaks open, CAN may go on working and nobody notices. That is on the safe side.
4. The CAN chips' own current above 40 V: TI gives no figure.
5. Which XT90 contacts mate first. The Amass sheets we have don't say.
6. AS150U: the pack half's sheet (page 2) shows the four signal contacts 2 × 2 between the poles, 3.6 mm apart. As far as the small numbers can be read, 3 and 4 are beside one pole and 1 and 2 beside the other. Which pole is plus has to be checked on a real part. `S3` and `S4` have to be the two beside minus, because they are joined to it in the plug; if they turn out beside plus, they swap with `S1` and `S2`.
7. **nerv's processor hanging** (open for nerv; the pack isn't the place to solve it): its watchdog, and what the legs do when the motors' own 100 ms CAN timeout runs out.
8. nerv's ports 1 to 4 have the same problem and would get the same change. What the motors' own CAN inputs stand is unknown.

## Before the first build

### multisim: both boards in one model

hart as drawn: `U5`, `U6`, `R51`, `R52`, `C35`, `R136`, `R137`, `C91`. nerv in both versions: isolated chip with the same resistors, and TCAN1042HGV-Q1 with a fuse per line. Lead: 24 AWG for the signals, 10 AWG for power, short and long. Resistances ±1 %, input resistance 20 to 45 kΩ per line at hart and TI's range for nerv's chip, cold and hot.

**Limits:** hart ±70 V per line and between them, against its own isolated ground. nerv ±70 V for both with the TCAN1042HGV-Q1; TI's figures for the isolated chip if it's that. Chip current above 40 V is unknown: run it at 0, at the sheet's limit and at twice that.

| | Case | Shows |
|---|---|---|
| **A. Lasting voltage** | 36, 50.4 and 58.1 V on `CAN_H`, on `CAN_L`, on both | volts per line and between the lines at each chip, power in every resistor and chip |
| A2 | the same with one terminator open, on each board | hart's part of A is done, see above |
| A3 | the same with `R136` or `R137` shorted | same |
| A4 | half plugged: plus and CAN joined, minus open, nerv's load on | nerv's ground rises towards plus |
| A5 | one chip shorted (line to ground, line to line), and half dead: the resistance that gives the most heat, on each board | power, fuse current, voltage on nerv's +5V, +3V3 and `U20` |
| **B. Spikes** | the bridge closes and opens at full voltage | first microseconds, before `C91` has charged |
| B2 | hart's trip opens at about 200 A with a line bridged | peak on plus at the plug and on the chips |
| B3 | a load drops off, and nerv's own spikes (about 95 V for 10 µs) | whether they reach the plug |
| B4 | braking with nerv's `Q1` shorted and hart's FETs off, also a stop while a line is bridged | lasting 58.1 V plus spikes |
| **C. Normal bus** | 250 kbit/s, both directions, with the ground behind the resistors on one board and on both | dominant at least 0.9 V, recessive at most 0.5 V, at both ends; bit timing |
| C2 | the offset at full leg current, and at least 2 V of slow offset between pack minus and nerv's ground, plus fast steps from the motors' and the brake's switching, with the steepest edge multisim has from its own runs | margin to the ±12 V common-mode range, bus levels |
| C3 | the isolated supply `U6` switching (3.5 pF), with each chip's real isolation capacitance; `C91` ±20 % and at two thirds | noise between the lines |
| C4 | `R136` or `R137` open | does the bus go on, unnoticed? |
| **D. Static** | 8 kV contact and 15 kV air (IEC 61000-4-2) on each line and on the CAN ground wire, with both boards and with only one plugged in | volts across `C91` (about 120 V by hand), the resistors and the isolation |

**Pass:** in A and B4 every chip stays inside its limits up to 58.1 V. In B spikes may kill a chip, but nothing burns and no pack voltage gets past the isolation or into nerv's logic. C has to work with margin.

### Bench

- The cases above through a current-limited supply, the chips' current at 50 V, and CAN with hart's 2 × 15 kΩ open.
- Count CAN errors while walking and braking, with the resistors fitted and bridged for comparison. Measure the voltage between the two CAN grounds.
- Static on the plug's contacts, powered and unpowered. Then check the 10 nF, the resistors and the bus.
- Pull CAN while the output is on: nerv sits after 1 s and doesn't re-arm, hart stays on.

Sheets: TI SLLSF09F (`ISO1042`), SNVSB38D (`UCC12050`), SLLSFF7B (`ISOW1044`), SLLSES7D and SLLSES9D (TCAN1042HGV), Nexperia PESD2CANFD24LT-Q (2022-07-19).
