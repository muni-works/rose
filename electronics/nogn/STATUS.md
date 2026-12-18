# nogn status

Forked from `../nx-hat/nx_hat.loon` on 2026-12-17 (`nogn.loon`); the nx-hat is retired.

Done in the fork:
- removed: nerv hat header (J40, translators, ESTOP/HAT nets), dock pogo pads, stuffing markers (one variant)
- kept: SO-DIMM, LM5145 wide buck (now fed from the PoE PD, VWIDE), rails, USB-C PD sink, BQ25713 charger + BQ77915 pack protector, hub, NVMe, audio, mic mute, fan, HDMI
- added: display touch USB (hub DN2), M.2 E-key Wi-Fi on PCIE1, PMIC_BBAT coin cell, ISM330DHCX IMU, LTR-303ALS, 24AA02 board ID, 1V8 interrupt shifters
- footprint `lib/nxhat.pretty/M2_E_Key_2230` derived from the M-key land pattern [verify]

Next:
- PoE: RJ45 4-pair magjack on the module MDI0-3 + TPS2372-4 (Type 4) + bridges -> VWIDE (pin tables pending)
- GMSL: MAX9296A (or MAX96714) on CSI, 2x HFM, FSYNC, camera power + privacy LED; remove the CAM FFCs (J32/J33)
- build (needs a vcad CLI binary), ERC, netcheck
