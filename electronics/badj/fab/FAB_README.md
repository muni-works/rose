# badj v0.1 — Fabrication & Assembly Package

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../../electronics/BEFORE_FIRST_SESSION.md).

Generated from `electronics/badj/badj.loon`, `electronics/badj/badj.kicad_sch`, and `electronics/badj/badj.kicad_pcb` using `vcad 0.11.0` and KiCad 9.0.3 (`kicad/kicad:9.0.3`). Board silkscreen code: `FEEAC9F`.

> **DO NOT ORDER badj v0.1. On fab hold since 2026-12-22. Don't upload it or get a quote either.**
> No fault is known in the design, but the order gate in [`LOON.md`](../../../LOON.md) hasn't been passed:
> - The files in this folder and both reports named below come from KiCad 9.0.3. The gate counts only KiCad 10.0.9 with the zones refilled.
> - The copper, 391 traces and 98 vias, is only in `badj.kicad_pcb`, not in `badj.loon`, so the board can't be made again from its source.
> - The display cable hasn't been checked on a real `GDEY0213Z98`, see "Open pre-fab findings" below.
>
> Lift this only when the copper is in the Loon, the display cable has been checked, the gate has passed with KiCad 10.0.9 on a board made from it, new fab files are made, and Cam approves the order.

---

## Verification & Pre-Fab Audit Status

- **KiCad 9.0.3 ERC (`electronics/badj/erc.rpt`):** `0 errors`, `55 benign warnings` (`41` `vcad` symbol-library configuration notes, `8` `pin_to_pin` unspecified/passive pins, `5` `global_label_dangling`, `1` `no_connect_connected`).
- **KiCad 9.0.3 DRC (`electronics/badj/drc.rpt`, `--severity-error`):** `0 DRC violations`, `0 unconnected pads`, `0 footprint errors`. With `--severity-all` and the KiCad libraries configured: `26 benign warnings` (`17` silkscreen text heights below the 0.8 mm default, `5` silkscreen overlaps, `4` silkscreen clipped by solder mask), all on the decorative badge art and labels.
- **Schematic parity (`--schematic-parity`):** `24 benign warnings`: `18` single-pin no-connect net conflicts (`17` unused `U1` GPIO pads plus `U2.4` NC), `2` `PWR_FLAG` symbols without footprints (`PF1`, `PF2`), and `4` `H1–H4` BOM-exclude attribute mismatches.
- **Loon ↔ PCB parity:** `39 / 39` footprints, `39 / 39` values, `39 / 39` placements, and `145 / 145` connected pins match, with `0` mismatches (`17` unused `U1` pads carry no net).
- **Loon ↔ schematic parity:** `39 / 39` symbols, values and footprints match; `34 / 35` named nets match exactly. `NC_U2_4` (single-pin net on the `U2.4` no-connect pin) is exported by KiCad as `unconnected-(U2-NC-Pad4)`; the `17` unused `U1` pins are likewise `unconnected-*`.
- **BOM-to-POS parity:** `35 / 35` placed refs match `badj_pos.csv` (`19` grouped BOM lines; `4` NP mounting holes `H1–H4`; `1` off-board module `DS1`). `Qty` sums to `35`; every populated line has an MPN.
- **POS ↔ CPL parity:** `35 / 35` rows match position, layer and rotation (`badj_cpl_jlcpcb.csv`).
- **CPL rotation checks:** `14 / 14` checked parts (`J1–J3`, `U1`, `U2`, `U5`, `U6`, `Q1`, `L1`, `D1–D3`, `JP_STOP`, `SW_PWR`) match the PCB footprint rotation and side; pin-1 datums below.
- **Connector mating:** `J2` (`TSW-104-07-G-D`, `B.Cu`) pad coordinates match `nerv` `J7` (`ESW-104-12-x-D`) at pins 1–8 with `0.00 mm` error (`(73.50, 9.00)`, `(73.50, 11.54)`, `(76.04, 9.00)`, `(76.04, 11.54)`, `(78.58, 9.00)`, `(78.58, 11.54)`, `(81.12, 9.00)`, `(81.12, 11.54)`). Pinout matches `nerv` `J5`/`J7` 1:1.
- **E-Ink FPC:** the panel pins reach the right nets per `GDEY0213Z98` datasheet Section 5, through a reversed `J3` (pad = 25 − panel pin, table below). Panel pins: (`1 NC`, `2 GDR`, `3 RESE`, `4 NC`, `5 VSH2`, `6 TSCL`, `7 TSDA`, `8 BS1 = GND` for 4-wire SPI, `9 BUSY`, `10 RES#`, `11 D/C#`, `12 CS#`, `13 SCL`, `14 SDA`, `15 VDDIO`, `16 VCI`, `17 VSS`, `18 VDD`, `19 VPP`, `20 VSH1`, `21 VGH`, `22 VSL`, `23 VGL`, `24 VCOM`).
- **ESD arrays (`TPD4E05U06DQAR`, 4 flow-through channels, 5.5 V working):** `U5` protects `STOP_NC` (pins 1/10), `BTN_PWR` (2/9), `+5V` (4/7), `I2C_SDA` (5/6); `U6` protects `I2C_SCL` (1/10), `PANEL_INT` (2/9), `ARM_STAT` (4/7), channel 4 (5/6) grounded; `GND` on pins 3/8. `PWR_FLAG` nets `GND` and `+5V`.

