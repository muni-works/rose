# nogn 12 V converter: carrying 66.5 W

Paper study, 2026-12-22. Nothing here is measured or simulated. The netlist still has the old converter. **[D]** datasheet, **[C]** calculated, **[E]** estimate.

**Requirement:** 66.5 W at 12 V, 5.54 A, from 36 to 52.2 V, on a board at 70 °C. Charging isn't included.

## Today's converter falls short

LM5145, two CSD19537Q3, XAL7070-103 (10 µH), 300 kHz.

| Limit | At 66.5 W | Limit value | Verdict |
|---|---|---|---|
| Current limit | 5.54 A | 5.67 to 8.0 A **[C]** | almost no margin |
| Inductor peak, inductance 20 % low | 7.5 A **[C]** | 7.5 A at 30 % drop **[D]** | none |
| `Q1` loss | 2.6 W **[E]** | about 1 W for a 55 °C rise at 55 °C/W | too hot, also at 50 and 60 W |

About 2.0 W of `Q1`'s loss is `Q2`'s reverse recovery: 134 nC typical at 50 V **[D]**, 300,000 times a second.

## Options

| Option | Current limit | Inductor | Heat | Area against today | Price and supply |
|---|---|---|---|---|---|
| **A. Better silicon FETs, 200 kHz, XAL1010-153** | reset by one resistor | 15.5 A **[D]** | `Q1` 1.5 to 2.0 W, about 80 to 110 °C rise at 55 °C/W **[E]** | about 55 mm² more, for the inductor | not priced |
| **B. LMG708B0, GaN converter, 20 A** | set by a shunt; tolerance not public | XAL7070-682, same footprint | about 2.4 W for the whole converter **[E]** | about 15 mm² less | see below |
| **C. LM70880, silicon converter, 8 A** | 10 to 12.4 A peak with 5 mΩ, so at least 8 A out **[C]** | XAL7070-682, same footprint | about 3.4 W for the whole converter, about 2.4 W in the chip **[E]** | about 10 mm² less | $7.21 for one at DigiKey, 0 in stock, 18 weeks |
| **D. LTC7891 controller, two EPC2306 GaN FETs** | set by a shunt | XAL7070-682 | about 1 W in the top FET **[E]** | about 15 mm² more | controller from $2.09 at 1,000; FETs not priced |

Areas are rough courtyard sums **[E]**. A lower frequency always needs the bigger inductor: at 200 kHz the 7 mm parts saturate.

**The inductor for B, C and D:** XAL7070-682, 6.8 µH, 400 kHz. Peak 7.7 A with inductance 20 % low **[C]**, against 12.8 A **[D]**. RMS is about 5.6 A, against 6.8 A for a 20 °C rise **[D]**.

## Recommendation: B, if TI confirms supply

- **No reverse recovery,** which is the cause of today's problem.
- **Efficiency at 48 V and 5.5 A is about 96.8 %,** read off TI's curve for 400 kHz and a 4.7 µH inductor.
- **Temperature:** TI's board, 99 × 63 mm, shows a 54 °C hottest spot in a room near 23 °C, at 10 A and about 2.6 W of loss. That is about 30 °C of rise for slightly more loss than ours. On a 70 °C board that suggests about 100 °C, against a 135 °C case limit. Our board is smaller and more crowded, so it will run hotter than that **[E]**.
- **Input voltage:** 65 V working, 80 V transient (TI's board guide). Our eFuse cuts off near 59 V.

**What blocks it**

1. TI's product page says "preview", while the datasheet says "production data" (Rev. B, December 2026). No distributor stock was found. One search result gave $8.395, but it is old and unreliable.
2. The full datasheet is on request only. Current limit tolerance, thermal resistance and layout rules aren't public, so the design can't be finished yet.

**Backup: C.** Its datasheet is public and complete. At 2.4 W it rises about 45 °C with TI's board (18.6 °C/W) and about 80 °C on a JEDEC board (33.5 °C/W). From 70 °C that is 115 to 150 °C, against a 150 °C limit. So it needs cooling close to TI's board, which we haven't shown.

**Fallback only:** the custom 34 W module mode, which keeps the total under 60 W. It doesn't fix `Q1`'s heat.

## Next

1. Ask TI for the full datasheet, status, price and samples. This needs an account, so it is for Cam.
2. Lay out B in today's space, and check that C fits the same area.
3. Model the board's heat with the M.2 card above it, before choosing.

## Sources

- LMG708B0: TI SLVSK21B, and evaluation board guide SNVU947A
- LM70880: TI SNVSCD3
- LM5145: TI SNVSAI4B. CSD19537Q3: TI
- XAL7070 and XAL1010: Coilcraft
- BSZ070N08LS5 (option A): Infineon, 27 nC typical, 54 nC maximum at 100 A/µs. TI rates its FETs at 300 A/µs, so I doubled the figure.
- LTC7891 price: Analog Devices product page. EPC2306: EPC
