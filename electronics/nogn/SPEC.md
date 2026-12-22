# nogn: head brain (spec, locked 2026-12-17)

Replaces the nx-hat (`electronics/nx-hat`, retired; its routing stopped at 151 open). Outline, holes and art: [../STANDARD.md](../STANDARD.md).
Talks to [nerv](../nerv/SPEC.md) over one PoE cable. Runs alone on a desk from PoE, USB-C or its own battery.

## Front (module side)
- SO-DIMM 260 socket, module centred (70 × 45). **Orin NX only** (coordinator, 2026-12-22): the module gets 9 to 12.6 V, see `MODULE_FIT.md`.
- Placement (skul v2, rose `claude/desk-head` 299e7b9, `head/desk/SKUL-V2.md`): vertical in the head mid-plane, module side +y; board (u, v) -> head x = -52 + u, z = 96 - v. Back-side parts <= 6 mm; module + plate + fan <= 26 mm; 7 mm M3 standoffs from a printed keel.
- Bottom edge (faces down, the neck): RJ45 PoE at u = 36; 2x HFM eye jacks at u 70-82 with the IMU (ISM330DHCX, I2C1 0x6A) beside them.
- Right edge (the face side, 8 mm to the display): HDMI side-entry (+y) or right-angle at v 5-20; privacy LED at v ~52 (light pipe to the chin), hardwired to camera power.
- Left edge (back of head, wall 1-3 mm): USB-C dev (USB device/recovery + PD power in) and recovery/reset pinholes, v 40-54.
- Top edge: fan header (4-pin, PWM + tach; airflow +y to a side vent); ambient light sensor (LTR-303ALS, I2C1 0x29) at u >= 78, light pipe to the brow.

## Back
- NVMe M.2 2242 (M-key, PCIE0 x4). Wi-Fi: **Intel AX210 on M.2 2230 E-key on PCIE1 x1** (pins 167-175, 182/183), 2× U.FL to shell antennas (fallback: Ezurio IF573 solder-down).
- GMSL2 deserializer **MAX9296A** (2-link), eye A -> CAM0, eye B -> CAM1, 2 CSI lanes each; FSYNC from module GPIO01. Camera power over coax from V12 via TPS259474L; the privacy LED hangs on that rail. HFM: Rosenberger 59S20K-40MT5-Z (PCB-side plug). Eyes: 2× e-con AR0234 global-shutter GMSL2 (MAX9295 serializers); confirm the Orin NX driver with e-con. **Open again (2026-12-22):** too deep for the eyes (skul), and e-con doesn't name the Orin NX for its GMSL2 modules. Nothing uses the cameras for balance, and rose doesn't rule out a rolling shutter. A small CSI camera on a short flat cable is being looked for, then the MAX9296A may go.
- RJ45 with magnetics (see bottom edge). 802.3bt **Type 4** PD (TPS2372-4, class 8, 2 Schottky bridges) feeding the LM5145 54 → 12 V buck **non-isolated** (RTN = board GND). Deviation from 802.3 isolation: fine inside a closed robot and on standard PSEs (their output floats); Cam confirmed non-isolated 2026-12-17. RJ45: Bel 0826-1X1T-HS-F (4PPoE 100 W, 1 A/pair).
- 12 V bus with priority between PoE and USB-C PD; 3S charger + BMS for the head battery (reuse the nx-hat's charger/BMS design); 5 V for the module.
- USB hub → USB mic array (XVF3800 class) + touch; speaker amps ×2 with speaker connectors; touch-pad header.
- RTC: the module PMIC keeps time from PMIC_BBAT (pin 235) on a CR1220 cell; no separate RTC chip. Board-ID EEPROM, SN/board code.

## Display
Waveshare 3.4" 800 × 800 round HDMI (SKU 27478, chosen by skul): short flat HDMI cable from nogn's side-entry HDMI; touch over USB-C from a GH-4 pigtail (hub DN2); 5 V ~300 mA, with a GH-2 power lead fitted in case its power port is separate. The Orin has no DSI, so no bare-panel FPC.

## Power budget (to fill in)
Module mode (15/25/40 W) + display (~3 W) + cameras + charger + amps must fit Type 4 (~71 W at the PD) with margin.

## Fab
Stackup and thickness are this board's call. No upload, quote or order without Cam's go.

## Open
- Confirm whether the Waveshare 27478 powers from its touch USB-C (drop J702) or needs the separate lead. HDMI on nogn must be side-entry (6 mm in front of the right edge).
- e-con AR0234 on Orin NX (driver), HFM vs FAKRA Z-code on the camera leads.
- Which display module exactly (VIEWE vs FanyiTek), mount and cable.
- Head mass and neck sizing (body team).