### `U1` pin map (`STM32G031K8T6`, LQFP-32)

The alternate functions below were checked against ST DS12992 Rev 4 (Figure 7 LQFP32 pinout; Table 13 Port A and Table 14 Port B AF maps), and cross-checked against the CubeMX-derived `stm32-data` record for `STM32G031K8`. The display SPI uses the `SPI1` hardware peripheral, and the host bus uses the `I2C1` hardware peripheral as a target at `0x3C`. `I2C1` was chosen over `I2C2` because only `I2C1` supports wakeup from Stop mode on an address match (DS12992 Table 8, I2C implementation).

| Pin | Port | Net | Function | AF | Notes |
| ---: | --- | --- | --- | :---: | --- |
| 4 | VDD/VDDA | `+3V3` | supply | — | `C12`, `C13`, `C17` |
| 5 | VSS/VSSA | `GND` | supply | — | |
| 6 | PF2-NRST | `NRST` | reset | — | `R2` 10k pull-up, `C14` 100n |
| 7 | PA0 | `EPD_BUSY` | GPIO in | — | |
| 8 | PA1 | `EPD_RST` | GPIO out | — | |
| 9 | PA2 | `EPD_DC` | GPIO out | — | |
| 10 | PA3 | `EPD_CS` | GPIO out | — | software NSS (CS held across command and data) |
| 12 | PA5 | `EPD_SCK` | `SPI1_SCK` | AF0 | |
| 13 | PA6 | `ARM_STAT` | GPIO | — | `SPI1_MISO` AF is left unused (SPI1 runs transmit-only or half-duplex on MOSI) |
| 14 | PA7 | `EPD_MOSI` | `SPI1_MOSI` | AF0 | `BIDIMODE` half-duplex allows reading SSD1680 registers on the same line |
| 15 | PB0 | `PANEL_INT` | GPIO | — | pull-up on nerv |
| 24 | PA13 | `SWDIO` | `SWDIO` | AF0 | `J4` pin 2 |
| 25 | PA14-BOOT0 | `SWCLK` | `SWCLK` | AF0 | `J4` pin 3, unchanged; the BOOT0 function is used only if the boot-selector option bit enables it (DS12992 §3.5) |
| 30 | PB6 | `I2C_SCL` | `I2C1_SCL` | AF6 | pull-up on nerv |
| 31 | PB7 | `I2C_SDA` | `I2C1_SDA` | AF6 | pull-up on nerv |

Bonus: PB6/PB7 are also the ST system bootloader's I2C pins (DS12992 §3.5, AN2606), so `U1` can be reflashed from nerv over `J2` with no SWD connection.

Unused pins (no net): 1 PB9, 2 PC14-OSC32_IN, 3 PC15-OSC32_OUT, 11 PA4, 16 PB1, 17 PB2, 18 PA8, 19 PA9, 20 PC6, 21 PA10, 22 PA11 [PA9], 23 PA12 [PA10], 26 PA15, 27 PB3, 28 PB4, 29 PB5, 32 PB8. No LSE crystal is fitted and PC14/PC15 are left free. Firmware should configure the unused pins as analog inputs.

