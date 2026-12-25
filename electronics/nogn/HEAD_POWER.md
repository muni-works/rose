# Head power: bigger feed or power cap

Numbers for Cam's decision, 2026-12-22. Copper targets are in [POWER_COPPER.md](POWER_COPPER.md).

Labels: **[D]** datasheet, **[C]** calculated, **[E]** estimate. **Nothing is measured, bought or tested.**

## Short version

- **Design basis (coordinator, 2026-12-22): 3 A, option B below.** It counts only once the chuk pins pass a bench test at 3 A and nerv's `J15` placement fits. Nothing is approved for ordering.
- **At 3 A, the 48 V feed covers every mode at any pack voltage.** Charging at full load would then hit the 12 V converter instead: it needs 90 W, and the converter is designed for 60 W and limits near 84 W.
- **At today's 1.5 A limit, 40 W mode fits only part of a discharge.** A board at the low end of tolerance (1.37 A) runs it for about 60 % at a realistic load, and never at the worst case. 25 W mode fits throughout at a realistic load.
- **JST GH has to go at `J15` and `J800` either way.** It is rated 50 V **[D]**; a full pack is 50.4 V, and nerv expects up to about 55 V on regen.
- **The present chuk has one 48 V pin.** Mill-Max's own 0906-0-15-20-76-14-11-0 sheet says 8 A at 30 °C rise, 6.4 A derated, one pin in free air **[D]**. The sheet prints no revision; this copy was generated on 2026-12-22. An older 0906 sheet (Farnell, last modified 2018-06-22) says 2 A continuous, 3 A peak, which gryp took as about 1 A worn. The 0.85 A column below covers that worst reading. Either way, one open pin cuts head power.

## Loads

Converters assumed 93 % each **[E]**. "Realistic" means sustained use, not a measurement.

| Load | Worst case | Realistic | Basis |
|---|---|---|---|
| Orin NX module | 40 W | 40, 25, 20 or 15 W by mode | [E] NVIDIA's datasheet not read |
| Speakers | 6.7 W | 1.5 W | [E] both |
| Fan | 1 W | 0.5 W | [E] both |
| Mic array | 1 W | 1 W | [E] both |
| Hub, Ethernet, deserializer, sensors, CAN | 3 W | 2.5 W | [E] both |
| NVMe SSD | 5 W | 2 W | [E] both, no drive chosen |
| Wi-Fi, AX210 | 2 W average, 5 W peak | 1.5 W | peak [D], averages [E] |
| Two AR0234 cameras, 3.3 V | 2.5 W | 2.5 W | [E] kept from the GMSL2 cameras. No maker's figure for the CSI ones; `U814` stops at 1.9 W |
| Head pack charging | 24 W, only when allowed | 0 W | [D] 2 A limit |

Input power at 48 V **[C]**, not charging:

| Module mode | Worst case | Realistic |
|---|---|---|
| 40 W | 70.6 W | 59.3 W |
| 25 W | 53.2 W | 42.0 W |
| 20 W | 47.4 W | 36.2 W |
| 15 W | 41.7 W | 30.4 W |

A Wi-Fi peak adds about 3.5 W. Charging adds about 26 W, so the 40 W worst case becomes 96 W.

## Power available against pack voltage

Watts at the head's input **[C]**. The eFuse limit is 1.37 A minimum, 1.5 A typical and 1.64 A maximum, including the resistor's 1 % **[D]**.

"Discharge used" is the share of charge already drawn, full to 36 V (3.0 V per cell). It comes from the Molicel P50B 0.2C curve **[D]**, read off the published graph, so allow a few percent.

| Pack | Discharge used | 0.85 A, protects a worn pin | 1.37 A | 1.5 A | 1.64 A | 3 A |
|---|---|---|---|---|---|---|
| 50.4 V | 0 % | 43 | 69 | 76 | 83 | 151 |
| 48.0 V | 19 % | 41 | 66 | 72 | 79 | 144 |
| 45.6 V | 41 % | 39 | 62 | 68 | 75 | 137 |
| 43.2 V | 62 % | 37 | 59 | 65 | 71 | 130 |
| 40.8 V | 79 % | 35 | 56 | 61 | 67 | 122 |
| 38.4 V | 91 % | 33 | 53 | 58 | 63 | 115 |
| 36.0 V | 100 % | 31 | 49 | 54 | 59 | 108 |

## How much of a discharge each mode covers

**[C]**, robot idle. Walking at 5 A lowers the pro pack's voltage by about 0.8 V (157 mΩ, hart's provisional estimate), which takes up to 8 points off.

| Module mode, load | 0.85 A | 1.37 A | 1.5 A | 1.64 A | 3 A |
|---|---|---|---|---|---|
| 40 W, worst case + charging | 0 % | 0 % | 0 % | 0 % | feed 100 %, 12 V converter too small |
| 40 W, worst case | 0 % | 0 % | 26 % | 63 % | 100 % |
| 40 W, realistic | 0 % | 60 % | 86 % | 99 % | 100 % |
| 25 W, worst case | 0 % | 89 % | 100 % | 100 % | 100 % |
| 25 W, realistic | 2 % | 100 % | 100 % | 100 % | 100 % |
| 20 W, realistic | 66 % | 100 % | 100 % | 100 % | 100 % |
| 15 W, worst case | 4 % | 100 % | 100 % | 100 % | 100 % |
| 15 W, realistic | 100 % | 100 % | 100 % | 100 % | 100 % |

The 40 W worst case also needs 66.5 W from the 12 V converter. Today's converter has no margin for that, and its top FET may overheat. See [BUCK_12V.md](BUCK_12V.md).

Firmware has to plan for 1.37 A, because any given board could be that low.

## What limits the current

