# nogn 12 V converter: carrying 66.5 W

**`U800` in this file is the old 48 V eFuse.** Since 2026-12-22 the netlist has `U32` (LM5069-1) and `Q44` in its place, see `MODULE_FIT.md`.

Paper study, 2026-12-22, fourth version. Nothing here is measured. The netlist still has the old converter. **[D]** datasheet, **[C]** calculated, **[E]** estimate, **[S]** search result, not checked on the seller's page.

**Requirement:** 66.5 W at 12 V, 5.54 A, from 36 to 52.2 V, in a closed head in a 35 °C room. Charging isn't included. The 25 W module mode is ruled out.

## Today's converter falls short

LM5145, two CSD19537Q3, XAL7070-103 (10 µH), 300 kHz.

- **Current limit:** 5.67 to 8.0 A **[C]**, so almost no margin.
- **Inductor:** peaks at 7.5 A with inductance 20 % low **[C]**, against 7.5 A at 30 % drop **[D]**.
- **`Q1`:** about 2.6 W **[E]**, of which about 2.0 W is `Q2`'s reverse recovery (134 nC typical **[D]**).

## Options

| | D. GaN FETs and a controller | B. LMG708B0 | C. LM70880 | Vicor PI3546-00-LGIZ | TDK i3A4W008A033V |
|---|---|---|---|---|---|
| Parts | LTC7891, two Infineon IGB110S101 | one GaN chip, 20 A | one silicon chip, 8 A | module, needs an external 900 nH inductor **[S]** | complete module |
| Input | up to 100 V **[S]** | 65 V **[D]** | 80 V **[D]** | 36 to 60 V **[S]** | **53 V absolute maximum [D]** |
| Output at 12 V | set by a shunt | 20 A **[D]** | 8 A **[D]** | 9 A **[S]** | 6 A **[D]** |
| Efficiency at 48 V | not simulated | about 96.8 % **[D]** | about 95.4 % **[D]** | not read | 93 % at full load **[D]** |
| Size | same places as today | 4.5 × 6 mm chip | 6 × 6 mm chip | 10 × 10 × 2.6 mm **[S]**, plus inductor | 19.1 × 23.4 × 9.6 mm |
| Price for one **[S]** | $5.94 + 2 × $2.41 = $10.76 | no reliable price | $7.21 | $21 to $22 | $22 to $35 |
| Stock **[S]** | 120 controllers, then 31 weeks. FETs in the thousands | none found | 0, 18 weeks | 103 to 162 at one seller | from none to thousands, by seller |

Options B, C and D also need an XAL7070-682 inductor (6.8 µH) and a current shunt. Those aren't priced.

- **The TDK module is out.** Our bus reaches 52.2 V before transients, against its 53 V absolute maximum. It would also lose about 5 W.
- **The Vicor module isn't proven.** Its 36 V minimum is above our 34.1 V cut-off. Vicor's site refused automated access, so I haven't read its heat or efficiency data.
- **Option A (better silicon FETs at 200 kHz) is out:** still too hot, and about 55 mm² bigger.

## The FETs for D

| | Infineon IGB110S101 | Infineon IGC033S10S1 | EPC2306 |
|---|---|---|---|
| Resistance, maximum | 11 mΩ **[D]** | 3.3 mΩ **[S]** | 3.1 mΩ **[D]** |
| Output charge, typical | 14 nC **[D]** | not read | 44 nC **[D]** |
| Reverse recovery | 0 **[D]** | not read | 0 **[D]** |
| Price for one **[S]** | $2.41 | $4.60 | $5.45 |
| Stock **[S]** | about 3,700 | about 10,900 | about 19,900 |

**Use the IGB110S101.** At 5.5 A, output charge costs more than resistance, so the smaller FET runs cooler. It's a 3 × 3 mm part, so it fits where `Q1` and `Q2` are now.

**Second source:** either of the others, on a 3 × 5 mm footprint. It isn't a drop-in.

**Gate drive:** 5 V. The LTC7891 sets 4 to 5.5 V and has its own bootstrap switches **[S]**. GaN gates are damaged by too much voltage, so the LM5145's 7.5 V drive can't be reused.

