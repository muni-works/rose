# TPS25751D (U12) configuration spec

**Not needed any more (2026-12-22): `U12` is off the board, USB-C is for data and service only. Kept for the record.**

Brought back from commit b97bff95 on 2026-12-22. **Parts about the BQ25713 are out of date:** that chip is gone, the charger is in hart's pack. The image isn't built or tested.

**Changed since then:**

| Setting | Was | Now | What it does |
|---|---|---|---|
| Over-voltage of the sink path | automatic, from the agreed voltage | 22 V, fixed | opens the path if a charger goes over it. Above 20 V + 5 % = 21 V, below what the weakest part there takes: 28 V for `U12` and `U19`, 30 V for `Q18` and `Q19`, 25 V for `C17` in hart's pack. TI's range is 5 to 24 V; its sheet gives no tolerance, so bench row 54 measures it |
| `C70`, `C71` | 330 pF | 220 pF | `U11` (TPD6S300A) adds 60 to 120 pF, `U12` takes 480 pF at most |

The module can still change these settings over I2C while it runs.

Source: TPS25751 SLVSH93A (PDF page numbers). The patch + Application Configuration is built in TI's
TPS25751 Application Customization Tool and written to U13 (24LC512, 0x50) on I2Cc. Register names below are the
tool's names; check them against the TPS25751 Technical Reference Manual when building the image.

## Boot / strap (verified)
| item | loon | datasheet | ok |
|---|---|---|---|
| ADCIN1 (pin 2) | tied PD_3V3 (LDO_3V3) | decoded 7 (Table 8-2, p.39) | yes |
| ADCIN2 (pin 3) | tied PD_1V5 (LDO_1V5) | decoded 5 (Table 8-2) | yes |
| boot mode | AlwaysEnableSink | 7/5 → **AlwaysEnableSink, I2C index #1** (Table 8-6, p.45) | yes |
| patch source | EEPROM on I2Cc | EEPROM 7-bit 0x50, ≥ 36 KB (§8.3.9.2 p.42, §8.4.1 p.44); 24LC512 = 64 KB, A2..A0 = GND | yes |

AlwaysEnableSink: sink path closes at once on any attach, PD off until the config is loaded, "used with an
external embedded controller ... [that] manages the battery charger" (Table 8-6) — matches this board (Orin
runs the BQ25713). NegotiateHighVoltage is not allowed with an EEPROM patch; SafeMode would keep the sink off
until the patch loads and is TI's recommendation for "PD controller manages the charger" — not our case.

**DESIGN.md is stale**: it still says SafeMode, ADCIN2 → GND and BQ25713 on I2Cc; OPEN.md item 9 still says
the BQ25713 is reachable only via the TPS25751 and dock does not charge. The loon is the current truth.

## I2C target address (I2Ct, Table 8-5 p.43)
| index | ADCIN1/ADCIN2 for AlwaysEnableSink | 7-bit address |
|---|---|---|
| **#1 (this board)** | 7 / 5 | **0x20** |
| #2 | 5 / 5 | 0x21 |
| #3 | 2 / 0 | 0x22 |
| #4 | 1 / 7 | 0x23 |

BQ25713 = 0x6B (SLUSD83C p.5). No clash with any index. Other loads on Orin I2C1 must also avoid 0x20–0x23
and 0x6B.

## Sink PDOs (Transmit Sink Capabilities)
| # | type | voltage | min V | max V | operating I | max I |
|---|---|---|---|---|---|---|
| 1 | fixed | 5 V | 4.75 V | 5.5 V | 3.0 A | 3.0 A |
| 2 | fixed | 9 V | 8.55 V | 9.9 V | 3.0 A | 3.0 A |
| 3 | fixed | 15 V | 14.25 V | 16.5 V | 3.0 A | 3.0 A |
| 4 | fixed | 20 V | 19.0 V | 22.0 V | 5.0 A | 5.0 A |

(min/max = ±5 %/+10 % for the Auto-Negotiate window.) PDO1 flags: Higher Capability = 1, Unconstrained Power =
0, USB Comm Capable = 0 (USB-C data goes to the module as device only, not PD-relevant), Dual-Role Data = 0.