Change from the 2026-12-21 package (the previous map was not on hardware SPI or I2C AF pins): `EPD_SCK` PA4 (11) → PA5 (12); `EPD_MOSI` PA6 (13) → PA7 (14); `ARM_STAT` PA7 (14) → PA6 (13); `I2C_SCL` PA15 (26) → PB6 (30); `I2C_SDA` PB3 (27) → PB7 (31). Only the copper at `U1` changed (B.Cu stubs at pads 12–14 and 30, `ARM_STAT` via-in-pad on pad 13, `I2C_SDA` via-in-pad on pad 31, `I2C_SCL`/`I2C_SDA` extended on `In2.Cu`). The two via-in-pads have since been moved out of the pads. Placement, BOM, POS and CPL are unchanged.

### Display cable path (`J3`)

The panel sits with its left edge 1.0 mm inside the board edge. Its tail folds around that edge and into `J3`, which faces it from the back.

![Tail folded around the left edge into J3 (render, socket simplified)](../render/badj_epd_back.png)

| Check | Needed | Available, worst case | Result |
| --- | --- | --- | --- |
| Tail length | 13.18 mm: 1.0 (panel edge to board edge) + 5.03 (bend, R 1.6) + 5.05 (board edge to `J3` mouth) + 2.1 (insertion) | 14.0 mm (14.30 ± 0.3) | pass, 0.82 mm spare |
| Exposed contact | 3.0 mm min | 3.36 mm (3.66 ± 0.3) | pass |
| Tip thickness | 0.30 ± 0.03 mm | 0.30 ± 0.03 mm | pass |
| Stiffener clear of the bend | 7.15 mm of straight run at the tip | 6.5 mm (6.00 ± 0.5) | pass, 0.65 mm spare |
| Contact side | contacts on both sides of the socket | either | pass |
| Bend radius | about 1.6 mm available | not in the panel datasheet | **unknown** |

The bend assumes the tail leaves the panel 0.45 mm above `F.Cu` and enters `J3` about 1.15 mm below `B.Cu` (scaled from the drawing). The 2.1 mm insertion is read from the socket's section view. A longer tail (up to 14.6 mm) leaves up to 1.4 mm of slack in the fold.

Pin order, from the `J3` drawing (circuit 1 at the left with the terminals up and the mouth down) and the panel drawing (pin 1 at the top with the tail to the left):

| Panel pin | Panel signal | `J3` pad | Net | y (mm) |
| ---: | --- | ---: | --- | ---: |
| 1 | NC | 24 | `NC_J3_24` | 22.25 |
| 2 | GDR | 23 | `EPD_GDR` | 22.75 |
| 3 | RESE | 22 | `EPD_RESE` | 23.25 |
| 4 | NC | 21 | `NC_J3_21` | 23.75 |
| 5 | VSH2 | 20 | `EPD_VSH2` | 24.25 |
| 6 | TSCL | 19 | `EPD_TSCL` | 24.75 |
| 7 | TSDA | 18 | `EPD_TSDA` | 25.25 |
| 8 | BS1 | 17 | `GND` | 25.75 |
| 9 | BUSY | 16 | `EPD_BUSY` | 26.25 |
| 10 | RES# | 15 | `EPD_RST` | 26.75 |
| 11 | D/C# | 14 | `EPD_DC` | 27.25 |
| 12 | CS# | 13 | `EPD_CS` | 27.75 |
| 13 | SCL | 12 | `EPD_SCK` | 28.25 |
| 14 | SDA | 11 | `EPD_MOSI` | 28.75 |
| 15 | VDDIO | 10 | `+3V3` | 29.25 |
| 16 | VCI | 9 | `+3V3` | 29.75 |
| 17 | VSS | 8 | `GND` | 30.25 |
| 18 | VDD | 7 | `EPD_VDD` | 30.75 |
| 19 | VPP | 6 | `EPD_VPP` | 31.25 |
| 20 | VSH1 | 5 | `EPD_VSH1` | 31.75 |
| 21 | VGH | 4 | `EPD_PREVGH` | 32.25 |
| 22 | VSL | 3 | `EPD_VSL` | 32.75 |
| 23 | VGL | 2 | `EPD_PREVGL` | 33.25 |
| 24 | VCOM | 1 | `EPD_VCOM` | 33.75 |


`J3` land pattern against the Hirose `FH12-24S-0.5SH` it replaces, relative to the pad row:

