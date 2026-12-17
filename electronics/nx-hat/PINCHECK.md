# NX hat SO-DIMM pin check vs NVIDIA sources

Checked 2026-12-16. Design-only, no loon edits. Per-pin data is in `lib/pin_verify.csv` (new columns `p3768_name`, `p3768_match`, `io_voltage`, `io_source`).

## Sources (all on disk)

- **P3768 A04 OrCAD schematic** (`P3768_A04_OrCAD_schematics(base_version).pdf`). Module connector J2A/B/C is on p4 (SODIMM 1/3), p5 (2/3) and p6 (3/3). Every pin 1-262 was parsed from the symbol text. CAM FPC nets are on p5, DP/HDMI on p17, power button / POWER_EN on p12, and the MODULE_ID table on p8.
- **SP-11324 v1.3**, the devkit carrier spec. Page numbers below are the printed ones: p1 (VDD_IN/MODULE_ID note), p12-13 (M.2 E), p14-15 (M.2 M x4), p18-19 (camera J20/J21), p20-21 (40-pin), p24 (button header), p25 (fan), p30 (power diagram).
- **orin_ct.pdf** is NVIDIA **DS-11105, the Jetson Orin Nano Series module datasheet** (preliminary). It is the same document the earlier `nvidia_ds11105` column came from. Page numbers below are PDF pages: p8-9 (CSI/cam), p15 (USB), p16-17 (PCIe), p19 (UART/SPI), p21 (I2C), p22 (I2S/GbE), p24 (power/strap pins), p26 (power-on sequence), p29 (GPIO), p32 (pin map), p33 (Table 22, operating conditions).

## Counts (158 pins carrying a hat net, GND included)

- **Name match against the P3768 symbol: 158/158 yes, 0 NO, 0 not-found.** The `?` rows 241-250 (GND) and 251-260 (VDD_IN) are now confirmed (P3768 p4, DS p32).
- **IO voltage:** sourced for 155 pins. 3 are `unverified`: 98, 100 (DP1_AUX in DDC use) and 94 (HDMI_CEC). P3768 only uses DP1 as DisplayPort through a PI3AUX221 mux (p17), and no on-disk doc gives the module-side level for DDC or CEC use. The hat's assumption of 1.8 V plus a PCA9306/TXS0108E stays open. Check it against the Orin NX/Nano design guide (DG-10931), which is not on disk.
- **VDD_IN:** 4.75-5.25 V with MODULE_ID low, 4.75-20 V with MODULE_ID high (DS p33 Table 22; DS p24 says "5V to 20V"). The devkit only supplies 5 V; MODULE_ID's pull-up R231 is not fitted (SP p1, P3768 p8). **The hat's 5 V +5V_MOD is in range for both module types.**

## Mismatches: connections that differ from the NVIDIA devkit

Every pin name matches. Two connections differ from the devkit.

### 1. PCIe0 → M.2 M-key: TX and RX are swapped (must fix)

P3768 / SP p14-15 puts the **module RX** pairs on the M.2 pins 41/43, 29/31, 17/19 and 5/7, and the **module TX** pairs on 47/49, 35/37, 23/25 and 11/13. Example: M.2 pin 47/49 = PCIE0_TX0_N/P (134/136), "Transmit, Output", and pin 41/43 = PCIE0_RX0_N/P (131/133).

`nx_hat.loon` J31 does the opposite. It puts PCIE_TXC0..3 (module TX through 220n) on 41/43, 29/31, 17/19 and 5/7, and PCIE_RX0..3 on 47/49, 35/37, 23/25 and 11/13. The comment "Module TX -> M.2 PER" is wrong in the M.2 pin-number sense.

**Change in J31:** swap the nets. 41/43 ↔ 47/49, 29/31 ↔ 35/37, 17/19 ↔ 23/25, 5/7 ↔ 11/13. The 220n caps stay on the module-TX side (C140-C147), so the PCIE_TXCn nets land on 47/49, 35/37, 23/25 and 11/13. Fix the comment too. SO-DIMM pins 131-157 and 160/162 themselves are correct.

### 2. CAM0 clock pin (likely fix, confirm in DG)

On P3768 (p5 crop, SP p18 Table 3-1), CAM0/J20 is wired as CSI0_D0/D1 data with **CSI1_CLK on SO-DIMM 9/11** as the clock. **CSI0_CLK (10/12) only goes to test points TP59/TP60.** DS-11105 p8 lists 9/11 as "RSVD (CSI1_CLK)" on Orin Nano. The devkit still uses those pins for its working CAM0.

The hat routes CAM0_CK to 10/12 (CSI0_CLK). That is not the proven devkit wiring.

**Suggested change:** move the `CAM0_CK_N` / `CAM0_CK_P` nets from SO-DIMM pins 10/12 to **9/11**, and leave 10/12 unconnected (or on test points). Confirm against DG-10931 before fab.

CAM1 is fine. J21 in its 2-lane config uses CSI2_CLK (28/30) with CSI2_D0/D1 (22/24, 34/36), exactly as the hat does. In 4-lane mode it adds CSI3_D0/D1.

## Answers to OPEN.md questions

- **DDC on DP1_AUX:** pin 100 DP1_AUX_P = HDMI_DDC_SCL, pin 98 DP1_AUX_N = HDMI_DDC_SDA (P3768 p6 symbol aliases). The hat matches. TMDS mapping (P3768 p6): DP1_TXD0 = HDMI_TXD2, TXD1 = TXD1, TXD2 = TXD0, TXD3 = HDMI clock. The hat's C160-C167 match. HPD (pin 96) runs at 1.8 V on the module side (P3768 p17, inverter on VDD_1V8).
- **CSI pairing:** two 2-lane ports as on the devkit are (CSI0 data + CSI1_CLK) and (CSI2 data + CSI2_CLK). That is CSI0/CSI2, with the clock caveat in mismatch 2.
- **PCIe0 naming/direction:** module pins are correctly named (DS p16: RX = input, TX = output). The direction at the M.2 connector is wrong (mismatch 1).
- **POWER_EN (237):** active high (on) / low (off). Analog input, 5.0 V max, Schmitt buffer plus 100k pull-down on module (DS p24). Assert it only once VDD_IN is stable (DS p26). On the devkit it is driven by an SN74LV1T125 buffer (P3768 p12). The hat ORs CHRG_OK, DOCK_PGOOD and PWR_HOLD3 into POWER_EN through diodes. Check that none of those can go above 5 V, and that CHRG_OK cannot assert POWER_EN before +5V_MOD is up. The hat's R1 100k pull-down is redundant with the module's but harmless.
- **MODULE_ID (217):** a strap. Tied to GND on 5 V-only modules, floating on 5-20 V modules, where the carrier pulls it high to select HV (DS p24; P3768 p8 table, R231 10k not fitted). Leaving it unconnected on a 5 V-only hat is consistent with the devkit.
- **Fan note:** the devkit runs fan PWM on GPIO14 (pin 230) and tach on GPIO08 (208), through 5 V shifting (SP p25). The hat uses GPIO07 (206, PWM-capable per SP p21/DS p23) for PWM. That is valid, just not the devkit default, so the fan control needs a pinmux/DT change.
