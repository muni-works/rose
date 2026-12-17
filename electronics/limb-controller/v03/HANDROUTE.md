# nerv v0.3 hand-route log

2026-12-17: **no hand tracks placed yet.**

- Before hand-routing, placement defects were fixed instead (STATUS.md, Route pass 5). Opens went 113 → 75, with no tracks drawn by hand.
- The scripted rip-up loop (`astar_fix.py` with `ASTAR_FORCE`, keep a round only if opens fall) was tried on the 78-open board. Both rounds rolled back: opens rose to 149 and 144.
- The remaining 75 opens are listed in `place/reports/drc_110_6L_cluster2.rpt`. The board is `place/nerv_routed.kicad_pcb`.
- Nets will be logged here as they are placed, one line per net: net, layers, vias, width, why.
