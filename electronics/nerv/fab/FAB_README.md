> **OUTDATED: the old 85 x 56 mm board (A2/A3). DO NOT ORDER, don't take numbers from here.**
> The board for the first robot is in `../nerv.loon`, its state in `../STATUS.md`. Its motor ports: 15 A lasting, trip after 0.22 s at 17.9 A (arms) or 24 A (legs), at 45 A at once. New order files will replace this folder.

# nerv Rev A3 — Fabrication & Assembly Package

> **DO NOT ORDER: rev A2 and rev A3 are both unbuildable as drawn (2026-12-22).**
> The 30 A input net `VIN_F` (`F1` to `Q1`) is joined only by 0.11 mm tracks, about 0.3 Ω or more: roughly 9 V lost and 270 W of heat at 30 A. Several port nets have the same fault. KiCad DRC passes because it checks connection, not current capacity.
> Details and the fix: [PR #45](https://github.com/muni-works/rose/pull/45).

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../../electronics/BEFORE_FIRST_SESSION.md).

> **DO NOT ORDER: rev A2 and rev A3 are both unbuildable as drawn (2026-12-22).**
> The 30 A input net `VIN_F` (`F1` to `Q1`) is joined only by 0.11 mm tracks, about 0.3 Ω or more: roughly 9 V lost and 270 W of heat at 30 A. Several port nets have the same fault. KiCad DRC passes because it checks connection, not current capacity.
> Details and the fix: [PR #45](https://github.com/muni-works/rose/pull/45).

Generated from `electronics/nerv/nerv.loon`, `electronics/nerv/nerv.kicad_sch`, and `electronics/nerv/place/nerv_card_fin.kicad_pcb` using `vcad` (pure Rust routing & copper-pour engine) + KiCad 9.0.3 (`kicad/kicad:9.0.3`) and verified end-to-end with `ngspice-39`.

> **DO NOT UPLOAD, QUOTE, OR ORDER WITHOUT CAM'S EXPLICIT GO.**


---

## BLOCKER: high-current copper (found 2026-12-22, present in rev A2 too)

**Do not order this board.** Several high-current nets are joined only by ~0.11 mm signal tracks. KiCad DRC passes because each net *is* connected; it does not check ampacity. The 30 A pack input from `F1` to `Q1` runs through a single 0.11 mm track on `B.Cu`.

DC solve on the final copper (0.05 mm grid, 1 oz outer / 0.5 oz inner, 20 µm via plating, 20 °C). These are low estimates where the path is a thin track: the `VIN_F` row rises from 299.7 to 305 and 324 mΩ on 0.025 and 0.0125 mm grids.

| Path | Current | A2 | A3 | A3 loss at that current |
|---|---|---|---|---|
| `P1_SH` RS11 → Q11 | 10 A | 62.5 mΩ | 79.9 mΩ | 8.0 W |
| `P1_SRC` Q11 → Q21 | 10 A | 44.7 mΩ | 49.1 mΩ | 4.9 W |
| `P1_OUT` Q21 → J11 | 10 A | 23.2 mΩ | 23.2 mΩ | 2.3 W |
| `P2_SH` RS12 → Q12 | 10 A | 0.3 mΩ | 0.3 mΩ | 0.0 W |
| `P2_SRC` Q12 → Q22 | 10 A | 20.6 mΩ | 20.2 mΩ | 2.0 W |
| `P2_OUT` Q22 → J12 | 10 A | 1.1 mΩ | 1.1 mΩ | 0.1 W |
| `P3_SH` RS13 → Q13 | 10 A | 162.6 mΩ | 198.8 mΩ | 19.9 W |
| `P3_SRC` Q13 → Q23 | 10 A | 315.0 mΩ | 162.2 mΩ | 16.2 W |
| `P3_OUT` Q23 → J13 | 10 A | 182.2 mΩ | 10.8 mΩ | 1.1 W |
| `P4_SH` RS14 → Q14 | 10 A | 69.1 mΩ | 69.1 mΩ | 6.9 W |
| `P4_SRC` Q14 → Q24 | 10 A | 71.7 mΩ | 54.3 mΩ | 5.4 W |
| `P4_OUT` Q24 → J14 | 10 A | 5.5 mΩ | 3.4 mΩ | 0.3 W |
| `P5_SH` RS15 → Q15 | 10 A | 21.8 mΩ | 9.4 mΩ | 0.9 W |
| `P5_SRC` Q15 → Q25 | 10 A | 46.8 mΩ | 58.8 mΩ | 5.9 W |
| `P5_OUT` Q25 → J15 | 10 A | 5.3 mΩ | 17.3 mΩ | 1.7 W |
| `VIN_RAW` J1 → F1 | 30 A | 3.6 mΩ | 3.6 mΩ | 3.2 W |
| `VIN_F` F1 → Q1 | 30 A | 299.7 mΩ | 299.7 mΩ | 269.8 W |
| `VIN` Q1 → RS1 | 30 A | 71.4 mΩ | 71.5 mΩ | 64.3 W |
| `VIN_S` RS1 → Q3 | 30 A | 6.1 mΩ | 4.0 mΩ | 3.6 W |
| `VIN_S` RS1 → Q2 (in parallel with Q3) | – | 153.7 mΩ | 197.1 mΩ | Q2 barely shares current |
| `VBUS48` Q3 → RS11 | 10 A | 9.4 mΩ | 9.4 mΩ | 0.9 W |
| `VBUS48` Q3 → RS12 | 10 A | 8.5 mΩ | 8.4 mΩ | 0.8 W |
| `VBUS48` Q3 → RS13 | 10 A | 4.5 mΩ | 4.6 mΩ | 0.5 W |
| `VBUS48` Q3 → RS14 | 10 A | 23.9 mΩ | 23.7 mΩ | 2.4 W |
| `VBUS48` Q3 → RS15 | 10 A | 7.2 mΩ | 7.1 mΩ | 0.7 W |

The power nets need a placement/pour pass before any order. Rev A3 did not attempt that; it only made `P3_OUT` a continuous pour. The `P3_OUT`/`P4_OUT` ampacity note further down is superseded by this table.

---

## Rev A2 -> Rev A3 changelog (JLC-stock build)

- **CAN:** `U18–U20` MCP251863 → `MCP2518FDT-E/QBB` + external `TCAN1044AVDRBRQ1` (`U29–U31`, `C91–C93`). Same controller register map. The SSOP-28 MCP251863 has 0–3 pcs at JLC against 75 needed for 25 boards.
- **Input shunt:** `RS1` → 1 mΩ `WSK25121L000FEA`, with `R3`/`R4`/`R5` and the INA228 calibration re-derived (`VALUES.md`). The 50 A / 0.5 s pulse is **not verified** against the datasheet.
- **BOM fix:** `TPS48111QDGXRQ1` (not orderable) → `TPS48111LQDGXRQ1`.
- **Stock swaps:** `C3, C7, C88, C300–C700, J3, J15, R10, R24, U21, Y4–Y6`. See `nerv_bom_jlcpcb.csv`.
- **Flagged, no true in-stock drop-in:** `Q4/Q11–Q15/Q21–Q25`, `RS15`, `U3`, `J5`, `J7`. The BOM keeps the original MPN on these lines.
- **Layout:** all CAN/SPI nets of `U18–U20` re-routed. Pours are now a genuine KiCad refill; on a refill the A2 board shows 14 starved thermals and 4 unconnected items, including `Q23` → `J13`.

### Rev A3 checks

- ERC 0 errors (4 benign warnings). DRC 0 errors, 0 unconnected.
- Schematic ↔ PCB: 0 net mismatches over 1,172 pads. BOM ↔ CPL: 307/307 parts, 99 lines.
- **Not re-run:** the ngspice suites below are rev A2 results.

### Facts that live only downstream of `nerv.loon`

- All final copper: tracks, vias, pour fills and per-pad solid zone connections (`place/nerv_card_fin.kicad_pcb`).
- LCSC numbers, manufacturers and alternates (`fab/*.csv`). MPNs for `C3`, `C88`, `C300–C700`, `R24`, `Y4–Y6` are also only there.
- Board stackup and DRC rules (`place/`), and the silkscreen art footprints.

---

## Rev A2 verification record (historical)

- **KiCad 9.0.3 ERC (`electronics/nerv/erc.rpt`):** `0 errors` (`19` benign library/power-flag warnings).
- **KiCad 9.0.3 DRC (`electronics/nerv/place/drc_card_fin.rpt`):** **`0 DRC violations`**, **`0 unconnected pads`**, **`0 footprint errors`**.
- **Schematic-to-PCB Netlist Parity:** **`306 / 306` parts** and every connected pad/net verified between `electronics/nerv/nerv.loon` and `electronics/nerv/place/nerv_card_fin.kicad_pcb` with **0 mismatches**.
- **BOM-to-POS Parity:** **`301 / 301` populated parts** (`98` unique populated MPN lines) + `5` NP footprints (`H1–H4`, `J6`) verified 1-to-1 across `nerv_bom.csv`, `nerv_bom_circuithub.csv`, `nerv_bom_jlcpcb.csv`, `nerv_pos.csv`, and `nerv_cpl_jlcpcb.csv`.
- **Full-Circuit `ngspice-39` Verification (parsed directly from final routed `nerv_card_fin.kicad_pcb`):** **`7 / 7` suites PASSED**:
  - **Sim 1 (48 V Power-Up & Precharge):** Boot = `0.004 V` (safe OFF), precharge = `47.95 V`, final = `48.00 V`, `I_inrush_pk = 0.21 A`, `FLT = 3.30 V`.
  - **Sim 2 (-54 V Reverse Polarity):** `VIN_min = -0.023 V`, `I_rev_max = 0.000 mA` (`Q1` + `D10` block `-54 V`).
  - **Sim 3 (+55 V Regen & +105 V Surge):** `VBUS_pk = 97.65 V` -> `INA228` `VBUS` clamped to `76.71 V` (`< 85 V` abs max); `P_D2_pulse = 1.61 W` (safe for 500 mW `SOD-123` `BZT52C75`).
  - **Sim 4 (E-Stop Latch `U4`/`Q6`/`Q7`):** POR `P1_EN = 0.33 V`; armed `P1_EN = 3.00 V` (`ARM = 3.19 V`); E-stop + simultaneous MCU arm hazard: `P1_EN = 0.33 V`, `ARM = 0.00 V` (`~CLR` overrides `~PRE`, fail-safe).
  - **Sim 5 (Limb P1 + Neck P5 Inrush, Dead Short & Backfeed):** `P1 = 47.99 V` (`I_pk = 2.62 A`, `FLT = 3.30 V`), `P5 = 47.98 V` (`I_pk = 2.62 A`, `FLT = 3.30 V`), dead-short `R10` power = `0.000 W`, backfeed leakage = `1.11 uV`.
  - **Sim 6 (+5 V / +3.3 V Logic Rails):** LM5164 Type-3 COT ripple = `8.9 mVpp`, `+5V(48V) = 5.06 V`, `+5V(USB 4.75V) = 4.73 V` (`> 4.5 V` CAN UVLO), USB backfeed = `0.60 nA`, `+3V3` load transient min = `3.16 V`.
  - **Sim 7 (100BASE-T1, I2C & Reset):** 100BASE-T1 diff IL @ 33 MHz = `-0.41 dB`, CM rejection = `-106.5 dB`, I2C `t_r = 74 ns` (`< 300 ns`), `NRST = 0.93 ms`.

---

## Rev A1 -> Rev A2 Engineering Changelog (All 6 Simulation Fixes)

1. **Fix 1 — `U4` (`SN74AUP1G74`) Hardware E-Stop Priority (`~CLR` overrides `~PRE`)**
   - Swapped `U4` pins so E-stop (`Q7.D`) drives `~CLR` (Pin 6) and MCU arm drives `~PRE` (Pin 7), with `Q` (Pin 5) -> `R68` (`ARM_STAT`) and `~Q` (Pin 3) -> `Q6.G` (kill gate). Guaranteed hardware fail-safe even if the MCU asserts arm while E-stop is open.
2. **Fix 2 — Port eFuse Gate Slew Control (`C304–C704` + `R304–R704`)**
   - Added 5x `22 nF 100 V X7R 0603` (`GRM188R72A223KAC4D`) gate-to-GND slew caps (`C304`, `C404`, `C504`, `C604`, `C704`) and changed `R304`, `R404`, `R504`, `R604`, `R704` from `10 Ω` to `10 kΩ` (`RC0402FR-0710KL`). Cuts port turn-on peak inrush into `100 uF` `torc`/`nogn` bulk capacitance from `> 200 A` (nuisance SC trip) to `2.62 A`.
3. **Fix 3 — Main eFuse `U2` Dedicated MCU Control + `C5` Sizing**
   - Routed `U2.12` (`INP_G` -> `HS_INP_G`) to `U7.87` (`PD6`) and `U2.13` (`INP` -> `HS_INP`) to `U7.7` (`PC13`) with `100 kΩ` pull-downs `R76` and `R77` (`RC0402FR-07100KL`) so the main 48 V bus boots guaranteed OFF until firmware executes the precharge sequence.
   - Sized `C5` to `0.47 uF 25 V X7R 0603` (`GRM188R71E474KA12D`, `C_BST / C_ISS >= 10`).
4. **Fix 4 — `D2` Upgraded to 500 mW `SOD-123` 75 V Zener**
   - Replaced `SOT-23` `BZX84-C75,215` with **Vishay `BZT52C75-E3-08`** (`D_SOD-123`, 500 mW) with direct copper connection (`zone_connect 2`) on `B.Cu GND` for heatsinking during `+105 V` load-dump surges.
5. **Fix 5 — `U5` (`LM5164`) Type-3 COT Ripple Injection Network**
   - Added `R84` (`220 kΩ 0603`, `RC0603FR-07220KL`), `C89` (`3.3 nF 50 V 0402`, `GRM155R71H332KA01D`), and `C90` (`470 pF 50 V C0G 0402`, `GRM1555C1H471JA01D`) between `SW5`, `VOUT`, and `FB` for clean `8.9 mVpp` steady-state ripple with all-ceramic output caps.
6. **Fix 6 — `U28` (`TPS2116DRLR`) Priority Power Mux Replacing `D4`/`D5`**
   - Removed Schottky ORing diodes `D4`/`D5` (`PMEG3020EJ,115`) and added **TI `TPS2116DRLR`** (`SOT-583-8`, 2.5 A, 37 mΩ) with `PR1` priority divider `R85` (`33 kΩ`, `RC0402FR-0733KL`) / `R86` (`10 kΩ`, `RC0402FR-0710KL`, `4.30 V` buck priority threshold). Keeps `+5V` at `4.73 V` on worst-case `4.75 V` USB-C (above `4.5 V` CAN transceiver UVLO) with `0.60 nA` USB backfeed.
7. **Board Stackup & Mechanical Cleanups**
   - 100% standard through-vias (`F.Cu..B.Cu`, `0.35 mm` pad / `0.15 mm` drill; zero blind/micro HDI vias) matching standard JLCPCB **`JLC08161H-3313`**.
   - Updated `J7` footprint to `nerv:Samtec_ESW_2x04_klik` (`1.45 mm` pad / `1.0 mm` drill) and synced `AMASS_XT30PW22_M` courtyard (`y_max = 10.100`).

---

## `vcad` Router & Copper-Pour Engineering Notes (for `vcad` Roadmap)

Rev A2 routing and copper pours were executed in pure Rust using `vcad_ecad_pcb::router::auto::route_all_with_opts`, `vcad_ecad_pcb::copper_pour::fill_zones`, and `vcad_kernel_sheet::poly2d::difference` (zero Python). Concrete gaps observed on this dense 8-layer `85 x 56 mm` board that are worth fixing upstream in `vcad`:

1. **`vcad route` / `fab-prep` grid & plane handling:** From-scratch `vcad route` reached 87.5% completion (`56` split nets, `1` clearance violation); `vcad fab-prep` marked `91` connections infeasible because `MAX_AXIS_CELLS = 48` coarsens grid pitch to `0.36–0.42 mm` on `0.50 mm` QFNs/LQFPs and locks out `In4.Cu` (`+3V3`).
2. **`router::auto` constraints:** Does not enforce `min_hole_clearance` against `PadType::NPTH` drills, starts A* from pad centers rather than existing net vias, exhausts its step budget at `0.05 mm` grid on `85 x 56 mm`, and `power_stitch` emits blind/micro vias instead of respecting a `through_vias_only` flag for standard non-HDI stackups.
3. **`copper_pour::fill_zones` & `write_kicad_pcb`:** `fill_zones` is very fast (`0.51 s` for all 4 full-board planes using exact `poly2d` booleans), and only needs: (a) auto-insetting zone outlines by `min_copper_edge_clearance`, (b) automatic `PadType::NPTH` drill keepouts, (c) priority subtraction across overlapping same-layer zones, and (d) keyhole-bridged `(filled_polygon ...)` serialization in `vcad-ecad-symbols::write_kicad_pcb`.

---

## PCB Fabrication Specification

| Parameter | Value |
| --- | --- |
| Dimensions | `85.0 x 56.0 mm` (rounded credit-card corners, 4x M3 plated mounting holes `H1–H4`) |
| Layer count | 8 layers (`F.Cu`, `In1.Cu`–`In6.Cu`, `B.Cu`) |
| Stackup | JLCPCB **`JLC08161H-3313`** controlled-impedance stackup |
| Finished thickness | `1.6 mm` |
| Copper weight | `1 oz` outer (`F.Cu`, `B.Cu`), `0.5 oz` inner (`In1.Cu`–`In6.Cu`) |
| Material | FR-4 Tg 155+ |
| Solder mask | **Matte Black** (both sides) |
| Silkscreen | **White** (both sides) |
| Surface finish | **ENIG** (electroless nickel immersion gold, RoHS) |
| Via process | Standard through-vias only (`F.Cu..B.Cu`, min `0.15 mm` drill / `0.35 mm` pad, tented/plugged per 8L rules; zero blind/buried/micro vias) |
| Netlist test | Flying-probe / electrical test against `nerv_card_fin.d356` (IPC-D-356 included in `nerv_gerbers.zip`) |
| Conformal coat | Clear acrylic/silicone conformal coat **keeping out** `J1`, `J3`, `J4`, `J5`, `J6` (Tag-Connect SWD pogo pads), `J7` (`klik` HAT socket), `J11–J14`, `J15`, and `H1–H4` mounting rings |

---

## Assembly & Sourcing Summary

- **Total placed components:** **307** across **99 lines** (100% schematic-to-PCB and BOM-to-POS parity verified).
  - **Top (`F.Cu`):** `112` SMT + `6` THT (`J1`, `J11–J14`, `J7`) = `118` parts
  - **Bottom (`B.Cu`):** `183` SMT + `0` THT = `183` parts
  - **Double-sided SMT reflow required** + selective/hand THT soldering for `J1`, `J11–J14`, `J7`.
- **No-Pop / PCB-only footprints (5):** `H1–H4` (M3 mounting holes), `J6` (Tag-Connect `TC2030-IDC-NL` pads).
- **Consigned / Special-Source Connectors:**
  - `J11–J14` (4x AMASS `XT30PW(2+2)-M.G.B`): **Consigned to CircuitHub** (Cam handles).
  - `J1` (1x AMASS `XT90PW(2+2)-M.G.Y`, LCSC `C3040694`): Consigned or LCSC-sourced depending on CM.
  - `J7` (1x Samtec `ESW-104-12-G-D`, elevated 2x4 2.54 mm THT female, 11.05 mm body): Turnkey DigiKey/Mouser (alternates `ESW-104-12-T-D` / `ESW-104-12-F-D`).
- **CPL rotation note:** Verify all polarized/asymmetric footprints (`Q1–Q4`, `Q11–Q25`, `U1–U28`, `J3–J5`, `J15`, `D1–D40`, `C7`, `L4`) in the CM's online placement viewer (CircuitHub / JLCPCB) before releasing assembly.

---

## Package File Inventory

| File | Purpose |
| --- | --- |
| `nerv_gerbers.zip` | Complete fabrication archive (21 files): 15 RS-274X Gerbers (`F_Cu`, `In1–In6_Cu`, `B_Cu`, `F/B_Mask`, `F/B_Paste`, `F/B_Silkscreen`, `Edge_Cuts`), separate Excellon `PTH.drl` + `NPTH.drl`, Gerber X2 drill maps, `.gbrjob`, and IPC-D-356 netlist `nerv_card_fin.d356` |
| `nerv_bom.csv` | Master BOM (rev A3: 99 populated lines + NP lines): RefDes, Qty, Value, Footprint, Manufacturer, MPN, Alternates, Mount, Sourcing, Side, Notes |
| `nerv_bom_circuithub.csv` | CircuitHub-formatted BOM (99 populated lines with Consigned flags and Alternates) |
| `nerv_bom_jlcpcb.csv` | JLCPCB-formatted BOM (`Comment, Designator, Footprint, Manufacturer, MPN, LCSC Part #`, 99 populated lines) |
| `nerv_pos.csv` | Standard KiCad / CircuitHub pick-and-place CSV (307 placements, mm, both sides) |
| `nerv_cpl_jlcpcb.csv` | JLCPCB CPL CSV (`Designator, Mid X, Mid Y, Layer, Rotation`, 307 placements) |
| `nerv_assembly_top.pdf` | Top (`F.Fab` + `F.Silkscreen` + `F.Courtyard` + `Edge.Cuts`) assembly drawing |
| `nerv_assembly_bot.pdf` | Mirrored Bottom (`B.Fab` + `B.Silkscreen` + `B.Courtyard` + `Edge.Cuts`) assembly drawing |
| `nerv_sch.pdf` | Full schematic PDF exported from `electronics/nerv/nerv.kicad_sch` |

---

## Key Verified MPN References

### Rev A2 Additions & Updates

- **5 V Priority Power Mux (`U28`):** Texas Instruments `TPS2116DRLR` (`SOT-583-8`, 2.5 A, 37 mΩ) — [DigiKey TPS2116DRLR](https://www.digikey.com/en/products/detail/texas-instruments/TPS2116DRLR/15205127), [TI TPS2116 datasheet](https://www.ti.com/lit/ds/symlink/tps2116.pdf?ts=1742975444173)
- **75 V 500 mW Zener Clamp (`D2`):** Vishay `BZT52C75-E3-08` (`D_SOD-123`; alt `BZT52C75-HE3_A-08`) — [Vishay BZT52C datasheet](https://www.farnell.com/datasheets/3971308.pdf)
- **Port eFuse Gate Slew Caps (`C304–C704`, qty 5):** Murata `GRM188R72A223KAC4D` (`22 nF`, `100 V`, ±10%, X7R, `0603`) — [Farnell GRM188R72A223KAC4D](https://be.farnell.com/en-BE/murata/grm188r72a223kac4d/cap-0-022uf-100v-mlcc-0603/dp/3581381), [Murata MLCC catalog](https://www.murata.com/-/media/webrenewal/tool/library/common-pdf/dynamic-model/component-list-d-mlcc-2506.ashx?la=en-gb&cvid=20250805040419000000)
- **Main eFuse BST Cap (`C5`):** Murata `GRM188R71E474KA12D` (`0.47 uF`, `25 V`, ±10%, X7R, `0603`) — [DigiKey GRM188R71E474KA12D](https://www.digikey.com/en/products/detail/murata-electronics/GRM188R71E474KA12D/702555)
- **LM5164 Type-3 COT Ripple Network (`R84`, `C89`, `C90`):** Yageo `RC0603FR-07220KL` (`220 kΩ`, 1%, `0603`, [DigiKey](https://www.digikey.com/en/products/detail/yageo/RC0603FR-07220KL/727062)), Murata `GRM155R71H332KA01D` (`3.3 nF`, `50 V`, X7R, `0402`, [DigiKey](https://www.digikey.com/en/products/detail/murata-electronics/GRM155R71H332KA01D/702513)), Murata `GRM1555C1H471JA01D` (`470 pF`, `50 V`, C0G, `0402`, [Murata datasheet](https://www.murata.com/en-eu/api/pdfdownloadapi?cate=luCeramicCapacitorsSMD&partno=GRM1555C1H471JA01D))
- **TPS2116 Priority Divider (`R85`):** Yageo `RC0402FR-0733KL` (`33 kΩ`, 1%, `0402`) — [DigiKey RC0402FR-0733KL](https://www.digikey.com/en/products/detail/yageo/RC0402FR-0733KL/726592)

### Core Power, Interface & Protection Components (Unchanged from Rev A1)

- **100 V Ideal Diode Controller (`U1`):** Texas Instruments `LM5050Q1MK-1/NOPB` (`SOT-23-6`, 100 V abs max; alt `LM5050MK-1/NOPB`) — [TI LM5050-1 datasheet](https://www.ti.com/lit/ds/symlink/lm5050-1.pdf?ts=1792600679667), [TI SNVS629 reverse-polarity note](https://www.ti.com/document-viewer/LM5050-1/datasheet/reverse-input-voltage-protection-with-iq-reduction-snvs6299978)
- **Reverse-Polarity Blocking Diode (`D10`):** Diodes Incorporated `BAV21WS-7-F` (250 V, `SOD-323`; alt Vishay `BAV21WS-E3-08`) — [BAV21WS datasheet](https://www.mouser.com/datasheet/2/115/DIOD_S_A0012992183_1-2513151.pdf)
- **Bidirectional 58 V Input TVS (`D1`):** Littelfuse `SMBJ58CA` (`SMB`, ±93.6 V clamp; alt Bourns `SMBJ58CA`) — [Littelfuse SMBJ58CA](https://www.littelfuse.com/products/overvoltage-protection/tvs-diodes/surface-mount/smbj/smbj58ca)
- **LFPAK56 100 V FETs (`Q4`, `Q11–Q15`, `Q21–Q25`):** Nexperia `PSMN5R5-100YSF` (100 V, 5.6 mΩ max, `SOT669`; alts `PSMN4R8-100YSE`, `PSMN3R9-100YSF`) — [Nexperia NextPower 100V](https://www.nexperia.com/products/mosfets/family/NEXTPOWER-80-100V-MOSFETS/)
- **47 uF 100 V Bulk Cap (`C7`):** Panasonic `EEE-FK2A470SL` (10 x 10.2 mm) — [Panasonic EEE-FK2A470SL](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/lineup/aluminum-electrolytic-capacitors-surface-mount-type/series/133489/model/133523)
- **4-Terminal Kelvin Shunts (`RS1`, `RS11–RS15`):** Vishay `WSK25121L000FEA` (RS1, rev A3), `WSK25122L000FEA`, `WSK2512R0100FEA` — [Vishay WSK2512 datasheet](https://www.vishay.com/docs/30108/wsk2512.pdf)
- **Pre-charge Pulse Resistor (`R10`):** Vishay Dale `CRCW251247R0FKEGHP` (47 Ω 1% 1.5 W pulse-withstanding) — [DigiKey CRCW251247R0FKEGHP](https://www.digikey.com/en/products/detail/vishay-dale/CRCW251247R0FKEGHP/2222074)
- **3.3 V Buck Inductor (`L2`):** Murata `DFE252012P-2R2M=P2` (2.2 uH, 2.2 A Irms / 3.0 A Isat, 1008) — [Murata DFE252012P datasheet](https://www.murata.com/~/media/webrenewal/products/inductor/chip/tokoproducts/wirewoundmetalalloychiptype/m_dfe252012p.ashx)
- **100BASE-T1 CMC (`L4`):** Murata `DLW43MH201XK2L` (200 uH, 1812) — [Murata DLW43MH201XK2L datasheet](https://www.murata.com/products/productdata/8798624481310/QFLC9118.pdf?1749439831000)
- **`klik` HAT Stacking Socket (`J7`):** Samtec `ESW-104-12-G-D` (2x4 2.54 mm, 11.05 mm body, 20 u" gold) — [Samtec ESW datasheet](https://www.mouser.com/datasheet/2/527/esw_th-2854089.pdf)

---

## Rev A2 Connector & Mechanical Pass (post-route)

Applied after the routing in this package was completed, then the whole board was re-poured and re-verified from scratch.

### What changed

1. **XT30 courtyard corrected.** `electronics/nerv/nerv.pretty/AMASS_XT30PW22_M.kicad_mod` had a truncated `F.CrtYd` (`y_max = 10.100`); it now covers the real body at `y_max = 12.250`. The short courtyard was masking a `-1.56 mm` body overlap between `J13` and `J7`.
2. **36 placement moves** driven by `conn_audit` body/courtyard/opposite-side-THT-pad checks, including `J13 (73.27, 26.25)`, `J14 (73.27, 44.25)`, `J6 (71.50, 2.75)`, the `C70/C504/C87/C25/C69` channel row at `y = 31.00`, `U13`, `C500`, `C2`, `C404`, `R86`, and the `Q23/Q24` power-stage cluster. `J7` stayed mechanically fixed at `(73.50, 9.00)`.
3. **`J7` 3D model added.** `electronics/nerv/nerv.3dshapes/Samtec_ESW_2x04_klik.wrl` plus `nerv.pretty/Samtec_ESW_2x04_klik.kicad_mod`, matching Samtec `ESW-104-12-G-D` (2x4, 2.54 mm, 11.05 mm body) so the `klik` HAT stack height is visible in 3D.
4. **Silkscreen fixed.** `SWD`, `SHUNT 1-2`, and `NECK` no longer clip connector bodies or mounting holes; the `NECK` label was shifted clear of `J15`.
5. **High-current pours extended.** `P3_OUT` (`J13`) and `P4_OUT` (`J14`) now carry dedicated solid pours on `In2.Cu`/`In5.Cu`/`In6.Cu` in addition to `F.Cu`, stitched with `0.45/0.25 mm` power vias.

### Re-verified after the changes

- **KiCad 9.0.3 DRC on the final poured board:** `0 errors`, `0 unconnected items` across all 28 copper zones, traces, vias, pads and solder mask.
- **`conn_audit` on the final board:** `0` body collisions, `0` courtyard overlaps, `0` opposite-side THT-pad crowding across `J1, J3, J4, J5, J6, J7, J11–J15` and `H1–H4`.
- **Schematic-to-PCB parity:** still `306 / 306` parts, 0 pad-net mismatches.
- Fab archive re-exported from this board: 21 files (15 RS-274X Gerbers, separate `PTH.drl` / `NPTH.drl`, Gerber X2 drill maps, `.gbrjob`, IPC-D-356). `nerv_pos.csv`, the three BOMs, the JLCPCB CPL, and both assembly PDFs were regenerated from the same board.
- 3D views re-rendered into `electronics/nerv/renders/`.

### Open items before this is fab-ready

1. **`P3_OUT` / `P4_OUT` feed ampacity — accepted with a documented limit (re-verified 2026-12-21).** Both 48 V actuator feeds (`J13.1` from `Q23`, `J14.1` from `Q24`) are DRC-clean and electrically connected, but **neither is a continuous pour-to-pour path.** A brace-matched zone parse + 0.05 mm grid flood shows the `P3_OUT` and `P4_OUT` fills each split into a source-side island and a connector-side island on every pour layer (`F`, `In2`, `In5`, `In6`); the earlier note that `P4_OUT` had a pour-to-pour path was incorrect. A combined pour+trace+via flood confirms both nets conduct end-to-end, but the source→load current is funneled across the split-pour gap through a `<= 0.25 mm` trace/via network (`0.11 mm` at the `Q23` drain escape on `P3_OUT`; `P4_OUT` is `0.25 mm` throughout), stitched with `0.45/0.25 mm` power vias (14 on `P3_OUT`, 22 on `P4_OUT`). A single `0.25 mm`/1 oz trace is a ~1 A-class conductor (conservative, ~10 °C rise), so the aggregate ampacity depends on parallel bridging paths and is **not a guaranteed 15-20 A pour path**. Overcurrent is hard-bounded by each port's `TPS48111` eFuse (`2 mΩ` shunt, `20 A` IOC blanked / `30 A` instant, `0.22 s` OC timer + thermal shutdown). **Rev A2 current assumption:** each actuator port is intended for the `torc` chain's `10 A` continuous / `20 A` peak (≤200 ms), with the `30 A` eFuse as the backstop and the `XT30PW`'s `15 A` / `30 A`-1 min as the connector limit — do **not** treat `P3_OUT`/`P4_OUT` as a 15-20 A pour-class path, and verify bottleneck (bridging-trace) heating by DC-drop/thermal calc or measurement (or derate) before sustained operation near `10 A`. A true multi-millimetre pour would need a routing pass ripping the foreign bundle crossing the corridor (`P3_SRC`, `P3_GB`, `PHY_TRDA/VDDA/VDDIO`, `Y4_OSC1/2`, `PHY_INT`, `PHY_VDDA`, `+3V3`, `I2C_*`) or a placement change — not a pour tweak.
2. **`electronics/nerv/nerv.loon` placement/model sync (done, verify on next regen).** The 36 placement moves are now written back into the `EcadPlace` / `EcadPlaceBack` entries in `nerv.loon`, matching `place/nerv_card_fin.kicad_pcb` to within 0.005 mm. The `J7` footprint is `nerv:Samtec_ESW_2x04_klik` and its `kicad_mod` now points at `nerv.3dshapes/Samtec_ESW_2x04_klik.wrl`; the XT30 courtyard fix lives in `nerv.pretty/AMASS_XT30PW22_M.kicad_mod`, which `nerv.loon` references by name. The committed package is still generated from `place/nerv_card_fin.kicad_pcb`, so run a loon-to-pcb regen and diff before trusting the two paths to agree.
3. **Nothing has been uploaded, quoted, or ordered.** Rev A2 fab still requires Cam's explicit go.

## Polarity, supply-parts, copper and bridge checks

Required before any order: [LOON.md](../../../LOON.md), "Before a board can be ordered", items 6 to 9. A blank or outdated row blocks the order. If the board changes, run them again.

| Check | Board commit | Check's commit | Result | Read by |
|---|---|---|---|---|
| `shared/polarity-check` | – | – | **not run on this package** | – |
| multisim `hart-check run=clamps` | – | – | **not run on this package** | – |
| `shared/supply-parts` | – | – | **not run on this package** | – |
| `shared/bridge-check` | – | – | **not run on this package** | – |
| `shared/copper-check` | 8c8e645 | 05b1057 | No via or trace is laid by hand in the Loon. All 1392 vias, 14075 traces of the board are in the fab files. Areas: 3 of the Loon's 4 are on the board and filled. `+3V3` on In4 is 0.35 mm smaller on every side. **26 more are only on the board**, among them `VIN`, `VIN_RAW` and all port outputs. How well they're filled isn't checked | – |