**Layout:** the input capacitors, both FETs and the ground return must form one tight loop, with a ground plane on the next layer. About 1 nH is the target **[E]**. Today's pours need redrawing for this.

## Temperature on our own copper, converter heat only

This compares the options. It leaves out the rest of the board's heat, so the real numbers are worse: see "From room air inwards".

A steady heat model using this board's 8 layers, the pours in `nogn.loon` and their vias. It leaves out signal tracks, other parts' heat and the M.2 card. Check: a 1 in² test board gives 58 °C/W, against TI's 45 typical and 55 maximum, so it reads slightly hot.

| Hottest chip | Loss used **[E]** | If the board averages 70 °C with the converter running | If it is 70 °C before the converter adds its heat | Limit |
|---|---|---|---|---|
| Today, `Q1` | 2.6 W | 190 °C | 238 °C | 150 °C |
| **D at 300 kHz** | 0.89 W top, 0.55 W bottom | **119 °C** | **150 °C** | 150 °C |
| D at 400 kHz | 1.14 W top, 0.58 W bottom | 129 °C | 162 °C | 150 °C |
| B | 1.6 W | 112 °C | 140 °C | 135 °C case |
| C | 2.4 W | 120 °C | 157 °C | 150 °C |

These use still air (10 W/m²K). With gentle airflow (20 W/m²K) the last column is about 124 °C for B, 136 °C for C and 144 °C for D at 400 kHz.

- **The converter's own heat raises the whole board by about 30 °C in still air.** Cooling matters as much as the choice of chip.
- **D passes only on the kinder reading.** It needs more copper, airflow or a path into the head shell.
- The losses are hand estimates. multisim has been asked to check them.

## From room air inwards

The basis is 35 °C room air, a closed head and all of nogn's heat inside. **Every converter chip must stay at or below 125 °C at the worst case** (coordinator). The pro targets 34 W continuous, with 40 W in short bursts. The mini targets 15 W continuous.

**Heat in the head [C]**, sustained use, without neck motors or pack charging. The 5 V stage is now at 96 %, from TI's curve, and the 12 V stage is still at 93 %:

| Module mode | Total | Module | Everything else |
|---|---|---|---|
| 40 W | 58 W | 40 W | 18 W |
| 34 W | 51 W | 34 W | 17 W |
| 25 W | 41 W | 25 W | 16 W |
| 20 W | 35 W | 20 W | 15 W |
| 15 W | 30 W | 15 W | 15 W |

**The 15 W that isn't the module, in 15 W mode.** Nothing here is measured:

| Part | Heat | Basis | Could save |
|---|---|---|---|
| Two cameras | 2.5 W | [D], for another maker's camera | all of it when unused, through `U814` |
| Hub, Ethernet, video chips, sensors | 2.5 W | [E]. The Ethernet PHY is under 0.23 W **[D]** | not known |
| 12 V converter | 2.1 W | [E], 93 % assumed | about 0.9 W with option D at 96 % |
| SSD | 2 W | [E], no drive chosen | about 1 W with a low-idle drive |
| Wi-Fi | 1.5 W | [E] | most of it when the neck Ethernet is used |
| Speakers | 1.5 W | [E] | about 1.2 W when quiet |
| 5 V and 3.3 V converters | 1.0 W | [D] curve, 96 % | little |
| Mic array | 1 W | [E] | none |
| Fan | 0.5 W | [E] | none |

- About 4 W can probably go without losing a function **[E]**, which would leave about 11 W.
- **There is no display on this board.** It was removed on 2026-12-18. Any display's heat comes on top.
- The SSD can't simply be left out: I believe the Orin NX has no storage of its own **[E]**.

**Rise above the air at the board [E]**, gentle air at 20 W/m²K, `U5` at 1.25 W in 40 W mode. The module's own heat into the board is left out:

| | 40 W | 34 W | 15 W |
|---|---|---|---|
| `Q1`, no plate | 90 °C | 77 °C | 48 °C |
| `U5`, no plate | 105 °C | 87 °C | 41 °C |
| `Q1`, plate over x 1-21.5, y 10-42 | 52 °C | 45 °C | 29 °C |
| `U5`, same plate | 29 °C | 23 °C | 9 °C |

