# nerv 85x56: schematic plan (draft 2026-12-17)

Draft block list and part picks for SPEC.md. Values marked TBD need Cam or a calc before the loon is written. Every 48 V part is rated ≥ 60 V; the TVS must not conduct in torc's 52.5–55 V brake band.

## Key finding: CAN count
The STM32H723 has **3 FDCAN**, but the spec needs **6 buses**: 4 limbs, neck, and hart. The plan:

| Bus | Controller |
|---|---|
| 3 of the limb/neck buses | the H723's on-chip FDCAN, each with a TCAN1044V |
| the other 2 limb/neck buses + hart | 3× MCP251863 (CAN-FD controller and transceiver in one package) on one SPI bus, with an INT line each |

Classic CAN at 1 Mbit/s fits easily. The 120 Ω terminations at the board are fitted on all 6 buses.

## Blocks
| # | Block | Parts (pick) | Notes |
|---|---|---|---|
| 1 | Pack in | XT90PW(2+2)-M.G.Y → fuse (TBD A) → LM74800 ideal diode (reverse polarity) → LM5069 hot-swap + FET (inrush timer sized for 5 torcs' input caps) | Must work with no CAN on the pack |
| 2 | Bus monitor | INA228 + shunt | V, I, energy |
| 3 | Clamp + bulk | SMBJ58A (64.4 V min breakdown) + bulk | Clear of the 55 V brake band |
| 4 | Port power ×5 | per port: TPS48111 (100 V, IMON current monitor) driving back-to-back FETs + shunt | The neck port gets a lower limit. Limits TBD |
| 5 | Second-path cut ×5 | the second FET of each pair has its gate pulled low by the safety MCU and STOP latch, through a path separate from the TPS48111 EN | Cuts a port whose primary FET fails short |
| 6 | STOP latch | 74LVC1G74 on the always-on rail; STOP button sets it; it gates all port ENs and second-path cuts | No firmware in the path. Reset by power long press, or by the MCU once safe |
| 7 | Always-on | TPS7A16 (60 V, 5 µA Iq) → 3V3_AON for the MCU, latch and EEPROM | ~1 mA asleep |
| 8 | Logic 5 V | LM5164 48 → 5 V; LM66100 ideal-OR with USB VBUS | USB alone powers the logic side, with 48 V off |
| 9 | 3V3 | TLV62569 from 5 V | Main logic rail |
| 10 | MCU | STM32H723VGT6 LQFP-100 + HSE crystal + SWD pads | Safety MCU |
| 11 | Ethernet | RMII → LAN8742A (100BASE-TX, MAC PTP on the H723) | 1000BASE-T would need RGMII, which the H723 lacks, so 100BASE-TX it is |
| 12 | PoE PSE | LM5155 boost 36–50 → 54 V (~2 A), TPS23881 802.3bt Type 4 (2 channels ganged, 4-pair) + FETs + sense Rs; RJ45 with 4-pair 90 W PoE magnetics (part TBD) | ~5–8 W heat, through a back-side pad under the boost |
| 13 | CAN | 3× TCAN1044V + 3× MCP251863 | See the key finding above |
| 14 | ELRS | ELRS 2.4 GHz receiver module on a UART, U.FL out | Module part TBD (solder-down) |
| 15 | Black box | W25Q512JV (64 MB) on QSPI | Exposed as USB MSC |
| 16 | IMU | ISM330DHCX near the board centre, axes in silk | |
| 17 | Board ID | 24AA02E48 EEPROM | SN, rev, cal |
| 18 | USB-C | 5.1 k CC pull-downs, USBLC6 ESD | Device only |
| 19 | UI | power / mode / pair right-angle side tact switches, STOP (recessed red), edge LEDs | Top-edge u ranges per SPEC |
| 20 | Back | aux header (UART, I²C, GPIO, 3V3), back-panel header (DNP) | |

## Open (need a value or a decision)
- Pack fuse rating, and each port's eFuse limits (limb and neck).
- The PoE RJ45 part (4-pair, 90 W rated).
- The ELRS module part.
- hart XT90 signal-pin H/L.
