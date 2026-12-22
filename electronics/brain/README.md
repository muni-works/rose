# brain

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
> The brain shorts include VDD_VDENC_S0 to GND at C192 and GND to VCCA_3V3_S0 at C269. The module shorts include NLDO_EN to GND near (16.0, 51.5).

The design is described in [`DESIGN.md`](DESIGN.md).
