# U3: RP2350A, pin record

- **Datasheet:** Raspberry Pi RP2350 datasheet, PDF created 19 November 2026: figure 2 (QFN-60 pinout, page 15), table 2 (pin descriptions) and figure 148 (land, page 1325).
- **Symbol:** `hart_bms:RP2350A`, ours, in `electronics/hart-bms-lv/lib/hart_bms.kicad_sym`. **Footprint:** KiCad `Package_DFN_QFN:QFN-60-1EP_7x7mm_P0.4mm_EP3.4x3.4mm`, top view, pin 1 top left, counting anticlockwise. Pad 61 is the exposed pad.
- **Drawn by:** hart worker (first committed in b2c627c).
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `hart_bms_hv.loon` at 74adcec. The record is void if the symbol, footprint, part number or a net below changes.

**Pins 10, 12, 37 and 46 changed after that; checked again by loon-sot, 2026-12-22, on both boards at 76422723.** The first check missed that `VREG_AVDD` must be RC filtered (datasheet 6.3.8.1); the audit found it later the same day.

**Result:** all 60 pins and the exposed pad match.

**Land:** close to the datasheet's and accepted. Exposed pad 3.4 × 3.4 mm, pitch 0.4 mm and pad width 0.2 mm are the same. KiCad's pads are 0.8 mm long, the datasheet's 0.875 mm.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 2 | GPIO0 | digital input and output | GPIO0 | `I2C_SDA` |
| 3 | GPIO1 | digital input and output | GPIO1 | `I2C_SCL` |
| 4 | GPIO2 | digital input and output | GPIO2 | `CAN_TX` |
| 5 | GPIO3 | digital input and output | GPIO3 | `CAN_RX` |
| 6 | DVDD | core supply, 1.1 V | DVDD | `+1V1` |
| 7 | GPIO4 | digital input and output | GPIO4 | `AFE_ALERT` |
| 8 | GPIO5 | digital input and output | GPIO5 | `AFE_RST_SHUT` |
| 9 | GPIO6 | digital input and output | GPIO6 | `S3_DFETOFF` |
| 10 | GPIO7 | digital input and output | GPIO7 | `SEC_TRIP_N` |
| 11 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 12 | GPIO8 | digital input and output | GPIO8 | `LAT_SENSE_N` |
| 13 | GPIO9 | digital input and output | GPIO9 | `CAN_PWR_EN` |
| 14 | GPIO10 | digital input and output | GPIO10 | open |
| 15 | GPIO11 | digital input and output | GPIO11 | open |
| 16 | GPIO12 | digital input and output | GPIO12 | open |
| 17 | GPIO13 | digital input and output | GPIO13 | open |
| 18 | GPIO14 | digital input and output | GPIO14 | open |
| 19 | GPIO15 | digital input and output | GPIO15 | open |
| 20 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 21 | XIN | crystal | XIN | `XTAL_XIN` |
| 22 | XOUT | crystal | XOUT | `XTAL_XOUT` |
| 23 | DVDD | core supply, 1.1 V | DVDD | `+1V1` |
| 24 | SWCLK | debug clock | SWCLK | `SWCLK` |
| 25 | SWDIO | debug data | SWDIO | `SWDIO` |
| 26 | RUN | reset when low, pulled up inside | RUN | `MCU_RUN` |
| 27 | GPIO16 | digital input and output | GPIO16 | `LOW_TEST` (checked by loon-sot, 2026-12-22, `eba2d8d5`) |
| 28 | GPIO17 | digital input and output | GPIO17 | open |
| 29 | GPIO18 | digital input and output | GPIO18 | open |
| 30 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 31 | GPIO19 | digital input and output | GPIO19 | open |
| 32 | GPIO20 | digital input and output | GPIO20 | open |
| 33 | GPIO21 | digital input and output | GPIO21 | `LED_SOC1` |
| 34 | GPIO22 | digital input and output | GPIO22 | `LED_SOC2` |
| 35 | GPIO23 | digital input and output | GPIO23 | `LED_SOC3` |
| 36 | GPIO24 | digital input and output | GPIO24 | `LED_SOC4` |
| 37 | GPIO25 | digital input and output | GPIO25 | `BTN_SENSE` |
| 38 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 39 | DVDD | core supply, 1.1 V | DVDD | `+1V1` |
| 40 | GPIO26_ADC0 | digital input and output, or ADC input | GPIO26_ADC0 | open |
| 41 | GPIO27_ADC1 | digital input and output, or ADC input | GPIO27_ADC1 | open |
| 42 | GPIO28_ADC2 | digital input and output, or ADC input | GPIO28_ADC2 | open |
| 43 | GPIO29_ADC3 | digital input and output, or ADC input | GPIO29_ADC3 | open |
| 44 | ADC_AVDD | ADC supply, 3.3 V | ADC_AVDD | `+3V3` |
| 45 | IOVDD | supply for the digital pins, 1.8 to 3.3 V | IOVDD | `+3V3` |
| 46 | VREG_AVDD | analogue supply for the core regulator, 3.3 V | VREG_AVDD | `VREG_AVDD`: +3.3 V through 33 Ω, 4.7 µF |
| 47 | VREG_PGND | power ground of the core regulator | VREG_PGND | `B_NEG` |
| 48 | VREG_LX | switched output, to the inductor | VREG_LX | `VREG_LX` |
| 49 | VREG_VIN | core regulator input, 2.7 to 5.5 V | VREG_VIN | `+3V3` |
| 50 | VREG_FB | core regulator feedback, to the filtered output | VREG_FB | `+1V1` |
| 51 | USB_DM | USB data minus | USB_DM | open |
| 52 | USB_DP | USB data plus | USB_DP | open |
| 53 | USB_OTP_VDD | USB and OTP supply, 3.3 V | USB_OTP_VDD | `+3V3` |
| 54 | QSPI_IOVDD | supply for the flash pins | QSPI_IOVDD | `+3V3` |
| 55 | QSPI_SD3 | flash data 3 | QSPI_SD3 | `QSPI_SD3` |
| 56 | QSPI_SCLK | flash clock | QSPI_SCLK | `QSPI_SCLK` |
| 57 | QSPI_SD0 | flash data 0 | QSPI_SD0 | `QSPI_SD0` |
| 58 | QSPI_SD2 | flash data 2 | QSPI_SD2 | `QSPI_SD2` |
| 59 | QSPI_SD1 | flash data 1 | QSPI_SD1 | `QSPI_SD1` |
| 60 | QSPI_SS | flash select | QSPI_SS | `QSPI_SS` |
| 61 | GND | the only ground, exposed pad | GND | `B_NEG` |
