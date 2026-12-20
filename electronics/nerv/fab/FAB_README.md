# nerv Rev A1 — Fabrication & Assembly Package

Generated from `electronics/nerv/nerv.loon`, `electronics/nerv/nerv.kicad_sch`, and `electronics/nerv/place/nerv_card_fin.kicad_pcb` using `vcad` + KiCad 9.0.3 (`kicad/kicad:9.0.3`).

> **DO NOT UPLOAD, QUOTE, OR ORDER WITHOUT CAM'S EXPLICIT GO.**

---

## Verification & Pre-Fab Audit Status — 0 Engineering Holds

- **KiCad 9.0.3 ERC (`electronics/nerv/erc.rpt`):** `0 errors`, `4 benign warnings` (`PWR_FLAG` on bidirectional I/O pins `U26.2`, `U21.8`, `U25.3`, `U25.7`).
- **KiCad 9.0.3 DRC (`electronics/nerv/place/drc_card_fin.rpt`):** `0 errors`, `0 unconnected pads`, `0 footprint errors` (`14 benign warnings`: pre-existing stub/sliver/silk-mask-clip warnings).
- **Schematic-to-PCB Netlist Parity:** `295 / 295` parts and `1,029 / 1,029` connected pins verified with **0 mismatches**.
- **BOM-to-POS Parity:** `290 / 290` placed parts (`92` unique MPN lines) + `5` NP footprints (`H1–H4`, `J6`) verified 1-to-1 with `nerv_pos.csv` and `nerv_cpl_jlcpcb.csv`; **0 `OPEN` part values** remain anywhere in `nerv.loon`, schematic, PCB, or BOMs.

### All 5 Pre-Fab Audit Findings Resolved

