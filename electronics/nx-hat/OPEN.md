# Open items (block fab)

## Must verify against NVIDIA (P3767 / DS-10712 / DS-11105 / DG-10931 / pinmux, login-gated, not read)
1. **SO-DIMM pinout** is from Antmicro jetson-orin-baseboard rev 1.3.4 (`lib/orin_sodimm_pins.tsv`, Apache-2.0),
   not NVIDIA. Every used pin must be checked against the Orin NX/Nano pinmux before layout.
2. VDD_IN range (designed for 5 V only, safe either way).
3. DSI on the SO-DIMM (left unconnected). Display path: HDMI-input panel or a separate HDMI→DSI bridge.
4. IO voltage of every used module pin. Assumed: I2S/GPIO/UART0/SPI0/DP AUX at 1.8 V (Antmicro notes "1.8V CMOS"),
   CAM_I2C / I2C1 / I2C2 tolerate 3.3 V pull-ups (Antmicro "3.3V PU Bidir"), PCIE0_RST/CLKREQ/WAKE at 3.3 V.
   POWER_EN accepts ~3.0 V (Antmicro "1.8V-5.5V Input", assumed to be POWER_EN).
5. DP1 → HDMI: AC caps + 499 Ω pull-downs copied from Antmicro; DDC on DP1_AUX_P = SCL / AUX_N = SDA assumed.
6. CSI0 + CSI2 as two 2-lane ports (vs CSI0 + CSI1); PCIe naming M.2 PER = card RX (host TX → PER).
7. MODULE_ID (pin 217) unused; FORCE_RECOVERY on a 2-pin jumper; SYS_RESET, SHUTDOWN_REQ, SLEEP/WAKE unconnected.

## Circuit
8. LM5145 compensation, BQ25713 COMP1/COMP2: placeholders. Run TI calculators / copy EVM.
9. BQ25713 is reachable only by the TPS25751 (I2Cc). Module reads charge state via the PD controller. Dock power
   does not charge the pack (V12 is not wired to the charger input). Decide if dock charging is wanted.
10. TPS25751: PP5V tied to GND (sink only), the REF package's 2 exposed pads are not in the symbol, CC caps 330 pF
    [est]; the EEPROM patch has to be built in TI's config tool.
11. BQ77915: OCDP tied to VSS (threshold option unchecked), CBI → VSS (balancing on), PRES driven via diodes from
    system-referenced rails while the FETs are off (check against Fig 9-4 behaviour), OV/UV variant to pick for P50B.
12. NTC: the JST-GH has 2 NTC pins; read as one thermistor (NTC_A → TS, NTC_B → BAT_N). If it is two NTCs, add a
    second sense path (BQ25713 has no TS).
13. TXS0108E with 2.2 k DDC pull-ups is outside TI's recommendation (> 50 kΩ preferred); consider PCA9306 for DDC.
14. Fan PWM through BSS138 is inverted.
15. MAX98357A has no software shutdown wired (SD_MODE from 5 V).

## Mechanical / parts
16. Hat header part (40-pin B2B) not picked; VBAT ≤ 54 V on a fine-pitch connector needs creepage review.
17. M.2 2242 footprint not in KiCad libs (placeholder); SO-DIMM uses KiCad's DDR4 260-pin socket (check vs Orin keying).
18. No layout: fit of SO-DIMM + M.2 2242 + 2 FFC + HDMI + USB-C + XT30 in 100 × 79 mm unproven.
