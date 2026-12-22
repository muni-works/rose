# hart-bms-hv — Unified 12S Smart BMS (`pro` 12S1P & `max` 12S2P)

Status: **draft layout, not fab-ready.** `hart_bms_hv.loon` holds schematic + placement (118 footprints on 110 × 66 mm). `hart_bms_hv.kicad_pcb` is a first autoroute (vcad `route`). See [Layout status](#layout-status-draft) for what still blocks fab. No fab package and no firmware variant yet.

Target: one `110 x 66 mm` 4-layer heavy-copper PCB serving both high-voltage Muni pack tiers, sized as a drop-in replacement for the placeholder Daly K-series pocket in `battery/cad/pack-pro-open.loon` and `battery/cad/pack-max-open.loon`.

## Variant split (`pro` vs `max`)

| Parameter | `pro` (12S1P P50B) | `max` (12S2P P50B) |
|---|---|---|
| Target robots | `frog mini`, `frog pro` | `frog max`, `rose mini`, 2x in `rose full` (ideal-diode ORing) |
| Energy & voltage | 216 Wh, 43.2 V nom / 49.8 V robot-full / 50.4 V max / 36.0 V cutoff | 432 Wh, same 12S voltage stack |
| Why 12S (not 13S) | Leaves **5.2 V regen headroom** below `nerv`'s 60 V brake ceiling (`50.4 -> 55.6 -> 60 V`) | Same bus ceiling across all Muni 48 V robots |
| Continuous / Peak current | 60 A cont / 150 A peak (3 s) | 100 A cont / 250 A peak (3 s) |
| Primary fuse (external bolt-down) | Littelfuse BF1 58 V `142.5631.6102` (100 A, M5, 1 kA @ 58 VDC) | Littelfuse BF1 58 V `142.5631.6122` (125 A, M5, 1 kA @ 58 VDC) |
| High-side 100 V FET bank (`IPT015N10N5`, 1.5 mOhm TOLL) | **2+2 FIT** (`Q1,Q2` CHG + `Q5,Q6` DSG; `Q3,Q4,Q7,Q8` DNP) | **4+4 FIT** (`Q1..Q4` CHG + `Q5..Q8` DSG) |
| Current shunt (Kelvin 2512) | **1x 1.0 mOhm** (`R2` FIT, `R3` DNP -> 3.6 W @ 60 A) | **2x 1.0 mOhm parallel = 0.5 mOhm** (`R2,R3` FIT -> 5.0 W @ 100 A) |
| External connector | Amass `AS150U` (2+4): `P+`, `P-`, `CAN_H`, `CAN_L`, `S3` First-Break Sense, `S4` CAN GND/Wake | Same `AS150U` (2+4) |

## Architecture (zero-compromise safety & robotics integration)
- **Level-1 AFE (`U1`, `BQ7695202PFBR`):** Same silicon & CRC-8 I2C driver (`hart-bms-fw`) as `hart-bms-lv`. Native 12S monitoring (`VC0..VC11` + `VC16` top cell; `VC12..VC15` strapped to `VC11` per TI SLUSE13B Table 16-3 -> `VCell Mode = 0x87FF`), integrated high-side charge pump driving back-to-back 100 V TOLL MOSFETs + dedicated `PDSG` soft-precharge FET (`Q9` + `R40` 33 Ohm 5 W pulse resistor) so hot-plugging into `nerv` / `torc` bus capacitance never welds contacts or trips SCD.
- **Level-2 Hardware OVP (`U2`, `BQ7721602PWR`):** Single-IC 3–16S secondary voltage protector (TSSOP-24, 4.325 V OVP / 1 s delay, zero daisy-chaining). Directly triggers `DCHG`/`CFETOFF` hard-disable and optional pyro/shunt-trip output (`FUSE_DRV`) independent of MCU firmware.
- **MCU & Flight Recorder (`U3` `RP2350A` + `U4` `W25Q32JVSSIQ`):** Shared Rust `#![no_std]` codebase with `hart-bms-lv` (1 kHz pre/post-trigger fault ring buffer to QSPI NOR flash, online per-cell DC \(R_{\text{int}}\), 1-button `SW1` + 4-LED SoC bar).
- **Isolated CAN (`U5` `ISO1042DWVR` + `U6` `B0505S-1WR3`):** Classic CAN 2.0B at 250 kbit/s on hart's own bus to nerv (MCP251863 `U20`). The RP2350 has no CAN controller, so CAN runs on PIO (classic only). The ISO1042 is FD-capable, so moving to FD later needs only a CAN-FD controller here. See `battery/BMS.md` §6. 5 kVrms reinforced galvanic isolation between pack negative (`B_NEG`) and robot CAN ground (`CAN_GND` on `AS150U` `S4`). Prevents ground-loop fault currents through the CAN harness if the pack low-side/high-side opens under load.
- **First-Break Hot-Plug Interlock (`AS150U` `S3`):** Short-pin `S3` breaks before main power blades separate on unplug, asserting `RP2350A` GPIO + `BQ76952` `DFETOFF` so MOSFETs interrupt load current in <100 us before mechanical contact separation (zero arc pitting).
- **Muni §5 Dynamic Regen / Charge-Limit Contract:** `hart-bms-hv` broadcasts `max_charge_current_a` and `max_discharge_current_a` over isolated CAN at 20 Hz, every 50 ms (`0 A` regen when max cell >= 4.18 V or pack temp outside `-20..55 C`). `nerv` enforces the motor torque/regen limit on `torc` and enables its active brake-chopper resistor when regen exceeds the advertised charge limit. 20 Hz is locked (Cam, 2026-12-22): torc treats the relayed limit as stale after 100 ms, so one lost frame is tolerated. `battery/BMS.md` §5–6 now match.

## Stackup & thermal target (`110 x 66 mm`)
- **4-layer FR-4 (1.6 mm), 3 oz outer (`F.Cu` / `B.Cu`), 2 oz inner (`In1.Cu` / `In2.Cu`)** or **2 oz 4-layer + soldered 1.5 mm Cu busbars** over the `B_FUSED -> FET_MID -> PACK_P` spine and `B_NEG -> PACK_N` return.
- Bottom-side thermal pad window under `Q1..Q8` (`IPT015N10N5` TOLL) coupling via `1.0 mm` `6 W/mK` gap pad to the aluminum baseplate / heat spreader in `pack-pro` / `pack-max`.

## Layout status (draft)

Checks, re-run 2026-12-22 on `hart_bms_hv.kicad_pcb`:
- **Placement:** 118 footprints, 0 pad-bbox overlaps, all inside the 110 × 66 mm outline.
- **DRC** (`tools/drc_check.rs`: exact pad shapes, via-span aware, 0.09 mm rule):
  - **Clearance:** 0 shorts, 0 clearance violations.
  - **Connectivity:** 9 open links across `+3V3`, `+5V_ISO`, `QSPI_SS` and `FET_MID`.
  - **Dangling track ends:** 13 (strict KiCad rule: a track end must sit on same-net copper).

Build and run the checker:
`rustc --edition 2021 -O -o /tmp/drc_check tools/drc_check.rs && /tmp/drc_check hart_bms_hv.kicad_pcb [PLANE_NET=B_NEG]`
Set `DRC_VERBOSE=1` to list the islands and dangling ends.

Blockers before fab:
1. **No high-current copper.** Every track is 0.09 mm, including `B_FUSED`, `FET_MID`, `PACK_POS` and `PACK_NEG`. vcad's `--current` pour synthesis produced no pours for these nets. They need explicit pours and/or busbars per the stackup above. This also clears the `FET_MID` opens.
2. **Open T-junctions on `+3V3`, `+5V_ISO` and `QSPI_SS`.** Each track end stops about 0.09 mm off the centreline of the track it should join, which looks like 0.01 mm coordinate rounding on long diagonals in the vcad `.kicad_pcb` writer. Fix this in the router/writer and re-route; don't hand-edit the copper.
3. **47 microvias (F.Cu→In1.Cu) on `B_NEG` plane taps.** The router emitted them without `--blind-vias`. They are HDI vias, which a standard through-via 4L fab can't build, so they need to become through vias.
4. **Plane net not connectivity-checked.** `B_NEG` is assumed to connect through the `In1.Cu` zone, and the checker doesn't verify zone fills.
