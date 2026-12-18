# nerv (85x56): status

**2026-12-17: schematic v1 written.** `nerv.loon` → `nerv.kicad_sch` via `./build.sh`: 351 parts, ERC 0 errors, 4 benign warnings (strapped flash and IMU pins, unused STOP_QN). Values from VALUES.md, locked with Cam. No layout yet.

## Changes from SCHEMATIC_PLAN.md
- **Input hot-swap:** TPS48111 (same part as the ports, already in the lib), not LM5069.
- **Always-on rail:** dropped TPS7A16. The LM5164 → TLV62569 chain stays up whenever 48 V or USB is present (~50 µA quiescent).
- **5 V OR:** two Schottkys (buck vs USB VBUS), not LM66100.
- **CAN:** MCP2562FD transceivers (v0.3's verified symbol), not TCAN1044V.
- **Black box:** W25Q128JV, 16 MB. A 64 MB part needs a new symbol.
- **Status LEDs:** 4 single LEDs on MCU pins. All new MCU roles reuse v0.3 GPIO/ADC pins; FDCAN, RMII, USB, I2C and SPI1 pins are unchanged from v0.3 (DS13313-checked).

## Open: verify before layout
- **Port back-to-back topology.** FET A on the G pin (INP_G = MCU cut) and FET B on PU/PD (EN). Check against the TPS48111 application figure (SLUSEE5E), and check that INP = 3V3 is right.
- **LM5122 compensation, RSLOPE, RCS and L.** First-pass values; calculate per SNVS954 §9.2.
- **TPS48111 thresholds.** EN/UVLO and VOS_SET reference (SLUSEE5E).
- **LM74700 65 V abs max** vs the SMBJ58A clamp (93.6 V).
- **Placeholders:**
  - RJ45 MagJack land and pinout (part not chosen)
  - ELRS module land
  - side-actuated button and side LED parts
  - fuse MPN and land
- **Footprints:** XT30 signal offsets (meter-check, shared with torc); XT90 signal-hole offsets.
- **Power button 10 s hard cut:** firmware only for now. A hardware push-button controller is open.
- **No OV cut-off on the input.** TVS + INA228 alert only.
- **Coverage gap:** `netcheck.py` reads literal `part`/`r`/`c` forms only. The function-generated port, CAN and LED blocks were spot-checked against the KiCad netlist by hand.