- **My first `U5` loss was too high.** I guessed 2.3 W in the chip. TI's curve gives 96 % at 8 A, about 1.5 W with the inductor, so I now use 1.25 W.
- **At 34 W without a plate, `U5` reaches about 132 °C** with the air 10 °C above a 35 °C room. That fails 125 °C.
- **With the plate, 8 °C above that air:** `Q1` about 98 °C and `U5` about 76 °C. Both pass.
- **At 15 W without a plate:** about 93 and 86 °C. Both pass, in moving air.
- **No converter is signed off until the heat path is agreed with skul.**

**The plate and the SSD.** Moving the SSD 14 mm to the right clears x 1-21.5 on the back. A first check by outline:

- 14 parts under the new socket position must move, about 194 mm². They include `U7`, `L4` and both eye connectors.
- Up to 9 tall parts under the card need moving or a height check.
- The strip it frees is about 560 mm², so it fits by area. Nothing has been placed or routed.

**The 12 V inductor doesn't fit under the module.** `L1` is about 7 mm tall and sits under it on the front. NVIDIA's standoff is 6.57 mm with a 9.2 mm socket **[S]**, and the parts under the module take some of that. Our socket's height isn't confirmed; the footprint is drawn for a 4 to 5.2 mm one, which would be worse. **`L1` needs a flatter part or a new place,** and every front part under the module needs a height check.

**This may change:** see [MODULE_FIT.md](MODULE_FIT.md). The module is to run straight from `VSYS_OR`, which removes `U5`.

## If software picks 40 W in a mini

- **The module protects itself.** NVIDIA's guide sets its GPU to slow down at 99 °C (the text says 99.5) and shut down at 104.5 °C **[D]**.
- **Nothing protects the rest.** The air gets hotter, and so do the converters, the SSD, the battery and the shell. A converter's own overheat cut-off would drop the module's power without warning.
- **Software cap:** leave 25 W and 40 W out of the mini's flashed mode table. That stops a wrong choice, but it isn't a hardware limit.
- **Proposed hardware limit, not designed:** a temperature sensor at the plate. A first level warns the module. A second level pulls `SYS_EN` low without software. That second level cuts the brain's power, so it must sit well above normal temperatures.

## A shorted top FET, in every option

If the top FET fails shorted, 48 V reaches `V12`. **Correction:** earlier versions gave a peak of 23.5 V with `U800` turned off. That was too low, because it paired the capacitor values in a favourable way. Ceramics also lose capacitance as voltage rises. With both included, and capacitors at their tolerance limits **[C]**, capacitance curves **[E]**:

| Output capacitors | Worst peak, `U800` turned off | The same, plus a 1.5 kW clamp diode, 16 V type |
|---|---|---|
| Today's | 36.5 V | 23.9 V |
| Twenty 10 µF, 35 V | 23.5 V | 21.6 V |
| Twelve 10 µF, 35 V | 31.9 V | 23.6 V |

- **A clamp diode is needed as well as the comparator.** It is passive, so it can't cut the power by mistake.
- With it, the comparator's delay hardly matters: 4 or 18.5 µs gives the same peak.
- **Newer, worse figure: 25.7 V,** with a 3 kW diode at hot limits and `L1` saturating. [MODULE_FIT.md](MODULE_FIT.md) has it and rechecks each part.
- The table below still uses about 24 V. The diode's figures are typical for its type and not yet read from a datasheet.

**Parts that see it:**

| Part | Limit | Survives 24 V |
|---|---|---|
| `U6`, `U7` LMR51440, since 2026-12-22 | 38 V **[D]** | yes |
| `U814` camera switch, was TPS22810 (20 V), now TPS259474L | 28 V **[D]** | yes, and it opens at 14.2 to 15.25 V, so the surge stays off the cameras |
| `U706` clock supply, TPS70930, since 2026-12-22 | 30 V **[D]** | yes |
| `U19` charging eFuse | 28 V **[D]** | yes |
| `Q3`, `Q15`, `Q18`, `Q19` | 30 V | yes |
| Capacitors on `V12` and `VSYS_OR` | 25 V | only just |
| `U4`, `U15`, `U18`, `U23` | 65 V or more **[D]** | yes |

