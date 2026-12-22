# Do not build or order this board

Marked 2026-12-22 on the coordinator's instruction. It covers every board and fab file in this folder.

- **The 12 V converter's input capacitors are about 30 mm from its FETs.** They should be within 3 mm.
- 64 of 111 supply pins are over 5 mm from their capacitor. See [PLACEMENT_CHECK.md](../PLACEMENT_CHECK.md).
- **`D17` and `D808` are in backwards.** They would short the pack and the 48 V input. `nogn.kicad_sch` has the same fault; only `nogn.loon` is fixed.
- It doesn't match `nogn.loon`. Parts, power copper, connectors and the module's supply have all changed since.

The next board gets a new placement. Until it exists and passes its checks, nogn stays on fab hold.
