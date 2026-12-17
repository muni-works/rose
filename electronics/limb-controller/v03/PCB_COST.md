# nerv v0.3 bare-PCB cost: 6 layers vs 4 layers (ESTIMATES)

**Every number here is an estimate.** No vendor was contacted and no quote or calculator was run in this session (design-only rules). The figures are rough recollections of typical prototype-fab calculator pricing (JLCPCB/PCBWay class, FR4, 1.6 mm, ENIG, green mask, 110 x 46 mm). Get a real quote before using them.

| board | q1 (min lot of 5, per lot) | q1 per board | q100 per board |
|---|---|---|---|
| 4L, 1 oz everywhere (reference) | ~$10-20 | ~$2-4 | ~$1-1.5 |
| 4L, 2 oz outer | ~$35-60 | ~$7-12 | ~$2-3.5 |
| **6L, 2 oz outer (Cam's pick)** | ~$70-120 | ~$14-24 | ~$4-7 |
| 6L + blind/micro vias (HDI, if vcad's vias were kept) | ~$250-500+ | ~$50-100+ | ~$12-25+ |

**Delta, 6L vs 4L (both 2 oz outer): about +$7-12 per board at q1 and +$2-4 per board at q100.**

Notes:
- 2 oz outer copper is the S3 requirement for the 48 V path. It is a cost step on its own at both layer counts.
- Through vias only, per Cam. The HDI row is there because vcad a5205cb lays blind/micro vias by default; it shows the cost if they were kept. See STATUS.md.
- Assembly cost is not included. Two-sided placement (~155 back-side parts) adds a second assembly side at most assemblers, whatever the layer count.
- The parts BOM (`bom.csv`, exported from `nerv.kicad_sch`) is unpriced for v0.3. v0.2's priced BOM is `../review/bom.csv`, and most passives and ICs carry over.
