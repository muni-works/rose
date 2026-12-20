# badj v0.1 core BOM (recessed matte E-Ink)

| Ref | Function | MPN | Manufacturer | Package | Notes |
|---|---|---|---|---|---|
| `U1` | MCU (I2C → SPI bridge) | `STM32G031K8T6` | STMicroelectronics | LQFP-32 (7×7 mm) | 64 MHz Cortex-M0+, internal RC, I2C target `0x3C` (also serves board ID) |
| `U2` | 3.3 V LDO | `AP2112K-3.3TRG1` | Diodes Inc. | SOT-23-5 | 3.3 V, 600 mA |
| `DS1` | Persistent display | `GDEY0213Z98` | Good Display | 2.13" raw panel | 250×122 BWR, SSD1680, SPI, 59.2×29.2×1.0 mm, recessed bare-matte |
| `J3` | E-Ink FPC socket | `FH12-24S-0.5SH(55)` | Hirose | SMD R/A 24P 0.5 mm | Bottom contact, flip-lock ZIF, 2.0 mm height |
| `J1` | Remote harness | `SM08B-GHS-TB` | JST | SMD R/A 8P 1.25 mm | Matches `nerv` J5 1:1 |
| `J2` | Stacking header | `TSW-204-07-G-D` (class) | Samtec | THT 2×4 2.54 mm | Mates with `ESW-104-12-x-D` on `nerv` J7 (`15 mm` standoffs) |
| `JP_STOP` | Service-bay NC stop | 2-pin 2.54 mm header + shunt | Standard | THT/SMD | Hidden inside locked `hart`/service bay (or recessed slide NC switch) |
| `SW_PWR` | Service-bay PWR | SMD tactile momentary | Standard | SMD | Hidden inside locked `hart`/service bay (`BTN_PWR` to GND) |
| `U5, U6` | ESD protection | `TPD4E05U06DQAR` | Texas Instruments | USON-10 | 4-ch TVS on `J1` remote harness (OPEN — not yet placed in `badj.loon`) |
| `Q1` | Boost NMOS FET | `AO3400A` | Alpha & Omega | SOT-23 | Good Display SSD1680 FAQ #2 SOT-23 substitute; datasheet ref `Si1308EDL-T1-GE3` (SC-70-3) / `Si1304BDL` / `NX3008NBK` |
| `L1` | Boost inductor | `CDRH2D18/LDNP-470NC` | Sumida | CDRH2D18 (3.0×3.0 mm) | 47 µH, ≥500 mA (alt: `PNR3015-470M`, 580 mA). Upgrade PCB footprint from placeholder `L_0805_2012Metric` before fab |
| `D1–D3` | Boost / pump Schottky | `MBR0530T1G` | onsemi | SOD-123 | 30 V, 500 mA, ≤430 mV Vf. Upgrade PCB footprint from placeholder `SOD-323` to `SOD-123` (or SOD-323 equiv) before fab |
| `R1` | `RESE` current sense | 2.2 Ω, 1% | Standard | 0603 | Matches SSD1680 Table 13-1 & Good Display reference circuit (updated from 0.47 Ω) |
| `C3–C10` | Boost / bias caps | 1 µF X7R, 25–50 V | Standard | 0603/0805 | `C10` (`VCOM`) requires >0.25 µF effective @ 18 V DC bias |
