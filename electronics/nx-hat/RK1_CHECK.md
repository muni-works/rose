# nogn (NX hat) vs Turing RK1: function check

Checked 2026-12-16. Design-only, no loon edits.

**Bottom line:** the pin-level RK1 data was not readable. Turing's RK1 datasheet (V1.0, 2023-11-03) is the only pin table, and both public mirrors returned 404 [D]. Turing gives no public pinout on docs.turingpi.com [A], and forum users say the full doc is shared on Discord or under NDA [F]. What is verified below comes from the mainline Linux device tree [K], Turing's docs [A][T][R], and search snippets. **Every per-pin claim is unverified until someone has the datasheet's pin table in hand.** Get it from Turing (Discord or a support ticket) before committing a mini variant.

## Sources
- [A] RK1 specs: https://docs.turingpi.com/docs/turing-rk1-specs-and-io-ports
- [T] Turing Pi 2 specs and module table: https://docs.turingpi.com/docs/turing-pi2-specs-and-io-ports
- [R] RK1 flashing (maskrom): https://docs.turingpi.com/docs/turing-rk1-flashing-os
- [K] mainline DT: https://raw.githubusercontent.com/torvalds/linux/master/arch/arm64/boot/dts/rockchip/rk3588-turing-rk1.dtsi
- [D] RK1 datasheet, both mirrors 404'd: https://garden.tplant.com.au/Uploads/Turing-RK1-Data-Sheet-V1.0-20231103.pdf and https://garden-d59.pages.dev/Uploads/Turing-RK1-Data-Sheet-V1.0-20231103.pdf
- [L] LattePanda Mu page that maps RK1 pins (snippet only; the page 404'd): https://garden-d59.pages.dev/Hardware/LattePanda-Mu-SOM
- [F] Turing forum, carrier docs (429 on fetch, snippet only): https://forum.turingpi.com/t/20215784/rk1-hardware-documentation-for-custom-carrier-board
- [M] MNT forum, "no standard pinout" on SO-DIMM 260: https://community.mnt.re/t/turing-rk1-module/1900

## Function table

| function | nogn pins / nets | RK1 status | source |
|---|---|---|---|
| VDD_IN | 251-260 +5V_MOD (5 V) | **works (rail level).** The module input rail is a fixed 5 V `vcc5v0_sys` feeding the RK806 PMIC and the fan. Pin assignment to 251-260 and peak current are unverified. Budget ≥ 3 A: Turing's own spec is 5 V / 3 A at the board level. | [K] [A] |
| POWER_EN | 237, diode-OR + R1 100k | **works (likely).** Pin 237 = POWER_EN, high on and low off, per the RK1-datasheet snippet in [L]. The threshold and max voltage are unverified, so check that the CHRG_OK/DOCK_PGOOD levels are safe for RK3588 IO. | [L] |
| MODULE_ID | 217, NC | unverified. Leaving it NC is harmless if RK1 ignores it. | — |
| Power sequencing | POWER_EN after +5V_MOD | unverified. Not documented publicly. | — |
| CSI0 / CSI2 (2 × 2-lane) | 4/6, 16/18, 9/11 (CAM0 clock); 22/24, 34/36, 28/30 | **differs / unverified.** RK1 has 2 × 4-lane MIPI CSI + 1 × 4-lane D-PHY RX [A]. The mainline DT enables no camera [K]. Whether the Jetson CSI pin positions (and the CSI1_CLK-on-9/11 quirk) map to RK3588 lanes is unknown. Needs a vendor camera DT on Rockchip BSP either way. | [A] [K] |
| CAM I2C | 213/215, 232/234 | unverified. | — |
| PCIe → M.2 | 131-157, 160/162, 179-181 | **works (likely).** RK1 drives `pcie3x4` (Gen3 x4), and Turing Pi 2 lists RK1 M.2 NVMe as PCIe 3.0 x4 on the same SO-DIMM pins it uses for Jetson. Reset is RK GPIO4_B6, but its SO-DIMM pin (181?) is unverified. CLKREQ/WAKE are unverified. The TX/RX swap fix from PINCHECK.md applies to both. | [K] [T] |
| USB0 (recovery) | 109/111 USBC_DN/DP; FORCE_REC 214 + J1 | **differs.** USB0 = USB 2.0 OTG and is the maskrom/flash port [K][R]. Maskrom entry on TPi2 is BMC-driven, and the strap pin is undocumented [R]. Whether 214 (FORCE_RECOVERY) triggers maskrom is **unverified**. | [K] [R] |
| USB1 → USB2514B | 115/117 | **works (likely).** `usb_host1` is the USB 3 host, and USB2 host-only on u2phy2. TPi2 routes USB to RK1 nodes like Jetson. Exact pin match unverified. | [K] [T] |
| Ethernet MDI | 184/186, 190/192 → DF40 | **works (likely).** RK1 has an on-module RTL8211F PHY (gmac1, RGMII), so MDI comes out on the edge like Jetson. TPi2 switches all modules the same way. MDI pair order is unverified. | [K] [T] |
| PD/charger I2C1 | 189/191 PD_SCL/SDA | **unverified.** The mainline DT has i2c0/i2c1 used on-module for regulators and i2c6 for the RTC. Which RK3588 bus lands on 189/191 is unknown; it needs a DT overlay. | [K] |
| DP1 → HDMI | 63-83, 94-100 | **differs / unverified.** The DT comment says USBDP0 "drives the DisplayPort pins", i.e. native DP, not TMDS [K]. The hat's passive DP→HDMI path assumes the Jetson DP1 can emit HDMI. RK1 HDMI 2.1 is on the module [A], and TPi2 HDMI works with RK1 via SW1 settings different from Jetson's [T], which suggests a different signal source. **Biggest risk.** | [K] [A] [T] |
| I2S | 193/197/199 | unverified. RK1 has 2 × I2S [A], but no i2s node is in mainline [K]. | [A] [K] |
| Fan PWM / tach | 206 / 208 | **differs (likely).** RK1 fan = pwm0 ch0, tach GPIO0_A4 [K]. Whether those sit on 206/208 (or the Jetson default 230/208) is unverified, so it may need a DT remap. | [K] |
| GPIOs 118, 124, 126, 127, 128, 130 | HAT_SYNC, ESTOP, MUTE_STATUS, PWR_HOLD, PD_IRQ, NTC2_HOT | unverified. These need the pin table plus a DT overlay. **PWR_HOLD must default low/hi-Z at boot on RK1 too.** | — |
| IO voltage | 1.8 V assumed (TXS0108, SN74AUP1T34, PCA9306) | unverified. RK3588 GPIO banks can be 1.8 or 3.3 V, and the RK1 per-bank choice is not public. Jetson is 1.8 V. | — |
| UART/SPI to hat | 89-101 | unverified. TPi2 says RK1 uses the same debug-UART pins as Jetson [T]. Pins 99/101 are probably a match; SPI is unknown. | [T] |

## Mini (RK1) variant: stuffing / BOM
No copper change can be justified yet. Likely set:
1. **Same PCB, same 5 V +5V_MOD.** Check that U5 covers ≥ 3 A plus the fan.
2. **Display:** plan for no HDMI on mini, or DNP the HDMI path, until the DP1 pin function is confirmed.
3. **Recovery:** keep J1/FORCE_REC. If 214 isn't maskrom on RK1, add a pad to RK1's maskrom/eMMC-CLK strap (needs the datasheet). USB0 on 109/111 stays the flash port.
4. **Software, not BOM:** RK1 DT overlay for the PD I2C bus, fan PWM/tach, the hat GPIOs, I2S, and CSI.
5. **Unchanged if the pin map holds:** M.2 x4 NVMe, USB hub, MDI to DF40, POWER_EN OR.

## Unverified (need the RK1 datasheet pin table)
Pin numbers for everything except POWER_EN 237, plus MODULE_ID, power sequencing, VDD_IN current, IO voltage per bank, the maskrom pin, the CSI lane mapping, the DP1 mode, and which I2C bus sits on 189/191.

## Update 2026-12-16: mainline device tree (relayed by the hat-skunkworks session)
Source: torvalds/linux master, `arch/arm64/boot/dts/rockchip/rk3588-turing-rk1.dtsi`.
- **Display: DP only.** "On the RK1, USBDP0 drives the DisplayPort pins", dp-lane-mux <0 1 2 3> (all 4 lanes DP),
  no hdmi0 node. nogn's DP1 → HDMI path (AC caps + TMDS + DDC on AUX) does **not** work with RK1. Mini options:
  DP connector, DP→HDMI bridge, or no display. Stuffing: on mini, DNP J34/U31/U32/U34 and the HDMI passives.
- Ethernet: gmac1 RGMII to an on-module PHY (id 001c.c916, RTL8211F class), gigabit. MDI out the edge as on Jetson (pair order unverified).
- PCIe: pcie3x4 (NVMe) and pcie2x1l1 enabled.
- USB: USB3 only on usbdp_phy1 / usb_host1. USB0 is USB 2 only; u2phy0_otg is the OTG/flash port. u2phy2 is a host.
- Fan: pwm0m2, tach on GPIO0_A4 (SO-DIMM pins unverified).
- I2C: i2c0/i2c1 are the PMIC, i2c6 the RTC (hym8563). Which RK3588 bus lands on SO-DIMM 189/191 (nogn's PD/charger bus) is unverified.
- Console: serial9 at 115200.
- Still unknown: SO-DIMM pin numbers, FORCE_REC, power sequencing. The datasheet request to Turing is on hold (Cam).
