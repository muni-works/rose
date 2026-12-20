# nerv Rev A1 — Fabrication & Assembly Package

Generated from `main` commit `b774cdd` (`electronics/nerv/place/nerv_card_fin.kicad_pcb` and `electronics/nerv/nerv.kicad_sch`) using KiCad 9.0.3 (`kicad/kicad:9.0.3`).

> **DO NOT UPLOAD, QUOTE, OR ORDER WITHOUT CAM'S EXPLICIT GO.**

---

## Pre-Fab Engineering Holds (Read Before Cutting Boards)

1. **BLOCKING PCB BUG — `L4` (`DLW43MH201XK2L` 100BASE-T1 CMC) Pins 3 & 4 Swapped**
   - On `nerv_card_fin.kicad_pcb` (`Inductor_SMD:L_CommonModeChoke_Coilcraft_1812CAN`), pads run counterclockwise: `1` = `(-0.865, +1.84)` = `T1_DP`, `2` = `(-0.865, -1.84)` = `T1_P`, `3` = `(+0.865, -1.84)` = `T1_DM`, `4` = `(+0.865, +1.84)` = `T1_N`.
   - Both the [Murata DLW43MH201XK2L datasheet](https://www.murata.com/products/productdata/8798624481310/QFLC9118.pdf?1749439831000) and [Coilcraft 1812CAN datasheet](https://www.mouser.com/pdfDocs/1812can.pdf) wind `1 <-> 2` and `4 <-> 3` in parallel (dots on Pins 1 & 4 at `Y = +1.84`).
   - Wiring `3 = T1_DM` and `4 = T1_N` drives differential 100BASE-T1 currents anti-parallel through the core, presenting 200 uH series common-mode impedance — **100BASE-T1 Ethernet to `nogn` will not link**.
   - **Required fix before fab:** swap `L4` Pin 3 (`T1_N`) and Pin 4 (`T1_DM`) in `electronics/nerv/nerv.loon` and `electronics/nerv/place/nerv_card_fin.kicad_pcb`, re-verify DRC, and re-export Gerbers + IPC-D-356.

2. **BOM FIX APPLIED — `C7` Changed from 100 uF to 47 uF 100 V (`CP_Elec_10x10.5`)**
   - No 100 uF 100 V SMD electrolytic exists in a `10 x 10.5 mm` can: Panasonic's [EEH-ZA hybrid series](https://www.mouser.com/catalog/specsheets/Panasonic_7-10-2023_Capacitor%20Hybrid%20SMD%20Hi%20Temp%20(EEH-ZA%20Series)%20051021.pdf) tops out at 80 V, and 100 uF 100 V SMD cans (`EEV-FK2A101M`) are `16 x 16.5 mm`.
   - BOM specifies **Panasonic `EEE-FK2A470SL`** (47 uF, 100 V, 10 x 10.2 mm, 105 C, [Panasonic catalog](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/lineup/aluminum-electrolytic-capacitors-surface-mount-type/series/133489/model/133523)). Alternates: Nichicon `UUX2A470MNL1GS` (47 uF 100 V, 10 x 10.5 mm) or Panasonic `EEH-ZA1K470P` (47 uF 80 V low-ESR hybrid, 10 x 10.2 mm).

3. **BOM FIX APPLIED — Vishay `WSK2512` Shunt MPN Codes (`RS1`, `RS11–RS14`)**
   - Per the [Vishay WSK2512 datasheet](https://www.vishay.com/docs/30108/wsk2512.pdf), values below `0.01 Ohm` use an `L` decimal designator (`0L500`, `2L000`), not `R`:
     - `RS1` (0.5 mOhm): `WSK25120L500FEA` (replaces schematic comment `WSK2512R0005FEA`).
     - `RS11–RS14` (2.0 mOhm): `WSK25122L000FEA` (replaces schematic comment `WSK2512R0020FEA`).
     - `RS15` (10 mOhm): `WSK2512R0100FEA` (unchanged).

4. **KNOWN REV-A VOLTAGE NOTE — `U1` (`LM74700-Q1`) vs `D1`/`D3` (`SMBJ58A`)**
   - Tracked in `SPEC.md`: `LM74700QDBVRQ1` has a 65 V absolute maximum input while `SMBJ58A` clamps up to 93.6 V under surge. Planned rev-B change is TI `LM5050-1-Q1` (100 V) + `BAV21`.

5. **DOCUMENTATION CONSISTENCY NOTES (Non-Blocking)**
   - `J4` is a 4-pin JST GH (`SM04B-GHS-TB(LF)(SN)`) on both schematic and PCB (`SPEC.md` line 19 mentions GH-8).
   - `M1` (ELRS RP1 receiver) is not populated/placed on `nerv` rev A (`SPEC.md` still references it).
   - KiCad schematic BOM exported `CY4A?`..`CY6B?` with trailing `?`; cleaned to `CY4A`..`CY6B` in all fab BOMs to match PCB silkscreen and pick-and-place.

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
| Via process | Tented / plugged vias per standard 8L controlled-impedance rules (thermal vias under QFN/HSOP/TOLL/LFPAK56 pads) |
| Netlist test | Flying-probe / electrical test against `nerv_card_fin.d356` (IPC-D-356 included in `nerv_gerbers.zip`) |
| Conformal coat | Clear acrylic/silicone conformal coat **keeping out** `J1`, `J3`, `J4`, `J5`, `J6` (Tag-Connect SWD pogo pads), `J7` (`klik` HAT socket), `J11–J14`, `J15`, and `H1–H4` mounting rings |

---

## Assembly & Sourcing Summary

- **Total placed components:** **289** across **88 unique MPN lines** (100% schematic-to-PCB refdes parity verified).
  - **Top (`F.Cu`):** `105` SMT + `6` THT (`J1`, `J11–J14`, `J7`) = `111` parts
  - **Bottom (`B.Cu`):** `178` SMT + `0` THT = `178` parts
  - **Double-sided SMT reflow required** + selective/hand THT soldering for `J1`, `J11–J14`, `J7`.
- **No-Pop / PCB-only footprints (5):** `H1–H4` (M3 mounting holes), `J6` (Tag-Connect `TC2030-IDC-NL` pads).
- **Consigned / Special-Source Connectors:**
  - `J11–J14` (4x AMASS `XT30PW(2+2)-M.G.B`): **Consigned to CircuitHub** (Cam handles).
  - `J1` (1x AMASS `XT90PW(2+2)-M.G.Y`, LCSC `C3040694`): Consigned or LCSC-sourced depending on CM.
  - `J7` (1x Samtec `ESW-104-12-G-D`, elevated 2x4 2.54 mm THT female, 11.05 mm body): Turnkey DigiKey/Mouser (alternates `ESW-104-12-T-D` / `ESW-104-12-F-D`).
- **CPL rotation note:** Verify all polarized/asymmetric footprints (`Q1–Q4`, `Q11–Q25`, `U1–U27`, `J3–J5`, `J15`, `D1–D40`, `C7`, `L4`) in the CM's online placement viewer (CircuitHub / JLCPCB) before releasing assembly.

---

## Package File Inventory

| File | Purpose |
| --- | --- |
| `nerv_gerbers.zip` | Complete fabrication archive (23 files): 17 RS-274X Gerbers (`F_Cu`, `In1–In6_Cu`, `B_Cu`, `F/B_Mask`, `F/B_Paste`, `F/B_Silkscreen`, `F/B_Fab`, `Edge_Cuts`), Excellon `PTH.drl` + `NPTH.drl`, Gerber X2 drill maps, `.gbrjob`, and IPC-D-356 netlist `nerv_card_fin.d356` |
| `nerv_bom.csv` | Master BOM (88 populated lines + 2 NP lines): RefDes, Qty, Value, Footprint, Manufacturer, MPN, Alternates, Mount, Sourcing, Side, Notes |
| `nerv_bom_circuithub.csv` | CircuitHub-formatted BOM (88 populated lines with Consigned flags and Alternates) |
| `nerv_bom_jlcpcb.csv` | JLCPCB-formatted BOM (`Comment, Designator, Footprint, Manufacturer, MPN, LCSC Part #`) |
| `nerv_pos.csv` | Standard KiCad / CircuitHub pick-and-place CSV (289 placements, mm, both sides) |
| `nerv_cpl_jlcpcb.csv` | JLCPCB CPL CSV (`Designator, Mid X, Mid Y, Layer, Rotation`, 289 placements) |
| `nerv_assembly_top.pdf` | Cropped black-and-white Top (`F.Fab` + `F.SilkS` + `Edge.Cuts`) assembly drawing |
| `nerv_assembly_bot.pdf` | Cropped mirrored black-and-white Bottom (`B.Fab` + `B.SilkS` + `Edge.Cuts`) assembly drawing |
| `nerv_sch.pdf` | Full schematic PDF exported from `electronics/nerv/nerv.kicad_sch` |

---

## Key Verified MPN References (Previously Open / Corrected)

- **LFPAK56 100 V FETs (`Q4`, `Q11–Q15`, `Q21–Q25`):** Nexperia `PSMN5R5-100YSF` (100 V, 5.6 mOhm max, `SOT669` LFPAK56; alternates `PSMN4R8-100YSE`, `PSMN3R9-100YSF`) — [Nexperia NextPower 100V](https://www.nexperia.com/products/mosfets/family/NEXTPOWER-80-100V-MOSFETS/), [PSMN3R9-100YSF datasheet](https://assets.nexperia.com/documents/data-sheet/PSMN3R9-100YSF.pdf)
- **47 uF 100 V Bulk Cap (`C7`):** Panasonic `EEE-FK2A470SL` (10 x 10.2 mm) — [Panasonic EEE-FK2A470SL](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/lineup/aluminum-electrolytic-capacitors-surface-mount-type/series/133489/model/133523)
- **4-Terminal Kelvin Shunts (`RS1`, `RS11–RS15`):** Vishay `WSK25120L500FEA`, `WSK25122L000FEA`, `WSK2512R0100FEA` — [Vishay WSK2512 datasheet](https://www.vishay.com/docs/30108/wsk2512.pdf)
- **Pre-charge Pulse Resistor (`R10`):** Vishay Dale `CRCW251247R0FKEGHP` (47 Ohm 1% 1.5 W pulse-withstanding) — [DigiKey CRCW251247R0FKEGHP](https://www.digikey.com/en/products/detail/vishay-dale/CRCW251247R0FKEGHP/2222074)
- **3.3 V Buck Inductor (`L2`):** Murata `DFE252012P-2R2M=P2` (2.2 uH, 2.2 A Irms / 3.0 A Isat, 1008) — [Murata DFE252012P datasheet](https://www.murata.com/~/media/webrenewal/products/inductor/chip/tokoproducts/wirewoundmetalalloychiptype/m_dfe252012p.ashx)
- **100BASE-T1 CMC (`L4`):** Murata `DLW43MH201XK2L` (200 uH, 1812) — [Murata DLW43MH201XK2L datasheet](https://www.murata.com/products/productdata/8798624481310/QFLC9118.pdf?1749439831000)
- **`klik` HAT Stacking Socket (`J7`):** Samtec `ESW-104-12-G-D` (2x4 2.54 mm, 11.05 mm body, 20 u" gold) — [Samtec ESW datasheet](https://www.mouser.com/datasheet/2/527/esw_th-2854089.pdf)
- **CTMR / MDI / Bypass MLCCs (`C3`, `C300–C700`, `C86–C88`, `C43`, `C45`):** TDK `C2012X5R1A336M125AC`, TDK `C2012X5R1C156M125AC` ([TDK C2012](https://product.tdk.com/en/search/capacitor/ceramic/mlcc/info?part_no=C2012X5R1V156M125AC)), Murata `GRM155R71H104KE14D` ([Murata datasheet](https://datasheet.octopart.com/GRM155R71H104KE14D-Murata-datasheet-148804181.pdf)), Murata `GRM188R72A472KA01D` ([GCM188R72A472KA37 datasheet](https://www.mouser.com/datasheet/2/281/1/GCM188R72A472KA37_01C-3144185.pdf)), Samsung `CL05A474KP5NNNC`
- **Diodes & Ferrites (`D2`, `D4–D5`, `D6/D21–D25/D40`, `FB3–FB5`):** Nexperia `BZX84-C75,215` ([Nexperia](https://www.nexperia.com/product/BZX84-C75-Q)), Nexperia `PMEG3020EJ,115` ([DigiKey](https://www.digikey.com/en/products/detail/nexperia-usa-inc/PMEG3020EJ-115/1157700)), Nexperia `PESD2CANFD24LT-QR` ([Nexperia](https://www.nexperia.com/product/PESD2CANFD24LT-Q)), Murata `BLM18AG102SN1D` ([Octopart](https://octopart.com/part/murata/BLM18AG102SN1D))
