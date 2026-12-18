# RK3588 SO-DIMM module: reference notes (2026-12-17)
Sources:
- [5B] ROCK 5B v1.423 schematic https://dl.radxa.com/rock5/5b/docs/hw/radxa_rock_5b_v1423_sch.pdf (the v1450 URL 404'd)
- [5B+] ROCK 5B+ v1.2 schematic https://dl.radxa.com/rock5/5b+/docs/hw/radxa_rock5bp_v1.2_schematic.pdf
Text pulled with pdftotext -layout/-raw. Positional reads of the schematic are less certain than a part value printed next to its refdes, so those are tagged [S*] = sourced but inferred from the layout.

## A1 PCIe refclk
- [S] 5B: Y1101 is a 100 MHz 3.3 V 3225 oscillator. It drives U5 "Au5426" (Aurasemi 4-output HCSL fanout buffer, LMK00304-style pinout), powered from VCC3V3_PI6C_05 (RT9193-33 LDO U20, EN=PCIE30x4_PWREN_H). Each output has 33R series and 49.9R to GND.
  - CLKoutA0 -> PCIE30_PORT0_REFCLKP/N_IN (SoC refclk input)
  - CLKoutA1 -> PCIE30_REFCLK_SLOT (the M.2 M-key slot)
  - CLKoutB1 -> PCIE30_PORT1_REFCLK_IN
  - CLKoutB0 unused on 5B. On 5B+, REFout/B0 drives PCIE30_REFCLK_SLOT1 (the second M.2).
- So the M.2 M-key clock comes from the buffer, not the SoC [S]. The SoC PCIe3 PHY takes its reference from that buffer as an input.
- [S] PCIE20_x_REFCLK come from the SoC (the pins are "input or output"). PCIE20_1_REFCLK -> M.2 E-key (WiFi) CLK pins 47/49. PCIE20_0_REFCLK -> 2.5GbE controller page [S*].
- The prompt's 9FGV0441 / PI6C557 are not what Radxa uses. Radxa's net name "VCC3V3_PI6C_05" suggests an earlier PI6C557-05 design [E].

## A2 Maskrom
- [S] BOOT_SARADC_IN0 (SoC SARADC_IN0_BOOT AM16): R1511 100K pull-up to VCCA_1V8_S0, R1509 pull-down DNP, J9510 "KEY" 2-pin from the net to GND. Pressing it gives 0 V = USB maskrom (Level 1). Boot table: Rdown 20K=SD, 51K=eMMC, 100K=FSPI M0, 200K=M1, 499K=M2, all with 100K up.
- [S*] 5B TYPEC0_USB20_VBUSDET: R2610 4.7K, apparently to VCC_1V8_S3, so it is held high regardless of VBUS (the Type-C port is also the power input).
- [S] 5B+ TYPEC0_OTG_VBUSDET: divider from 5V_USB, R74 10K / R75 20K, giving about 3.3 V [E].
- [E] If VBUSDET is low the DWC3/USB2 device side does not see a session, so maskrom usually won't enumerate. Tie VBUSDET high (as on 5B) or divide it from the connector VBUS. Not verified against the Rockchip TRM.

## A3 HDMI TX0 (5B)
- [S] TMDS: 220 nF 0201 AC-coupling caps on every pair (C90449-C90456). Then MCZ1210AH900L2 common-mode chokes (L5003-L5006), ESD73034D (ED4808/9, Cj<=0.2 pF) and a Type-A connector J5003.
- [S] Source termination: 8x 499R from the TMDS lines to WNM6002 NMOS switches (Q9525-Q9528), gated by HDMI0_TX_ON_H (GPIO4_B1).
- [S] SCL/SDA: 2SK3018 NMOS pass-gate shifters Q9520/Q9521, 47K pull-ups on the SoC side to VCC_1V8_S0, 1.8K pull-ups on the port side to VCC5V_HDMI_TX0 (VCC5V0_SYS via a B5819WS diode).
- [S] CEC: 2SK3018 Q9524 with 27K pull-up on the port side; SoC side 47K.
- [S] HPD: HDMITX0_HPDIN_M1 = GPIO1_A5, through 2SK3018 stages Q9522/Q9523 with a 1.2K/47K divider [S*].
- [S] GPIOs: SCL_M0=GPIO4_B7, SDA_M0=GPIO4_C0, CEC_M0=GPIO4_C1, HPD_M1=GPIO1_A5.
- [E] Pull-up rails and the VCCIO4 net naming put all of them at 1.8 V.
- [S] HDMI_TX0_REXT R1708 = 8.2K 1% (TX1 R1719 also 8.2K).
- ESD on the DDC/CEC/HPD lines: ESD5341N x5 [S].

