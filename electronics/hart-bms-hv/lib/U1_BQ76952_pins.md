# U1: BQ7695202PFBR, pin record

- **Datasheet:** TI SLUSE13B (revised November 2021), table 6-1, and the PFB0048A land, drawing 4215157/A.
- **Symbol:** `hart_bms:BQ76952`, ours, in `electronics/hart-bms-lv/lib/hart_bms.kicad_sym`. **Footprint:** KiCad `Package_QFP:TQFP-48_7x7mm_P0.5mm`, top view, pin 1 top left, counting anticlockwise.
- **Drawn by:** hart worker (first committed in b2c627c).
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `hart_bms_hv.loon` at 74adcec. The record is void if the symbol, footprint, part number or a net below changes.

**Result:** all 48 pins match. **Pins 28 and 32** changed after that check: they go to two cell sensors on `J7`, before to `B_NEG`. Read again by the loon-sot worker on 2026-12-22, at 108a89e0: right. Condition: the firmware sets both pins to thermistor and reads that back, because it isn't their default.

**Land:** close to TI's and accepted. KiCad has 1.475 × 0.3 mm pads with rows 8.325 mm apart. TI has 1.35 × 0.25 mm pads, 8.5 mm apart. The outer edges are within 0.03 mm of TI's; the pads reach 0.15 mm further inwards.

**12 cells:** VC12 to VC15 join VC11, and VC16 takes the top of the stack. REG2, BREG, FUSE and PCHG are unused and open.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | VC15 | sense and balance, fifteenth cell from the bottom | VC15 | `VC11` |
| 2 | VC14 | sense and balance, fourteenth cell from the bottom | VC14 | `VC11` |
| 3 | VC13 | sense and balance, thirteenth cell from the bottom | VC13 | `VC11` |
| 4 | VC12 | sense and balance, twelfth cell from the bottom | VC12 | `VC11` |
| 5 | VC11 | sense and balance, eleventh cell from the bottom | VC11 | `VC11` |
| 6 | VC10 | sense and balance, tenth cell from the bottom | VC10 | `VC10` |
| 7 | VC9 | sense and balance, ninth cell from the bottom | VC9 | `VC9` |
| 8 | VC8 | sense and balance, eighth cell from the bottom | VC8 | `VC8` |
| 9 | VC7 | sense and balance, seventh cell from the bottom | VC7 | `VC7` |
| 10 | VC6 | sense and balance, sixth cell from the bottom | VC6 | `VC6` |
| 11 | VC5 | sense and balance, fifth cell from the bottom | VC5 | `VC5` |
| 12 | VC4 | sense and balance, fourth cell from the bottom | VC4 | `VC4` |
| 13 | VC3 | sense and balance, third cell from the bottom | VC3 | `VC3` |
| 14 | VC2 | sense and balance, second cell from the bottom | VC2 | `VC2` |
| 15 | VC1 | sense and balance, first cell from the bottom | VC1 | `VC1` |
| 16 | VC0 | sense, bottom of the first cell | VC0 | `VC0` |
| 17 | VSS | device ground | VSS | `B_NEG` |
| 18 | SRP | current sense, top of the shunt | SRP | `AFE_SRP` |
| 19 | NC | not connected inside | NC | open |
| 20 | SRN | current sense, bottom of the shunt | SRN | `AFE_SRN` |
| 21 | TS1 | thermistor or ADC input | TS1 | `AFE_TS1` |
| 22 | TS2 | thermistor or ADC input, wakes the chip from shutdown | TS2 | `AFE_TS2_WAKE` |
| 23 | TS3 | thermistor or ADC input | TS3 | `AFE_TS3` |
| 24 | REG18 | internal 1.8 V regulator output, internal use only | REG18 | `AFE_REG18` |
| 25 | ALERT | alert output; also HDQ, thermistor, ADC or digital output | ALERT | `AFE_ALERT` |
| 26 | SCL | I2C clock or SPI clock | SCL | `I2C_SCL` |
| 27 | SDA | I2C data or SPI MISO | SDA | `I2C_SDA` |
| 28 | HDQ | HDQ, SPI MOSI, thermistor, ADC or digital output | HDQ | `AFE_TS_C3` (since 2026-12-22, thermistor) |
| 29 | CFETOFF | charge FET off, SPI CS, thermistor, ADC or digital output | CFETOFF | `SEC_OVP_TRIP` |
| 30 | DFETOFF | discharge or both FETs off, thermistor, ADC or digital output | DFETOFF | `AFE_DFETOFF` |
| 31 | DCHG | DCHG output, thermistor, ADC or digital output | DCHG | `AFE_TS_FET` |
| 32 | DDSG | DDSG output, thermistor, ADC or digital output | DDSG | `AFE_TS_C4` (since 2026-12-22, thermistor) |
| 33 | RST_SHUT | reset or shutdown input | RST_SHUT | `AFE_RST_SHUT` |
| 34 | REG2 | second regulator output | REG2 | open |
| 35 | REG1 | first regulator output | REG1 | `+3V3` |
| 36 | REGIN | input for both regulators | REGIN | `+5V` |
| 37 | BREG | base drive for an external preregulator transistor | BREG | `+5V` |
| 38 | FUSE | fuse sense and drive | FUSE | open |
| 39 | PDSG | predischarge P-FET control | PDSG | `AFE_PDSG` |
| 40 | PCHG | precharge P-FET control | PCHG | open |
| 41 | LD | load detect | LD | `AFE_LD` |
| 42 | PACK | pack voltage sense | PACK | `AFE_PACK` |
| 43 | DSG | discharge N-FET gate drive | DSG | `AFE_DSG` |
| 44 | NC | not connected inside | NC | open |
| 45 | CHG | charge N-FET gate drive | CHG | `AFE_CHG` |
| 46 | CP1 | charge pump capacitor | CP1 | `AFE_CP1` |
| 47 | BAT | main supply | BAT | `AFE_BAT` |
| 48 | VC16 | sense and balance, sixteenth cell, and top of stack | VC16 | `VC16` |
