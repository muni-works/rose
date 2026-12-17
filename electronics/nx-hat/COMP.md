# nx-hat compensation and charger input limit

Sources: LM5145 SNVSAI4B, BQ25713 SLUSD83C (PDF page numbers). Loop numbers checked with a small-signal model
(power stage + Table 9-3 Type-III compensator, kFF = 15) at VIN-independent gain (line feedforward).

## 1. LM5145 (U3), 9–58 V → 12 V / 5 A, 300 kHz, L1 15 µH

### Control scheme
LM5145 is **voltage mode with line feedforward**: COMP→SW-node gain is held at kFF = VIN/VRAMP = 15 V/V
(Electrical Characteristics, p.9; §9.1.3 p.32). So the loop does not move with VIN (9–58 V), only in dropout
below ~13 V. The datasheet compensator is **Type III** (Table 9-2, p.31): RC1/CC1/CC2 around the EA plus a
series RC2–CC3 across the upper divider resistor RFB1. The current loon net (R15 10k / C11 22n / C12 100p, no
CC3) is Type II; the model gives **PM ≈ 0–13°, fc ≈ 6.5 kHz** with it. Must change.

### Output capacitors
| ref | part | C nominal | C eff @ 12 V | ESR |
|---|---|---|---|---|
| C20–C23 (keep) | 22 µF 25 V X7R 1210 (e.g. GRM32ER71E226KE15) | 4 × 22 µF | ~4 × 9 µF = 36 µF | ~3 mΩ each |
| C27 (new) | 47 µF 25 V OS-CON polymer, Panasonic 25SVPF47M class (6.3×6 mm) | 47 µF | 47 µF | ≤ 30 mΩ (check final PN) |

Cout ≈ 83 µF. fo = 1/(2π√(L·Cout)) = **4.5 kHz**. Polymer ESR zero fESR = 1/(2π·30 mΩ·47 µF) = **113 kHz**.
Ripple (Eq 9, p.27): ΔIL 2.1 A at 58 V → ΔV ≈ 2.1/(8·300k·83µ) + ESR share ≈ 11 mV + <20 mV. Fine.

### Design (Eq 15–16 p.33, Table 9-4 p.34)
Placement per p.34: ωz1 = 0.5·ωo, ωz2 = ωo, ωp1 = ωsw/2, ωp2 = ωESR.

| step | equation | value |
|---|---|---|
| fc target | fsw/10 (p.34: 1/10–1/5 fsw) | 30 kHz |
| Kmid | Eq 16: (fc/fo)/kFF = (30/4.5)/15 | 0.45 |
| RC1 | Table 9-4: Kmid·RFB1 = 0.45·140k | 63.4 kΩ |
| CC1 | 2/(ωo·RC1) | 1.14 nF → **1.2 nF** |
| CC2 | 1/(ωp1·RC1), ωp1 = π·300 kHz | 16.7 pF → **15 pF** |
| CC3 | 1/(ωo·RFB1) | 258 pF → **270 pF** |
| RC2 | 1/(ωESR·CC3) | 5.2 kΩ → **5.23 kΩ** |

### Result (model)
| case | fc | phase margin | gain margin |
|---|---|---|---|
| 5 A, caps as above | 33.5 kHz | **63°** | 22 dB (f-180 ≈ 210 kHz) |
| 0.5 A | 33.6 kHz | 62° | 22 dB |
| MLCC derated to 6 µF each | 38.7 kHz | 63° | 22 dB |
| polymer ESR 15 mΩ | 32.8 kHz | 59° | 23 dB |

Datasheet target 50–70° (p.34). Verify on the bench with a loop injection across a 10–50 Ω resistor in series
with R13 (or with the TI quickstart calculator).

### LM5145 value table
| ref | net / position | old | new |
|---|---|---|---|
| R15 (RC1) | WB_COMP – WB_CZ | 10k | **63.4k** |
| C11 (CC1) | WB_CZ – WB_FB | 22n | **1.2n** C0G |
| C12 (CC2) | WB_COMP – WB_FB | 100p | **15p** C0G |
| R18 (RC2) new | V12 – WB_RC3 | — | **5.23k** |
| C28 (CC3) new | WB_RC3 – WB_FB | — | **270p** C0G |
| C27 new | V12 – GND | — | **47 µF 25 V polymer** (25SVPF47M class, ≤30 mΩ) |
| R13 / R14 | divider | 140k / 10k | unchanged (RFB1 = 140k is in the design) |

(Ref names R18/C27/C28 and net WB_RC3 were free in the loon at time of writing.)

## 2. BQ25713 (U14)

