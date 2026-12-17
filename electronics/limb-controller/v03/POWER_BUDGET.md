# nerv v0.3 power budget (S9)

**Status: paper estimate. Bench-verify.** Currents are worst-case planning figures, rounded up, from the usual datasheet operating figures. Each one still needs reading against the cited datasheet table (marked "ds?") or measuring on the bench. Loads come from the schematic netlist (`kicad-cli sch export netlist`), rail by rail.

## +3V3 (U8 TLV62569, 5 V → 3.3 V, 2 A rated)

| load | ref | budget mA | note |
|---|---|---|---|
| STM32H723VGT6 at 550 MHz, peripherals on | U10 (+ VDDA) | 250 | ds? DS13313 run-mode table |
| LAN8742A PHY, 100BASE-TX (VDDIO + VDDA) | U15 | 60 | ds? |
| MCP251863 (controller side) | U18 | 15 | ds? |
| MCP2562FD ×3, VIO only | U11–U13 | 3 | ds? |
| ISOUSB211, side 1 | U27 | 20 | ds? |
| ISM330DHCX IMU | U16 | 2 | |
| INA228, TPS3430, TLV7031 ×2, LVC logic ×4, PHY/status LEDs | U2–U5, U24–U26, U30, LEDs | 15 | |
| TPS26750 PD controller (DNP) | U22 | 10 | only with the PD block |
| **total** | | **≈ 375** | **19% of 2 A** |

## +5V (U7 LM5164, VIN 7–58 V → 5 V, 1 A rated)

| load | ref | budget mA | note |
|---|---|---|---|
| U8 input (375 mA × 3.3 / 5 / 0.85) | U8 | 290 | |
| MCP2562FD ×3, dominant | U11–U13 | 3 × 60 = 180 | ds? (worst case: all buses dominant) |
| MCP251863 transceiver, dominant | U18 | 60 | ds? |
| hat +5V (2 DF40 pins) | J20 | **0–600** | hat's draw is not specified. 600 = 2 pins × 0.3 A DF40 contact rating (ds? Hirose) |
| **total** | | **530 without the hat; up to 1130 with the hat at the connector limit** | |

**Finding:** with a hat drawing more than about **0.45 A** from +5V, the LM5164 (1 A) is over budget. The hat contract must cap hat +5V at ≤ 0.4 A, or the hat must take its logic power from VHAT (VBAT through F1) instead. Proposal: cap hat +5V at 0.4 A in the hat spec (nx-hat). Pending Cam.

## Other rails

| rail | source | load | budget | margin |
|---|---|---|---|---|
| VSERVO | U29 TPS16630 eFuse from VIN, OVP ~12.8 V | servo chain on J19 | ILIM set by R106 (value open, OPEN.md) | J19 JST EH is rated 3 A per contact (ds?); set ILIM ≤ 3 A |
| VHAT | VIN through F1 PTC | hat (40–50 W at 36 V ≈ 1.4 A) | F1 rating open (OPEN.md) | 4 DF40 pins × 0.3 A = 1.2 A < 1.4 A. **Finding: VHAT is over the connector contact rating for a 50 W hat.** Either use more pins or cap the hat at ~35 W at 36 V |
| ISO_V3P3 / ISO side | J12 USB VBUS through ISOUSB211's LDO | isolator side 2 | ~20 mA | fine |
| VIN / VBUS | battery | motors (bus A RS04 ×n), brake | 45 A breaker (RS1, TPS48111) | the copper budget is hc_strip / S3 |

## Bench list
- Measure +3V3 and +5V at idle, 550 MHz full load, all CAN buses dominant.
- Measure LM5164 temperature at 0.6 A out from a 12S (50 V) input.
- Confirm the hat's +5V and VHAT draw against the caps above.
