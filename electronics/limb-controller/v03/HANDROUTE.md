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
