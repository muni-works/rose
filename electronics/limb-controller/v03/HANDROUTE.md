# nerv v0.3 hand-route log

2026-12-17: **no hand tracks placed yet.**

- Before hand-routing, placement defects were fixed instead (STATUS.md, Route pass 5). Opens went 113 → 75, with no tracks drawn by hand.
- The scripted rip-up loop (`astar_fix.py` with `ASTAR_FORCE`, keep a round only if opens fall) was tried on the 78-open board. Both rounds rolled back: opens rose to 149 and 144.
- The remaining 75 opens are listed in `place/reports/drc_110_6L_cluster2.rpt`. The board is `place/nerv_routed.kicad_pcb`.
- Nets will be logged here as they are placed, one line per net: net, layers, vias, width, why.

## Hand pass (2026-12-17), from nerv_routed c4 (75 open)
Tools: `place/hand/` look (render), map (ASCII free map), free (via sites), lay (lay picked copper, refuses collisions), del (remove stubs). No router.

### Milestone 1: 75 → 67 open
- Removed dead router stubs (PD_EPR_EN, +3V3, CANX_CS, EN_HW, PD_ADC1, PD_I2CC_SCL, PD_LDO3V3, CANU_RX) plus drop_dangling: 70 open.
- PD_LDO3V3: B 60.91,34.43 → 60.92,35.71 (R95.1 to R96.1).
- +3V3: B from U22.32 to C16 (61.1,32.93 → 63.58,34.2); In2 from via 59.36,37.39 → 59.8,38.0 → 65.9,38.0 → via 66.36,37.91 (joins the C43 and R97 islands).
- Findings: every free spot within 1.3 mm of U22's open pins is blocked on some layer (In2 I2C_SDA/INA_ALERT, In3 PD_VBUS/PD_ADC2, B PD_PATH_EN). Closing U22 needs neighbours moved by hand. The same holds for U18/U13 +5V and WD_OK at U2. See place/hand/triage_67.txt.
- Board with hand work is tracked as place/nerv_hand.kicad_pcb (nerv_routed.kicad_pcb is router output and gitignored).

### Milestone 2: 67 → 65 open
- GND: C62.2 to GND pad by B track, 0.3 mm: 46.73,19.7 → 47.1,20.15 → 47.4,20.45 → 47.4,21.5 → 46.9,21.65. There was no via site: a big F pad covers the spot.
- BK1_BST: C10 (boot cap) was 14 mm from U7. Moved it next to U7 at (67.45,15.9) F rot 180, clear of U7's courtyard (x ≤ 66.49). BST runs 0.2 mm under pin 8 to C10.1; SW pin 8 → C10.2 is 0.3 mm. Removed the old 14 mm SW/BST tracks and restored the BK1_SW via at 58.98,11.165.
- HS_FLT_T: nudged under C10 (63.8,16.85 → 69.5,16.96); it has to clear J4's TC2030 NPTH at 64.27,17.71.
- Found, not fixed: U7's FB divider (R44/R45) and RON (R43) sit 12–13 mm from U7 on B. There's no room for 0402s by pin 5 without overlapping U7's or L1's courtyard (F) or U23 (B). For now BK1_FB stays a long route; moving them needs U23/L1 shifted.
