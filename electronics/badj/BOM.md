# badj v0.1 core BOM (recessed matte E-Ink)

| Ref | Function | MPN | Manufacturer | Package | Notes |
|---|---|---|---|---|---|
| `U1` | MCU (I2C → SPI bridge) | `STM32G031K8T6` | STMicroelectronics | LQFP-32 (7×7 mm) | 64 MHz Cortex-M0+, internal RC, I2C target `0x42` (also serves board ID) |
| `U2` | 3.3 V LDO | `AP2112K-3.3TRG1` | Diodes Inc. | SOT-23-5 | 3.3 V, 600 mA |
| `DS1` | Persistent display | `GDEY0213Z98` | Good Display | 2.13" raw panel | 250×122 BWR, SSD1680, SPI, 59.2×29.2×1.0 mm, recessed bare-matte |
| `J3` | E-Ink FPC socket | `FH12-24S-0.5SH(55)` | Hirose | SMD R/A 24P 0.5 mm | Bottom contact, flip-lock ZIF, 2.0 mm height |
| `J1` | Remote harness | `SM08B-GHS-TB` | JST | SMD R/A 8P 1.25 mm | Matches `nerv` J5 1:1 |
| `J2` | Stacking header | `TSW-204-07-G-D` (class) | Samtec | THT 2×4 2.54 mm | Mates with `ESW-104-12-x-D` on `nerv` J7 (`15 mm` standoffs) |
| `JP_STOP` | Service-bay NC stop | 2-pin 2.54 mm header + shunt | Standard | THT/SMD | Hidden inside locked `hart`/service bay (or recessed slide NC switch) |
| `SW_PWR` | Service-bay PWR | SMD tactile momentary | Standard | SMD | Hidden inside locked `hart`/service bay (`BTN_PWR` to GND) |
| `U5, U6` | ESD protection | `TPD4E05U06DQAR` | Texas Instruments | USON-10 | 4-ch TVS on `J1` remote harness |
