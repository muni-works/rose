# nerv: order files

**Board with the pre-charge path at each port, 2026-12-24. Checked by the coordinator on 2026-12-24. Order only with Cam's yes.** Prices and missing parts: [`../ORDER.md`](../ORDER.md). What is still open is in [`../STATUS.md`](../STATUS.md).

| File | What |
|---|---|
| `nerv_gerbers.zip` | Gerbers and drill files, from KiCad 10.0.9 |
| `nerv_bom.csv` | 380 parts, 131 part numbers |
| `nerv_cpl.csv` | Position, side and turn of every part |
| `checked.sha256` | Checksum of the board, project and rules the DRC passed |

Board: 90 x 75 mm, 8 layers, 1.6 mm, **stack `JLC081611-3313`** (JLCPCB's name, distances in `../nerv.stack.json`), **1 oz on all layers**, ENIG, smallest via hole 0.25 mm, vias filled and capped.

`C71` to `C73` get glued by hand after assembly, see the assembly notes in [`../STATUS.md`](../STATUS.md).

Made by `../order.sh`, don't edit them. The files of the old boards A2 and A3, both unbuildable, are only in the git history (`d2728f4b`).
