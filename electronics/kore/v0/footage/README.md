# kore v0 footage: LPDDR5 routing, as it happened

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The routed percentages, also in `runs.csv`, aren't kore's result, see [FOOTPRINTS.md](../FOOTPRINTS.md).

Each file and what it shows. Numbers per run are in `runs.csv`; `moments.md` tells the story.

| file | shows |
|---|---|
| `board3d_top.png`, `board3d_bottom.png` | KiCad 3D render of the placed board (no copper routing yet), black mask, detailed package models |
| `board3d_orbit_9x16.mp4` | 4 s seamless 9:16 orbit of the same board |
| `fanout_before.png` | top copper after placement, before BGA fanout: bare ball fields |
| `fanout_after.png` | after fanout + DDR route 2: top copper plus In1 GND, In3/In6 power layers, with microvias in every GND/power ball and the ball-field web links |
| `fanout_closeup_before.png`, `fanout_closeup_after.png` | same pair cropped to the RK3588 ball field |
| `route_ddr_run2_layers.png` | DDR-only route run 2, signal layers F / In2 / In5 / In8: 10.8 % connected |
| `runs.csv` | one row per routing run: timestamp, run id, routed %, unrouted nets, DRC errors, worst skew, notes |

Missing (honest):
- **Layer stackup render.** Not drawn yet; the stackup is a table in `../STACKUP.md`.
- **Length matching converging.** No DDR net has routed end to end yet, so there's no skew to plot. The columns are there for later runs.
- **DRC per run.** Not run on the DDR-only passes; columns empty.
- **Runs on mew.** Two DDR routes are running under the vcad-fanout session (vcad PR #1299) on another machine; their results aren't here yet. They'll be added as rows when they report.