### COMP1 / COMP2
The datasheet has **no per-inductor/per-frequency table** for COMP1/COMP2; the pin table (p.7, pins 16/17) says
"Refer to BQ2571X EVM schematic". The one set of values in the datasheet is **Figure 10-1 Application Diagram,
§10.2 p.73** (BQ2571xEVM-017, 2.2 µH, 800 kHz default PWM_FREQ — REG0x01[1], p.38 recommends 800 kHz for
2.2/3.3 µH). Our IADPT 137k = 2.2 µH, same as the EVM, so copy it:

- COMP1: 33 pF to GND ∥ (40.2 kΩ + 1800 pF to GND)
- COMP2: 15 pF to GND ∥ (10 kΩ + 680 pF to GND)

| ref | position | old | new |
|---|---|---|---|
| R80 | CHG_C1 – CHG_C1R | 33k | **40.2k** |
| C84 | CHG_C1R – GND | 1n | **1800p** C0G |
| C29 new | CHG_C1 – GND | — | **33p** C0G |
| R81 | CHG_C2 – CHG_C2R | 33k | **10k** |
| C85 | CHG_C2R – GND | 1n | **680p** C0G |
| C97 new | CHG_C2 – GND | — | **15p** C0G |

Output side (p.75): LC resonance should be 10–20 kHz; ≥ 50 µF effective on VSYS, 7 × 10 µF 0603 at the Q3/Q4
half-bridge. Check VSYS_CHG cap count in the loon against that (not changed here).

### Input current limit (IIN_HOST)
- I2C 7-bit address **0x6B** (8-bit D6h; Device Comparison Table p.5, §9.5.1 p.32). BQ25713**B** is 0x6A — order
  the non-B part.
- Register **IIN_HOST, 0x0F/0x0E** (Table 9-29/9-30, p.62), with RAC = 10 mΩ (R70). Value lives in **0x0F
  bits 6:0, LSB 50 mA** (bit 6 = 3200 mA … bit 0 = 50 mA); 0x0E is reserved. Word write to 0x0E = code << 8.
  Range 50–6400 mA. POR 0x41 (3.25 A); after CHRG_OK the charger sets 3.25 A (p.25).
- Effective limit = min(IIN_HOST, ILIM_HIZ pin). ILIM_HIZ 100k/100k = 5.0 A cap, so codes above 5 A do nothing.
- Electrical Characteristics, input current regulation accuracy rows: regulation sits ~100 mA below code (0x3C → 2.9 A typ, 0x50 → 3.9 A typ), so
  programming the contract current is safe.

| source | condition | IIN target | 0x0F code | word to 0x0E |
|---|---|---|---|---|
| PD 5 V / 3 A | contract 3 A (or Type-C 3.0 A Rp) | 3.00 A | 0x3C | 0x3C00 |
| PD 5 V, Type-C 1.5 A Rp | no contract | 1.50 A | 0x1E | 0x1E00 |
| PD 5 V default USB | Rp default | 0.50 A | 0x0A | 0x0A00 |
| PD 9 V / 3 A | | 3.00 A | 0x3C | 0x3C00 |
| PD 15 V / 3 A | | 3.00 A | 0x3C | 0x3C00 |
| PD 20 V / 3 A (no e-marker) | | 3.00 A | 0x3C | 0x3C00 |
| PD 20 V / 5 A (e-marked) | | 5.00 A (pin-capped) | 0x64 | 0x6400 |
| dock (V12) static default | | 1.00 A | 0x14 | 0x1400 |
| dock (V12) tracked | firmware | 4.5 A − Isys(12 V) | — | — |

General rule: IIN_HOST = operating current of the active contract read from the TPS25751 (PD_STATUS / active
RDO), not the maximum PDO current.

**Dock budget.** V12 is good for 5 A (ILIM ~7 A peak). V12 also feeds VSYS_OR directly (U-LM74700 ideal-diode
OR), and through the charger whenever VSYS_CHG > 12 V (pack > 12 V). The whole system (Orin NX ~40 W on
+5V_MOD, +5V peripherals, NVMe) is ~55 W ≈ 4.6–4.8 A at 12 V worst case, so there is almost no static room for
charging. Default 1.0 A (12 W) keeps a full-load system plus charger at ~5.8 A worst case — still over 5 A at
absolute full load, so firmware must track: IIN_HOST = clamp(4.5 A − P_sys/12 V, 0.1 A, 3 A), where P_sys comes
from the module's own rail monitor. With the charger's input limit active the charger supplies the system load
first, so a short overshoot only reduces charge current.

**Which limit applies.** VBUS_PD and V12 are diode-ORed into CHG_VIN; the higher voltage wins. PD at 5 V or
9 V loses to the 12 V dock. Firmware: if DOCK_PGOOD and PD contract voltage < 12 V → dock limit; if PD ≥ 15 V
and dock present → PD limit (PD supplies); if unsure, use min(PD limit, dock limit).
