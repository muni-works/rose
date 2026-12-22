# nogn 12 V converter: carrying 66.5 W

Paper study, 2026-12-22, second version. Nothing here is measured. The netlist still has the old converter. **[D]** datasheet, **[C]** calculated, **[E]** estimate, **[S]** search result, not checked on the seller's page.

**Requirement:** 66.5 W at 12 V, 5.54 A, from 36 to 52.2 V, on a board at 70 °C. Charging isn't included. The 25 W module mode is ruled out.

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

## Temperature on our own copper

A steady heat model using this board's 8 layers, the pours in `nogn.loon` and their vias. It leaves out signal tracks, other parts' heat and the M.2 card. Check: a 1 in² test board gives 58 °C/W, against TI's 45 typical and 55 maximum, so it reads slightly hot.

| Hottest chip | Loss used **[E]** | If the board averages 70 °C with the converter running | If it is 70 °C before the converter adds its heat | Limit |
|---|---|---|---|---|
| Today, `Q1` | 2.6 W | 190 °C | 238 °C | 150 °C |
| **D at 300 kHz** | 0.89 W top, 0.55 W bottom | **119 °C** | **150 °C** | 150 °C |
| D at 400 kHz | 1.14 W top, 0.58 W bottom | 129 °C | 162 °C | 150 °C |
| B | 1.6 W | 112 °C | 140 °C | 135 °C case |
| C | 2.4 W | 120 °C | 157 °C | 150 °C |

These use still air (10 W/m²K). With gentle airflow (20 W/m²K) the last column is about 124 °C for B, 136 °C for C and 144 °C for D at 400 kHz.

- **The converter's own heat raises the whole board by about 30 °C in still air.** So "70 °C board" has to be defined. That matters as much as the choice of chip.
- **D passes only on the kinder reading.** It needs more copper, airflow or a path into the head shell.
- The losses are hand estimates. multisim has been asked to check them.

## Where this stands

1. **D is the working choice,** at 300 kHz with the IGB110S101. It isn't proven.
2. **What blocks D:** I couldn't open the LTC7891 datasheet, because Analog Devices' site timed out. Its pins and current limit are unread, so there's no netlist yet. Supply is about 120 controllers.
3. **B** comes back if TI confirms production and stock.
4. **Space:** keep today's converter area for D. It is the largest option still standing, but C's 6 × 6 mm chip would need `C17` or `C21` moved.
5. **Fallback only:** the 34 W module mode. It doesn't fix `Q1`'s heat.

## A separate risk, in every option

If the top FET fails shorted, the 48 V bus reaches `V12`. Nothing on this board stops that: `V12` has no clamp or overvoltage cut-off. It would hit the 5 V and 3.3 V converters, and `U19`, which is rated 28 V. **Proposal:** a comparator on `V12` that turns `U800` off. Its speed and threshold still have to be worked out.

## Sources

- LMG708B0: TI SLVSK21B and SNVU947A. LM70880: TI SNVSCD3. LM5145: TI SNVSAI4B. CSD19537Q3: TI
- IGB110S101: Infineon, revision 1.1. EPC2306: EPC
- i3A4W008A033V: TDK-Lambda WC038-01-01B
- XAL7070: Coilcraft
- LTC7891, PI3546, prices and stock: search results only
