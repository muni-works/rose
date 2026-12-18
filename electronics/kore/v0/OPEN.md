# kore v0: open questions (2026-12-17)

## For the nogn session (questions only; nogn's files weren't touched)
1. **HDMI lane order on DP1 (63–83).** kore follows the Jetson HDMI-on-DP convention [G]:
   - TXD0 = TMDS D2
   - TXD1 = D1
   - TXD2 = D0
   - TXD3 = CLK

   Which jack pins does nogn route each DP1_Lx to? Does nogn put ESD/CMC at the jack? kore AC-couples (220n) on the module.
2. **HDMI 1.8 V sideband.** kore puts 47k pull-ups to 1.8 V on DDC and 100k down on HPD. Confirm that nogn's 5 V shifters expect a 1.8 V push-pull/open-drain SoC side.
3. **PCIe PERST (181/183).** kore drives these through an LSF0108 FET with a 10k pull-up to 3.3 V on the module, so they're open-drain-like. OK? And WAKE (179) has a 10k on kore: does nogn also pull it up?
4. **Socket clearance.** What's the max bottom-side height under the module, and the edge thickness (1.2 mm assumed)?
5. **Pin 210 CLK_32K_OUT and Wi-Fi SUSCLK.** The AX210 wants 32 kHz SUSCLK. nogn has 210 NC; kore can drive it from the RTC CLKOUT if nogn wants it.

## Design (kore)
6. **RTL8211F RGMII at 1.8 V.** The -CG part is specified for 3.3/2.5 V RGMII [G]. Options:
   - (a) the RTL8211F(D)-VD, which supports 1.8 V [G, check];
   - (b) run GPIO3's domain (VCCIO5?) at 3.3 V and move nogn's GPIOs off it.

   The bank-to-VCCIO map isn't confirmed; it needs Rockchip's RK3588 Hardware Design Guide.
7. **RK3588 bank → VCCIO domain table.** It isn't in the Rev 1.1 datasheet extract. kore assumes every GPIO1/3/4 pin used is in a 1.8 V domain (VCCIO1/3/4/5/6 all at 1.8 V), and PMUIO2 (GPIO0_B–D) at 3.3 V as on [5B].
   - Check: FAN_TACH (GPIO0_A4, PMUIO1 1.8 V) and RTC_INT (GPIO0_B0, PMUIO2 3.3 V, but pulled to 1.8 V!). **RTC_INT_L pull-up rail is wrong if GPIO0_B0 is on PMUIO2 = 3.3 V; fix once confirmed.**
8. **LPDDR5 setpoints.** BUCK6 = 1.05 V and BUCK9 = 0.5 V are set by FB dividers that assume a 0.5 V reference, inferred from brain's ratios [E]. Confirm against the RK806 datasheet's FB reference, or use RK806 internal (I2C/SPI) setting with FB tied as [5B+].
   - VDD2L SY8089: 100k/200k on a 0.6 V FB gives 0.9 V [E].
9. **LPDDR5 DQ swizzle.** None for now (1:1, as [5B+]). Ask whether the Rockchip DDR bin allows in-byte swaps on LP5, if routing needs them.
10. **Micron :D die rev.** The ball map was checked against :B/:C (identical). Get the Y52Q datasheet for :D, and confirm "-020" speed and the package pitch (0.8 × 0.65 [E]).
11. **Symbols with placeholder pin numbers [G]:**
    - PI6C557-05B (TQFN-20)
    - LSF0108 / LSF0102
    - TPS259472
    - HYM8563
    - RTL8211F

    Generate each from its datasheet pin table, the brain way, before export. The nets are right; the pin numbers aren't verified.
12. **SO-DIMM edge footprint.** The geometry is [G]: 0.5 mm per side, key after pin 144. Take it from the Jetson module drawing.
13. **PCIe2 combo PHY refclk.** The 5B drives slots from the SoC's PCIE20 REFCLK; kore drives the AX210 from the HCSL buffer and test-points PCIE20_2_REFCLK. Check whether the combo PHY needs that ball as an input when the external clock is used (DT `rockchip,ext-refclk`?).
14. **POWER_EN threshold.** The eFuse EN ÷2 divider turns on at ~2.4 V. Confirm the TPS25947 EN/UVLO rising threshold (1.2 V [S? TI ds]) and the hysteresis.
15. **eFuse current limit.** R_ILM of 1.2k for ~4 A is [E]; compute it from the datasheet.
16. **VBUSDET tied high.** This assumes maskrom enumerates with VBUSDET high and no VBUS [E]. The 5B does the same [S*].
17. **Mainline DT.** kore needs its own `rk3588-muni-kore.dts`, since CSI, HDMI, I2C3/I2C8 and the GPIOs differ from the RK1's. Write it from `pinmap.csv`.
18. **Thermal.** Is RK3588 ~10–12 W sustained under nogn's plate OK? nogn says 40 W is budgeted.

## Sourcing / process (Cam's call)
19. Rockchip parts, the PHY and the eMMC: 0 at CircuitHub. LPDDR5: 1,050 at CircuitHub, 0 at LCSC. Pick the assembly house and the consignment plan.
20. The vcad CLI isn't built here, so `build.sh` (export, netcheck, ERC) hasn't run. Next step: build it and run.
