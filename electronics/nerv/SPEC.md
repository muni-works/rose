# nerv: spinal cord (spec, updated 2026-12-20)

Replaces nerv v0.3 (`electronics/limb-controller/v03`, retired). Outline, holes and art: [../STANDARD.md](../STANDARD.md).
No compute module: the brain is [nogn](../nogn/SPEC.md), reached over 100BASE-T1 + CAN-FD through the neck chuk (Cam 2026-12-18; was PoE). Companion operator panel HAT is `klik` (85 × 56 mm, stacking directly over `nerv`).

## Job
Power entry and distribution, safety (hardware stop, reflexes, limp/hold while nogn is away), the actuator CAN buses, and the head's fused 48 V feed.

## Outline & Stackup
- **85 × 72 mm** since 2026-12-22 (mini; the older files in this folder are still 85 × 56 mm). Two corner holes still shared with klik (shares M3 corner mounting holes `H1`–`H4` with `klik` HAT at 4 mm corner radii; 15.0 mm M3 standoffs, 14.0 mm fallback).
- **8-layer JLCPCB controlled-impedance stackup (`JLC08161H-3313`, 1.6 mm):** `F.Cu` (35 µm) / PP-3313 (0.099 mm, εr 4.05) / `In1.Cu` (`GND` plane, 15.2 µm) / Core (0.200 mm, εr 4.6) / `In2.Cu` (signal, 15.2 µm) / PP-2116 (0.200 mm, εr 4.16) / `In3.Cu` (`VBUS48` plane, 15.2 µm) / Core (0.450 mm, εr 4.6) / `In4.Cu` (`+3V3` plane, 15.2 µm) / PP-2116 (0.200 mm, εr 4.16) / `In5.Cu` (signal, 15.2 µm) / Core (0.200 mm, εr 4.6) / `In6.Cu` (signal, 15.2 µm) / PP-3313 (0.099 mm, εr 4.05) / `B.Cu` (35 µm). Finish: matte-black solder mask, ENIG.
- **JLCPCB 8L DRC rules (`nerv_card_fin.kicad_pro`):** min track/clearance 0.10 mm, min via 0.35 mm / 0.15 mm drill (0.10 mm annular ring), min hole-to-hole 0.254 mm, min hole clearance 0.19 mm, HV netclass clearance 0.20 mm (outer HV copper pours kept ≥ 0.52 mm).

