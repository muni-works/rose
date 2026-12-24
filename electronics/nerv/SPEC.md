# nerv: spinal cord (spec, partly outdated)

**Most of this page still describes the old 85 x 56 mm board (`klik`, `hart`, Ethernet, five ports). Corrected on 2026-12-24: the paragraph on the computer, `J11` to `J14`, the neck, and Control. For everything else [STATUS.md](STATUS.md) and `nerv.loon` count, not this page.**

Replaces nerv v0.3 (`electronics/limb-controller/v03`, retired). Outline, holes and art: [../STANDARD.md](../STANDARD.md).
No compute module: the computer is a bought Jetson dev kit in the head. Its data goes over USB-C (`J3`), the only data plug this board has for it, its power from the head's own battery, which a bought module behind `J2` charges. **No Ethernet, no neck CAN, no `hart` CAN, no operator panel plug.**

## Job
Power entry and distribution, safety (hardware stop, reflexes, limp/hold while nogn is away), the actuator CAN buses, and the head's fused 48 V feed.

## Outline & Stackup
- **85 × 56 mm** credit-card form factor (shares M3 corner mounting holes `H1`–`H4` with `klik` HAT at 4 mm corner radii; 15.0 mm M3 standoffs, 14.0 mm fallback).
- **8-layer JLCPCB controlled-impedance stackup (`JLC08161H-3313`, 1.6 mm):** `F.Cu` (35 µm) / PP-3313 (0.099 mm, εr 4.05) / `In1.Cu` (`GND` plane, 15.2 µm) / Core (0.200 mm, εr 4.6) / `In2.Cu` (signal, 15.2 µm) / PP-2116 (0.200 mm, εr 4.16) / `In3.Cu` (`VBUS48` plane, 15.2 µm) / Core (0.450 mm, εr 4.6) / `In4.Cu` (`+3V3` plane, 15.2 µm) / PP-2116 (0.200 mm, εr 4.16) / `In5.Cu` (signal, 15.2 µm) / Core (0.200 mm, εr 4.6) / `In6.Cu` (signal, 15.2 µm) / PP-3313 (0.099 mm, εr 4.05) / `B.Cu` (35 µm). Finish: matte-black solder mask, ENIG.
- **JLCPCB 8L DRC rules (`nerv_card_fin.kicad_pro`):** min track/clearance 0.10 mm, min via 0.35 mm / 0.15 mm drill (0.10 mm annular ring), min hole-to-hole 0.254 mm, min hole clearance 0.19 mm, HV netclass clearance 0.20 mm (outer HV copper pours kept ≥ 0.52 mm).

