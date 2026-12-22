# Do not build or order this board

Marked 2026-12-22 on the coordinator's instruction. It covers every board and fab file in this folder.

- **The 12 V converter's input capacitors are about 30 mm from its FETs.** They should be within 3 mm.
- 64 of 111 supply pins are over 5 mm from their capacitor. See [PLACEMENT_CHECK.md](../PLACEMENT_CHECK.md).
- **`D17` and `D808` are in backwards.** They would short the pack and the 48 V input. `nogn.kicad_sch` has the same fault; only `nogn.loon` is fixed.
- It doesn't match `nogn.loon`. Parts, power copper, connectors and the module's supply have all changed since.

The next board gets a new placement. Until it exists and passes its checks, nogn stays on fab hold.

## What also blocks an order of the next board

- **Waits on hart:** the pack must stay off after an empty cut until its button or a charger. PR #124, merged as `8c8e6459`. Not yet tested on a real pack.
- **NVIDIA's module data sheet** (Cam's list). Unchecked until then: its power-down sequence after a hardware cut, and its temperature limits against ours.
- **48 V on `V12` if `Q1` or `U3` shorts:** clamp and switch-off are drawn, about 26 V is left for a moment. Still rated lower, to be replaced first: `U6`, `U7`, `U814` (20 V), `U706` (16 V), 25 V capacitors on `V12` and `VSYS_OR`. `U19` (28 V) is too close.
- `R812` to `R815`, maker's sheets for `D27`/`D28` and Molex's contacts, `L5`'s land, the replacements for `U6` and `U7`, the coil's part number (audit).
- **Precharge in hart's pack is required.** Without it up to 202 A flow into this board (multisim). `Q15` is now a CSD17573Q5B, which TI allows 400 A for 100 µs, so one missed precharge should do no damage here **[C]**. Blocker until the audit has checked the part and a bench start without precharge has shown it.
- **No `vcad route` or `vcad fab-prep` until vcad's via fix is merged** (audit): both can delete hand-placed vias. After every route: `shared/copper-check` (rose#128).
- The temperature sensors' limits, until bench rows 25 and 34 are done.