## Connectors & Operator Panel
**klik (badj) is not on the mini any more** (Cam 2026-12-22). `J7`, `Q51`, `R178`, `R179` and `R66` go with the next circuit version, together with the new input breaker; the Loon file still has them. `J4` (stop) and `J5` (kore's panel with the power button) stay. The klik lines below only hold for the full-size robot and today's file.

**Cover over the 48 V side: required before anybody works on this board with power on** (coordinator 2026-12-22). klik used to cover it. Not conductive, flame-retardant, and it must let air reach the input breaker and the port transistors. rose draws it.
- **Battery input (`J1`):** `XT90PW(2+2)-M` on `F.Cu` (Pin 1 `+48V / VIN_RAW` on the right seen from above with the mating face pointing away, Pin 2 `GND`; checked against the Amass sheet p. 3 and KiCad's XT90PW-M. A2 and the first A3 had + and - reversed. Pin 3 `HART_CANL` in the 0.65 mm hole, Pin 4 `HART_CANH` in the 4.55 mm hole, agreed with hart. No CAN ground pin: hart joins its CAN ground to P- in the pack plug). Input fuse `F1` (`0456040.DR`, 40 A) placed at `(42.93, 24.00)` mm with > 1.0 mm mechanical clearance to `J1`.
- **Actuator ports (`J11`–`J14`):** 4× `XT30PW(2+2)-M` on left/right edges. Pin 1 `VBUS48`, Pin 2 `GND`, Pin 3 `CAN_L` (1.23 mm hole), Pin 4 `CAN_H` (3.23 mm hole, the contact nearest the board). This is RobStride's order (RS02 manual 260713 p. 11). A2 and the first A3 had CAN_H and CAN_L swapped.
- **Which limb goes where (mini, *proposed* 2026-12-22):** `J11` left arm, `J12` left leg, `J13` right leg, `J14` right arm. The waist has its own port 7 (`J20`, back, Micro-Fit: 1 48V, 2 GND, 3 CANH, 4 CANL) and shares `J11`'s CAN bus. `J14` hangs on the shared SPI bus, so it gets the limb the robot can best do without.
- **Brake board:** `J17` power, `J18` signals (JST GH-11, back): 1-4 limb ports 1-4, 5 neck port, each **divided by 21** (2.53 V at 53.2 V, 4.5 V at 93.6 V, 8.5 V with one resistor shorted), 6 GND, 7 BRK_OK, 8 BRK_STAT, 9 BRK_TEST, 10 and 11 GND.
- **Neck port (`J15`):** 12-way Molex Nano-Fit right angle (1053141112), 3 A, fed by Port 5. Pins: 1 48V, 2 GND, 3 CANH, 4 EN, 5 SEAT1, 6 T1_P, 7 48V, 8 GND, 9 CANL, 10 ESTOP, 11 SEAT2, 12 T1_N (n sits across from n+6; shared with `nogn` J800 and `gryp`). **Not hot-pluggable: don't connect or disconnect with 48 V on.** 48 V is off unless the head is seated, decided in hardware. See `VALUES.md`.
- **USB-C (`J3`):** logic-only +5 V bench/flashing/black-box supply, through `U28`. nerv doesn't arm while USB power is present, and sits down if it appears (2026-12-22).
- **Stop button (`J4`):** JST GH-4 on the back: 1 STOP2_RET, 2 STOP_NC, 3 STOP2_NC, 4 GND. Nothing else goes on it. See `FIRMWARE.md`.
- **SWD (`J6`):** Tag-Connect `TC2030-IDC-NL` on `F.Cu`, silkscreened `"TC2030 SWD (front)"`.
- **Parallel `klik` v0.1 HAT stacking header (`J7`) & cable header (`J5`):**
  - `J7`: Samtec `ESW-104-12-x-D` (2×4 2.54 mm THT vertical female, 11.05 mm body, 1.00 mm drill / 1.45 mm pad) on `F.Cu`, horizontal 4 columns (`+X`) × 2 rows (`+Y`), Pin 1 at `(73.50, 9.00)` mm. Shares every panel signal with `J5` (JST GH-10) **except the stop contact**. **The real E-stop button goes on `J4` only; `J7` is an extra stop input, never the only one** (coordinator 2026-12-22). Silkscreen: `E-STOP HERE` at `J4`, `EXTRA STOP ONLY. NO HAT: SHUNT 1-2` at `J7`.
  - `J5` = panel, JST GH-8: 1 +5V (0.4 A limit, `U56`), 2 GND, 3 SDA, 4 SCL (buffered, `U57`), 5 GND, 6 ARM_STAT, 7 open, 8 BTN_PWR. **No stop contact.** Both older GH-10 pinouts are withdrawn: don't build them.
  - **Open requirement** (coordinator 2026-12-22): before the robot walks without the overhead support, a press of the power button while running must do nothing (circuit drawn, not signed or tested), and the brake board must read every port's output, the waist included.
  - **Cam-approved `klik` v0.1 pinout (`J7` Pins 1–8):**
    1. `GND` (Pin 1)
    2. `STOP7_NC` (Pin 2, through `Q51`; the text below described the old shared circuit) — **normally-closed fail-safe** (closed to `GND` = RUN; open/unplugged = STOP). Inverted via `Q7` (`2N7002`) + `R90` (`100k` pull-up to `+3V3`) → `STOP_PRE`. Bench shunt across Pins 1–2 (`SHUNT 1-2 / RUN w/o klik` in silkscreen) allows running `nerv` standalone without `klik`.
    3. `BTN_PWR` (Pin 3) — passive bypass of `klik` MCU.
    4. `+5V` (Pin 4) — about 5.0 V from `U28`. The converter `U5` gives 1 A and `U58` limits at 1.8-2.2 A for **everything** on 5 V; the budget for a HAT is still open, so don't count on 500 mA.
    5. `I2C_SDA` (Pin 5) — shared I²C bus (`R30` 2.2 kΩ pull-up on `nerv`; existing `nerv` addresses: `0x40` INA228, `0x50` 24AA02E48).
    6. `I2C_SCL` (Pin 6) — shared I²C bus (`R29` 2.2 kΩ pull-up on `nerv`).
    7. `PANEL_INT` (Pin 7) — pulled up by `R66`, not read since 2026-12-22.
    8. `ARM_STAT` (Pin 8) — **hardware-direct passive bypass** of `klik` MCU, driven from `U4` (`SN74AUP1G74`) pin 3 (`STOP_Q`) through `R68` (1k).

## Power & Safety Notes
- Pack in: 12S `hart` (36–50.4 V) or any third-party 48 V source with no CAN (bench supply).
- Input chain: `F1` (40 A fuse) → `D1` (`SMBJ58CA` bidirectional 58 V TVS, ±93.6 V clamp) → `U1` (`LM5050Q1MK-1/NOPB`, 100 V abs max ideal-diode controller, `R1` 100 Ω + `C2` 100 nF 100 V `VS` RC filter, `D10` `BAV21WS-7-F` 250 V reverse-polarity GND blocking diode) + `Q1` (`IPT015N10N5`) → `RS1` (`WSK25121L000FEA`, 1 mΩ since rev A3) / `U2` (`INA228` V/I/energy) → `TPS48111` input hot-swap (`Q2`/`Q3` + pre-charge `Q4` `PSMN5R5-100YSF` / `R10` `CRGP2512F47R`) → `In3.Cu` `VBUS48` plane (`C7` `47 µF 100 V` `RVT2A470M1010` bulk aluminum electrolytic, 10 × 10.2 mm) → 5× `TPS48111` per-port eFuses (`Q11`–`Q15`/`Q21`–`Q25` `PSMN5R5-100YSF`, `RS11`–`RS14` `WSK25122L000FEA`, `RS15` `WSK2512R0250FEA`, `P1_SRC`–`P5_SRC` and `P1_SH`–`P5_SH` high-current copper pours + multi-via stitching).
- **klik must not have a button that looks like a stop** (coordinator 2026-12-22, condition from audit) if its contact doesn't stop the robot. The stop button is the one on `J4`. Pin 2 is still wired as approved by Cam; removing it isn't decided.
- Hardware STOP latch (`U4` `SN74AUP1G74`): cuts whole-bus hot-swap EN (`D9`) and all 5 port ENs with zero firmware in the path; `STOP_NC` fail-safe trips automatically if `klik` is unplugged or a cable breaks.

## Control
- STM32H723: Ethernet MAC with PTP (RMII to `DP83TC812R-Q1` 100BASE-T1 leader, `L4` `DLW43MH201XK2L` CMC verified Pins 1–2 / 4–3), 5× CAN (4 limbs + neck; 1 Mbit/s classic CAN, 120 Ω on board; ports 1–3 on the H723 FDCANs, ports 4/5 on SPI `MCP2518FD` + `TCAN1044AV` since rev A3), `hart` CAN on `J1` signal pins (also SPI `MCP2518FD` + `TCAN1044AV`) (250 kbit/s Daly protocol, optional), onboard IMU (`ISM330DHCX`, `U26`, on its own SPI3 bus and nerv's own 3.3 V, so it works with the head off), `W25Q128JVSIQ` black-box flash, external receiver/telemetry via `J4` UART4 (onboard ELRS module `M1` omitted on rev A1).

## Fab
Conformal coat (keep out of connectors/buttons/J7/J6). XT30PW(2+2) consigned to CircuitHub (Cam handles it). No upload, quote, or order without Cam's go.

**One nerv per max pack.** Two max packs in parallel are not allowed until there is a fuse rated for that fault current (up to about 2,400 A, calculated).