## Auto Negotiate Sink
| field | value |
|---|---|
| Auto-negotiate | enabled, choose highest power (max voltage) PDO |
| Minimum power / Capability mismatch | 15 W; set Capability Mismatch if source < 15 W |
| Operating current in RDO | 3 A (PDO 1–3), 5 A (PDO 4) |
| 5 A request | only if the cable e-marker reports 5 A (the controller reads SOP' — CC caps 330 pF OK vs 200–480 pF, §6.4) |
| PPS | disabled (fixed PDOs only) |
| Give-back | off |

## Port / power path
| item | value | note |
|---|---|---|
| Port type | **Sink only** | PP5V pins 34/35 = GND (no source, no VCONN) |
| Sink path | **PPHV (internal, TPS25751D)** pins 20–22 → VBUS_PD | PP_EXT is the TPS25751S only (§8.3.3.2–3, p.32) |
| PPHV current | ≤ 5 A continuous (abs max 7 A, §6.1.2) | |
| PPHV OVP | **fixed, 22 V** (OVP4RCP), comparator setting 0 | by hand, not "auto from contract" (coordinator) |
| Dead-battery | AlwaysEnableSink (strap) | |
| VCONN | off | |
| BC1.2 | off | GPIO4/5 = GND |
| Liquid detection | **off** | GPIO4/LD1, GPIO5/LD2 tied GND (Table 5-1) |
| Alt modes / DisplayPort / USB4 | none | |
| Battery charger app (I2Cc) | **none / disabled** | see below |

## GPIO
| pin | function | loon |
|---|---|---|
| GPIO0–3, GPIO6, GPIO7, GPIO11 | unused | GND (Table 5-1 "tie to ground when unused") |
| GPIO4, GPIO5 | unused (no BC1.2, no LD) | GND |
| I2Ct_IRQ (GPIO10) | host IRQ to Orin, open drain | 10k to +1V8 |
| I2Cc_IRQ (GPIO12) | input, no device uses it | 10k to PD_3V3 (must not be GND, Table 5-1) |

Interrupt mask on I2Ct: PlugInsertOrRemoval, NewContractAsSnk, PowerStatusUpdate, Error/OVP, PatchLoaded.

## I2C arbitration
- **Bus A — Orin I2C1 (PD_SCL/PD_SDA, 2.2k to +3V3):** one master, the Orin. Targets: TPS25751 I2Ct (0x20)
  and BQ25713 (0x6B). Both ≤ 400 kHz; TPS25751 stretches the clock (§8.3.11.1.1), the Orin driver must allow
  it. TPS25751 I2Ct is target-only; it never drives this bus as a master.
- **Bus B — TPS25751 I2Cc (PDC_SCL/PDC_SDA, 2.2k to LDO_3V3 per Table 8-4 p.42):** TPS25751 is the only
  controller ("Multi-controller configuration is not supported"). Only target: EEPROM U13 at 0x50. Not connected
  to the Orin or the BQ25713.
- **What the TPS25751 must NOT do:** in the config tool leave the **I2C controller / battery-charger
  configuration empty** (no BQ25713 entry, no "charger control", no I2Cc event-triggered writes). The
  datasheet lists BQ25713 as a supported charger (p.1); enabling it would make the PD controller try to write
  IIN/charge registers on I2Cc, where no charger exists (harmless NACKs) — or, worse, if someone later moves the
  BQ25713 to I2Cc, two hosts would program it. The Orin alone writes IIN_HOST (see COMP.md).

## Problems found against the datasheet
1. **CPPHV too small**: §6.4 Recommended Capacitance gives CPPHV 47 µF nom (≤ 100 µF). VBUS_PD has only C76
   10 µF (plus C96 10 µF after the LM74700). Add ~47 µF 35 V (polymer or 2 × 22 µF 1210) on VBUS_PD.
2. **VIN_3V3 bypass**: §6.4 CVIN_3V3 min 5 µF, nom 10 µF. Pin 38 has only C77 100 nF. Add 10 µF 6.3 V.
3. **Dead-battery inrush/limit**: AlwaysEnableSink closes PPHV on any source, including a 500 mA default-USB
   port, and the BQ25713 starts at 3.25 A IIN (SLUSD83C p.25) capped only by ILIM_HIZ 5 A. With a flat pack and
   the Orin not booted, nothing lowers IIN. Mitigate: lower ILIM_HIZ to ~1.5 A by default (R72/R73) and let the
   Orin raise IIN_HOST? (ILIM_HIZ caps the register, so that also caps PD charging) — or rely on the BQ25713
   VINDPM (InputVoltage reg 0x0B/0x0A, 64 mV LSB) to pull back on a weak source (check its POR default). Needs a decision.
4. LDO_1V5 C73 4.7 µF vs min 4.5 µF (§6.4): fine, but no headroom; 10 µF is safer.
5. Docs stale (DESIGN.md boot mode / I2Cc, OPEN.md #9), see above.