## Connectors & Operator Panel (`klik` v0.1 HAT)
- **Battery input (`J1`):** `XT90PW(2+2)-M` on `F.Cu` (pinout verified against `hart`: Pin 1 `+48V / VIN_RAW`, Pin 2 `GND`, Pin 3 `HART_CANH` [0.65 mm hole], Pin 4 `HART_CANL` [4.65 mm hole]). Input fuse `F1` (`0456040.DR`, 40 A) placed at `(42.93, 24.00)` mm with > 1.0 mm mechanical clearance to `J1`.
- **Actuator ports (`J11`–`J14`):** 4× `XT30PW(2+2)-M` on left/right edges (pinout verified against `torc`: Pin 1 `VBUS48`, Pin 2 `GND`, Pin 3 `CAN_L`, Pin 4 `CAN_H`; corrected 2026-12-24).
- **Neck:** no port of its own on the first robot's board (`J15` is gone). Its motors' plus shares `J13`, the head has its own battery, charged by a bought 48 V to 16.8 V module behind `J2`, and the head has no stop contact.
- **USB-C (`J3`):** logic-only +5 V bench/flashing/black-box supply (OR'd with buck `+5V` via Schottky diodes `D4`/`D5`).
- **Aux I/O (`J4`):** JST GH-4 (`SM04B-GHS-TB`) on `B.Cu` (`+5V, GND, UART4_TX, UART4_RX`), oriented outward toward the board edge (low-profile height ~2.9 mm on back side, clear of chassis ribs; suitable for an external ELRS or telemetry receiver).
- **SWD (`J6`):** Tag-Connect `TC2030-IDC-NL` on `F.Cu`, silkscreened `"TC2030 SWD (front)"`.
- **Parallel `klik` v0.1 HAT stacking header (`J7`) & cable header (`J5`):**
  - `J7`: Samtec `ESW-104-12-x-D` (2×4 2.54 mm THT vertical female, 11.05 mm body, 1.00 mm drill / 1.45 mm pad) on `F.Cu`, horizontal 4 columns (`+X`) × 2 rows (`+Y`), Pin 1 at `(73.50, 9.00)` mm. Wired 1:1 in parallel with `J5` (`PANEL` JST GH-8) so either a stacked `klik` HAT or a cabled panel works identically.
  - **Cam-approved `klik` v0.1 pinout (`J5` Pins 1–8 / `J7` Pins 1–8):**
    1. `GND` (Pin 1)
    2. `STOP_NC` (Pin 2) — **normally-closed fail-safe** (closed to `GND` = RUN; open/unplugged = STOP). Inverted via `Q7` (`2N7002`) + `R90` (`100k` pull-up to `+3V3`) → `STOP_PRE`. Bench shunt across Pins 1–2 (`SHUNT 1-2 / RUN w/o klik` in silkscreen) allows running `nerv` standalone without `klik`.
    3. `BTN_PWR` (Pin 3) — passive bypass of `klik` MCU.
    4. `+5V` (Pin 4) — ~4.7 V after `D4`/`D5` Schottky OR-diode (~500 mA headroom from `LM5164`).
    5. `I2C_SDA` (Pin 5) — shared I²C bus (`R30` 2.2 kΩ pull-up on `nerv`; existing `nerv` addresses: `0x40` INA228, `0x50` 24AA02E48).
    6. `I2C_SCL` (Pin 6) — shared I²C bus (`R29` 2.2 kΩ pull-up on `nerv`).
    7. `PANEL_INT` (Pin 7) — interrupt to STM32H723 pin 78 (`R66` 10 kΩ pull-up).
    8. `ARM_STAT` (Pin 8) — **hardware-direct passive bypass** of `klik` MCU, driven from `U4` (`SN74AUP1G74`) Pin 3 (`STOP_QN`) through `R68` (`330 Ω`).

## Power & Safety Notes
- Pack in: 12S `hart` (36–50.4 V) or any third-party 48 V source with no CAN (bench supply).
- Input chain: `F1` (40 A fuse) → `D1` (`SMBJ58CA` bidirectional 58 V TVS, ±93.6 V clamp) → `U1` (`LM5050Q1MK-1/NOPB`, 100 V abs max ideal-diode controller, `R1` 100 Ω + `C2` 100 nF 100 V `VS` RC filter, `D10` `BAV21WS-7-F` 250 V reverse-polarity GND blocking diode) + `Q1` (`IPT015N10N5`) → `RS1` (`WSK25121L000FEA`, 1 mΩ since rev A3) / `U2` (`INA228` V/I/energy) → `TPS48111` input hot-swap (`Q2`/`Q3` + pre-charge `Q4` `PSMN5R5-100YSF` / `R10` `CRGP2512F47R`) → `In3.Cu` `VBUS48` plane (`C7` `47 µF 100 V` `RVT2A470M1010` bulk aluminum electrolytic, 10 × 10.2 mm) → 5× `TPS48111` per-port eFuses (`Q11`–`Q15`/`Q21`–`Q25` `PSMN5R5-100YSF`, `RS11`–`RS14` `WSK25122L000FEA`, `RS15` `WSK2512R0100FEA`, `P1_SRC`–`P5_SRC` and `P1_SH`–`P5_SH` high-current copper pours + multi-via stitching).
- Hardware STOP latch (`U4` `SN74AUP1G74`): cuts whole-bus hot-swap EN (`D9`) and all 5 port ENs with zero firmware in the path; `STOP_NC` fail-safe trips automatically if `klik` is unplugged or a cable breaks.

## Control
- STM32H723 (`U7`), **four CAN lines, one per port** (1 Mbit/s classic CAN, 120 ohm on the board): `J11` right leg, `J12` left leg, `J13` right arm, `J14` left arm and waist. Ports 1 to 3 on the H723's own CAN (`MCP2562FD`), port 4 over SPI (`MCP2518FD` with `TCAN1044AV`).
- **`U7` doesn't hear the two neck motors.** They only get their power from `J13`, their CAN goes to the computer in the head. The battery pack has no data line to this board.
- Also on the board: motion sensor `ISM330DHCX`, 16 MB flash `W25Q128JVSIQ` as a black box, board ID `24AA02E48`.

## Fab
Conformal coat (keep out of connectors/buttons/J7/J6). XT30PW(2+2) consigned to CircuitHub (Cam handles it). No upload, quote, or order without Cam's go.
