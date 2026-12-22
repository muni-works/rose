# brain

> **Not maintained, not checked against the current gate, do not order; needs an owner first.** Applies to `brain`, `carrier` and `module` (coordinator, 2026-12-22). The gate is in [`LOON.md`](../../LOON.md).
>
> **Superseded by [nogn](../nogn/SPEC.md); kept for reference.** nogn is the brain (Cam's decision of 2026-12-18, recorded in [`nerv/SPEC.md`](../nerv/SPEC.md)). Don't delete this folder: kore reuses its power tree, and the footprints and scripts it shares with `limb-controller/` are still needed.
>
> **Unrouted. Do not order.** None of the boards in this folder is finished. KiCad 10.0.9 with zones refilled, 2026-12-22:
>
> | board | unconnected | shorts | clearance errors |
> |---|---|---|---|
> | `brain.kicad_pcb` | 247 | 6 | 24 |
> | `module.kicad_pcb` | 197 | 4 | 21 |
> | `carrier.kicad_pcb` | 62 | 0 | 0 |
>
> The brain shorts include VDD_VDENC_S0 to GND at C192 and GND to VCCA_3V3_S0 at C269. The module's four, all of them:
>
> - `D1C_CS0`, a memory line, to `GND`: the via at (23.76, 14.79) sits on the trace on In4.
> - `NLDO_EN` to `GND` near (16.0, 51.5), two traces on F.Cu.
> - `GND` trace on `U_SOC` pad AV23 at (24.6, 30.6). The pad has no net.
> - `D0A_CA1` trace on `U_SOC` pad AC1 at (15.8, 24.6). The pad has no net.
>
> **The 12 V input clamp is in backwards.** `D1` (SMBJ15A) on `brain` and `carrier` has pad 1, the cathode, on `GND` and pad 2 on `12V`. It would conduct as soon as 12 V is connected and hold the supply at about 0.6 V. `gen_brain.py` writes it that way. Fix in any copy: pad 1 to `12V`, pad 2 to `GND`. KiCad's checks can't see it, because `Device:D_TVS` is a two-way symbol.

The design is described in [`DESIGN.md`](DESIGN.md).
