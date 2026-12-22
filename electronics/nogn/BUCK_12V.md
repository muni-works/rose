# nogn 12 V converter: carrying 66.5 W

Paper study, 2026-12-22, third version. Nothing here is measured. The netlist still has the old converter. **[D]** datasheet, **[C]** calculated, **[E]** estimate, **[S]** search result, not checked on the seller's page.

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

The coordinator dropped "70 °C board" as an input. The basis is now 35 °C room air, a closed head and all of nogn's heat inside.

**Heat in the head [C]**, from the loads in [HEAD_POWER.md](HEAD_POWER.md), without neck motors or pack charging:

| Module mode | Sustained | Worst case | Airflow for a 10 °C air rise, sustained |
|---|---|---|---|
| 40 W | 59 W | 71 W | 5.1 L/s |
| 34 W | 52 W | 64 W | 4.5 L/s |
| 25 W | 42 W | 53 W | 3.6 L/s |
| 15 W | 30 W | 42 W | 2.6 L/s |

**Rise above the air at the board [E]**, 40 W mode, option D at 300 kHz, 9.1 W of board heat. The module's own heat into the board is left out:

| | `Q1` | `U5` |
|---|---|---|
| Still air, 10 W/m²K | 148 °C | 204 °C |
| Gentle air, 20 W/m²K | 97 °C | 151 °C |
| Strong air, 40 W/m²K | 70 °C | 119 °C |
| Plate with a 2 mm pad over x 2-30, y 17-42, plate at air temperature, still air | 28 °C | 42 °C |

- **`U5`, the module's 5 V converter, may run hotter than the 12 V one.** Its 2.3 W is a guess that needs checking. This wasn't in the earlier versions of this study.
- **Moving air alone doesn't look like enough at 40 W.** Strong air puts `U5` at 154 °C in a 35 °C room, before the air warms up.
- **The plate can't be fitted today.** The SSD card covers `Q1` and `Q2` on the back. Either the SSD or the converters have to move.
- **skul's estimate [E]:** a closed shell with 20 W inside runs about 50 °C above the room on the pro and over 100 °C on the mini. Neither has a fan or a heat path yet.
- **No converter is signed off until a heat path is agreed with skul.**

## A shorted top FET, in every option

If the top FET fails shorted, 48 V reaches `V12`. The weakest parts on it are `U5`, `U6` and `U7`: 20 V absolute maximum, 17 V recommended **[D]**. Their input follows `V12` through `Q3`.

Calculated peaks from 52.2 V, worst of three inductances and two capacitor cases, tripping at 14.5 V **[C]**:

| Protection | `U800` working | `U800` failed shorted |
|---|---|---|
| None | not run for this case | 67 V |
| Comparator turns `U800` off, 5 µs in all | **23.5 V, fails** | no effect |
| Comparator and a 1.5 kW 12 V clamp diode | 18.3 V | 23.4 V, fails |
| **Comparator also shorts `V12` to ground, within 1 µs** | **15.7 V** | **15.7 V** |
| The same, within 3 µs | 18.1 V | 18.6 V |

- **Turning the eFuse off isn't enough,** even though it opens within 1.5 µs **[D]**. The converter's input capacitors already hold enough charge to push `V12` past 20 V.
- **Proposal: a crowbar,** a thyristor or FET that shorts `V12`, plus the eFuse turn-off. It must act within about 1 µs, and its peak current is around 300 A for a few µs **[C]**.
- **It must latch.** `U800` retries by itself, so otherwise it would keep feeding the short.
- **If `U800` has failed shorted,** the crowbar holds `V12` down until nerv's port 5 trips: about 10 A for a short, or 3.45 to 3.9 A after at least 0.14 s. The crowbar must survive that. **Still to check with nerv:** that this fault always trips port 5.
- **The head pack isn't shorted.** `Q3` blocks current from `VSYS_OR` back into `V12`, so the head can keep running on its pack.
- No parts are chosen and nothing is in the netlist. A false trip shuts off 48 V, so the threshold needs checking against load steps.

## Where this stands

1. **D is the working choice,** agreed by the coordinator, at 300 kHz with the IGB110S101. It isn't in the netlist and isn't proven.
2. **What blocks D:** the LTC7891 datasheet. Cam has been asked to download it, and the Vicor PI354x one. Supply is about 120 controllers.
3. **What blocks sign-off of any option:** the heat path, multisim's check of the losses, and the crowbar.
4. **Include vias under the top FET.**
5. **B** comes back if TI confirms production and stock.
6. **Space:** keep today's converter area for D for now. The heat path may force a move. C's 6 × 6 mm chip would also need `C17` or `C21` moved.
7. **Fallback only:** the 34 W module mode. It doesn't fix `Q1`'s heat.

## Sources

- LMG708B0: TI SLVSK21B and SNVU947A. LM70880: TI SNVSCD3. LM5145: TI SNVSAI4B. CSD19537Q3: TI
- IGB110S101: Infineon, revision 1.1. EPC2306: EPC
- i3A4W008A033V: TDK-Lambda WC038-01-01B
- XAL7070: Coilcraft
- LTC7891, PI3546, prices and stock: search results only
