# hart-bms-hv — Unified 12S Smart BMS (`pro` 12S1P & `max` 12S2P)

> **SAFETY: do not build from this schematic.** The precharge FET `Q9` is the wrong type. The BQ76952 `PDSG` pin drives a high-side **P-channel** FET: it sits at pack voltage when off and about 8.4 V below it when on (datasheet SLUSE13B). `Q9` is an N-channel part, so after any trip (short circuit, overcurrent, undervoltage, unplug) it can keep conducting and leave the pack output live through `R40` with the main FETs off. `R40` (33 Ω, 5 W) would then see up to about 77 W into a shorted output.
> The review found more faults on `main`:
> - The second-level overvoltage chip `U2` (BQ77216) is drawn with the wrong pin numbers: supply, ground, cell inputs and output all land on the wrong pins. **There is no working backup overvoltage protection.**
> - `U5` (ISO1042) has `TXD` and `RXD` swapped, so CAN can't work.
> - `C24` on the BQ76952's `REG18` pin is 220 nF; the datasheet minimum is 1.8 µF.
>
> The fix (100 V P-channel FET, gate-source resistor, about 1.5 kΩ `R40`) and a full pin-by-pin protection review are in progress on PR #36. Until that merges, nothing on `main` for this board is safe to order or assemble.

Status: **schematic only** (`hart_bms_hv.loon` and exported `hart_bms_hv.kicad_sch`). There is no PCB layout, routing, fab package, or firmware variant yet; the 110 × 66 mm board and stackup below are design targets, not a placed board.

Target: one `110 x 66 mm` 4-layer heavy-copper PCB serving both high-voltage Muni pack tiers, sized as a drop-in replacement for the placeholder Daly K-series pocket in `battery/cad/pack-pro-open.loon` and `battery/cad/pack-max-open.loon`.

## Variant split (`pro` vs `max`)

| Parameter | `pro` (12S1P P50B) | `max` (12S2P P50B) |
|---|---|---|
| Target robots | `frog mini`, `frog pro` | `frog max`, `rose mini`, 2x in `rose full` (ideal-diode ORing) |
| Energy & voltage | 216 Wh, 43.2 V nom / 49.8 V robot-full / 50.4 V max / 36.0 V cutoff | 432 Wh, same 12S voltage stack |
| Why 12S (not 13S) | Leaves **5.2 V regen headroom** below `nerv`'s 60 V brake ceiling (`50.4 -> 55.6 -> 60 V`) | Same bus ceiling across all Muni 48 V robots |
| Pack thermal limit, continuous (est) | 7.3 A | 12.2 A |
| BMS trip, 1 s / 100 ms (`battery/BMS.md` §4) | 60 / 80 A | 100 / 150 A |
| Connector (AS150U, Amass sheet) | 80 A; 100 A for up to 1 min | same |
| Board copper, design target (not built or tested) | 60 A steady, 150 A peak | 100 A steady, 250 A peak |
| Primary fuse (external bolt-down) | Littelfuse BF1 58 V `142.5631.6102` (100 A, M5, 1 kA @ 58 VDC) | Littelfuse BF1 58 V `142.5631.6122` (125 A, M5, 1 kA @ 58 VDC) |
| High-side 100 V FET bank (`IPT015N10N5`, 1.5 mOhm TOLL) | **2+2 FIT** (`Q1,Q2` CHG + `Q5,Q6` DSG; `Q3,Q4,Q7,Q8` DNP) | **4+4 FIT** (`Q1..Q4` CHG + `Q5..Q8` DSG) |
| Current shunt (Kelvin 2512) | **1x 1.0 mOhm** (`R2` FIT, `R3` DNP -> 3.6 W @ 60 A) | **2x 1.0 mOhm parallel = 0.5 mOhm** (`R2,R3` FIT -> 5.0 W @ 100 A) |
| External connector | Amass `AS150U` (2+4): `P+`, `P-`, `CAN_H`, `CAN_L`, `S3` First-Break Sense, `S4` CAN GND/Wake | Same `AS150U` (2+4) |

## Architecture (zero-compromise safety & robotics integration)
- **Level-1 AFE (`U1`, `BQ7695202PFBR`):** Same silicon & CRC-8 I2C driver (`hart-bms-fw`) as `hart-bms-lv`. Native 12S monitoring (`VC0..VC11` + `VC16` top cell; `VC12..VC15` strapped to `VC11` per TI SLUSE13B Table 16-3 -> `VCell Mode = 0x87FF`), integrated high-side charge pump driving back-to-back 100 V TOLL MOSFETs + dedicated `PDSG` soft-precharge FET (`Q9` + `R40` 33 Ohm 5 W pulse resistor) so hot-plugging into `nerv` / `torc` bus capacitance never welds contacts or trips SCD.
- **Level-2 Hardware OVP (`U2`, `BQ7721602PWR`):** Single-IC 3–16S secondary voltage protector (TSSOP-24, 4.325 V OVP / 1 s delay, zero daisy-chaining). Directly triggers `DCHG`/`CFETOFF` hard-disable and optional pyro/shunt-trip output (`FUSE_DRV`) independent of MCU firmware.
- **MCU & Flight Recorder (`U3` `RP2350A` + `U4` `W25Q32JVSSIQ`):** Shared Rust `#![no_std]` codebase with `hart-bms-lv` (1 kHz pre/post-trigger fault ring buffer to QSPI NOR flash, online per-cell DC \(R_{\text{int}}\), 1-button `SW1` + 4-LED SoC bar).
- **Isolated CAN FD (`U5` `ISO1042DWVR` + `U6` `B0505S-1WR3`):** 5 kVrms reinforced galvanic isolation between pack negative (`B_NEG`) and robot CAN ground (`CAN_GND` on `AS150U` `S4`). Prevents ground-loop fault currents through the CAN harness if the pack low-side/high-side opens under load.
- **First-Break Hot-Plug Interlock (`AS150U` `S3`):** Short-pin `S3` breaks before main power blades separate on unplug, asserting `RP2350A` GPIO + `BQ76952` `DFETOFF` so MOSFETs interrupt load current in <100 us before mechanical contact separation (zero arc pitting).
- **Muni §5 Dynamic Regen / Charge-Limit Contract:** `hart-bms-hv` broadcasts `max_charge_current_a` and `max_discharge_current_a` over isolated CAN at 20 Hz (`0 A` regen when max cell >= 4.18 V or pack temp outside `-20..55 C`). `nerv` enforces the motor torque/regen limit on `torc` and enables its active brake-chopper resistor when regen exceeds the advertised charge limit. *Open for Cam: this 20 Hz rate conflicts with the 50 Hz stated in `battery/BMS.md` §5; unresolved.*

## Stackup & thermal target (`110 x 66 mm`)
- **4-layer FR-4 (1.6 mm), 3 oz outer (`F.Cu` / `B.Cu`), 2 oz inner (`In1.Cu` / `In2.Cu`)** or **2 oz 4-layer + soldered 1.5 mm Cu busbars** over the `B_FUSED -> FET_MID -> PACK_P` spine and `B_NEG -> PACK_N` return.
- Bottom-side thermal pad window under `Q1..Q8` (`IPT015N10N5` TOLL) coupling via `1.0 mm` `6 W/mK` gap pad to the aluminum baseplate / heat spreader in `pack-pro` / `pack-max`.