## A4 RK806-1 power on (5B)
- [S] PWRON (pin 4) = PWRON_L. It goes to button SW9207 to GND, C2265 1 nF, ESD ED4806.
- [S] VDC (pin 32) = PMIC_VDC, fed from D2200 B5819WS through a R2216/R2217 200K/200K divider. The divider source is presumably VCC4V0_SYS / VCC5V0 [S*]. VDC high powers the PMIC on automatically.
- [S] RESETB (pin 40) -> RESET_L -> SoC NPOR (M31, 1.8 V only, internal pull-up).
- [S] PMIC_INT_L -> GPIO0_A7. PWRCTRL1-3 -> PMIC_PWR_CTRLx (SoC PMIC_SLEEP).
- [S] SPI bus. EXT_EN (pin 39) is pulled up with 10K.
- [G] To power up only when the external ~3.0 V active-high enable is present, drive VDC from the enable, either directly or through a divider (no diode from the system rail), and leave PWRON pulled up. Check the VDC threshold in the RK806 datasheet (https://datasheet.lcsc.com/lcsc/2401261533_Rockchip-RK806-1_C5156483.pdf); not verified here.
- [G] Alternative: gate the PMIC input supply with a load switch on the enable.

## A5 RTC (5B)
- [S] U3 HYM8563TS on I2C6_M0 (addr A2/A3). INT -> RTC_INT_L (GPIO0_B0), R117 47K pull-up to VCC1V8_PMU_DDR_S3.
- [S] 32.768 kHz crystal Y2, 3215 2-pin.
- [S] CLKOUT -> R118 22R -> 32KOUT_WIFI -> M.2 E-key pin 50 (SUSCLK).
- [S] SoC CLK32K_IN (GPIO0_B2) is not driven by the RTC; it is used as WIFI_WAKE_HOST_H.
- [S*] Backup: J2 BAT-3V header (1.25 mm) feeding VDD through D2 B5819WS, C228 100 nF. The main-rail OR source was not resolved.

## A6 IO domains (5B)
| domain | rail | V | RK806 source |
|---|---|---|---|
| PMUIO1 | VCC1V8_PMU_DDR_S3 [S] | 1.8 | PLDO (VCC_1V8_S3_PLDO6 net alias) [S*] |
| PMUIO2 | VCC_3V3_S3 [S] | 3.3 | [G] RK806 buck/LDO, not traced |
| VCCIO1 | VCC_1V8_S0 [S] | 1.8 (1.8-only domain) | [G] |
| VCCIO2 (SD) | VCCIO_SD_S0 [S] | 1.8/3.3 switchable | RK806 LDO [E] |
| VCCIO3 | VCC_1V8_S0 [S] | 1.8 | |
| VCCIO4 | VCC_1V8_S0 [E] (net named GPIO1_B7_U_1V8) | 1.8 | |
| VCCIO5 | VCC_3V3_S0 [S] | 3.3 | |
| VCCIO6 | VCC_3V3_S0 [S] | 3.3 | |
| EMMCIO | VCC_1V8_S3 [S] | 1.8 | |
The rail-to-RK806-output mapping beyond PLDO6 is not traced. Get it from the RK806 page (sheet 22).

## A7 Values (5B)
- [S] 24 MHz crystal Y1100: 3225 4-pin, 1%. 18 pF C0G load caps C1101/C1102, 510K feedback R1103, 22R series on XOUT (R1101).
- [S] REXT resistors:
  - TYPEC0_USB20_OTG0_REXT R1405 200R 1%
  - OTG1_REXT R1406 200R
  - USB20_HOST0_REXT R1400 200R
  - TYPEC0_DP0_REXT R1402 8.2K 1%
  - PCIE30_PORT0_RESREF R1801 200R 1%
  - PCIE30_PORT1_RESREF R1807 200R 1%
  - HDMI TX REXT 8.2K
- [S] eMMC: the schematic gives no part number. 5B+ uses a generic "EMMC_B153_2L" symbol (U13), and 5B shows only the eMMC block.

## B. Stock (CircuitHub search_parts, 2026-12-17; CircuitHub returns stock only, no prices)
| part | CH distributorStock | price |
|---|---|---|
| RK3588 (Rockchip) | 0 [S] | - |
| RK806-1 | 0 [S]. LCSC C5156483: search snippets show 13/39/700 stock, $3.82-4.59 @1, ~$2.5-2.8 @500-1000 [S, undated snippet] https://lcsc.com/product-detail/Power-Management-Specialized_Rockchip-RK806-1_C5156483.html | |
| RK860-2 | 0 [S] | - |
| RK860-3 | 0 [S] | - |
| RTL8211F-CG | 0 [S] | - |
| RTL8211FI-CG | 0 [S] | - |
| KLMCG4JETD-B041 64GB | 0 [S] | - |
| SDINBDG4-64G | 0 [S] | - |
| HYM8563TS | not in CH (only PCF8563TS) [S] | - |
| TCA9406DCUR | 9 [S] (TCA9406DCTR 16,821) | - |
| 9FGV0441AKILF | 2-4 [S] | - |
| PI6C557-05BLEX | 2,621 [S] | - |
Not done: q1/q100 prices, Foresee eMMC, Au5426, PCA9306/NXS0102, the 24/25 MHz and 32.768 kHz crystals. LCSC search pages render empty to fetch. Rockchip parts have zero western-distributor stock and need LCSC/JLC or a broker [E].
