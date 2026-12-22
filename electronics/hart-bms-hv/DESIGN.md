# hart-bms-hv — Unified 12S Smart BMS (`pro` 12S1P & `max` 12S2P)

Status: **draft layout, not fab-ready.** `hart_bms_hv.loon` holds schematic + placement (125 footprints on 110 × 66 mm). `hart_bms_hv.kicad_pcb` is a vcad `route` plus a checked end-snap pass; it still has 7 hole-spacing violations. See [Layout status](#layout-status-draft) for what still blocks fab. No fab package and no firmware variant yet.

Target: one `110 x 66 mm` 4-layer PCB with soldered busbars serving both high-voltage Muni pack tiers, sized as a drop-in replacement for the placeholder Daly K-series pocket in `battery/cad/pack-pro-open.loon` and `battery/cad/pack-max-open.loon`.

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
- **4-layer FR-4 (1.6 mm), 1 oz outer (`F.Cu` / `B.Cu`), 2 oz inner (`In1.Cu` / `In2.Cu`), plus two soldered 2 × 4 mm tinned C110 busbars** (`BB1` on `B_FUSED`, `BB2` on `PACK_POS`). `In1.Cu` is the solid `B_NEG` plane; `In2.Cu` is signal.
- Bottom-side thermal pad window under `Q1..Q8` (`IPT015N10N5` TOLL) coupling via `1.0 mm` `6 W/mK` gap pad to the aluminum baseplate / heat spreader in `pack-pro` / `pack-max`. The window is a solid `FET_MID` `B.Cu` pour tied to the `F.Cu` drain pour by 110 through vias in the gaps between FET columns.

## High-current copper: soldered busbars (decided 2026-12-22)

Picked soldered busbars over thick-copper pours.

**Why not thick copper.** The 0.4 mm-pitch AFE (`U1`) and the RP2350 QFN need the 0.09 mm track / space rules. Fabs only hold 0.09 mm on 1 oz outer copper (2 oz outer needs about 0.15 mm, 3 oz about 0.2 mm), so 3 oz outer and the fine-pitch parts can't share a board. The other route, splitting power and logic onto two boards, costs a connector and a harness in the 100 A path.

**Loss numbers** (100 A `max` continuous, current from the lug to the middle of the FET bank, about 40 mm along a 4.8 mm-wide spine):

| copper | sheet / section | R (40 mm) | loss at 100 A | at 60 A |
|---|---|---|---|---|
| 1 oz pour, one layer | 0.49 mΩ/sq | 4.1 mΩ | ~41 W | ~15 W |
| 3 oz pour, both outer layers (not buildable with 0.09 mm rules) | 0.082 mΩ/sq | 0.68 mΩ | ~7 W | ~2.5 W |
| **2 × 4 mm C110 bar (8 mm²)** | 2.15 mΩ/m | 0.086 mΩ | **~0.9 W** | ~0.3 W |

Per rail (`B_FUSED` and `PACK_POS` each). A bar carries 48× the section of a 1 oz spine, costs about $1 a pair cut and tinned, and reflows on an open-mask land (or is hand-soldered after reflow).

**Solved on the filled copper (2026-12-22, `./build.sh power`).** The table above is per 40 mm of spine. These are the real paths, lug to lug, copper only (20 °C):

| `max` path | copper R | loss at 100 A / 250 A | worst neck (1 oz F.Cu) | A/mm² at 100 A / 250 A |
|---|---|---|---|---|
| `B_FUSED` (B+ lug → bar → CHG FETs) | 0.208 mΩ | 2.1 / 13.0 W | **4.8 mm**, the 1 mm gap between lug `J1` and `BB1` | 595 / 1488 |
| `FET_MID` | 0.009 mΩ | 0.1 / 0.6 W | 49 mm | 58 / 145 |
| `PACK_POS` (DSG FETs → bar → P+ lug) | 0.150 mΩ | 1.5 / 9.4 W | 11.4 mm, bar end to lug `J3` | 251 / 627 |
| `B_NEG` (B− lug → shunts) | 0.204 mΩ | 2.0 / 12.8 W | **9.2 mm**, at lug `J5.1` | 311 / 776 |
| `PACK_NEG` (shunts → P− lug) | 0.200 mΩ | 2.0 / 12.5 W | **9.4 mm**, at lug `J5.2` | 304 / 760 |

The B−/P− return has no busbar and no vias to a second layer: all of it runs on 1 oz `F.Cu`. IPC-2221 asks for about 113 mm of 1 oz at 100 A for a 20 K rise, so the B+ lug gap and both return pours are under-sized. No net class sets a power width; the only class is Default, 0.09 mm. Solved on a 0.2 mm mesh; a 0.1 mm mesh moves the rail and return resistances by 6 % or less (`FET_MID` by 13 %) and the necks by about 1 %.

**How it is laid out** (a ladder):
- `BB1` (59 mm) runs along the top of the FET bank. `Q1..Q4` (CHG) sit under it, sources up, each on a `B_FUSED` finger pour that overlaps the bar land.
- `BB2` (70 mm) runs along the bottom. `Q5..Q8` (DSG) sit over it, sources down, on `PACK_POS` fingers.
- The drains meet in the middle on one `FET_MID` pour (`F.Cu`) plus the `B.Cu` heat spreader, so the common-drain node is short and wide. No bar is needed there.
- Lugs: `J1` B+ on the left end of `BB1`. `J5` (B− / P−) and `J3` (P+) on the right edge, with the shunts `R2`/`R3` between the `B_NEG` and `PACK_NEG` pours.
- Rule areas (`HV_Power_Keepouts`, placed as `KO1`) cover every power pour on its layer, so no signal track or via can cut a pour. Small exit tabs with test points `TP1` (B+), `TP2` (P+) and `TP3` (P−) give the sense and bias pads of those nets (`R23`, `R26`, `R38`, `R39`, `R5`, `R24`/`R25`) a legal attach point. The `R24`/`R25` → P+ link is hand-laid on `In2.Cu` because the router aims at the nearest P+ pad, which sits inside a rule area.
- Mechanical and harness impact: the lugs moved to the board edges (B+ left, B−/P−/P+ right). The pack harness and the AS150U lead lengths need re-checking against `pack-pro` / `pack-max`.

## Layout status (draft)

Checks, re-run 2026-12-22 on `hart_bms_hv.kicad_pcb`:
- **Placement:** 125 footprints, 0 pad-bbox overlaps, all inside the 110 × 66 mm outline.
- **DRC** (`tools/drc_check.rs`: exact pad shapes, via-span aware, zone-aware connectivity, KiCad anchor rules, 0.09 mm rule):
  - **Clearance:** 0 shorts, 0 clearance violations, 0 pad-pad violations.
  - **Connectivity: 3 open links, all at `U6` (`B0505S`).** `+5V_AFE` misses pin 2, and two `CAN_GND` tracks miss pin 3, by 0.04-0.12 mm of bare board, so the isolated CAN supply is dead as routed. This list said 0 until KiCad 10.0.9 caught it: the checker treated the round pads as squares. Fixed, and its open nets now match 10.0.9 on this board and two later routes. `B_NEG` is checked as the `In1.Cu` plane net.
  - **Dangling track ends: 9.** Three are the `U6` opens. The other six end just off a rounded pad corner with the copper still overlapping; the thinnest is `SEC_CD` at (81.28, 8.70), about 3 µm, so treat it as open.
  - **Zone cuts:** 0. No foreign track or via inside a power pour.
  - **Vias:** 354 through vias, 0 microvias or blind vias.
  - **Hole to hole: 7 violations.** Seven router-placed via pairs sit 0.15-0.18 mm apart, hole edge to hole edge. JLCPCB needs 0.20 mm. The `EcadRules` value was 0.15 mm by mistake; it is now 0.25 mm, and the board has not been re-routed to it yet.
- **vcad `drc_json` cross-check:** 0 short / clearance. It also reports the items below. Only `HoleToHole` is a real fault:
  - 2 `UnconnectedNet` (`B_FUSED`, `PACK_POS`). This is a vcad import artifact: `kicad2json` drops the zones' solid `connect_pads`, so its fill puts thermal-relief voids around the busbar land pads and shaves the finger pours off the bars. KiCad fills them solid, and the file carries no fills.
  - 8 `HoleToHole` under 0.25 mm. Seven are the real violations above; the eighth is at 0.200 mm.
  - 13 `CourtyardOverlap`, all pre-existing: the `R10..R22` cell-filter column at 1.8 mm pitch (0.1 mm) and `C45`/`C46` against `Y1` (0.01 mm).

How the board is built:
1. `vcad route hart_bms_hv.loon out.kicad_pcb` with a pinned vcad main build (`~/fanout/main-builds/vcad-510680c3`, ≥ vcad #1301; the Dec-18 `~/fanout/target` build emits microvias without `--blind-vias`, see `repro/microvia_through_only.loon`). vcad #1320 (track-end landing) takes the raw route from 8 dangling ends to 2.
2. `DRC_SNAP=hart_bms_hv.kicad_pcb drc_check out.kicad_pcb B_NEG`. This is a workaround for the writer's track-end offsets (`repro/track_end_off_pad.loon`). It moves only track ends whose round cap already overlaps same-net copper (by at most half a track width), or trims an end that overshoots a same-net via or crossing back to it. It never adds copper. Re-run the checker on the output to confirm clearance.

Run the checker with `./build.sh check [board.kicad_pcb] [PLANE_NET]` (defaults: this board, `B_NEG`). It compiles `tools/drc_check.rs` from source into a hash-named binary, so it can't be stale. It exits 1 on any finding. Don't copy or reuse `/tmp/drc_check*`. A pour that other nets' copper cuts into does not count as a connection, because the tool doesn't compute fills.
Set `DRC_VERBOSE=1` to list islands and dangling ends (with how far each end misses).

Still open before fab:
0. **B+ lug gap and the B−/P− return copper are under-sized** (see "High-current copper"). Extend the bars onto the lug pads and give the return its own bar(s), then re-check with `./build.sh power`.
1. **Busbar parts.** `BB1`/`BB2` need a drawing (2 × 4 mm C110, tinned, 59 / 70 mm) and a solder process (reflow on paste vs hand-solder). `HoleToHole` via pairs should be thinned (vcad router).
2. **Kelvin sensing.** `R4` (SRP filter) ties to the `B_NEG` plane, not to the shunt pad, so the sense picks up plane drop. It needs a dedicated Kelvin trace from the `R2`/`R3` `B_NEG` pads.
3. **`U5` footprint.** `ISO1042DWVR` is the 7.5 mm wide-body SOIC-8 (DWV), but the board uses `SOIC-8_5.3x5.3`. Swap it before fab.
4. **`AFE_TS3`.** `J2` pin 15 and `TH1` both sit on `AFE_TS3` (parallel NTCs). Pick one.
5. **Isolation.** The `In1.Cu` `B_NEG` plane runs under the isolated CAN side, which gives functional isolation only. If the 5 kVrms rating matters, cut the plane back under `U5`/`U6`.
6. **CAN termination.** With two packs on a robot, the bus gets three 120 Ω terminations (two packs plus nerv). Make pack termination switchable or leave it off.
7. **Harness.** The lugs moved (see above). nerv's XT90PW(2+2) carries no `CAN_GND`, but the isolated transceiver needs one (`AS150U` `S4`).