The fan, speakers and mics run from 5 V, so they're behind `U6`.

**Higher-rated 5 V converters at 12 V in:**

| | TPS56C215, today | LM61495 | LM65680 |
|---|---|---|---|
| Highest input | 20 V | 36 V, 42 V briefly | 72 V |
| Efficiency at 5 V, 8 A **[D]** | about 96 % | 95.1 % at 13.5 V in | about 92 % |
| Loss at 40 W | about 1.5 W | about 2.1 W | about 3.6 W |
| Price for one, stock **[S]** | not checked | about $5.80, about 4,000 | about $6.10, 0 to 3,000 by region |

- **Chosen for `U6` and `U7` (2026-12-22): TI LMR51440SDRRR,** 36 V, 4 A, 3 × 3 mm. The load is at most 2.2 A on 5 V and about 3 A on 3.3 V, so the 6 to 10 A parts above are larger than needed. Second source with the same pins: LMR51450SDRRR, 5 A. TI's LMR60440 is smaller but wasn't in stock.
  - **Coils (audit, 2026-12-22): Coilcraft XAL6030-332 for 5 V, XAL6030-222 for 3.3 V,** 12.2 and 15.9 A. That is above the peak limit of both chips, 7.5 and 9.6 A, so the LMR51450 stays valid as second source. 3.1 mm high.
  - **Heat at 3 A [C]:** about 1.2 W with hot FETs. TI gives 23 °C/W on its own board and 47 °C/W on the standard one. On an 85 °C board that's about 113 to 141 °C in the chip, against 150 °C. **It needs copper and vias like TI's board.** The realistic load is about 2 A, 0.6 W.
- **Earlier recommendation, for `U5` which is gone: higher ratings and a clamp diode, no crowbar.** Use the LM61495 for `U5`, and it or the 6 A LM62460, which has the same pins, for `U6` and `U7`. Replace `U814` and `U706` with parts rated above 28 V.
- **It costs about 0.5 W at 40 W.** With the plate that still passes 125 °C by a wide margin.
- **A false trip is less likely.** These parts allow a higher threshold, about 16 to 17 V.
- **The comparator must latch `U800` off.** Without it, `V12` climbs to about 44 V with no load.
- **Not covered: `U800` failing shorted as well.** `V12` then peaks near 67 V, which none of these survive for sure. nerv's port 5 won't trip, because the current stays below its 3.45 A. A power-up check that `U800` really switches off would catch the first failure.
- **If the crowbar comes back:** port 5 trips fast at 8 A (7.0 to 9.1), and slowly between 3.45 and 3.9 A within 0.36 s (nerv, not bench-tested). The crowbar must carry 9.1 A for 0.36 s, pull more than 3.9 A, and be ready again if port 5 is switched back on. If it fires with a healthy converter, port 5 won't trip at all, so it must also turn off the converter and `U800` directly.

## Where this stands

1. **D is the working choice** for 12 V, at 300 kHz with the IGB110S101. It isn't in the netlist and isn't proven. Include vias under the top FET.
2. **What blocks D:** the LTC7891 datasheet, on its way to Cam. Supply is about 120 controllers.
3. **What blocks sign-off of any option:** the heat path, multisim's check of the losses, and `L1`'s height.
4. **B** comes back if TI confirms production and stock.
5. **Next in the netlist, once agreed:** the LM61495 family, `U814`, `U706` and the latching comparator.

## Sources

- LMG708B0: TI SLVSK21B and SNVU947A. LM70880: TI SNVSCD3. LM5145: TI SNVSAI4B. CSD19537Q3: TI
- IGB110S101: Infineon, revision 1.1. EPC2306: EPC
- i3A4W008A033V: TDK-Lambda WC038-01-01B
- XAL7070: Coilcraft
- LTC7891, PI3546, prices and stock: search results only