| | GUOCONN | FH12 |
| --- | --- | --- |
| Signal pads | 0.3 × 1.2 mm, 0.5 mm pitch | 0.3 × 1.3 mm, 0.5 mm pitch |
| Tabs | 1.8 × 2.0 mm | 1.8 × 2.2 mm |
| Tab centres | ±7.40 mm | ±7.65 mm |
| Pad row to tab centres | 3.15 mm | 3.25 mm |
| Outer edge of pads to far edge of tabs | 4.75 mm | 5.0 mm |

### What lives only in `badj.kicad_pcb`

Parts, nets, placement, the outline and the panel window are generated from `badj.loon`. These are not in Loon yet:

- all copper: 391 traces and 98 vias
- the stackup, solder-mask and silkscreen colours, and ENIG finish
- the placement of the board-wide silkscreen art (its source is `badj.pretty/BADJ_SILK_ART.kicad_mod`)

The `J3` land pattern and the art under the panel are KiCad footprints in `badj.pretty/`, placed by Loon. To regenerate, add `electronics/badj` to `VCAD_KICAD_FOOTPRINTS`.

### Open pre-fab findings

- **FAB-BLOCKING: check the display cable on a real `GDEY0213Z98` before ordering.** The cable path below comes from drawings only. Confirm that panel pin 1 is at the top with the tail to the left, which side the contacts face, the exposed contact length, and that the tail survives the fold. No panel is on hand to test with, so none of this has been checked. The panel drawing puts the contacts on the front of the tail, so after the fold they should face away from the board. The `J3` drawing appears to show contacts on both sides but doesn't say so in words, so test that the panel makes contact this way round. Not caught by ERC, DRC or the parity checks.
- **`J3` part and the off-centre display: approved 2026-12-22, needs a real-panel check before fab.** GUOCONN `0.5K-GX-24PWB-R` replaces Hirose `FH12-24S-0.5SH(55)`.
- **FAB-BLOCKING: choose the board-edge and hole limits.** `badj.kicad_pro` uses 0.30 mm copper to edge, 0.15 mm copper to hole and 0.25 mm hole to hole, but nobody chose these for this board. Take them from the fab's published limits and put them in `badj.loon` with the fab's page as the source. Also check that 0.30 mm to the edge is enough for how the board gets separated (routed or V-cut): copper sits at exactly 0.30 mm in 4 places.
- **FAB-BLOCKING: widen the power traces and add a ground pour.** `+5V`, `+3V3` and nearly all of `GND` run at the 0.15 mm minimum width, and there is no ground plane. At the 150 mA limit in `SPEC.md`, heating isn't expected to be a problem. The concern is noise and voltage drop around the display's boost circuit. DRC can't flag this, because no separate width is set for power nets.

The last two can change the copper, so do them together once the panel has been tested, then check the board once.

Not fab-blocking:

- **Orange silkscreen (`#FF6600`) is non-standard.** Confirm CM capability before ordering; white silkscreen is the functional fallback.
- **`C10` (`VCOM`) bias margin.** The selected `GCM188R71E105KA64D` (`1 µF 25 V X7R 0603`) must hold `>0.25 µF` effective at 18 V DC bias per the SSD1680 reference requirement; confirm with the vendor DC-bias tool.
- **Outline note.** The routed board is an 85.0 × 56.0 mm rounded rectangle with 2.0 mm corner radius and no key slot, matching the `nerv` outline. `electronics/STANDARD.md` is not present in this repository; `SPEC.md` was updated to the actual v0.1 outline. A key-slot requirement would be a mechanical change.

---

## PCB Fabrication Specification

| Parameter | Value |
| --- | --- |
| Dimensions | `85.0 × 56.0 mm`, `2.0 mm` corner radius, 4× M3 plated mounting holes `H1–H4` |
| Layer count | 4 (`F.Cu`, `In1.Cu`, `In2.Cu`, `B.Cu`) |
| Stackup | `F.Cu` 35 µm / prepreg 0.21 mm / `In1.Cu` 35 µm / core 1.04 mm / `In2.Cu` 35 µm / prepreg 0.21 mm / `B.Cu` 35 µm, FR-4 (εr 4.5) |
| Finished thickness | `1.6 mm` |
| Copper weight | 1 oz (35 µm) all layers |
| Solder mask | Matte black both sides (`#121316`), `0 mm` pad expansion |
| Silkscreen | Orange both sides (`#FF6600`) — confirm CM capability |
| Surface finish | ENIG |
| Min trace / clearance | `0.15 mm` / `0.15 mm` |
| Vias | `0.45 mm` pad / `0.25 mm` drill, through-vias only (`98` PTH vias; no blind/buried vias, and none in SMD pads, so no filled or capped vias needed) |
| Netlist test | Flying probe / electrical test against `badj.d356` (IPC-D-356 in `badj_gerbers.zip`) |
| Conformal coat | Keep clear of `J1`, `J2`, `J3`, `J4`, `JP_STOP`, `SW_PWR`, the E-Ink FPC, `H1–H4` GND pads, and the display face |

