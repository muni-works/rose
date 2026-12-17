# Stuffing variants

One PCB, two stuffings, set by DNP fields. In `nx_hat.loon`, refs between `;; @head-only` and `;; @end` are fitted
only on **head**; refs between `;; @nerv-only` and `;; @end` are fitted only on **nerv**. Everything else is fitted on
both. `VARIANT=head ./build.sh` (default) or `VARIANT=nerv ./build.sh` writes the DNP fields; `variants.csv` lists
every variant-specific ref.

| block | head (skul / cortex) | on-nerv (rose body, frog max) |
|---|---|---|
| module, NVMe, 2 × CSI, HDMI, USB hub, fan, all rails, LM5145 wide buck, LM74700 for V12 | fit | fit |
| dock pads + TVS + Schottky + dock ESD (J10, D10, D11, U10) | fit | DNP |
| USB-C PD (J11, U11–U13), BQ25713 + power stage, VSYS_CHG ideal diode (U15, Q15) | fit | DNP |
| pack: XT30, JST-GH 6, 10 A fuse, tap fuses, BQ77915 + FETs + shunt, PRES wake | fit | DNP |
| mic mute switch + TPS22918 + XVF3800 connector, 2 × MAX98357A + speaker connectors | fit | DNP |
| hat header J40, VBAT TVS + Schottky, 3V3_HDR LDO, TXS0108 link, e-stop translator, ID EEPROM, MDI caps | DNP | fit |

Counts: head variant 22 DNP; nerv variant 119 DNP. On the nerv variant CHRG_OK has no source (its pull-up R79 is
DNP with the charger); POWER_EN comes from DOCK_PGOOD (nerv VBAT through the wide buck) or PWR_HOLD.

## Module tier (Cam 2026-12-16): mini = Turing RK1, pro = Orin Nano 8 GB, max = Orin NX 16 GB
Orthogonal to head / nerv. **mini has no display** (the RK1 drives DP only, RK1_CHECK.md; no DP connector or
bridge). On mini, DNP the HDMI block: J34, U31, U32, U34 and their passives (AC caps, 499 Ω pull-downs, DDC/HPD
pull-ups, +5V_HDMI switch). pro / max fit it. Not yet in stuff.py: add a `mini` tier flag when the RK1 pinout is
confirmed.
