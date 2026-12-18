# nogn status

Forked from `../nx-hat/nx_hat.loon` on 2026-12-17 (`nogn.loon`); the nx-hat is retired.

Done in the fork:
- removed: nerv hat header (J40, translators, ESTOP/HAT nets), dock pogo pads, stuffing markers (one variant)
- kept: SO-DIMM, LM5145 wide buck (now fed from the PoE PD, VWIDE), rails, USB-C PD sink, BQ25713 charger + BQ77915 pack protector, hub, NVMe, audio, mic mute, fan, HDMI
- added: display touch USB (hub DN2), M.2 E-key Wi-Fi on PCIE1, PMIC_BBAT coin cell, ISM330DHCX IMU, LTR-303ALS, 24AA02 board ID, 1V8 interrupt shifters
- footprint `lib/nxhat.pretty/M2_E_Key_2230` derived from the M-key land pattern [verify]

- PoE: Bel 0826-1X1T-HS-F on MDI0-3, 2 Schottky bridges, TPS2372-4 class 8, non-isolated into the LM5145 (VWIDE)
- GMSL: MAX9296A, 2x HFM with PoC, TPS22810 camera power, privacy LED on CAM_PWR; FFC cameras removed
- display: Waveshare 3.4" round HDMI; touch on hub DN2, GH-2 5 V lead

Build: `VCAD=<vcad-cli-fix build> ./build.sh` (vcad main does not compile against the current tang). ERC: no new
errors (the 13 strap-pin + 2 amp-pad items are inherited from the nx-hat). netcheck: no single-pin nets.

Next:
- footprints: Bel RJ45 (drawing p4), Rosenberger 59S20K (layout MB_601), check M2_E_Key_2230
- MAX9296A CFG0/CFG1 strap values; PoC inductor values; MDI centre-tap treatment vs NVIDIA DG
- power budget (Type 4 ~71 W at the PD); thermal of the Schottky bridges
- placement on 85 x 56 per skul v2 edges; stackup