### Drill summary

- Plated (148 holes): `0.25 mm × 98` vias; `0.50 mm × 32` (`H1–H4` stitching); `0.65 mm × 4` (`J4`); `1.00 mm × 10` (`J2` ×8 + `JP_STOP` ×2); `3.20 mm × 4` (`H1–H4`).
- Non-plated: 0 holes (`badj-NPTH.drl` is empty; all holes are plated).

---

## Assembly & Sourcing Summary

- **Total placed PCB components:** `35` across `19` unique MPN lines.
  - **Top (`F.Cu`):** `1` SMT (`J1`) + `4` NP mounting holes (`H1–H4`).
  - **Bottom (`B.Cu`):** `31` SMT + `3` THT (`J2`, `J4`, `JP_STOP`).
  - **Off-board:** `DS1` `GDEY0213Z98` 2.13" E-Ink panel, mates `J3` via its 24-pin FPC; not in POS/CPL.
- **Double-sided assembly:** bottom reflow for 31 SMT parts; top reflow for `J1`; selective or hand THT for `J2`, `J4`, `JP_STOP`.
- **No-Pop footprints (4):** `H1–H4` (M3 mounting holes).
- **Sourcing:** all 35 PCB parts are sourced by MPN, and all 19 lines in `badj_bom_jlcpcb.csv` carry an LCSC part number. JLCPCB stock was read on 2026-12-22 and will change: 17 lines in stock (lowest: `J4` 55, `J2` 100, `U2` 234; `J3` 910) and 2 at zero (`C3–C5`, `J1`). In-stock alternates for those 2 are listed in the file. The capacitors match on value, voltage, dielectric and size. The `J1` alternate (SHOU HAN `SH-SM08B-GHS-TB(LF)(SN)`, `C42376901`) fits the `J1` footprint on paper, but mating with a JST GH plug is unproven; `J1` stays JST. `JP_STOP` requires the `SNT-100-BK-G` 2.54 mm shunt (fitted on bench). `DS1` is an off-board module, ordered separately/consigned.

### CPL rotation check (`J1–J3`, `U1`, `U2`, `U5`, `U6`, `Q1`, `L1`, `D1–D3`, `JP_STOP`, `SW_PWR`)

Rotation columns: PCB footprint angle and exported CPL angle (`-90` = `270`). Pin-1 global coordinates are in board mm.

| Ref | Footprint | Side | PCB rot | CPL rot | Pin-1 (X, Y) | Pin-1 net | Datum |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| `J1` | `JST_GH_SM08B-GHS-TB_1x08-1MP_P1.25mm_Horizontal` | top | 180 | 180 | (56.37, 5.65) | `GND` | pin 1, right end of pad row |
| `J2` | `PinHeader_2x04_P2.54mm_Vertical` | bottom | 270 | -90 | (73.50, 9.00) | `GND` | pin 1 = nerv J7 pin 1 |
| `J3` | `GUOCONN_0.5K-GX-24PWB-R_1x24-1MP_P0.50mm_Horizontal` | bottom | 90 | 90 | (10.15, 33.75) | `EPD_VCOM` | pin 1 (`VCOM`, panel pin 24), bottom end; pin 24 at y 22.25 |
| `U1` | `LQFP-32_7x7mm_P0.8mm` | bottom | 90 | 90 | (47.30, 32.18) | (NC pad) | pin 1 marker; VDD pin 4 at upper-left of pad 4 row |
| `U2` | `SOT-23-5` | bottom | 0 | 0 | (62.86, 22.95) | `+5V` | pin 1 = VIN; pin 5 = `+3V3` |
| `U5` | `USON-10_2.5x1.0mm_P0.5mm` | bottom | 0 | 0 | (48.62, 10.80) | `STOP_NC` | pin 1 = channel 1, left column top |
| `U6` | `USON-10_2.5x1.0mm_P0.5mm` | bottom | 0 | 0 | (55.12, 10.80) | `I2C_SCL` | pin 1 = channel 1, left column top |
| `Q1` | `SOT-23` | bottom | 0 | 0 | (18.06, 9.95) | `EPD_GDR` | pin 1 = gate; pin 2 source, pin 3 drain |
| `L1` | `L_Changjiang_FNR3015S` | bottom | 0 | 0 | (17.85, 13.60) | `+3V3` | pin 1 = `+3V3`; pin 2 = `EPD_SW` |
| `D1` | `D_SOD-123` | bottom | 0 | 0 | (24.35, 16.50) | `EPD_PREVGH` | pin 1 = cathode (band) |
| `D2` | `D_SOD-123` | bottom | 0 | 0 | (17.85, 18.50) | `EPD_C_MID` | pin 1 = cathode (band) |
| `D3` | `D_SOD-123` | bottom | 0 | 0 | (29.85, 14.00) | `GND` | pin 1 = cathode (band) |
| `JP_STOP` | `PinHeader_1x02_P2.54mm_Vertical` | bottom | 0 | 0 | (68.00, 47.00) | `GND` | pin 1 = GND; pin 2 = `STOP_NC` |
| `SW_PWR` | `SW_SPST_EVQP7A` | bottom | 0 | 0 | (54.20, 47.22) | `BTN_PWR` | pin 1 = `BTN_PWR`; pin 2 = GND |

