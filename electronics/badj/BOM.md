# badj v0.1 production BOM (recessed matte E-Ink)

All MPNs resolved for the 35 placed PCB parts (32 SMT + 3 THT), plus 4 non-populated M3 mounting holes (`H1–H4`) and the off-board `GDEY0213Z98` panel (`DS1`, mates `J3` via its 24-pin FPC). Assembly files: `fab/badj_bom.csv`, `fab/badj_bom_circuithub.csv`, `fab/badj_bom_jlcpcb.csv`, `fab/badj_pos.csv`, `fab/badj_cpl_jlcpcb.csv`.

| Ref | Function | Value | MPN | Manufacturer | Package | Notes |
|---|---|---|---|---|---|---|
| `U1` | MCU (I2C → SPI bridge) | `STM32G031K8T6` | `STM32G031K8T6` | STMicroelectronics | LQFP-32 (7×7 mm) | 64 MHz Cortex-M0+, internal RC, I2C target `0x3C` (also serves board ID) |
| `U2` | 3.3 V LDO | `AP2112K-3.3TRG1` | `AP2112K-3.3TRG1` | Diodes Inc. | SOT-23-5 | 3.3 V, 600 mA |
| `DS1` | Persistent display (off-board) | 2.13" 250×122 BWR E-Ink | `GDEY0213Z98` | Good Display | Raw panel, 59.2×29.2×1.0 mm | SSD1680, SPI, recessed bare-matte; tail folds around the left edge into `J3` (see `fab/FAB_README.md`) |
| `J3` | E-Ink FPC socket (approved 2026-12-22, needs a real-panel check before fab) | 24P 0.5 mm ZIF R/A | `0.5K-GX-24PWB-R` | GUOCONN | SMD R/A 24P 0.5 mm | Contacts on both sides, rear flip lock, 2.0 mm height; LCSC `C53223211`. Pads run in reverse: `J3` pad = 25 − panel pin |
| `J1` | Remote harness | GH-8 horizontal | `SM08B-GHS-TB(LF)(SN)` | JST | SMD R/A 8P 1.25 mm | Matches `nerv` J5 1:1 |
| `J2` | Stacking header | 2×4 2.54 mm THT | `TSW-104-07-G-D` | Samtec | THT 2×4 2.54 mm | Mates with `ESW-104-12-x-D` on `nerv` J7 (`15 mm` standoffs) |
| `J4` | SWD (internal) | 1×4 1.27 mm THT | `FTS-104-01-L-S` | Samtec | THT 1×4 1.27 mm | Internal debug/programming header (`+3V3`, `SWDIO`, `SWCLK`, `GND`) |
| `JP_STOP` | Service-bay NC stop | 1×2 2.54 mm header + shunt | `TSW-102-07-G-S` | Samtec | THT 1×2 2.54 mm | Pairs with `SNT-100-BK-G` shunt (fitted on bench); hidden inside locked `hart`/service bay; open trips `nerv` latch |
| `SW_PWR` | Service-bay PWR | SPST tactile, side-push | `EVQ-P7A01P` | Panasonic | SMD `SW_SPST_EVQP7A` | Hidden inside locked `hart`/service bay (`BTN_PWR` to GND) |
| `U5, U6` | ESD protection (7 lines) | 4-ch rail clamp, USON-10 | `TPD4E05U06DQAR` | Texas Instruments | USON-10 (2.5×1.0 mm) | On `B.Cu` behind `J1` (`U5`: `STOP_NC`/`BTN_PWR`/`+5V`/`I2C_SDA`; `U6`: `I2C_SCL`/`PANEL_INT`/`ARM_STAT`) |
| `Q1` | Boost NMOS FET | N-ch MOSFET | `AO3400A` | Alpha & Omega | SOT-23 | Good Display SSD1680 FAQ #2 SOT-23 substitute; datasheet ref `Si1308EDL-T1-GE3` (SC-70-3) / `Si1304BDL` / `NX3008NBK` |
| `L1` | Boost inductor | 47 µH, ≥500 mA | `PNR3015-470M` | APV | `L_Changjiang_FNR3015S` (3.0×3.0 mm) | Alternates `CDRH2D18/LDNP-470NC` (Sumida), `FNR3015S470MT` (cjiang, 440 mA) |
| `D1–D3` | Boost / pump Schottky | 30 V, 500 mA | `MBR0530T1G` | onsemi | `D_SOD-123` | ≤430 mV Vf |
| `R1` | `RESE` current sense | 2.2 Ω, 1% | `RC0603FR-072R2L` | Yageo | 0603 | Matches SSD1680 Table 13-1 & Good Display reference circuit (updated from 0.47 Ω) |
| `R2, R3` | `NRST` / `EPD_GDR` | 10 kΩ, 1% | `RC0402FR-0710KL` | Yageo | 0402 | `R2` `+3V3`–`NRST`; `R3` `EPD_GDR`–`GND` |
| `C1, C2, C15, C16` | Rail decoupling | 1 µF 10 V X5R | `GRM188R61A105KA61D` | Murata | 0603 | `C1` `+5V`, `C2`/`C15` `+3V3`, `C16` `EPD_VPP` |
| `C3–C5` | Boost caps | 1 µF 50 V X5R | `C1608X5R1H105K080AB` | TDK | 0603 | `C3` `EPD_SW`–`EPD_C_MID`, `C4` `PREVGH`, `C5` `PREVGL` |
| `C6–C10` | E-Ink rail decoupling | 1 µF 25 V X7R | `GCM188R71E105KA64D` | Murata | 0603 | `C6` `VSL`, `C7` `VSH2`, `C8` `VSH1`, `C9` `VDD`, `C10` `VCOM`; `C10` requires >0.25 µF effective @ 18 V DC bias |
| `C11, C12, C14, C17` | Logic decoupling | 100 nF 16 V X7R | `GRM155R71C104KA88D` | Murata | 0402 | `C11` `BTN_PWR`, `C12`/`C17` `+3V3`, `C14` `NRST` |
| `C13` | 3.3 V bulk | 4.7 µF 10 V X5R | `CL05A475MP5NRNC` | Samsung Electro-Mechanics | 0402 | `+3V3` decoupling |
| `H1–H4` | M3 mounting holes | M3, 3.2 mm plated | NP (PCB hole) | N/A | `MountingHole_3.2mm_M3_Pad_Via` | Non-populated GND pads at `(3.5,3.5)`, `(81.5,3.5)`, `(3.5,52.5)`, `(81.5,52.5)` |