1. **FIXED — `L4` (`DLW43MH201XK2L` 100BASE-T1 CMC) Pin 3 & Pin 4 Swapped**
   - Swapped `L4` Pin 3 → `T1_N` and Pin 4 → `T1_DM` in `nerv.loon`, `nerv.kicad_sch`, and `nerv_card_fin.kicad_pcb` so differential windings `1 <-> 2` (`T1_DP <-> T1_P`) and `4 <-> 3` (`T1_DM <-> T1_N`) run in parallel per the [Murata DLW43MH201XK2L datasheet](https://www.murata.com/products/productdata/8798624481310/QFLC9118.pdf?1749439831000) and [Coilcraft 1812CAN datasheet](https://www.mouser.com/pdfDocs/1812can.pdf).
   - Rerouted `T1_DM` on `In5.Cu`, `T1_N` on `F.Cu` (clear of `Zone [P5_OUT]`), and moved the local `P4_EN` bridge to `In2.Cu` with zero new vias.

2. **FIXED — `U1` Upgraded to 100 V `LM5050-1-Q1` + `D10` (`BAV21WS`) + `D1` (`SMBJ58CA`)**
   - Replaced `LM74700QDBVRQ1` (65 V abs max) with **TI `LM5050Q1MK-1/NOPB`** (100 V abs max, `SOT-23-6`, [TI LM5050-1 datasheet](https://www.ti.com/lit/ds/symlink/lm5050-1.pdf?ts=1792600679667)), clearing the 93.6 V TVS surge clamp with margin.
   - Changed input TVS `D1` to bidirectional **Littelfuse `SMBJ58CA`** (±93.6 V clamp, [Littelfuse SMBJ58CA](https://www.littelfuse.com/products/overvoltage-protection/tvs-diodes/surface-mount/smbj/smbj58ca)) so a reversed battery does not forward-bias `D1` and blow `F1`.
   - Implemented the [TI SNVS629 reverse-polarity circuit](https://www.ti.com/document-viewer/LM5050-1/datasheet/reverse-input-voltage-protection-with-iq-reduction-snvs6299978): `R1` = `100 Ω 0603` (`RC0603FR-07100RL`) + `C2` = `100 nF 100 V X7R 0603` (`GRM188R72A104KA35D`, [TI reference BOM](https://www.ti.com/lit/df/tidmbg6/tidmbg6.pdf?ts=1738951918436)) on `VS` (`ID_VS`), and added `D10` = **Diodes Inc `BAV21WS-7-F`** (250 V `SOD-323`, [BAV21WS datasheet](https://www.mouser.com/datasheet/2/115/DIOD_S_A0012992183_1-2513151.pdf)) between `ID_GND` (`U1` Pins 2 & 3) and `GND`.
   - Updated PCB placement (`C2` at `(21.80, 1.85)` rot 180°, `R1` at `(39.85, 7.30)` rot 0°, `D10` at `(46.40, 1.65)` rot 180°, all `B.Cu`) using zero new vias and verified 0 DRC errors.

3. **FIXED — `C7` Synced to `47 µF 100 V` (`EEE-FK2A470SL`)**
   - Updated `C7` across `nerv.loon`, schematic, PCB, and BOMs to **Panasonic `EEE-FK2A470SL`** (47 µF, 100 V, 10 × 10.2 mm, 105 °C, [Panasonic catalog](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/lineup/aluminum-electrolytic-capacitors-surface-mount-type/series/133489/model/133523)), replacing the unmanufacturable `100 µF 100 V` `10 × 10.5 mm` spec.

4. **FIXED — All Open / Typo MPNs Resolved in `nerv.loon`, Schematic, PCB & BOMs**
   - Vishay `WSK2512` L-code shunts (`< 10 mΩ`): `RS1` = `WSK25120L500FEA`, `RS11–RS14` = `WSK25122L000FEA`, `RS15` = `WSK2512R0100FEA` ([Vishay WSK2512 datasheet](https://www.vishay.com/docs/30108/wsk2512.pdf)).
   - All 11 LFPAK56 100 V FETs (`Q4`, `Q11–Q15`, `Q21–Q25`): **Nexperia `PSMN5R5-100YSF`** ([Nexperia NextPower 100V](https://www.nexperia.com/products/mosfets/family/NEXTPOWER-80-100V-MOSFETS/)).
   - `L2` = `DFE252012P-2R2M=P2`, `R10` = `CRCW251247R0FKEGHP`, `FB3–FB5` = `BLM18AG102SN1D`, `U25` = `W25Q128JVSIQ`.

5. **FIXED — `SPEC.md` & BOM RefDes Consistency**
   - Synced `electronics/nerv/SPEC.md` (`J4` = JST GH-4 `SM04B-GHS-TB`, `M1` ELRS receiver omitted on rev A1, `U1` = `LM5050Q1MK-1/NOPB` + `D10` + `D1`, `C7` = `47 µF 100 V`, `L4` Pin 3/4 verified).
   - Crystal load caps `CY4A`–`CY6B` use exact PCB refdes in all BOMs and POS/CPL files.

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

- **Total placed components:** **290** across **92 unique MPN lines** (100% schematic-to-PCB and BOM-to-POS parity verified).
  - **Top (`F.Cu`):** `104` SMT + `6` THT (`J1`, `J11–J14`, `J7`) = `110` parts
  - **Bottom (`B.Cu`):** `180` SMT + `0` THT = `180` parts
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
| `nerv_bom.csv` | Master BOM (92 populated lines + 2 NP lines): RefDes, Qty, Value, Footprint, Manufacturer, MPN, Alternates, Mount, Sourcing, Side, Notes |
| `nerv_bom_circuithub.csv` | CircuitHub-formatted BOM (92 populated lines with Consigned flags and Alternates) |
| `nerv_bom_jlcpcb.csv` | JLCPCB-formatted BOM (`Comment, Designator, Footprint, Manufacturer, MPN, LCSC Part #`, 92 populated lines) |
| `nerv_pos.csv` | Standard KiCad / CircuitHub pick-and-place CSV (290 placements, mm, both sides) |
| `nerv_cpl_jlcpcb.csv` | JLCPCB CPL CSV (`Designator, Mid X, Mid Y, Layer, Rotation`, 290 placements) |
| `nerv_assembly_top.pdf` | Cropped black-and-white Top (`F.Fab` + `F.SilkS` + `Edge.Cuts`) assembly drawing |
| `nerv_assembly_bot.pdf` | Cropped mirrored black-and-white Bottom (`B.Fab` + `B.SilkS` + `Edge.Cuts`) assembly drawing |
| `nerv_sch.pdf` | Full schematic PDF exported from `electronics/nerv/nerv.kicad_sch` |

---

## Key Verified MPN References

- **100 V Ideal Diode Controller (`U1`):** Texas Instruments `LM5050Q1MK-1/NOPB` (`SOT-23-6`, 100 V abs max; alternate `LM5050MK-1/NOPB`) — [TI LM5050-1 datasheet](https://www.ti.com/lit/ds/symlink/lm5050-1.pdf?ts=1792600679667), [TI SNVS629 reverse-polarity note](https://www.ti.com/document-viewer/LM5050-1/datasheet/reverse-input-voltage-protection-with-iq-reduction-snvs6299978)
- **Reverse-Polarity Blocking Diode (`D10`):** Diodes Incorporated `BAV21WS-7-F` (250 V, `SOD-323`; alternate Vishay `BAV21WS-E3-08`) — [Diodes Inc BAV21WS datasheet](https://www.mouser.com/datasheet/2/115/DIOD_S_A0012992183_1-2513151.pdf)
- **Bidirectional 58 V Input TVS (`D1`):** Littelfuse `SMBJ58CA` (`SMB`, ±93.6 V clamp; alternate Bourns `SMBJ58CA`) — [Littelfuse SMBJ58CA](https://www.littelfuse.com/products/overvoltage-protection/tvs-diodes/surface-mount/smbj/smbj58ca)
- **100 V VS Bypass Cap (`C2`) & Filter Resistor (`R1`):** Murata `GRM188R72A104KA35D` (100 nF 100 V X7R 0603, [TI reference BOM](https://www.ti.com/lit/df/tidmbg6/tidmbg6.pdf?ts=1738951918436)), Yageo `RC0603FR-07100RL` (100 Ω 1% 0603)
- **LFPAK56 100 V FETs (`Q4`, `Q11–Q15`, `Q21–Q25`):** Nexperia `PSMN5R5-100YSF` (100 V, 5.6 mΩ max, `SOT669` LFPAK56; alternates `PSMN4R8-100YSE`, `PSMN3R9-100YSF`) — [Nexperia NextPower 100V](https://www.nexperia.com/products/mosfets/family/NEXTPOWER-80-100V-MOSFETS/), [PSMN3R9-100YSF datasheet](https://assets.nexperia.com/documents/data-sheet/PSMN3R9-100YSF.pdf)
- **47 µF 100 V Bulk Cap (`C7`):** Panasonic `EEE-FK2A470SL` (10 × 10.2 mm) — [Panasonic EEE-FK2A470SL](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/lineup/aluminum-electrolytic-capacitors-surface-mount-type/series/133489/model/133523)
- **4-Terminal Kelvin Shunts (`RS1`, `RS11–RS15`):** Vishay `WSK25120L500FEA`, `WSK25122L000FEA`, `WSK2512R0100FEA` — [Vishay WSK2512 datasheet](https://www.vishay.com/docs/30108/wsk2512.pdf)
- **Pre-charge Pulse Resistor (`R10`):** Vishay Dale `CRCW251247R0FKEGHP` (47 Ω 1% 1.5 W pulse-withstanding) — [DigiKey CRCW251247R0FKEGHP](https://www.digikey.com/en/products/detail/vishay-dale/CRCW251247R0FKEGHP/2222074)
- **3.3 V Buck Inductor (`L2`):** Murata `DFE252012P-2R2M=P2` (2.2 µH, 2.2 A Irms / 3.0 A Isat, 1008) — [Murata DFE252012P datasheet](https://www.murata.com/~/media/webrenewal/products/inductor/chip/tokoproducts/wirewoundmetalalloychiptype/m_dfe252012p.ashx)
- **100BASE-T1 CMC (`L4`):** Murata `DLW43MH201XK2L` (200 µH, 1812) — [Murata DLW43MH201XK2L datasheet](https://www.murata.com/products/productdata/8798624481310/QFLC9118.pdf?1749439831000)
- **`klik` HAT Stacking Socket (`J7`):** Samtec `ESW-104-12-G-D` (2×4 2.54 mm, 11.05 mm body, 20 µ" gold) — [Samtec ESW datasheet](https://www.mouser.com/datasheet/2/527/esw_th-2854089.pdf)
- **CTMR / MDI / Bypass MLCCs (`C3`, `C300–C700`, `C86–C88`, `C43`, `C45`):** TDK `C2012X5R1A336M125AC`, TDK `C2012X5R1C156M125AC` ([TDK C2012](https://product.tdk.com/en/search/capacitor/ceramic/mlcc/info?part_no=C2012X5R1V156M125AC)), Murata `GRM155R71H104KE14D` ([Murata datasheet](https://datasheet.octopart.com/GRM155R71H104KE14D-Murata-datasheet-148804181.pdf)), Murata `GRM188R72A472KA01D` ([GCM188R72A472KA37 datasheet](https://www.mouser.com/datasheet/2/281/1/GCM188R72A472KA37_01C-3144185.pdf)), Samsung `CL05A474KP5NNNC`
- **Diodes & Ferrites (`D2`, `D4–D5`, `D6/D21–D25/D40`, `FB3–FB5`):** Nexperia `BZX84-C75,215` ([Nexperia](https://www.nexperia.com/product/BZX84-C75-Q)), Nexperia `PMEG3020EJ,115` ([DigiKey](https://www.digikey.com/en/products/detail/nexperia-usa-inc/PMEG3020EJ-115/1157700)), Nexperia `PESD2CANFD24LT-QR` ([Nexperia](https://www.nexperia.com/product/PESD2CANFD24LT-Q)), Murata `BLM18AG102SN1D` ([Octopart](https://octopart.com/part/murata/BLM18AG102SN1D))