| Part | Limit | Basis |
|---|---|---|
| JST GH, two 48 V contacts | 2 A; 1 A with one open; **50 V** | [D] at 26 AWG |
| Chuk, one 0906 pin per net | 6.4 A derated by the current sheet, about 1 A worn by the old one; 0 A if it opens | [D] and [E]; needs a bench test |
| Chuk, two 0853 pins per net (rose#70) | 4.8 A each, worn and enclosed | [E] gryp, from 9 A [D] |
| nerv Port 5 | 1.74 to 1.96 A before the 3 A change, 3.45 to 3.9 A after | [C] nerv, proposed |
| nogn eFuse | 1.37 to 1.64 A | [C] |
| Wire, both sides | gauge and length not chosen | |

## Options

Pin prices are undated distributor listings.

| | A. Power cap | B. 3 A, XT30(2+2) at nerv, Micro-Fit at nogn | C. JST PA, 10-way |
|---|---|---|---|
| Good for | 0.85 A | 3 A | 3 A |
| Connector rating | must be above 55 V; part not chosen | XT30 15 A, 500 V withstand; Micro-Fit 5 A per contact at 12 circuits and 20 AWG, 600 V [D] | 3 A at 22 AWG, 250 V [D] |
| With one 48 V contact open | off | nerv end off (one contact per pole); nogn end still on | still 3 A |
| Chuk pins per net | 1 × 0906, as drawn | 2 × Mill-Max 0853 | 2 × Mill-Max 0853 |
| Pogo pins, per head | about $5 to $6 | about $10 | about $10 |
| Connector price | not priced | no reliable price found | about $1 for the header (RS Australia, $1.45 AUD) |
| Wire | 26 to 24 AWG [E] | 20 AWG (10 A [D]) | 22 AWG |
| nogn | new connector; eFuse limit to about 0.85 A | one 12-way connector, about 22 × 10 mm [E] against 17 × 6.4 mm now; **not laid out** (below) | about 22 mm wide against 17; not laid out |
| nerv | new connector; one resistor sets port 5 to about 0.93 A | **doesn't fit the present spot:** needs about 26 mm of edge [E] and port 5's FETs moved; no placement tried. Shunt and limit resistors change | **doesn't fit:** 22 mm against 16 to 17 mm of edge |
| gryp | contact strip as drawn | local bosses, or an adapter 4.5 mm deeper; new pad ring | same as B |
| Module | 15 W mode; 20 W for about two thirds of the discharge | all modes; charging only at lower load | same as B |

- **More pins on a GH doesn't solve it.** The 50 V rating rules it out whatever the count.
- **Molex Micro-Fit 3.0 at nerv** was ruled out: probably too deep for its 6 mm **[E]**.
- **XT30(2+2) stays outside the chuk.** gryp's cable channel is 3 mm high and the plug is 4.2 mm or more. It is also only rated for 100 mating cycles **[D]**, which is fine for a harness but not for head swaps.
- **Not priced:** the deeper adapter, pad ring, harness and new boards.

**Recommendation: B.** The connector has to change anyway, so the extra cost of 3 A is mostly the chuk and nerv's port 5 layout. It still needs a bench test of the pins and a nerv placement that fits.

### `J800` on this board

- **Don't use a second XT30PW(2+2) here.** `J12`, the 12 V head pack input, already is one. The neck cable would fit it and put 48 V on the pack input.
- **Agreed with nerv and gryp:** one 12-way Molex Micro-Fit 3.0 right-angle header, 43045-1200, 20 AWG for the four power wires. nerv uses a Nano-Fit 1053141112 at `J15`, because the Micro-Fit overlaps its `J14`. The cable has a different plug at each end, wired pin number to pin number.
- **SEAT1 and SEAT2** go to GND through 4.7 kΩ and 10 kΩ (1 %) on this board. nerv turns 48 V on only when it reads both.
- **Pin order,** the same at both ends. Pin n sits across from n+6:

| Column | Pin | Net | Pin | Net |
|---|---|---|---|---|
| 1 | 1 | 48V | 7 | 48V |
| 2 | 2 | GND | 8 | GND |
| 3 | 3 | CANH | 9 | CANL |
| 4 | 4 | EN | 10 | ESTOP |
| 5 | 5 | SEAT1 | 11 | SEAT2 |
| 6 | 6 | T1_P | 12 | T1_N |

- **Micro-Fit rating:** 5 A per contact for 12 circuits at 20 AWG, all powered, 30 °C rise **[D]** (PS-44300-001 L3, 2016, interpolated by Molex; PS-43045 M1, 2007, also gives 5 A at 20 AWG). 600 V UL, 250 V TUV, 105 °C maximum including the rise. By I², 3 A through one contact is about 11 °C of rise **[E]**. Both sheets are old revisions; the current one couldn't be downloaded. The Nano-Fit figure is with nerv.
- **It fits.** The header takes 29.1 to 52.3 mm along the bottom edge, on the back. No chip moved; 30 small parts did. The KiCad 10.0.9 run for it was without the board's net classes and doesn't count, and the 48 V path solves at 10.6 mΩ through one contact, against a 20 mΩ target. This uses KiCad's footprint. Check it against Molex's drawing before any order.
- **What the move costs:** the T1 choke `L851` now sits on the front, about 6 mm above the pins, and the T1 pair isn't routed. A camera power resistor, a camera capacitor and a USB-C capacitor moved 7 to 14 mm. The gap to `U851` is 0.1 mm between courtyards.
- **Not hot-pluggable: don't connect or disconnect `J800` with 48 V on.**

### If a chuk pin can only carry 2 A

From gryp, worked out from the drawing, not modelled:

- **2 pins per net is today's layout.** Each carries 1.5 A at 3 A. **If one contact opens, the other carries 3 A, over the 2 A limit.**
- **3 pins per net doesn't fit as drawn.** The third GND pin fits. The third 48 V pin hits a tab on rose's flange, or its pad covers the CAN pins. rose is redesigning that flange, so moving the tab could make room.
- **So 2 A per pin isn't a drop-in fallback.** If the 0853 pin fails its bench test, gryp would look for another pin first. gryp counts on 4.8 A per pin, worn and enclosed.

### Raising the head's limit to 3 A

- `R807` goes from 12 kΩ to 6 kΩ: 2.75 A minimum, 3 A typical, 3.28 A maximum **[C]**.
- The eFuse then allows pulses near 6.6 A for up to 31 ms. nerv's planned trip is 3.45 to 3.9 A after at least 0.14 s, and about 10 A for a short circuit, so both fit.
- The value stays at 1.5 A until the connector and pins change.

## Firmware must shed load, whichever option wins

The eFuse trips after 162 ms at its limit **[D]**, which reboots the head. Firmware should never get there.

- **Rule:** keep input power under `0.95 × limit × pack voltage`, using the lowest limit in the chain. At 1.37 A and 36 V that is 47 W.
- **Order:** head pack charging, then speaker volume, then module power mode, then SSD and Wi-Fi.
- **Source:** nerv can send pack voltage and allowed power over CAN about every 10 ms **[E]**. This needs firmware and a protocol on both sides.
- **If messages stop:** fall back to our own reduced mode with charging off. Not NVIDIA's 15 W mode, that needs a restart (see "Module modes").
- **Gap:** nogn can't measure its own 48 V input today. The current output (`EF_IMON`) only reaches a test point. An input monitor on I2C would let the head shed load without nerv.

## Undervoltage (proposed; hart's figures are estimates)

| Point | Pack voltage | Basis |
|---|---|---|
| Firmware starts limiting power | 42 V, falling | [E] proposal |
| Lowest voltage hart should allow under load | 36 V | [E] proposal, 1 V above the next line |
| eFuse turns off | 34.1 V (33.1 to 35.0) | [C] as built |
| eFuse turns back on | 36.5 V (35.8 to 37.2) | [C] as built |

- **Keep the eFuse threshold.** Its 2.4 V hysteresis is enough.
- **Capacitors only cover blips.** Today's 16 µF holds 71 W for about 0.24 ms. Each millisecond from 36 V costs about 130 µF at 71 W, or 76 µF at 42 W **[C]**. hart allows peaks of up to 1 s, which capacitors can't cover.
- **Hold-up proposal: 1 ms.** It also needs a reverse-blocking FET, or the stored charge drains back into the bus.
- **Long sags are hart's and nerv's to prevent.** hart agrees with 36 V as the target and will send a current limit that holds it, updated every 50 ms. It only works if nerv obeys it, and a sudden load can still dip lower.
- **By hart's estimate, a 76 A peak on the max pack** stays above 36 V down to about 42 V resting, and above 34.1 V down to about 40 V.
- **The pack won't cut off first.** Its cut is 30.4 V for about 250 ms, with recovery at 38.9 V (proposed), so the head drops out before the pack does.
- **With a charged head pack fitted,** the head should ride through a bus dropout. Without one, it loses power within a millisecond, with no clean shutdown. Capacitors can't buy the seconds a shutdown needs.
- **Turn-on is gentle.** The eFuse ramps its output over about 22 ms, which draws about 35 mA into 16 µF. The 12 V converter's soft start adds about 0.1 A **[C]**.

## Head seating and `CHUK_EN`

- **An open `CHUK_EN` now turns the head off by design.** The eFuse pin can source up to 10 µA and needs less than 0.8 V **[D]**. The old 100 kΩ at `R806` allowed 1.0 V. It is now **47 kΩ, 1 %**: 0.48 V at most **[C]**, on limits that hold from -40 to 125 °C.
- **It still turns on.** The pin needs 2.0 V **[D]**. nerv drives it from 3.3 V through 1 kΩ, and this board adds 10 kΩ in series:

| nerv output | Ground lift | At the pin, 47 kΩ **[C]** | With 33 kΩ |
|---|---|---|---|
| 3.2 V, about 3.09 V at the connector (nerv, worked out from ST's figure) | 250 mV | 2.29 V | 2.10 V |
| 2.8 V (nerv's paper minimum) | none | 2.24 V | 2.07 V |
| 2.8 V | 250 mV | **1.99 V, just short** | 1.82 V |

- The last two rows use ST's guaranteed level at 8 mA. The load here is under 0.1 mA, so nerv expects the first row. The extra margin is why the value is 47 kΩ and not the 33 kΩ first proposed.
- **`C809`, 22 nF, rides through contact bounce** for roughly 0.2 to 1 ms **[C]**, depending on where the pin's threshold falls. Without it, power cuts in about 1 µs.
- **The 48 V pin stays live with the head off today.** nerv plans to switch port 5 on only when it reads both SEAT resistors, which sit on this board.
- **Head removal and ESTOP:** pulling the head opens ESTOP, which only nerv's MCU sees. What the body then does is not defined.
- **Don't treat `J15` or `J800` as hot-pluggable.**

### If GND opens while 48 V stays connected

Head ground rises as the board discharges its own input. gryp's peaks assume it stops when `U800` turns off. It doesn't: the dividers and `U800` keep draining the 100 nF left on the input. Estimates **[C]**, ignoring current through the signal wires:

| Bus | When `U800` turns off (34.1 V, about 0.2 ms) | After 5 ms | Worst case |
|---|---|---|---|
| 50.4 V | 16 V | 27 V | 50.4 V |
| 55.6 V | 22 V | 32 V | 55.6 V |
| 60 V | 26 V | 37 V | 60 V |

These figures are for the old eFuse `U800`. The new switch `U32` turns off at 27.4 to 28.9 V, so its row needs a new run. `U800`'s threshold was 33.1 to 35.0 V. nerv switches off within 5 ms. Design to the worst case.

**A steady 60 V:** the old clamp `D808` (SMAJ51A) could start to conduct at 56.7 V. Its replacement, two 5.0SMDJ54A, starts between 60 and 66.3 V, so 60 V is just inside. The switch turns off at 61.4 to 68 V.

| Wire | What happens | Fix |
|---|---|---|
| ESTOP | `Q800`'s body diode puts nearly 48 V on nerv's input | done here: `R837`, 2.2 kΩ 1 %. nerv raises its own to 10 kΩ and adds a clamp |
| EN | a few mA into nerv through `R805` | none needed, per nerv |
| CAN | the bus can reach 60 V, above the old MCP2562FD's ±58 V | done here: `U801` is a TCAN1042HGV, rated ±70 V **[D]**. nogn has no clamp on CANH or CANL, and nerv leaves its own (`D25`) unfitted |
| T1 | the 48 V step reaches the coupling capacitors | done here: `C881`, `C882` are 100 V, as on nerv. The effect on the PHY pins is not analysed |

**ESTOP levels with `R837`:** low reads 0.59 to 0.63 V, or 0.79 to 0.84 V with 250 mV of ground lift. nerv's limit is 0.3 × its supply, 0.96 to 1.03 V. So the margin is at least 0.17 V **[C]**. High (open) is pulled to 3.3 V and means stop.

`R805`, `R806`, `C809`, `R837`, the 100 V ratings, the 12-way `J800` with its SEAT resistors (`R838`, `R839`) and the new CAN parts (`U801`-`U803`) are in `nogn.loon`, not in `board/nogn_routed.kicad_pcb` or `nogn.kicad_sch`.

### The 48 V contacts after the head is lifted off

Calculated, not measured. For hart's battery swap list, gryp's plug and skul's sleeve.

- **Input capacitors:** up to 19.5 µF, 33 mJ at 58 V. They reach the contacts through `Q44`'s body diode. The dividers, about 30 kΩ together, bring it from 61 V under 5 V in 1.5 s, with the largest divider open in 2.4 s **[C]**. **Plan with 3 s, that still holds.** `C890` can't feed back, and has 3.6 V at most.
- **Pack voltage: two parts block it, `Q3` and `Q78`** (since `Q78` is drawn). Only with both shorted do the pads get 7 to 11 V, through `L1` and the body diodes of `Q1` and `Q44`, limited only by the pack. **`Q44` left on or shorted doesn't matter for that,** it never blocked this way.
  - **`U3` can't pump it up to 48 V:** its SYNCIN pin is at ground, that's diode emulation, no current backwards through `L1` (TI SNVSAI4B) **[D]**.
  - **The latch chip's supply:** `D22` and `D24` block, two diodes in series.
  - **Leakage:** `Q78` lets 100 µA through hot, and the 22k at `SW_MID` keep that at about 2 V **[C]**.
  - **Tested at every start:** `Q78` by `Q1Probe`, `Q3` by `V12` under 3 V while 48 V is held off (`q3_opens()`). **Both only in the models, nothing on a chip.** Condition from the audit through hart, for heads with a cell. **Before a head with a cell: a bench test with each of the two shorted,** [BENCH.md](BENCH.md) row 137. A condition on hart's side too (rose#221).
  - **Neck switches read differently by hart's contacts and nerv: no start, nothing more.** nerv sends "both seat wires good" in `0x013`, byte 4 bit 5 (`0f94e872` on #50): 1 only if it has just read both in their window. A missing or old message counts as 0. hart's output stays on, so a walking robot can sit down (hart, 2026-12-22).
- **USB-C:** `Q19` and `D44` both have to fail.
- So: no bare contacts on the head's half, a sleeve on the wires, and nobody touches the contacts while the head is on.

### Battery swap

Everything is switched off before the head is lifted: see [SWAP.md](SWAP.md).

### No pack, no walking

**Decided by the coordinator, 2026-12-22. Not programmed.** Without a pack, a short break in the neck contact turns the head off, and a robot in mid-step then falls. **The overhead support stays until this is built and tested.**

- nerv allows walking only while the head reports a pack that is in, switched on, not stopped and able to carry the head alone. No message, an old one or an unclear one counts as "no pack".
- **Message to nerv,** every 100 ms, 8 bytes: bits, charge in %, lowest cell in mV (2 bytes), age of the pack's data in 10 ms, format version, sequence, checksum. Identifier `0x010`, provisional (nerv). Too old after 300 ms, pack data too old after 1 s.
  - **Bit 0:** pack in, its data at most 1 s old, no stop, **and hart's state bit 3 "can take over the head now" is set.** A frame without that bit (before `0xA9`) means bit 0 stays off.
  - **Bit 2, "may take another step":** everything in bit 0, lowest cell over "no new step" with a measured resistance, coldest cell at 10 °C or more, charging off, the trip test passed since the last return of 48 V, and the 20 W mode read back. One missing: off in the next message, 0.1 s later at most.
  - Bit 3 of this message is something else: "battery swap wanted" (nerv).
- **Bits:** 0 pack is fine, 1 may start walking, 2 may take another step, 3 battery swap wanted, 4 to 6 why not (battery too low, too cold, no pack, pack stopped, no valid data, power limit not set). nerv shows the reason to the person.
- Bit 0 or 2 gone while walking: finish the step, feet side by side, controlled sit, no new step. A person has to enable again.
- **A sit-down that has started goes before the head's clean shutdown** (hart, coordinator): drop the load, sit, and shut down only once nerv reports "sit finished": about 13 s after the request, a few seconds more from walking, 30 s at most, counted from the request (rose, 2026-12-22, added up; only the lowering itself is simulated). It starts about 9 s after the request: warning, wait, arms down, second warning. **Missing after 30 s:** the head stays on and says "sit not finished, support the robot". nerv keeps the legs powered. For the pack, plan with 70 s in all. **Exception:** lowest cell under 3.02 V for 0.3 s. The pack is about to cut off at 2.985 V then, so save what you can.
- **Dropped when a sit starts:** charging, speakers, microphones. That leaves 36 W at the pack in the 20 W mode, 58 W if the mode limit has failed (worst-case estimates, 93 % converters). **hart calculates that both hold** from "no new step" with an aged pack: 58 W for 381 s at 10 °C and 141 s at 23 °C, and still 76 s with worse cells. If nothing gets dropped, 71 W, don't count on more than 15 s at 10 °C. With cells 30 % over the assumed resistance 71 W cuts off at once at 10 and 15 °C, so the pack's own measured resistance always counts when it's higher.
- **After "sit finished" the head stays on as long as the battery allows,** warns loudly, and shuts down only when the battery demands it or a person has confirmed the support (nerv). **Reason:** the crouch holds without the head, but the head's silence starts nerv's 60 s timer. Then the legs lose power and the robot rolls back, and its head hits at 4.2 m/s (rose, calculated). By design, not programmed or tested.
- **No charging while walking.**
- Without a pack the head stays under 41 W, by software.

**Levels (hart, final, approved by the coordinator).** For the lowest cell, current positive when the pack delivers:

- **No new step:** `cell < 3.10 V + (8.3 A − current) × R`
- **Start walking:** `cell > 3.25 V + (8.3 A − current) × R`
- **R** goes by the coldest cell: 71 mΩ at 10 °C, 2 mΩ less for each degree, 45 mΩ from 23 °C up. If the pack measures more, its figure counts, the worst of the three cells.
- **No walking without a measured value,** or with one more than 30 % over the rule's: above 92 mΩ at 10 °C, above 58 mΩ from 23 °C (coordinator). `rint_updates` 0 means not measured. The 98 mΩ in `MODULE_FIT.md` stay for the shutdown rule only.
- **Measuring needs load steps on the pack alone** (hart): charging paused, load steady within 150 mA for 1 s, then at least 1 A more or less, steady for 1.5 s. On the neck the pack carries nothing, so nerv has to switch port 5 off for it. **Only while the robot is on its support or sitting, never standing:** the head hangs on a pack nobody has measured yet. Sequence in `MODULE_FIT.md`, four steps up and down, 8 readings, about 20 s. **Not shown yet:** whether the computer's load can be held that steady (bench row 74).

### A FET stuck on its diode: `C790`, `C24`, `C94`, `C95`

If one of these capacitors shorts, the ideal diode chip behind it has no gate voltage. The FET stays off and its own diode carries the current, at about 0.75 V **[E]**. At TI's 50 °C/W (1 square inch of 2 oz copper) and 60 °C air **[C]**:

| Capacitor, FET | Load | Heat | Chip temperature, steady | Copper needed for 125 °C |
|---|---|---|---|---|
| `C790`, `Q15` | 47 W from the pack, 4.3 A | 3.2 W | 220 °C | 20 °C/W |
| the same | 58 W while sitting down, 5.5 A | 4.1 W | 267 °C | 16 °C/W |
| the same | 20 W, head alone, 1.8 A | 1.4 W | 128 °C | 48 °C/W |
| `C24`, `Q3` | 47 W from the neck, 4.1 A | 3.0 W | 212 °C | 21 °C/W |
| `C94` `Q18`, `C95` `Q19` | charging, 1.8 A | 1.4 W | 128 °C | 48 °C/W |

- **`Q18` and `Q19`:** no detection needed if their copper reaches 45 °C/W or better, about 1.5 to 2 square inches together with inner layers **[E]**. That goes into the trial route as a requirement, to be measured on the first board.
- **`Q15` and `Q3`:** copper can't do it. They need detection. The load has to come down to about 1.7 A, 19 W at 11 V.
- **`Q15`:** the latch chip already measures both sides, `VBAT` and `VSYS_OR`. Good: a few mV apart. On its diode: 0.5 to 0.8 V. **The start test already notices it,** because switching `U15` off then changes nothing. It tells "`Q15` shorted" and "never turns on" apart by `VBAT` minus `VSYS_OR`. The dividers' error is up to about 0.3 V, so the program needs one calibration per board.
- **`Q3`:** `VSYS_OR` falls to about 11.5 V with 48 V there. No pack above that level: this shows. With a fuller pack the pack carries the load and `Q3` stays cool.
- **Decided (coordinator, 2026-12-22):** seen for 1 s: loads off, no new step, 20 W, sit down. Clean shutdown as soon as nerv reports the sit is finished, 60 s at the latest. **If the computer ignores that, the latch chip cuts after 75 s.** That is never sooner than 74 s after the warning, with any flicker (model), so a sit of up to 60 s and 13 s of shutdown fit before it. In the rules (`Diode` in `tools/latch_rules.rs`): `V12`, or `VBAT` while `V12` is under 9 V, stands 0.35 V over `VSYS_OR` (audit: with 48 V there a full pack may stand higher without carrying anything). Good FETs with 0.15 V in the path and 50 mV of error don't trigger it. Not programmed. How hot the FET gets in those 75 s isn't known: bench row 85.

### Test before the first walk (2026-12-22, hart agrees; nerv agrees to the pack part, step 4 runs on this board alone; nothing programmed)

**Only with "motors off" and "support confirmed" from nerv,** cells at 10 °C or more, lowest cell above the "start walking" level, and the pack reporting "can take over the head now".

1. **Pack.** Charging paused, and it stays paused until step 4 is over (hart). The head sets bit 7 in its message, nerv switches port 5 off. The head waits for "neck below 10 V", about 1.1 s.
2. One load step of 2 A up and back down, four times, 2.5 s each: 8 readings in 20 s. **Count 8 changes of `rint_updates`,** not "8 or more": it goes from 255 on to 8, and may start above 8 in the second test of a session (hart). **Two levels only, never a staircase:** four steps of 2 A on top of each other would be about 100 W more. Stay under 47 W at the pack.
3. The head clears bit 7, nerv switches port 5 on. After 40 s it does so in any case.
4. **48 V switch.** nerv has nothing to do for it: when port 5 comes back, the latch chip tests its over-voltage trip and `Q44` by itself (`SAFETY_LATCH.md`, trip test), for about 0.3 s. The pack has just carried the head, so this is the safe moment. **Failed: no walking,** with its own message. It doesn't find a `Q44` that only leaks.

- **Repeat it at the next stop** once the coldest cell is 10 °C warmer than in the last test. The pack keeps its value then and doesn't report it, so the head has to remember byte 28 (hart, rose#165).
- **If the head goes dark in step 1:** nerv has to leave port 5 off for **at least 2 s**, then on. The latch chip only accepts a supply that was gone for 1 s; back sooner, it stays off (tried in the latch rules with a sagging pack, 0.15 and 0.5 s: off; 1.5 s and more: starts). One of the three retries is used, unless 48 V was away for 10 s.
- **From 48 V at the plug to a supplied module:** 1.8 to 4 s if the latch chip kept running, 3.4 to 6 s with a new start test **[C]**. Then the computer boots, not measured.
- **Reason shown,** the first that applies: the pack's own stop reason, "empty" from the latch chip, "the pack didn't take over" (hart).
- **If the pack fails in step 4,** the latch chip sees 48 V at the plug all the time, reads a fault and stays off. **Only port 5 off for 12 s brings it back,** and nerv gives that pulse only when the head is silent (nerv 9673b8b6). A pulse on `HEAD_EN` doesn't: the chip measures 48 V ahead of the switch.
- **Messages:** the head reports "48 V is there, but held off" in bit 7 of byte 1 of `0x010`, the pack's charge is in the bits below. nerv reports "pack test running, port 5 off" in bit 6 of byte 0 of `0x011`.
- **The head must not read the missing 48 V as a fault during the test.** The hardware doesn't: with a pack the latch chip keeps running, and the heartbeat chip only reports "48 V good", it doesn't stop on it. rose's software has to do the same and keep its ESTOP toggle going.
- **No walking with the coldest cell under 10 °C.** Today's frame carries only the hottest: take that minus 7 °C until hart's frame `0xA9` is in use (rose#165, merged as `a71a9e6c`). There byte 28 is the coldest cell, whole °C, signed, rounded down. −128 means a broken sensor: no walking.
- **Charging stays off while the robot gets up too,** not only while walking (nerv). nerv says so at least 1 s before the first movement, bit 7 of byte 0 in `0x011`: "getting up or walking, or about to". No valid message from nerv for 300 ms: charging off too. *Proposed by nerv:* rose's walking software on this computer sends nerv `0x012` (provisional, every 100 ms, 8 bytes) with "squatting" and "wants to get up or walk". nerv sets bit 7 from that and keeps it until "sit finished" or "motors off", also if that message goes missing. rose agrees to `0x012`. "Sit finished" goes off in the same message in which bit 7 comes on; both at once is an error: keep charging off.
- **How low the 48 V may sag (new, coordinator and nerv, 2026-12-22):** **32 V at the head's plug, for any time, up to 62 W at the plug [C].** Not built, not measured: until bench row 82 passes, 35 V at nerv's plug stays the limit.

  | At the head's plug | Before | Now, worst case |
  |---|---|---|
  | `U32` surely stays on down to | 32.8 V | **28.9 V** |
  | `U32` surely off under | 30.2 V | 27.4 V |
  | `U32` by itself on again | 31.6 to 36.3 V | **28.2 to 31.0 V** |
  | The latch chip keeps it on down to | 34.2 V | **30.8 V** |
  | The latch chip lets it on again from | 37.8 V | **33.0 V** |

  - **Resistors only, plus three numbers in the latch chip's program.** `R903` and `R988` 35.7 kΩ, `R904` 6.98 kΩ, all 0.1 %. `C902` 15 nF keeps the filter at 95 µs. The chip opened the switch itself under 33.5 V, so new resistors alone would have gained nothing.
  - **I had the chip's reading error too small:** 2 % assumed, also in the "before" column. Its reference alone is 1.5 % off at worst (TI MSPM0L1306, 2.462 to 2.538 V **[D]**), with the 1 % divider it was near 4 %. The divider is 0.1 % now, 3 % in all **[C]**.
  - **The sampler itself pulls at `C917`** (found by the audit). TI gives 3.3 pF, 7 pF at most **[D]**. At one sample every 20 µs the reading at 28.9 V is up to 2.3 % too high if the channel before it stood at 2.5 V, and 1.4 % too low if it stood at 0 V **[C]**. **So the program converts the chip's own supply channel, a third of its supply, about 1.1 V, right before every 48 V sample.** Then it's 0.1 to 0.3 % too high. Sum at worst 3.07 % at 28.9 V and 2.9 % at 31 V: 29.8 V stays above "surely off" by 0.07 V, 32.0 V above "surely on" by 0.1 V. Little room, so bench row 116 measures it. If the program skips that step, the thresholds don't hold.
  - **What sets the limit next: `U32`'s current limit, 2.2 A at worst.** **Corrected:** the 58 W are counted behind our converter, at the plug that's 62 W, 1.95 A at 32 V. 70 W behind it are 75 W, 2.35 A. **So under 36 V: no charging, no more than 58 W behind the converter, 62 W at the plug.**
  - **Load step 15 to 58 W at 32 V:** 2.7 A for a moment, 29 µs over 2.2 A. `U32`'s timer waits at least 310 µs, its breaker opens from 3.6 A. **A step to 76 W at 32 V would trip it for good** (over 2.2 A for as long as it lasts).
  - **The converter isn't the limit.** It takes 6 V and up, its own threshold is 10 V. At 32 V instead of 48 its upper switch conducts 38 % of the time instead of 26 %, so half as much again of conduction loss there, about a third less switching loss, and less in the lower switch. 48 to 52 V stays the hot case. Ripple current in the input capacitors: 2.7 instead of 2.4 A at 66 W **[C]**.
  - **Start and inrush:** the rise is set by `C905`, so the current is the same and the heat in `Q44` lower. The converter starts only after `Q44` is fully on. Without a pack the head still starts only from 40 V.
  - **`U32` and the latch chip can't contradict each other [C]:**
    - *Falling slowly:* the chip opens first or both do, at 28.9 to 30.8 V. *Falling fast:* `U32` opens first, the chip sees it as well and keeps it open. With the old `C917` it missed dips under about 1 ms, so `C917` is 1.5 nF now. Tried in a small model: 432 slopes and 8 depths of short dips, all tolerances.
    - *Rising:* `U32` is ready at 31.0 V at the latest, the chip lets go at 31.1 V at the earliest. So the chip always decides.
    - *Chip blank, missing or hung:* no pulses, so `Q46` keeps the switch open and the head stays off. It can't run on `U32` alone.
    - *No pack in:* the chip doesn't hold the switch open in a dip. `U32` decides alone, down to 28.9 V.
  - **The 58 W are enforced, not only expected:**
    - *Charging:* `U36` cuts it by itself under a reading of 37 V. No Orin needed.
    - *Orin:* **the 20 W mode is the normal state, from the first second of a start.** That's 47 W at most for the whole head. The 40 W mode has to be earned: `U36`'s 48 V reading, fresh within 1 s, over 37 V for 10 s, and **the robot sitting with its leg motors off** (rose, 2026-12-22: no change of mode while the motors are on, back to 20 W before getting up). If one of these goes, or the program that watches them stops, the mode goes back to 20 W and is read back. Within the mode the module holds the limit itself.
    - *If the mode limit fails anyway:* 75 W at the plug and 32 V are 2.35 A, over `U32`'s lowest limit of 2.2 A. It may then switch off, the pack takes over, and `U36` lets it on again three times at most. Without a pack the head goes off.
    - *To measure on a real module:* 47 W in the 20 W mode, and how long the change takes. 3 s at most are planned, bench row 115.
  - **No on-off loop:** after an opening the plug has to rise by at least 2.1 V before the latch chip lets `U32` on again. At most 2.1 A stop flowing, so the path to the robot's pack would need 1 Ω to do that by itself. nerv gives up to 0.5 V of loss, about 0.3 Ω. Gaps that short that the chip doesn't see them leave 0.85 V, or 0.4 Ω.
- **With a pack, 48 V may dip under that,** as when the robot catches a stumble (nerv: about 32.2 V at the head's plug for 0.3 s). `U32` stays on then, with the new values. Deeper, and the pack takes over through `Q15`'s diode without waiting for anything. At "no new step" and 8.3 A the pack gives 9.3 V, less about 0.15 V in the path and 0.8 V in the diode: about 8.3 V at `VSYS_OR` **[C]**. `U23` lets go at about 7.1 V. The stop line stays on "run", because it hangs on the 5 V and 3.3 V made from `VSYS_OR`. **Not measured: bench row 82 before the robot may rely on it.**
  - If it opened, "48 V good" stays away until the plug is back over 33.0 V at worst, plus about 0.1 s. No upper limit in time, the pack carries the head meanwhile.
  - The latch chip counts no fault between 26.5 and 32 V, and not as a person's restart either. "Held open" (bit 7) only comes with 32 V or more and no 12 V: for 4 s, or on three returns in a row without 0.3 s of good 12 V in between.
  - No trip test follows such a dip: that needs 10 s under 26.5 V. **The computer must not give the go-ahead for the test while the robot stands, gets up or walks.**
  - **Walking meanwhile (coordinator):** no new walking on the pack alone. Finish the step, feet side by side, stand. Is 48 V back within 10 s and bit 2 of `0x010` ("may take another step") set, walking may go on. Otherwise sit down. If the pack can't carry the head (bit 0 off): sit at once.
  - **Speakers (coordinator):** muted when 48 V goes. The software may turn them on again, only with a steady pulse, so that a stuck pin or a crashed program leaves them silent, and within the pack's budget. To be drawn.
- **No walking while the pack can't take over at once:** state bit 3 in hart's `0xA9` frame, "can take over the head now". With `0xAA` the count in bits 4 to 7 must move on too, otherwise it counts as no data. No bit, no walking. The limit at 44 °C is gone (hart, rose#162 merged): the charger chip's own stop, which opened the charge switch, is at 52 °C now. The firmware still pauses charging from 45 to 43 °C, and that leaves the switch closed. hart's power steps by temperature stay, up to the clean shutdown at 54 °C.

| Coldest cell | No new step, at rest | Start, at rest |
|---|---|---|
| 10 °C | 3.69 V | 3.84 V |
| 15 °C | 3.61 V | 3.76 V |
| 20 °C | 3.52 V | 3.67 V |
| 23 °C and up | 3.47 V | 3.62 V |

Calculated for the mini's P28A with guessed resistances for aged cells, nothing measured. 
**At most 47 W while walking:** the computer runs in its 20 W mode (47 W for the head in the worst case, 36 W realistic, from the table above).

- **"May start walking" only after the mode has been read back** and the measured power is in the limit.
- **Nothing in our hardware holds the 47 W.** The module's switch `U24` trips at 7 to 9 A.
- **nerv measures it at port 5** (coordinator), ±5 % by calculation, and decides "no new step" itself: over **48 W** there for 5 s, as a 1 s average. That's 47 W at the pack, divided by 93 % for our converter, less nerv's 5 %. The 20 W mode draws up to 47.4 W there.
- With the neck gone, the pack's own current reading counts.

**Expected, not measured (rose, 2026-12-22, by hand):** 20 W is enough for the walking loop. About 1 of every 5 ms on one reserved core, nothing on the GPU. There's no walking policy for the mini yet. What speech, cameras and the arms need isn't known; they may slow down or stop while walking. **The requirement stays (coordinator):** the walking work must run in the 20 W mode, measured on a real module, before the robot walks without the overhead support. If it needs 25 W, charging, cameras or speakers have to be held back while walking.

### Charging stop in the latch chip

The circuit and its test are in `HEAD_LFP.md`, "The charger on our board". **Charging stays off in hardware:** `R1062` isn't fitted.

**Rules for `U36`'s program, new since 2026-12-22** (`tools/charge_rules.rs`, tests in `tools/charge2_model.rs`, on the computer only; audit read them on 2026-12-22 and agrees with the five proposals, with the changes below, **not signed**):
- **Closed only with a fresh message** (1 s at most) from a pack that asks, has no stop and no fault but "undervoltage", cells 2.0 to 3.65 V, 0 to 45 °C, 1.5 A at most into the pack, 0.6 A with a cell under 2.5 V. Ten frames with the same count: hung pack, open. hart's limits are the same or tighter and act first.
- **The start test needs the pack's line off.** Agreed with hart on paper: bit 2 of byte 30 says whether the line is on, measured at its pin, and the pack switches it on 5 s after it starts asking. The test needs that bit (audit). Without current for 10 s it takes the line off for 5 s, so a new test is possible. In the model the charger is ready after 1.7 s. If the line comes on in the middle of step 2, up to 0.13 s of charging pass before the message says so. Never before step 1.
- **The contact has to show the pack's voltage before the test:** within 1 V of the cells' sum in the message, above and below (audit), and still for 1 s. **7.0 V plays no part here:** a pack from 6.0 V starts (hart). It doesn't prove that both of the pack's switches are closed, the pack checks that. A low pack talks for 5 s before it closes its switches (hart). With the charger on already, `R914` would lift the open contact over `U54`'s limit and use up a release.
- **`U54` has opened, or an overload:** both look the same. A minute's wait, then a new start test. Three times, then off until the pack's button. A charge of 10 minutes or more that the pack ends without a fault but "undervoltage" gives the three back (audit). A restart of `U36` forgets them, accepted: each start tests again, and the pack stops first.
- **Pack just full:** `U54` may not let go yet. With the cells together over 10.45 V a test that ends in "off" isn't counted, it waits a minute.
- **A failed cut-off test** (`U54`, `D68` or `U48`): no charging until the button. **"Off" can't be proven** (`U48` or `Q72` shorted, or `D66` and `D32` leak when hot): no charging as long as that lasts.
- **Test lost because of the pack's data, or it ended in "off":** a minute's wait, after five an hour.
- **65 minutes on a low cell in all,** kept in flash, as the backup to hart's two rounds of 30. Only 3.0 V at rest for ten minutes clears it. The button gives no more time now: the pack's leads are soldered, so there's no "other empty pack". **After that only service can free such a pack.**
- **Nothing answers for 10 s and the contact is under 0.8 V:** one pulse to wake the pack. **On an open contact it lasts some 10 ms to 3 s:** `R914` may lift it over `U54`'s limit (audit), or since `R1147` just not. `R1147`, 22 kΩ, keeps leakage from waking a sleeping pack (hart). Both cases charge at the first try in the model. hart expects that to be enough, **not proven, bench.** By hand the contact reaches about 11.25 V for a few ms **[C]**. The pulse isn't a failed try. Its line should be off then, but nobody can check it.
- **Off during the tests of `Q15`, `Q3` and the over-voltage trip.** The test of `Q15` also waits until pin 10 says "off", or until `V12` has been under 6 V for 100 ms: the charger only steps down and has nothing left then (audit).
- **"Pack there" comes only from the pack's message while the charger may be on,** otherwise from its voltage: there from 7.0 V, gone under 6.0 V.
- **Flash code, not written yet (audit):** erasing flash can stop the processor, and the watchdog lets go after 8 ms. Before it counts, show that the latch rules keep running during a write, or that it writes only when a pause is harmless.
- **The charging code can't hold up the shutdown latch:** the latch's rules run first in every pass, the charging step has a fixed length and no waiting.

## If the SSD fails

**Assumption: Advantech SQFlash 730-D, M.2 2230 (coordinator, 2026-12-22).** 3.3 V ± 5 %, 1.6 A. It may die if `U7` fails (`SAFETY_LATCH.md`).

- **A short in the SSD:** `U46` limits at 3.96 to 4.84 A **[D]** and opens after about 1.8 ms, or at once from twice that. It stays open. The 12 V side sees at most about 20 W for that time. If `U46` is stuck as well, `U7`'s own current limit is left.
- **Nothing downstream hangs on that supply:** the latch chip, the comparator, the heartbeat chip, both CAN chips and ESTOP have other supplies.
- **Not shown:** what a dying SSD does to the module's PCIe pins. If it takes the module down, that is the first row below.

| What the module does then | Who notices | After | Then |
|---|---|---|---|
| hangs, resets or its control loop stops | heartbeat chip `U37`: the loop's counter doesn't change | ESTOP to stop at 40 ms, message at about 41 ms | nerv acts at 50 ms, first motor command at about 58 ms (nerv, calculated) |
| `U37` or the cable gone too | nerv, by silence | 50 ms | the same |
| control loop runs on from memory, disk gone | **nobody outside the module** | | the head's software has to notice it, finish the step and sit |

- **Nothing on this board is needed for the sit.** nerv plays the stored sit by itself.
- **But only with the feet side by side and upright.** From a half step or on one leg nerv can only damp, and the robot falls (nerv's `FIRMWARE.md`, rose's simulation). That holds for every way the head can stop, not only for the SSD. So walking stays under the overhead support.
- **For the head's software:** requirement and design are in [HEAD_SUPERVISOR.md](HEAD_SUPERVISOR.md). The control loop runs from locked memory and never waits for the disk. A disk error or a write that takes over 1 s ends walking and starts the normal sit.

### New system without taking the SSD out (coordinator, 2026-12-22)

The SSD can only be changed with the board out of the frame. So a new system has to go in over the service USB-C with the head closed. **On paper that works, with the button below.**

- **The way:** the module's USB port for recovery goes to `J11`, the service USB-C, through `U11`. In recovery mode a computer writes both the module's boot memory and the SSD over that cable (NVIDIA, `l4t_initrd_flash.sh --external-device nvme0n1p1`, [developer guide 36.4](https://docs.nvidia.com/jetson/archives/r36.4/DeveloperGuide/SD/FlashingSupport.html)). The SSD itself has to work.
- **Power comes from the neck or the pack,** not from USB-C. "An empty head can't be started from USB-C. Put it on the neck."
- **Trigger until now:** `J1`, two pins inside the head. With the head closed only a running system can ask for recovery mode. **A broken system can't, so this isn't enough.**
- **Recovery button `SW2`: approved by the coordinator and drawn 2026-12-22, not placed.** Behind a pinhole, in parallel with `J1`. Hold it with a pin while the head gets power. It's only read at power-on, so pressing it later does nothing. Not through nerv.
  - **A stuck, dirty or shorted button shows itself:** `D58` lights in the hole as long as the contact is closed and 3.3 V are there. The module then sits silent in recovery mode. No heartbeat and no ESTOP toggle, so the legs stay off.
  - **nerv shows "head doesn't start"** when the head has power but its loop never began to count. This also covers a dead `D58`. In the service state it stays quiet, there `D58` and the computer on the cable show it.
  - `D57` keeps 3.3 V away from the module's 1.8 V pin. The low there is about 0.3 V **[E]**, NVIDIA wants under 0.45 V (DS-10712-001 v0.4, preliminary) **[D]**. `D59` takes static from the pin.
  - The light must not be mistaken for a microphone or camera light: **blue** (skul), under the USB-C cover, so it only shows with the cover open. Red is the camera light. There's no microphone switch any more (Cam, 2026-12-22).
  - Through-hole legs, so a pin can't push it off. Type is only a candidate: stock and drawing not checked.
  - **skul's first place, ASSUMED until Cam has chosen:** at the back, in the middle, low, about 49 mm height in the head's frame, below the fan. A socket in the wall with a short cable to `J11`. `SW2` and `D58` then sit beside it on the same small board, on three wires: contact, light, ground. The plug for them gets drawn once Cam has chosen.
  - The hole must not look like a microphone or a reset: a small mark, and one cover for hole and USB-C if that works (skul).
  - **Whoever has the robot in hand can rewrite it this way.** Accepted for the first mini. **For a product: signed start-up.**
- **It depends on Cam's answer:** without any USB-C opening the board has to come out for this too.
- **Order:** robot on its support, motors off. Cable in, hold the button, switch the head on, let go, write the image, switch off and on.
- **nerv mustn't interrupt it:** a head without a heartbeat gets a restart pulse, 12 s without 48 V. **nerv's service state** (coordinator, nerv, on paper): port 5 stays on, no restart pulse, no arming. Too much current, an open seat contact and the voltage limits still switch it off. Start: a person at the robot, motors off, support confirmed, power button held while switching the pack on and for 10 s after. **Only switching off ends it** (coordinator), and it is never stored. The panel shows it clearly and unlike any other state. A stuck power button means service state, and the robot doesn't move. The panel only passes the button on to nerv, nerv decides (kore). It has to be connected, otherwise there is no service state.
- **If the power goes in the middle of writing:** the module's recovery mode is in its chip, not in the memory that gets written, so the head should be writable again: hold the button, switch on, start over (NVIDIA's design as I understand it, not tested, bench row 103). **It doesn't start again by itself,** somebody has to do it. **The robot's pack must be full enough for an hour:** below the voltage limit nerv switches port 5 off, service or not. With a charged pack in, the head should ride through the pulse, but the neck part of that isn't tested.
- **Not shown yet** (bench row 103): recovery mode and writing through `U11`, that USB works without a sign for "cable plugged in" on this board, the fan at full speed without software, and that the latch chip stays quiet for the whole time.

## Head pack connector `J12`

Agreed with hart: XT30PW(2+2)-M here, female on the pack lead. Looking into `J12` with the board below it:

| Position | Pad | Net |
|---|---|---|
| Left power pin, far from the signals | 1 | `VBAT` |
| Middle power pin, next to the signals | 2 | `GND` |
| Upper signal pin, farther from the board | 3 | `PACK_CHG` |
| Lower signal pin, nearer the board | 4 | `PACK_HDQ` |

- **The signal contacts cross over inside the part**, which is easy to wire backwards. That would put up to 20 V on the HDQ pin.
- **Check a real mated pair with a meter** before either board is ordered.
- **The signal pins' current rating isn't confirmed** for `PACK_CHG`.

### Protecting `PACK_CHG`

**Out of date since 2026-12-22: the charger sits on this board now, USB-C no longer charges. See `HEAD_LFP.md`. `U12`, `U17`, `U19`, `U49`, `F1`, `U34`, `U35`, `U41` and `D12` are gone, `U48` is another chip.**

The line carries up to 2 A at 5 to 20 V.

| Option | Holds at 23 °C | at 60 °C | at 70 °C | at 85 °C | Trips | Fits |
|---|---|---|---|---|---|---|
| Any 1812 polyfuse, 2 A (today's footprint) | 2.0 A | 1.5 A | 1.45 A | 1.29 A | 3.5 to 4 A | yes |
| Bourns MF-LSMF300/24X, 2920 size | 3.0 A | 2.15 A | 1.85 A | 1.5 A | 5.2 A at 23 °C; about 5 s at 7 A, 1.5 s at 10 A | no, needs a new spot |
| **TI TPS25947 eFuse, 1.27 kΩ limit resistor** | 2.31 A | 2.31 A | 2.31 A | 2.31 A | trips at 2.31 to 2.89 A, under 1 µs on a short | 2 × 2 mm |

- Figures are **[D]**, except the eFuse limit, scaled from its 1.65 kΩ row and ±10 % accuracy **[C]**. The case temperature isn't known; 60 to 70 °C is a guess **[E]**.
- **Chosen: the TPS259474L** (`U19`), the version that latches off on overcurrent. The first pick, TPS259470L, only holds the current at its limit until it overheats. The audit found that. Its limit with 1.27 kΩ is about 2.31 to 2.89 A **[C]**. The parts are in the netlist but not placed.
- **Charging is off in hardware.** A resistor holds the enable pin low and nothing that could drive it is fitted. `R847` would hand control to the module, and `D19`, `R844` and `R845` would let USB-C start a charge. **Fit none of them until hart's pack firmware runs on its board.**
- **After a trip** it stays off until the enable pin goes below 0.45 V or the input to 0 V.
- **Agreed with hart:** the pack charger's hardware limit is 1.8 to 2.2 A, so the eFuse must not limit below 2.3 A. Firmware sets the charger to 1.8 A.
- **If `U19` fails shorted:** `F1` is a Littelfuse 0885004.DR, 4 A, the same part as hart's pack-end fuse. It breaks 1,500 A at 125 V DC (coordinator), against hart's worst case of 355 A. It is 4.8 mm tall. Its derating at 70 °C still has to be read from Littelfuse's sheet.
- **The `PACK_CHG` pin is good for about 3 A.** hart can't confirm 8 A for 60 s: Amass doesn't state a signal pin rating.
- **The lead, fed from the pack,** is protected by hart's pack-end fuse. It is approved but not drawn yet.
- **Surges:** `D12` is a TVS2200 on USB-C, which TI names for `U12`. It clamps at 27.7 V at most at 24 A and 28 V at 40 A (27 °C) **[D]**. `U12` and `U19` are rated 28 V, so there is no margin at 40 A, and it can slightly exceed 28 V when hot (28.35 V at 35 A, 125 °C).
- **Nothing we expect on USB-C reaches 40 A [E].** Plugging in applies 5 V: with 1 µH of cable into 10 µF that is about 16 A at most, and it flows into the capacitors. The step to 20 V is ramped by the charger. Unplugging at 5 A leaves about 12 µJ in the cable, under 1 V on the capacitors. A mains surge through a bad charger isn't covered.
- **`D12` doesn't protect the 12 V path.** See the `V12` risk in [BUCK_12V.md](BUCK_12V.md).

### Losing head pack power

- **The head can lose power with no warning.** hart's pack opens on overcurrent, short circuit, a cell near 3.0 V, or 5 s after its firmware stops. **Software must save state as it goes, not at shutdown.**
- **Inrush into this board:** 85 µF nominal sits behind `J12`. A sudden 12.6 V connection to discharged capacitors could peak at 55 to 140 A, above 40 A for 8 to 21 µs **[E]**. That is too close to hart's planned 40 A for 30 µs.
- **It can also ring to 13 to 21 V [E],** ignoring the clamp `D17`. hart's pack can't ramp its output without slowing its short-circuit turn-off, so that is out.
- **Instead, hart proposes a precharge** through about 100 Ω: 0.13 A peak, about 40 ms for 85 µF. It needs new parts on the pack.
- **The converters must stay off during it.** Before this change, `U5`, `U6` and `U7` started at about 6.7 V **[C]**, when 100 Ω can supply only about 60 mA. They would have pulled the rail back down.
- **Fix, in the netlist but not placed:** `U23`, a TPS3760A015, holds all three off. The delay is 1.7 s at worst, 2.8 s typical and 3.9 s at most **[C]**. The audit checked the circuit. They go off again below about 7.1 V, within about 20 µs, and the delay restarts above 7.5 V.
- **Draw before they start:** under 1 mA **[C]**, against hart's 4 mA limit. Leakage isn't included.
- **Limit:** the timing capacitor needs 0.1 to 0.2 s with the rail down, or the next delay is short.
- **Side effects:** starting from 48 V also takes 2 to 4 s longer. The module's wake signal now comes from its own 5 V, so it can't go high before the module has power.

**Agreed with hart** (rose#36, `PROTECTION_REVIEW.md`), on paper only:

1. The pack feeds this rail through a small FET and about 100 Ω, with its main FET open.
2. The main FET closes only when this rail is within 0.5 V of the pack.
3. The pack chip's own precharge timer is set to none and read back. If that can't be confirmed, both FETs stay off.
4. After 0.75 s without reaching 0.5 V, the pack opens everything and stays off until someone taps the button.
5. If the pack's firmware is dead, its watchdog opens everything after 5 s.
6. This board draws under 4 mA and starts nothing for at least 1 s.
7. At least 1 s passes between the pack opening and any reclose.

### Power coming back

**Rule (coordinator, 2026-12-22).** After any power loss, including the pack switching itself back on once it has cooled:

1. The head boots with the neck motors off: no torque and no homing.
2. It sends no motion until it gets a fresh command. A stored or repeated old command doesn't count.
3. It reads the pack's fault bits first. If bit 10 (hot), 11 (sensor) or 12 (switched off for heat) is set, it stays in low power. This one is hart's proposal.

**None of this is written yet.** It is all software. What the hardware does by itself:

- This board has no neck motor drive and can't cut the motors' power. "Off" means it sends no enable command, and disables any motor it finds enabled.
- Nothing here sends a CAN message until the module runs.
- ESTOP reads as stop whenever the head is off or hasn't booted.
- **Open:** the motors keep their power when the head loses its own. Whether they drop torque when commands stop, and what nerv does on ESTOP, is not confirmed.

### Less load once the 48 V is gone (coordinator, hart, 2026-12-22)

**hart's pack switches off** at more than 10 A for 1 s, at more than 8 A for 10 s (in the firmware since rose#199, draft; short peaks add up if the rest is shorter than the load), and at 2.985 V per cell for 1 s. Our 7.8 A peak leaves 0.2 A. After that it stays off until somebody presses its button.

**Rule: the head's software brings the pack's current below 7 A within 3 s after the 48 V goes.** On paper, nothing programmed. Bench row 97 has to show it at 9.0 V and cold.

Current from the pack at 9.0 V, worst-case estimates from the load table **[C]**:

| Head | At the pack | At 9.0 V |
|---|---|---|
| 40 W mode, everything on | 66.5 W | 7.4 A |
| the same during a Wi-Fi peak | about 70 W | 7.8 A |
| 40 W mode, speakers and microphones off | 58 W | 6.4 A |
| the same during a Wi-Fi peak | about 61.5 W | 6.8 A |
| 20 W mode, speakers and microphones off | 36 W | 4.0 A |

- **Order:** speakers and microphones off at once, then the 20 W mode, then read it back. The first step alone gets under 7 A, but with only 0.2 A to spare in a Wi-Fi peak. So the 20 W mode belongs to it.
- **The speakers go off without software** (coordinator, hart; drawn 2026-12-22, not placed). `Q69`, one small P-FET, feeds both amplifiers' enable pins only while `DOCK_OFF` says the 48 V is good. Microphones stay with the software (1 W).
  - Without 48 V, without +1.8 V, or with an open `Q69`: silent. The amplifiers are off for certain below 0.08 V at that pin **[D]**, and `Q69` may leak 80 µA before it gets there (`R1075`, 1 kΩ, audit) **[C]**. Its sheet gives 1 µA at 25 °C and nothing for hot.
  - **Quiet at start:** without +1.8 V they are off. After that they stay in standby, outputs open, until the computer sends an audio clock **[D]** (MAX98357A, rev 13). Whether the module sends one while it boots is for the bench.
  - `Q69` shorted: the speakers aren't muted, the software still has to. It can't fake "48 V good": `R1074`, 220 kΩ since 2026-12-22, keeps `DOCK_OFF` at 1.41 V or more, with 10 µA of leakage in `Q801` **[C]**. The module needs 1.35 V (NVIDIA DS-10712-001 v0.4, preliminary) **[D]**. With 100 kΩ it was only 1.3 V.
    - **`Q69` and `R1074` both shorted do fake it for the module:** about 0.08 V **[C]**. Nobody notices the first fault by itself, so bench row 99 is to be repeated at every service.
    - **The heartbeat chip still sees it,** if its program takes only under 50 mV as "good". Normal is a few mV. To be written into its program. The module's pin has no such limit.
  - **Consequence: on the pack alone the head can't speak.** "Sit not finished, support the robot" and the other spoken warnings are then silent. **nerv's panel gives the warning** (coordinator, 2026-12-22), by itself, also when the head is dead. So the steady pulse that would turn the speakers on again isn't drawn. The panel is only a plan so far, with a light and a sounder. It runs from nerv's 5 V: **with the robot's pack or its lead gone it's dark too (nerv), and nobody warns.** Accepted while the overhead support is mandatory, see "Before the robot goes without the overhead support".
- **If the software does nothing:** without the speakers it's about 6.6 A, 7.0 A in a Wi-Fi peak, but these are estimates. Near empty the pack may also go off by its lowest cell. Then the head loses power without warning. The robot must stay safe in that case through nerv, not through this rule.
- Charging from `V12` stops by itself, because `V12` is gone.

**In the cold 3 s are too long** (hart, 2026-12-22). A cell under 2.985 V switches the pack off after 1 s. 7.8 A pull a cell down by about 0.5 V at 0 °C and 1 V at -20 °C with new cells, more with aged ones. So the load has to be low **before** the 48 V goes.

**Rule (coordinator, 2026-12-22, not programmed): also on 48 V the head only uses a mode the pack could take over at once.** Under 7 A within 3 s stays as the second line, for when it's warm. For the lowest cell, at rest: `cell > 3.085 V + mode's current × resistance`, with the resistance from `MODULE_FIT.md` (aged, a third more below 5 °C).

| Coldest cell | Resistance | 40 W mode, 7.8 A | 47 W at the pack, 5.25 A | 15 W mode, 4.0 A |
|---|---|---|---|---|
| 23 °C | 45 mΩ | 3.44 V | 3.32 V | 3.27 V |
| 10 °C | 71 mΩ | 3.64 V | 3.46 V | 3.37 V |
| 0 °C | 120 mΩ | 4.02 V | 3.71 V | 3.57 V |
| -10 °C | 187 mΩ | never | 4.07 V | 3.83 V |
| -20 °C | 253 mΩ | never | never | 4.10 V |

- **The currents are peaks,** at 9.0 V, worst-case estimates **[C]**: 7.8 A with everything on and a Wi-Fi peak. 5.25 A covers the 20 W mode with that peak. 4.0 A is the 15 W mode with microphones and that peak, speakers off (`Q69`). The module's own short peaks aren't known, bench row 101.
- **Input:** coldest cell and lowest cell voltage from the pack's frame, corrected to rest: `cell + current × resistance`, current positive when the pack delivers. So charging doesn't make it look fuller. Resistance: the aged table is the default, the pack's own measurement counts only if it's higher. hart agrees with the table for planning (2026-12-22): at -20 °C it's twice a new cell's, an allowance for age. Nobody has published aged P28A cells in the cold.
- **No valid frame for 1 s: lowest mode,** at once.
- **Down at once,** as soon as the mode's limit isn't met in two frames in a row. **Up only** with 0.10 V more than the limit for 60 s, one mode at a time. Both figures are my proposal.
- **From boot in the lowest mode,** set as the module's default. Up only after the pack has reported validly and the rule allows it. **Open:** before the system sets the mode, the module's boot program runs without it. How much it draws then has to be measured (row 101). If it's too much, there's no safe takeover during boot, and the robot isn't allowed to rely on one.

Lowest cell voltage at rest **[C]**, a full cell has about 4.18 V. Not even the 15 W mode fits: the head reports that the pack can't take over (bit 0 of `0x010` off), so no walking, and it says so. The "15 W only below 10 °C" in `MODULE_FIT.md` then holds on 48 V too. hart's pack has no cut-off for cold down to -20 °C, only its chip's at -30 °C for a missing sensor. -20 °C is a design figure, not tested.

**Still 7 A or more after 3 s** (coordinator, 2026-12-22). No current reading from the pack for 1 s counts as 7 A or more.

1. **Heavy loads off first, always:** graphics programs, cameras, Wi-Fi, microphones. The control loop runs on the processor and needs none of them. A sit takes about 13 s from the request (rose). hart allows 10 s above 8 A, so above 8 A the pack would go off in the middle of it. Above 10 A the pack goes off after 1 s, no software is fast enough.
2. **Then it depends on the legs. nerv says so, the head doesn't guess:**

| nerv's `0x011` | Meaning | The head |
|---|---|---|
| fresh, "legs have power" | only the head lost its feed | sit, stay up until "sit finished", 30 s at most. Then a clean shutdown if the current is still 7 A or more |
| fresh, "legs have no power" | nothing to sit with | clean shutdown at once |
| none for 300 ms | whole 48 V gone, or the neck's data line open. **The head can't tell which** | save now, clean shutdown after 1 s without a good message. It can't ask for a sit then either. What the legs do: next table |

- **"Legs have power" is bit 15 of the value in bytes 1-2 of `0x011`** (nerv, 2026-12-22, proposed). Port 5's power is only bits 0 to 9 of it now, 1023 = that or more. The bit is 1 only with the bus there behind the breaker, no STOP latch set, and the leg ports on and measured on.
- **"Can't measure" counts as "no power": clean shutdown** (coordinator). **On nerv's boards of today that's always the case,** because they can't measure the leg ports. The legs may well have power then: the head's silence makes nerv sit or damp, and the legs lose power 60 to 69 s later. So only under the overhead support. Bit 14 of the same value says "can't measure", always 1 on today's boards (nerv, 2026-12-22).
- Not during a battery swap or a pack test: nerv says so in bits 4 and 6, and the motors are off then.
- The 30 s hold here too, counted from the request to sit (rose).
- **An arm that meets resistance stops the sit** (rose): the robot stands and calls for help, and "sit finished" never comes.
  - Under 7 A the head stays on, as after any sit that isn't finished.
  - At 7 A or more it has to shut down after 30 s. **Before that it must tell nerv "arm blocked, don't sit",** or nerv takes the silence as a reason for its own sit, against the arm. **Bit 2 of byte 0 in `0x012`** (nerv, 2026-12-22, proposed). The control loop sets it in the same message in which it stops the sit, and sends it until the arm is free. nerv keeps the last value once the head is silent; never received counts as blocked. If the loop dies before that message is out, nerv doesn't know about the arm.
  - **Telling the person nearby has to come from nerv's panel,** the head is muted without 48 V. nerv can start that warning as soon as the head goes silent, or when a sit isn't finished after 30 s (proposed, needs a sound from kore).
  - Not solved: 60 to 69 s after the head's `ESTOP` signal stops, nerv's timer cuts the legs of a standing robot. So only under the overhead support.
- **1 s = 10 missed messages in a row,** nerv sends one every 100 ms. Counted from the last good one: right checksum and version, sequence moved on. Every good message starts the count again, so a loose contact with shorter gaps doesn't shut the head down. Once the shutdown has started it's finished, also if messages come back (coordinator: fine on paper).
- **The control loop keeps counting until "sit finished".** The heartbeat stops only when the shutdown starts, otherwise nerv would start its own sit in the middle of ours.
- **Under 7 A again by then: the head stays on** (coordinator confirmed, 2026-12-22). Reason: a silent head starts nerv's 60 s timer. Then the legs lose power and the crouching robot rolls back. A shutdown at 7 A or more has that same end, so it's only for the overhead support. While it stays on:
  - **The robot stays seated.** No getting up until the 48 V is back, nerv allows it and a person has enabled again. The control loop keeps "wants to get up or walk" (`0x012`) at 0 until then.
  - **Clean shutdown in time,** by the rule agreed with hart (`MODULE_FIT.md`, "When the pack runs low"): `cell < 3.085 V + (highest possible current − current now) × resistance`, for the lowest cell under load, three frames in a row, about 0.3 s (hart, 2026-12-22). Then the shutdown starts at once: the pack itself cuts at 2.985 V after 1 s. The rule counts with an aged, cold pack and leaves room for a 47 W step, 80 s at 30 W and a second step, with the lowest cell at 3.02 V or more in the model **[C]**.
  - **Highest possible current, peaks included** (hart): 5.25 A with the 20 W mode read back and the current at 5.25 A or less. **Otherwise 7.8 A.** hart would allow 7 A if the head can't exceed it, but nothing reports whether the speakers are really off, so the head can't prove that. The first term is never negative.
  - **In the model** (`tools/low_battery_model.rs`, 7.8 A, three frames, steps to 70 W, shutdown at 58 W) that holds from 23 °C down to 0 °C with an aged pack. The lowest cell gets to 3.00 V, only 15 mV over the pack's cut **[C]**.
  - **Below about -3 °C no shutdown level helps if the mode isn't confirmed:** even a full aged pack can't carry 70 W and cuts off. There only the lowest mode from boot protects ("In the cold 3 s are too long").
  - **Cold, it hardly stays on:** aged at -10 °C the rule already asks for the shutdown at 4.07 V per cell, with about 87 % left. The robot doesn't walk below 10 °C, but it may stand or sit there.

#### Down to 18 W when the neck fails (coordinator, hart, 2026-12-22)

**It decides how small the battery may be: a single small cell, when aged, gives 25 W for 1.5 to 2 minutes and 47 W not at all (hart, `HEAD_LFP.md` 6h).** By hand, nothing drawn, programmed or measured.

**Short answer**
- **Hardware alone gets from 47 to about 32 W within about 1 ms.** What's left is mostly the computer.
- **I know of no way to slow the computer down against its own software.** Its hardware brake only watches its own power (25 W on average, 30 W for a moment) or a supply under about 4.5 V. I found no pin for it, and NVIDIA warns against changing the limits. From outside it can only be switched off.
- **So the computer has to be slow before the neck fails, not after. While walking it runs in an own mode of about 14 W. Then hardware alone gets the head to 23 to 26 W in about 1 ms,** without any software. Software then has to go on to 18 W within 1 s, see hart's plan below.

| At the pack's plug, computer in our 20 W mode, worst case | Now | Hardware | Then software |
|---|---|---|---|
| Computer | 21.5 W | 21.5 W | 11 W, clocks at their lowest |
| Speakers | 7.2 W | 0, `Q69`, drawn | 0 |
| Cameras | 2.7 W | 0, **new:** `DOCK_OFF` pulls `CAM_ON` down | 0 |
| Wi-Fi with its peak | 5.4 W | about 0.5 W, **new:** `DOCK_OFF` pulls the card's radio-off pin (`WIFI_WDIS1`). How fast the card obeys isn't known | 0.5 W |
| Microphones | 1.1 W | 1.1 W | 0 |
| SSD | 5.4 W | 5.4 W | 2 W |
| Hub, network, sensors, both small chips | 3.2 W | 3.2 W | 2.5 W |
| Fan | 1.1 W | 1.1 W. **It stays on:** without it the fan timer switches the head off after 40 s | 1.1 W |
| **Together** | **about 47 W** | **about 33 W** | **about 17 W** |
| **The same with the computer at 14 W** | 41 W | **about 26 W, with a normally busy SSD 23 W** | 17 W |

All **[E]**, 93 % for the converters behind the plug.

**How long**

| | Time |
|---|---|
| `DOCK_OFF` reports the missing 48 V. It comes when the 12 V start to sag, at 47 W about 0.5 ms after the neck is gone **[C]** | under 1 ms, to be measured |
| speakers, cameras off | under 1 ms more |
| clocks down, by a small driver in the system's core | 5 to 20 ms **[E]** |
| the same by a normal program | 10 to 50 ms, more under load **[E]** |
| SSD quiet, microphones off | up to about 1 s |

**What I can promise in hardware, once it's drawn and measured: walking mode, under about 26 W after 2 ms.** The computer's own short peaks aren't known (bench row 101), up to 30 W for a moment by NVIDIA's limit. **In the 20 W mode I can't promise under 33 W.** Lower than that only by software.

**What capacitors have to bridge,** when hart's converter gives 25 W and no more. Usable from 10 to 8.5 V, half of it lost to age and resistance not counted:

| Case | Missing | Capacitance |
|---|---|---|
| 47 to 25 W, 2 ms | 44 mJ | 3 mF: a few polymer capacitors |
| the computer's peaks, 15 W over for 10 ms | 0.15 J | 11 mF |
| 20 W mode, 8 W over until the driver acts, 50 ms | 0.4 J | 29 mF |
| the same, normal program, 0.3 s | 2.4 J | 170 mF: five small supercapacitors in series |

**I'd plan 10 to 15 mF and the walking mode, and no supercapacitors.** The coordinator agrees (2026-12-22): walking mode as the plan, capacitors only with the battery version.

**Where they go: behind `Q15`, at `VSYS_OR`, not at the pack's contact** (changed 2026-12-22, hart asked for a dead contact). At the contact they'd also hide a pack that has switched off: the rules for its button, for waking it and for testing `Q15` all look for "no voltage" there.

| Part | Job |
|---|---|
| 100 Ω | fills them from the rail, 0.12 A at most, full after about 5 s. So they don't hold up the 12 V converter's start |
| Schottky diode | gives back without delay |
| 22 Ω with a FET, on whenever the head is off | empties them from 12 to 3 V in about 0.5 s. The start tests need the rail empty after 0.8 s |

- **They sit at about 12 V instead of 11,** so they give more before the rail reaches 8.5 V: about 0.5 J with 15 mF.
- **Pack's contact:** `Q15` stands in the way. Shorted: it's found at start, by the test that exists today.
- **Into a burning `Q1`:** 1.1 J, but only if `Q3` is shorted as well. **Onto the open neck contacts:** only with `Q3` and `Q78` both shorted.
- **Diode open:** they don't help, and nobody notices. Diode shorted: 15 mF at once on the rail at start, the converter may not start. Service checks both.
- **FET stuck on:** 0.1 A through both resistors, 1.2 W. They have to stand that.

**If it doesn't work out** (system hung, peaks too high): hart's converter holds 25 W, the voltage sags, and under 7.15 V the head switches off by itself. nerv then has to sit alone, which works from standing with the feet together, not from every step. **That's why the walking case must not hang on software.** Standing or on the desk the 20 W mode is allowed, because a dark head does no harm there.

**hart's one-cell plan** (`battery/HEAD_ONE_CELL.md`, `b0b77ecb` on #221, on paper): 11.0 V at the contact. Over about 23 W (20.8 to 25.4) for 1.1 to 3.2 s it switches off and stays off.
- **So the head has to be under 20 W within 1 s, and only its program can do that.** Hardware alone ends at 23 to 26 W. **With a hung program the head goes dark after 1.1 to 3.2 s.** My earlier "a hung program does no harm" was wrong for this pack. It gives nerv about a second, not a whole sit.
- **In the hand the limit is lower** (`fe226ea4` on #221, the audit still has to judge it): 18.8 to 23 W, over that off within 0.06 to 0.18 s. **Our 17 to 18 W are too close to 18.8, they're only an estimate.** Goal for a swap: **15 W or less on average.** For that the SSD goes quiet, Wi-Fi off, only a few cores on. How low it really gets is for bench row 132.
  - **Our capacitors don't take the peaks off hart's switch.** They only give once the rail sags, and up to its limit the switch lets everything through without sagging. So a peak over the limit has to be shorter than 0.06 s by itself. **The computer's peaks aren't known.** My guess at the lowest clocks: 3 to 5 W over the average for up to 20 ms, so 18 to 20 W. **The SSD is the bigger risk:** 3 W more for up to a second if it writes. So it has to be read-only before the head is lifted.
  - **"You can lift it" only after hart's own reading has been under 18 W for 1 s.** It comes ten times a second and doesn't show short peaks.
  - **If it doesn't fit: asleep it's about 5 W.** That needs the extra wires in [PEDESTAL.md](PEDESTAL.md), and nobody has tried it.
  - **Starting in the hand probably doesn't work:** what the computer draws while booting isn't known, and the low mode isn't set yet then. Bench row 101.
- **"Neck seated" comes from two small switches at the neck itself,** wired straight to hart's board. `U37` has free pins to read them too, through its own resistors, so that a fault here can't fake them there.
- 11.0 V stay under our 12.3 V. `Q15` and `Q3` let the higher one through, so nothing has to switch when the neck fails.
- **Charger:** the parts of the old 10.65 V charger aren't fitted at all on a board for one cell, and the pack's plug gets another key.

**What stays on at 18 W:** control loop, network and neck link, both small chips, sensors, fan, SSD for saving. No cameras, speech or Wi-Fi.

**A planned swap is easy:** the head goes to 18 W while it's still on the neck. nerv measures it at port 5. **"You can lift it now" needs all of these,** otherwise no swap:
- port 5 under 20 W for 5 s, every reading: nerv's bit 7 of byte 4 in `0x013` (nerv, on paper). 20 and not 19, because nerv's reading is about 7 % off down there
- port 6 off and measured empty, before port 5 goes off (gryp, nerv)
- hart's reading under 18 W for 1 s, once the head runs from the pack

**The switch for the neck motors in the head** (RobStride, both motors; gryp's) needs a signal from here. Proposal: one free pin of `U37`, 3.3 V = closed. **Chip blank, hung or without supply: open,** so the pads of a lifted head are dead. **The neck isn't limp from that:** the FET's body diode still feeds the motors while port 6 is on (gryp). Limp comes from port 6 off. By program, but checked before anything depends on it.
- **gryp's needs (2026-12-22, #234):** 2 A steady, 4 A for a moment, 60 V, blocks from the motors to the pads, and **the seat contact opens it in hardware too.** One switch is enough, nerv still has to agree.
- **Proposal, not drawn:** one P-channel FET for 100 V, source at the motors, so its body diode points from the pads to them. A zener and a resistor keep its gate, a small 100 V FET pulls it on. No pump needed, and without a signal it's open. **One wire does both:** `U37` lifts it to 3.3 V, and a comparator on `SEAT1` pulls it down under about 1 V. Either one opens it, and nerv can test the second alone by taking `SEAT1` away while `U37` still says "closed".
- **`SEAT1` low also means gas.** Then nerv switches port 6 off as well, and that makes the neck limp.
- **Open with port 6 on:** up to 2 A through the diode, 1.5 to 2 W. `U37` reports it. It hangs on port 6, motor side, see [NOD_SUPPLY.md](NOD_SUPPLY.md) and `electronics/BUS_VOLTAGE.md`.
- **Test (nerv):** the second `U37` pin pulls the comparator's input down. Before that, nothing may still be on the pads: bit 6 has to read 0.
- **Place:** not on the main board, that one is full. About 15 × 12 mm **[E]**: the second board grows by about 8 mm, or it gets a small board of its own at the motors' plug. skul and gryp decide. 48 V has to stay 0.5 mm or more from everything else there.

**A pack at about 10 V, 25 W at most in hardware (hart's proposal), on this board:**
- **Taking over works, starting on the pack alone needs more:** `U23` starts at 10.3 V. **hart gives 11.0 V** (10.8 to 11.2), that does both.
- It has to hold 25 W under overload, not switch off or restart, for at least 0.5 s.
- **A burning part on this board that takes under 25 W is fed from it until the cell is empty.** Today's plan has the same gap. The heat sensor would have to see it.
- **Our charger makes 10.65 V and must never reach a single cell.** Charging stays locked off, and the whole charging part has to be redone for it.

**rose's answer (2026-12-22, an estimate, the walking software doesn't exist yet): 14 W is enough,** without cameras, speech or an arm policy. The loop takes about 1 of every 5 ms on one core.
- **Four cores at 1 GHz or more, the other four and the GPU off or slow:** one core only for the loop, three for sensors, network and the rest. The computer has two groups of four cores, each with its own clock, by [posts on NVIDIA's forum](https://forums.developer.nvidia.com/t/orin-nx-16g-frequency-locking-failed/357248), not by its manual.
- **When the neck fails the loop's group keeps its clock,** only GPU and the other group go down. So the way to 18 W has to come from there and from the SSD, to be measured. No change of the memory's speed.
- **Sitting needs loop, motion sensor, network and neck link for 10 s.** At 18 W that's 180 J, hart's aged cell has minutes of it. **A hung program still means dark after 1.1 to 3.2 s,** and sitting without the head isn't planned for walking (rose).

**Measure first:** bench rows 101 and 132.

**nerv silent for the head, but the legs still have power.** From nerv's plan (`FIRMWARE.md`, "Head goes silent"), simulated by rose, nothing tested. Confirmed by nerv, 2026-12-22.

| Case | What the legs do |
|---|---|
| Data line open both ways | nerv misses the head's heartbeat and acts after 50 ms, long before the head's 1 s. **Feet side by side and upright: nerv's own sit. Otherwise: damping,** the joints give way slowly, and the robot falls into the support within 0.6 to 1.6 s |
| Only nerv's messages to the head missing | nerv still hears the head, nothing changes for 1 s. The heartbeat stops with the head's shutdown, then as above. **So the control loop ends any step and puts the feet side by side as soon as messages are 300 ms late** |
| nerv itself hangs, legs powered | no commands any more. The motors stop by their own timeout after 100 ms. **Assume they let go** (coordinator) until nerv's bench has measured it |
| All of them, 60 to 69 s after the head's `ESTOP` signal stops | nerv's backup timer cuts the legs' power, the motors let go. A crouching robot rolls back. **The timer listens to the `ESTOP` wire, not to the data line** (nerv): with only the data line open it starts with the head's shutdown |

### First version: everything works without the cell (coordinator, hart, 2026-12-22)

hart's list: `battery/HEAD_ONE_CELL.md` part 0 (`b89acb29` on #221). On paper, the space for the cell stays.

| hart asks | This board |
|---|---|
| start from 48 V alone, nothing on the pack's contact | yes by the drawing and the latch model, bench row 126 |
| **heat line from the 48 V alone, cutting in hardware** | **no, not today.** `TH1` switches off the module, 5 and 3.3 V in hardware, but it sits at the fan, and `Q44` then only opens through `U36`'s program. **Decided: a must for the first version** (coordinator), below |
| read `SEAT1` and both neck switches | not drawn. `U37` has the pins, each line through its own resistor |
| how long the capacitors last | **0.3 to 0.6 ms while walking, 0.7 to 1.7 ms at 15 W [C].** So any open contact means dark, and nerv's port doesn't come back by itself either |
| planned shutdown, and being pulled without warning | shutdown by button is planned, not programmed. Pulled: bench row 131 |

**No cell by accident:**
- **`J14`'s leads aren't soldered,** the pads are covered. The charging parts aren't fitted.
- **`Q15` and `U15` aren't fitted.** Then there's no path from the contact to the rail, whatever a program does. They only come with the battery version. Without a pack the latch chip never asks `Q15`'s test.
- **Also lost without a cell:** the computer's clock stops off the neck (no coin cell). It gets the time from the network after every start, so nothing may depend on the date before that.
- "No pack, no walking" stays, so this version doesn't walk freely. **For that the legs have to sit down without the head.** rose hasn't planned that for walking.

**Open condition: "a burn with the supply under 22 V".** No cells in a head until hardware ends a burn within 1 s also when my supply is pulled under 22 V at less than about 3.5 A (coordinator, audit). **Today it doesn't.** The 10 V rail is about 7 V at 22 V of neck, 5 V at 20, gone at 15. nerv's hardware only sees 3.5 A and more.
- **Idea, not calculated through:** `U32` opens a good `Q44` under about 27 V. For a burnt one: a rail that works down to about 8 V, a logic-level FET for `Q77`, and "48 V between 8 and 26 V for 0.3 to 0.5 s" pulls `SEAT2`.
- **Left over even then:** under about 6 to 8 V nothing here works. That needs nerv.

**Heat line at `Q1`, `Q2`, `Q44` and `Q78`, a must for the first version** (coordinator; the audit says yes with these changes, 2026-12-22). Not drawn.
- **PTC sensors in series,** each on the back right under its part's tab.
- **Hot or broken wire: too high. Shorted: too low. Both count all the time,** not only at the start. A second comparator chip beside `U57`, limits as a share of the 10 V rail, resistor and clamp in front, about 10 ms of filter.
- **It opens `Q44` and pulls `SEAT2` at once,** without the cut's 0.25 s. Without 12 V, 3.3 V or `U36`. nerv locks, only a person clears it. **The desk base has to lock on `SEAT2` too.** `Q77` may be shared if each of the two is tested through it.
- **It sees a part that burns under 21 W or in pulses,** which no current limit does.
- **Trips 15 K or more above the hottest normal case,** at 35 °C around it and with an aged fan.
- **How fast it has to be,** bench row 134, each part alone, also in pulses with half the time on:

| Heat in the part | 130 W | 50 W | 21 W | 10 W | 5 W |
|---|---|---|---|---|---|
| Off within | 1 s | 2.6 s | 6 s | 13 s | 26 s |

- **Start test:** a small transistor opens the chain at its far end, and `U36` reads the cold resistance. It may take turns with the test for a stuck `Q44`: a dead one is found after two starts at most.
- **Not drawn yet, two facts are missing (2026-12-22):**
  - **The sensor's sheet.** Shops list TDK's B59641A (0603) with 470 Ω ± 50 % cold and trip types in 10 K steps. Not confirmed, TDK's site refuses automated access. Needed: resistance at the trip temperature, how far it dips before it rises, the voltage allowed across it.
  - **The hottest normal case at each of the four parts.** The only figure is `Q1` at 115 °C at 34 W, and that table isn't final ([MODULE_FIT.md](MODULE_FIT.md)). 15 K on top would be 130 °C. The type gets chosen once the 20 W mode is measured.
- **One shorted sensor out of four can't be seen as "too low" [C].** At ± 50 % a cold chain of four has 940 to 2,820 Ω, one of three 705 to 2,115. The ranges overlap, so a fixed limit only finds the whole chain shorted. A sensor shorted by itself would leave its part without cover, and nobody would notice. **Decided by the audit (2026-12-22): `U36` compares at every start.** A shorted sensor alone burns nothing, and the cut itself needs no program. Its conditions:
  1. **Bench:** each of the four sensors measured on its own, through test points between them, at a known temperature. Each makes up at least 18 % of the sum, otherwise it's swapped. Without that a shorted 235 Ω beside three at 705 Ω changes the chain by only 10 %.
  2. **No start if the chain is more than 10 % off its stored value,** up or down, at the same board temperature. That temperature comes from a sensor of its own.
  3. **Stored value missing or its checksum wrong: no start.** Only changed at the bench, never by the program.
  4. **Restart with a warm head,** chain outside the range that can be compared: only if the last good comparison is less than 24 h of operation ago.
  5. **8 % are left for drift and for reading the temperature. Still to be shown with the sheet's curve.** If 10 % can't be shown, every part gets a chain and a limit of its own.

**One wire to hart's output switch, only for the version with the cell:** as a loop. hart's board feeds it from the cell, through a second PTC chain here and back, and reads "on" only while the voltage comes back.
- Wire broken or parts hot: off, also with the 48 V gone **and with nerv's `EN` low.**
- My cut pulls the loop to ground through a small FET. **A second FET in series, driven by `EN`, keeps nerv's start test out of it:** `EN` is low then, so hart's switch stays as it is.
- **A test of its own once a day (hart):** while the head runs from the neck, `U37` pulls the loop, hart's switch has to go off and arm again.
- **A neck that only loses its supply changes nothing:** the FET stays open and the loop closed.

**After every seating (nerv, hart, audit):** robot sitting, motors off, start test 2. Not passed: no port 6, no arming. The head lives 5 to 10 s from the cell alone meanwhile. **"You can let go" only once the 48 V really carry the head:** `Q44` closed and `V12` up, both read by `U36`. No full power before that. **Nobody is shown a swap before this is tested by really seating a head,** bench row 133.

### Before the robot goes without the overhead support

Conditions that touch the head. The robot neither walks nor sits without the support until they're met. The full list for the robot is in `electronics/panel/PLAN.md` and nerv's `STATUS.md`.

- **A warning that still sounds with the robot's pack or its lead gone and the head muted** (coordinator, 2026-12-22). First idea: a buzzer on the panel board with its own capacitor or small battery. The board stays within 38 × 38 mm. **Test: pull the pack's lead, and it must be heard** (bench row 102). Not drawn.
- The walking work runs in the 20 W mode, measured on a real module (above, bench row 96).
- "No pack, no walking" is programmed and tested on both sides (above).
- nerv's board measures the leg ports, so "legs have power" can be trusted.
- An arm that meets resistance during the sit: nerv knows it and doesn't sit against it, also after the head has gone silent (rose, nerv).
- Bench rows 97 to 101 passed.

### When the pack warns it is hot

hart's pack sets bit 10 with cells at 52 °C or its FETs at 70 °C. It cuts off after 20 s at 57 °C (FETs 80 °C). The head must:

1. **At once:** drop the module to its lowest power mode, switch off what it can (cameras, speakers, Wi-Fi), and save state.
2. **Bring the neck to rest,** then turn its motors off, before any shutdown.
3. **Shut down cleanly** if the cells keep warming, and always before 57 °C. The 20 s at 57 °C is spare time, not part of the plan. The shutdown temperature needs a measured shutdown time. Start with 55 °C **[E]**.
4. **On bit 11 (sensor missing or shorted):** skip step 1's wait and shut down now. The pack cuts off after 20 s with a shorted cell sensor, or 60 s with a missing one.

If the 48 V feed is on, the head can keep running from it in low power. The pack may still switch off.

### Temperature steps

skul's table, 2026-12-22, replaces 46 and 48 °C. Hottest cell as hart reports it. Claim (coordinator): works up to 30 °C, full power up to 24 °C, also with an aged battery. Calculated, not measured, and not written yet.

| °C | Head does | Whole head |
|---|---|---|
| 42 to 46 | fan ramps up to full | up to 41 W |
| 45 | charging off | |
| 47 | module reduced, head says "reduced" until it is back at full power | 36 W |
| 48 | half the head movements | about 30 W |
| 49 | no head movements | about 25 W |
| 50 | lowest power that keeps the cameras on, asks the body to sit | about 18 W |
| 52 | cameras off, once nerv confirms the body sits or stands still | |
| 54 | clean shutdown | |

- **Air behind the fan, second table (skul, 2026-12-22):** 53 °C the 47 step, 54 °C half the movements, 55 °C none. The highest step of all tables counts. Back after 3 °C and 10 minutes.
- **Each air step has to lower the power within 5 s,** and the sensor may lag by 10 s at most in moving air. Then the hardware cut comes first in none of skul's cases at 30 and 32 °C, and in 2 of 8 at 35 °C. So the sensor hangs in the air, not on copper. Budget: 1 s to read, 1 s to confirm, 1 s for the clocks, 2 s to end a movement. Not programmed, not measured. It only works if our own reduced mode needs no restart.
- Back up one step at a time, after 3 °C of cooling. A missing reading counts as 50.
- **The 47 step can't be NVIDIA's 10 W mode.** It uses 2 GPU units, 25 W and up use 4, and changing that number needs a restart **[D]** ([NVIDIA's guide, r36.4](https://docs.nvidia.com/jetson/archives/r36.4/DeveloperGuide/SD/PlatformPowerAndPerformance/JetsonOrinNanoSeriesJetsonOrinNxSeriesAndJetsonAgxOrinSeries.html)). Plan: an own mode with all 4 units, fewer CPU cores and lower clocks. Its power has to be measured before 36 W counts.
- **The module's own limits [D], same page, on the chip's own sensors:** slows down in software at 99 °C, in hardware at 103 °C, shuts down at 104.5 and 105 °C. The limit for its outside is in NVIDIA's module sheet, not read yet.

### Module modes (NVIDIA's guide r36.4, same page as above, read 2026-12-22) **[D]**

**The module is an Orin NX 16GB** (Cam, 2026-12-22). It has no 20 W mode from NVIDIA. **Normal system image, no 40 W** (coordinator) until rose shows it's needed. **Every power figure in our papers is an estimate until the bench.**

| | CPU | GPU | Limit in hardware, normal image |
|---|---|---|---|
| NVIDIA's 25 W mode, number 3 | 8 cores, 1.5 GHz | 4 units, 408 MHz | 25 W on average, 30 W for a moment |
| **Our own 20 W mode, to be written** | start with 6 cores, 1.5 GHz | 4 units, 408 MHz | **the same 25 and 30 W.** Only our clocks hold it at 20 W |
| 40 W mode | needs the "super" image | | 40 W |

- **Starting point for our own mode:** the values of NVIDIA's 20 W mode for the 8GB module. Whether that gives 20 W on the 16GB one has to be measured. If not, lower clocks. If switching cores off makes rose's loop pause, keep all 8 with lower clocks.
- **25 W is no fallback for walking** (coordinator, 2026-12-22). It's over the 47 W limit and nerv's 48 W at port 5, and skul finds it too hot. **If our own 20 W mode fails, the robot doesn't walk until that's solved.** For comparison, the whole head **[E]**:

| | our 20 W | 25 W |
|---|---|---|
| at the plug, worst case | 47 W | 53 W |
| at the plug, realistic | 36 W | 42 W |
| from the pack with a Wi-Fi peak | 47 W, 5.2 A at 9.0 V, 5.8 A at 8.1 V | 52 W, 5.8 A, 6.4 A |
| from the pack, speakers and microphones off | 36 W, 4.0 A, 4.4 A | 41 W, 4.6 A, 5.1 A |

- **rose needs its core at 1.0 GHz or more** (by hand: the loop then takes 1.6 of 5 ms; under 0.85 GHz the network goes over the 1 ms of bench row 96). If 20 W gets tight: switch cores off or slow the GPU first. Memory speed counts too, rose wants to know before it changes.
- **On its own battery, 48 V gone: 30 W for the whole head** (skul, hart: aged cells reach 48 °C after 5 min at 47 W, 8 min at 36 W, not at all at 30 W, 30 °C room). Speakers off gives 36 W, the module down to about 14 W by its clocks the rest. **Only once the robot sits,** because rose needs its core until then. Such a mode doesn't exist yet, bench row 115.
- **Good side of the normal image:** if our mode fails, the module itself stops at 25 W on average. The old worst case of 40 W for the module can't happen then. We keep it in the sums until a bench has shown it.
- **Changing between modes with 4 units should work without a restart.** The guide doesn't say so outright. `tools/power_mode_test.rs`, bench row 115, has to prove it.
- **NVIDIA's 10 and 15 W modes use 2 units and need a restart.** Where our papers name the 15 W mode for a running head, they mean an own mode with 4 units and lower clocks. It doesn't exist yet.
- **Never run `jetson_clocks`:** after it the mode can't be changed until the next restart.
- The mode is kept through a power cut. The start sets our 20 W mode first.

### Charging against the head's load

**What charging can and can't cover [C].** hart limits the pack's charging input to 1.8 A.

- **On the 48 V feed,** `PACK_CHG` is about 12 V, so charging takes about 21 W. The head itself runs from `V12`, not through the pack.
- **But the pack still drains to about 12.0 V.** `V12` is 12.0 V and a full pack is 12.6 V, so the pack carries the head until it falls to match. Raising `V12` to about 13 V would stop that. **It stays at 12 V** (coordinator's rule: protection wins). With tolerance and a load step, 12 V peaks at about 12.7 V and 13 V at about 13.7 V **[C, by hand]**; the fault latch is to trip from 13.3 V.
- **On USB-C alone,** everything the head uses goes through the pack, and hart's charger gives 2 A at the battery's voltage, head included: 18 to 25 W, at 15 V as well as at 20 V. **With the head working, USB-C practically never charges** (skul: the cells still give about 0.3 A at 25 W). It only makes the battery last longer. A pack that was switched off or is empty needs the neck.

- **Until both changes exist:** plug the pack in asleep, then press its button. That avoids sparking at the plug, but not the inrush, which comes when the pack's FET turns on.

## Sources

- TPS2663 eFuse: TI SLVSE94G. TPS3760 supervisor: TI SBVS420A
- P50B cell: <https://cdn.shopify.com/s/files/1/0481/9678/0183/files/Product-Data-Sheet-of-INR-21700-P50B-80122.pdf>
- XT30PW(2+2)-M: <https://atta.szlcsc.com/upload/public/pdf/source/20240112/A815AE62CB016131F8636555ECBDABF7.pdf>
- JST PA: <https://www.farnell.com/datasheets/2322787.pdf>; price: <https://au.rs-online.com/web/p/pcb-headers/5128541>
- JST GH: <https://www.mouser.com/datasheet/2/564/eGH-3476810.pdf> (read through search listings, 50 V and 1 A)
- Micro-Fit 3.0: <https://www.molex.com/content/dam/molex/molex-dot-com/en_us/pdf/datasheets/987650-5984.pdf>
- Micro-Fit derating: <https://file.aichiplink.com/r/datasheets/molex-0430310004-datasheets-8054.pdf>, <https://datasheet.octopart.com/43030-0006-Molex-datasheet-17720638.pdf>
- MF-LSMF polyfuse, rev S 09/26: <https://www.bourns.com/docs/product-datasheets/mf-lsmf.pdf>; 1812 derating: <https://www.vishay.com/docs/29258/pptc1812e3.pdf>
- TPS25947: TI SLVSFC9C, <https://www.ti.com/lit/ds/symlink/tps25947.pdf>; BQ25713: <https://www.ti.com/lit/ds/symlink/bq25713.pdf>
- NX3008NBK, Nexperia's sheet of 5 November 2022, distributor-hosted copy: <https://store.comet.bg/download-file.php?id=15652>
- Mill-Max 0906, older sheet: <https://www.farnell.com/datasheets/2625423.pdf>
- Mill-Max 0906: <https://www.mill-max.com/products/datasheet/0906-0-15-20-76-14-11-0>
- TCAN1042HGV: TI SLLSES7D, <https://www.ti.com/lit/ds/symlink/tcan1042hgv.pdf>. The isolated ISO1042 (<https://www.ti.com/lit/ds/symlink/iso1042.pdf>) is also ±70 V and takes 1.8 V logic directly, but is much larger
- Mill-Max 085X: gryp. 0854 listing: <https://azcus.digikey.com/en/products/detail/mill-max-manufacturing-corp/0854-0-15-20-82-14-11-0/2732560>