**CPL rotation note:** rotations are the KiCad board-frame angles exported by `kicad-cli pcb export pos` and carried unchanged into `badj_cpl_jlcpcb.csv`. Bottom-side parts are on `B.Cu`; verify all 14 parts above in the CM's online placement viewer (mirror and rotation offsets) before releasing assembly.

---

## Package File Inventory

| File | Purpose |
| --- | --- |
| `badj_gerbers.zip` | Complete fabrication archive (19 files): 13 RS-274X Gerbers (`F_Cu`, `In1_Cu`, `In2_Cu`, `B_Cu`, `F/B_Mask`, `F/B_Paste`, `F/B_Silkscreen`, `F/B_Fab`, `Edge_Cuts`), Excellon `PTH.drl` + `NPTH.drl`, Gerber X2 drill maps, `.gbrjob`, and IPC-D-356 netlist `badj.d356` |
| `badj_bom.csv` | Master BOM (21 lines: 19 populated PCB lines covering 35 parts, 1 NP line `H1–H4`, 1 off-board line `DS1`): RefDes, Qty, Value, Footprint, Manufacturer, MPN, Alternates, Mount, Sourcing, Side, Notes |
| `badj_bom_circuithub.csv` | CircuitHub-formatted BOM (19 populated lines with Sourcing and Alternates) |
| `badj_bom_jlcpcb.csv` | JLCPCB-formatted BOM (`Comment, Designator, Footprint, Manufacturer, MPN, LCSC Part #`, JLCPCB library, dated stock and in-stock alternates; 19 populated lines) |
| `badj_pos.csv` | KiCad position CSV (35 placements, mm, both sides) |
| `badj_cpl_jlcpcb.csv` | JLCPCB CPL CSV (`Designator, Mid X, Mid Y, Layer, Rotation`, 35 placements) |
| `badj_assembly_top.pdf` | Cropped black-and-white top assembly (`F.Fab` + `F.Silkscreen` + `Edge.Cuts`) |
| `badj_assembly_bot.pdf` | Cropped mirrored black-and-white bottom assembly (`B.Fab` + `B.Silkscreen` + `Edge.Cuts`) |
| `badj_sch.pdf` | Schematic PDF exported from `electronics/badj/badj.kicad_sch` |
| `FAB_README.md` | This file |

---

## Key Verified MPNs

- **`U1`:** STMicroelectronics `STM32G031K8T6` (LQFP-32, I2C `0x3C`).
- **`U2`:** Diodes Inc. `AP2112K-3.3TRG1` (3.3 V, 600 mA LDO).
- **`DS1`:** Good Display `GDEY0213Z98` (2.13" 250×122 BWR E-Ink, SSD1680, off-board).
- **`J1`:** JST `SM08B-GHS-TB(LF)(SN)` (GH-8 horizontal, mates `nerv` J5).
- **`J2`:** Samtec `TSW-104-07-G-D` (2×4 2.54 mm THT, mates `nerv` J7 `ESW-104-12-x-D`; corrected on 2026-12-22 from `TSW-204-07-G-D`, which has 5.08 mm pitch).
- **`J3` (approved 2026-12-22, needs a real-panel check before fab):** GUOCONN `0.5K-GX-24PWB-R` (24P 0.5 mm ZIF, contacts on both sides).
- **`J4`:** Samtec `FTS-104-01-L-S` (1×4 1.27 mm THT internal SWD).
- **`JP_STOP`:** Samtec `TSW-102-07-G-S` + `SNT-100-BK-G` shunt (service-bay NC stop).
- **`SW_PWR`:** Panasonic `EVQ-P7A01P` (service-bay momentary tactile).
- **`U5, U6`:** TI `TPD4E05U06DQAR` (USON-10 flow-through ESD arrays).
- **`Q1`:** Alpha & Omega `AO3400A` (boost N-MOSFET; alternates `Si1308EDL-T1-GE3`, `Si1304BDL`, `NX3008NBK`).
- **`L1`:** APV `PNR3015-470M` (47 µH, 3.0×3.0 mm; alternates `CDRH2D18/LDNP-470NC` Sumida, `FNR3015S470MT` cjiang 440 mA).
- **`D1–D3`:** onsemi `MBR0530T1G` (30 V, 500 mA Schottky, `SOD-123`).
- **`R1`:** Yageo `RC0603FR-072R2L` (2.2 Ω 1%, `RESE`); **`R2, R3`:** Yageo `RC0402FR-0710KL` (10 kΩ 1%).
- **Capacitors:** Murata `GRM188R61A105KA61D` (1 µF 10 V X5R 0603), TDK `C1608X5R1H105K080AB` (1 µF 50 V X5R 0603), Murata `GCM188R71E105KA64D` (1 µF 25 V X7R 0603), Murata `GRM155R71C104KA88D` (100 nF 16 V X7R 0402), Samsung Electro-Mechanics `CL05A475MP5NRNC` (4.7 µF 10 V X5R 0402).
- **`H1–H4`:** non-populated 3.2 mm plated M3 mounting holes (`MountingHole_3.2mm_M3_Pad_Via`).

## Polarity, supply-parts, copper and bridge checks

Required before any order: [LOON.md](../../../LOON.md), "Before a board can be ordered", items 6 to 9. A blank or outdated row blocks the order. If the board changes, run them again.

| Check | Board commit | Check's commit | Result | Read by |
|---|---|---|---|---|
| `shared/polarity-check` | 8c8e645 | 6303643 | 0 backwards, 0 on the wrong symbol, 0 undecided after reading `D1` and `D2`, 4 ok | loon-sot, [`polarity_readings.json`](polarity_readings.json) |
| multisim `hart-check run=clamps` | 8c8e645 | da26f0a (`claude/multisim-boards`) | 0 wrong, 3 not decided by the program: `D1`, `D2`, `D3`. All three read by hand and right | loon-sot: same circuit as SSD1680 rev 0.14, figure 13-1. `D3` runs from the pump capacitor to ground there too |
| `shared/supply-parts` | 8c8e645 | 8318880 | **Not finished:** 0 wrong, 3 ok (`U2`, `U5`, `U6`), **1 not checked: `U1`** (STM32G031). ST's sheet hasn't been read | – |
| `shared/bridge-check` | – | – | Doesn't apply: the board has no pack voltage | – |
| `shared/copper-check` | 8c8e645 | 05b1057 | No copper is laid by hand in the Loon. All 98 vias, 391 traces of the board are in the fab files. No copper areas | – |

**The panel's own circuit** (`J3`, chip SSD1680 on the panel), read by hand against its sheet, rev 0.14, figure 13-1 and table 13-1 (loon-sot, 2026-12-22). All 24 contacts and every part match, except:

- **`L1` not checked:** the sheet wants 47 µH for 500 mA. The maker's sheet for `PNR3015-470M` hasn't been read. The alternate `FNR3015S470MT` is listed at 440 mA, so don't use it without a check.
- **`C10` not checked:** at least 0.25 µF has to be left at 18 V. The maker's curve hasn't been read.
- **`Q1`** (AO3400A) may need up to 1.45 V at its gate; the sheet asks for 1.3 V at most. Its resistance at 2.5 V is far below the limit, so I expect it to work. Test it on the first board.
- **`C16`** on VPP isn't in the sheet's circuit, which leaves that pin open.
